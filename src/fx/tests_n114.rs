use crate::{ir::*, state::*};

// @test numTargets num_targets none
pub fn num_targets(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    g.on_stack(r).map_or(false, |k| g.s.st[k].nt == 1)
}
