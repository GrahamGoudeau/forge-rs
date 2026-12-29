// @fx LosesGame loses_game: Defined
use crate::{ir::*, state::*};

/// CR 104.1: as soon as exactly one player has lost, the other player wins.
fn check_over(g: &mut G) {
    if g.s.over != 0 {
        return;
    }
    match g.s.lost & 3 {
        1 => g.s.over = 2,
        2 => g.s.over = 1,
        3 => g.s.over = 3,
        _ => {}
    }
}

pub fn loses_game(g: &mut G, it: &mut It, o: Ix) -> R {
    let ps = g.objs(it, o, D::You);
    let mut hit = false;

    for r in ps.s() {
        if let Some(p) = r.player() {
            g.s.lost |= 1u8 << p;
            hit = true;
        }
    }

    if hit {
        g.s.chk = true;
        g.touch();
    }
    check_over(g);
    Ok(())
}
