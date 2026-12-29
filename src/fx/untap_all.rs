// @fx UntapAll untap_all: ValidCards Defined RememberUntapped
// @key ValidCards sel
// @key RememberUntapped bool
use crate::{ir::*, state::*};

/// Untap every battlefield card matching ValidCards (or the battlefield cards of
/// Defined/targeted players when either is present).
pub fn untap_all(g: &mut G, it: &mut It, o: Ix) -> R {
    let has_defined = g.o(o, K::Defined_).is_some();
    let targets = g.m.ops[o as usize].tgt != 0;
    let mut base: B;

    if !targets && !has_defined {
        // No targeting and no Defined: every battlefield card.
        base = g.live();
    } else {
        // getDefinedPlayersOrTargeted(sa).getCardsIn(ZoneType.Battlefield)
        base = 0;
        let objs = if let Some(d) = g.o(o, K::Defined_) {
            g.defined(d, it)
        } else {
            let mut l = List::new();
            for k in 0..it.nt as usize {
                if it.td[k] == it.d && it.t[k].some() {
                    l.push(it.t[k]);
                }
            }
            l
        };
        for r in objs.s() {
            if let Some(p) = r.player() {
                base |= g.s.ctl[p] & g.live();
            }
        }
    }

    if let Some(sel) = g.o(o, K::ValidCards_) {
        base = g.select(sel, base, it);
    }

    let remember = g.o(o, K::RememberUntapped_) == Some(1);

    for i in bits(base) {
        let r = g.sref(i);
        if g.untap(r) && remember {
            g.rel_add(rel::REM, it.src, r)?;
        }
    }

    Ok(())
}
