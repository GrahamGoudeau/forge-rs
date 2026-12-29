// @fx ExchangeLife exchange_life: RememberOwnLoss RememberDifference
// @key RememberOwnLoss bool
// @key RememberDifference bool
use crate::{ir::*, state::*};

pub fn exchange_life(g: &mut G, it: &mut It, o: Ix) -> R {
    let t = g.objs(it, o, D::You);
    let (mut p1, mut p2) = if t.n == 1 {
        let Some(p) = t.v[0].player() else { return Ok(()); };
        (it.ctl as usize, p)
    } else if t.n >= 2 {
        let Some(a) = t.v[0].player() else { return Ok(()); };
        let Some(b) = t.v[1].player() else { return Ok(()); };
        (a, b)
    } else {
        return Ok(());
    };

    let life1 = g.s.life[p1] as i32;
    let life2 = g.s.life[p2] as i32;
    let diff = (life1 - life2).abs();

    if life2 > life1 {
        let tmp = p1;
        p1 = p2;
        p2 = tmp;
    }

    if diff > 0 {
        let lost = g.lose(p1, diff)?;
        g.gain(p2, diff, it)?;
        if lost > 0
            && g.o(o, K::RememberOwnLoss_) == Some(1)
            && p1 == it.ctl as usize
        {
            g.rel_add(rel::REM, it.src, Ref::of(lost as u16))?;
        }
    }

    if g.o(o, K::RememberDifference_) == Some(1) {
        let d = g.s.life[p1] as i32 - g.s.life[p2] as i32;
        g.rel_add(rel::REM, it.src, Ref::of(d as u16))?;
    }

    Ok(())
}
