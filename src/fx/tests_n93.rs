use crate::{ir::*, state::*};

// @test wasCastFromHand was_cast_from_hand none
pub fn was_cast_from_hand(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    let Some(k) = g.on_stack(r) else { return false; };
    let st = &g.s.st[k];
    st.k == Ak::Spell && st.flags & itf::COPY == 0 && st.from == zn::HAND
}
