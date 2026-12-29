use crate::{ir::*, state::*};

// @test withKicker with_kicker none
pub fn with_kicker(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.some() && r.player().is_none() && g.fc(r).kick != 0
}

// @test Allies allies none
pub fn allies(_g: &G, _r: Ref, _it: &It, _a: u16) -> bool {
    false
}

// @test AttachedBy attached_by none
pub fn attached_by(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let j = g.lki(it.src);
    j != NOS && g.s.att[j].e == r.e
}

// @test BottomGraveyard bottom_graveyard none
pub fn bottom_graveyard(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() || !g.cur(r) || g.s.zone[r.e as usize] != zn::GY {
        return false;
    }
    let owner = g.s.own[r.e as usize] as usize;
    g.list(zn::GY, owner).first().copied() == Some(r.e)
}

// @test BottomLibrary_Creature bottom_library_creature none
pub fn bottom_library_creature(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() || !g.cur(r) || g.s.zone[r.e as usize] != zn::LIB {
        return false;
    }
    let owner = g.s.own[r.e as usize] as usize;
    for &e in g.list(zn::LIB, owner) {
        if g.types(g.now(e)) & ty::CREATURE != 0 {
            return e == r.e;
        }
    }
    false
}
