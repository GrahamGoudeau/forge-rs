use crate::{ir::*, state::*};

// @test ColorlessSource t_colorless_source none
pub fn t_colorless_source(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    g.color(r) == 0 || g.kwo(r) & kw::DEVOID != 0
}

// @test CostsHybridMana t_costs_hybrid_mana none
pub fn t_costs_hybrid_mana(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let cost = &g.m.manas[g.fc(r).cost as usize];
    let mut i = 0;
    while i < cost.hy.len() {
        let b = cost.hy[i];
        if b & 0x80 == 0 && b & 0x20 == 0 {
            let colors = b & 0x1f;
            if colors.count_ones() >= 2 || b & 0x40 != 0 && colors != 0 {
                return true;
            }
        }
        i += 1;
    }
    false
}

// @test CostsPhyrexianMana t_costs_phyrexian_mana none
pub fn t_costs_phyrexian_mana(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let cost = &g.m.manas[g.fc(r).cost as usize];
    let mut i = 0;
    while i < cost.hy.len() {
        if cost.hy[i] & 0x80 != 0 {
            return true;
        }
        i += 1;
    }
    false
}

// @test legendary t_legendary none
pub fn t_legendary(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().is_none() && g.types(r) & ty::LEGENDARY != 0
}

#[inline]
fn land_count(g: &G, player: usize) -> u32 {
    (g.s.ty[1] & g.live() & g.s.ctl[player]).count_ones()
}

// @test ControllerControlsAtLeastAsManyLand t_controller_controls_at_least_as_many_land none
pub fn t_controller_controls_at_least_as_many_land(
    g: &G,
    r: Ref,
    it: &It,
    _a: u16,
) -> bool {
    if r.player().is_some() {
        return false;
    }
    let controller = g.ctl(r);
    land_count(g, controller) >= land_count(g, it.ctl as usize)
}

// @test ControllerControlsLand_LE3 t_controller_controls_land_le3 none
pub fn t_controller_controls_land_le3(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    land_count(g, g.ctl(r)) <= 3
}

// @test ControllerControlsMoreLand t_controller_controls_more_land none
pub fn t_controller_controls_more_land(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let controller = g.ctl(r);
    land_count(g, controller) > land_count(g, it.ctl as usize)
}
