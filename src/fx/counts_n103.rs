use crate::{ir::*, state::*};

// @count ManaColorsPaid mana_colors_paid none
pub fn mana_colors_paid(_g: &G, it: &It, _a: u16) -> i32 {
    it.spent.count_ones() as i32
}
