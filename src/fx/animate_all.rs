// @fx AnimateAll animate_all: ValidCards Power Toughness Types Colors OverwriteColors Keywords RemoveKeywords Abilities Triggers Replacements staticAbilities RemoveAllAbilities RemoveCardTypes RemoveCreatureTypes RemoveLandTypes AddAllCreatureTypes Duration Defined
// @key ValidCards sel
// @key Power amt
// @key Toughness amt
// @key Types types
// @key Colors color
// @key OverwriteColors bool
// @key Keywords kws
// @key RemoveKeywords kws
// @key Abilities abils
// @key Triggers trigs
// @key Replacements repls
// @key staticAbilities stats

use crate::{ir::*, state::*};

pub fn animate_all(g: &mut G, it: &mut It, o: Ix) -> R {
    let targeted = g.m.ops[o as usize].tgt != 0;
    let def = g.o(o, K::Defined_);

    let mut base: B = 0;
    if targeted || def.is_some() {
        let l = if targeted {
            g.objs(it, o, D::None)
        } else {
            g.defined(def.unwrap(), it)
        };
        for r in l.s() {
            if let Some(p) = r.player() {
                base |= g.s.ctl[p];
            }
        }
        base &= g.live();
    } else {
        base = g.live();
    }

    let valid = g.o(o, K::ValidCards_).unwrap_or(0);
    let cards = g.select(valid, base, it);

    let power = if g.o(o, K::Power_).is_some() {
        Some(g.n(o, K::Power_, it, 0))
    } else {
        None
    };
    let toughness = if g.o(o, K::Toughness_).is_some() {
        Some(g.n(o, K::Toughness_, it, 0))
    } else {
        None
    };
    let has_pt = power.is_some() || toughness.is_some();

    let duration = g.dur(o);

    let types = g.o(o, K::Types_);
    let mut type_flags: i16 = 0;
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
    let has_type_effect = types.is_some() || type_flags != 0;

    let colors = g.o(o, K::Colors_);
    let overwrite = if g.o(o, K::OverwriteColors_) == Some(1) {
        1
    } else {
        0
    };

    let remove_all_abilities = g.o(o, K::RemoveAllAbilities_) == Some(1);
    let remove_keywords = g.o(o, K::RemoveKeywords_);
    let add_keywords = g.o(o, K::Keywords_);
    let abilities = g.o(o, K::Abilities_);
    let triggers = g.o(o, K::Triggers_);
    let replacements = g.o(o, K::Replacements_);
    let statics = g.o(o, K::staticAbilities_);

    for i in bits(cards) {
        let r = g.sref(i);

        if has_pt {
            let a = match power {
                Some(v) => v.clamp(-32767, 32767) as i16,
                None => i16::MIN,
            };
            let b = match toughness {
                Some(v) => v.clamp(-32767, 32767) as i16,
                None => i16::MIN,
            };
            g.tmp_add(Tmp {
                r,
                k: Tk::SetPT,
                dur: duration,
                a,
                b,
                ts: 0,
                src: it.src,
                who: it.ctl,turn: 0 })?;
        }

        if has_type_effect {
            g.tmp_add(Tmp {
                r,
                k: Tk::Types,
                dur: duration,
                a: types.unwrap_or(0) as i16,
                b: type_flags,
                ts: 0,
                src: it.src,
                who: it.ctl,turn: 0 })?;
        }

        if let Some(c) = colors {
            g.tmp_add(Tmp {
                r,
                k: Tk::Color,
                dur: duration,
                a: c as i16,
                b: overwrite,
                ts: 0,
                src: it.src,
                who: it.ctl,turn: 0 })?;
        }

        if remove_all_abilities {
            g.tmp_add(Tmp {
                r,
                k: Tk::NoAbil,
                dur: duration,
                a: 0,
                b: 0,
                ts: 0,
                src: it.src,
                who: it.ctl,turn: 0 })?;
        }

        if let Some(k) = remove_keywords {
            if g.m.kws[k as usize] != 0 {
                g.tmp_add(Tmp {
                    r,
                    k: Tk::NoKw,
                    dur: duration,
                    a: k as i16,
                    b: 0,
                    ts: 0,
                    src: it.src,
                    who: it.ctl,turn: 0 })?;
            }
        }

        if let Some(k) = add_keywords {
            if g.m.kws[k as usize] != 0 {
                g.tmp_add(Tmp {
                    r,
                    k: Tk::Kw,
                    dur: duration,
                    a: k as i16,
                    b: 0,
                    ts: 0,
                    src: it.src,
                    who: it.ctl,turn: 0 })?;
            }
        }

        if let Some(l) = abilities {
            if !g.m.li(l).is_empty() {
                g.tmp_add(Tmp {
                    r,
                    k: Tk::Abils,
                    dur: duration,
                    a: l as i16,
                    b: 0,
                    ts: 0,
                    src: it.src,
                    who: it.ctl,turn: 0 })?;
            }
        }

        if let Some(l) = triggers {
            if !g.m.li(l).is_empty() {
                g.tmp_add(Tmp {
                    r,
                    k: Tk::Abils,
                    dur: duration,
                    a: l as i16,
                    b: 0,
                    ts: 0,
                    src: it.src,
                    who: it.ctl,turn: 0 })?;
            }
        }

        if let Some(l) = replacements {
            if !g.m.li(l).is_empty() {
                g.tmp_add(Tmp {
                    r,
                    k: Tk::Abils,
                    dur: duration,
                    a: l as i16,
                    b: 0,
                    ts: 0,
                    src: it.src,
                    who: it.ctl,turn: 0 })?;
            }
        }

        if let Some(l) = statics {
            if !g.m.li(l).is_empty() {
                g.tmp_add(Tmp {
                    r,
                    k: Tk::Abils,
                    dur: duration,
                    a: l as i16,
                    b: 0,
                    ts: 0,
                    src: it.src,
                    who: it.ctl,turn: 0 })?;
            }
        }
    }

    Ok(())
}
