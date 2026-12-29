// @fx MultiplePiles multiple_piles: Defined DefinedCards Zone ValidCards RandomChosen Piles ChosenPile
// @key Zone zones
// @key Piles num
// @key RandomChosen bool
// @key ChosenPile op
use crate::{ir::*, state::*};

fn zone_pool(g: &G, p: usize, z: u8, sel: Option<u16>, it: &It) -> List {
    let mut out = List::new();
    match z {
        zn::BF => {
            let base = g.s.ctl[p] & g.live();
            for i in bits(base) {
                let r = g.sref(i);
                if sel.map_or(true, |s| g.is(s, r, it)) {
                    out.push(r);
                }
            }
        }
        zn::HAND | zn::LIB | zn::GY | zn::EXILE => {
            for e in g.list(z, p) {
                let r = g.now(*e);
                if sel.map_or(true, |s| g.is(s, r, it)) {
                    out.push(r);
                }
            }
        }
        zn::STACK => {
            for k in 0..g.s.nst as usize {
                let st = g.s.st[k];
                if st.k == Ak::Spell && st.ctl as usize == p && st.src.some() {
                    if sel.map_or(true, |s| g.is(s, st.src, it)) {
                        out.push(st.src);
                    }
                }
            }
        }
        zn::COMMAND => {
            for e in 3..NE {
                if g.s.zone[e] == z && g.s.own[e] as usize == p {
                    let r = g.now(e as u8);
                    if sel.map_or(true, |s| g.is(s, r, it)) {
                        out.push(r);
                    }
                }
            }
        }
        _ => {}
    }
    out
}

pub fn multiple_piles(g: &mut G, it: &mut It, o: Ix) -> R {
    let Some(piles_param) = g.o(o, K::Piles_) else {
        return Err(crate::state::bug());
    };
    let piles = piles_param as i16 as i32;
    let z = match g.o(o, K::Zone_) {
        Some(m) if m != 0 => (m as u32).trailing_zeros() as u8,
        _ => zn::BF,
    };
    let random_chosen = g.o(o, K::RandomChosen_) == Some(1);
    let valid = g.o(o, K::ValidCards_);
    let defined_cards = g.o(o, K::DefinedCards_);

    // Forge's getTargetPlayers: targeted players, otherwise Defined$, otherwise You.
    let raw_players = g.objs(it, o, D::You);
    let mut players = List::new();
    for r in raw_players.s() {
        if r.player().is_some() {
            players.push(*r);
        }
    }

    // Starting with the activator.
    let activator = it.ctl as usize;
    let mut first = None;
    for k in 0..players.n {
        if players.v[k].player() == Some(activator) {
            first = Some(k);
            break;
        }
    }
    if let Some(k) = first {
        if k > 0 && players.n > 0 {
            for _ in 0..k {
                let f = players.v[0];
                players.v[..players.n].copy_within(1..players.n, 0);
                players.v[players.n - 1] = f;
            }
        }
    }

    // Card selectors are evaluated with source's controller.
    let mut vit = *it;
    vit.ctl = g.ctl(it.src) as u8;

    let pile_count = if piles > 1 { piles as usize } else { 1 };

    // Remember which pile each card went into: (card, pile index, player).
    let mut map = [(NO, 0u16, 0u8); 2 * NLIST];
    let mut nmap = 0usize;
    let mut order = [0u8; 2];
    let mut norder = 0usize;

    let mut q = 0usize;
    while q < players.n {
        let rp = players.v[q];
        q += 1;
        let Some(p) = rp.player() else { continue };
        if g.s.lost >> p & 1 != 0 || g.s.life[p] <= 0 {
            continue;
        }

        let mut pool = if let Some(d) = defined_cards {
            let cards = g.defined(d, &vit);
            let mut filtered = List::new();
            for r in cards.s() {
                if r.some() && r.player().is_none() && valid.map_or(true, |s| g.is(s, *r, &vit)) {
                    filtered.push(*r);
                }
            }
            filtered
        } else {
            zone_pool(g, p, z, valid, &vit)
        };

        let mut pile_idx: u16 = 0;
        let mut i = 1i32;
        while i < piles {
            let selected = g.some_of(Qk::Card, p, it, &pool, 0, pool.n)?;
            for r in selected.s() {
                if nmap < map.len() {
                    map[nmap] = (*r, pile_idx, p as u8);
                    nmap += 1;
                }
            }
            let mut rest = List::new();
            for r in pool.s() {
                if !selected.has(*r) {
                    rest.push(*r);
                }
            }
            pool = rest;
            pile_idx = pile_idx.saturating_add(1);
            i += 1;
        }

        for r in pool.s() {
            if nmap < map.len() {
                map[nmap] = (*r, pile_idx, p as u8);
                nmap += 1;
            }
        }

        if norder < 2 {
            order[norder] = p as u8;
            norder += 1;
        }
    }

    if random_chosen {
        for k in 0..norder {
            let p = order[k] as usize;
            let chosen = g.rnd(pile_count) as u16;
            for j in 0..nmap {
                let (r, pi, plr) = map[j];
                if plr as usize == p && pi == chosen {
                    g.rel_add(rel::REM, it.src, r)?;
                }
            }
        }

        if let Some(sub) = g.o(o, K::ChosenPile_) {
            if sub != 0 {
                g.run(it, sub, 0)?;
            }
        }
        g.rel_clear(rel::REM, it.src);
    }

    Ok(())
}
