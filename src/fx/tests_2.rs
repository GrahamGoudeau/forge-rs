use crate::{ir::*, state::*};

// @test DefenderCtrl defender_ctrl none
pub fn defender_ctrl(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !is_card(r) || !in_combat(g) {
        return false;
    }
    g.ctl(r) == defending_player_related(g, it.src)
}

// @test NotDefinedTargeted not_defined_targeted none
pub fn not_defined_targeted(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !is_card(r) {
        return false;
    }
    !targeted_current(g, it, r)
}

// @test PairedWith paired_with none
pub fn paired_with(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !is_card(r) || !is_card(it.src) {
        return false;
    }
    have_pair(g, r, it.src)
}

// @test ChosenCtrl chosen_ctrl none
pub fn chosen_ctrl(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !is_card(r) {
        return false;
    }
    g.rel_get(rel::CHP, it.src)
        .and_then(|v| v.player())
        .map_or(false, |p| p == g.ctl(r))
}

// @test Paired paired none
pub fn paired(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    is_card(r) && has_any_pair(g, r)
}

// @test blockedBySource blocked_by_source none
pub fn blocked_by_source(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let Some(blocker) = g.bf(it.src) else {
        return false;
    };
    let Some(attacker) = g.bf(r) else {
        return false;
    };
    if (g.s.blk >> blocker) & 1 == 0 {
        return false;
    }
    if (g.s.atk >> attacker) & 1 == 0 || (g.s.blkd >> attacker) & 1 == 0 {
        return false;
    }
    g.s.bof[blocker] as usize == attacker
}

// @test sharesCreatureTypeWith shares_creature_type_with def
pub fn shares_creature_type_with(g: &G, r: Ref, it: &It, a: u16) -> bool {
    if !is_card(r) {
        return false;
    }
    if a == 0 {
        return shares_creature_type(g, r, it.src);
    }
    let l = g.defined(a, it);
    for i in 0..l.n {
        if shares_creature_type(g, r, l.v[i]) {
            return true;
        }
    }
    false
}

// @test attackingYou attacking_you none
pub fn attacking_you(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !is_card(r) {
        return false;
    }
    let Some(i) = g.bf(r) else {
        return false;
    };
    if (g.s.atk >> i) & 1 == 0 {
        return false;
    }
    g.s.dfn[i].player() == Some(it.ctl as usize)
}

// @test TargetedPlayerOwn targeted_player_own none
pub fn targeted_player_own(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !is_card(r) {
        return false;
    }
    let owner = g.s.own[r.e as usize] as usize;
    targeted_player(g, it, owner)
}

// @test RedSource red_source none
pub fn red_source(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    is_card(r) && g.color(r) & 8 != 0
}

// @test targetedBy targeted_by none
pub fn targeted_by(_g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if !r.some() {
        return false;
    }
    if !matches!(it.k, Ak::Spell | Ak::Act | Ak::Trig | Ak::Mana) {
        return false;
    }
    targeted_root(it, r)
}


// @test Active active none
pub fn active(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().map_or(false, |p| p == g.s.ap as usize)
}

fn is_card(r: Ref) -> bool {
    r.some() && r.player().is_none()
}

fn in_combat(g: &G) -> bool {
    g.s.ph >= ph::BEGIN && g.s.ph <= ph::ENDC
}

fn defending_player_related(g: &G, src: Ref) -> usize {
    let ap = g.s.ap as usize;
    let i = g.lki(src);
    if i != NOS && g.s.dfn[i].some() {
        return g.ctl(g.s.dfn[i]);
    }
    if g.ctl(src) == ap {
        ap ^ 1
    } else {
        ap
    }
}

fn targeted_current(g: &G, it: &It, r: Ref) -> bool {
    let d = g.tstep(it, false);
    if d == 255 {
        return false;
    }
    for k in 0..it.nt as usize {
        if it.td[k] == d && it.t[k] == r {
            return true;
        }
    }
    false
}

fn targeted_player(g: &G, it: &It, p: usize) -> bool {
    let d = g.tstep(it, false);
    if d == 255 {
        return false;
    }
    for k in 0..it.nt as usize {
        if it.td[k] == d && it.t[k].player() == Some(p) {
            return true;
        }
    }
    false
}

fn targeted_root(it: &It, r: Ref) -> bool {
    for k in 0..it.nt as usize {
        if it.td[k] == 0 && it.t[k] == r {
            return true;
        }
    }
    false
}

fn has_any_pair(g: &G, r: Ref) -> bool {
    for i in 0..g.s.nrel as usize {
        let q = g.s.rels[i];
        if q.k == rel::PAIR && (q.h == r || q.v == r) {
            return true;
        }
    }
    false
}

fn have_pair(g: &G, a: Ref, b: Ref) -> bool {
    for i in 0..g.s.nrel as usize {
        let q = g.s.rels[i];
        if q.k == rel::PAIR && ((q.h == a && q.v == b) || (q.h == b && q.v == a)) {
            return true;
        }
    }
    false
}

fn shares_creature_type(g: &G, a: Ref, b: Ref) -> bool {
    if !is_card(a) || !is_card(b) {
        return false;
    }
    for sub in 1usize..512 {
        if (g.m.cresub[sub >> 6] >> (sub & 63)) & 1 != 0
            && g.has_sub(a, sub as u16)
            && g.has_sub(b, sub as u16)
        {
            return true;
        }
    }
    false
}
