use crate::{ir::*, state::*};

// @test Targeted targeted none
pub fn targeted(_g: &G, r: Ref, it: &It, _a: u16) -> bool {
    match it.k {
        Ak::Spell | Ak::Act | Ak::Mana | Ak::Trig => {}
        _ => return false,
    }
    let n = it.nt as usize;
    it.t[..n]
        .iter()
        .enumerate()
        .any(|(i, t)| it.td[i] == 0 && *t == r)
}

// @test Remembered remembered none
pub fn remembered(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.e == 0 {
        return false;
    }
    let s = &g.s;
    s.rels[..s.nrel as usize]
        .iter()
        .any(|x| x.k == rel::REM && x.h == it.src && x.v.e == r.e)
}
