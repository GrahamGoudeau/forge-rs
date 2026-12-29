use crate::{ir::*, state::*};

// @test OriginalHost original_host none
pub fn original_host(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let host = g.s.fl[..g.s.nfl as usize]
        .iter()
        .find(|f| f.id == it.src)
        .map_or(it.src, |f| f.src);
    host.some() && host.e == r.e
}
