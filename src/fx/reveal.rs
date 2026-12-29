// @fx Reveal reveal: AnyNumber Defined NumCards Optional Random RememberRevealed RevealAllValid RevealDefined RevealValid
// @key RevealAllValid sel
// @key RevealDefined def
use crate::{ir::*, state::*};

pub fn reveal(g: &mut G, it: &mut It, o: Ix) -> R {
    let any_number = g.o(o, K::AnyNumber_) == Some(1);
    let optional = g.o(o, K::Optional_) == Some(1);
    let mut cnt = g.n(o, K::NumCards_, it, 1);
    let remember = g.o(o, K::RememberRevealed_) == Some(1);
    let players = g.objs(it, o, D::You);

    for r in players.s() {
        let Some(p) = r.player() else { continue; };
        if g.list(zn::HAND, p).is_empty() { continue; }

        let mut revealed = List::new();

        if g.o(o, K::Random_) == Some(1) {
            let mut valid = hand_all(g, p);
            if let Some(sel) = g.o(o, K::RevealValid_) {
                valid = hand_valid(g, p, it, sel);
            }
            if valid.n == 0 { continue; }

            let num = if cnt <= 0 {
                0
            } else if cnt as usize > valid.n {
                valid.n
            } else {
                cnt as usize
            };
            for _ in 0..num {
                let i = g.rnd(valid.n);
                revealed.push(valid.v[i]);
                valid.v.copy_within(i + 1..valid.n, i);
                valid.n -= 1;
            }
        } else if let Some(d) = g.o(o, K::RevealDefined_) {
            let l = g.defined(d, it);
            for x in l.s() {
                if x.some() && x.player().is_none() {
                    revealed.push(*x);
                }
            }
        } else if let Some(sel) = g.o(o, K::RevealAllValid_) {
            revealed = hand_valid(g, p, it, sel);
        } else {
            let mut valid = hand_all(g, p);
            if let Some(sel) = g.o(o, K::RevealValid_) {
                valid = hand_valid(g, p, it, sel);
            }
            if valid.n == 0 { continue; }

            let size = valid.n as i32;
            if cnt > size { cnt = size; }
            let mut min = cnt.max(0) as usize;
            let mut max = cnt.max(0) as usize;
            if any_number {
                min = 0;
                max = valid.n;
                cnt = size;
            } else if optional {
                min = 0;
            }
            revealed = g.some_of(Qk::Card, p, it, &valid, min, max)?;
        }

        if remember {
            for x in revealed.s() {
                if x.some() {
                    g.rel_add(rel::REM, it.src, *x)?;
                }
            }
        }
    }
    Ok(())
}

fn hand_all(g: &G, p: usize) -> List {
    let mut l = List::new();
    for e in g.list(zn::HAND, p) {
        l.push(g.now(*e));
    }
    l
}

fn hand_valid(g: &G, p: usize, it: &It, sel: Ix) -> List {
    let mut l = List::new();
    let mut ctx = *it;
    ctx.ctl = p as u8;
    for e in g.list(zn::HAND, p) {
        let r = g.now(*e);
        if g.is(sel, r, &ctx) {
            l.push(r);
        }
    }
    l
}
