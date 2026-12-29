use crate::{ir::*, state::*};

// @test milledThisTurn milled_this_turn none
pub fn milled_this_turn(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() || !g.cur(r) {
        return false;
    }
    let s = &g.s;
    let e = r.e;
    if s.zone[e as usize] != zn::GY {
        return false;
    }
    let mut j = s.nmv as usize;
    if j > s.mvlog.len() {
        j = s.mvlog.len();
    }
    while j > 0 {
        j -= 1;
        let (x, z) = s.mvlog[j];
        if x == e {
            return z & 15 == zn::GY && z >> 4 == zn::LIB;
        }
    }
    false
}
