use crate::{ir::*, state::*};

// @count ActivatedThisGame activated_this_game none
pub fn activated_this_game(g: &G, it: &It, _a: u16) -> i32 {
    let mut n = 0;
    for &(r, ab, c) in &g.s.used[..g.s.nused as usize] {
        if r == it.src && ab == it.ab {
            n += c as i32;
        }
    }
    n
}
