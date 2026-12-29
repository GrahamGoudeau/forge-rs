// @fx Mill mill: NumCards Defined ForgetOtherRemembered Optional RememberMilled Imprint Condition
// @key ForgetOtherRemembered bool
// @key Optional bool
// @key RememberMilled bool
// @key Imprint bool
use crate::{ir::*, state::*};

fn cond_word(g: &G, w: u16, it: &It) -> bool {
    let you = it.ctl as usize;
    match w {
        W::Kicked => it.kick != 0,
        W::PlayerTurn => g.s.ap as usize == you,
        W::NotPlayerTurn => g.s.ap as usize != you,
        W::Threshold => g.list(zn::GY, you).len() >= 7,
        W::Hellbent => g.list(zn::HAND, you).is_empty(),
        W::Metalcraft => (g.s.ctl[you] & g.s.ty[2]).count_ones() >= 3,
        W::Delirium => {
            let t = g.list(zn::GY, you).iter().fold(0u16, |t, e| {
                t | g.m.faces[g.s.ef[*e as usize] as usize].types
            });
            (t & 0x1ff).count_ones() >= 4
        }
        _ => false,
    }
}

pub fn mill(g: &mut G, it: &mut It, o: Ix) -> R {
    if let Some(w) = g.o(o, K::Condition_) {
        if !cond_word(g, w, it) {
            return Ok(());
        }
    }

    let n = g.n(o, K::NumCards_, it, 1);
    if n <= 0 {
        return Ok(());
    }

    if g.o(o, K::ForgetOtherRemembered_) == Some(1) {
        g.rel_clear(rel::REM, it.src);
    }

    let found = g.objs(it, o, D::You);
    let mut millers = List::new();
    for p in [g.s.ap as usize, (g.s.ap as usize) ^ 1] {
        let r = pl(p);
        if found.has(r) && !millers.has(r) {
            millers.push(r);
        }
    }

    if g.o(o, K::Optional_) == Some(1) {
        let mut keep = List::new();
        for r in millers.s() {
            let Some(p) = r.player() else { continue };
            let lib = g.list(zn::LIB, p).len() as i32;
            if n > lib || !g.yes(Qk::Yes, p, it)? {
                continue;
            }
            keep.push(*r);
        }
        millers = keep;
    }

    let remember = g.o(o, K::RememberMilled_) == Some(1);
    let imprint = g.o(o, K::Imprint_) == Some(1);

    for r in millers.s() {
        let Some(p) = r.player() else { continue };
        let milled = g.mill(p, n as usize, it)?;
        if remember {
            for x in milled.s() {
                g.rel_add(rel::REM, it.src, *x)?;
            }
        }
        if imprint {
            for x in milled.s() {
                g.rel_add(rel::IMP, it.src, *x)?;
            }
        }
    }

    Ok(())
}
