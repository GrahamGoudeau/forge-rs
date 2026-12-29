// @fx Pump pump: NumAtt NumDef KW KWChoice RandomKeyword RandomKWNum NoRepetition SharedKeywordsZone SharedRestrictions Defined Duration Optional RememberTargets RememberObjects ForgetObjects ImprintCards ForgetImprinted RememberPumped AtEOT Radiance Condition ConditionPlayerTurn ConditionPhases ConditionPresent2 ConditionCompare ConditionZone ConditionDefined ReplaceDyingDefined ThisDefinedAndTgts GrantFlashback
// @key ForgetObjects def
// @key ForgetImprinted def
// @key ConditionPlayerTurn bool
// @key ConditionPhases phases
// @key RememberPumped bool
// @key KWChoice kwl
// @key RandomKeyword bool
// @key RandomKWNum amt
// @key NoRepetition bool
// @key SharedKeywordsZone zones
// @key SharedRestrictions sel
// @key ReplaceDyingDefined def
// @key GrantFlashback bool
use crate::{ir::*, state::*};

pub fn pump(g: &mut G, it: &mut It, o: Ix) -> R {
    if !cond_ok(g, o, it) {
        return Ok(());
    }

    if g.o(o, K::Optional_).is_some() && !g.yes(Qk::Yes, it.ctl as usize, it)? {
        return Ok(());
    }

    // Forge computes the card targets before modifying remembered objects.
    let target_cards = collect_cards(g, it, o);
    if g.o(o, K::GrantFlashback_) == Some(1) {
        // until end of turn the card may be cast from the graveyard for its mana cost, then exiled
        for r in target_cards.s() {
            if g.cur(*r) && g.s.zone[r.e as usize] == zn::GY {
                g.rel_set(rel::FBGRANT, *r, Ref::of(g.s.turn))?;
            }
        }
        return Ok(());
    }

    let mut keywords = keyword_mask(g, it, o)?;

    if let Some(zones) = g.o(o, K::SharedKeywordsZone_) {
        let restrictions = g.o(o, K::SharedRestrictions_);
        let shared = shared_union(g, zones, restrictions, it);
        keywords &= shared;
    }

    if g.o(o, K::RandomKeyword_).is_some() {
        if g.o(o, K::NoRepetition_).is_some() && target_cards.n > 0 {
            keywords &= !g.kwo(target_cards.v[0]);
        }
        let n = g.n(o, K::RandomKWNum_, it, 1);
        keywords = random_mask(g, keywords, n);
    }

    let a = g.n(o, K::NumAtt_, it, 0);
    let d = g.n(o, K::NumDef_, it, 0);
    let dur = g.dur(o);

    if g.o(o, K::RememberTargets_).is_some() {
        for k in 0..it.nt as usize {
            if it.td[k] == it.d && it.t[k].some() {
                g.rel_add(rel::REM, it.src, it.t[k])?;
            }
        }
    }

    if let Some(x) = g.o(o, K::RememberObjects_) {
        let l = g.defined(x, it);
        for r in l.s() {
            g.rel_add(rel::REM, it.src, *r)?;
        }
    }

    if let Some(x) = g.o(o, K::ForgetObjects_) {
        let l = g.defined(x, it);
        forget(g, it.src, rel::REM, &l)?;
    }

    if let Some(x) = g.o(o, K::ImprintCards_) {
        let l = g.defined(x, it);
        for r in l.s() {
            g.rel_add(rel::IMP, it.src, *r)?;
        }
    }

    if let Some(x) = g.o(o, K::ForgetImprinted_) {
        let l = g.defined(x, it);
        forget(g, it.src, rel::IMP, &l)?;
    }

    let rem_pumped = g.o(o, K::RememberPumped_).is_some();

    for r in target_cards.s() {
        apply_card(g, it, *r, a, d, keywords, dur, rem_pumped)?;
    }

    if g.o(o, K::AtEOT_).is_some() && target_cards.n > 0 {
        register_eot(g, it, o, &target_cards)?;
    }

    if g.o(o, K::Radiance_).is_some() {
        let l = radiance(g, it, o);
        for r in l.s() {
            apply_card(g, it, *r, a, d, keywords, dur, rem_pumped)?;
        }
    }

    replace_dying(g, it, o)?;

    Ok(())
}

/// Cards this Pump acts on. Normally this is the targeting branch or Defined$/Self.
/// With ThisDefinedAndTgts, Forge's target helper appends the objects selected by
/// Defined$ (or the source itself when Defined$ is absent) to the targeted cards.
fn collect_cards(g: &G, it: &It, o: Ix) -> List {
    if g.m.ops[o as usize].tgt != 0
        && g.o(o, K::ThisDefinedAndTgts_).is_some()
    {
        let mut out = List::new();

        for k in 0..it.nt as usize {
            if it.td[k] == it.d
                && it.t[k].some()
                && it.t[k].player().is_none()
            {
                out.push(it.t[k]);
            }
        }

        let defined = match g.o(o, K::Defined_) {
            Some(x) => g.defined(x, it),
            None => List::one(it.src),
        };
        for r in defined.s() {
            if r.player().is_none() {
                out.push(*r);
            }
        }

        return out;
    }

    let objs = g.objs(it, o, D::SelfCard);
    let mut out = List::new();
    for r in objs.s() {
        if r.player().is_none() {
            out.push(*r);
        }
    }
    out
}

fn keyword_mask(g: &mut G, it: &It, o: Ix) -> R<u64> {
    if let Some(k) = g.o(o, K::KW_) {
        return Ok(g.m.kws[k as usize]);
    }

    if let Some(l) = g.o(o, K::KWChoice_) {
        let mut opts = [0u16; 128];
        let n = {
            let src = g.m.li(l);
            let n = src.len().min(opts.len());
            for i in 0..n {
                opts[i] = src[i];
            }
            n
        };
        if n == 0 {
            return Ok(0);
        }
        let idx = g.pick(Qk::Keyword, it.ctl as usize, it, &opts[..n])?;
        let kw = opts[idx];
        return Ok(1u64 << (kw & 63));
    }

    Ok(0)
}

fn random_mask(g: &mut G, mask: u64, n: i32) -> u64 {
    if mask == 0 || n <= 0 {
        return 0;
    }
    let count = mask.count_ones() as i32;
    let k = n.min(count) as usize;
    let mut rest = mask;
    let mut out = 0u64;

    for _ in 0..k {
        let c = rest.count_ones() as usize;
        let j = g.rnd(c);
        let mut t = rest;
        for _ in 0..j {
            t &= t - 1;
        }
        let bit = t.trailing_zeros();
        let b = 1u64 << bit;
        out |= b;
        rest &= !b;
    }

    out
}

fn shared_union(g: &G, zones: u16, restrictions: Option<u16>, it: &It) -> u64 {
    let z = zones as u8;
    let mut union = 0u64;

    if (z >> zn::BF) & 1 != 0 {
        for i in bits(g.live()) {
            let r = g.sref(i);
            if restriction_ok(g, restrictions, r, it) {
                union |= g.kwo(r);
            }
        }
    }

    for zone in [zn::HAND, zn::LIB, zn::GY, zn::EXILE] {
        if (z >> zone) & 1 == 0 {
            continue;
        }
        for p in [0usize, 1] {
            for e in g.list(zone, p) {
                let r = g.now(*e);
                if restriction_ok(g, restrictions, r, it) {
                    union |= g.kwo(r);
                }
            }
        }
    }

    if (z >> zn::STACK) & 1 != 0 {
        for k in 0..g.s.nst as usize {
            let st = g.s.st[k];
            if st.k != Ak::Spell || !st.id.some() {
                continue;
            }
            if restriction_ok(g, restrictions, st.id, it) {
                union |= g.kwo(st.id);
            }
        }
    }

    if (z >> zn::COMMAND) & 1 != 0 {
        for e in 3..g.s.ne as usize {
            if g.s.zone[e] != zn::COMMAND {
                continue;
            }
            let r = g.now(e as u8);
            if restriction_ok(g, restrictions, r, it) {
                union |= g.kwo(r);
            }
        }
    }

    union
}

fn restriction_ok(g: &G, restrictions: Option<u16>, r: Ref, it: &It) -> bool {
    match restrictions {
        None => true,
        Some(sel) => sel_and_match(g, sel, r, it),
    }
}

// SharedRestrictions is split on commas by Forge and every piece must match.
// The compiler represents those commas as top-level S::Or, so evaluate each
// alternative conjunction as part of one overall AND.
fn sel_and_match(g: &G, sel: Ix, r: Ref, it: &It) -> bool {
    let mut i = sel as usize;
    let mut not = false;

    loop {
        let t = g.m.sels[i];
        i += 1;

        if t == S::End {
            return true;
        }
        if t == S::Or {
            not = false;
            continue;
        }
        if t == S::Not {
            not = !not;
            continue;
        }

        let v = g.test1(t, r, it);
        if v == not {
            return false;
        }
        not = false;
    }
}

fn apply_card(
    g: &mut G,
    it: &It,
    r: Ref,
    a: i32,
    b: i32,
    keywords: u64,
    d: u8,
    remember: bool,
) -> R {
    if g.bf(r).is_none() {
        return Ok(());
    }

    g.pump(r, a, b, d, it)?;
    apply_keywords(g, it, r, keywords, d)?;

    if remember {
        g.rel_add(rel::REM, it.src, r)?;
    }

    Ok(())
}

fn apply_keywords(g: &mut G, it: &It, r: Ref, keywords: u64, d: u8) -> R {
    if keywords == 0 {
        return Ok(());
    }

    if let Some(k) = find_kw_index(g, keywords) {
        g.tmp_add(Tmp {
            r,
            k: Tk::Kw,
            dur: d,
            a: k as i16,
            b: 0,
            ts: 0,
            src: it.src,
            who: it.ctl,
            turn: 0,
        })?;
        return Ok(());
    }

    let mut left = keywords;
    while left != 0 {
        let bit = left.trailing_zeros() as i16;
        g.tmp_add(Tmp {
            r,
            k: Tk::Kw1,
            dur: d,
            a: bit,
            b: 0,
            ts: 0,
            src: it.src,
            who: it.ctl,
            turn: 0,
        })?;
        left &= left - 1;
    }
    Ok(())
}

fn find_kw_index(g: &G, mask: u64) -> Option<u16> {
    if mask == 0 {
        return None;
    }
    for i in 0..N_KW {
        if g.m.kws[i] == mask {
            return Some(i as u16);
        }
    }
    None
}

fn register_eot(g: &mut G, it: &It, o: Ix, cards: &List) -> R {
    let Some(trigs) = g.o(o, K::AtEOT_) else {
        return Ok(());
    };
    if cards.n == 0 || g.m.li(trigs).is_empty() {
        return Ok(());
    }

    let n = g.s.nfl as usize;
    if n >= NFL {
        return Err(Stop::Full);
    }

    // Forge's registerDelayedTrigger remembers the cards handed to it.
    for r in cards.s() {
        g.rel_add(rel::REM, it.src, *r)?;
    }

    let e = g.new_ent(0, it.ctl as usize)?;
    g.s.zone[e as usize] = zn::COMMAND;
    let id = g.now(e);

    g.s.fl[n] = Fl {
        id,
        src: it.src,
        abs: [0, trigs, 0],
        ctl: it.ctl,
        dur: dur::ONCE, // fires once, and ends at end of turn if it never fires
        x: it.x,
        ts: g.s.ts,
        turn: g.s.turn,
        ez: 0,
        fz: 0,
    };
    g.s.nfl += 1;
    g.dirt();
    Ok(())
}

pub fn replace_dying(g: &mut G, it: &It, o: Ix) -> R {
    let Some(x) = g.o(o, K::ReplaceDyingDefined_) else {
        return Ok(());
    };

    let l = g.defined(x, it);
    for r in l.s() {
        if r.player().is_some()
            || !g.cur(*r)
            || g.s.zone[r.e as usize] != zn::BF
        {
            continue;
        }

        // this turn, if it would die, exile it instead
        g.tmp_add(Tmp {
            r: *r,
            k: Tk::DieExile,
            dur: dur::EOT,
            a: 0,
            b: 0,
            ts: 0,
            src: it.src,
            who: it.ctl,
            turn: 0,
        })?;
    }

    Ok(())
}

fn forget(g: &mut G, host: Ref, kind: u8, del: &List) -> R {
    if del.n == 0 {
        return Ok(());
    }

    let mut all = List::new();
    g.rel_all(kind, host, &mut all);
    if !all.s().iter().any(|r| del.has(*r)) {
        return Ok(());
    }

    g.rel_clear(kind, host);
    for r in all.s() {
        if !del.has(*r) {
            g.rel_add(kind, host, *r)?;
        }
    }
    Ok(())
}

fn radiance(g: &G, it: &It, o: Ix) -> List {
    let mut out = List::new();
    let op = &g.m.ops[o as usize];
    if op.tgt == 0 {
        return out;
    }

    let mut targets = List::new();
    for k in 0..it.nt as usize {
        if it.td[k] == it.d && it.t[k].some() && it.t[k].player().is_none() {
            targets.push(it.t[k]);
        }
    }
    if targets.n == 0 {
        return out;
    }

    let sel = g.m.tgts[op.tgt as usize].sel;
    let matches = g.select(sel, g.live(), it);
    for i in bits(matches) {
        let r = g.sref(i);
        if targets.has(r) {
            continue;
        }
        let c = g.color(r);
        if c == 0 {
            continue;
        }
        let mut shares = false;
        for t in targets.s() {
            if g.color(*t) & c != 0 {
                shares = true;
                break;
            }
        }
        if shares && !out.has(r) {
            out.push(r);
        }
    }

    out
}

fn count_present(g: &G, sel: Ix, zone: Option<u16>, defined: Option<u16>, it: &It) -> i32 {
    if let Some(d) = defined {
        let l = g.defined(d, it);
        let mut n = 0;
        for r in l.s() {
            if g.is(sel, *r, it) {
                n += 1;
            }
        }
        return n;
    }
    let zones = zone.unwrap_or(1u16 << zn::BF) as u8;
    g.count(zones, sel, it)
}

fn cond_ok(g: &G, o: Ix, it: &It) -> bool {
    let p = it.ctl as usize;

    if let Some(v) = g.o(o, K::ConditionPlayerTurn_) {
        if (g.s.ap as usize == p) != (v == 1) {
            return false;
        }
    }

    if let Some(m) = g.o(o, K::ConditionPhases_) {
        if ((m >> (g.s.ph as u32)) & 1) == 0 {
            return false;
        }
    }

    if let Some(sel) = g.o(o, K::ConditionPresent2_) {
        let n = count_present(
            g,
            sel,
            g.o(o, K::ConditionZone_),
            g.o(o, K::ConditionDefined_),
            it,
        );
        let ok = match g.o(o, K::ConditionCompare_) {
            Some(c) => g.cmp(c, n, it),
            None => n >= 1,
        };
        if !ok {
            return false;
        }
    }

    let Some(w) = g.o(o, K::Condition_) else {
        return true;
    };

    match w {
        W::Kicked => it.kick != 0,
        W::PlayerTurn => g.s.ap as usize == p,
        W::NotPlayerTurn => g.s.ap as usize != p,
        W::Threshold => g.list(zn::GY, p).len() >= 7,
        W::Hellbent => g.list(zn::HAND, p).is_empty(),
        W::Metalcraft => (g.s.ctl[p] & g.s.ty[2]).count_ones() >= 3,
        W::Delirium => {
            let mut t = 0u16;
            for e in g.list(zn::GY, p) {
                t |= g.m.faces[g.s.ef[*e as usize] as usize].types;
            }
            (t & 0x1ff).count_ones() >= 4
        }
        _ => true,
    }
}
