// @fx Surveil surveil: Amount Optional Condition RememberMoved RememberKept Defined
// @key Optional bool
// @key RememberMoved bool
// @key RememberKept bool
use crate::{ir::*, state::*};

pub fn surveil(g: &mut G, it: &mut It, o: Ix) -> R {
    if let Some(w) = g.o(o, K::Condition_) {
        if !condition_word(g, it, w) {
            return Ok(());
        }
    }

    let num = g.n(o, K::Amount_, it, 1);
    if num <= 0 {
        return Ok(());
    }

    let optional = g.o(o, K::Optional_) == Some(1);
    let remember_moved = g.o(o, K::RememberMoved_) == Some(1);
    let remember_kept = g.o(o, K::RememberKept_) == Some(1);

    let players = g.objs(it, o, D::You);
    for pr in players.s() {
        let Some(p) = pr.player() else { continue };

        if optional && !g.yes(Qk::Yes, p, it)? {
            continue;
        }

        let top = g.top(p, num as usize)?;
        if top.n == 0 {
            continue;
        }

        // Choose any number of the looked-at cards to put into the graveyard.
        let grave = g.some_of(Qk::Surveil, p, it, &top, 0, top.n)?;

        if grave.n > 0 {
            for r in top.s() {
                if !grave.has(*r) {
                    continue;
                }
                let nr = g.mv(*r, zn::GY, it)?;
                if remember_moved && nr.some() {
                    g.rel_add(rel::REM, it.src, nr)?;
                }
            }
        }

        // Everything still in the library among the looked-at cards stays on top.
        let mut kept = List::new();
        for r in top.s() {
            if g.cur(*r) && g.s.zone[r.e as usize] == zn::LIB {
                kept.push(*r);
            }
        }

        let kept = arrange_top(g, p, kept, it)?;

        if remember_kept {
            for r in kept.s() {
                g.rel_add(rel::REM, it.src, *r)?;
            }
        }
    }

    Ok(())
}

/// The words the engine accepts for `Condition$`.
fn condition_word(g: &G, it: &It, w: u16) -> bool {
    let you = it.ctl as usize;
    if w == W::Kicked {
        it.kick != 0
    } else if w == W::PlayerTurn {
        g.s.ap as usize == you
    } else if w == W::NotPlayerTurn {
        g.s.ap as usize != you
    } else if w == W::Threshold {
        g.list(zn::GY, you).len() >= 7
    } else if w == W::Hellbent {
        g.list(zn::HAND, you).is_empty()
    } else if w == W::Metalcraft {
        (g.s.ctl[you] & g.s.ty[2]).count_ones() >= 3
    } else if w == W::Delirium {
        let mut types = 0u16;
        for e in g.list(zn::GY, you) {
            types |= g.m.faces[g.s.ef[*e as usize] as usize].types;
        }
        (types & 0x1ff).count_ones() >= 4
    } else {
        false
    }
}

/// Ask for the top-to-bottom order of these cards and place them at the top of the library.
fn arrange_top(g: &mut G, p: usize, kept: List, it: &It) -> R<List> {
    if kept.n < 2 {
        return Ok(kept);
    }

    let mut rest = kept;
    let mut order = List::new();
    while rest.n > 0 {
        let r = g.one_of(Qk::Order, p, it, &rest, false)?;
        let Some(i) = rest.s().iter().position(|x| *x == r) else {
            return Err(crate::state::bug());
        };
        order.push(r);
        rest.v.copy_within(i + 1..rest.n, i);
        rest.n -= 1;
    }

    let len = g.list(zn::LIB, p).len();
    if order.n > len {
        return Err(crate::state::bug());
    }
    let base = g.zbase(zn::LIB, p) + len - order.n;
    let n = order.n;
    for i in 0..n {
        // order is top first; the library stores cards bottom to top.
        g.s.zs[base + n - 1 - i] = order.v[i].e;
    }
    g.touch();

    Ok(order)
}
