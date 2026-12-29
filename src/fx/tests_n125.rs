use crate::{ir::*, state::*};

// @test blockedRemembered blocked_remembered none
pub fn blocked_remembered(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let i = g.lki(r);
    if i == NOS || ((g.s.phased >> i) & 1) != 0 {
        return false;
    }
    let b = g.s.bof[i];
    if b == 0 {
        return false;
    }
    let mut rem = List::new();
    g.rel_all(rel::REM, it.src, &mut rem);
    for x in rem.s() {
        let j = g.lki(*x);
        if j != NOS && b == (j as u8) + 1 {
            return true;
        }
    }
    false
}
