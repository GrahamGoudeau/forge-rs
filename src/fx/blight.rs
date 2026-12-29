// @fx Blight blight: Num Defined
// @key Num amt
use crate::{ir::*, state::*};

pub fn blight(g: &mut G, it: &mut It, o: Ix) -> R {
    let amount = g.n(o, K::Num_, it, 1);
    let players = g.objs(it, o, D::You);
    for r in players.s() {
        let Some(p) = r.player() else { continue };
        let mut options = List::new();
        let creatures = g.s.ctl[p] & g.s.ty[0] & g.live();
        for i in bits(creatures) {
            options.push(g.sref(i));
        }
        let chosen = g.one_of(Qk::Card, p, it, &options, false)?;
        if !chosen.some() {
            continue;
        }
        let mut ev = *it;
        ev.ctl = p as u8;
        g.ctr_add(chosen, ck::M1, amount, &ev)?;
    }
    Ok(())
}
