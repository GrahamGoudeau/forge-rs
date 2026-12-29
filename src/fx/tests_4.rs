use crate::{ir::*, state::*};

// @test TriggeredDefender triggered_defender none
// @test firstTurnControlled first_turn_controlled none
// @test BlackSource black_source none
// @test CanEnchantSource can_enchant_source none
// @test TriggeredAttacker triggered_attacker none
// @test faceUp face_up none
// @test kicked kicked none
// @test EnchantedPlayerCtrl enchanted_player_ctrl none
// @test ExiledWithEffectSource exiled_with_effect_source none
// @test hasABasicLandType has_basic_land_type none

pub fn triggered_defender(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let e = it.ev[tr::DEFENDER as usize];
    r.some() && e.some() && e.e == r.e
}

pub fn first_turn_controlled(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let i = g.lki(r);
    i != NOS && g.s.sick >> i & 1 != 0
}

pub fn black_source(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.some() && r.player().is_none() && g.color(r) & 4 != 0
}

pub fn can_enchant_source(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() || !it.src.some() {
        return false;
    }
    let enchant = g.fc(r).enchant;
    enchant != 0 && g.is(enchant, it.src, it)
}

pub fn triggered_attacker(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let e = it.ev[tr::ATTACKER as usize];
    r.some() && e.some() && e.e == r.e
}

pub fn face_up(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    r.some() && r.player().is_none() && !g.test1(S::FaceDown, r, it)
}

pub fn kicked(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    if let Some(k) = g.on_stack(r) {
        if g.s.st[k].kick != 0 {
            return true;
        }
    }
    let i = g.lki(r);
    if i != NOS && g.s.kk[i] != 0 {
        return true;
    }
    r.e == it.src.e && it.kick != 0
}

pub fn enchanted_player_ctrl(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let i = g.lki(it.src);
    if i == NOS {
        return false;
    }
    match g.s.att[i].player() {
        Some(p) => g.ctl(r) == p,
        None => false,
    }
}

pub fn exiled_with_effect_source(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let mut host = it.src;
    for f in &g.s.fl[..g.s.nfl as usize] {
        if f.id == it.src {
            host = f.src;
            break;
        }
    }
    if !host.some() {
        return false;
    }
    let mut l = List::new();
    g.rel_all(rel::EXW, host, &mut l);
    l.s().iter().any(|x| x.e == r.e)
}

pub fn has_basic_land_type(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    for &sub in &g.m.basic {
        if g.has_sub(r, sub) {
            return true;
        }
    }
    false
}
