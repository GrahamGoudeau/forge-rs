// @fx AlterAttribute alter_attribute: Attributes Activate Defined Optional RememberAltered RememberTargets
// @key Attributes words
// @key Activate bool
// @key RememberAltered bool
use crate::{ir::*, state::*};

// Private relation kind: this object is currently suspected.
const SUSPECTED: u8 = rel::SUSPECT;
// Marks temporary effects created here so that unsuspecting removes only those.
const SUSPECT_TMP: u8 = 0x80;

pub fn alter_attribute(g: &mut G, it: &mut It, o: Ix) -> R {
    let m = g.m;
    let Some(attrs_ix) = m.get(m.ops[o as usize].params, K::Attributes_) else {
        return Err(crate::state::bug());
    };
    let attrs = m.li(attrs_ix);
    let activate = g.o(o, K::Activate_).map_or(true, |v| v == 1);
    let defined = g.objs(it, o, D::SelfCard);

    // Forge's SpellAbilityEffect target handling remembers targeted cards.
    if g.o(o, K::RememberTargets_) == Some(1) {
        for k in 0..it.nt as usize {
            let r = it.t[k];
            if it.td[k] == it.d && r.some() && r.player().is_none() {
                g.rel_add(rel::REM, it.src, r)?;
            }
        }
    }

    if g.o(o, K::Optional_) == Some(1)
        && !g.yes(Qk::Yes, it.ctl as usize, it)?
    {
        return Ok(());
    }

    for &r in defined.s() {
        // AlterAttribute only changes objects that are still the same object and
        // not phased out. Suspected only has a rules meaning on the battlefield.
        if g.bf(r).is_none() {
            continue;
        }

        for &attr in attrs {
            let altered = if attr == W::Suspect || attr == W::Suspected {
                set_suspected(g, r, activate)?
            } else if attr == W::Prepared {
                if activate {
                    if g.rel_get(rel::PREPARED, r).is_some()
                        || (g.fc(r).flags & ff::PREP) == 0
                    {
                        continue;
                    }
                    g.rel_set(rel::PREPARED, r, Ref::of(1))?;
                } else {
                    g.rel_clear(rel::PREPARED, r);
                }
                // Forge's Prepared case never sets `altered`.
                false
            } else {
                false
            };

            if altered && g.o(o, K::RememberAltered_) == Some(1) {
                g.rel_add(rel::REM, it.src, r)?;
            }
        }
    }

    Ok(())
}

/// Forge's Card.setSuspected: returns whether the status changed.
/// A suspected creature has menace and can't block.
fn set_suspected(g: &mut G, r: Ref, on: bool) -> R<bool> {
    let currently = g.rel_get(SUSPECTED, r).is_some();

    if on {
        if currently {
            return Ok(false);
        }

        let both = kw::MENACE | kw::NOBLOCK;
        if let Some(i) = find_kw_mask(g, both) {
            add_kw_tmp(g, r, i)?;
        } else {
            let Some(menace) = find_kw_mask(g, kw::MENACE) else {
                return Err(crate::state::bug());
            };
            let Some(noblock) = find_kw_mask(g, kw::NOBLOCK) else {
                return Err(crate::state::bug());
            };
            add_kw_tmp(g, r, menace)?;
            add_kw_tmp(g, r, noblock)?;
        }

        g.rel_add(SUSPECTED, r, r)?;
        Ok(true)
    } else {
        if !currently {
            return Ok(false);
        }
        g.tmp_end(|_, t| {
            t.who == SUSPECT_TMP && t.r == r && t.k == Tk::Kw
        });
        g.rel_clear(SUSPECTED, r);
        Ok(true)
    }
}

fn find_kw_mask(g: &mut G, mask: u64) -> Option<i16> {
    let mut i = 0;
    while i < g.m.kws.len() {
        if g.m.kws[i] == mask {
            return Some(i as i16);
        }
        i += 1;
    }
    None
}

fn add_kw_tmp(g: &mut G, r: Ref, mask_index: i16) -> R {
    let mut t = Tmp::default();
    t.r = r;
    t.k = Tk::Kw;
    t.dur = dur::PERM;
    t.a = mask_index;
    t.b = 0;
    t.ts = 0;
    t.src = r;
    t.who = SUSPECT_TMP;
    g.tmp_add(t)
}
