// @fx SacrificeAll sacrifice_all: Defined ValidCards Controller RememberSacrificed ImprintSacrificed
// @key Controller def
// @key ImprintSacrificed bool
use crate::{ir::*, state::*};

/// Ask each owner, in turn order, to order their own cards before they move to the graveyard.
fn order_by_owners(g: &mut G, l: &List, it: &It) -> R<List> {
    let mut out = List::new();
    let ap = g.s.ap as usize;
    for p in [ap, ap ^ 1] {
        let mut group = List::new();
        for r in l.s() {
            if g.s.own[r.e as usize] as usize == p {
                group.push(*r);
            }
        }
        while group.n > 0 {
            let i = if group.n > 1 {
                let mut opts = [0u16; NLIST];
                for k in 0..group.n {
                    opts[k] = group.v[k].u();
                }
                g.pick(Qk::Order, p, it, &opts[..group.n])?
            } else {
                0
            };
            out.push(group.v[i]);
            group.v.copy_within(i + 1..group.n, i);
            group.n -= 1;
        }
    }
    Ok(out)
}

pub fn sacrifice_all(g: &mut G, it: &mut It, o: Ix) -> R {
    // Forge takes the Defined list first, then clears remembered if RememberSacrificed is present.
    let list = if let Some(d) = g.o(o, K::Defined_) {
        g.defined(d, it)
    } else if let Some(sel) = g.o(o, K::ValidCards_) {
        g.find(1 << zn::BF, sel, it)
    } else {
        let mut l = List::new();
        for i in bits(g.live()) {
            l.push(g.sref(i));
        }
        l
    };

    let remember = g.o(o, K::RememberSacrificed_) == Some(1);
    if remember {
        g.rel_clear(rel::REM, it.src);
    }
    let imprint = g.o(o, K::ImprintSacrificed_) == Some(1);

    let ctrl_def = g.o(o, K::Controller_);
    let controllers = match ctrl_def {
        Some(d) => Some(g.defined(d, it)),
        None => None,
    };

    // canBeSacrificedBy: the card must still be on the battlefield.
    // Then filter by Controller, after the remembered list was (possibly) cleared.
    let mut kept = List::new();
    for r in list.s() {
        let r = *r;
        if g.bf(r).is_none() {
            continue;
        }
        if let Some(cs) = controllers {
            if !cs.has(pl(g.ctl(r))) {
                continue;
            }
        }
        kept.push(r);
    }

    let ordered = order_by_owners(g, &kept, it)?;

    for r in ordered.s() {
        let old = *r;
        let moved = g.sac(old, it)?;
        if moved.some() {
            // Remember the last battlefield state, represented by the pre-move Ref.
            if remember {
                g.rel_add(rel::REM, it.src, old)?;
            }
            if imprint {
                g.rel_add(rel::IMP, it.src, old)?;
            }
        }
    }
    Ok(())
}
