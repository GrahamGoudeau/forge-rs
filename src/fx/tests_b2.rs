use crate::{ir::*, state::*};

fn phased_out(g: &G, r: Ref) -> bool {
    let i = g.lki(r);
    i != NOS && g.cur(r) && g.s.zone[r.e as usize] == zn::BF && (g.s.phased >> i & 1) != 0
}

// @test EnchantedController enchanted_controller none
pub fn enchanted_controller(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !it.src.some() {
        return false;
    }
    let si = g.lki(it.src);
    if si == NOS {
        return false;
    }
    let attached = g.s.att[si];
    if !attached.some() {
        return false;
    }

    if let Some(p) = r.player() {
        // Player.EnchantedController: source must be an Aura enchanting a card
        // controlled by that player.
        if g.fc(it.src).enchant == 0 || attached.player().is_some() {
            return false;
        }
        g.ctl(attached) == p
    } else {
        // Card.EnchantedController: the card's owner is the controller of the
        // card the source is attached to.
        if !r.some() || phased_out(g, r) || attached.player().is_some() {
            return false;
        }
        g.s.own[r.e as usize] as usize == g.ctl(attached)
    }
}

// @test sharesOwnerWith shares_owner_with def
pub fn shares_owner_with(g: &G, r: Ref, it: &It, a: u16) -> bool {
    if !r.some() || r.player().is_some() || phased_out(g, r) || !it.src.some() {
        return false;
    }
    let owner = g.s.own[r.e as usize];
    if a == 0 {
        return owner == g.s.own[it.src.e as usize];
    }

    let l = g.defined(a, it);
    for k in 0..l.n {
        let x = l.v[k];
        if !x.some() || x.player().is_some() {
            continue;
        }
        if g.s.own[x.e as usize] != owner {
            return false;
        }
    }
    true
}

// @test blockingSource blocking_source none
pub fn blocking_source(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let ri = match g.bf(r) {
        Some(i) => i,
        None => return false,
    };
    let si = match g.bf(it.src) {
        Some(i) => i,
        None => return false,
    };
    if (g.s.blk >> ri) & 1 == 0 || (g.s.atk >> si) & 1 == 0 {
        return false;
    }
    // bof stores the blocked attacker's slot plus one; zero means none.
    g.s.bof[ri] as usize == si + 1
}

// @test controlsIsland controls_island none
pub fn controls_island(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    let p = match r.player() {
        Some(p) => p,
        None => return false,
    };
    let island = g.m.basic[1];
    let mut b = g.live() & g.s.ctl[p];
    while b != 0 {
        let i = b.trailing_zeros() as usize;
        b &= b - 1;
        if g.has_sub(g.sref(i), island) {
            return true;
        }
    }
    false
}
