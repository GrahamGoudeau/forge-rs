use crate::{ir::*, state::*};

// @count ImprintedSize imprinted_size none
pub fn imprinted_size(g: &G, it: &It, _a: u16) -> i32 {
    let mut l = List::new();
    g.rel_all(rel::IMP, it.src, &mut l);
    l.n as i32
}

// @count EnchantedControllerCreatures enchanted_controller_creatures none
pub fn enchanted_controller_creatures(g: &G, it: &It, _a: u16) -> i32 {
    let i = g.lki(it.src);
    if i == NOS {
        return 0;
    }
    let enchanted = g.s.att[i];
    if !enchanted.some() || enchanted.player().is_some() {
        return 0;
    }
    let p = g.ctl(enchanted);
    (g.s.ty[0] & g.s.ctl[p] & g.live()).count_ones() as i32
}

// @count NumInAllHands num_in_all_hands none
pub fn num_in_all_hands(g: &G, _it: &It, _a: u16) -> i32 {
    (g.list(zn::HAND, 0).len() + g.list(zn::HAND, 1).len()) as i32
}
