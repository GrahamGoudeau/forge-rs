// @fx Airbend airbend: Defined
use crate::{ir::*, state::*};

pub fn airbend(g: &mut G, it: &mut It, o: Ix) -> R {
    let cards = g.objs(it, o, D::SelfCard);

    for &r in cards.s() {
        if r.e < 3 || !g.cur(r) {
            continue;
        }

        let zone = g.s.zone[r.e as usize];
        if zone == zn::EXILE {
            continue;
        }

        // Phased-out permanents are skipped by AirbendEffect.
        if zone == zn::BF && g.bf(r).is_none() {
            continue;
        }

        let moved = g.mv(r, zn::EXILE, it)?;
        if !moved.some() || g.s.zone[moved.e as usize] != zn::EXILE {
            continue;
        }

        // handleExiledWith: associate the exiled object with the effect's source,
        // except for tokens (handleExiledWith returns immediately for tokens).
        if it.src.some() {
            let ei = moved.e as usize;
            let is_token = (g.s.etok[ei / 64] >> (ei % 64)) & 1 != 0
                || g.m.faces[g.s.ef[ei] as usize].flags & ff::TOKEN != 0;
            if !is_token {
                g.rel_add(rel::EXW, it.src, moved)?;
            }
        }
    }

    Ok(())
}
