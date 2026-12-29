use crate::{ir::*, state::*};

// @test ExiledWithSourceLKI exiled_with_source_lki none
pub fn exiled_with_source_lki(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.e == 0 || r.player().is_some() {
        return false;
    }
    let mut l = List::new();
    g.rel_all(rel::EXW, it.src, &mut l);
    for x in l.s() {
        if x.e == r.e {
            return true;
        }
    }
    false
}
