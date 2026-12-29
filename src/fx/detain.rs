// @fx Detain detain: Defined
use crate::{ir::*, state::*};

fn add_kw(g: &mut G, r: Ref, who: u8, src: Ref, bit: u64) -> R {
    g.tmp_add(Tmp {
        r,
        k: Tk::Kw1,
        dur: dur::NEXT,
        a: bit.trailing_zeros() as i16,
        b: 0,
        ts: 0,
        src,
        who,
        ..Tmp::default()
    })
}

fn detain_one(g: &mut G, r: Ref, who: u8, src: Ref) -> R {
    if g.bf(r).is_none() {
        return Ok(());
    }

    // Detained permanents cannot activate abilities. Apply this first so the
    // attack/block keywords below are not cleared afterward.
    g.tmp_add(Tmp {
        r,
        k: Tk::NoAbil,
        dur: dur::NEXT,
        a: 0,
        b: 0,
        ts: 0,
        src,
        who,
        ..Tmp::default()
    })?;

    add_kw(g, r, who, src, kw::NOATTACK)?;
    add_kw(g, r, who, src, kw::NOBLOCK)?;

    Ok(())
}

pub fn detain(g: &mut G, it: &mut It, o: Ix) -> R {
    let targets = g.objs(it, o, D::SelfCard);
    let who = it.ctl;
    let src = it.src;

    for r in targets.s() {
        detain_one(g, *r, who, src)?;
    }

    Ok(())
}
