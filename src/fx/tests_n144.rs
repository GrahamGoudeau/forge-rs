use crate::{ir::*, state::*};

// @test leastPower least_power none
pub fn least_power(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let p = g.power(r);
    for j in bits(g.live()) {
        let x = g.sref(j);
        if g.types(x) & ty::CREATURE != 0 && g.power(x) < p {
            return false;
        }
    }
    true
}


// @test monocolor monocolor none
pub fn monocolor(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().is_none() && g.color(r).count_ones() == 1
}
