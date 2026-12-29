// @fx Seek seek: Condition Type Types Num DefinedCards Defined RememberFound ImprintFound
use crate::{ir::*, state::*};

const CHOSEN_SUB: u16 = 0xffff;

#[derive(Clone, Copy)]
enum SeekFilter {
    Any,
    Has(u16),
    Not(u16),
    Sub(u16),
    ChosenSub,
}

fn keep(g: &G, r: Ref, it: &It, f: SeekFilter) -> bool {
    match f {
        SeekFilter::Any => true,
        SeekFilter::Has(b) => g.types(r) & b != 0,
        SeekFilter::Not(b) => g.types(r) & b == 0,
        SeekFilter::Sub(s) => g.has_sub(r, s),
        SeekFilter::ChosenSub => {
            let s = g.rel_get(rel::TYPE, it.src).map_or(0, |v| v.u());
            s != 0 && g.has_sub(r, s)
        }
    }
}

fn word_filter(v: u16) -> Option<SeekFilter> {
    if v == W::Card {
        Some(SeekFilter::Any)
    } else if v == W::Permanent {
        Some(SeekFilter::Has(ty::PERMANENT))
    } else if v == W::Creature {
        Some(SeekFilter::Has(ty::CREATURE))
    } else if v == W::Land {
        Some(SeekFilter::Has(ty::LAND))
    } else if v == W::Artifact {
        Some(SeekFilter::Has(ty::ARTIFACT))
    } else if v == W::Enchantment {
        Some(SeekFilter::Has(ty::ENCHANTMENT))
    } else if v == W::Instant {
        Some(SeekFilter::Has(ty::INSTANT))
    } else if v == W::Sorcery {
        Some(SeekFilter::Has(ty::SORCERY))
    } else if v == W::Planeswalker {
        Some(SeekFilter::Has(ty::PLANESWALKER))
    } else if v == W::Battle {
        Some(SeekFilter::Has(ty::BATTLE))
    } else if v == W::Kindred || v == W::Tribal {
        Some(SeekFilter::Has(ty::KINDRED))
    } else if v == W::Legendary {
        Some(SeekFilter::Has(ty::LEGENDARY))
    } else if v == W::Basic {
        Some(SeekFilter::Has(ty::BASIC))
    } else if v == W::Snow {
        Some(SeekFilter::Has(ty::SNOW))
    } else if v == W::World {
        Some(SeekFilter::Has(ty::WORLD))
    } else if v == W::Emblem
        || v == W::Conspiracy
        || v == W::Plane
        || v == W::Phenomenon
        || v == W::Scheme
        || v == W::Vanguard
        || v == W::Dungeon
    {
        Some(SeekFilter::Has(ty::OTHER))
    } else if v == W::nonPermanent {
        Some(SeekFilter::Not(ty::PERMANENT))
    } else if v == W::nonCreature {
        Some(SeekFilter::Not(ty::CREATURE))
    } else if v == W::nonLand {
        Some(SeekFilter::Not(ty::LAND))
    } else if v == W::nonArtifact {
        Some(SeekFilter::Not(ty::ARTIFACT))
    } else if v == W::nonEnchantment {
        Some(SeekFilter::Not(ty::ENCHANTMENT))
    } else if v == W::nonInstant {
        Some(SeekFilter::Not(ty::INSTANT))
    } else if v == W::nonSorcery {
        Some(SeekFilter::Not(ty::SORCERY))
    } else if v == W::nonPlaneswalker {
        Some(SeekFilter::Not(ty::PLANESWALKER))
    } else if v == W::nonBattle {
        Some(SeekFilter::Not(ty::BATTLE))
    } else if v == W::nonKindred {
        Some(SeekFilter::Not(ty::KINDRED))
    } else if v == W::nonLegendary {
        Some(SeekFilter::Not(ty::LEGENDARY))
    } else if v == W::nonBasic {
        Some(SeekFilter::Not(ty::BASIC))
    } else if v == W::nonSnow {
        Some(SeekFilter::Not(ty::SNOW))
    } else if v == W::nonWorld {
        Some(SeekFilter::Not(ty::WORLD))
    } else {
        None
    }
}

fn cond_word(g: &G, w: u16, it: &It) -> bool {
    let you = it.ctl as usize;
    if w == W::Kicked {
        it.kick != 0
    } else if w == W::PlayerTurn {
        g.s.ap as usize == you
    } else if w == W::NotPlayerTurn {
        g.s.ap as usize != you
    } else if w == W::Threshold {
        g.list(zn::GY, you).len() >= 7
    } else if w == W::Hellbent {
        g.list(zn::HAND, you).is_empty()
    } else if w == W::Metalcraft {
        (g.s.ctl[you] & g.s.ty[2]).count_ones() >= 3
    } else if w == W::Delirium {
        let mut t = 0u16;
        for &e in g.list(zn::GY, you) {
            t |= g.m.faces[g.s.ef[e as usize] as usize].types;
        }
        (t & 0x1ff).count_ones() >= 4
    } else {
        false
    }
}

fn seek_one(
    g: &mut G,
    it: &It,
    defined_cards: Option<Ix>,
    seeker: usize,
    filt: SeekFilter,
    seek_num: i32,
    sought: &mut [Ref; NE],
    sn: &mut usize,
) -> R {
    let mut pool = [NO; NE];
    let mut pn = 0usize;

    if let Some(d) = defined_cards {
        let l = g.defined(d, it);
        for r in l.s() {
            if r.e >= 3 && g.cur(*r) && pn < NE {
                pool[pn] = *r;
                pn += 1;
            }
        }
    } else {
        let lib = g.list(zn::LIB, seeker);
        for &e in lib {
            if pn == NE {
                break;
            }
            pool[pn] = g.now(e);
            pn += 1;
        }
    }

    if pn == 0 {
        return Ok(());
    }

    if !matches!(filt, SeekFilter::Any) {
        let mut k = 0usize;
        for i in 0..pn {
            let r = pool[i];
            if keep(g, r, it, filt) {
                pool[k] = r;
                k += 1;
            }
        }
        pn = k;
    }

    if pn == 0 {
        return Ok(());
    }

    let mut take = seek_num as usize;
    if take > pn {
        take = pn;
    }

    // Aggregates.random(pool, seekNum): choose the whole subset before moving any of it.
    let mut chosen = [NO; NE];
    if take == pn {
        for i in 0..take {
            chosen[i] = pool[i];
        }
    } else {
        let mut rem = pn;
        for i in 0..take {
            let j = if rem > 1 { g.rnd(rem) } else { 0 };
            chosen[i] = pool[j];
            rem -= 1;
            pool[j] = pool[rem];
        }
    }

    // Forge only remembers/imprints cards that ended up in the hand.
    for i in 0..take {
        let card = chosen[i];
        if card.e < 3 {
            continue;
        }

        // moveToHand on a card already in hand is a no-op in Forge, but the
        // resulting card is still in the hand and therefore counts as sought.
        if g.cur(card) && g.s.zone[card.e as usize] == zn::HAND {
            if *sn < NE {
                sought[*sn] = card;
                *sn += 1;
            }
            continue;
        }

        let moved = g.mv(card, zn::HAND, it)?;

        let landed = if moved.some() {
            if g.cur(moved) && g.s.zone[moved.e as usize] == zn::HAND {
                Some(moved)
            } else {
                None
            }
        } else if g.s.zone[card.e as usize] == zn::HAND {
            // A replacement effect may have moved it to the hand instead.
            let r = g.now(card.e);
            if g.cur(r) {
                Some(r)
            } else {
                None
            }
        } else {
            None
        };

        if let Some(r) = landed {
            if *sn < NE {
                sought[*sn] = r;
                *sn += 1;
            }
        }
    }

    Ok(())
}

pub fn seek(g: &mut G, it: &mut It, o: Ix) -> R {
    if let Some(w) = g.o(o, K::Condition_) {
        if !cond_word(g, w, it) {
            return Ok(());
        }
    }

    let seek_num = g.n(o, K::Num_, it, 1);
    if seek_num <= 0 {
        return Ok(());
    }

    let defined_cards = g.o(o, K::DefinedCards_);
    let remember = g.o(o, K::RememberFound_).is_some();
    let imprint = g.o(o, K::ImprintFound_).is_some();
    let types_opt = g.o(o, K::Types_);
    let type_opt = g.o(o, K::Type_);
    let seekers = g.objs(it, o, D::You);

    for sr in seekers.s() {
        let Some(seeker) = sr.player() else {
            continue;
        };

        let mut sought = [NO; NE];
        let mut sn = 0usize;

        if let Some(tl) = types_opt {
            let m = g.m;
            let l = m.li(tl);
            if !l.is_empty() {
                let mut mask = l[0];
                while mask != 0 {
                    let b = mask & mask.wrapping_neg();
                    seek_one(
                        g,
                        it,
                        defined_cards,
                        seeker,
                        SeekFilter::Has(b),
                        seek_num,
                        &mut sought,
                        &mut sn,
                    )?;
                    mask &= mask - 1;
                }
                for &sub in &l[1..] {
                    if sub == 0 {
                        continue;
                    }
                    let f = if sub == CHOSEN_SUB {
                        SeekFilter::ChosenSub
                    } else {
                        SeekFilter::Sub(sub)
                    };
                    seek_one(
                        g,
                        it,
                        defined_cards,
                        seeker,
                        f,
                        seek_num,
                        &mut sought,
                        &mut sn,
                    )?;
                }
            }
        } else if let Some(v) = type_opt {
            let Some(f) = word_filter(v) else {
                return Err(Stop::Bug);
            };
            seek_one(
                g,
                it,
                defined_cards,
                seeker,
                f,
                seek_num,
                &mut sought,
                &mut sn,
            )?;
        } else {
            seek_one(
                g,
                it,
                defined_cards,
                seeker,
                SeekFilter::Any,
                seek_num,
                &mut sought,
                &mut sn,
            )?;
        }

        if sn > 0 {
            for i in 0..sn {
                let r = sought[i];
                if remember {
                    g.rel_add(rel::REM, it.src, r)?;
                }
                if imprint {
                    g.rel_add(rel::IMP, it.src, r)?;
                }
            }
        }
    }

    g.flush_cz()?;
    Ok(())
}
