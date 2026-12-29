use crate::{ir::*, state::*};

// @test IsCorrupted is_corrupted none
pub fn is_corrupted(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    match r.player() {
        Some(p) => g.s.poison[p] > 2,
        None => false,
    }
}

// @test TopGraveyard top_graveyard none
pub fn top_graveyard(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() || !g.cur(r) || g.s.zone[r.e as usize] != zn::GY {
        return false;
    }
    let owner = g.s.own[r.e as usize] as usize;
    let gy = g.list(zn::GY, owner);
    gy.last().map_or(false, |e| *e == r.e)
}

// @test blockedBySourceLKI blocked_by_source_lki none
pub fn blocked_by_source_lki(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let lr = g.lki(r);
    if lr != NOS && g.s.zone[r.e as usize] == zn::BF && (g.s.phased >> lr) & 1 != 0 {
        return false;
    }
    let ls = g.lki(it.src);
    if lr == NOS || ls == NOS {
        return false;
    }
    g.s.bof[ls] as usize == lr
}

// @test cmcEven cmc_even none
pub fn cmc_even(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let l = g.lki(r);
    if l != NOS && g.s.zone[r.e as usize] == zn::BF && (g.s.phased >> l) & 1 != 0 {
        return false;
    }
    g.cmc(r) % 2 == 0
}

// @test cmcOdd cmc_odd none
pub fn cmc_odd(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let l = g.lki(r);
    if l != NOS && g.s.zone[r.e as usize] == zn::BF && (g.s.phased >> l) & 1 != 0 {
        return false;
    }
    g.cmc(r) % 2 != 0
}

// @test hasManaAbility has_mana_ability none
pub fn has_mana_ability(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let l = g.lki(r);
    if l != NOS && g.s.zone[r.e as usize] == zn::BF && (g.s.phased >> l) & 1 != 0 {
        return false;
    }
    if let Some(i) = g.bf(r) {
        if (g.s.fd >> i) & 1 != 0 {
            return false;
        }
        return (g.s.man >> i) & 1 != 0;
    }
    if let Some(k) = g.on_stack(r) {
        if g.s.st[k].flags & itf::DOWN != 0 {
            return false;
        }
    }
    let f = g.fc(r);
    let end = (f.abils.at + f.abils.n) as usize;
    g.m.abils[f.abils.at as usize..end].iter().any(|a| a.k == Ak::Mana)
}

// @test withMegamorph with_megamorph none
pub fn with_megamorph(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let l = g.lki(r);
    if l != NOS && g.s.zone[r.e as usize] == zn::BF {
        if (g.s.phased >> l) & 1 != 0 || (g.s.fd >> l) & 1 != 0 {
            return false;
        }
    }
    if let Some(k) = g.on_stack(r) {
        if g.s.st[k].flags & itf::DOWN != 0 {
            return false;
        }
    }
    let f = g.fc(r);
    if f.morph == 0 {
        return false;
    }
    let v = g.m.li(f.morph);
    v.len() >= 3 && v[2] != 0
}

// @test withMorph with_morph none
pub fn with_morph(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let l = g.lki(r);
    if l != NOS && g.s.zone[r.e as usize] == zn::BF {
        if (g.s.phased >> l) & 1 != 0 || (g.s.fd >> l) & 1 != 0 {
            return false;
        }
    }
    if let Some(k) = g.on_stack(r) {
        if g.s.st[k].flags & itf::DOWN != 0 {
            return false;
        }
    }
    let f = g.fc(r);
    if f.morph == 0 {
        return false;
    }
    let v = g.m.li(f.morph);
    v.len() >= 3 && v[2] == 0
}

// @test BlueSource blue_source none
pub fn blue_source(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let l = g.lki(r);
    if l != NOS && g.s.zone[r.e as usize] == zn::BF {
        if (g.s.phased >> l) & 1 != 0 || (g.s.fd >> l) & 1 != 0 {
            return false;
        }
    }
    if let Some(k) = g.on_stack(r) {
        if g.s.st[k].flags & itf::DOWN != 0 {
            return false;
        }
    }
    g.color(r) & 2 != 0
}

// @test BottomLibrary bottom_library none
pub fn bottom_library(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() || !g.cur(r) || g.s.zone[r.e as usize] != zn::LIB {
        return false;
    }
    let owner = g.s.own[r.e as usize] as usize;
    let lib = g.list(zn::LIB, owner);
    lib.first().map_or(false, |e| *e == r.e)
}

// @test EnchantedControllerCtrl enchanted_controller_ctrl none
pub fn enchanted_controller_ctrl(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let lr = g.lki(r);
    if lr != NOS && g.s.zone[r.e as usize] == zn::BF && (g.s.phased >> lr) & 1 != 0 {
        return false;
    }
    let ls = g.lki(it.src);
    if ls == NOS {
        return false;
    }
    let attached = g.s.att[ls];
    if attached.e < 3 {
        return false;
    }
    g.ctl(r) == g.ctl(attached)
}
