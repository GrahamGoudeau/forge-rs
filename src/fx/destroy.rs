// @fx Destroy destroy: Defined Radiance RememberDestroyed RememberLKI Condition RememberTargets NoRegen
// @key Radiance bool
// @key RememberDestroyed bool
// @key RememberLKI bool
// @key NoRegen bool
use crate::{ir::*, state::*};

pub fn destroy(g: &mut G, it: &mut It, o: Ix) -> R {
    if g.o(o, K::Condition_).is_some() {
        let sp = g.m.ops[o as usize].params;
        if !g.req(sp, it) {
            return Ok(());
        }
    }

    let no_regen = g.o(o, K::NoRegen_) == Some(1);
    let remember_destroyed = g.o(o, K::RememberDestroyed_) == Some(1);
    let remember_lki = g.o(o, K::RememberLKI_) == Some(1);
    let remember_targets = g.o(o, K::RememberTargets_) == Some(1);
    let has_targets = g.m.ops[o as usize].tgt != 0;
    let has_radiance = g.o(o, K::Radiance_) == Some(1);

    if remember_destroyed {
        g.rel_clear(rel::REM, it.src);
    }

    let raw = g.objs(it, o, D::SelfCard);
    let mut target_cards = List::new();
    for r in raw.s() {
        if r.player().is_none() {
            target_cards.push(*r);
        }
    }

    let untargeted = if has_radiance && has_targets {
        radiance(g, it, o, &target_cards)
    } else {
        List::new()
    };

    let targets = order_by_owners(g, &target_cards, it)?;
    let untargeted = order_by_owners(g, &untargeted, it)?;

    for r in targets.s() {
        if g.bf(*r).is_some() {
            destroy_one(g, it, *r, remember_destroyed, remember_lki, no_regen)?;
        }
    }
    for r in untargeted.s() {
        let current = g.now(r.e);
        if g.bf(current).is_some() {
            destroy_one(g, it, current, remember_destroyed, remember_lki, no_regen)?;
        }
    }

    if remember_targets && has_targets {
        for r in target_cards.s() {
            let current = g.now(r.e);
            g.rel_add(rel::REM, it.src, current)?;
        }
    }

    Ok(())
}

fn destroy_one(
    g: &mut G,
    it: &It,
    r: Ref,
    remember_destroyed: bool,
    remember_lki: bool,
    no_regen: bool,
) -> R {
    if g.destroy(r, !no_regen, it)? {
        if remember_destroyed {
            let current = g.now(r.e);
            g.rel_add(rel::REM, it.src, current)?;
        }
        if remember_lki {
            g.rel_add(rel::REM, it.src, r)?;
        }
    }
    Ok(())
}

fn radiance(g: &G, it: &It, o: Ix, targets: &List) -> List {
    let mut out = List::new();
    if targets.n == 0 {
        return out;
    }

    let op = &g.m.ops[o as usize];
    let sel = if op.tgt != 0 {
        g.m.tgts[op.tgt as usize].sel
    } else {
        0
    };

    let candidates = g.find(1 << zn::BF, sel, it);
    for r in candidates.s() {
        if targets.has(*r) {
            continue;
        }
        let c = g.color(*r);
        if c == 0 {
            continue;
        }
        let mut shares = false;
        for t in targets.s() {
            if g.color(*t) & c != 0 {
                shares = true;
                break;
            }
        }
        if shares {
            out.push(*r);
        }
    }
    out
}

fn order_by_owners(g: &mut G, l: &List, it: &It) -> R<List> {
    if l.n < 2 {
        return Ok(*l);
    }

    let mut by_zero = List::new();
    let mut by_one = List::new();
    for r in l.s() {
        if g.s.own[r.e as usize] == 0 {
            by_zero.push(*r);
        } else {
            by_one.push(*r);
        }
    }

    let mut out = List::new();
    for p in 0..2 {
        let group = if p == 0 { &by_zero } else { &by_one };
        if group.n == 0 {
            continue;
        }
        if group.n == 1 {
            out.push(group.v[0]);
            continue;
        }

        let mut rest = *group;
        while rest.n > 0 {
            if rest.n == 1 {
                out.push(rest.v[0]);
                break;
            }
            let mut opts = [0u16; NLIST];
            for i in 0..rest.n {
                opts[i] = rest.v[i].u();
            }
            let k = g.pick(Qk::Order, p, it, &opts[..rest.n])?;
            out.push(rest.v[k]);
            for j in k + 1..rest.n {
                rest.v[j - 1] = rest.v[j];
            }
            rest.n -= 1;
        }
    }
    Ok(out)
}
