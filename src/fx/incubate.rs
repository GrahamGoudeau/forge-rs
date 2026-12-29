// @fx Incubate incubate: Amount Times Defined
// @key Times amt
use crate::{ir::*, state::*};

/// The Incubator token's activated ability costs exactly {2}.
fn cost_is_two(g: &G, f: &Face) -> bool {
    let m = g.m;
    let mut j = f.abils.at as usize;
    let end = j + f.abils.n as usize;
    while j < end {
        let a = &m.abils[j];
        j += 1;
        if a.k != Ak::Act || a.cost.n != 1 {
            continue;
        }
        if let C::Mana(mi) = m.costs[a.cost.at as usize] {
            let mana = &m.manas[mi as usize];
            if mana.gen == 2 && mana.x == 0 && mana.c == [0; 6] && mana.hy == [0; 8] {
                return true;
            }
        }
    }
    false
}

/// Find the compiled Incubator token face.
fn incubator(g: &G) -> Option<Ix> {
    let m = g.m;
    let mut fallback = 0;
    let mut i = 1usize;
    while i < N_FACE {
        let f = &m.faces[i];
        if f.flags & ff::TOKEN != 0
            && f.types & ty::ARTIFACT != 0
            && f.types & ty::CREATURE == 0
            && cost_is_two(g, f)
        {
            if f.other != 0 {
                let b = &m.faces[f.other as usize];
                if b.flags & ff::TOKEN != 0
                    && b.types & ty::ARTIFACT != 0
                    && b.types & ty::CREATURE != 0
                    && b.p == 0
                    && b.t == 0
                {
                    return Some(i as Ix);
                }
            }
            if fallback == 0 {
                fallback = i as Ix;
            }
        }
        i += 1;
    }
    if fallback != 0 { Some(fallback) } else { None }
}

pub fn incubate(g: &mut G, it: &mut It, o: Ix) -> R {
    let times = g.n(o, K::Times_, it, 1);
    let who = g.objs(it, o, D::You);

    let mut face: Ix = 0;
    let mut qi = 0usize;
    while qi < who.n {
        let r = who.v[qi];
        qi += 1;
        let Some(p) = r.player() else { continue };

        let mut i = 0i32;
        while i < times {
            if face == 0 {
                face = incubator(g).ok_or(Stop::Bug)?;
            }

            // The amount is recalculated for each token, as in Forge's TokenEffectBase.
            let amount = g.n(o, K::Amount_, it, 1);
            let mut extra = 0i32;
            if amount > 0 {
                if (g.netbc as usize) < g.etbc.len() {
                    let chunk = amount.min(255) as u8;
                    g.etbc[g.netbc as usize] = (ck::P1, chunk);
                    g.netbc += 1;
                } else {
                    extra = amount;
                }
            }

            let token = g.token(face, p, it)?;
            if token.some() && extra > 0 {
                g.ctr_put(token, ck::P1, extra);
            }
            g.flush_cz()?;
            i += 1;
        }
    }
    Ok(())
}
