use crate::{ir::*, state::*};

// @test ThisTurnEnteredFrom_Battlefield this_turn_entered_from_battlefield none
pub fn this_turn_entered_from_battlefield(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !g.cur(r) {
        return false;
    }
    let z = g.s.zone[r.e as usize];
    if z == zn::NONE {
        return false;
    }
    g.s.mvlog[..g.s.nmv as usize]
        .iter()
        .any(|x| x.0 == r.e && (x.1 >> 4) == zn::BF && (x.1 & 15) == z)
}
