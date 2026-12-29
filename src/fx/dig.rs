// @fx Dig dig: DigNum ChangeNum DestinationZone ChangeValid Defined Optional DestinationZone2 RestRandomOrder LibraryPosition LibraryPosition2 Tapped Imprint RememberChanged RememberRevealed ImprintRevealed SkipReorder Choser SetChosenPlayer PromptToSkipOptionalAbility ForgetOtherRemembered ExileWithCounters WithCounters RandomChange DestZone2Optional Condition ConditionNotPresent ConditionZone ConditionDefined ConditionCompare FromBottom WithTotalCMC ForEachColorPair WithDifferentPowers RememberMovedToZone DefinedExiler GainControl Attacking RevealOptional
// @key DigNum amt
// @key ChangeNum amt
// @key DestinationZone zone
// @key DestinationZone2 zone
// @key ChangeValid sel
// @key Defined def
// @key Optional bool
// @key RestRandomOrder bool
// @key LibraryPosition num
// @key LibraryPosition2 num
// @key Tapped bool
// @key Imprint bool
// @key RememberChanged bool
// @key RememberRevealed bool
// @key ImprintRevealed bool
// @key SkipReorder bool
// @key Choser def
// @key SetChosenPlayer bool
// @key PromptToSkipOptionalAbility bool
// @key ForgetOtherRemembered bool
// @key ExileWithCounters ctr
// @key WithCounters ctr
// @key RandomChange bool
// @key DestZone2Optional bool
// @key Condition condw
// @key FromBottom bool
// @key WithTotalCMC amt
// @key ForEachColorPair bool
// @key WithDifferentPowers bool
// @key RememberMovedToZone num
// @key DefinedExiler def
// @key GainControl def
// @key Attacking bool
// @key RevealOptional bool
use crate::{ir::*, state::*};

/// Forge's `LibraryPosition$`: 0 is the top, -1 (the default) is the bottom.
/// Other values place the card among the unknown part of the library.
fn lib_pos(v: i32) -> usize {
    if v == 0 {
        usize::MAX
    } else if v < 0 {
        0
    } else {
        1
    }
}

fn remove_card(l: &mut List, r: Ref) -> bool {
    if let Some(i) = l.s().iter().position(|x| *x == r) {
        for k in i + 1..l.n {
            l.v[k - 1] = l.v[k];
        }
        l.n -= 1;
        true
    } else {
        false
    }
}

fn take_at(l: &mut List, i: usize) -> Ref {
    let r = l.v[i];
    for k in i + 1..l.n {
        l.v[k - 1] = l.v[k];
    }
    l.n -= 1;
    r
}

fn reverse_list(l: &mut List) {
    let n = l.n;
    for i in 0..n / 2 {
        l.v.swap(i, n - 1 - i);
    }
}

fn shuffle_list(g: &mut G<'_>, l: &mut List) {
    if l.n <= 1 {
        return;
    }
    let mut i = l.n - 1;
    while i > 0 {
        let j = g.rnd(i + 1);
        l.v.swap(i, j);
        i -= 1;
    }
}

/// Ask a player to order cards one at a time.
fn ask_order(g: &mut G<'_>, who: usize, it: &It, cards: &List) -> R<List> {
    let mut rest = *cards;
    let mut out = List::new();
    let mut opts = [0u16; NLIST];
    while rest.n > 1 {
        for i in 0..rest.n {
            opts[i] = rest.v[i].u();
        }
        let k = g.pick(Qk::Order, who, it, &opts[..rest.n])?;
        out.push(take_at(&mut rest, k));
    }
    if rest.n > 0 {
        out.push(rest.v[0]);
    }
    Ok(out)
}

fn set_final(top: &List, fin: &mut [Ref; NLIST], old: Ref, new: Ref) {
    for i in 0..top.n {
        if top.v[i] == old {
            fin[i] = new;
            return;
        }
    }
}

/// The bottom `n` cards of a library, bottom-first. Unknown cards are taken
/// as an unordered bag, like the top-card helper in zone.rs.
fn take_bottom(g: &mut G<'_>, p: usize, n: usize) -> R<List> {
    let mut out = List::new();
    if n == 0 {
        return Ok(out);
    }
    let len = g.list(zn::LIB, p).len();
    if len == 0 {
        return Ok(out);
    }
    let n = n.min(len).min(NLIST);
    let mut arr = [0u8; 128];
    arr[..len].copy_from_slice(g.list(zn::LIB, p));

    let kb = (g.s.kb[p] as usize).min(len);
    let kn = (g.s.kn[p] as usize).min(len - kb);
    let u_start = kb;
    let u_end = len - kn;
    let u = u_end.saturating_sub(u_start);

    let mut left = n;

    // Known bottom cards, from the bottom upward.
    let take_bottom_known = kb.min(left);
    for i in 0..take_bottom_known {
        out.push(g.now(arr[i]));
    }
    left -= take_bottom_known;

    // Unknown cards: choose a random subset and random order.
    if left > 0 && u > 0 {
        let take_u = left.min(u);
        let mut avail = [0u8; 128];
        for i in 0..u {
            avail[i] = (u_start + i) as u8;
        }
        let mut an = u;
        for _ in 0..take_u {
            let j = g.rnd(an);
            let idx = avail[j] as usize;
            an -= 1;
            avail[j] = avail[an];
            out.push(g.now(arr[idx]));
        }
        left -= take_u;
    }

    // If the requested range reaches the known top cards, take those that
    // are nearest the bottom first.
    if left > 0 && kn > 0 {
        let start = len - kn;
        let take_kn = left.min(kn);
        for i in 0..take_kn {
            out.push(g.now(arr[start + i]));
        }
    }
    Ok(out)
}

/// Forge's `handleExiledWith`, including `DefinedExiler`.
fn exiler(g: &G<'_>, it: &It, o: Ix) -> Ref {
    if let Some(d) = g.o(o, K::DefinedExiler_) {
        let l = g.defined(d, it);
        if let Some(r) = l.s().first() {
            if r.player().is_some() {
                return *r;
            }
        }
    }
    pl(it.ctl as usize)
}

/// Forge's `addToCombat` for the `Attacking` parameter. Putting a creature
/// onto the battlefield attacking does not count as declaring it as an
/// attacker, so no Attacks trigger is generated here.
fn add_attacker(g: &mut G<'_>, r: Ref, it: &It) -> R {
    let Some(i) = g.bf(r) else {
        return Ok(());
    };
    if g.s.types[i] & ty::CREATURE == 0 {
        return Ok(());
    }
    if g.s.ph < ph::BEGIN || g.s.ph > ph::ENDC {
        return Ok(());
    }
    let attacking_player = g.s.ap as usize;
    if g.sctl(i) != attacking_player {
        return Ok(());
    }
    let defender = pl(attacking_player ^ 1);
    g.s.atk |= 1 << i;
    g.s.dfn[i] = defender;
    g.touch();
    Ok(())
}

/// The word conditions `Condition$` can carry for an effect.
fn condition_word(g: &G<'_>, w: u16, it: &It) -> bool {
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

/// Forge's `ConditionNotPresent`: the same presence test as
/// `ConditionPresent`, with the result negated.
fn condition_not_present(g: &G<'_>, it: &It, o: Ix, sel: Ix) -> bool {
    let count = if let Some(d) = g.o(o, K::ConditionDefined_) {
        let mut n = 0i32;
        for r in g.defined(d, it).s() {
            if g.is(sel, *r, it) {
                n += 1;
            }
        }
        n
    } else {
        let zones = g
            .o(o, K::ConditionZone_)
            .unwrap_or(1u16 << zn::BF) as u8;
        g.find(zones, sel, it).n as i32
    };
    if let Some(c) = g.o(o, K::ConditionCompare_) {
        !g.cmp(c, count, it)
    } else {
        count == 0
    }
}

/// Forge's `DigEffect`.
pub fn dig(g: &mut G, it: &mut It, o: Ix) -> R {
    if let Some(w) = g.o(o, K::Condition_) {
        if !condition_word(g, w, it) {
            return Ok(());
        }
    }
    if let Some(sel) = g.o(o, K::ConditionNotPresent_) {
        if !condition_not_present(g, it, o, sel) {
            return Ok(());
        }
    }

    let dig_num = g.n(o, K::DigNum_, it, 0);
    if dig_num <= 0 {
        return Ok(());
    }

    let dest1 = g
        .o(o, K::DestinationZone_)
        .map_or(zn::HAND, |z| z as u8);
    let dest2 = g
        .o(o, K::DestinationZone2_)
        .map_or(zn::LIB, |z| z as u8);
    let lib_pos1 = g
        .o(o, K::LibraryPosition_)
        .map_or(-1, |v| v as i16 as i32);
    let lib_pos2 = g
        .o(o, K::LibraryPosition2_)
        .map_or(-1, |v| v as i16 as i32);

    let change_valid = g.o(o, K::ChangeValid_);
    let optional = g.o(o, K::Optional_) == Some(1);
    let skip_reorder = g.o(o, K::SkipReorder_) == Some(1);
    let random_order = g.o(o, K::RestRandomOrder_) == Some(1);
    let may_skip = g.o(o, K::PromptToSkipOptionalAbility_) == Some(1);
    let remember_changed = g.o(o, K::RememberChanged_) == Some(1);
    let remember_revealed = g.o(o, K::RememberRevealed_) == Some(1);
    let imprint = g.o(o, K::Imprint_) == Some(1);
    let imprint_revealed = g.o(o, K::ImprintRevealed_) == Some(1);
    let tapped = g.o(o, K::Tapped_) == Some(1);
    let attacking = g.o(o, K::Attacking_) == Some(1);
    let reveal_optional = g.o(o, K::RevealOptional_) == Some(1);
    let with_counters = g.o(o, K::WithCounters_).map(|x| x as u8);
    let exile_counters = g.o(o, K::ExileWithCounters_).map(|x| x as u8);
    let random_change = g.o(o, K::RandomChange_) == Some(1);
    let forget_remembered = g.o(o, K::ForgetOtherRemembered_) == Some(1);
    let dest2_optional = g.o(o, K::DestZone2Optional_) == Some(1);
    let choser_def = g.o(o, K::Choser_);
    let set_chosen_player = g.o(o, K::SetChosenPlayer_) == Some(1);

    let from_bottom = g.o(o, K::FromBottom_) == Some(1);
    let gain_control = g.o(o, K::GainControl_).is_some();
    let total_cmc = g.o(o, K::WithTotalCMC_).is_some();
    let mut tot_cmc = if total_cmc {
        g.n(o, K::WithTotalCMC_, it, 0)
    } else {
        0
    };
    let foreach_color_pair = g.o(o, K::ForEachColorPair_) == Some(1);
    let different_powers = g.o(o, K::WithDifferentPowers_) == Some(1);

    let mut rem_zone1 = remember_changed;
    let mut rem_zone2 = false;
    if let Some(v) = g.o(o, K::RememberMovedToZone_) {
        let mut t = (v as i16 as i32).abs();
        while t > 0 {
            let d = t % 10;
            if d == 1 {
                rem_zone1 = true;
            }
            if d == 2 {
                rem_zone2 = true;
            }
            t /= 10;
        }
    }

    let mut change_num = 1i32;
    let mut change_all = false;
    let mut any_number = false;
    if let Some(a) = g.o(o, K::ChangeNum_) {
        let n = g.amt(a, it);
        if n == i16::MAX as i32 {
            change_all = true;
        } else if n == i16::MIN as i32 {
            any_number = true;
        } else {
            change_num = n;
        }
    }

    let activator = it.ctl as usize;
    let host_ctl = g.ctl(it.src);
    let mut chooser = activator;
    let players = g.objs(it, o, D::You);

    for pr in players.s() {
        let Some(p) = pr.player() else {
            continue;
        };

        let mut top = if from_bottom {
            take_bottom(g, p, dig_num.max(0) as usize)?
        } else {
            g.top(p, dig_num.max(0) as usize)?
        };
        if top.n == 0 {
            continue;
        }

        let has_revealed = if reveal_optional {
            g.yes(Qk::Yes, p, it)?
        } else {
            true
        };

        let mut finals = [NO; NLIST];

        if let Some(d) = choser_def {
            let defined = g.defined(d, it);
            let mut choosers = List::new();
            for r in defined.s() {
                if r.player().is_some() {
                    choosers.push(*r);
                }
            }
            if choosers.n > 0 {
                let chosen = g.one_of(Qk::Player, activator, it, &choosers, false)?;
                if let Some(q) = chosen.player() {
                    chooser = q;
                }
            }
            if set_chosen_player {
                g.rel_set(rel::CHP, it.src, pl(chooser))?;
            }
        }

        let mut valid = List::new();
        if total_cmc {
            for r in top.s() {
                if g.cmc(*r) <= tot_cmc {
                    valid.push(*r);
                }
            }
        } else {
            valid = top;
        }
        if let Some(sel) = change_valid {
            let mut fit = *it;
            fit.ctl = host_ctl as u8;
            let mut filtered = List::new();
            for r in valid.s() {
                if g.is(sel, *r, &fit) {
                    filtered.push(*r);
                }
            }
            valid = filtered;
        }

        // Optional abilities that ask whether to proceed at all.
        if optional && may_skip && valid.n > 0 {
            if !g.yes(Qk::Yes, p, it)? {
                if has_revealed && (remember_revealed || imprint_revealed) {
                    for r in top.s() {
                        if g.cur(*r) {
                            if remember_revealed {
                                g.rel_add(rel::REM, it.src, *r)?;
                            }
                            if imprint_revealed {
                                g.rel_add(rel::IMP, it.src, *r)?;
                            }
                        }
                    }
                }
                return Ok(());
            }
        }

        let mut moved = List::new();
        if change_all {
            moved = valid;
        } else if random_change {
            let count = change_num.max(0) as usize;
            let mut pool = valid;
            let take = count.min(pool.n);
            for _ in 0..take {
                let k = g.rnd(pool.n);
                let r = pool.v[k];
                moved.push(r);
                remove_card(&mut pool, r);
            }
        } else if total_cmc {
            while valid.n > 0 && (any_number || (moved.n as i32) < change_num) {
                let chosen = g.one_of(Qk::Card, chooser, it, &valid, any_number || optional)?;
                if !chosen.some() {
                    break;
                }
                moved.push(chosen);
                remove_card(&mut valid, chosen);
                tot_cmc -= g.cmc(chosen);
                let mut filtered = List::new();
                for r in valid.s() {
                    if g.cmc(*r) <= tot_cmc {
                        filtered.push(*r);
                    }
                }
                valid = filtered;
            }
        } else if foreach_color_pair {
            // MagicColor.COLORPAIR: all unordered two-color combinations.
            let pairs: [u8; 10] = [3, 5, 9, 17, 6, 10, 18, 12, 20, 24];
            for pair in pairs {
                let mut matches = List::new();
                for r in valid.s() {
                    if g.color(*r) == pair {
                        matches.push(*r);
                    }
                }
                if matches.n > 0 {
                    let chosen = g.one_of(Qk::Card, chooser, it, &matches, false)?;
                    if chosen.some() {
                        moved.push(chosen);
                    }
                }
            }
        } else if different_powers {
            while valid.n > 0 && (any_number || (moved.n as i32) < change_num) {
                let chosen = g.one_of(Qk::Card, p, it, &valid, true)?;
                if !chosen.some() {
                    break;
                }
                moved.push(chosen);
                let pw = g.power(chosen);
                let mut filtered = List::new();
                for r in valid.s() {
                    if g.power(*r) != pw {
                        filtered.push(*r);
                    }
                }
                valid = filtered;
            }
        } else if valid.n > 0 {
            let max = if any_number {
                valid.n
            } else {
                (change_num.max(0) as usize).min(valid.n)
            };
            let min = if any_number || optional { 0 } else { max };
            if max > 0 {
                moved = g.some_of(Qk::Card, chooser, it, &valid, min, max)?;
            }
        }

        if forget_remembered {
            g.rel_clear(rel::REM, it.src);
        }

        reverse_list(&mut moved);

        let mut rest = top;

        for old_ref in moved.s() {
            let old = *old_ref;
            let mut new_ref = NO;

            if dest1 == zn::LIB {
                new_ref = g.mv_at(old, zn::LIB, lib_pos(lib_pos1), p, it)?;
            } else if dest1 == zn::BF {
                if tapped {
                    g.etbtap = true;
                }
                if let Some(k) = with_counters {
                    if (g.netbc as usize) < g.etbc.len() {
                        g.etbc[g.netbc as usize] = (k, 1);
                        g.netbc += 1;
                    }
                }
                let enter_ctl = if gain_control {
                    activator
                } else {
                    g.s.own[old.e as usize] as usize
                };
                new_ref = g.mv_at(old, zn::BF, 0, enter_ctl, it)?;
            } else if dest1 == zn::EXILE {
                new_ref = g.mv(old, zn::EXILE, it)?;
                if new_ref.some() {
                    if let Some(k) = exile_counters {
                        g.ctr_add(new_ref, k, 1, it)?;
                    }
                    let is_token = {
                        let e = new_ref.e as usize;
                        g.s.etok[e / 64] >> (e % 64) & 1 != 0
                    };
                    if !is_token {
                        let _ = exiler(g, it, o);
                        g.rel_add(rel::EXW, it.src, new_ref)?;
                    }
                }
            } else {
                new_ref = g.mv(old, dest1, it)?;
            }

            if new_ref.some() {
                if dest1 == zn::BF && attacking {
                    add_attacker(g, new_ref, it)?;
                }
                remove_card(&mut rest, old);
                set_final(&top, &mut finals, old, new_ref);

                if imprint {
                    g.rel_add(rel::IMP, it.src, new_ref)?;
                }
                if rem_zone1 {
                    g.rel_add(rel::REM, it.src, new_ref)?;
                }
            }
        }

        let mut move_rest = rest.n > 0;
        if move_rest && dest2_optional {
            move_rest = g.yes(Qk::Yes, p, it)?;
        }

        if move_rest {
            if dest2 == zn::LIB || dest2 == zn::GY {
                let mut after = rest;
                if random_order {
                    shuffle_list(g, &mut after);
                } else if !skip_reorder && rest.n > 1 {
                    if dest2 == zn::GY {
                        after = ask_order(g, p, it, &rest)?;
                    } else {
                        after = ask_order(g, chooser, it, &rest)?;
                    }
                }

                for old_ref in after.s() {
                    let old = *old_ref;
                    let new_ref = if dest2 == zn::LIB {
                        g.mv_at(old, zn::LIB, lib_pos(lib_pos2), p, it)?
                    } else {
                        g.mv(old, zn::GY, it)?
                    };
                    if new_ref.some() {
                        set_final(&top, &mut finals, old, new_ref);
                        if rem_zone2 {
                            g.rel_add(rel::REM, it.src, new_ref)?;
                        }
                    }
                }
            } else {
                for old_ref in rest.s() {
                    let old = *old_ref;
                    if dest2 == zn::EXILE {
                        let new_ref = g.mv(old, zn::EXILE, it)?;
                        if new_ref.some() {
                            if let Some(k) = exile_counters {
                                g.ctr_add(new_ref, k, 1, it)?;
                            }
                            let is_token = {
                                let e = new_ref.e as usize;
                                g.s.etok[e / 64] >> (e % 64) & 1 != 0
                            };
                            if !is_token {
                                let _ = exiler(g, it, o);
                                g.rel_add(rel::EXW, it.src, new_ref)?;
                            }
                            if rem_zone2 {
                                g.rel_add(rel::REM, it.src, new_ref)?;
                            }
                            set_final(&top, &mut finals, old, new_ref);
                        }
                    } else if dest2 == zn::BF {
                        let enter_ctl = g.s.own[old.e as usize] as usize;
                        let new_ref = g.mv_at(old, zn::BF, 0, enter_ctl, it)?;
                        if new_ref.some() {
                            set_final(&top, &mut finals, old, new_ref);
                        }
                    } else {
                        let new_ref = g.mv(old, dest2, it)?;
                        if new_ref.some() {
                            set_final(&top, &mut finals, old, new_ref);
                        }
                    }
                }
            }
        }

        let add_revealed = has_revealed && remember_revealed && !forget_remembered;
        let add_imprint_revealed = has_revealed && imprint_revealed;
        if add_revealed || add_imprint_revealed {
            for i in 0..top.n {
                let mut r = finals[i];
                if !r.some() {
                    let old = top.v[i];
                    if g.cur(old) {
                        r = old;
                    }
                }
                if r.some() {
                    if add_revealed {
                        g.rel_add(rel::REM, it.src, r)?;
                    }
                    if add_imprint_revealed {
                        g.rel_add(rel::IMP, it.src, r)?;
                    }
                }
            }
        }
    }

    Ok(())
}
