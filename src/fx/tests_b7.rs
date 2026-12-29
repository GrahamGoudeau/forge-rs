use crate::{ir::*, state::*};

// @test ControllerControlsIsland controller_controls_island none
pub fn controller_controls_island(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let p = g.ctl(r);
    let island = g.m.basic[1];
    let m = g.live() & g.s.ctl[p];
    for i in bits(m) {
        if g.has_sub(g.sref(i), island) {
            return true;
        }
    }
    false
}

// @test DefenderCtrlForRemembered defender_ctrl_for_remembered none
pub fn defender_ctrl_for_remembered(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    if !(g.s.ph >= ph::BEGIN && g.s.ph <= ph::ENDC) {
        return false;
    }
    let mut l = List::new();
    g.rel_all(rel::REM, it.src, &mut l);
    if l.n == 0 {
        return false;
    }
    let first = l.v[0];
    if first.player().is_some() {
        return false;
    }
    let i = g.lki(first);
    if i == NOS {
        return false;
    }
    let defender = g.s.dfn[i];
    if !defender.some() {
        return false;
    }
    g.ctl(defender) == g.ctl(r)
}

// @test DirectlyAbove directly_above none
pub fn directly_above(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let owner = g.s.own[r.e as usize] as usize;
    let cards = g.list(zn::GY, owner);
    let mut pos_r = -1i32;
    let mut pos_s = -1i32;
    for (i, e) in cards.iter().enumerate() {
        let cur = g.now(*e);
        if cur == r {
            pos_r = i as i32;
        }
        if cur == it.src {
            pos_s = i as i32;
        }
    }
    pos_r >= 0 && pos_s >= 0 && pos_r - pos_s == 1
}

// @test EnchantedBy enchanted_by none
pub fn enchanted_by(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    attached_to(g, it.src, r)
}

// @test FortifiedBy fortified_by none
pub fn fortified_by(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    attached_to(g, it.src, r)
}

// @test IsRemembered is_remembered none
pub fn is_remembered(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    for rel in &g.s.rels[..g.s.nrel as usize] {
        if rel.k == rel::REM && rel.h == it.src && rel.v.e == r.e {
            return true;
        }
    }
    false
}

// @test LostLifeThisTurn lost_life_this_turn cmp
pub fn lost_life_this_turn(g: &G, r: Ref, it: &It, a: u16) -> bool {
    let Some(p) = r.player() else {
        return false;
    };
    let n = g.s.lostl[p] as i32;
    if a == 0 {
        return n >= 1;
    }
    g.cmp(a, n, it)
}

fn attached_to(g: &G, src: Ref, target: Ref) -> bool {
    if src.player().is_some() || !g.cur(src) {
        return false;
    }
    if g.s.zone[src.e as usize] != zn::BF {
        return false;
    }
    if target.player().is_none() {
        if !g.cur(target) || g.s.zone[target.e as usize] != zn::BF {
            return false;
        }
    }
    let i = g.lki(src);
    if i == NOS {
        return false;
    }
    let a = g.s.att[i];
    a.some() && a == target
}
