// @fx ChooseType choose_type: ETB Type Defined ValidTypes InvalidTypes AtRandom TypesFromDefined Note ChooseNoted MostPrevalentInDefinedZone
// @key ValidTypes types
// @key InvalidTypes types
// @key AtRandom bool
// @key TypesFromDefined def
// @key Note bool
// @key ChooseNoted bool
// @key MostPrevalentInDefinedZone word
use crate::{ir::*, state::*};

const TAG: u16 = 0x8000;
const NOTE: u8 = 22; // relation kind holding a noted type

fn push_unique(a: &mut [u16; 512], n: &mut usize, v: u16) {
    if v != 0 && *n < 512 && !a[..*n].contains(&v) {
        a[*n] = v;
        *n += 1;
    }
}

fn is_creature_sub(g: &G, x: u16) -> bool {
    let id = x as usize;
    id > 0 && id < 512 && g.m.cresub[id / 64] >> (id % 64) & 1 != 0
}

/// A subtype actually present on the object, without expanding Changeling.
fn has_sub_actual(g: &G, r: Ref, sub: u16) -> bool {
    let i = g.lki(r);
    let f = g.fc(r);
    if i != NOS && g.s.subx >> i & 1 != 0
        && g.s.sx[..g.s.nsubx as usize].iter().any(|x| x.0 as usize == i && x.1 == sub)
    {
        return true;
    }
    if i != NOS && g.s.subo >> i & 1 != 0 {
        return false;
    }
    g.m.lists[f.subs.at as usize..(f.subs.at + f.subs.n) as usize].contains(&sub)
}

fn add_core_mask(mask: u16, a: &mut [u16; 512], n: &mut usize) {
    let mut m = mask;
    while m != 0 {
        let b = m & m.wrapping_neg();
        push_unique(a, n, TAG | b);
        m &= !b;
    }
}

fn add_all_creatures(g: &G, a: &mut [u16; 512], n: &mut usize) {
    for id in 1..512usize {
        if g.m.cresub[id / 64] >> (id % 64) & 1 != 0 {
            push_unique(a, n, id as u16);
        }
    }
}

fn add_card_creatures(g: &G, r: Ref, a: &mut [u16; 512], n: &mut usize) {
    if r.player().is_some() {
        return;
    }
    for id in 1..512usize {
        if g.m.cresub[id / 64] >> (id % 64) & 1 != 0 && has_sub_actual(g, r, id as u16) {
            push_unique(a, n, id as u16);
        }
    }
}

fn add_subtypes_of_mask(
    g: &G,
    mask: u16,
    skip_creatures: bool,
    skip_basic: bool,
    a: &mut [u16; 512],
    n: &mut usize,
) {
    for f in &g.m.faces {
        if f.types & mask == 0 {
            continue;
        }
        let at = f.subs.at as usize;
        let end = at + f.subs.n as usize;
        for q in at..end {
            let x = g.m.lists[q];
            if x == 0 {
                continue;
            }
            if skip_creatures && is_creature_sub(g, x) {
                continue;
            }
            if skip_basic && g.m.basic.contains(&x) {
                continue;
            }
            push_unique(a, n, x);
        }
    }
}

fn add_type_list(g: &G, lx: Ix, a: &mut [u16; 512], n: &mut usize) {
    let l = g.m.li(lx);
    if l.is_empty() {
        return;
    }
    let mut m = l[0];
    while m != 0 {
        let b = m & m.wrapping_neg();
        push_unique(a, n, TAG | b);
        m &= !b;
    }
    for &x in &l[1..] {
        push_unique(a, n, x);
    }
}

fn remove_invalid(g: &G, lx: Ix, a: &mut [u16; 512], n: &mut usize) {
    let l = g.m.li(lx);
    if l.is_empty() {
        return;
    }
    let mask = l[0];
    let subs = &l[1..];
    let mut k = 0;
    for i in 0..*n {
        let v = a[i];
        let drop = if v & TAG != 0 {
            mask & (v & !TAG) != 0
        } else {
            subs.contains(&v)
        };
        if !drop {
            a[k] = v;
            k += 1;
        }
    }
    *n = k;
}

fn remove_noted(g: &G, host: Ref, a: &mut [u16; 512], n: &mut usize) {
    if g.s.nrel == 0 {
        return;
    }
    let mut k = 0;
    for i in 0..*n {
        let v = a[i];
        let mut drop = false;
        for r in &g.s.rels[..g.s.nrel as usize] {
            if r.k == NOTE && r.h == host && r.v.u() == v {
                drop = true;
                break;
            }
        }
        if !drop {
            a[k] = v;
            k += 1;
        }
    }
    *n = k;
}

fn add_player_creatures(g: &G, p: usize, a: &mut [u16; 512], n: &mut usize) {
    for z in [zn::HAND, zn::LIB, zn::GY, zn::EXILE] {
        for e in g.list(z, p) {
            add_card_creatures(g, g.now(*e), a, n);
        }
    }
    for i in bits(g.s.ctl[0] | g.s.ctl[1]) {
        let r = g.sref(i);
        if g.s.own[r.e as usize] as usize == p {
            add_card_creatures(g, r, a, n);
        }
    }
    for k in 0..g.s.nst as usize {
        let r = g.s.st[k].src;
        if r.e >= 3 && g.s.own[r.e as usize] as usize == p {
            add_card_creatures(g, r, a, n);
        }
    }
}

fn add_most_prevalent(g: &G, host: Ref, word: u16, a: &mut [u16; 512], n: &mut usize) {
    let lib = word == W::RememberedPlayer_Library;
    let battlefield = word == W::RememberedPlayer;
    if !lib && !battlefield {
        return;
    }

    let mut remembered = List::new();
    g.rel_all(rel::REM, host, &mut remembered);
    let mut who = None;
    for r in remembered.s() {
        if let Some(p) = r.player() {
            who = Some(p);
            break;
        }
    }
    let Some(p) = who else { return };

    let mut counts = [0u16; 512];
    if lib {
        for e in g.list(zn::LIB, p) {
            let r = g.now(*e);
            if g.types(r) & ty::CREATURE == 0 {
                continue;
            }
            for id in 1..512usize {
                if g.m.cresub[id / 64] >> (id % 64) & 1 != 0 && has_sub_actual(g, r, id as u16) {
                    counts[id] = counts[id].saturating_add(1);
                }
            }
        }
    } else {
        for i in bits(g.s.ctl[p]) {
            let r = g.sref(i);
            if g.types(r) & ty::CREATURE == 0 {
                continue;
            }
            for id in 1..512usize {
                if g.m.cresub[id / 64] >> (id % 64) & 1 != 0 && has_sub_actual(g, r, id as u16) {
                    counts[id] = counts[id].saturating_add(1);
                }
            }
        }
    }

    let mut best = 0u16;
    for id in 1..512usize {
        if counts[id] > best {
            best = counts[id];
        }
    }
    if best > 0 {
        for id in 1..512usize {
            if counts[id] == best {
                push_unique(a, n, id as u16);
            }
        }
    }
}

pub fn choose_type(g: &mut G, it: &mut It, o: Ix) -> R {
    let mut choices = [0u16; 512];
    let mut n = 0usize;
    let type_word = g.o(o, K::Type_);

    if let Some(lx) = g.o(o, K::ValidTypes_) {
        add_type_list(g, lx, &mut choices, &mut n);
    } else if let Some(t) = type_word {
        if t == W::Card {
            add_core_mask(ty::CARD, &mut choices, &mut n);
        } else if t == W::Creature {
            if let Some(dx) = g.o(o, K::TypesFromDefined_) {
                let def = g.defined(dx, it);
                for r in def.s() {
                    add_card_creatures(g, *r, &mut choices, &mut n);
                }
            } else if let Some(mp) = g.o(o, K::MostPrevalentInDefinedZone_) {
                add_most_prevalent(g, it.src, mp, &mut choices, &mut n);
            } else {
                add_all_creatures(g, &mut choices, &mut n);
            }
        } else if t == W::Basic_Land {
            for &x in &g.m.basic {
                push_unique(&mut choices, &mut n, x);
            }
        } else if t == W::Nonbasic_Land {
            add_subtypes_of_mask(g, ty::LAND, true, true, &mut choices, &mut n);
        } else if t == W::Land {
            for &x in &g.m.basic {
                push_unique(&mut choices, &mut n, x);
            }
            add_subtypes_of_mask(g, ty::LAND, true, false, &mut choices, &mut n);
        } else if t == W::Planeswalker {
            add_subtypes_of_mask(g, ty::PLANESWALKER, true, false, &mut choices, &mut n);
        } else if t == W::CreatureInTargetedDeck {
            let players = g.objs(it, o, D::You);
            for r in players.s() {
                if let Some(p) = r.player() {
                    add_player_creatures(g, p, &mut choices, &mut n);
                }
            }
        } else if t == W::Shared {
            if let Some(dx) = g.o(o, K::TypesFromDefined_) {
                let def = g.defined(dx, it);
                if def.n >= 2 {
                    let mut shared = g.types(def.v[0]) & ty::CARD;
                    for r in &def.v[1..def.n] {
                        shared &= g.types(*r);
                    }
                    add_core_mask(shared & ty::CARD, &mut choices, &mut n);
                }
            }
        }
    } else {
        return Err(crate::state::bug());
    }

    if let Some(ix) = g.o(o, K::InvalidTypes_) {
        remove_invalid(g, ix, &mut choices, &mut n);
    }

    let noted = g.o(o, K::Note_) == Some(1);
    if noted {
        remove_noted(g, it.src, &mut choices, &mut n);
    }

    if n == 0 {
        if g.o(o, K::TypesFromDefined_).is_some() {
            return Ok(());
        }
        return Err(crate::state::bug());
    }

    let players = g.objs(it, o, D::You);
    let random = g.o(o, K::AtRandom_) == Some(1);
    let choose_noted = g.o(o, K::ChooseNoted_) == Some(1);

    for idx in 0..players.n {
        let r = players.v[idx];
        let Some(p) = r.player() else { continue };
        let k = if random {
            g.rnd(n)
        } else {
            g.pick(Qk::Type, p, it, &choices[..n])?
        };
        let choice = choices[k];

        if noted {
            g.rel_add(NOTE, it.src, Ref::of(choice))?;
            if !choose_noted {
                continue;
            }
        }
        g.rel_set(rel::TYPE, it.src, Ref::of(choice))?;
    }
    Ok(())
}
