// @fx Debuff debuff: Keywords Defined Duration
use crate::{ir::*, state::*};

pub fn debuff(g: &mut G, it: &mut It, o: Ix) -> R {
    let kw = g.o(o, K::Keywords_);
    let d = g.dur(o);
    let list = g.objs(it, o, D::SelfCard);
    for r in list.s() {
        if g.bf(*r).is_none() {
            continue;
        }
        if let Some(k) = kw {
            g.tmp_add(Tmp {
                r: *r,
                k: Tk::NoKw,
                dur: d,
                a: k as i16,
                b: 0,
                ts: 0,
                src: it.src,
                who: it.ctl,
                ..Default::default()
            })?;
        }
    }
    Ok(())
}
