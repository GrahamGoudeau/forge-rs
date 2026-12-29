// @fx Sacrifice sacrifice: SacValid Defined Amount RememberSacrificed Optional Destroy StrictAmount Random ConditionNotPresent ConditionZone ConditionDefined
// @key SacValid sel
// @key RememberSacrificed bool
// @key Optional bool
// @key Destroy bool
// @key StrictAmount bool
// @key Random bool
// @key ConditionNotPresent sel
use crate::{ir::*, state::*};

/// True when the compiled selector is exactly `Self`.
fn is_self(g: &G, sel: Ix) -> bool {
    let v = &g.m.sels;
    let i = sel as usize;
    if !matches!(v.get(i), Some(&S::IsSelf)) {
        return false;
    }
    matches!(v.get(i + 1), Some(&S::End))
}

/// Forge's ConditionNotPresent: the selector must match nothing in the
/// relevant zone, or among the ConditionDefined objects when present.
fn condition_not_present(g: &G, it: &It, o: Ix) -> bool {
    let Some(sel) = g.o(o, K::ConditionNotPresent_) else {
        return true;
    };

    let n = if let Some(d) = g.o(o, K::ConditionDefined_) {
        let l = g.defined(d, it);
        let mut c = 0;
        for r in l.s() {
            if g.is(sel, *r, it) {
                c += 1;
            }
        }
        c
    } else {
        let zones = g.o(o, K::ConditionZone_).unwrap_or(1u16 << zn::BF) as u8;
        g.count(zones, sel, it)
    };

    n == 0
}

pub fn sacrifice(g: &mut G, it: &mut It, o: Ix) -> R {
    if !condition_not_present(g, it, o) {
        return Ok(());
    }

    let optional = g.o(o, K::Optional_) == Some(1);
    let remember = g.o(o, K::RememberSacrificed_) == Some(1);

    // SacValid defaults to Self.
    let self_only = match g.o(o, K::SacValid_) {
        None => true,
        Some(sel) => is_self(g, sel),
    };

    if self_only {
        if let Some(i) = g.bf(it.src) {
            if g.sctl(i) == it.ctl as usize {
                let go = if optional {
                    g.yes(Qk::Yes, it.ctl as usize, it)?
                } else {
                    true
                };
                if go {
                    let old = it.src;
                    let moved = g.sac(old, it)?;
                    if moved.some() && remember {
                        g.rel_add(rel::REM, it.src, old)?;
                    }
                }
            }
        }
        return Ok(());
    }

    let Some(sel) = g.o(o, K::SacValid_) else { return Ok(()) };
    let amount = g.n(o, K::Amount_, it, 1).max(0);
    let destroy = g.o(o, K::Destroy_) == Some(1);
    let strict = g.o(o, K::StrictAmount_) == Some(1);
    let random = g.o(o, K::Random_) == Some(1);

    // Targets if this step targets, otherwise Defined, otherwise the activator.
    let players = g.objs(it, o, D::You);
    let mut wi = 0;
    while wi < players.n {
        let pr = players.v[wi];
        wi += 1;
        let Some(p) = pr.player() else { continue };

        let base = g.s.ctl[p] & g.live();
        let mask = g.select(sel, base, it);
        let mut valid = List::new();
        for i in bits(mask) {
            valid.push(g.sref(i));
        }

        let mut chosen = List::new();

        if random {
            // Random takes precedence over Optional and StrictAmount in Forge.
            let take = valid.n.min(amount as usize);
            let mut rest = valid;
            for _ in 0..take {
                let j = g.rnd(rest.n);
                let r = rest.v[j];
                chosen.push(r);
                let mut k = j;
                while k + 1 < rest.n {
                    rest.v[k] = rest.v[k + 1];
                    k += 1;
                }
                rest.n -= 1;
            }
        } else {
            let min_targets = if optional && !strict { 0 } else { amount };
            let not_enough = strict && (valid.n as i32) < min_targets;
            let confirmed = if not_enough {
                false
            } else if optional {
                g.yes(Qk::Yes, p, it)?
            } else {
                true
            };

            if confirmed {
                let q = if destroy { Qk::Card } else { Qk::Sac };
                chosen = g.some_of(
                    q,
                    p,
                    it,
                    &valid,
                    min_targets as usize,
                    amount as usize,
                )?;
            }
        }

        let mut k = 0;
        while k < chosen.n {
            let r = chosen.v[k];
            k += 1;
            if destroy {
                if g.destroy(r, true, it)? && remember {
                    g.rel_add(rel::REM, it.src, r)?;
                }
            } else {
                let moved = g.sac(r, it)?;
                if moved.some() && remember {
                    g.rel_add(rel::REM, it.src, r)?;
                }
            }
        }
    }

    Ok(())
}
