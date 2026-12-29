use crate::{ir::*, state::*};

fn phased_out(g: &G, r: Ref) -> bool {
    let i = g.lki(r);
    i != NOS && (g.s.phased >> i) & 1 != 0
}

// @test hasFewerCreaturesInPlayThanYou has_fewer_creatures_in_play_than_you none
pub fn has_fewer_creatures_in_play_than_you(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let Some(p) = r.player() else { return false; };
    let you = it.ctl as usize;
    let creatures = g.live() & g.s.ty[0];
    let theirs = (g.s.ctl[p] & creatures).count_ones();
    let yours = (g.s.ctl[you] & creatures).count_ones();
    theirs < yours
}

// @test inRealZoneBattlefield in_real_zone_battlefield none
pub fn in_real_zone_battlefield(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    g.bf(r).is_some()
}

// @test numColorsEQ2 num_colors_eq2 none
pub fn num_colors_eq2(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().is_none() && !phased_out(g, r) && g.color(r).count_ones() == 2
}

// @test numColorsEQ3 num_colors_eq3 none
pub fn num_colors_eq3(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().is_none() && !phased_out(g, r) && g.color(r).count_ones() == 3
}

// @test powerEven power_even none
pub fn power_even(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().is_none() && !phased_out(g, r) && g.power(r) % 2 == 0
}

// @test powerOdd power_odd none
pub fn power_odd(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().is_none() && !phased_out(g, r) && g.power(r) % 2 == 1
}

fn share_card_type(g: &G, a: Ref, b: Ref) -> bool {
    a.player().is_none()
        && b.player().is_none()
        && a.some()
        && b.some()
        && g.types(a) & g.types(b) & ty::CARD != 0
}

// @test sharesCardTypeWith shares_card_type_with def
pub fn shares_card_type_with(g: &G, r: Ref, it: &It, a: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    if a == 0 {
        return share_card_type(g, r, it.src);
    }
    if g.m.defs[a as usize] == D::Imprinted {
        let first = g.s.rels[..g.s.nrel as usize]
            .iter()
            .find(|x| x.k == rel::IMP && x.h == it.src)
            .map(|x| x.v);
        return first.map_or(false, |c| share_card_type(g, r, c));
    }
    let l = g.defined(a, it);
    for c in l.s() {
        if share_card_type(g, r, *c) {
            return true;
        }
    }
    false
}

// @test totalPT_LE5 total_pt_le5 none
pub fn total_pt_le5(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().is_none() && !phased_out(g, r) && g.power(r) + g.tough(r) <= 5
}
