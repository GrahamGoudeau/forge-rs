use crate::{ir::*, state::*};

// @count LeftGraveyardThisTurn left_graveyard_this_turn sel
pub fn left_graveyard_this_turn(g: &G, it: &It, a: u16) -> i32 {
    let s = &g.s;
    let mut n = 0;
    for i in 0..s.nmv as usize {
        let (e, mv) = s.mvlog[i];
        if e == 0 || mv >> 4 != zn::GY {
            continue;
        }
        if g.is(a, g.now(e), it) {
            n += 1;
        }
    }
    n
}

