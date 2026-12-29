use crate::{ir::*, state::*};

// @count ChromaInGrave chroma_in_grave color
// @count ChromaSource chroma_source color
// @count HasNumChosenColors has_num_chosen_colors def
// @count LifeYourTeamGainedThisTurn life_your_team_gained_this_turn none

#[inline]
fn chroma_symbols(m: &Mana, color: u16) -> i32 {
    let mut n = 0i32;
    if color == 0 {
        n += m.c[0] as i32 + m.c[1] as i32 + m.c[2] as i32 + m.c[3] as i32 + m.c[4] as i32;
        for h in m.hy {
            if h & 0x1f != 0 {
                n += 1;
            }
        }
    } else {
        let c = color as u8;
        for i in 0..5 {
            if c >> i & 1 != 0 {
                n += m.c[i] as i32;
            }
        }
        for h in m.hy {
            if h & c & 0x1f != 0 {
                n += 1;
            }
        }
    }
    n
}

#[inline]
fn chroma_card(g: &G, r: Ref, color: u16) -> i32 {
    if !r.some() {
        return 0;
    }
    let f = g.fc(r);
    chroma_symbols(&g.m.manas[f.cost as usize], color)
}

pub fn chroma_in_grave(g: &G, it: &It, a: u16) -> i32 {
    let mut n = 0;
    for e in g.list(zn::GY, it.ctl as usize) {
        n += chroma_card(g, g.now(*e), a);
    }
    n
}

pub fn chroma_source(g: &G, it: &It, a: u16) -> i32 {
    chroma_card(g, it.src, a)
}

pub fn has_num_chosen_colors(g: &G, it: &It, a: u16) -> i32 {
    let mut rels = List::new();
    g.rel_all(rel::COL, it.src, &mut rels);
    let mut chosen = 0u8;
    for v in rels.s() {
        chosen |= v.u() as u8;
    }

    let cards = g.defined(a, it);
    let mut n = 0;
    for r in cards.s() {
        if r.player().is_none() {
            n += (g.color(*r) & chosen).count_ones() as i32;
        }
    }
    n
}

pub fn life_your_team_gained_this_turn(g: &G, it: &It, _a: u16) -> i32 {
    g.s.gained[it.ctl as usize] as i32
}
