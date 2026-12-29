use crate::{ir::*, state::*};

// @test copiedSpell copied_spell none
pub fn copied_spell(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    g.on_stack(r).map_or(false, |k| {
        let s = &g.s.st[k];
        s.k == Ak::Spell && s.flags & itf::COPY != 0
    })
}

// @test isCastFaceDown is_cast_face_down none
pub fn is_cast_face_down(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    g.on_stack(r).map_or(false, |k| {
        let s = &g.s.st[k];
        s.k == Ak::Spell && s.flags & itf::DOWN != 0
    })
}

// @test wasCastFromYourLibrary was_cast_from_your_library none
pub fn was_cast_from_your_library(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    g.on_stack(r).map_or(false, |k| {
        let s = &g.s.st[k];
        s.k == Ak::Spell
            && s.flags & itf::COPY == 0
            && s.from == zn::LIB
            && g.s.own[r.e as usize] as usize == it.ctl as usize
    })
}

// @test singleTarget single_target none
pub fn single_target(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    g.on_stack(r).map_or(false, |k| g.s.st[k].nt == 1)
}

// @test AnyChosenColor any_chosen_color none
pub fn any_chosen_color(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let chosen = g.rel_num(rel::COL, it.src);
    chosen != 0 && (g.color(r) as i32 & chosen) != 0
}
