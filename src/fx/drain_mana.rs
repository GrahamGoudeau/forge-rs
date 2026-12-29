// @fx DrainMana drain_mana: Defined DrainMana RememberDrainedMana
// @key DrainMana bool
// @key RememberDrainedMana bool
use crate::{ir::*, state::*};

/// Drain all unspent mana from the selected players. With `DrainMana$`, the drained mana is
/// added to the activating player's mana pool. With `RememberDrainedMana$`, the amount drained
/// is remembered on the source.
pub fn drain_mana(g: &mut G, it: &mut It, o: Ix) -> R {
    let mut drained = [0u16; 6];
    let mut total = 0i32;

    let players = g.objs(it, o, D::You);
    for r in players.s() {
        let Some(p) = r.player() else { continue };
        if g.s.lost & (1 << p) != 0 { continue; }

        let pool = g.s.pool[p];
        let mut had_mana = false;
        for k in 0..6 {
            let n = pool[k];
            if n != 0 {
                drained[k] = drained[k].saturating_add(n as u16);
                total += n as i32;
                had_mana = true;
            }
        }

        if had_mana {
            g.s.pool[p] = [0; 6];
            g.touch();
        }
    }

    // Only an explicit True enables the option; absent or False does not.
    if g.o(o, K::DrainMana_) == Some(1) {
        let p = it.ctl as usize;
        let mut changed = false;
        for k in 0..6 {
            if drained[k] != 0 {
                let old = g.s.pool[p][k];
                let new = (old as u16 + drained[k]).min(255) as u8;
                if new != old {
                    g.s.pool[p][k] = new;
                    changed = true;
                }
            }
        }
        if changed {
            g.touch();
        }
    }

    // Only an explicit True enables the option; absent or False does not.
    if g.o(o, K::RememberDrainedMana_) == Some(1) {
        g.rel_add(rel::REM, it.src, Ref::of(total as u16))?;
    }

    Ok(())
}
