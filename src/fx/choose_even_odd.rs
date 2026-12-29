// @fx ChooseEvenOdd choose_even_odd: Defined
use crate::{ir::*, state::*};

// Private relation slot for the chosen parity:
// 1 = odd, 2 = even. The engine has no dedicated EvenOdd field yet.
const EVEN_ODD: u8 = 22;

pub fn choose_even_odd(g: &mut G, it: &mut It, o: Ix) -> R {
    let players = g.objs(it, o, D::You);
    for k in 0..2 {
        let p = (g.s.ap as usize) ^ k;
        if !players.has(pl(p)) || (g.s.lost >> p) & 1 != 0 {
            continue;
        }
        let odd = g.yes(Qk::Yes, p, it)?;
        let v = if odd { 1 } else { 2 };
        g.rel_set(EVEN_ODD, it.src, Ref::of(v))?;
    }
    Ok(())
}
