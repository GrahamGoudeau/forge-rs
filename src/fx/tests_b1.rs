use crate::{ir::*, state::*};

// @test RememberedPlayerCtrl remembered_player_ctrl none
pub fn remembered_player_ctrl(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let controller = g.ctl(r);
    let mut remembered = List::new();
    g.rel_all(rel::REM, it.src, &mut remembered);
    for x in remembered.s() {
        if x.player() == Some(controller) {
            return true;
        }
    }
    false
}

// @test TopLibrary top_library none
pub fn top_library(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let owner = g.s.own[r.e as usize] as usize;
    g.list(zn::LIB, owner).last().map_or(false, |e| *e == r.e)
}

// @test TargetedPlayerCtrl targeted_player_ctrl none
pub fn targeted_player_ctrl(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let controller = g.ctl(r);
    let step = g.tstep(it, false);
    for k in 0..it.nt as usize {
        if it.td[k] == step && it.t[k].player() == Some(controller) {
            return true;
        }
    }
    false
}

// @test NamedCard named_card none
pub fn named_card(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let name = g.fc(r).name;
    let mut named = List::new();
    g.rel_all(rel::NAME, it.src, &mut named);
    for x in named.s() {
        if x.u() == name {
            return true;
        }
    }
    false
}

// @test HasCounters has_counters none
pub fn has_counters(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    if g.ctrn(r, ck::P1) > 0 || g.ctrn(r, ck::M1) > 0 {
        return true;
    }
    let n = g.s.nctr as usize;
    for c in &g.s.ctrs[..n] {
        if c.r == r && c.n > 0 {
            return true;
        }
    }
    false
}

// @test ChosenCardStrict chosen_card_strict none
pub fn chosen_card_strict(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let mut chosen = List::new();
    g.rel_all(rel::CHC, it.src, &mut chosen);
    for x in chosen.s() {
        if *x == r {
            return true;
        }
    }
    false
}

// @test EffectSource effect_source none
pub fn effect_source(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let n = g.s.nfl as usize;
    for f in &g.s.fl[..n] {
        if f.id == it.src {
            return f.src.e == r.e;
        }
    }
    false
}

// @test IsTriggerRemembered is_trigger_remembered none
pub fn is_trigger_remembered(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let n = g.s.nfl as usize;
    let mut floating = false;
    for f in &g.s.fl[..n] {
        if f.id == it.src {
            floating = true;
            break;
        }
    }
    if !floating {
        return false;
    }
    let mut remembered = List::new();
    g.rel_all(rel::REM, it.src, &mut remembered);
    for x in remembered.s() {
        if *x == r {
            return true;
        }
    }
    false
}

// @test CantCastNonArtifactSpells cant_cast_non_artifact_spells none
pub fn cant_cast_non_artifact_spells(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    g.types(r) & ty::ARTIFACT != 0
}

// @test sameName same_name none
pub fn same_name(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || !it.src.some() || r.player().is_some() || it.src.player().is_some() {
        return false;
    }
    g.fc(r).name == g.fc(it.src).name
}

// @test ChosenColor chosen_color none
pub fn chosen_color(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    let color = g.rel_get(rel::COL, it.src).map_or(0, |v| v.u() as u8);
    color != 0 && g.color(r) & color != 0
}

// @test StrictlySelf strictly_self none
pub fn strictly_self(_g: &G, r: Ref, it: &It, _a: u16) -> bool {
    r.some() && r.player().is_none() && r == it.src
}
