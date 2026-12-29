// @fx Repeat repeat: RepeatSubAbility MaxRepeat RepeatPresent RepeatCompare RepeatDefined RepeatCheckSVar RepeatSVarCompare RepeatOptional RepeatOptionalDecider
// @key RepeatSubAbility op
// @key MaxRepeat amt
// @key RepeatPresent sel
// @key RepeatCompare cmp
// @key RepeatDefined def
// @key RepeatCheckSVar amt
// @key RepeatSVarCompare cmp
// @key RepeatOptional bool
// @key RepeatOptionalDecider def
use crate::{ir::*, state::*};

pub fn repeat(g: &mut G, it: &mut It, o: Ix) -> R {
    let Some(sub) = g.o(o, K::RepeatSubAbility_) else { return Err(crate::state::bug()) };

    let max = if let Some(a) = g.o(o, K::MaxRepeat_) {
        let n = g.amt(a, it);
        if n == 0 { return Ok(()); }
        Some(n)
    } else {
        None
    };

    let d0 = it.d;
    let mut count = 0i32;
    loop {
        it.d = d0;
        g.run(it, sub, d0)?;
        it.d = d0;
        count += 1;

        if let Some(m) = max {
            if m <= count { break; }
        }

        if !check_repeat(g, it, o)? { break; }
    }
    Ok(())
}

fn check_repeat(g: &mut G, it: &It, o: Ix) -> R<bool> {
    if g.s.over != 0 { return Ok(false); }

    if let Some(sel) = g.o(o, K::RepeatPresent_) {
        let n = if let Some(d) = g.o(o, K::RepeatDefined_) {
            let l = g.defined(d, it);
            let mut n = 0;
            for r in l.s() {
                if g.is(sel, *r, it) { n += 1; }
            }
            n
        } else {
            g.count(1 << zn::BF, sel, it)
        };

        let ok = if let Some(c) = g.o(o, K::RepeatCompare_) {
            g.cmp(c, n, it)
        } else {
            n >= 1
        };
        if !ok { return Ok(false); }
    }

    if let Some(a) = g.o(o, K::RepeatCheckSVar_) {
        let x = g.amt(a, it);
        let ok = if let Some(c) = g.o(o, K::RepeatSVarCompare_) {
            g.cmp(c, x, it)
        } else {
            x >= 1
        };
        if !ok { return Ok(false); }
    }

    if g.o(o, K::RepeatOptional_) == Some(1) {
        let who = if let Some(d) = g.o(o, K::RepeatOptionalDecider_) {
            g.defined(d, it).s().iter().find_map(|r| r.player()).unwrap_or(it.ctl as usize)
        } else {
            it.ctl as usize
        };
        return g.yes(Qk::Yes, who, it);
    }

    Ok(true)
}
