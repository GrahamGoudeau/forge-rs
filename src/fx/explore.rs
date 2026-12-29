// @fx Explore explore: Defined Num
// @key Num amt
use crate::{ir::*, state::*};

/// Explore: reveal the top card, put it into hand if it is a land; otherwise
/// optionally put it into the graveyard and put a +1/+1 counter on the
/// exploring creature if it is still on the battlefield.
pub fn explore(g: &mut G, it: &mut It, o: Ix) -> R {
    let amount = g.n(o, K::Num_, it, 1);

    // The objects that explore: targets if this step targets, otherwise
    // Defined$, otherwise the source itself. Only cards can explore.
    let objs = g.objs(it, o, D::SelfCard);
    let mut groups = [List::new(), List::new()];
    for k in 0..objs.n {
        let r = objs.v[k];
        if r.some() && r.player().is_none() {
            let p = g.ctl(r) & 1;
            groups[p].push(r);
        }
    }

    // Order cards controlled by the same player, in active-player-first order.
    let mut ordered = List::new();
    let ap = g.s.ap as usize & 1;
    for p in [ap, ap ^ 1] {
        let mut rest = groups[p];
        while rest.n > 0 {
            let r = g.one_of(Qk::Order, p, it, &rest, false)?;
            if !r.some() {
                break;
            }
            ordered.push(r);
            let mut i = 0;
            while i < rest.n && rest.v[i] != r {
                i += 1;
            }
            if i < rest.n {
                rest.v.copy_within(i + 1..rest.n, i);
                rest.n -= 1;
            }
        }
    }

    for k in 0..ordered.n {
        let c = ordered.v[k];
        let pl = g.ctl(c) & 1;
        for _ in 0..amount.max(0) {
            let top = g.top(pl, 1)?;
            let r = if top.n > 0 { top.v[0] } else { NO };
            let mut revealed_land = false;

            if r.some() {
                if g.types(r) & ty::LAND != 0 {
                    g.mv(r, zn::HAND, it)?;
                    revealed_land = true;
                } else if g.yes(Qk::Yes, pl, it)? {
                    g.mv(r, zn::GY, it)?;
                }
            }

            if !revealed_land && g.bf(c).is_some() {
                let mut ct = *it;
                ct.ctl = pl as u8;
                g.ctr_add(c, ck::P1, 1, &ct)?;
            }
        }
    }

    Ok(())
}
