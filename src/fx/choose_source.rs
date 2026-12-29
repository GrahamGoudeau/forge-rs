// @fx ChooseSource choose_source: Amount RememberChosen
// @key RememberChosen bool
use crate::{ir::*, state::*};

fn push_source(g: &G, l: &mut List, r: Ref) {
    let _ = g;
    if r.some() && !l.has(r) {
        l.push(r);
    }
}

fn remove_source(g: &G, l: &mut List, r: Ref) {
    let _ = g;
    if let Some(i) = l.s().iter().position(|x| *x == r) {
        for j in i + 1..l.n {
            l.v[j - 1] = l.v[j];
        }
        l.n -= 1;
    }
}

pub fn choose_source(g: &mut G, it: &mut It, o: Ix) -> R {
    let mut pool = List::new();

    // Permanent cards on the battlefield.
    for i in bits(g.live()) {
        push_source(g, &mut pool, g.sref(i));
    }

    // Source cards of objects and abilities on the stack.
    let nst = g.s.nst as usize;
    for k in 0..nst {
        let r = g.s.st[k].src;
        if r.some() && r.player().is_none() {
            push_source(g, &mut pool, r);
        }
    }

    // Cards referenced by objects on the stack: triggering/replacing objects and the first card target.
    for k in 0..nst {
        let x = g.s.st[k];
        for j in 0..5 {
            let r = x.ev[j];
            if r.some() && r.player().is_none() {
                push_source(g, &mut pool, r);
            }
        }
        for j in 0..x.nt as usize {
            let r = x.t[j];
            if r.some() && r.player().is_none() {
                push_source(g, &mut pool, r);
                break;
            }
        }
    }

    // Face-up cards in the command zone.
    for e in 3..NE {
        if g.s.zone[e] == zn::COMMAND && g.s.ef[e] != 0 {
            let r = Ref { e: e as E, z: g.s.zcc[e] };
            push_source(g, &mut pool, r);
        }
    }

    if pool.n == 0 {
        return Ok(());
    }

    let amount = g.n(o, K::Amount_, it, 1);
    let remember = g.o(o, K::RememberChosen_) == Some(1);

    // getTargetPlayers: targets of this step when it targets, otherwise Defined$/You.
    let actors = g.objs(it, o, D::You);
    let mut who = List::new();
    for r in actors.s() {
        if let Some(p) = (*r).player() {
            let pr = pl(p);
            if !who.has(pr) {
                who.push(pr);
            }
        }
    }

    // sortAPNAP: with two players, the active player goes first.
    if who.n == 2 && who.v[0].player() != Some(g.s.ap as usize) {
        let t = who.v[0];
        who.v[0] = who.v[1];
        who.v[1] = t;
    }

    let mut wi = 0usize;
    while wi < who.n {
        if let Some(p) = who.v[wi].player() {
            if g.s.lost >> p & 1 == 0 {
                let mut chosen = List::new();
                let mut i = 0i32;
                while i < amount && pool.n > 0 {
                    let r = g.one_of(Qk::Card, p, it, &pool, false)?;
                    if !r.some() {
                        break;
                    }
                    chosen.push(r);
                    remove_source(g, &mut pool, r);
                    i += 1;
                }

                // host.setChosenCards(chosen)
                g.rel_clear(rel::CHC, it.src);
                for r in chosen.s() {
                    g.rel_add(rel::CHC, it.src, *r)?;
                }

                if remember {
                    for r in chosen.s() {
                        g.rel_add(rel::REM, it.src, *r)?;
                    }
                }
            }
        }
        wi += 1;
    }

    Ok(())
}
