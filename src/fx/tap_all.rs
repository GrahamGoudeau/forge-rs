// @fx TapAll tap_all: ValidCards Defined RememberTapped
// @key ValidCards sel
// @key RememberTapped bool
use crate::{ir::*, state::*};

/// Tap every battlefield permanent accepted by `ValidCards`.
pub fn tap_all(g: &mut G, it: &mut It, o: Ix) -> R {
    let remember_tapped = g.o(o, K::RememberTapped_) == Some(1);
    if remember_tapped {
        g.rel_clear(rel::REM, it.src);
    }

    let targeted = g.m.ops[o as usize].tgt != 0;
    let has_defined = g.o(o, K::Defined_).is_some();

    let mut base: B = 0;
    if !targeted && !has_defined {
        base = g.live();
    } else {
        let players = g.objs(it, o, D::You);
        for r in players.s() {
            if let Some(p) = r.player() {
                base |= g.s.ctl[p];
            }
        }
        base &= g.live();
    }

    let sel = g.o(o, K::ValidCards_).unwrap_or(0);
    let slots = g.select(sel, base, it);

    for i in bits(slots) {
        let c = g.sref(i);
        if remember_tapped {
            g.rel_add(rel::REM, it.src, c)?;
        }
        g.tap(c, it)?;
    }

    Ok(())
}
