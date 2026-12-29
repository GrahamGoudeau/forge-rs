// @fx Fight fight: Defined Optional
// @key Optional bool
use crate::{ir::*, state::*};

pub fn fight(g: &mut G, it: &mut It, o: Ix) -> R {
    if g.s.dirty {
        g.derive();
    }

    // Targets of this Fight step, as card targets (Forge's getTargetCards()).
    let mut tgts = List::new();
    for k in 0..it.nt as usize {
        if it.td[k] == it.d {
            let r = it.t[k];
            if r.some() && r.player().is_none() {
                tgts.push(r);
            }
        }
    }

    let mut fighter1 = if tgts.n > 0 { tgts.v[0] } else { NO };
    let mut fighter2 = NO;

    if let Some(d) = g.o(o, K::Defined_) {
        // Defined fighters must still be the same objects, on the battlefield,
        // not phased out, and creatures (701.12b).
        let defs = g.defined(d, it);
        let mut valid = List::new();
        for r in defs.s() {
            if g.bf(*r).is_some() && g.types(*r) & ty::CREATURE != 0 {
                valid.push(*r);
            }
        }

        if valid.n > 0 {
            if valid.n > 1 && !fighter1.some() {
                // Both fighters can come from Defined when no target supplied the first.
                fighter1 = valid.v[0];
                fighter2 = valid.v[1];
            } else {
                // Match Forge's ordering: Defined becomes fighter 1 and any
                // already-found first fighter becomes fighter 2.
                fighter2 = fighter1;
                fighter1 = valid.v[0];
            }
        }
    } else if tgts.n > 1 {
        fighter2 = tgts.v[1];
    }

    if !fighter1.some() || !fighter2.some() {
        return Ok(());
    }

    // Optional$ makes the fight conditional on confirmation from the host's controller.
    if g.o(o, K::Optional_) == Some(1) {
        let who = g.ctl(it.src);
        if !g.yes(Qk::Yes, who, it)? {
            return Ok(());
        }
    }

    if fighter1 == fighter2 {
        // 701.12c: a creature fighting itself deals damage equal to twice its power.
        let n = g.power(fighter1).saturating_mul(2);
        g.damage(fighter1, fighter1, n, false, it)?;
    } else {
        // Forge computes both powers before dealing either direction of damage.
        let dmg1 = g.power(fighter1);
        let dmg2 = g.power(fighter2);
        g.damage(fighter1, fighter2, dmg1, false, it)?;
        g.damage(fighter2, fighter1, dmg2, false, it)?;
    }

    Ok(())
}
