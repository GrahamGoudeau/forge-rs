use crate::{ir::*, state::*};

// @test CantCastSpellFromHand cant_cast_spell_from_hand none
pub fn cant_cast_spell_from_hand(_g: &G, _r: Ref, it: &It, _a: u16) -> bool {
    !(it.k == Ak::Spell && it.from == zn::HAND)
}

fn cost_span_has_x(g: &G, at: u16, n: u16) -> bool {
    let m = g.m;
    let cs = &m.costs[at as usize..(at as usize + n as usize)];
    for c in cs {
        if let C::Mana(i) = *c {
            if m.manas[i as usize].x != 0 {
                return true;
            }
        }
    }
    false
}

fn cost_list_has_x(g: &G, l: Ix) -> bool {
    let v = g.m.li(l);
    v.len() >= 2 && cost_span_has_x(g, v[0], v[1])
}

fn paid_kicker_has_x(g: &G, f: &Face, kick: u8) -> bool {
    let l = g.m.li(f.kick);
    let mut b = kick;
    while b != 0 {
        let i = b.trailing_zeros() as usize;
        b &= b - 1;
        let j = i * 2;
        if j + 1 < l.len() && cost_span_has_x(g, l[j], l[j + 1]) {
            return true;
        }
    }
    false
}

// @test CostContainsX cost_contains_x none
pub fn cost_contains_x(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let m = g.m;
    let f = if it.k == Ak::Spell && it.face != 0 {
        &m.faces[it.face as usize]
    } else {
        g.fc(r)
    };

    if it.k == Ak::Spell {
        if (it.flags & itf::FLASHBACK) != 0 {
            if cost_list_has_x(g, f.fb) {
                return true;
            }
        } else if (it.flags & itf::WARP) != 0 {
            if cost_list_has_x(g, f.warp) {
                return true;
            }
        } else if (it.flags & itf::DOWN) == 0 {
            if m.manas[f.cost as usize].x != 0 {
                return true;
            }
        }
        if paid_kicker_has_x(g, f, it.kick) {
            return true;
        }
    }

    if it.ab != 0 {
        let ab = &m.abils[it.ab as usize];
        if cost_span_has_x(g, ab.cost.at, ab.cost.n) {
            return true;
        }
    }
    false
}
