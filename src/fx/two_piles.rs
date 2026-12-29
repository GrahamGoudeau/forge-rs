// @fx TwoPiles two_piles: Zone Defined DefinedCards ValidCards Separator Chooser ChosenPile UnchosenPile RememberChosen KeepRemembered LeftRightPile
// @key Zone zones
// @key Separator def
// @key ChosenPile op
// @key UnchosenPile op
// @key RememberChosen bool
// @key KeepRemembered bool
// @key LeftRightPile bool
use crate::{ir::*, state::*};

fn only_players(_g: &G, raw: &List) -> List {
    let mut out = List::new();
    for r in raw.s() {
        if r.player().is_some() {
            out.push(*r);
        }
    }
    out
}

fn apnap(g: &G, raw: &List) -> List {
    let mut out = List::new();
    let active = g.s.ap as usize;
    for r in raw.s() {
        if r.player() == Some(active) {
            out.push(*r);
        }
    }
    for r in raw.s() {
        if r.player() != Some(active) {
            out.push(*r);
        }
    }
    out
}

fn defined_players(g: &G, d: Ix, it: &It) -> List {
    let raw = g.defined(d, it);
    only_players(g, &raw)
}

fn choose_player(g: &mut G, it: &It, choosers: &List, dflt: usize) -> R<usize> {
    if choosers.n == 0 {
        return Ok(dflt);
    }
    let r = g.one_of(Qk::Player, it.ctl as usize, it, choosers, false)?;
    Ok(r.player().unwrap_or(dflt))
}

fn zone_cards(g: &G, p: usize, z: u8) -> List {
    let mut out = List::new();
    if z == zn::BF {
        for i in bits(g.s.ctl[p] & g.live()) {
            out.push(g.sref(i));
        }
    } else if z == zn::STACK {
        for k in 0..g.s.nst as usize {
            let st = &g.s.st[k];
            if st.k == Ak::Spell && st.ctl as usize == p {
                out.push(st.src);
            }
        }
    } else if z == zn::COMMAND {
        for e in 3..NE {
            if g.s.zone[e] == z && g.s.own[e] as usize == p {
                out.push(Ref { e: e as E, z: g.s.zcc[e] });
            }
        }
    } else {
        for e in g.list(z, p) {
            out.push(g.now(*e));
        }
    }
    out
}

fn valid_cards(g: &G, raw: &List, sel: Option<u16>, it: &It) -> List {
    let mut ctx = *it;
    ctx.ctl = g.ctl(it.src) as u8;

    let mut out = List::new();
    for r in raw.s() {
        if !r.some() || r.player().is_some() {
            continue;
        }
        if let Some(s) = sel {
            if !g.is(s, *r, &ctx) {
                continue;
            }
        }
        out.push(*r);
    }
    out
}

fn run_with_remembered(g: &mut G, it: &It, pile: &List, op: Ix) -> R {
    let src = it.src;

    let mut saved = List::new();
    g.rel_all(rel::REM, src, &mut saved);

    g.rel_clear(rel::REM, src);
    for r in pile.s() {
        g.rel_add(rel::REM, src, *r)?;
    }

    let mut sub = *it;
    g.run(&mut sub, op, it.d)?;

    let mut now = List::new();
    g.rel_all(rel::REM, src, &mut now);

    let mut keep = List::new();
    for r in now.s() {
        if !pile.has(*r) {
            keep.push(*r);
        }
    }

    g.rel_clear(rel::REM, src);
    for r in keep.s() {
        g.rel_add(rel::REM, src, *r)?;
    }
    for r in saved.s() {
        g.rel_add(rel::REM, src, *r)?;
    }
    Ok(())
}

pub fn two_piles(g: &mut G, it: &mut It, o: Ix) -> R {
    let raw = g.objs(it, o, D::You);
    let tps = apnap(g, &only_players(g, &raw));

    let mut separator = g.ctl(it.src);
    if let Some(d) = g.o(o, K::Separator_) {
        let choosers = defined_players(g, d, it);
        if choosers.n > 0 {
            separator = choose_player(g, it, &choosers, separator)?;
        }
    }

    let mut chooser = if tps.n > 0 {
        tps.v[0].player().unwrap_or(it.ctl as usize)
    } else {
        it.ctl as usize
    };
    if let Some(d) = g.o(o, K::Chooser_) {
        let choosers = defined_players(g, d, it);
        if choosers.n > 0 {
            chooser = choose_player(g, it, &choosers, chooser)?;
        }
    }

    let zone = match g.o(o, K::Zone_) {
        Some(m) if m != 0 && (m & (m - 1)) == 0 => m.trailing_zeros() as u8,
        _ => zn::BF,
    };
    let valid = g.o(o, K::ValidCards_);
    let defined_cards = g.o(o, K::DefinedCards_);
    let chosen_op = g.o(o, K::ChosenPile_);
    let unchosen_op = g.o(o, K::UnchosenPile_);
    let remember_chosen = g.o(o, K::RememberChosen_) == Some(1);
    let keep_remembered = g.o(o, K::KeepRemembered_) == Some(1);
    let left_right = g.o(o, K::LeftRightPile_) == Some(1);

    for idx in 0..tps.n {
        let Some(p) = tps.v[idx].player() else { continue };
        if (g.s.lost >> p) & 1 != 0 {
            continue;
        }

        let raw = if let Some(d) = defined_cards {
            g.defined(d, it)
        } else {
            zone_cards(g, p, zone)
        };
        let pool = valid_cards(g, &raw, valid, it);
        let size = pool.n;
        if size == 0 {
            return Ok(());
        }

        let pile1 = g.some_of(Qk::Card, separator, it, &pool, 0, size)?;
        let mut pile2 = List::new();
        for r in pool.s() {
            if !pile1.has(*r) {
                pile2.push(*r);
            }
        }

        let pile1_chosen = if left_right {
            true
        } else {
            g.yes(Qk::Yes, chooser, it)?
        };

        let (chosen, unchosen) = if pile1_chosen {
            (pile1, pile2)
        } else {
            (pile2, pile1)
        };

        if remember_chosen {
            for r in chosen.s() {
                g.rel_add(rel::REM, it.src, *r)?;
            }
        }

        if let Some(op) = chosen_op {
            run_with_remembered(g, it, &chosen, op)?;
        }
        if let Some(op) = unchosen_op {
            run_with_remembered(g, it, &unchosen, op)?;
        }
    }

    if !keep_remembered && !remember_chosen {
        g.rel_clear(rel::REM, it.src);
    }
    Ok(())
}
