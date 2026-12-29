use crate::{ir::*, state::*};

// @count LifeYouGainedThisTurn life_you_gained_this_turn none
pub fn life_you_gained_this_turn(g: &G, it: &It, _a: u16) -> i32 {
    g.s.gained[it.ctl as usize] as i32
}

// @count RememberedSize remembered_size none
pub fn remembered_size(g: &G, it: &It, _a: u16) -> i32 {
    let mut cards = List::new();
    g.rel_all(rel::REM, it.src, &mut cards);
    let mut nums = List::new();
    g.rel_all(rel::REMN, it.src, &mut nums);
    (cards.n + nums.n) as i32
}

// @count Domain domain none
pub fn domain(g: &G, it: &It, _a: u16) -> i32 {
    let p = it.ctl as usize;
    let lands = g.live() & g.s.ctl[p];
    let mut n = 0;
    for sub in g.m.basic {
        if sub == 0 {
            continue;
        }
        let mut found = false;
        for i in bits(lands) {
            let r = g.sref(i);
            if g.types(r) & ty::LAND != 0 && g.has_sub(r, sub) {
                found = true;
                break;
            }
        }
        if found {
            n += 1;
        }
    }
    n
}

// @count RememberedNumber remembered_number none
pub fn remembered_number(g: &G, it: &It, _a: u16) -> i32 {
    let mut nums = List::new();
    g.rel_all(rel::REMN, it.src, &mut nums);
    let mut n = 0;
    for r in nums.s() {
        n += r.u() as i16 as i32;
    }
    n
}

// @count CardsInYourHand cards_in_your_hand none
pub fn cards_in_your_hand(g: &G, it: &It, _a: u16) -> i32 {
    g.list(zn::HAND, it.ctl as usize).len() as i32
}

// @count YouDrewThisTurn you_drew_this_turn none
pub fn you_drew_this_turn(g: &G, it: &It, _a: u16) -> i32 {
    g.s.drawn[it.ctl as usize] as i32
}

// @count LifeOppsLostThisTurn life_opps_lost_this_turn none
pub fn life_opps_lost_this_turn(g: &G, it: &It, _a: u16) -> i32 {
    let p = it.ctl as usize;
    g.s.lostl[p ^ 1] as i32
}

// @count TriggerRememberAmount trigger_remember_amount none
pub fn trigger_remember_amount(_g: &G, it: &It, _a: u16) -> i32 {
    it.n as i32
}
