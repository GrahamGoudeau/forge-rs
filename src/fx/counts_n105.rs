use crate::{ir::*, state::*};

// @count TypesSharedWith types_shared_with def
pub fn types_shared_with(g: &G, it: &It, a: u16) -> i32 {
    const CORE: u16 = ty::CREATURE
        | ty::LAND
        | ty::ARTIFACT
        | ty::ENCHANTMENT
        | ty::INSTANT
        | ty::SORCERY
        | ty::PLANESWALKER
        | ty::BATTLE
        | ty::KINDRED
        | ty::OTHER;
    let host = g.types(it.src) & CORE;
    if host == 0 {
        return 0;
    }
    let mut shared = 0u16;
    let l = g.defined(a, it);
    for r in l.s() {
        if r.player().is_some() {
            continue;
        }
        shared |= host & g.types(*r) & CORE;
    }
    shared.count_ones() as i32
}
