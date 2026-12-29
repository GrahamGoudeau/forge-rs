// @fx Discard discard: Mode NumCards Defined DefinedCards DiscardValid Optional AnyNumber RevealNumber UnlessType Condition RememberDiscarded RememberDiscardingPlayers
// @key Mode word
// @key DefinedCards def
// @key DiscardValid sel
// @key Optional bool
// @key AnyNumber bool
// @key RevealNumber amt
// @key UnlessType sel
// @key RememberDiscarded bool
// @key RememberDiscardingPlayers bool

use crate::{ir::*, state::*};

fn defined_players(g: &G, d: Ix, it: &It) -> List {
    let all = g.defined(d, it);
    let mut l = List::new();
    for k in 0..all.n {
        if all.v[k].player().is_some() {
            l.push(all.v[k]);
        }
    }
    l
}

/// Forge's getTargetPlayers: targets first, then Defined if no targets.
fn target_players(g: &G, it: &It, o: Ix) -> List {
    let all = g.objs(it, o, D::You);
    let mut l = List::new();
    for k in 0..all.n {
        if all.v[k].player().is_some() {
            l.push(all.v[k]);
        }
    }
    l
}

fn hand(g: &G, p: usize) -> List {
    let mut l = List::new();
    for &e in g.list(zn::HAND, p) {
        l.push(g.now(e));
    }
    l
}

fn defined_cards(g: &G, d: Ix, it: &It) -> List {
    let all = g.defined(d, it);
    let mut l = List::new();
    for k in 0..all.n {
        if all.v[k].player().is_none() {
            l.push(all.v[k]);
        }
    }
    l
}

fn cards_with_sel(g: &G, cards: &List, sel: Ix, it: &It) -> List {
    let mut l = List::new();
    for k in 0..cards.n {
        if g.is(sel, cards.v[k], it) {
            l.push(cards.v[k]);
        }
    }
    l
}

fn valid_cards(g: &G, cards: &List, it: &It, o: Ix) -> List {
    if let Some(sel) = g.o(o, K::DiscardValid_) {
        cards_with_sel(g, cards, sel, it)
    } else {
        *cards
    }
}

fn random_cards(g: &mut G, cards: &List, n: usize) -> R<List> {
    let mut pool = *cards;
    let mut out = List::new();
    let want = n.min(pool.n);
    for _ in 0..want {
        let k = g.rnd(pool.n);
        out.push(pool.v[k]);
        pool.v.copy_within(k + 1..pool.n, k);
        pool.n -= 1;
    }
    Ok(out)
}

fn is_you_choose(mode: u16) -> bool {
    mode == W::YouChoose || mode == W::RevealYouChoose || mode == W::LookYouChoose
}

fn is_choose_mode(mode: u16) -> bool {
    is_you_choose(mode)
        || mode == W::TgtChoose
        || mode == W::RevealTgtChoose
        || mode == W::LookTgtChoose
}

/// The Condition$ words the compiler accepts (compile.rs CONDW), evaluated for
/// the effect's controller as select.rs does for other condition checks.
fn effect_condition(g: &G, w: u16, it: &It) -> bool {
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
            for &e in g.list(zn::GY, you) {
                t |= g.m.faces[g.s.ef[e as usize] as usize].types;
            }
            (t & 0x1ff).count_ones() >= 4
        }
        _ => false,
    }
}

pub fn discard(g: &mut G, it: &mut It, o: Ix) -> R {
    if let Some(w) = g.o(o, K::Condition_) {
        if !effect_condition(g, w, it) {
            return Ok(());
        }
    }

    let mode = match g.o(o, K::Mode_) {
        Some(m) => m,
        None => return Err(crate::state::bug()),
    };

    let targets = target_players(g, it, o);
    let discarders = if mode == W::RevealTgtChoose {
        match g.o(o, K::Defined_) {
            Some(d) => defined_players(g, d, it),
            None => targets,
        }
    } else {
        targets
    };

    let optional = g.o(o, K::Optional_) == Some(1);
    let any_number = g.o(o, K::AnyNumber_) == Some(1);
    let remember_discarded = g.o(o, K::RememberDiscarded_) == Some(1);
    let remember_players = g.o(o, K::RememberDiscardingPlayers_) == Some(1);

    let mut remembered_discarders = List::new();

    for di in 0..discarders.n {
        let p = match discarders.v[di].player() {
            Some(p) => p,
            None => continue,
        };

        let h = hand(g, p);
        let num_cards_in_hand = h.n as i32;
        let mut to_discard = List::new();

        if mode == W::Defined {
            if optional && !g.yes(Qk::Yes, p, it)? {
                continue;
            }
            if let Some(d) = g.o(o, K::DefinedCards_) {
                to_discard = defined_cards(g, d, it);
            }
        }

        if mode == W::Hand {
            to_discard = h;
            if optional && !g.yes(Qk::Yes, p, it)? {
                continue;
            }
        }

        let mut num_cards = 1;
        if g.o(o, K::NumCards_).is_some() {
            num_cards = g.n(o, K::NumCards_, it, 1);
            if num_cards > num_cards_in_hand {
                num_cards = num_cards_in_hand;
            }
        }

        if mode == W::Random {
            if optional && !g.yes(Qk::Yes, p, it)? {
                continue;
            }
            let valid = valid_cards(g, &h, it, o);
            let n = if num_cards > 0 { num_cards as usize } else { 0 };
            to_discard = random_cards(g, &valid, n)?;
        } else if mode == W::TgtChoose && g.o(o, K::UnlessType_).is_some() {
            // "Discards numCards unless they discard a card of UnlessType."
            // The empty-hand case deliberately falls through so that a player
            // still counts for RememberDiscardingPlayers, as in Forge.
            if num_cards_in_hand > 0 {
                let sel = g.o(o, K::UnlessType_).unwrap();
                let matching = cards_with_sel(g, &h, sel, it);

                if matching.n > 0 && g.yes(Qk::Yes, p, it)? {
                    to_discard = g.some_of(Qk::Discard, p, it, &matching, 1, 1)?;
                } else {
                    let n = (num_cards as usize).min(h.n);
                    if n > 0 {
                        to_discard = g.some_of(Qk::Discard, p, it, &h, n, n)?;
                    }
                }
            }
        } else if mode == W::RevealDiscardAll {
            if h.n == 0 {
                continue;
            }
            to_discard = valid_cards(g, &h, it, o);
        } else if is_choose_mode(mode) {
            if h.n == 0 {
                continue;
            }

            let mut visible = h;
            if let Some(a) = g.o(o, K::RevealNumber_) {
                let amount = g.amt(a, it);
                let amount = if amount > 0 {
                    (amount as usize).min(visible.n)
                } else {
                    0
                };
                if amount == 0 {
                    visible = List::new();
                } else {
                    visible = g.some_of(Qk::Card, p, it, &visible, amount, amount)?;
                }
            }

            let chooser = if is_you_choose(mode) {
                it.ctl as usize
            } else if mode == W::RevealTgtChoose {
                if targets.n > 0 {
                    targets.v[0].player().unwrap_or(p)
                } else {
                    p
                }
            } else {
                p
            };

            let valid = valid_cards(g, &visible, it, o);
            let cap = if num_cards > 0 { num_cards as usize } else { 0 };
            let min = if any_number || optional {
                0
            } else {
                valid.n.min(cap)
            };
            let max = if any_number {
                valid.n
            } else {
                valid.n.min(cap)
            };

            if max == 0 {
                continue;
            }

            let chosen = g.some_of(Qk::Discard, chooser, it, &valid, min, max)?;
            if chosen.n == 0 {
                continue;
            }
            to_discard = chosen;
        }

        remembered_discarders.push(pl(p));

        for ci in 0..to_discard.n {
            let c = to_discard.v[ci];
            if c.player().is_some() {
                continue;
            }
            if !g.cur(c) || g.s.zone[c.e as usize] != zn::HAND {
                continue;
            }
            let moved = g.discard(c, it)?;
            if remember_discarded {
                let remembered = if moved.some() { moved } else { c };
                g.rel_add(rel::REM, it.src, remembered)?;
            }
        }
    }

    if remember_players {
        for k in 0..remembered_discarders.n {
            g.rel_add(rel::REM, it.src, remembered_discarders.v[k])?;
        }
    }

    Ok(())
}
