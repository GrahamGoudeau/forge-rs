// @fx LookAt look_at: Defined
use crate::{ir::*, state::*};

/// Look at the chosen cards. Forge's implementation calls `GameAction.revealTo` for the
/// activating player; this engine has no per-player visibility/UI state, so resolving the
/// effect's targets, Defined objects, or the host card default is the observable rules-engine behavior.
pub fn look_at(g: &mut G, it: &mut It, o: Ix) -> R {
    let _cards = g.objs(it, o, D::SelfCard);
    Ok(())
}
