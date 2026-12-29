// @fx ChangeZoneAll change_zone_all: Origin Destination ChangeType Defined UseAllOriginZones Optional TypeLimit ForgetOtherRemembered RememberChanged ForgetChanged Imprint RandomOrder RememberLKI LibraryPosition Shuffle Tapped WithCountersType GainControl DefinedPlayer Duration Condition AtEOT
// @key ChangeType sel
// @key UseAllOriginZones bool
// @key Optional bool
// @key TypeLimit amt
// @key ForgetOtherRemembered bool
// @key RememberChanged bool
// @key ForgetChanged bool
// @key Imprint bool
// @key RandomOrder bool
// @key RememberLKI bool
// @key LibraryPosition num
// @key Shuffle bool
// @key Tapped bool
// @key WithCountersType ctr
use crate::{ir::*, state::*};

fn one_zone(_g: &G, m: u16) -> u8 {
    let mut z = 0u8;
    while z < 7 {
        if m >> z & 1 != 0 {
            return z;
        }
        z += 1;
    }
    zn::NONE
}

fn condition_word(g: &G, w: u16, it: &It) -> bool {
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

fn forget_one(g: &mut G, h: Ref, v: Ref) -> R {
    let mut l = List::new();
    g.rel_all(rel::REM, h, &mut l);
    if !l.has(v) {
        return Ok(());
    }
    g.rel_clear(rel::REM, h);
    let mut k = 0usize;
    while k < l.n {
        if l.v[k] != v {
            g.rel_add(rel::REM, h, l.v[k])?;
        }
        k += 1;
    }
    Ok(())
}

fn sort_apnap(g: &G, l: &mut List) {
    if l.n == 2 {
        let ap = g.s.ap as usize;
        if l.v[0].player() != Some(ap) && l.v[1].player() == Some(ap) {
            let t = l.v[0];
            l.v[0] = l.v[1];
            l.v[1] = t;
        }
    }
}

fn collect_cards(g: &G, origin: u16, players: &List) -> List {
    let mut out = List::new();
    let mut k = 0usize;
    while k < players.n {
        let Some(p) = players.v[k].player() else {
            k += 1;
            continue;
        };
        k += 1;

        if origin >> zn::BF & 1 != 0 {
            let b = g.s.ctl[p] & g.live();
            for i in bits(b) {
                out.push(g.sref(i));
            }
        }

        for z in [zn::LIB, zn::HAND, zn::GY, zn::EXILE] {
            if origin >> z & 1 != 0 {
                for &e in g.list(z, p) {
                    out.push(g.now(e));
                }
            }
        }
    }

    if origin >> zn::STACK & 1 != 0 {
        let n = g.s.nst as usize;
        for j in 0..n {
            let x = g.s.st[j];
            if x.k != Ak::Spell {
                continue;
            }
            let ctl = x.ctl as usize;
            let mut wanted = false;
            let mut q = 0usize;
            while q < players.n {
                if players.v[q].player() == Some(ctl) {
                    wanted = true;
                    break;
                }
                q += 1;
            }
            if wanted {
                out.push(x.id);
            }
        }
    }

    if origin >> zn::COMMAND & 1 != 0 {
        for ei in 3..NE {
            if g.s.zone[ei] != zn::COMMAND {
                continue;
            }
            let own = g.s.own[ei] as usize;
            let mut wanted = false;
            let mut q = 0usize;
            while q < players.n {
                if players.v[q].player() == Some(own) {
                    wanted = true;
                    break;
                }
                q += 1;
            }
            if wanted {
                let r = Ref { e: ei as E, z: g.s.zcc[ei] };
                if g.cur(r) {
                    out.push(r);
                }
            }
        }
    }

    out
}

fn reorder_by_owners(g: &mut G, cards: &List, destination: u8, it: &It) -> R<List> {
    let mut out = List::new();
    let ap = g.s.ap as usize;
    let mut q = 0usize;
    while q < 2 {
        let p = (ap + q) & 1;
        let mut owned = List::new();
        let mut i = 0usize;
        while i < cards.n {
            let r = cards.v[i];
            if r.e >= 3 && g.s.own[r.e as usize] as usize == p {
                owned.push(r);
            }
            i += 1;
        }
        if destination == zn::GY && owned.n >= 2 {
            owned = order_cards(g, owned, p, it)?;
        }
        let mut k = 0usize;
        while k < owned.n {
            out.push(owned.v[k]);
            k += 1;
        }
        q += 1;
    }
    Ok(out)
}

fn order_cards(g: &mut G, cards: List, who: usize, it: &It) -> R<List> {
    let mut out = List::new();
    let mut rest = cards;
    while rest.n > 0 {
        let r = g.one_of(Qk::Order, who, it, &rest, false)?;
        out.push(r);
        let mut pos = rest.n;
        let mut i = 0usize;
        while i < rest.n {
            if rest.v[i] == r {
                pos = i;
                break;
            }
            i += 1;
        }
        if pos == rest.n {
            break;
        }
        let mut j = pos;
        while j + 1 < rest.n {
            rest.v[j] = rest.v[j + 1];
            j += 1;
        }
        rest.n -= 1;
    }
    Ok(out)
}

fn shuffle_cards(g: &mut G, cards: &mut List) {
    let mut i = cards.n;
    while i > 1 {
        i -= 1;
        let j = g.rnd(i + 1);
        cards.v.swap(i, j);
    }
}

fn register_at_eot(g: &mut G, it: &It, list: Ix, moved: &List) -> R {
    if moved.n == 0 {
        return Ok(());
    }
    let n = g.s.nfl as usize;
    if n >= NFL {
        return Err(Stop::Full);
    }
    let e = g.new_ent(0, it.ctl as usize)?;
    let id = g.now(e);
    g.s.ts = g.s.ts.wrapping_add(1);
    g.s.fl[n] = Fl {
        id,
        src: it.src,
        abs: [0, list, 0],
        ctl: it.ctl,
        dur: dur::EOT | dur::ONCE,
        x: it.x,
        ts: g.s.ts,
        turn: g.s.turn,
        ez: 0,
        fz: 0,
    };
    g.s.nfl += 1;
    let mut k = 0usize;
    while k < moved.n {
        g.rel_add(rel::REM, id, moved.v[k])?;
        k += 1;
    }
    g.dirt();
    Ok(())
}

pub fn change_zone_all(g: &mut G, it: &mut It, o: Ix) -> R {
    let duration = g.o(o, K::Duration_);
    if duration == Some(W::UntilHostLeavesPlay)
        || duration == Some(W::UntilHostLeavesPlayOrEOT)
        || duration == Some(W::AsLongAsInPlay)
    {
        let z = if g.cur(it.src) {
            g.s.zone[it.src.e as usize]
        } else {
            zn::NONE
        };
        if z != zn::BF && z != zn::STACK {
            return Ok(());
        }
        if duration == Some(W::AsLongAsInPlay) && z == zn::BF {
            let i = g.lki(it.src);
            if i != NOS && g.s.phased >> i & 1 != 0 {
                return Ok(());
            }
        }
    }

    if let Some(w) = g.o(o, K::Condition_) {
        if !condition_word(g, w, it) {
            return Ok(());
        }
    }

    let destination = one_zone(g, g.o(o, K::Destination_).unwrap_or(0));
    let origin = g.o(o, K::Origin_).unwrap_or(0);

    let defined = g.o(o, K::Defined_);
    let use_all_origin_zones = g.o(o, K::UseAllOriginZones_) == Some(1);
    let uses_targeting = g.m.ops[o as usize].tgt != 0;

    let mut target_players = List::new();

    if use_all_origin_zones || (!uses_targeting && defined.is_none()) {
        target_players.push(pl(0));
        target_players.push(pl(1));
    } else if uses_targeting {
        let mut k = 0usize;
        while k < it.nt as usize {
            if it.td[k] == it.d {
                if let Some(p) = it.t[k].player() {
                    let q = pl(p);
                    if !target_players.has(q) {
                        target_players.push(q);
                    }
                }
            }
            k += 1;
        }
        sort_apnap(g, &mut target_players);
    } else if let Some(d) = defined {
        let dl = g.defined(d, it);
        let mut k = 0usize;
        while k < dl.n {
            if let Some(p) = dl.v[k].player() {
                let q = pl(p);
                if !target_players.has(q) {
                    target_players.push(q);
                }
            }
            k += 1;
        }
        sort_apnap(g, &mut target_players);
    }

    let mut cards = collect_cards(g, origin, &target_players);

    if g.o(o, K::Optional_) == Some(1)
        && !g.yes(Qk::Yes, it.ctl as usize, it)?
    {
        return Ok(());
    }

    if let Some(sel) = g.o(o, K::ChangeType_) {
        let mut filtered = List::new();
        let mut k = 0usize;
        while k < cards.n {
            let r = cards.v[k];
            if g.is(sel, r, it) {
                filtered.push(r);
            }
            k += 1;
        }
        cards = filtered;
    }

    if g.o(o, K::TypeLimit_).is_some() {
        let n = g.n(o, K::TypeLimit_, it, 0);
        if n <= 0 {
            cards.n = 0;
        } else if (n as usize) < cards.n {
            cards.n = n as usize;
        }
    }

    if g.o(o, K::ForgetOtherRemembered_) == Some(1) {
        g.rel_clear(rel::REM, it.src);
    }

    let remember_changed = g.o(o, K::RememberChanged_) == Some(1);
    let forget_changed = g.o(o, K::ForgetChanged_) == Some(1);
    let imprint = g.o(o, K::Imprint_) == Some(1);
    let random_order = g.o(o, K::RandomOrder_) == Some(1);
    let remember_lki = g.o(o, K::RememberLKI_) == Some(1);
    let shuffle_option = g.o(o, K::Shuffle_) == Some(1);
    let tapped_option = g.o(o, K::Tapped_) == Some(1);
    let counters_type = g.o(o, K::WithCountersType_);
    let gain_control = g.o(o, K::GainControl_) == Some(1);

    let moving_to_deck = destination == zn::LIB;
    let library_pos = g
        .o(o, K::LibraryPosition_)
        .map_or(0i32, |v| v as i16 as i32);

    let library_position = if moving_to_deck {
        match library_pos {
            -1 => 0usize,
            0 => usize::MAX,
            v if v > 0 => v as usize,
            _ => return Err(Stop::Bug),
        }
    } else {
        0usize
    };

    if !random_order && !shuffle_option {
        if moving_to_deck && cards.n >= 2 {
            let who = if let Some(d) = g.o(o, K::DefinedPlayer_) {
                let dl = g.defined(d, it);
                let mut w = it.ctl as usize;
                let mut k = 0usize;
                while k < dl.n {
                    if let Some(p) = dl.v[k].player() {
                        w = p;
                        break;
                    }
                    k += 1;
                }
                w
            } else {
                it.ctl as usize
            };
            cards = order_cards(g, cards, who, it)?;
        } else {
            cards = reorder_by_owners(g, &cards, destination, it)?;
        }
    }

    if moving_to_deck && random_order {
        shuffle_cards(g, &mut cards);
    }

    let mut moved_cards = List::new();
    let mut k = 0usize;
    while k < cards.n {
        let c = cards.v[k];
        k += 1;

        if !g.cur(c) {
            continue;
        }

        let from_zone = g.s.zone[c.e as usize];

        if remember_lki {
            g.rel_add(rel::REM, it.src, c)?;
        }

        if destination == zn::BF {
            if tapped_option {
                g.etbtap = true;
            }
            if let Some(ct) = counters_type {
                if ct != 0 {
                    g.etbc[0] = (ct as u8, 1);
                    g.netbc = 1;
                }
            }
        }

        let moved = if gain_control {
            g.mv_at(c, zn::BF, 0, it.ctl as usize, it)?
        } else {
            let own = g.s.own[c.e as usize] as usize;
            g.mv_at(c, destination, library_position, own, it)?
        };

        if moved.some() {
            if g.s.zone[moved.e as usize] != from_zone {
                moved_cards.push(moved);
            }

            if !gain_control && destination == zn::EXILE {
                g.rel_add(rel::EXW, it.src, moved)?;
            }

            if destination != from_zone {
                if remember_changed {
                    g.rel_add(rel::REM, it.src, moved)?;
                }
                if forget_changed {
                    forget_one(g, it.src, c)?;
                }
                if imprint {
                    g.rel_add(rel::IMP, it.src, moved)?;
                }
            }
        }
    }

    if let Some(list) = g.o(o, K::AtEOT_) {
        register_at_eot(g, it, list, &moved_cards)?;
    }

    if shuffle_option {
        let mut i = 0usize;
        while i < target_players.n {
            if let Some(p) = target_players.v[i].player() {
                g.shuffle(p);
            }
            i += 1;
        }
    }

    Ok(())
}
