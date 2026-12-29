// @fx Clash clash: WinSubAbility OtherwiseSubAbility Defined RememberClasher
// @key WinSubAbility op
// @key OtherwiseSubAbility op
// @key RememberClasher bool
use crate::{ir::*, state::*};

pub fn clash(g: &mut G, it: &mut It, o: Ix) -> R {
    let player = g.ctl(it.src);

    let opponent = match g.o(o, K::Defined_) {
        Some(d) => {
            let l = g.defined(d, it);
            match l.s().first().copied() {
                Some(r) => match r.player() {
                    Some(p) => p,
                    None if r.some() => g.ctl(r),
                    None => return Ok(()),
                },
                None => return Ok(()),
            }
        }
        None => {
            let mut l = List::new();
            l.push(pl(player ^ 1));
            let r = g.one_of(Qk::Player, it.ctl as usize, it, &l, false)?;
            match r.player() {
                Some(p) => p,
                None => return Ok(()),
            }
        }
    };

    if g.o(o, K::RememberClasher_).is_some() {
        g.rel_add(rel::REM, it.src, pl(opponent))?;
    }

    let pcard = if g.list(zn::LIB, player).is_empty() {
        NO
    } else {
        g.top(player, 1)?.v[0]
    };
    let ocard = if g.list(zn::LIB, opponent).is_empty() {
        NO
    } else {
        g.top(opponent, 1)?.v[0]
    };

    let pcmc = if pcard.some() { g.cmc(pcard) } else { -1 };
    let ocmc = if ocard.some() { g.cmc(ocard) } else { -1 };

    let winner = if pcmc == ocmc {
        None
    } else if pcmc > ocmc {
        Some(player)
    } else {
        Some(opponent)
    };

    if pcard.some() {
        let on_top = g.yes(Qk::Yes, player, it)?;
        put_library(g, player, pcard, on_top)?;
    }
    if ocard.some() {
        let on_top = g.yes(Qk::Yes, opponent, it)?;
        put_library(g, opponent, ocard, on_top)?;
    }

    let sub = if winner == Some(player) {
        g.o(o, K::WinSubAbility_)
    } else {
        g.o(o, K::OtherwiseSubAbility_)
    };
    if let Some(op) = sub {
        let mut sub_it = *it;
        let d = it.d.saturating_add(1);
        g.run(&mut sub_it, op, d)?;
    }
    Ok(())
}

fn put_library(g: &mut G, p: usize, r: Ref, top: bool) -> R {
    if !g.cur(r) {
        return Ok(());
    }
    if !g.list(zn::LIB, p).iter().any(|e| *e == r.e) {
        return Ok(());
    }

    g.zdel(zn::LIB, p, r.e);
    if top {
        g.zadd(zn::LIB, p, r.e, usize::MAX)?;
        g.s.kn[p] = g.s.kn[p].saturating_add(1);
    } else {
        g.zadd(zn::LIB, p, r.e, 0)?;
        g.s.kb[p] = g.s.kb[p].saturating_add(1);
    }
    g.touch();
    Ok(())
}
