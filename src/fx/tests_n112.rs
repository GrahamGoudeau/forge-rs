use crate::{ir::*, state::*};

// @test isMonarch is_monarch none
pub fn is_monarch(g: &G<'_>, r: Ref, _it: &It, _a: u16) -> bool {
    let p = match r.player() {
        Some(p) => p,
        None => return false,
    };
    let x = g.s.rot;
    x == p as u8 + 1 || (x >> p) & 1 != 0
}
