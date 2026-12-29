// @fx ExchangePower exchange_power: BasePower
// @key BasePower bool
use crate::{ir::*, state::*};

pub fn exchange_power(g: &mut G, it: &mut It, o: Ix) -> R {
    let mut cards = List::new();
    let objs = g.objs(it, o, D::SelfCard);
    for r in objs.s() {
        if r.some() && r.player().is_none() {
            cards.push(*r);
        }
    }

    let (c1, c2) = if cards.n == 1 {
        (it.src, cards.v[0])
    } else if cards.n >= 2 {
        (cards.v[0], cards.v[1])
    } else {
        return Ok(());
    };

    let (Some(i1), Some(i2)) = (g.bf(c1), g.bf(c2)) else {
        return Ok(());
    };

    let base_power = g.o(o, K::BasePower_) == Some(1);

    // Forge's getCurrentPower excludes +1/+1 and -1/-1 counters; this
    // engine's derived power includes them, so subtract the net counters.
    let power1 = if base_power {
        g.s.pw[i1] as i32 - g.s.p1[i1] as i32
    } else {
        g.s.pw[i1] as i32
    };
    let power2 = if base_power {
        g.s.pw[i2] as i32 - g.s.p1[i2] as i32
    } else {
        g.s.pw[i2] as i32
    };

    // Absent Duration is until end of turn in Forge. Duration itself is not
    // listed because Forge also supports Duration$ Perpetual, which this
    // engine cannot express.
    let d = dur::EOT;

    for (r, p) in [(c1, power2), (c2, power1)] {
        g.tmp_add(Tmp {
            r,
            k: Tk::SetPT,
            dur: d,
            a: p as i16,
            b: i16::MIN,
            src: it.src,
            who: it.ctl,
            ..Default::default()
        })?;
    }

    Ok(())
}
