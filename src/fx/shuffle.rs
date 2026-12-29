// @fx Shuffle shuffle: Defined Optional
use crate::{ir::*, state::*};

/// Shuffle each affected player's library. With Optional, the activating player is asked separately for each player.
pub fn shuffle(g: &mut G, it: &mut It, o: Ix) -> R {
    let optional = g.o(o, K::Optional_) == Some(1);
    let players = g.objs(it, o, D::You);

    for &r in players.s() {
        let Some(p) = r.player() else { continue };
        if (g.s.lost >> p) & 1 != 0 { continue; }

        if !optional || g.yes(Qk::Shuffle, it.ctl as usize, it)? {
            g.shuffle(p);
        }
    }

    Ok(())
}
