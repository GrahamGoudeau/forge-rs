use crate::{ir::*, state::*};

// @count MaxDistinctOnStack max_distinct_on_stack none
pub fn max_distinct_on_stack(g: &G, _it: &It, _a: u16) -> i32 {
    let mut seen = [false; NE];
    let mut n = 0;
    for x in &g.s.st[..g.s.nst as usize] {
        let e = x.src.e as usize;
        if e != 0 && !seen[e] {
            seen[e] = true;
            n += 1;
        }
    }
    n
}
