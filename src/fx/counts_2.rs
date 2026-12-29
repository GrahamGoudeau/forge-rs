use crate::{ir::*, state::*};

// @count YourCountersEnergy your_counters_energy none
pub fn your_counters_energy(g: &G, it: &It, _a: u16) -> i32 {
    g.ctrn(pl(it.ctl as usize), ck::ENERGY)
}

// @count LifeYouLostThisTurn life_you_lost_this_turn none
pub fn life_you_lost_this_turn(g: &G, it: &It, _a: u16) -> i32 {
    g.s.lostl[it.ctl as usize] as i32
}

// @count OppGreatestLifeTotal opp_greatest_life_total none
pub fn opp_greatest_life_total(g: &G, it: &It, _a: u16) -> i32 {
    g.prop(Pr::Life, pl((it.ctl as usize) ^ 1))
}

// @count TopOfLibraryCMC top_of_library_cmc none
pub fn top_of_library_cmc(g: &G, it: &It, _a: u16) -> i32 {
    let p = it.ctl as usize;
    let lib = g.list(zn::LIB, p);
    if let Some(e) = lib.last() {
        g.cmc(g.now(*e))
    } else {
        0
    }
}
