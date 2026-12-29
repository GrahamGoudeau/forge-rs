use crate::{ir::*, state::*};

// @test NotDefinedTriggeredCard not_defined_triggered_card none
pub fn not_defined_triggered_card(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let _ = g;
    if r.player().is_some() {
        return false;
    }
    let mut t = it.ev[tr::NEW as usize];
    if !t.some() {
        t = it.ev[tr::CARD as usize];
    }
    !(t.some() && t.e == r.e)
}

// @test SharesColorWith shares_color_with def
pub fn shares_color_with(g: &G, r: Ref, it: &It, a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let c = g.color(r);
    if c == 0 {
        return false;
    }
    if a == 0 {
        return g.color(it.src) & c != 0;
    }
    let list = g.defined(a, it);
    for x in list.s() {
        if x.player().is_none() && g.color(*x) & c != 0 {
            return true;
        }
    }
    false
}

// @test TriggeredDefendingPlayer triggered_defending_player none
pub fn triggered_defending_player(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let Some(p) = r.player() else {
        return false;
    };
    let d = it.ev[tr::DEFENDER as usize];
    if !d.some() {
        return false;
    }
    if let Some(dp) = d.player() {
        dp == p
    } else {
        g.ctl(d) == p
    }
}

// @test TriggeredTarget triggered_target none
pub fn triggered_target(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let _ = g;
    let t = it.ev[tr::TARGET as usize];
    t.some() && t.e == r.e
}

fn attack_slot(g: &G, r: Ref, lki: bool) -> usize {
    let i = if lki {
        g.lki(r)
    } else {
        match g.bf(r) {
            Some(i) => i,
            None => return NOS,
        }
    };
    if i == NOS {
        return NOS;
    }
    if g.s.phased >> i & 1 != 0 {
        return NOS;
    }
    if g.s.atk >> i & 1 == 0 {
        return NOS;
    }
    i
}

fn attacks_you_or_your_pw(g: &G, r: Ref, it: &It, lki: bool) -> bool {
    if r.player().is_some() {
        return false;
    }
    let i = attack_slot(g, r, lki);
    if i == NOS {
        return false;
    }
    let d = g.s.dfn[i];
    if !d.some() {
        return false;
    }
    let you = it.ctl as usize;
    if let Some(p) = d.player() {
        return p == you;
    }
    g.types(d) & ty::PLANESWALKER != 0 && g.ctl(d) == you
}

// @test attackingYouOrYourPW attacking_you_or_your_pw none
pub fn attacking_you_or_your_pw(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    attacks_you_or_your_pw(g, r, it, false)
}

// @test attackingYouOrYourPWLKI attacking_you_or_your_pw_lki none
pub fn attacking_you_or_your_pw_lki(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    attacks_you_or_your_pw(g, r, it, true)
}

// @test baseToughness base_toughness cmp~
pub fn base_toughness(g: &G, r: Ref, it: &It, a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    g.cmp(a, g.fc(r).t as i32, it)
}

// @test blockingEquipped blocking_equipped none
pub fn blocking_equipped(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let si = g.lki(it.src);
    if si == NOS {
        return false;
    }
    let host = g.s.att[si];
    if !host.some() {
        return false;
    }
    let Some(hs) = g.bf(host) else {
        return false;
    };
    if g.s.atk >> hs & 1 == 0 {
        return false;
    }
    let Some(i) = g.bf(r) else {
        return false;
    };
    if g.s.blk >> i & 1 == 0 {
        return false;
    }
    g.s.bof[i] as usize == hs
}

// @test canProduceManaColor can_produce_mana_color color
pub fn can_produce_mana_color(g: &G, r: Ref, _it: &It, a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let Some(i) = g.bf(r) else {
        return false;
    };
    let k = if a == 0 {
        5
    } else if a.is_power_of_two() {
        a.trailing_zeros() as usize
    } else {
        return false;
    };
    g.s.mc[k] >> i & 1 != 0
}

// @test castSpellThisTurn cast_spell_this_turn none
pub fn cast_spell_this_turn(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().map_or(false, |p| g.s.cast[p] != 0)
}

// @test controls controls sel~
pub fn controls(g: &G, r: Ref, it: &It, a: u16) -> bool {
    let Some(p) = r.player() else {
        return false;
    };
    let own = g.s.ctl[p] & !g.s.phased;
    g.select(a, own, it) != 0
}

// @test doesNotShareNameWith does_not_share_name_with sel
pub fn does_not_share_name_with(g: &G, r: Ref, it: &It, a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let name = g.fc(r).name;
    let mask = g.select(a, g.live(), it);
    for j in bits(mask) {
        if g.fc(g.sref(j)).name == name {
            return false;
        }
    }
    true
}

// @test greatestRememberedCMC greatest_remembered_cmc none
pub fn greatest_remembered_cmc(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let mut l = List::new();
    g.rel_all(rel::REM, it.src, &mut l);
    let mut found = false;
    let mut max = i32::MIN;
    for x in l.s() {
        if x.player().is_some() {
            continue;
        }
        if x.e == r.e {
            found = true;
        }
        let c = g.cmc(*x);
        if c > max {
            max = c;
        }
    }
    found && g.cmc(r) == max
}
