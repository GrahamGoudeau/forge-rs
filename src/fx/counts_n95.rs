use crate::{ir::*, state::*};

// @count YouCastThisGame you_cast_this_game none
pub fn you_cast_this_game(g: &G, it: &It, _a: u16) -> i32 {
    g.s.cast[it.ctl as usize] as i32
}
