use crate::{ir::*, state::*};

// @test Transformed transformed none
pub fn transformed(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() { return false; }
    let i = g.lki(r);
    if i == NOS { return false; }
    if g.s.fd >> i & 1 != 0 { return false; }
    let base = g.s.ef[r.e as usize] as usize;
    let face = g.s.face[i] as usize;
    if face == base { return false; }
    let f0 = &g.m.faces[base];
    let f1 = &g.m.faces[face];
    let fl = f0.flags | f1.flags;
    fl & ff::DOUBLE != 0 && fl & ff::MODAL == 0 && face == f0.other as usize
}

// @test Kicked kicked none
pub fn kicked(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() { return false; }
    if let Some(k) = g.on_stack(r) {
        if g.s.st[k].kick != 0 { return true; }
    }
    let i = g.lki(r);
    i != NOS && g.s.kk[i] != 0
}

// @test attackersBandedWith attackers_banded_with none
pub fn attackers_banded_with(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() { return false; }
    let i = match g.bf(r) { Some(i) => i, None => return false };
    let s = match g.bf(it.src) { Some(s) => s, None => return false };
    if i == s { return false; }
    let atk = g.s.atk;
    if atk >> i & 1 == 0 || atk >> s & 1 == 0 { return false; }
    let b = g.s.bof[i];
    b != 0 && b == g.s.bof[s]
}
