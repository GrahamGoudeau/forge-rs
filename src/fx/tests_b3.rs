use crate::{ir::*, state::*};

// @test withFlashback with_flashback none
pub fn with_flashback(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().is_none() && g.fc(r).fb != 0
}

// @test CardOwner card_owner none
pub fn card_owner(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let Some(p) = r.player() else { return false; };
    it.src.e >= 3 && g.s.own[it.src.e as usize] as usize == p
}
