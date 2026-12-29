// @fx Endure endure: Num Defined
// @key Num amt
use crate::{ir::*, state::*};

pub fn endure(g: &mut G, it: &mut It, o: Ix) -> R {
    let amount = g.n(o, K::Num_, it, 1);
    if amount < 1 {
        return Ok(());
    }

    let raw = g.objs(it, o, D::SelfCard);
    let ordered = order_by_owners(g, &raw);

    let mut counters = List::new();
    let mut token_players = List::new();

    for r in ordered.s() {
        let c = *r;
        if !c.some() || c.player().is_some() {
            continue;
        }

        let who = g.ctl(c);
        let can_counter = g.bf(c).is_some();

        let put_counters = if can_counter {
            g.yes(Qk::Yes, who, it)?
        } else {
            false
        };

        if put_counters {
            counters.push(c);
        } else {
            token_players.push(pl(who));
        }
    }

    for c in counters.s() {
        let who = g.ctl(*c);
        let mut ctx = *it;
        ctx.ctl = who as u8;
        g.ctr_add(*c, ck::P1, amount, &ctx)?;
    }

    for p in token_players.s() {
        if let Some(who) = p.player() {
            make_spirit(g, who, amount, it)?;
        }
    }

    Ok(())
}

fn order_by_owners(g: &G, l: &List) -> List {
    let mut out = List::new();
    let ap = g.s.ap as usize;

    for step in 0..2 {
        let owner = (ap + step) & 1;
        for r in l.s() {
            if !r.some() || r.player().is_some() {
                continue;
            }
            if g.s.own[r.e as usize] as usize == owner {
                out.push(*r);
            }
        }
    }

    out
}

fn make_spirit(g: &mut G, who: usize, amount: i32, it: &It) -> R<Ref> {
    let face = pick_face(g);
    let f = g.m.faces[face as usize];

    let token = g.token(face, who, it)?;
    if !token.some() {
        return Ok(NO);
    }

    let a = amount.clamp(1, i16::MAX as i32) as i16;
    g.tmp_add(Tmp {
        r: token,
        k: Tk::SetPT,
        dur: dur::PERM,
        a,
        b: a,
        ts: 0,
        turn: 0,
        src: it.src,
        who: it.ctl,
    })?;

    if f.color != 1 || f.kw & kw::DEVOID != 0 {
        g.tmp_add(Tmp {
            r: token,
            k: Tk::Color,
            dur: dur::PERM,
            a: 1,
            b: 1,
            ts: 0,
            turn: 0,
            src: it.src,
            who: it.ctl,
        })?;
    }

    if f.types & ty::CREATURE == 0 {
        if let Some(l) = creature_type_list(g) {
            g.tmp_add(Tmp {
                r: token,
                k: Tk::Types,
                dur: dur::PERM,
                a: l as i16,
                b: 0,
                ts: 0,
                turn: 0,
                src: it.src,
                who: it.ctl,
            })?;
        }
    }

    Ok(token)
}

/// Find the compiled face of the white X/X Spirit token. Prefer a token face,
/// then a creature, white, variable P/T, and zero base P/T (the characteristics
/// of w_x_x_spirit). If it was not compiled, use the closest available face.
fn pick_face(g: &G) -> Ix {
    let mut best: Ix = 0;
    let mut score: i32 = -1;

    for (i, f) in g.m.faces.iter().enumerate() {
        if i == 0 {
            continue;
        }

        let mut s = 0i32;
        if f.flags & ff::TOKEN != 0 {
            s += 1000;
        }
        if f.types & ty::CREATURE != 0 {
            s += 100;
        }
        if f.color == 1 {
            s += 10;
        }
        if f.flags & ff::PTX != 0 {
            s += 5;
        }
        if f.p == 0 && f.t == 0 {
            s += 1;
        }

        if s > score {
            score = s;
            best = i as Ix;
        }
    }

    best
}

fn creature_type_list(g: &G) -> Option<Ix> {
    let ls = &g.m.lists;
    let mut any = None;

    for i in 0..ls.len() {
        let n = ls[i] as usize;
        if n == 0 || i + 1 + n > ls.len() {
            continue;
        }

        if n == 1 && ls[i + 1] == ty::CREATURE {
            return Some(i as Ix);
        }

        if any.is_none() && ls[i + 1] & ty::CREATURE != 0 {
            any = Some(i as Ix);
        }
    }

    any
}
