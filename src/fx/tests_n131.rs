use crate::{ir::*, state::*};

// @test wasDealtDamageThisTurn was_dealt_damage_this_turn none
pub fn was_dealt_damage_this_turn(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let i = g.lki(r);
    i != NOS && g.s.dmg[i] != 0
}
