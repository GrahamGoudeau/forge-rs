// @fx Assimilate assimilate: Defined RememberTargets
use crate::{ir::*, state::*};

pub fn assimilate(g: &mut G, it: &mut It, o: Ix) -> R {
    let targets = g.objs(it, o, D::SelfCard);
    let remember = g.o(o, K::RememberTargets_) == Some(1);
    let controller = it.ctl as usize;
    let anim = animate_list(g);
    let mut counter_targets = [NO; NT];
    let mut ncounter_targets = 0usize;

    for k in 0..targets.n {
        let r = targets.v[k];
        if r.player().is_some() || !g.cur(r) {
            continue;
        }

        // A phased-out permanent is still in the battlefield zone, but is not in play.
        if g.s.zone[r.e as usize] == zn::BF && g.bf(r).is_none() {
            continue;
        }

        if g.bf(r).is_some() {
            if g.ctl(r) != controller {
                g.tmp_add(Tmp {
                    r,
                    k: Tk::Ctl,
                    dur: dur::PERM,
                    a: controller as i16,
                    b: 0,
                    src: it.src,
                    who: it.ctl,
                    ..Tmp::default()
                })?;
            }

            if let Some(l) = anim {
                put_types(g, r, l, it)?;
            }

            // Counter triggers must see the final animated characteristics, and Forge
            // fires them only after every target has been assimilated.
            g.derive();
            g.ctr_put(r, ck::P1, 1);
            if ncounter_targets < counter_targets.len() {
                counter_targets[ncounter_targets] = r;
                ncounter_targets += 1;
            }

            if remember {
                g.rel_add(rel::REM, it.src, r)?;
            }
        } else {
            // The move advances zcc by one. Put the type effect on the object it will become,
            // so layers apply it during enter() before zone-change triggers are checked.
            let pred = Ref { e: r.e, z: r.z.wrapping_add(1) };
            let mut types_ts: Option<u16> = None;
            if let Some(l) = anim {
                types_ts = Some(put_types(g, pred, l, it)?);
            }

            // Cards entering from a non-battlefield zone enter with the +1/+1 counter.
            if g.netbc as usize >= g.etbc.len() {
                return Err(Stop::Full);
            }
            let n = g.netbc as usize;
            g.etbc[n] = (ck::P1, 1);
            g.netbc += 1;

            let nr = g.mv_at(r, zn::BF, 0, controller, it)?;
            if nr.some() {
                if nr != pred {
                    if let Some(ts) = types_ts {
                        g.tmp_end(|_, t| t.k == Tk::Types && t.r == pred && t.ts == ts);
                    }
                    if let Some(l) = anim {
                        put_types(g, nr, l, it)?;
                        g.derive();
                    }
                }

                follow(g, it, r, nr)?;
                if remember {
                    g.rel_add(rel::REM, it.src, nr)?;
                }
            } else {
                if let Some(ts) = types_ts {
                    g.tmp_end(|_, t| t.k == Tk::Types && t.r == pred && t.ts == ts);
                }
                if remember {
                    g.rel_add(rel::REM, it.src, r)?;
                }
            }
        }
    }

    for k in 0..ncounter_targets {
        let r = counter_targets[k];
        let e = Ev {
            r: [r, pl(it.ctl as usize), NO, it.src, NO],
            n: 1,
            k: ck::P1 as u16,
            ..Ev::default()
        };
        if g.s.modes >> (Trig::CounterAdded_ as u8 & 63) & 1 != 0 {
            g.event(Trig::CounterAdded_, &e)?;
        }
        g.event(Trig::CounterAddedOnce_, &e)?;
    }

    Ok(())
}

fn put_types(g: &mut G, r: Ref, l: Ix, it: &It) -> R<u16> {
    g.tmp_add(Tmp {
        r,
        k: Tk::Types,
        dur: dur::PERM,
        a: l as i16,
        b: tyf::NOCRE,
        src: it.src,
        who: it.ctl,
        ..Tmp::default()
    })?;
    Ok(g.s.ts)
}

/// Find an existing type list adding Artifact, Creature and Borg.
/// If no such list exists, fall back to a plain Artifact+Creature list if the tables have one.
fn animate_list(g: &G) -> Option<Ix> {
    let want = ty::ARTIFACT | ty::CREATURE;
    let borg = W::Borg as u16;
    let l = &g.m.lists;

    let mut with_borg: Option<Ix> = None;
    let mut plain: Option<Ix> = None;

    let mut i = 0usize;
    while i + 1 < l.len() {
        let n = l[i] as usize;
        if n > 0 && n <= 8 && i + 1 + n <= l.len() && l[i + 1] == want {
            if n == 1 {
                if plain.is_none() {
                    plain = Some(i as Ix);
                }
            } else if n == 2 && l[i + 2] == borg && with_borg.is_none() {
                with_borg = Some(i as Ix);
            }
        }
        i += 1;
    }

    with_borg.or(plain)
}

/// Zone-changing a card changes its Ref. Keep target slots and remembered/chosen/imprinted
/// relations pointing at the current object, as Forge's persistent Card object would.
fn follow(g: &mut G, it: &mut It, old: Ref, new: Ref) -> R {
    if old == new {
        return Ok(());
    }

    for k in 0..it.nt as usize {
        if it.t[k] == old {
            it.t[k] = new;
        }
    }

    for k in [rel::REM, rel::IMP, rel::EXW, rel::CHC] {
        swap_rel(g, k, it.src, old, new)?;
    }

    Ok(())
}

fn swap_rel(g: &mut G, k: u8, h: Ref, old: Ref, new: Ref) -> R {
    if old == new || !h.some() {
        return Ok(());
    }

    let mut all = List::new();
    g.rel_all(k, h, &mut all);

    let mut found = false;
    for i in 0..all.n {
        if all.v[i] == old {
            found = true;
            break;
        }
    }
    if !found {
        return Ok(());
    }

    g.rel_clear(k, h);
    for i in 0..all.n {
        let v = if all.v[i] == old { new } else { all.v[i] };
        g.rel_add(k, h, v)?;
    }

    Ok(())
}
