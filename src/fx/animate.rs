// @fx Animate animate: Defined Duration Power Toughness Types Keywords RemoveKeywords HiddenKeywords Colors OverwriteColors Abilities Triggers Replacements staticAbilities RemoveAllAbilities RemoveCardTypes RemoveCreatureTypes RemoveLandTypes AddAllCreatureTypes RememberObjects ImprintCards RememberAnimated RememberTargets Optional Condition ConditionNotPresent ConditionPresent2 ConditionCompare ConditionZone ConditionDefined
// @key Power amt
// @key Toughness amt
// @key Types types
// @key Keywords kws
// @key RemoveKeywords kws
// @key HiddenKeywords kws
// @key Colors color
// @key OverwriteColors bool
// @key Abilities abils
// @key Triggers trigs
// @key Replacements repls
// @key staticAbilities stats
// @key RememberObjects def
// @key ImprintCards def
// @key RememberAnimated bool
// @key RememberTargets bool
// @key Optional bool
use crate::{ir::*, state::*};

fn add(g: &mut G, r: Ref, k: Tk, a: i16, b: i16, d: u8, it: &It) -> R {
    g.tmp_add(Tmp { r, k, dur: d, a, b, ts: 0, src: it.src, who: it.ctl, turn: 0 })
}

fn condition_word(g: &G, it: &It, w: u16) -> bool {
    let you = it.ctl as usize;
    match w {
        W::Kicked => it.kick != 0,
        W::PlayerTurn => g.s.ap as usize == you,
        W::NotPlayerTurn => g.s.ap as usize != you,
        W::Threshold => g.list(zn::GY, you).len() >= 7,
        W::Hellbent => g.list(zn::HAND, you).is_empty(),
        W::Metalcraft => (g.s.ctl[you] & g.s.ty[2]).count_ones() >= 3,
        W::Delirium => {
            let mut t = 0u16;
            for e in g.list(zn::GY, you) {
                t |= g.m.faces[g.s.ef[*e as usize] as usize].types;
            }
            (t & 0x1ff).count_ones() >= 4
        }
        _ => false,
    }
}

fn present_count(g: &G, it: &It, o: Ix, sel: Ix) -> i32 {
    if let Some(d) = g.o(o, K::ConditionDefined_) {
        let l = g.defined(d, it);
        let mut n = 0;
        for k in 0..l.n {
            if g.is(sel, l.v[k], it) {
                n += 1;
            }
        }
        n
    } else {
        let zones = g.o(o, K::ConditionZone_).map_or(1u8 << zn::BF, |z| z as u8);
        g.find(zones, sel, it).n as i32
    }
}

pub fn animate(g: &mut G, it: &mut It, o: Ix) -> R {
    if let Some(w) = g.o(o, K::Condition_) {
        if !condition_word(g, it, w) {
            return Ok(());
        }
    }

    if let Some(sel) = g.o(o, K::ConditionNotPresent_) {
        let n = present_count(g, it, o, sel);
        let ok = match g.o(o, K::ConditionCompare_) {
            Some(c) => !g.cmp(c, n, it),
            None => n == 0,
        };
        if !ok {
            return Ok(());
        }
    }

    if let Some(sel) = g.o(o, K::ConditionPresent2_) {
        let n = present_count(g, it, o, sel);
        let ok = match g.o(o, K::ConditionCompare_) {
            Some(c) => g.cmp(c, n, it),
            None => n >= 1,
        };
        if !ok {
            return Ok(());
        }
    }

    let d = g.dur(o);

    let power = g.o(o, K::Power_).map(|a| g.amt(a, it));
    let toughness = g.o(o, K::Toughness_).map(|a| g.amt(a, it));

    let types = g.o(o, K::Types_);
    let colors = g.o(o, K::Colors_);
    let overwrite_colors = g.o(o, K::OverwriteColors_) == Some(1);
    let kws = g.o(o, K::Keywords_);
    let remove_kws = g.o(o, K::RemoveKeywords_);
    let hidden_kws = g.o(o, K::HiddenKeywords_);
    let abils = g.o(o, K::Abilities_);
    let trigs = g.o(o, K::Triggers_);
    let repls = g.o(o, K::Replacements_);
    let stats = g.o(o, K::staticAbilities_);

    let remove_all_ab = g.o(o, K::RemoveAllAbilities_) == Some(1);
    let mut type_flags = 0i16;
    if g.o(o, K::RemoveCardTypes_) == Some(1) {
        type_flags |= tyf::REPLACE;
    }
    if g.o(o, K::RemoveCreatureTypes_) == Some(1) {
        type_flags |= tyf::NOCRE;
    }
    if g.o(o, K::RemoveLandTypes_) == Some(1) {
        type_flags |= tyf::NOLAND;
    }
    if g.o(o, K::AddAllCreatureTypes_) == Some(1) {
        type_flags |= tyf::ALLSUB;
    }

    let optional = g.o(o, K::Optional_) == Some(1);
    let remember_objects = g.o(o, K::RememberObjects_);
    let imprint_cards = g.o(o, K::ImprintCards_);
    let remember_animated = g.o(o, K::RememberAnimated_) == Some(1);
    let remember_targets = g.o(o, K::RememberTargets_) == Some(1);

    let tgts = g.objs(it, o, D::SelfCard);

    if optional && !g.yes(Qk::Yes, it.ctl as usize, it)? {
        return Ok(());
    }

    if remember_targets {
        for k in 0..it.nt as usize {
            if it.td[k] == it.d && it.t[k].some() {
                let r = it.t[k];
                g.rel_add(rel::REM, it.src, r)?;
            }
        }
    }

    for idx in 0..tgts.n {
        let r = tgts.v[idx];
        if r.player().is_some() || !g.cur(r) {
            continue;
        }
        let si = g.lki(r);
        if si != NOS && g.s.phased & (1u64 << si) != 0 {
            continue;
        }

        if power.is_some() || toughness.is_some() {
            let p = power.map_or(i16::MIN, |v| v.clamp(-32767, 32767) as i16);
            let t = toughness.map_or(i16::MIN, |v| v.clamp(-32767, 32767) as i16);
            add(g, r, Tk::SetPT, p, t, d, it)?;
        }

        if types.is_some() || type_flags != 0 {
            add(g, r, Tk::Types, types.unwrap_or(0) as i16, type_flags, d, it)?;
        }

        if let Some(c) = colors {
            add(g, r, Tk::Color, c as i16, overwrite_colors as i16, d, it)?;
        }

        if remove_all_ab {
            add(g, r, Tk::NoAbil, 0, 0, d, it)?;
        }
        if let Some(k) = remove_kws {
            add(g, r, Tk::NoKw, k as i16, 0, d, it)?;
        }
        if let Some(k) = kws {
            add(g, r, Tk::Kw, k as i16, 0, d, it)?;
        }
        if let Some(k) = hidden_kws {
            add(g, r, Tk::Kw, k as i16, 0, d, it)?;
        }
        if let Some(l) = abils {
            add(g, r, Tk::Abils, l as i16, 0, d, it)?;
        }
        if let Some(l) = trigs {
            add(g, r, Tk::Abils, l as i16, 0, d, it)?;
        }
        if let Some(l) = repls {
            add(g, r, Tk::Abils, l as i16, 0, d, it)?;
        }
        if let Some(l) = stats {
            add(g, r, Tk::Abils, l as i16, 0, d, it)?;
        }

        if remember_animated {
            g.rel_add(rel::REM, it.src, r)?;
        }

        if let Some(dm) = remember_objects {
            let l = g.defined(dm, it);
            for k in 0..l.n {
                let v = l.v[k];
                if v.some() {
                    g.rel_add(rel::REM, r, v)?;
                }
            }
        }

        if let Some(dm) = imprint_cards {
            let l = g.defined(dm, it);
            for k in 0..l.n {
                let v = l.v[k];
                if v.e >= 3 {
                    g.rel_add(rel::IMP, r, v)?;
                }
            }
        }
    }

    Ok(())
}
