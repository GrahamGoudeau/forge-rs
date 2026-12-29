use crate::{ir::*, state::*};

pub fn spell_ability_single_target(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    g.on_stack(r).map_or(false, |k| g.s.st[k].nt == 1)
}

pub fn controls_creature_attacking(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    let Some(p) = r.player() else { return false };
    (g.live() & g.s.ctl[p] & g.s.atk & g.s.ty[0]) != 0
}

// @test DoubleFaced double_faced none
pub fn double_faced(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() { return false; }
    let f = g.fc(r);
    (f.flags | g.m.faces[f.other as usize].flags) & ff::DOUBLE != 0
}
