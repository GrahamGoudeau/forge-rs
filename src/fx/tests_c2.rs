use crate::{ir::*, state::*};

// @test IsSuspected is_suspected none
pub fn is_suspected(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    g.rel_get(rel::SUSPECT, r).is_some()
}

// @test OppNonTriggeredTarget opp_non_triggered_target none
pub fn opp_non_triggered_target(_g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let Some(p) = r.player() else { return false; };
    if p == it.ctl as usize {
        return false;
    }
    it.ev[tr::TARGET as usize] != pl(p)
}

