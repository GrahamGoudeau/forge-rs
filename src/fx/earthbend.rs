// @fx Earthbend earthbend: Num
// @key Num amt
use crate::{ir::*, state::*};

pub fn earthbend(g: &mut G, it: &mut It, o: Ix) -> R {
    let num = g.n(o, K::Num_, it, 1);

    let mut targets = List::new();
    for k in 0..it.nt as usize {
        if it.td[k] == it.d && it.t[k].some() {
            targets.push(it.t[k]);
        }
    }

    // Earthbend's Java buildSpellAbility supplies an implicit "Land.YouCtrl"
    // target restriction. The compiler cannot infer that here, so when there
    // was no compiled target restriction, choose the land when resolving.
    if targets.n == 0 && g.m.ops[o as usize].tgt == 0 {
        let p = it.ctl as usize;
        let mut cands = List::new();
        for i in bits(g.s.ctl[p] & g.live()) {
            let r = g.sref(i);
            if g.types(r) & ty::LAND != 0 && g.can_target(r, it) {
                cands.push(r);
            }
        }
        if cands.n == 0 {
            return Ok(());
        }
        let r = g.one_of(Qk::Target, p, it, &cands, false)?;
        if r.some() {
            targets.push(r);
            if (it.nt as usize) < NT {
                let k = it.nt as usize;
                it.t[k] = r;
                it.td[k] = it.d;
                it.dv[k] = 0;
                it.nt += 1;
            }
        }
    }

    for r in targets.s() {
        let c = *r;
        if g.bf(c).is_none()
            || g.types(c) & ty::LAND == 0
            || g.ctl(c) != it.ctl as usize
        {
            continue;
        }

        animate(g, c, it)?;
        g.ctr_add(c, ck::P1, num, it)?;
    }
    Ok(())
}

fn animate(g: &mut G, c: Ref, it: &It) -> R {
    // Base P/T becomes 0/0 permanently, as addNewPT(0, 0, ts, 0).
    g.tmp_add(Tmp {
        r: c,
        k: Tk::SetPT,
        dur: dur::PERM,
        a: 0,
        b: 0,
        src: it.src,
        who: it.ctl,
        ..Default::default()
    })?;

    // Add the Creature type, keeping the land's existing types.
    let have_types = g.types(c);
    if let Some(l) = creature_list(g, have_types) {
        g.tmp_add(Tmp {
            r: c,
            k: Tk::Types,
            dur: dur::PERM,
            a: l as i16,
            b: 0,
            src: it.src,
            who: it.ctl,
            ..Default::default()
        })?;
    }

    // Add Haste.
    let have_kws = g.kwo(c);
    if let Some(k) = haste_set(g, have_kws) {
        g.tmp_add(Tmp {
            r: c,
            k: Tk::Kw,
            dur: dur::PERM,
            a: k,
            b: 0,
            src: it.src,
            who: it.ctl,
            ..Default::default()
        })?;
    }

    // Make the new creature type and haste visible to counter-added triggers.
    g.derive();
    Ok(())
}

/// A Match list holding the Creature card-type bit with no new subtypes.
fn creature_list(g: &G, have: u16) -> Option<Ix> {
    let l = &g.m.lists;
    let n = l.len();

    let mut i = 0;
    while i + 1 < n {
        if l[i] == 1 && l[i + 1] == ty::CREATURE {
            return Some(i as Ix);
        }
        i += 1;
    }

    // Also accept harmless additional card types that the land already has.
    i = 0;
    while i + 1 < n {
        if l[i] == 1 {
            let m = l[i + 1];
            if m & ty::CREATURE != 0 && m & !(ty::CREATURE | have) == 0 {
                return Some(i as Ix);
            }
        }
        i += 1;
    }
    None
}

/// An index into Match.kws whose set contains Haste, adding nothing that the
/// permanent does not already have.
fn haste_set(g: &G, have: u64) -> Option<i16> {
    let l = &g.m.kws;
    let mut i = 0;
    while i < l.len() {
        if l[i] == kw::HASTE {
            return Some(i as i16);
        }
        i += 1;
    }

    i = 0;
    while i < l.len() {
        let v = l[i];
        if v & kw::HASTE != 0 && v & !(kw::HASTE | have) == 0 {
            return Some(i as i16);
        }
        i += 1;
    }
    None
}
