// @fx WinsGame wins_game: Defined
use crate::{ir::*, state::*};

pub fn wins_game(g: &mut G, it: &mut It, o: Ix) -> R {
    let players = g.objs(it, o, D::You);
    let mut outcome = 0u8;
    for r in players.s() {
        let Some(p) = r.player() else { continue; };
        let bit = 1u8 << p;
        if outcome == 0 {
            outcome = bit;
        } else if outcome != bit {
            outcome = 3;
        }
    }
    if outcome != 0 {
        g.s.over = outcome;
        return Err(Stop::Over);
    }
    Ok(())
}
