// @fx EachDamage each_damage: NumDmg DefinedDamagers ValidCards Defined EachToItself ToEachOther
// @key DefinedDamagers def
// @key EachToItself bool
// @key ToEachOther def
use crate::{ir::*, state::*};

pub fn each_damage(g: &mut G, it: &mut It, o: Ix) -> R {
    if g.o(o, K::EachToItself_) == Some(1) {
        let sources = collect_sources(g, it, o);
        let mut lki = [NO; NLIST];
        let mut dmg = [0i32; NLIST];
        for k in 0..sources.n {
            let s = sources.v[k];
            lki[k] = lki_ref(g, s);
            dmg[k] = amount(g, o, it, s);
        }
        for k in 0..sources.n {
            g.damage(lki[k], sources.v[k], dmg[k], false, it)?;
        }
        return Ok(());
    }

    if let Some(d) = g.o(o, K::ToEachOther_) {
        let targets = g.defined(d, it);
        let mut lki = [NO; NLIST];
        let mut dmg = [0i32; NLIST];
        for k in 0..targets.n {
            let r = targets.v[k];
            if r.player().is_none() {
                lki[k] = lki_ref(g, r);
                dmg[k] = amount(g, o, it, r);
            }
        }
        for i in 0..targets.n {
            let damager = targets.v[i];
            if damager.player().is_some() {
                continue;
            }
            for j in 0..targets.n {
                let c = targets.v[j];
                if c.player().is_some() || c.e == damager.e {
                    continue;
                }
                g.damage(lki[i], c, dmg[i], false, it)?;
            }
        }
        return Ok(());
    }

    let entities = target_entities(g, it, o);
    let mut targets = List::new();
    for r in entities.s() {
        if r.player().is_some() {
            targets.push(*r);
        } else if let Some(i) = g.bf(*r) {
            targets.push(g.sref(i));
        }
    }

    let sources = collect_sources(g, it, o);
    let mut lki = [NO; NLIST];
    let mut dmg = [0i32; NLIST];
    for k in 0..sources.n {
        let s = sources.v[k];
        lki[k] = lki_ref(g, s);
        dmg[k] = amount(g, o, it, s);
    }
    for t in targets.s() {
        for k in 0..sources.n {
            g.damage(lki[k], *t, dmg[k], false, it)?;
        }
    }
    Ok(())
}

fn collect_sources(g: &G, it: &It, o: Ix) -> List {
    let mut out = List::new();
    if let Some(d) = g.o(o, K::DefinedDamagers_) {
        let defined = g.defined(d, it);
        for r in defined.s() {
            if r.player().is_none() {
                out.push(*r);
            }
        }
    } else {
        let base = g.live();
        let set = if let Some(sel) = g.o(o, K::ValidCards_) {
            g.select(sel, base, it)
        } else {
            base
        };
        for i in bits(set) {
            out.push(g.sref(i));
        }
    }
    out
}

fn target_entities(g: &G, it: &It, o: Ix) -> List {
    g.objs(it, o, D::SelfCard)
}

fn lki_ref(g: &G, r: Ref) -> Ref {
    if r.e < 3 || g.bf(r).is_some() || !g.cur(r) {
        return r;
    }
    let i = g.s.slot[r.e as usize] as usize;
    if i < NS && g.s.ent[i] == r.e {
        Ref { e: r.e, z: g.s.sz[i] }
    } else {
        r
    }
}

fn amount(g: &G, o: Ix, it: &It, src: Ref) -> i32 {
    let mut x = *it;
    x.src = src;
    match g.o(o, K::NumDmg_) {
        Some(a) => g.amt(a, &x),
        None => x.x as i32,
    }
}
