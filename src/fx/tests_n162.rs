use crate::{ir::*, state::*};

// @test multicolor multicolor none
pub fn multicolor(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().is_none() && g.color(r).count_ones() > 1
}

