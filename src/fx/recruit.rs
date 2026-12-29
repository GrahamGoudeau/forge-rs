// @fx Recruit recruit:
use crate::{ir::*, state::*};

/// The face of the vanilla 1/1 white Human Soldier token that Recruit creates.
fn soldier_face(g: &G<'_>) -> Option<Ix> {
    let allowed_flags = ff::TOKEN | ff::NOCOST;
    for (i, f) in g.m.faces.iter().enumerate() {
        if i == 0 || f.flags & ff::TOKEN == 0 || f.flags & !allowed_flags != 0 { continue; }
        if f.name == 0 || f.types != ty::CREATURE || f.color != 1 || f.p != 1 || f.t != 1 { continue; }
        if f.cmc != 0 || f.kw != 0 || f.subs.n != 2 || f.abils.n != 0 { continue; }
        let (a, n) = (f.subs.at as usize, f.subs.n as usize);
        let subs = &g.m.lists[a..a + n];
        if !subs.contains(&W::Human) || !subs.contains(&W::Soldier) { continue; }
        if f.cost != 0 || f.other != 0 || f.loyalty != 0 || f.spell != 0 || f.enchant != 0 { continue; }
        if f.kinds != 0 || f.zones != 0 || f.trigs != 0 || f.stats != 0 || f.repls != 0 { continue; }
        if f.mana != 0 || f.mn != 0 { continue; }
        return Some(i as Ix);
    }
    None
}

pub fn recruit(g: &mut G, it: &mut It, o: Ix) -> R {
    let targets = g.objs(it, o, D::You);
    for r in targets.s() {
        let Some(p) = (*r).player() else { continue; };

        g.draw(p, it)?;

        let mut hand = List::new();
        for e in g.list(zn::HAND, p) {
            hand.push(g.now(*e));
        }
        if hand.n == 0 { continue; }

        let chosen = g.some_of(Qk::Discard, p, it, &hand, 1, 1)?;
        if chosen.n == 0 { continue; }
        let card = chosen.v[0];

        let moved = g.discard(card, it)?;
        let after = if moved.some() { moved } else { card };

        if g.types(after) & ty::LAND == 0 {
            let Some(face) = soldier_face(g) else { return Err(crate::state::bug()); };
            g.token(face, p, it)?;
        }
    }
    Ok(())
}
