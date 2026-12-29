// @fx PutCounterAll put_counter_all: ValidCards CounterType CounterNum ValidZone ValidCards2 CounterType2 CounterNum2 ValidZone2 Condition ConditionPhases ConditionPlayerTurn RememberPut RememberAmount
// @key ValidCards sel
// @key CounterNum amt
// @key ValidZone zones
// @key ValidCards2 sel
// @key CounterType2 ctr
// @key CounterNum2 amt
// @key ValidZone2 zones
use crate::{ir::*, state::*};

/// All cards accepted by `sel` in `zone`. The command zone has no zone list in
/// the state, so it is scanned by entity id.
fn cards_in_zone(g: &G, zone: u8, sel: Ix, it: &It) -> List {
    if zone == zn::COMMAND {
        let mut l = List::new();
        let s = &g.s;
        for e in 3..NE {
            if s.zone[e] == zn::COMMAND {
                let r = g.now(e as E);
                if g.is(sel, r, it) {
                    l.push(r);
                }
            }
        }
        l
    } else {
        g.find(1u8 << zone, sel, it)
    }
}

/// The first player among this step's targets, as Forge's
/// `Targets.getFirstTargetedPlayer()` would find it.
fn first_targeted_player(it: &It) -> Option<usize> {
    for k in 0..it.nt as usize {
        if it.td[k] == it.d {
            if let Some(p) = it.t[k].player() {
                return Some(p);
            }
        }
    }
    None
}

fn controlled_by(g: &G, cards: &List, p: usize) -> List {
    let mut out = List::new();
    for r in cards.s() {
        if g.ctl(*r) == p {
            out.push(*r);
        }
    }
    out
}

/// Words allowed in an effect's `Condition$`.
fn condition_word_holds(g: &G, it: &It, w: u16) -> bool {
    let p = it.ctl as usize;
    match w {
        W::Kicked => it.kick != 0,
        W::PlayerTurn => g.s.ap as usize == p,
        W::NotPlayerTurn => g.s.ap as usize != p,
        W::Threshold => g.list(zn::GY, p).len() >= 7,
        W::Hellbent => g.list(zn::HAND, p).is_empty(),
        W::Metalcraft => {
            (g.s.ctl[p] & g.s.ty[2] & g.live()).count_ones() >= 3
        }
        W::Delirium => {
            let mut types = 0u16;
            for e in g.list(zn::GY, p) {
                types |= g.m.faces[g.s.ef[*e as usize] as usize].types;
            }
            (types & 0x1ff).count_ones() >= 4
        }
        _ => false,
    }
}

/// Conditions carried by the effect step itself. Some are already checked by
/// `G::cond`; these are the additional resolution conditions used by Forge.
fn conditions_hold(g: &G, it: &It, o: Ix) -> bool {
    if let Some(w) = g.o(o, K::Condition_) {
        if !condition_word_holds(g, it, w) {
            return false;
        }
    }
    if let Some(mask) = g.o(o, K::ConditionPhases_) {
        let ph = g.s.ph as usize;
        if ph >= 16 || mask & (1u16 << ph) == 0 {
            return false;
        }
    }
    if g.o(o, K::ConditionPlayerTurn_) == Some(1)
        && g.s.ap as usize != it.ctl as usize
    {
        return false;
    }
    true
}

/// Record counters actually put on `r`, for `RememberPut$` and
/// `RememberAmount$`.
fn note_counters(g: &mut G, it: &It, o: Ix, r: Ref, n: i32) -> R {
    if n <= 0 {
        return Ok(());
    }
    if g.o(o, K::RememberPut_) == Some(1) {
        g.rel_add(rel::REM, it.src, r)?;
    }
    if g.o(o, K::RememberAmount_) == Some(1) {
        let v = n.clamp(0, i16::MAX as i32) as u16;
        g.rel_set(rel::NUM, it.src, Ref::of(v))?;
    }
    Ok(())
}

pub fn put_counter_all(g: &mut G, it: &mut It, o: Ix) -> R {
    if !conditions_hold(g, it, o) {
        return Ok(());
    }

    let Some(ct) = g.o(o, K::CounterType_) else {
        return Err(Stop::Bug);
    };
    let ctype = ct as u8;
    let amount = g.n(o, K::CounterNum_, it, 1);

    // Forge returns before looking at the cards or the second counter at all.
    if amount <= 0 {
        return Ok(());
    }

    let Some(valid) = g.o(o, K::ValidCards_) else {
        return Err(Stop::Bug);
    };
    let zone = match g.o(o, K::ValidZone_) {
        Some(z) if z.count_ones() == 1 => z.trailing_zeros() as u8,
        Some(_) => return Err(Stop::Bug),
        None => zn::BF,
    };

    let targeting = g.m.ops[o as usize].tgt != 0;
    let tplayer = if targeting {
        first_targeted_player(it)
    } else {
        None
    };

    let mut cards1 = cards_in_zone(g, zone, valid, it);
    if targeting {
        cards1 = match tplayer {
            Some(p) => controlled_by(g, &cards1, p),
            None => List::new(),
        };
    }

    // Forge collects both batches in a GameEntityCounterTable and applies
    // them only at the end, so the first batch cannot affect the second
    // batch's card selection or amount calculation.
    let mut cards2 = cards1;
    let mut ctype2 = ctype;
    let mut amount2 = 0;
    let mut add_second = false;

    let has_second = g.o(o, K::ValidCards2_).is_some()
        || g.o(o, K::CounterType2_).is_some()
        || g.o(o, K::CounterNum2_).is_some();

    if has_second {
        ctype2 = match g.o(o, K::CounterType2_) {
            Some(t) => t as u8,
            None => ctype,
        };
        let zone2 = match g.o(o, K::ValidZone2_) {
            Some(z) if z.count_ones() == 1 => z.trailing_zeros() as u8,
            Some(_) => return Err(Stop::Bug),
            None => zone,
        };

        if let Some(valid2) = g.o(o, K::ValidCards2_) {
            cards2 = cards_in_zone(g, zone2, valid2, it);
            if targeting {
                cards2 = match tplayer {
                    Some(p) => controlled_by(g, &cards2, p),
                    None => List::new(),
                };
            }
        }

        amount2 = match g.o(o, K::CounterNum2_) {
            Some(a) => g.amt(a, it),
            None => amount,
        };
        add_second = amount2 > 0;
    }

    for r in cards1.s() {
        g.ctr_add(*r, ctype, amount, it)?;
        note_counters(g, it, o, *r, amount)?;
    }

    if add_second {
        for r in cards2.s() {
            g.ctr_add(*r, ctype2, amount2, it)?;
            note_counters(g, it, o, *r, amount2)?;
        }
    }

    Ok(())
}
