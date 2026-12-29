// DealDamage: damage to targets or Defined$, from DamageSource$ (default the card), with Forge's excess damage, choice, radiance, optional-decider, dividing-on-resolution and remembering behaviour.
// @fx DealDamage deal_damage: NumDmg Defined DamageSource RememberDamaged Condition ConditionOpponentTurn ExcessDamage ExcessDamageCondition OptionalDecider CardChoices PlayerChoices ChoiceAmount Random Radiance RelativeTarget DivideEvenly DividerOnResolution CombatDamage RememberTargets RememberRedirectedExcess ReplaceDyingDefined
// @key ExcessDamage def
// @key ExcessDamageCondition sel
// @key CardChoices sel
// @key RelativeTarget bool
// @key DivideEvenly word
// @key DividerOnResolution def
// @key RememberRedirectedExcess bool
// @key ConditionOpponentTurn bool
use crate::{ir::*, state::*};

pub fn deal_damage(g: &mut G, it: &mut It, o: Ix) -> R {
    if let Some(w) = g.o(o, K::Condition_) {
        if !condition_ok(g, w, it) {
            return Ok(());
        }
    }
    if g.o(o, K::ConditionOpponentTurn_) == Some(1) && g.s.ap as usize == it.ctl as usize {
        return Ok(());
    }

    let mut sources = List::new();
    if let Some(d) = g.o(o, K::DamageSource_) {
        let l = g.defined(d, it);
        for i in 0..l.n {
            let r = l.v[i];
            if r.some() && r.player().is_none() {
                sources.push(r);
            }
        }
    } else if it.src.some() {
        sources.push(it.src);
    }
    if sources.n == 0 {
        return Ok(());
    }

    let mut dmg = g.n(o, K::NumDmg_, it, 0);
    let tix = g.m.ops[o as usize].tgt;

    let has_cc = g.o(o, K::CardChoices_).is_some();
    let has_pc = g.o(o, K::PlayerChoices_).is_some();
    let mut tgts;
    if has_cc || has_pc {
        let mut choices = List::new();
        if let Some(sel) = g.o(o, K::CardChoices_) {
            let l = g.find(1 << zn::BF, sel, it);
            for i in 0..l.n {
                choices.push(l.v[i]);
            }
        }
        if let Some(d) = g.o(o, K::PlayerChoices_) {
            let l = g.defined(d, it);
            for i in 0..l.n {
                let r = l.v[i];
                if r.player().is_some() && !choices.has(r) {
                    choices.push(r);
                }
            }
        }
        let count = g.n(o, K::ChoiceAmount_, it, 1).max(0) as usize;
        tgts = List::new();
        if g.o(o, K::Random_) == Some(1) {
            for _ in 0..count {
                if choices.n == 0 {
                    break;
                }
                let k = g.rnd(choices.n);
                let r = choices.v[k];
                tgts.push(r);
                choices.v.copy_within(k + 1..choices.n, k);
                choices.n -= 1;
                g.rel_add(rel::REM, it.src, r)?;
            }
        } else {
            let qk = if has_cc && !has_pc {
                Qk::Card
            } else if has_pc && !has_cc {
                Qk::Player
            } else {
                Qk::Target
            };
            let picked = g.some_of(qk, it.ctl as usize, it, &choices, count, count)?;
            for i in 0..picked.n {
                tgts.push(picked.v[i]);
            }
        }
    } else {
        tgts = g.objs(it, o, D::SelfCard);
    }

    if let Some(d) = g.o(o, K::OptionalDecider_) {
        let l = g.defined(d, it);
        let mut who = None;
        for i in 0..l.n {
            if let Some(p) = l.v[i].player() {
                who = Some(p);
                break;
            }
        }
        if let Some(p) = who {
            if !g.yes(Qk::Yes, p, it)? {
                return Ok(());
            }
        }
    }

    let remember_targets = g.o(o, K::RememberTargets_) == Some(1);

    if let Some(w) = g.o(o, K::DivideEvenly_) {
        if w == W::RoundedDown {
            dmg = if tgts.n == 0 { 0 } else { dmg / tgts.n as i32 };
        }
    }

    let mut rad = List::new();
    if g.o(o, K::Radiance_) == Some(1) && tix != 0 {
        let mut colors = 0u8;
        for i in 0..tgts.n {
            let r = tgts.v[i];
            if r.player().is_none() {
                colors |= g.color(r);
            }
        }
        if colors != 0 {
            let sel = g.m.tgts[tix as usize].sel;
            let l = g.find(1 << zn::BF, sel, it);
            for i in 0..l.n {
                let r = l.v[i];
                if r.player().is_none()
                    && !tgts.has(r)
                    && !rad.has(r)
                    && g.color(r) & colors != 0
                {
                    rad.push(r);
                }
            }
        }
    }

    let combat = g.o(o, K::CombatDamage_) == Some(1);
    let remember = g.o(o, K::RememberDamaged_) == Some(1);
    let mut did_rem = false;

    for si in 0..sources.n {
        let src = sources.v[si];

        // DividerOnResolution: the chosen player divides the damage among the targeted
        // cards, using the combat-damage assignment prompt.
        if let Some(d) = g.o(o, K::DividerOnResolution_) {
            let players = g.defined(d, it);
            let mut who = None;
            for i in 0..players.n {
                if let Some(p) = players.v[i].player() {
                    who = Some(p);
                    break;
                }
            }
            let Some(p) = who else {
                return Ok(());
            };

            let mut cards = List::new();
            for i in 0..tgts.n {
                let r = tgts.v[i];
                if r.player().is_none() && g.bf(r).is_some() {
                    cards.push(r);
                }
            }

            if dmg > 0 && cards.n > 0 {
                let mut alloc = [0i32; NLIST];
                let mut left = dmg;
                for ci in 0..cards.n {
                    let last = ci + 1 == cards.n;
                    let v = if last {
                        left
                    } else {
                        g.num(Qk::Damage, p, it, 0, left)?
                    };
                    alloc[ci] = v;
                    left -= v;
                }
                if remember_targets && tix != 0 {
                    mark_targets(g, it, o)?;
                }
                for ci in 0..cards.n {
                    let v = alloc[ci];
                    if v > 0 {
                        let r = cards.v[ci];
                        let dealt = g.damage(src, r, v, false, it)?;
                        if remember && dealt > 0 {
                            g.rel_add(rel::REM, it.src, r)?;
                        }
                    }
                }
            }
            return Ok(());
        }

        let mut tg = tgts;
        if g.o(o, K::RelativeTarget_) == Some(1) {
            if let Some(d) = g.o(o, K::Defined_) {
                let mut rel = *it;
                rel.src = src;
                tg = g.defined(d, &rel);
            } else {
                tg = List::one(src);
            }
        }

        for ti in 0..tg.n {
            let r = tg.v[ti];
            let cur;
            if g.divided(it, o) {
                let v = g.share(it, r).unwrap_or(0);
                dmg = v;
                cur = v;
            } else {
                cur = dmg;
            }
            if cur <= 0 {
                continue;
            }
            if r.player().is_none() && g.bf(r).is_none() {
                continue;
            }
            if remember_targets && !did_rem && tix != 0 {
                mark_targets(g, it, o)?;
                did_rem = true;
            }
            hit(g, it, o, src, r, cur, combat, remember)?;
        }

        for i in 0..rad.n {
            let r = rad.v[i];
            if g.bf(r).is_some() && dmg > 0 {
                if remember_targets && !did_rem && tix != 0 {
                    mark_targets(g, it, o)?;
                    did_rem = true;
                }
                hit(g, it, o, src, r, dmg, combat, remember)?;
            }
        }
    }
    crate::fx::pump::replace_dying(g, it, o)?;
    Ok(())
}

fn mark_targets(g: &mut G, it: &It, o: Ix) -> R {
    let ts = g.objs(it, o, D::SelfCard);
    for i in 0..ts.n {
        let r = ts.v[i];
        if r.some() {
            g.rel_add(rel::REM, it.src, r)?;
        }
    }
    Ok(())
}

fn hit(
    g: &mut G,
    it: &It,
    o: Ix,
    src: Ref,
    target: Ref,
    dmg: i32,
    combat: bool,
    remember: bool,
) -> R {
    if dmg <= 0 {
        return Ok(());
    }

    if target.player().is_none() {
        if let Some(def) = g.o(o, K::ExcessDamage_) {
            let ok = match g.o(o, K::ExcessDamageCondition_) {
                Some(sel) => g.is(sel, src, it),
                None => true,
            };
            if ok {
                let dt = g.kwo(src) & kw::DEATHTOUCH != 0;
                let lethal = excess_lethal(g, target, dt);
                let mut to_target = lethal.min(dmg);
                if to_target < 0 {
                    to_target = 0;
                }
                let excess = dmg - to_target;

                if g.o(o, K::RememberRedirectedExcess_) == Some(1) {
                    let n = excess.clamp(0, i16::MAX as i32) as u16;
                    g.rel_add(rel::REMN, it.src, Ref::of(n))?;
                }

                let l = g.defined(def, it);
                let redirect = if l.n > 0 { l.v[0] } else { NO };

                if to_target > 0 {
                    let dealt = g.damage(src, target, to_target, combat, it)?;
                    if remember && dealt > 0 {
                        g.rel_add(rel::REM, it.src, target)?;
                    }
                }
                if excess > 0 && redirect.some() {
                    let dealt = g.damage(src, redirect, excess, combat, it)?;
                    if remember && dealt > 0 {
                        g.rel_add(rel::REM, it.src, redirect)?;
                    }
                }
                return Ok(());
            }
        }
    }

    let dealt = g.damage(src, target, dmg, combat, it)?;
    if remember && dealt > 0 {
        g.rel_add(rel::REM, it.src, target)?;
    }
    Ok(())
}

fn excess_lethal(g: &G, target: Ref, deathtouch: bool) -> i32 {
    let t = g.types(target);
    if t & ty::CREATURE != 0 {
        let Some(i) = g.bf(target) else {
            return 0;
        };
        if deathtouch {
            return (1 - g.s.dmg[i] as i32).max(0);
        }
        return (g.s.tf[i] as i32 - g.s.dmg[i] as i32).max(0);
    }
    if t & ty::PLANESWALKER != 0 {
        return g.ctrn(target, ck::LOYALTY).max(0);
    }
    if t & ty::BATTLE != 0 {
        return g.ctrn(target, ck::DEFENSE).max(0);
    }
    0
}

fn condition_ok(g: &G, w: u16, it: &It) -> bool {
    let you = it.ctl as usize;
    match w {
        W::Kicked => it.kick != 0,
        W::PlayerTurn => g.s.ap as usize == you,
        W::NotPlayerTurn => g.s.ap as usize != you,
        W::Threshold => g.list(zn::GY, you).len() >= 7,
        W::Hellbent => g.list(zn::HAND, you).is_empty(),
        W::Metalcraft => (g.s.ctl[you] & g.s.ty[2]).count_ones() >= 3,
        W::Delirium => {
            let mut t = 0u16;
            for e in g.list(zn::GY, you) {
                t |= g.m.faces[g.s.ef[*e as usize] as usize].types;
            }
            (t & 0x1ff).count_ones() >= 4
        }
        _ => false,
    }
}
