// @fx Poison poison: Num Defined
// @key Num amt
use crate::{ir::*, state::*};

/// Put poison counters on the targeted/defined players, or remove them when Num is negative.
pub fn poison(g: &mut G, it: &mut It, o: Ix) -> R {
    let amount = g.n(o, K::Num_, it, 0);
    let players = g.objs(it, o, D::You);
    for r in players.s() {
        let Some(p) = r.player() else {
            continue;
        };
        if g.s.lost >> p & 1 != 0 {
            continue;
        }
        if amount >= 0 {
            g.ctr_add(pl(p), ck::POISON, amount, it)?;
        } else {
            g.ctr_sub(pl(p), ck::POISON, -amount);
        }
    }
    Ok(())
}
