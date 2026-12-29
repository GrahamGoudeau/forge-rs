// @fx PumpAll pump_all: ValidCards NumAtt NumDef KW Duration Defined RememberPumped Condition ConditionPhases ConditionPlayerTurn AtEOT
// @key ConditionPhases phases
// @key ConditionPlayerTurn bool
// @key AtEOT trigs
use crate::{ir::*, state::*};

/// The condition words the engine's condition() understands.
fn condition_word(g: &G, w: u16, it: &It) -> bool {
    let you = it.ctl as usize;
    match w {
        W::Kicked => it.kick != 0,
        W::PlayerTurn => g.s.ap as usize == you,
        W::NotPlayerTurn => g.s.ap as usize != you,
        W::Threshold => g.list(zn::GY, you).len() >= 7,
        W::Hellbent => g.list(zn::HAND, you).is_empty(),
        W::Metalcraft => (g.s.ctl[you] & g.s.ty[2]).count_ones() >= 3,
        W::Delirium => {
            let mut types = 0u16;
            for e in g.list(zn::GY, you) {
                types |= g.m.faces[g.s.ef[*e as usize] as usize].types;
            }
            (types & 0x1ff).count_ones() >= 4
        }
        _ => false,
    }
}

fn conditions_ok(g: &G, it: &It, o: Ix) -> bool {
    if let Some(w) = g.o(o, K::Condition_) {
        if !condition_word(g, w, it) {
            return false;
        }
    }
    if let Some(v) = g.o(o, K::ConditionPlayerTurn_) {
        let yours = g.s.ap as usize == it.ctl as usize;
        if (v == 1) != yours {
            return false;
        }
    }
    if let Some(m) = g.o(o, K::ConditionPhases_) {
        if (m >> g.s.ph) & 1 == 0 {
            return false;
        }
    }
    true
}

/// Register the delayed trigger described by `trigs`, remembering every card in `list`.
pub fn add_delayed(g: &mut G, it: &It, trigs: Ix, list: &List) -> R {
    if list.n == 0 {
        return Ok(());
    }
    if g.s.nfl as usize >= NFL {
        return Err(Stop::Full);
    }

    let li = g.lki(it.src);
    let face = if li != NOS {
        g.s.face[li]
    } else if it.face != 0 {
        it.face
    } else if it.src.e != 0 {
        g.s.ef[it.src.e as usize]
    } else {
        0
    };

    let e = g.new_ent(face, it.ctl as usize)?;
    g.s.zone[e as usize] = zn::COMMAND;
    let id = g.now(e);

    g.s.ts = g.s.ts.wrapping_add(1);
    let k = g.s.nfl as usize;
    g.s.fl[k] = Fl {
        id,
        src: it.src,
        abs: [0, trigs, 0],
        ctl: it.ctl,
        dur: dur::NEXTEND | dur::ONCE,
        x: it.x,
        ts: g.s.ts,
        turn: g.s.turn,
        ez: 0,
        fz: 0,
    };
    g.s.nfl += 1;

    for &r in list.s() {
        g.rel_add(rel::REM, id, r)?;
    }
    g.dirt();
    Ok(())
}

pub fn pump_all(g: &mut G, it: &mut It, o: Ix) -> R {
    if !conditions_ok(g, it, o) {
        return Ok(());
    }

    let sel = g.o(o, K::ValidCards_).unwrap_or(0);
    let targeted = g.m.ops[o as usize].tgt != 0;
    let defined = g.o(o, K::Defined_).is_some();
    let live = g.live();
    let mut list = List::new();

    if !targeted && !defined {
        for i in bits(g.select(sel, live, it)) {
            list.push(g.sref(i));
        }
    } else if targeted {
        let targets = g.objs(it, o, D::None);
        for r in targets.s() {
            let Some(p) = r.player() else { continue };
            let base = g.s.ctl[p] & live;
            for i in bits(g.select(sel, base, it)) {
                let card = g.sref(i);
                if !list.has(card) {
                    list.push(card);
                }
            }
        }
    } else {
        let d = g.o(o, K::Defined_).unwrap();
        let who = g.defined(d, it);
        for r in who.s() {
            let Some(p) = r.player() else { continue };
            let base = g.s.ctl[p] & live;
            for i in bits(g.select(sel, base, it)) {
                let card = g.sref(i);
                if !list.has(card) {
                    list.push(card);
                }
            }
        }
    }

    let a = g.n(o, K::NumAtt_, it, 0);
    let b = g.n(o, K::NumDef_, it, 0);
    let kw = g.o(o, K::KW_);
    let duration = g.dur(o);
    let remember = g.o(o, K::RememberPumped_).is_some();

    for &r in list.s() {
        if g.bf(r).is_none() {
            continue;
        }
        if a != 0 || b != 0 {
            g.pump(r, a, b, duration, it)?;
        }
        if let Some(k) = kw {
            g.tmp_add(Tmp {
                r,
                k: Tk::Kw,
                dur: duration,
                a: k as i16,
                b: 0,
                ts: 0,
                src: it.src,
                who: it.ctl,
                turn: 0,
            })?;
        }
        if remember {
            g.rel_add(rel::REM, it.src, r)?;
        }
    }

    if let Some(trigs) = g.o(o, K::AtEOT_) {
        add_delayed(g, it, trigs, &list)?;
    }

    Ok(())
}
