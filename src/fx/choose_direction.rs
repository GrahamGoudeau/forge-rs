// @fx ChooseDirection choose_direction:
use crate::{ir::*, state::*};

/// Forge asks the activating player to choose left or right.
/// In this engine's two-player games, left and right both lead to the same next player,
/// so the choice has no separate direction state to update.
pub fn choose_direction(g: &mut G, it: &mut It, _o: Ix) -> R {
    // chooseBinary(..., LeftOrRight): true is Left, false is Right.
    let _left = g.yes(Qk::Yes, it.ctl as usize, it)?;
    Ok(())
}
