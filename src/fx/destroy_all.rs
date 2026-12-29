// @fx DestroyAll destroy_all: ValidCards Optional RememberAllObjects RememberDestroyed
// @key ValidCards sel
// @key Optional bool
// @key RememberAllObjects bool
// @key RememberDestroyed bool
use crate::{ir::*, state::*};

pub fn destroy_all(g: &mut G, it: &mut It, o: Ix) -> R {
    let rem_destroyed = g.o(o, K::RememberDestroyed_) == Some(1);
    let remember_all = g.o(o, K::RememberAllObjects_) == Some(1);
    let optional = g.o(o, K::Optional_) == Some(1);

    // Forge uses the first player target, if this ability targeted any player.
    let mut target_player: Option<usize> = None;
    let td = g.tstep(it, false);
    for k in 0..it.nt as usize {
        if it.td[k] == td {
            if let Some(p) = it.t[k].player() {
                target_player = Some(p);
                break;
            }
        }
    }

    let mut base = g.live();
    if let Some(p) = target_player {
        base &= g.s.ctl[p];
    }
    if let Some(sel) = g.o(o, K::ValidCards_) {
        base = g.select(sel, base, it);
    }

    let mut list = List::new();
    for i in bits(base) {
        list.push(g.sref(i));
    }

    if rem_destroyed {
        g.rel_clear(rel::REM, it.src);
    }
    if remember_all {
        for r in list.s() {
            g.rel_add(rel::REM, it.src, *r)?;
        }
    }

    if list.n == 0 && optional {
        return Ok(());
    }
    if optional && !g.yes(Qk::Yes, it.ctl as usize, it)? {
        return Ok(());
    }

    // Exclude cards that cannot be destroyed at this moment.
    let mut destroyable = List::new();
    for r in list.s() {
        if g.bf(*r).is_some() && g.kwo(*r) & kw::INDESTRUCTIBLE == 0 {
            destroyable.push(*r);
        }
    }

    // Forge orders the cards by their owners, with each owner ordering their own batch.
    let mut by_owner = [List::new(); 2];
    for r in destroyable.s() {
        let owner = g.s.own[r.e as usize] as usize;
        by_owner[owner].push(*r);
    }

    let mut ordered = List::new();
    let ap = g.s.ap as usize;
    for p in [ap, ap ^ 1] {
        let mut rest = by_owner[p];
        while rest.n > 0 {
            if rest.n == 1 {
                ordered.push(rest.v[0]);
                break;
            }
            let mut opts = [0u16; NS];
            for i in 0..rest.n {
                opts[i] = rest.v[i].u();
            }
            let k = g.pick(Qk::Order, p, it, &opts[..rest.n])?;
            ordered.push(rest.v[k]);
            for i in k..rest.n - 1 {
                rest.v[i] = rest.v[i + 1];
            }
            rest.n -= 1;
        }
    }

    for r in ordered.s() {
        if g.destroy(*r, true, it)? && rem_destroyed {
            g.rel_add(rel::REM, it.src, *r)?;
        }
    }

    Ok(())
}
