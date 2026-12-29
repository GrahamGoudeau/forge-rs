// @fx StoreSVar store_s_var: SVar Type Expression
// @key SVar word
// @key Expression amt
use crate::{ir::*, state::*};

pub fn store_s_var(g: &mut G, it: &mut It, o: Ix) -> R {
    let Some(sv) = g.o(o, K::SVar_) else { return Ok(()) };
    let Some(ty) = g.o(o, K::Type_) else { return Ok(()) };
    let Some(expr) = g.o(o, K::Expression_) else { return Ok(()) };

    // Only X has a runtime representation in this engine. Other SVar names
    // have nothing to set, and the game should not stop for them.
    if sv != W::X {
        return Ok(());
    }

    let slot = g.lki(it.src);
    let mut fl = NOS;
    if slot == NOS {
        let mut k = 0;
        while k < g.s.nfl as usize {
            if g.s.fl[k].id == it.src {
                fl = k;
                break;
            }
            k += 1;
        }
    }
    let current_x = if slot != NOS {
        g.s.xp[slot] as i16
    } else if fl != NOS {
        g.s.fl[fl].x
    } else {
        it.x
    };

    let value = if ty == W::Number {
        match g.m.amts[expr as usize] {
            A::Zero => 0,
            A::K(n) => n as i32,
            _ => return Err(crate::state::bug()),
        }
    } else if ty == W::Count || ty == W::CountSVar || ty == W::Calculate {
        g.n(o, K::Expression_, it, 0)
    } else if ty == W::Triggered {
        let trig = it.ev[tr::CARD as usize];
        if !trig.some() || trig.player().is_some() {
            return Err(crate::state::bug());
        }
        let mut x = *it;
        x.src = trig;
        let i = g.lki(trig);
        x.x = if i != NOS { g.s.xp[i] as i16 } else { 0 };
        g.n(o, K::Expression_, &x, 0)
    } else if ty == W::Targeted {
        let mut sum = 0;
        let mut k = 0;
        while k < it.nt as usize {
            let r = it.t[k];
            k += 1;
            if !r.some() || r.player().is_some() {
                continue;
            }
            let mut x = *it;
            x.src = r;
            let i = g.lki(r);
            x.x = if i != NOS { g.s.xp[i] as i16 } else { 0 };
            sum += g.n(o, K::Expression_, &x, 0);
        }
        sum
    } else if ty == W::AdditiveForEach {
        current_x as i32 + g.n(o, K::Expression_, it, 0)
    } else {
        // Forge leaves value at 0 for unhandled Type values and stores it.
        0
    };

    if value < i16::MIN as i32 || value > i16::MAX as i32 {
        return Err(crate::state::bug());
    }
    if slot != NOS && (value < 0 || value > u8::MAX as i32) {
        return Err(crate::state::bug());
    }

    let v = value as i16;
    it.x = v;

    if slot != NOS {
        g.s.xp[slot] = value as u8;
        g.dirt();
    } else if fl != NOS {
        g.s.fl[fl].x = v;
        g.dirt();
    } else {
        g.touch();
    }

    Ok(())
}
