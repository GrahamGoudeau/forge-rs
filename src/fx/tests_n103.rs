use crate::{ir::*, state::*};

// @test blockedThisCombat blocked_this_combat none
pub fn blocked_this_combat(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    if g.s.ph < ph::BEGIN || g.s.ph > ph::ENDC {
        return false;
    }
    let i = match g.bf(r) {
        Some(i) => i,
        None => return false,
    };
    (g.s.blk >> i) & 1 != 0
}
