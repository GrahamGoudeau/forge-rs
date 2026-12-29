// @fx Cleanup cleanup: Defined ClearRemembered ForgetDefined ClearImprinted ClearChosenCard ClearChosenPlayer ClearChosenType ClearChosenColor ClearNamedCard
// @key ClearRemembered bool
// @key ForgetDefined def
// @key ClearImprinted bool
// @key ClearChosenCard bool
// @key ClearChosenPlayer bool
// @key ClearChosenType bool
// @key ClearChosenColor bool
// @key ClearNamedCard bool
use crate::{ir::*, state::*};

pub fn cleanup(g: &mut G, it: &mut It, o: Ix) -> R {
    let source = if let Some(d) = g.o(o, K::Defined_) {
        let l = g.defined(d, it);
        if l.n == 0 {
            return Err(crate::state::bug());
        }
        l.v[0]
    } else {
        it.src
    };

    if g.o(o, K::ClearRemembered_) == Some(1) {
        g.rel_clear(rel::REM, source);
    }

    if let Some(d) = g.o(o, K::ForgetDefined_) {
        let mut x = *it;
        x.src = source;
        let gone = g.defined(d, &x);
        if gone.n > 0 {
            let mut old = List::new();
            g.rel_all(rel::REM, source, &mut old);
            let mut keep = List::new();
            for r in old.s() {
                if !gone.has(*r) {
                    keep.push(*r);
                }
            }
            if keep.n != old.n {
                g.rel_clear(rel::REM, source);
                for r in keep.s() {
                    g.rel_add(rel::REM, source, *r)?;
                }
            }
        }
    }

    if g.o(o, K::ClearImprinted_) == Some(1) {
        g.rel_clear(rel::IMP, source);
    }
    if g.o(o, K::ClearChosenCard_) == Some(1) {
        g.rel_clear(rel::CHC, source);
    }
    if g.o(o, K::ClearChosenPlayer_) == Some(1) {
        g.rel_clear(rel::CHP, source);
    }
    if g.o(o, K::ClearChosenType_) == Some(1) {
        g.rel_clear(rel::TYPE, source);
    }
    if g.o(o, K::ClearChosenColor_) == Some(1) {
        g.rel_clear(rel::COL, source);
    }
    if g.o(o, K::ClearNamedCard_) == Some(1) {
        g.rel_clear(rel::NAME, source);
    }

    Ok(())
}
