use crate::{ir::*, state::*};

// @test hasKeywordFlash has_keyword_flash none
pub fn has_keyword_flash(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().is_none() && g.kwo(r) & kw::FLASH != 0
}


// @test IsNotChosenType is_not_chosen_type none
pub fn is_not_chosen_type(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() || !r.some() {
        return false;
    }
    let Some(v) = g.rel_get(rel::TYPE, it.src) else {
        return true;
    };
    let sub = v.u();
    sub == 0 || !g.has_sub(r, sub)
}

// @test OpponentOf opponent_of def
pub fn opponent_of(g: &G, r: Ref, it: &It, a: u16) -> bool {
    let Some(p) = r.player() else { return false; };
    if a == 0 {
        return false;
    }
    for x in g.defined(a, it).s() {
        if let Some(q) = x.player() {
            if q == p {
                return false;
            }
        }
    }
    true
}

fn player_selector(g: &G, sel: Ix, r: Ref, it: &It) -> bool {
    let mut i = sel as usize;
    let mut ok = true;
    let mut not = false;
    loop {
        let t = g.m.sels[i];
        i += 1;
        match t {
            S::End => return ok,
            S::Or => {
                if ok {
                    return true;
                }
                ok = true;
                not = false;
            }
            S::Not => not = !not,
            _ => {
                let v = match t {
                    S::AttachedTo => match g.bf(it.src) {
                        Some(j) => g.s.att[j] == r,
                        None => false,
                    },
                    _ => g.test1(t, r, it),
                };
                if ok && v == not {
                    ok = false;
                }
                not = false;
            }
        }
    }
}

fn defined_contains_entity(g: &G, a: Ix, target: Ref, it: &It) -> bool {
    match g.m.defs[a as usize] {
        D::None => false,
        D::Players(sel) => target.player().is_some() && player_selector(g, sel, target, it),
        D::Both(x, y) => {
            defined_contains_entity(g, x, target, it)
                || defined_contains_entity(g, y, target, it)
        }
        _ => g.defined(a, it).s().iter().any(|x| *x == target),
    }
}

// @test attacking attacking def
pub fn attacking(g: &G, r: Ref, it: &It, a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let Some(i) = g.bf(r) else { return false; };
    if g.s.atk >> i & 1 == 0 {
        return false;
    }
    if a == 0 {
        return true;
    }
    let defender = g.s.dfn[i];
    defender.some() && defined_contains_entity(g, a, defender, it)
}

fn shares_creature_type(g: &G, x: Ref, y: Ref) -> bool {
    if !x.some() || !y.some() || x.player().is_some() || y.player().is_some() {
        return false;
    }
    for w in 0..8 {
        let mut b = g.m.cresub[w];
        while b != 0 {
            let bit = b.trailing_zeros() as usize;
            let sub = (w * 64 + bit) as u16;
            if sub != 0 && g.has_sub(x, sub) && g.has_sub(y, sub) {
                return true;
            }
            b &= b - 1;
        }
    }
    false
}



// @test withMostLife with_most_life none
pub fn with_most_life(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    let Some(p) = r.player() else { return false; };
    let life = g.s.life[p];
    life >= g.s.life[p ^ 1]
}

// @test AllColors all_colors none
pub fn all_colors(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().is_none() && r.some() && g.color(r) == 0x1f
}
