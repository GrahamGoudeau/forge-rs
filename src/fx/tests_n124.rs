use crate::{ir::*, state::*};

// @test withTotalPower with_total_power cmp~
pub fn with_total_power(g: &G, r: Ref, it: &It, a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let who = g.ctl(r);
    let mut total = 0i32;
    for i in bits(g.live()) {
        let c = g.sref(i);
        if g.ctl(c) == who && g.types(c) & ty::CREATURE != 0 {
            total += g.power(c);
        }
    }
    g.cmp(a, total, it)
}

// @test CumulativeUpkeep cumulative_upkeep none
pub fn cumulative_upkeep(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    g.kwo(r) & kw::CUMULATIVE != 0
}
