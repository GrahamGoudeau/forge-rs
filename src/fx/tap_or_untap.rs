// @fx TapOrUntap tap_or_untap: Defined Tapper Toggle
// @key Tapper def
// @key Toggle bool
use crate::{ir::*, state::*};

pub fn tap_or_untap(g: &mut G, it: &mut It, o: Ix) -> R {
    let mut tapper = it.ctl as usize;
    if let Some(d) = g.o(o, K::Tapper_) {
        if let Some(r) = g.defined(d, it).s().first().copied() {
            if let Some(p) = r.player() {
                tapper = p;
            }
        }
    }

    let toggle = g.o(o, K::Toggle_) == Some(1);
    let targets = g.objs(it, o, D::SelfCard);

    for &r in targets.s() {
        let Some(i) = g.bf(r) else { continue };

        let tap = if toggle {
            g.s.tap >> i & 1 == 0
        } else {
            g.yes(Qk::Yes, tapper, it)?
        };

        if tap {
            g.tap(r, it)?;
        } else {
            g.untap(r);
        }
    }

    Ok(())
}
