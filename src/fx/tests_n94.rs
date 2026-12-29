use crate::{ir::*, state::*};

// @test EnteredUnder entered_under def
pub fn entered_under(g: &G, r: Ref, it: &It, a: u16) -> bool {
    let i = g.lki(r);
    if i == NOS {
        return false;
    }
    let ctl = ((g.s.bctl >> i) & 1) as usize;
    let players = g.defined(a, it);
    for p in players.s() {
        if p.player() == Some(ctl) {
            return true;
        }
    }
    false
}

// @test GreenSource green_source none
pub fn green_source(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.some() && r.player().is_none() && g.color(r) & 16 != 0
}

// @test TriggeredSource triggered_source none
pub fn triggered_source(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let src = it.ev[tr::SOURCE as usize];
    if !src.some() {
        return false;
    }
    if let Some(p) = r.player() {
        return g.ctl(src) == p;
    }
    if it.k != Ak::Trig || src.player().is_some() {
        return false;
    }
    r.some() && src.e == r.e
}

// @test WhiteSource white_source none
pub fn white_source(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.some() && r.player().is_none() && g.color(r) & 1 != 0
}
