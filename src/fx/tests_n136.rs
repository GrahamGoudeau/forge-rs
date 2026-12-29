use crate::{ir::*, state::*};

// @test Basic basic none
pub fn basic(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    g.types(r) & ty::BASIC != 0
}

// @test Black black none
pub fn black(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    g.color(r) & 4 != 0
}
