// @fx Scry scry: ScryNum Defined Optional ConditionPlayerTurn Condition ConditionPhases
// @key ScryNum amt
// @key Optional bool
use crate::{ir::*, state::*};

pub fn scry(g: &mut G, it: &mut It, o: Ix) -> R {
    if !conditions_ok(g, o, it) {
        return Ok(());
    }

    let num = g.n(o, K::ScryNum_, it, 1);
    let optional = g.o(o, K::Optional_) == Some(1);

    let targets = g.objs(it, o, D::You);
    let mut players = List::new();
    let ap = g.s.ap as usize;
    for p in [ap, ap ^ 1] {
        for r in targets.s() {
            if r.player() == Some(p) {
                players.push(pl(p));
                break;
            }
        }
    }

    let mut chosen = List::new();
    for r in players.s() {
        let Some(p) = r.player() else { continue; };
        if g.s.over != 0 || (g.s.lost >> p) & 1 != 0 {
            continue;
        }
        if optional && !g.yes(Qk::Yes, p, it)? {
            continue;
        }
        chosen.push(*r);
    }

    for r in chosen.s() {
        if let Some(p) = r.player() {
            scry_one(g, it, p, num)?;
        }
    }
    Ok(())
}

fn conditions_ok(g: &G, o: Ix, it: &It) -> bool {
    if let Some(v) = g.o(o, K::ConditionPlayerTurn_) {
        let my_turn = g.s.ap as usize == it.ctl as usize;
        if my_turn != (v != 0) {
            return false;
        }
    }
    if let Some(m) = g.o(o, K::ConditionPhases_) {
        if ((m >> g.s.ph) & 1) == 0 {
            return false;
        }
    }
    if let Some(w) = g.o(o, K::Condition_) {
        if !condition_word(g, w, it) {
            return false;
        }
    }
    true
}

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
            let mut t = 0u16;
            for e in g.list(zn::GY, you) {
                t |= g.m.faces[g.s.ef[*e as usize] as usize].types;
            }
            (t & 0x1ff).count_ones() >= 4
        }
        _ => false,
    }
}

fn scry_one(g: &mut G, it: &It, p: usize, num: i32) -> R {
    if num <= 0 {
        return Ok(());
    }

    // Top-first.
    let cards = g.top(p, num as usize)?;
    if cards.n == 0 {
        return Ok(());
    }

    // Any number of the looked-at cards may be put on the bottom. The order in
    // which they are chosen is their order within the bottom group.
    let bottom = g.some_of(Qk::Scry, p, it, &cards, 0, cards.n)?;

    let mut remaining = List::new();
    for k in 0..cards.n {
        if !bottom.has(cards.v[k]) {
            remaining.push(cards.v[k]);
        }
    }

    // Choose the order of the cards that remain on top, topmost first.
    let mut order = List::new();
    let mut pool = remaining;
    while pool.n > 0 {
        let r = g.one_of(Qk::Top, p, it, &pool, false)?;
        if !r.some() {
            return Err(crate::state::bug());
        }
        order.push(r);
        let mut i = 0;
        while i < pool.n && pool.v[i] != r {
            i += 1;
        }
        if i >= pool.n {
            return Err(crate::state::bug());
        }
        pool.v.copy_within(i + 1..pool.n, i);
        pool.n -= 1;
    }

    let mut same = order.n == remaining.n;
    if same {
        for k in 0..order.n {
            if order.v[k] != remaining.v[k] {
                same = false;
                break;
            }
        }
    }

    // Reorder within the library without creating new objects or zone-change
    // events. Inserting at the bottom in chosen order leaves the first chosen
    // above the later ones, matching top-to-bottom order of the bottom group.
    let mut changed = false;
    for k in 0..bottom.n {
        let r = bottom.v[k];
        g.zdel(zn::LIB, p, r.e);
        g.zadd(zn::LIB, p, r.e, 0)?;
        g.s.kb[p] += 1;
        changed = true;
    }

    // Reorder the cards that remain on top, topmost first in the desired order.
    if !same {
        for k in 0..remaining.n {
            g.zdel(zn::LIB, p, remaining.v[k].e);
        }
        let mut k = order.n;
        while k > 0 {
            k -= 1;
            g.zadd(zn::LIB, p, order.v[k].e, usize::MAX)?;
            g.s.kn[p] += 1;
        }
        changed = true;
    }

    if changed {
        g.touch();
    }

    Ok(())
}
