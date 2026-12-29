// @fx Token token: TokenScript TokenOwner TokenAmount TokenTapped RememberTokens TokenPower TokenToughness WithCountersType WithCountersAmount ImprintTokens PumpKeywords PumpDuration Condition ConditionPlayerTurn ConditionChosenColor RememberSource TokenColors AttachedTo TokenAttacking TokenBlocking TokenTypes AtEOT ConditionPresent2 ConditionDefined ConditionZone ConditionCompare ConditionLifeTotal ConditionLifeAmount
// @key TokenScript token
// @key AtEOT trigs
// @key TokenOwner def
// @key TokenAmount amt
// @key TokenTapped bool
// @key RememberTokens bool
// @key TokenPower amt
// @key TokenToughness amt
// @key ImprintTokens bool
// @key PumpKeywords kws
// @key PumpDuration word
// @key ConditionPlayerTurn bool
// @key ConditionChosenColor word
// @key RememberSource bool
// @key TokenColors word
// @key AttachedTo def
// @key TokenAttacking bool
// @key TokenBlocking bool
// @key TokenTypes types
// @key ConditionLifeTotal def
// @key ConditionLifeAmount amt
use crate::{ir::*, state::*};

pub fn token(g: &mut G, it: &mut It, o: Ix) -> R {
    if let Some(w) = g.o(o, K::Condition_) {
        if !condition_word(g, w, it) {
            return Ok(());
        }
    }
    if let Some(v) = g.o(o, K::ConditionPlayerTurn_) {
        let own_turn = g.s.ap as usize == it.ctl as usize;
        if own_turn != (v == 1) {
            return Ok(());
        }
    }
    if let Some(v) = g.o(o, K::ConditionChosenColor_) {
        let chosen = g.rel_get(rel::COL, it.src).is_some();
        let ok = if v == W::True {
            chosen
        } else if v == W::False {
            !chosen
        } else {
            match color_word(g, v, it) {
                Some(c) => chosen && ((g.rel_num(rel::COL, it.src) as u8) & 31) == c,
                None => false,
            }
        };
        if !ok {
            return Ok(());
        }
    }
    if !condition_present2(g, it, o) {
        return Ok(());
    }
    if !condition_life(g, it, o) {
        return Ok(());
    }

    let token_types = g.o(o, K::TokenTypes_);
    if let Some(t) = token_types {
        if g.m.li(t).contains(&crate::layers::CHOSEN)
            && g.rel_get(rel::TYPE, it.src).map_or(0, |r| r.u()) == 0
        {
            return Ok(());
        }
    }

    let Some(l) = g.o(o, K::TokenScript_) else { return Err(Stop::Bug) };

    let colors = if let Some(v) = g.o(o, K::TokenColors_) {
        match color_word(g, v, it) {
            Some(c) => Some(c),
            None => return Ok(()),
        }
    } else {
        None
    };

    let n = g.n(o, K::TokenAmount_, it, 1);
    if n < 1 {
        return Ok(());
    }

    let tapped = g.o(o, K::TokenTapped_) == Some(1);
    let remember = g.o(o, K::RememberTokens_) == Some(1);
    let imprint = g.o(o, K::ImprintTokens_) == Some(1);
    let remember_source = g.o(o, K::RememberSource_) == Some(1);
    let attacking = g.o(o, K::TokenAttacking_) == Some(1);
    let blocking = g.o(o, K::TokenBlocking_) == Some(1);

    let attach_to = match g.o(o, K::AttachedTo_) {
        Some(d) => {
            let l = g.defined(d, it);
            if l.n > 0 { l.v[0] } else { NO }
        }
        None => NO,
    };

    let blocked_attacker = if blocking {
        blocking_attacker(g, it, o)
    } else {
        None
    };

    let power = g.o(o, K::TokenPower_).map(|a| g.amt(a, it));
    let toughness = g.o(o, K::TokenToughness_).map(|a| g.amt(a, it));
    let set_power = power.map_or(i16::MIN, |v| v.clamp(i16::MIN as i32 + 1, i16::MAX as i32) as i16);
    let set_toughness = toughness.map_or(i16::MIN, |v| v.clamp(i16::MIN as i32 + 1, i16::MAX as i32) as i16);

    let counter_kind = g.o(o, K::WithCountersType_);
    let counter_count = if counter_kind.is_some() {
        g.n(o, K::WithCountersAmount_, it, 1)
    } else {
        0
    };

    let pump_keywords = g.o(o, K::PumpKeywords_);
    let pump_duration = pump_dur(g, g.o(o, K::PumpDuration_));

    let who = match g.o(o, K::TokenOwner_) {
        Some(d) => g.defined(d, it),
        None => List::one(pl(it.ctl as usize)),
    };

    let mut made = List::new();
    for w in who.s() {
        let Some(p) = w.player() else { continue };
        for &f in g.m.li(l) {
            for _ in 0..n {
                g.etbtap = tapped;
                let r = g.token(f, p, it)?;
                g.etbtap = false;
                if !r.some() {
                    continue;
                }
                made.push(r);

                if let Some(t) = token_types {
                    g.tmp_add(Tmp {
                        r,
                        k: Tk::Types,
                        dur: dur::PERM,
                        a: t as i16,
                        b: 0,
                        ts: 0,
                        src: it.src,
                        who: it.ctl,
                        turn: 0,
                    })?;
                }

                if let Some(c) = colors {
                    g.tmp_add(Tmp {
                        r,
                        k: Tk::Color,
                        dur: dur::PERM,
                        a: c as i16,
                        b: 1,
                        ts: 0,
                        src: it.src,
                        who: it.ctl,
                        turn: 0,
                    })?;
                }

                if power.is_some() || toughness.is_some() {
                    g.tmp_add(Tmp {
                        r,
                        k: Tk::SetPT,
                        dur: dur::PERM,
                        a: set_power,
                        b: set_toughness,
                        ts: 0,
                        src: it.src,
                        who: it.ctl,
                        turn: 0,
                    })?;
                }

                if let Some(kw) = pump_keywords {
                    g.tmp_add(Tmp {
                        r,
                        k: Tk::Kw,
                        dur: pump_duration,
                        a: kw as i16,
                        b: 0,
                        ts: 0,
                        src: it.src,
                        who: it.ctl,
                        turn: 0,
                    })?;
                }

                if let Some(k) = counter_kind {
                    if counter_count > 0 {
                        g.ctr_add(r, k as u8, counter_count, it)?;
                    }
                }

                if attach_to.some() && attach_to != r {
                    if let Some(si) = g.bf(r) {
                        if attach_to.player().is_some() || g.bf(attach_to).is_some() {
                            g.s.att[si] = attach_to;
                            g.dirt();
                        }
                    }
                }

                if attacking {
                    if let Some(si) = g.bf(r) {
                        let ctl = g.sctl(si);
                        let defender = choose_defender(g, ctl, it)?;
                        if defender.some() {
                            g.s.atk |= 1u64 << si;
                            g.s.dfn[si] = defender;
                            g.touch();
                        }
                    }
                }

                if let Some(ai) = blocked_attacker {
                    add_blocker(g, r, ai);
                }

                if remember {
                    g.rel_add(rel::REM, it.src, r)?;
                }
                if imprint {
                    g.rel_add(rel::IMP, it.src, r)?;
                }
                if remember_source {
                    g.rel_add(rel::REM, r, it.src)?;
                }
            }
        }
    }
    if let Some(trigs) = g.o(o, K::AtEOT_) {
        crate::fx::pump_all::add_delayed(g, it, trigs, &made)?;
    }
    Ok(())
}

fn condition_present2(g: &G, it: &It, o: Ix) -> bool {
    let Some(sel) = g.o(o, K::ConditionPresent2_) else { return true };
    let count = if let Some(d) = g.o(o, K::ConditionDefined_) {
        g.defined(d, it)
            .s()
            .iter()
            .filter(|r| g.is(sel, **r, it))
            .count() as i32
    } else {
        let zones = g
            .o(o, K::ConditionZone_)
            .unwrap_or(1u16 << zn::BF) as u8;
        g.find(zones, sel, it).n as i32
    };
    match g.o(o, K::ConditionCompare_) {
        Some(c) => g.cmp(c, count, it),
        None => count >= 1,
    }
}

fn condition_life(g: &G, it: &It, o: Ix) -> bool {
    let Some(d) = g.o(o, K::ConditionLifeTotal_) else { return true };
    let amount = g
        .o(o, K::ConditionLifeAmount_)
        .map(|a| g.amt(a, it));
    let cmp = g.o(o, K::ConditionCompare_).map(|c| {
        let l = g.m.li(c);
        let op = match l[0] {
            0 => Cmp::EQ,
            1 => Cmp::NE,
            2 => Cmp::LT,
            3 => Cmp::LE,
            4 => Cmp::GT,
            _ => Cmp::GE,
        };
        let embedded = if l.len() > 1 {
            Some(g.amt(l[1], it))
        } else {
            None
        };
        (op, embedded)
    });
    for r in g.defined(d, it).s() {
        let Some(p) = r.player() else { continue };
        let life = g.s.life[p] as i32;
        let ok = match (amount, cmp) {
            (Some(a), Some((op, _))) => op.t(life, a),
            (Some(a), None) => life >= a,
            (None, Some((op, Some(a)))) => op.t(life, a),
            (None, Some((op, None))) => op.t(life, 0),
            (None, None) => false,
        };
        if ok {
            return true;
        }
    }
    false
}

fn blocking_attacker(g: &G, it: &It, o: Ix) -> Option<usize> {
    for k in 0..it.nt as usize {
        let r = it.t[k];
        if let Some(i) = g.bf(r) {
            if g.s.atk >> i & 1 != 0 {
                return Some(i);
            }
        }
    }

    let def = g.objs(it, o, D::None);
    for r in def.s() {
        if let Some(i) = g.bf(*r) {
            if g.s.atk >> i & 1 != 0 {
                return Some(i);
            }
        }
    }

    for k in [tr::ATTACKER as usize, tr::SOURCE as usize, tr::NEW as usize] {
        let r = it.ev[k];
        if let Some(i) = g.bf(r) {
            if g.s.atk >> i & 1 != 0 {
                return Some(i);
            }
        }
    }

    if let Some(i) = g.bf(it.src) {
        if g.s.atk >> i & 1 != 0 {
            return Some(i);
        }
    }
    None
}

fn add_blocker(g: &mut G, r: Ref, ai: usize) {
    let Some(bi) = g.bf(r) else { return };
    if g.s.atk >> ai & 1 == 0 {
        return;
    }
    g.s.blk |= 1u64 << bi;
    g.s.bof[bi] = ai as u8;
    g.s.blkd |= 1u64 << ai;
    g.touch();
}

fn choose_defender(g: &mut G, p: usize, it: &It) -> R<Ref> {
    let opp = p ^ 1;
    let mut opts = [0u16; NS + 1];
    let mut n = 0;
    opts[n] = pl(opp).u();
    n += 1;
    for i in bits(g.s.ty[6] & g.s.ctl[opp] & g.live()) {
        if n < opts.len() {
            opts[n] = g.sref(i).u();
            n += 1;
        }
    }
    let k = g.pick(Qk::Attack, p, it, &opts[..n])?;
    Ok(Ref::of(opts[k]))
}

fn condition_word(g: &G, w: u16, it: &It) -> bool {
    let p = it.ctl as usize;
    if w == W::PlayerTurn {
        g.s.ap as usize == p
    } else if w == W::NotPlayerTurn {
        g.s.ap as usize != p
    } else if w == W::Threshold {
        g.list(zn::GY, p).len() >= 7
    } else if w == W::Hellbent {
        g.list(zn::HAND, p).is_empty()
    } else if w == W::Metalcraft {
        (g.s.ty[2] & g.s.ctl[p]).count_ones() >= 3
    } else if w == W::Delirium {
        let mut types = 0u16;
        for e in g.list(zn::GY, p) {
            let fi = g.s.ef[*e as usize] as usize;
            types |= g.m.faces[fi].types & 0x1ff;
        }
        types.count_ones() >= 4
    } else {
        false
    }
}

fn color_word(g: &G, v: u16, it: &It) -> Option<u8> {
    if v == W::ChosenColor {
        let c = g.rel_num(rel::COL, it.src);
        if c > 0 { Some((c as u8) & 31) } else { None }
    } else if v == W::White || v == W::W {
        Some(1)
    } else if v == W::Blue || v == W::U {
        Some(2)
    } else if v == W::Black || v == W::B {
        Some(4)
    } else if v == W::Red || v == W::R {
        Some(8)
    } else if v == W::Green || v == W::G {
        Some(16)
    } else if v == W::Colorless || v == W::C {
        Some(0)
    } else if v == W::All {
        Some(31)
    } else {
        None
    }
}

fn pump_dur(_g: &G, v: Option<u16>) -> u8 {
    let Some(v) = v else { return dur::PERM };
    if v == W::UntilEndOfTurn || v == W::EndOfTurn || v == W::EOT {
        dur::EOT
    } else if v == W::UntilEndOfCombat {
        dur::COMBAT
    } else if v == W::UntilYourNextTurn {
        dur::NEXT
    } else if v == W::UntilTheEndOfYourNextTurn {
        dur::NEXTEND
    } else if v == W::UntilHostLeavesPlay {
        dur::HOST
    } else if v == W::UntilHostLeavesPlayOrEOT {
        dur::HOSTEOT
    } else if v == W::Permanent {
        dur::PERM
    } else {
        dur::EOT
    }
}
