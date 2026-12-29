use crate::{ir::*, state::*};

// @test NotDefinedOriginalHost not_defined_original_host none
pub fn not_defined_original_host(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let host = g.s.fl[..g.s.nfl as usize]
        .iter()
        .find(|f| f.id == it.src)
        .map_or(it.src, |f| f.src);
    r != host
}
