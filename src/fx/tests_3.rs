use crate::{ir::*, state::*};

#[inline]
fn phased_out(g: &G, r: Ref) -> bool {
    if r.player().is_some() {
        return false;
    }
    let i = g.lki(r);
    i != NOS
        && g.cur(r)
        && g.s.zone[r.e as usize] == zn::BF
        && (g.s.phased >> i) & 1 != 0
}

// @test AttachedTo attached_to sel
pub fn attached_to(g: &G, r: Ref, it: &It, sel: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    let i = g.lki(r);
    if i == NOS {
        return false;
    }
    let target = g.s.att[i];
    target.some() && g.is(sel, target, it)
}

// @test Chosen chosen none
pub fn chosen(g: &G, r: Ref, it: &It, _: u16) -> bool {
    let Some(p) = r.player() else {
        return false;
    };
    g.rel_get(rel::CHP, it.src)
        .map_or(false, |v| v.player() == Some(p))
}

// @test RememberedPlayerOwn remembered_player_own none
pub fn remembered_player_own(g: &G, r: Ref, it: &It, _: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    let owner = g.s.own[r.e as usize] as usize;
    let mut remembered = List::new();
    g.rel_all(rel::REM, it.src, &mut remembered);
    remembered.has(pl(owner))
}

// @test YourTeamCtrl your_team_ctrl none
pub fn your_team_ctrl(g: &G, r: Ref, it: &It, _: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    g.ctl(r) == it.ctl as usize
}

// @test ActivePlayerCtrl active_player_ctrl none
pub fn active_player_ctrl(g: &G, r: Ref, _: &It, _: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    g.ctl(r) == g.s.ap as usize
}

// @test hasXCost has_x_cost none
pub fn has_x_cost(g: &G, r: Ref, _: &It, _: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    let f = g.fc(r);
    g.m.manas[f.cost as usize].x > 0
}

// @test blockingTriggeredAttacker blocking_triggered_attacker none
pub fn blocking_triggered_attacker(g: &G, r: Ref, it: &It, _: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    let Some(blocker) = g.bf(r) else {
        return false;
    };
    if (g.s.blk >> blocker) & 1 == 0 {
        return false;
    }
    let attacker = it.ev[tr::ATTACKER as usize];
    if !attacker.some() || attacker.player().is_some() {
        return false;
    }
    let Some(attacker_slot) = g.bf(attacker) else {
        return false;
    };
    if (g.s.atk >> attacker_slot) & 1 == 0 {
        return false;
    }
    g.s.bof[blocker] as usize == attacker_slot + 1
}

// @test TriggeredCard triggered_card none
pub fn triggered_card(g: &G, r: Ref, it: &It, _: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    let t = it.ev[tr::CARD as usize];
    t.some() && t.player().is_none() && r.e == t.e
}

// @test TopGraveyardCreature top_graveyard_creature none
pub fn top_graveyard_creature(g: &G, r: Ref, _: &It, _: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    let owner = g.s.own[r.e as usize] as usize;
    for &e in g.list(zn::GY, owner).iter().rev() {
        let rr = g.now(e);
        if g.types(rr) & ty::CREATURE != 0 {
            return rr.e == r.e;
        }
    }
    false
}

// @test sharesNameWith shares_name_with word
pub fn shares_name_with(g: &G, r: Ref, it: &It, a: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    let name = g.fc(r).name;

    if a == W::TriggeredCard {
        let t = it.ev[tr::CARD as usize];
        return t.some()
            && t.player().is_none()
            && g.fc(t).name == name;
    }

    if a == W::YourGraveyard {
        for &e in g.list(zn::GY, it.ctl as usize) {
            if g.fc(g.now(e)).name == name {
                return true;
            }
        }
        return false;
    }

    if a == W::Graveyard {
        for p in [0usize, 1usize] {
            for &e in g.list(zn::GY, p) {
                if g.fc(g.now(e)).name == name {
                    return true;
                }
            }
        }
        return false;
    }

    if a == W::Battlefield {
        for i in bits(g.live()) {
            if g.fc(g.sref(i)).name == name {
                return true;
            }
        }
        return false;
    }

    if a == W::NonToken {
        for i in bits(g.live()) {
            if (g.s.tok >> i) & 1 != 0 {
                continue;
            }
            if g.fc(g.sref(i)).name == name {
                return true;
            }
        }
        return false;
    }

    false
}

// @test greatestPower greatest_power none
pub fn greatest_power(g: &G, r: Ref, _: &It, _: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }
    let power = g.power(r);
    for i in bits(g.live()) {
        if g.types(g.sref(i)) & ty::CREATURE == 0 {
            continue;
        }
        if g.power(g.sref(i)) > power {
            return false;
        }
    }
    true
}

// @test greatestPowerControlledBy greatest_power_ctrl def~
pub fn greatest_power_ctrl(g: &G, r: Ref, it: &It, d: u16) -> bool {
    if r.player().is_some() || phased_out(g, r) {
        return false;
    }

    let defined = g.defined(d, it);
    let mut players = 0u8;
    for x in defined.s() {
        if let Some(p) = x.player() {
            players |= 1 << p;
        }
    }

    if g.cur(r) {
        let Some(slot) = g.bf(r) else {
            return false;
        };
        let ctl = g.sctl(slot);
        if players >> ctl & 1 == 0 || g.types(g.sref(slot)) & ty::CREATURE == 0 {
            return false;
        }
    }

    let power = g.power(r);
    for i in bits(g.live()) {
        if g.types(g.sref(i)) & ty::CREATURE == 0 {
            continue;
        }
        let ctl = g.sctl(i);
        if players >> ctl & 1 == 0 {
            continue;
        }
        if g.power(g.sref(i)) > power {
            return false;
        }
    }
    true
}
