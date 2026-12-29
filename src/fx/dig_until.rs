// @fx DigUntil dig_until: Valid Amount MaxRevealed MinTotalCMC Defined FoundDestination RevealedDestination Optional OptionalFoundMove OptionalNoDestination NoneFoundDestination NoneFoundLibraryPosition FoundLibraryPosition RevealedLibraryPosition Shuffle ShuffleCondition NoMoveFound NoMoveRevealed RevealRandomOrder RememberFound RememberRevealed ImprintFound ImprintRevealed ForgetOtherRemembered GainControl Tapped
// @key Valid sel
// @key MaxRevealed amt
// @key MinTotalCMC amt
// @key FoundDestination zone
// @key RevealedDestination zone
// @key Optional bool
// @key OptionalFoundMove bool
// @key OptionalNoDestination zone
// @key NoneFoundDestination zone
// @key NoneFoundLibraryPosition amt
// @key FoundLibraryPosition amt
// @key RevealedLibraryPosition amt
// @key Shuffle bool
// @key ShuffleCondition word
// @key NoMoveFound bool
// @key NoMoveRevealed bool
// @key RevealRandomOrder bool
// @key RememberFound bool
// @key RememberRevealed bool
// @key ImprintFound bool
// @key ImprintRevealed bool
// @key ForgetOtherRemembered bool
// @key Tapped bool
use crate::{ir::*, state::*};

/// Reveal cards from the top of a player's library until a matching card is found,
/// then move the found cards and the rest according to their destinations.
pub fn dig_until(g: &mut G, it: &mut It, o: Ix) -> R {
    let until_amount = g.n(o, K::Amount_, it, 1);
    if until_amount == 0 {
        return Ok(());
    }

    let max_revealed = if g.o(o, K::MaxRevealed_).is_some() {
        Some(g.n(o, K::MaxRevealed_, it, 0))
    } else {
        None
    };
    let total_cmc = if g.o(o, K::MinTotalCMC_).is_some() {
        Some(g.n(o, K::MinTotalCMC_, it, 0))
    } else {
        None
    };

    let valid = g.o(o, K::Valid_).unwrap_or(0);
    let remember_found = g.o(o, K::RememberFound_) == Some(1);
    let imprint_found = g.o(o, K::ImprintFound_) == Some(1);
    let forget_other = g.o(o, K::ForgetOtherRemembered_) == Some(1);

    let mut found_dest = g.o(o, K::FoundDestination_).map(|z| z as u8);
    let optional_no_destination = g
        .o(o, K::OptionalNoDestination_)
        .map_or(zn::NONE, |z| z as u8);
    let found_lib_pos = g.n(o, K::FoundLibraryPosition_, it, 0);

    let revealed_dest = g.o(o, K::RevealedDestination_).map(|z| z as u8);
    let revealed_lib_pos = g.n(o, K::RevealedLibraryPosition_, it, 0);

    let none_found_dest = g.o(o, K::NoneFoundDestination_).map(|z| z as u8);
    let none_found_lib_pos = g.n(o, K::NoneFoundLibraryPosition_, it, 0);

    let optional = g.o(o, K::Optional_) == Some(1);
    let optional_found = g.o(o, K::OptionalFoundMove_) == Some(1);
    let gain_control = g.o(o, K::GainControl_) == Some(1);
    let tapped_opt = g.o(o, K::Tapped_) == Some(1);
    let no_move_found = g.o(o, K::NoMoveFound_) == Some(1);
    let no_move_revealed = g.o(o, K::NoMoveRevealed_) == Some(1);
    let reveal_random_order = g.o(o, K::RevealRandomOrder_) == Some(1);
    let remember_revealed = g.o(o, K::RememberRevealed_) == Some(1);
    let imprint_revealed = g.o(o, K::ImprintRevealed_) == Some(1);

    let shuffle_condition = g.o(o, K::ShuffleCondition_);
    let mut shuffle = g.o(o, K::Shuffle_) == Some(1);

    // Computed before the player loop, as in Forge; optional-found moves mutate found_dest afterwards.
    let sequential = revealed_dest.is_some() && revealed_dest == found_dest;

    let target_players = g.objs(it, o, D::You);
    let mut pi = 0;
    while pi < target_players.n {
        let target = target_players.v[pi];
        pi += 1;
        if !target.some() {
            continue;
        }
        let p = match target.player() {
            Some(q) => q,
            None => g.ctl(target),
        };

        if optional && !g.yes(Qk::Yes, p, it)? {
            continue;
        }

        let mut found = List::new();
        let mut revealed = List::new();
        let mut rest_cmc = total_cmc;

        let mut max_to_dig = g.list(zn::LIB, p).len() as i32;
        if let Some(mr) = max_revealed {
            if mr < max_to_dig {
                max_to_dig = mr;
            }
        }

        let mut di = 0i32;
        while di < max_to_dig {
            g.know(p, di as usize + 1)?;
            let len = g.list(zn::LIB, p).len();
            if di as usize >= len {
                break;
            }
            let e = g.list(zn::LIB, p)[len - 1 - di as usize];
            let c = g.now(e);
            revealed.push(c);

            if let Some(rc) = rest_cmc {
                rest_cmc = Some(rc - g.cmc(c));
                if rest_cmc.unwrap() <= 0 {
                    break;
                }
            } else if g.is(valid, c, it) {
                found.push(c);
                if forget_other {
                    g.rel_clear(rel::REM, it.src);
                }
                if found.n as i32 == until_amount {
                    break;
                }
            }
            di += 1;
        }

        // Preserve the matching cards before OptionalFoundMove may remove some from `found`.
        let initial_found = found;

        if shuffle {
            if let Some(sc) = shuffle_condition {
                if sc == W::NoneFound {
                    shuffle = found.n == 0;
                }
            }
        }

        if found_dest.is_some() {
            if sequential {
                let mut j = 0;
                while j < revealed.n {
                    let c = revealed.v[j];
                    if optional_found && !g.yes(Qk::Yes, p, it)? {
                        if optional_no_destination == zn::NONE {
                            remove_at(g, &mut revealed, j);
                            continue;
                        } else {
                            found_dest = Some(optional_no_destination);
                        }
                    }
                    let d = found_dest.unwrap_or(zn::NONE);
                    if d == zn::BF || !no_move_found {
                        put_card(
                            g,
                            it,
                            c,
                            d,
                            found_lib_pos,
                            gain_control,
                            tapped_opt,
                        )?;
                    }
                    j += 1;
                }
            } else {
                let mut j = 0;
                while j < found.n {
                    let c = found.v[j];
                    if optional_found && !g.yes(Qk::Yes, p, it)? {
                        if optional_no_destination == zn::NONE {
                            remove_at(g, &mut found, j);
                            continue;
                        } else {
                            found_dest = Some(optional_no_destination);
                        }
                    }
                    let d = found_dest.unwrap_or(zn::NONE);
                    if d == zn::BF || !no_move_found {
                        put_card(
                            g,
                            it,
                            c,
                            d,
                            found_lib_pos,
                            gain_control,
                            tapped_opt,
                        )?;
                    }
                    j += 1;
                }
            }
            remove_all(g, &mut revealed, &found);
        }

        // The set remembered/imprinted by RememberRevealed is taken before shuffling/moving.
        let revealed_for_mem = revealed;

        if reveal_random_order {
            shuffle_list(g, &mut revealed);
        }

        if !(no_move_revealed || sequential) {
            let mut final_dest = revealed_dest;
            let mut final_pos = revealed_lib_pos;

            if none_found_dest.is_some() && (found.n as i32) < until_amount {
                final_dest = none_found_dest;
                final_pos = none_found_lib_pos;
            }

            if let Some(dest) = final_dest {
                let known = dest != zn::LIB && dest != zn::HAND && dest != zn::NONE;
                if revealed.n >= 2
                    && (known
                        || (dest == zn::LIB && !shuffle && !reveal_random_order))
                {
                    revealed = order_list(g, p, it, &revealed)?;
                }

                let n = revealed.n;
                let mut k = 0;
                while k < n {
                    let r = revealed.v[k];
                    put_card(g, it, r, dest, final_pos, false, false)?;
                    k += 1;
                }
            }
        }

        // Add remembered/imprinted relations after all moves, using the cards' current Ref values.
        if remember_found {
            if forget_other {
                if initial_found.n > 0 {
                    let r = initial_found.v[initial_found.n - 1];
                    add_current(g, rel::REM, it.src, r)?;
                }
            } else {
                let mut k = 0;
                while k < initial_found.n {
                    let r = initial_found.v[k];
                    add_current(g, rel::REM, it.src, r)?;
                    k += 1;
                }
            }
        }
        if imprint_found {
            let mut k = 0;
            while k < initial_found.n {
                let r = initial_found.v[k];
                add_current(g, rel::IMP, it.src, r)?;
                k += 1;
            }
        }
        if remember_revealed {
            let mut k = 0;
            while k < revealed_for_mem.n {
                let r = revealed_for_mem.v[k];
                add_current(g, rel::REM, it.src, r)?;
                k += 1;
            }
        }
        if imprint_revealed {
            let mut k = 0;
            while k < revealed_for_mem.n {
                let r = revealed_for_mem.v[k];
                add_current(g, rel::IMP, it.src, r)?;
                k += 1;
            }
        }

        if shuffle {
            g.shuffle(p);
        }
    }

    Ok(())
}

/// Move one card to its destination. Forge library positions are negative for bottom,
/// zero/nonnegative for the top; the engine positions are 0 bottom and usize::MAX top.
fn put_card(
    g: &mut G,
    it: &It,
    r: Ref,
    dest: u8,
    lib_pos: i32,
    gain_control: bool,
    tapped: bool,
) -> R {
    if dest == zn::NONE || dest > zn::EXILE {
        return Ok(());
    }

    let owner = g.ctl(r);
    let moved = if dest == zn::BF {
        if tapped {
            g.etbtap = true;
        }
        let controller = if gain_control { it.ctl as usize } else { owner };
        g.mv_at(r, zn::BF, 0, controller, it)?
    } else {
        let pos = if lib_pos < 0 { 0 } else { usize::MAX };
        g.mv_at(r, dest, pos, owner, it)?
    };

    if dest == zn::EXILE && moved.some() {
        g.rel_add(rel::EXW, it.src, moved)?;
    }
    Ok(())
}

fn remove_at(_g: &G, l: &mut List, i: usize) {
    if i >= l.n {
        return;
    }
    let mut k = i;
    while k + 1 < l.n {
        l.v[k] = l.v[k + 1];
        k += 1;
    }
    l.n -= 1;
}

fn remove_all(_g: &G, l: &mut List, sub: &List) {
    let mut k = 0;
    let mut i = 0;
    while i < l.n {
        let r = l.v[i];
        if !sub.has(r) {
            l.v[k] = r;
            k += 1;
        }
        i += 1;
    }
    l.n = k;
}

fn shuffle_list(g: &mut G, l: &mut List) {
    let mut i = l.n;
    while i > 1 {
        i -= 1;
        let j = g.rnd(i + 1);
        l.v.swap(i, j);
    }
}

fn order_list(g: &mut G, p: usize, it: &It, src: &List) -> R<List> {
    let mut out = List::new();
    let mut rest = *src;
    while rest.n > 0 {
        let r = g.one_of(Qk::Order, p, it, &rest, false)?;
        if !r.some() {
            break;
        }
        out.push(r);
        let mut i = 0;
        while i < rest.n && rest.v[i] != r {
            i += 1;
        }
        if i < rest.n {
            remove_at(g, &mut rest, i);
        } else {
            break;
        }
    }
    Ok(out)
}

fn add_current(g: &mut G, k: u8, h: Ref, r: Ref) -> R {
    let e = r.e as usize;
    if e == 0 || g.s.zone[e] == zn::NONE {
        return Ok(());
    }
    let cur = g.now(r.e);
    g.rel_add(k, h, cur)
}
