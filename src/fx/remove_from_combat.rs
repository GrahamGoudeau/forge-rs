// @fx RemoveFromCombat remove_from_combat: Defined UnblockCreaturesBlockedOnlyBy RememberRemovedFromCombat
// @key UnblockCreaturesBlockedOnlyBy def
// @key RememberRemovedFromCombat bool
use crate::{ir::*, state::*};

fn combat_exists(g: &G) -> bool {
    g.s.ph >= ph::BEGIN && g.s.ph <= ph::ENDC
}

/// Unblock every attacker blocked only by `blocker`, marking it unblocked.
fn unblock_blocked_only_by(g: &mut G, blocker: Ref) {
    let Some(b) = g.bf(blocker) else { return };

    let (a, only) = {
        let s = &g.s;
        if s.blk & bit(b) == 0 {
            return;
        }
        let a = s.bof[b] as usize;
        if a >= NS || s.atk & bit(a) == 0 {
            return;
        }
        let only = !bits(s.blk).any(|k| k != b && s.bof[k] as usize == a);
        (a, only)
    };

    if only {
        let bm = bit(a);
        if g.s.blkd & bm != 0 {
            g.s.blkd &= !bm;
            g.touch();
        }
    }
}

/// Remove the permanent in slot `i` from combat.
fn remove_one(g: &mut G, i: usize) {
    let im = bit(i);
    let mut drop_blockers = 0u64;
    let mut changed = false;

    {
        let s = &mut g.s;

        if s.atk & im != 0 {
            s.atk &= !im;
            s.blkd &= !im;
            s.dfn[i] = NO;

            for k in bits(s.blk) {
                if s.bof[k] as usize == i {
                    drop_blockers |= bit(k);
                }
            }
            changed = true;
        }

        if s.blk & im != 0 {
            s.blk &= !im;
            s.bof[i] = 0;
            changed = true;
        }

        if drop_blockers != 0 {
            for k in bits(drop_blockers) {
                s.blk &= !bit(k);
                s.bof[k] = 0;
            }
        }
    }

    if changed {
        g.touch();
    }
}

pub fn remove_from_combat(g: &mut G, it: &mut It, o: Ix) -> R {
    if !combat_exists(g) {
        return Ok(());
    }

    let remember = g.o(o, K::RememberRemovedFromCombat_) == Some(1);
    let unblock_def = g.o(o, K::UnblockCreaturesBlockedOnlyBy_);
    let cards = g.objs(it, o, D::SelfCard);

    for n in 0..cards.n {
        let c = cards.v[n];

        // Must still be the same object and on the battlefield.
        let Some(slot) = g.bf(c) else { continue };

        if let Some(d) = unblock_def {
            let attackers = g.defined(d, it);
            if attackers.n > 0 {
                unblock_blocked_only_by(g, attackers.v[0]);
            }
        }

        remove_one(g, slot);

        if remember {
            g.rel_add(rel::REM, it.src, c)?;
        }
    }

    Ok(())
}
