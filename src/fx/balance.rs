// @fx Balance balance: Valid Zone
use crate::{ir::*, state::*};

/// Cards of player `p` in `zone` that the selector accepts.
fn cards(g: &G, it: &It, p: usize, zone: u8, sel: Ix) -> List {
    let mut out = List::new();
    if zone == zn::BF {
        let base = g.s.ctl[p] & g.live();
        for i in bits(g.select(sel, base, it)) {
            out.push(g.sref(i));
        }
    } else if zone == zn::STACK {
        for k in 0..g.s.nst as usize {
            let x = g.s.st[k];
            if x.k == Ak::Spell && x.ctl as usize == p && g.is(sel, x.id, it) {
                out.push(x.id);
            }
        }
    } else if zone <= zn::EXILE {
        let n = g.s.zn[p][zone as usize] as usize;
        for k in 0..n {
            let e = g.list(zone, p)[k];
            let r = g.now(e);
            if g.is(sel, r, it) {
                out.push(r);
            }
        }
    }
    out
}

pub fn balance(g: &mut G, it: &mut It, o: Ix) -> R {
    // Valid$ defaults to "Card" in Forge; selector 0 matches every card.
    let sel = g.o(o, K::Valid_).unwrap_or(0);
    // Zone$ is an existing key of type `zones` (a bitmask). Forge defaults to Battlefield.
    let zone = match g.o(o, K::Zone_) {
        None => zn::BF,
        Some(m) => {
            let mut z = zn::BF;
            for k in 0..7u8 {
                if m & (1u16 << k) != 0 {
                    z = k;
                    break;
                }
            }
            z
        }
    };

    let ap = g.s.ap as usize;
    let ps = [ap, ap ^ 1];

    let mut valid_cards = [List::new(); 2];
    let mut min = usize::MAX;
    for k in 0..2 {
        let list = cards(g, it, ps[k], zone, sel);
        if list.n < min {
            min = list.n;
        }
        valid_cards[k] = list;
    }

    let mut discards = [List::new(); 2];
    for k in 0..2 {
        let p = ps[k];
        let num = valid_cards[k].n - min;
        if num == 0 {
            continue;
        }
        if zone == zn::HAND {
            discards[k] = g.some_of(Qk::Discard, p, it, &valid_cards[k], num, num)?;
        } else {
            let chosen = g.some_of(Qk::Sac, p, it, &valid_cards[k], num, num)?;
            for r in chosen.s() {
                g.sac(*r, it)?;
            }
        }
    }

    if zone == zn::HAND {
        for k in 0..2 {
            let list = discards[k];
            for r in list.s() {
                g.discard(*r, it)?;
            }
        }
    }

    Ok(())
}
