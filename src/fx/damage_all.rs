// @fx DamageAll damage_all: NumDmg ValidCards ValidPlayers DamageSource RememberDamaged
// @key ValidCards sel
// @key ValidPlayers sel
// @key RememberDamaged bool
use crate::{ir::*, state::*};

pub fn damage_all(g: &mut G, it: &mut It, o: Ix) -> R {
    let mut source = it.src;
    if let Some(d) = g.o(o, K::DamageSource_) {
        let ds = g.defined(d, it);
        for r in ds.s() {
            if (*r).some() && (*r).player().is_none() {
                source = *r;
                break;
            }
        }
    }
    let dmg = g.n(o, K::NumDmg_, it, 0);

    // The first player target of this ability, if it has one. A subability without
    // targets of its own inherits the nearest previous step's targets.
    let step = if g.m.ops[o as usize].tgt != 0 {
        it.d
    } else {
        g.tstep(it, false)
    };
    let mut target_player = None;
    for k in 0..it.nt as usize {
        if it.td[k] == step {
            if let Some(p) = it.t[k].player() {
                target_player = Some(p);
                break;
            }
        }
    }

    // Determine all targets before dealing any damage.
    let mut targets = List::new();
    if let Some(sel) = g.o(o, K::ValidCards_) {
        let mut base = g.live();
        if let Some(p) = target_player {
            base &= g.s.ctl[p];
        }
        let hits = g.select(sel, base, it);
        for i in bits(hits) {
            targets.push(g.sref(i));
        }
    }
    if let Some(sel) = g.o(o, K::ValidPlayers_) {
        let mut pit = *it;
        pit.src = source;
        for p in 0..2 {
            if g.is(sel, pl(p), &pit) {
                targets.push(pl(p));
            }
        }
    }

    let remember = g.o(o, K::RememberDamaged_) == Some(1);
    for &r in targets.s() {
        let dealt = g.damage(source, r, dmg, false, it)?;
        if remember && dealt > 0 {
            g.rel_add(rel::REM, it.src, r)?;
        }
    }

    Ok(())
}
