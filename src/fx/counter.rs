// @fx Counter counter: Defined Optional RememberCounteredCMC RememberForCounter DestroyPermanent RememberCountered RememberCounteredSA Destination DestinationChoice RememberTargets ConditionPlayerContains ConditionPlayerDefined NonBasicSpell
// @key Optional bool
// @key RememberCounteredCMC bool
// @key RememberForCounter bool
// @key DestroyPermanent bool
// @key RememberCountered bool
// @key RememberCounteredSA bool
// @key DestinationChoice words
// @key ConditionPlayerContains sel
// @key ConditionPlayerDefined def
// @key NonBasicSpell bool
use crate::{ir::*, state::*};

const D_GY: u8 = 0;
const D_EXILE: u8 = 1;
const D_HAND: u8 = 2;
const D_BF: u8 = 3;
const D_TOP: u8 = 4;
const D_BOTTOM: u8 = 5;

fn zone_dest(d: u16) -> R<u8> {
    if d == (1u16 << zn::GY) {
        Ok(D_GY)
    } else if d == (1u16 << zn::EXILE) {
        Ok(D_EXILE)
    } else if d == (1u16 << zn::HAND) {
        Ok(D_HAND)
    } else if d == (1u16 << zn::BF) {
        Ok(D_BF)
    } else {
        Err(Stop::Bug)
    }
}

fn word_dest(w: u16) -> R<u8> {
    if w == W::Graveyard {
        Ok(D_GY)
    } else if w == W::Exile {
        Ok(D_EXILE)
    } else if w == W::Hand {
        Ok(D_HAND)
    } else if w == W::Battlefield {
        Ok(D_BF)
    } else if w == W::TopOfLibrary {
        Ok(D_TOP)
    } else if w == W::BottomOfLibrary {
        Ok(D_BOTTOM)
    } else {
        Err(Stop::Bug)
    }
}

pub fn counter(g: &mut G, it: &mut It, o: Ix) -> R {
    let optional = g.o(o, K::Optional_).is_some();
    let rem_cmc = g.o(o, K::RememberCounteredCMC_).is_some();
    let rem_for = g.o(o, K::RememberForCounter_).is_some();
    let destroy_perm = g.o(o, K::DestroyPermanent_).is_some();
    let rem_countered = g.o(o, K::RememberCountered_).is_some();
    let rem_countered_sa = g.o(o, K::RememberCounteredSA_).is_some();
    let rem_targets = g.o(o, K::RememberTargets_).is_some();
    let non_basic = g.o(o, K::NonBasicSpell_).is_some();
    let destination = g.o(o, K::Destination_).unwrap_or(1u16 << zn::GY);
    let destination_choice = g.o(o, K::DestinationChoice_);

    if let Some(sel) = g.o(o, K::ConditionPlayerContains_) {
        let p = if let Some(d) = g.o(o, K::ConditionPlayerDefined_) {
            let l = g.defined(d, it);
            if l.n == 0 {
                return Ok(());
            }
            match l.v[0].player() {
                Some(p) => p,
                None => return Ok(()),
            }
        } else {
            it.ctl as usize
        };
        let mut cti = *it;
        cti.ctl = p as u8;
        let base = g.s.ctl[p] & g.live();
        if g.select(sel, base, &cti) == 0 {
            return Ok(());
        }
    }

    let targets = g.objs(it, o, D::None);

    for idx in 0..targets.n {
        let r = targets.v[idx];
        if !r.some() {
            continue;
        }

        if rem_targets {
            g.rel_add(rel::REM, it.src, r)?;
        }

        if r.player().is_some() {
            continue;
        }

        if optional && !g.yes(Qk::Yes, it.ctl as usize, it)? {
            return Ok(());
        }

        let Some(k) = g.on_stack(r) else {
            // Forge remembers the target card before checking whether there is
            // still a matching stack instance. Only the card itself can be
            // identified in this case.
            if rem_cmc {
                let n = g.cmc(r);
                g.rel_add(rel::REM, it.src, Ref::of(n as u16))?;
            }
            if rem_for {
                g.rel_add(rel::REM, it.src, r)?;
            }
            continue;
        };

        let ti = g.s.st[k];
        let host = ti.src;
        let is_spell = ti.k == Ak::Spell;

        // Remember before checking counterability / removing the stack object.
        if rem_cmc {
            let n = g.cmc(host);
            g.rel_add(rel::REM, it.src, Ref::of(n as u16))?;
        }
        if rem_for {
            g.rel_add(rel::REM, it.src, host)?;
        }

        // "Can't be countered" is a Counter replacement. A NonBasicSpell
        // counterspell is allowed to counter such a spell; other Counter
        // replacements still run normally.
        let counterable = g.counter_ok(host, it)?;
        if !counterable && !(is_spell && non_basic) {
            continue;
        }

        g.unstack(k);

        // DestinationChoice, like Forge's removeFromStack, is chosen once per
        // target after it leaves the stack, even when the target is an ability
        // (for which the destination is then ignored).
        let chosen_word = if let Some(l) = destination_choice {
            let src = g.m.li(l);
            if src.is_empty() || src.len() > 8 {
                return Err(Stop::Bug);
            }
            let mut opts = [0u16; 8];
            for i in 0..src.len() {
                opts[i] = src[i];
            }
            let pick = g.pick(Qk::Type, it.ctl as usize, it, &opts[..src.len()])?;
            Some(opts[pick])
        } else {
            None
        };

        if is_spell {
            let d = if let Some(w) = chosen_word {
                word_dest(w)?
            } else {
                zone_dest(destination)?
            };

            match d {
                D_GY => {
                    let _ = g.mv(host, zn::GY, it)?;
                }
                D_EXILE => {
                    let _ = g.mv(host, zn::EXILE, it)?;
                }
                D_HAND => {
                    let _ = g.mv(host, zn::HAND, it)?;
                }
                D_BF => {
                    // Forge: the spell is no longer cast; it enters under the
                    // activating player's control.
                    let _ = g.mv_at(host, zn::BF, 0, it.ctl as usize, it)?;
                }
                D_TOP => {
                    let _ = g.mv_at(host, zn::LIB, usize::MAX, it.ctl as usize, it)?;
                }
                D_BOTTOM => {
                    let _ = g.mv_at(host, zn::LIB, 0, it.ctl as usize, it)?;
                }
                _ => return Err(Stop::Bug),
            }
        } else {
            // An ability on the stack has no card to move; discard its stack
            // entity. Forge then optionally destroys the ability's source.
            g.cease(r.e);
            if destroy_perm {
                let _ = g.destroy(host, true, it)?;
            }
        }

        if rem_countered {
            // Remember the card in its current incarnation, if it moved.
            g.rel_add(rel::REM, it.src, g.now(host.e))?;
        }

        if rem_countered_sa {
            // The former stack object is the engine's representation of the
            // countered spell ability. Keep its original reference even after
            // it has left the stack.
            g.rel_add(rel::REM, it.src, r)?;
        }
    }

    Ok(())
}
