// @fx TapOrUntapAll tap_or_untap_all: ValidCards Defined
use crate::{ir::*, state::*};

pub fn tap_or_untap_all(g: &mut G, it: &mut It, o: Ix) -> R {
    let mut cards = List::new();

    if let Some(sel) = g.o(o, K::ValidCards_) {
        let base = g.live();
        let matched = g.select(sel, base, it);
        for i in bits(matched) {
            cards.push(g.sref(i));
        }
    } else {
        let objs = g.objs(it, o, D::SelfCard);
        for j in 0..objs.n {
            let r = objs.v[j];
            if r.some() && r.player().is_none() {
                cards.push(r);
            }
        }
    }

    let targeting = g.m.ops[o as usize].tgt != 0;
    let has_defined = g.o(o, K::Defined_).is_some();
    if targeting || has_defined {
        let players = g.objs(it, o, D::You);
        let mut kept = 0;
        for j in 0..cards.n {
            let r = cards.v[j];
            let controller = g.ctl(r);
            let mut ok = false;
            for k in 0..players.n {
                if let Some(p) = players.v[k].player() {
                    if p == controller {
                        ok = true;
                        break;
                    }
                }
            }
            if ok {
                cards.v[kept] = r;
                kept += 1;
            }
        }
        cards.n = kept;
    }

    let to_tap = g.yes(Qk::Yes, it.ctl as usize, it)?;

    if to_tap {
        for j in 0..cards.n {
            let r = cards.v[j];
            if g.bf(r).is_some() {
                g.tap(r, it)?;
            }
        }
    } else {
        for j in 0..cards.n {
            let r = cards.v[j];
            if g.bf(r).is_some() {
                g.untap(r);
            }
        }
    }

    Ok(())
}
