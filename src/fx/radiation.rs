// @fx Radiation radiation: Num Defined
// @key Num amt
use crate::{ir::*, state::*};

// Radiation counters are player counters. Kind 0 is outside the compiled counter-id range
// (fixed kinds are 1..9 and named counter kinds start above them).
const RAD: u8 = 0;

pub fn radiation(g: &mut G, it: &mut It, o: Ix) -> R {
    let num = g.n(o, K::Num_, it, 0);
    let players = g.objs(it, o, D::You);

    for r in players.s() {
        let Some(p) = r.player() else { continue; };
        if g.s.over != 0 || g.s.lost & (1 << p) != 0 { continue; }

        if num >= 1 {
            g.ctr_add(pl(p), RAD, num, it)?;
        } else {
            g.ctr_sub(pl(p), RAD, num.saturating_neg());
        }
    }
    Ok(())
}
