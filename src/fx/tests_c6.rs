use crate::{ir::*, state::*};

#[inline]
fn phased_out(g: &G<'_>, r: Ref) -> bool {
    let i = g.lki(r);
    i != NOS && (g.s.phased >> i) & 1 != 0
}


// @test OtherYourBattlefield other_your_battlefield none
pub fn other_your_battlefield(g: &G<'_>, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    let you = it.ctl as usize;
    if g.ctl(r) != you {
        return false;
    }
    let name = g.fc(r).name;
    let mut mask = g.s.ctl[you];
    while mask != 0 {
        let i = mask.trailing_zeros() as usize;
        mask &= mask - 1;
        let o = g.sref(i);
        if o != r && g.fc(o).name == name {
            return true;
        }
    }
    false
}

// @test TriggeredSources triggered_sources none
pub fn triggered_sources(g: &G<'_>, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    if matches!(it.k, Ak::Stat | Ak::Repl | Ak::None) {
        return false;
    }
    let mut i = 0;
    while i < g.ndsrc && i < g.dsrc.len() {
        if g.dsrc[i] == r {
            return true;
        }
        i += 1;
    }
    false
}
