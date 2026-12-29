// @fx PutCounter put_counter: CounterType CounterNum Defined ETB Placer Bolster CounterNumPerDefined EachFromSource Optional UpTo DividedRandomly RememberCards EachExistingCounter PutOnEachOther PutOnDefined OnlyNewKind RememberPut RememberTargets RememberAmount Monstrosity Adapt Condition ConditionNotPresent ConditionPresent ConditionPresent2 ConditionCompare ConditionZone ConditionDefined ConditionPlayerTurn ConditionPhases
// @key CounterNum amt
// @key Placer def
// @key Bolster amt
// @key CounterNumPerDefined amt
// @key EachFromSource def
// @key Optional bool
// @key UpTo bool
// @key DividedRandomly bool
// @key RememberCards bool
// @key PutOnEachOther sel
// @key PutOnDefined def
// @key OnlyNewKind bool
// @key RememberPut bool
// @key ConditionNotPresent sel
// @key ConditionPresent2 sel
// @key Monstrosity amt
// @key Adapt amt
// @trig BecomeMonstrous t_become_monstrous: ValidCard
// @trig Adapt t_adapt: ValidCard
// @test IsMonstrous is_monstrous none
use crate::{ir::*, state::*};

const MONSTROUS: u8 = 250;

/// Selector test for a permanent's monstrous status.
pub fn is_monstrous(g: &G, r: Ref, _it: &It, _arg: u16) -> bool {
    r.player().is_none() && g.rel_get(MONSTROUS, r).is_some()
}

/// Trigger check for the BecomeMonstrous event.
pub fn t_become_monstrous(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool {
    g.m.get(g.m.abils[ab as usize].params, K::ValidCard_)
        .map_or(true, |sel| g.is(sel, ev.r[tr::CARD as usize], it))
}

/// Trigger check for the Adapt event.
pub fn t_adapt(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool {
    g.m.get(g.m.abils[ab as usize].params, K::ValidCard_)
        .map_or(true, |sel| g.is(sel, ev.r[tr::CARD as usize], it))
}

/// Put counters on one recipient. `ETB$ True` queues them for the object that is entering
/// instead of adding them now, like Forge's CounterTable used by an enters replacement.
fn add_ctr(g: &mut G, eit: &It, r: Ref, k: u8, n: i32, etb: bool, remember: bool) -> R {
    if n <= 0 { return Ok(()); }
    if etb && r.player().is_none() {
        let mut left = n;
        while left > 0 {
            if g.netbc >= g.etbc.len() { return Err(Stop::Full); }
            let take = if left > 255 { 255 } else { left };
            g.etbc[g.netbc] = (k, take as u8);
            g.netbc += 1;
            left -= take;
        }
        return Ok(());
    }
    g.ctr_add(r, k, n, eit)?;
    if remember { g.rel_add(rel::REM, eit.src, r)?; }
    Ok(())
}

/// All kinds of counters currently on a card, for EachFromSource.
fn source_counters(g: &G, r: Ref, out: &mut [(u8, i32)]) -> usize {
    if r.player().is_some() || g.bf(r).is_none() { return 0; }
    let mut n = 0;
    let p = g.ctrn(r, ck::P1);
    if p > 0 && n < out.len() { out[n] = (ck::P1, p); n += 1; }
    let m = g.ctrn(r, ck::M1);
    if m > 0 && n < out.len() { out[n] = (ck::M1, m); n += 1; }
    let total = g.s.nctr as usize;
    for j in 0..total {
        let c = g.s.ctrs[j];
        if c.r == r && c.n > 0 && c.k != ck::P1 && c.k != ck::M1 && n < out.len() {
            out[n] = (c.k, c.n as i32);
            n += 1;
        }
    }
    n
}

/// The distinct counter kinds present on an object, for ExistingCounter handling.
fn existing_kinds(g: &G, r: Ref, out: &mut [u8; NCTR + 2]) -> usize {
    let mut n = 0;
    let player = r.player().is_some();
    if player {
        if g.ctrn(r, ck::POISON) > 0 { out[n] = ck::POISON; n += 1; }
        if g.ctrn(r, ck::ENERGY) > 0 { out[n] = ck::ENERGY; n += 1; }
    } else {
        if g.ctrn(r, ck::P1) > 0 { out[n] = ck::P1; n += 1; }
        if g.ctrn(r, ck::M1) > 0 { out[n] = ck::M1; n += 1; }
    }
    let total = g.s.nctr as usize;
    for j in 0..total {
        let c = g.s.ctrs[j];
        if c.r != r || c.n == 0 { continue; }
        if !player && (c.k == ck::P1 || c.k == ck::M1) { continue; }
        if player && (c.k == ck::POISON || c.k == ck::ENERGY) { continue; }
        let mut dup = false;
        let mut q = 0;
        while q < n {
            if out[q] == c.k { dup = true; break; }
            q += 1;
        }
        if !dup && n < out.len() { out[n] = c.k; n += 1; }
    }
    n
}

fn pick_existing_kind(g: &mut G, who: usize, it: &It, kinds: &[u8]) -> R<u8> {
    if kinds.len() == 1 { return Ok(kinds[0]); }
    let mut opts = [0u16; NCTR + 2];
    for i in 0..kinds.len() { opts[i] = kinds[i] as u16; }
    let k = g.pick(Qk::Counter, who, it, &opts[..kinds.len()])?;
    Ok(kinds[k])
}

/// How many objects the selector finds, respecting Forge's ConditionZone and
/// ConditionDefined companions used by the presence conditions.
fn present_count(g: &G, it: &It, o: Ix, sel: Ix) -> i32 {
    if let Some(d) = g.o(o, K::ConditionDefined_) {
        let l = g.defined(d, it);
        let mut n = 0;
        for r in l.s() {
            if g.is(sel, *r, it) { n += 1; }
        }
        return n;
    }
    let zones = g.o(o, K::ConditionZone_).unwrap_or(1u16 << zn::BF);
    g.find(zones as u8, sel, it).n as i32
}

/// Conditions used on PutCounter steps that the shared resolver does not evaluate itself.
fn extra_conditions(g: &mut G, it: &It, o: Ix) -> R<bool> {
    if let Some(w) = g.o(o, K::Condition_) {
        let you = it.ctl as usize;
        let ok = match w {
            W::Kicked => it.kick != 0,
            W::PlayerTurn => g.s.ap as usize == you,
            W::NotPlayerTurn => g.s.ap as usize != you,
            W::Hellbent => g.list(zn::HAND, you).is_empty(),
            W::Threshold => g.list(zn::GY, you).len() >= 7,
            W::Metalcraft => {
                if g.s.dirty { g.derive(); }
                (g.s.ctl[you] & g.s.ty[2]).count_ones() >= 3
            }
            W::Delirium => {
                let mut t = 0u16;
                for e in g.list(zn::GY, you) {
                    t |= g.m.faces[g.s.ef[*e as usize] as usize].types;
                }
                (t & 0x1ff).count_ones() >= 4
            }
            _ => true,
        };
        if !ok { return Ok(false); }
    }

    if let Some(sel) = g.o(o, K::ConditionNotPresent_) {
        if present_count(g, it, o, sel) > 0 { return Ok(false); }
    }

    if let Some(sel) = g.o(o, K::ConditionPresent2_) {
        let n = present_count(g, it, o, sel);
        let ok = if g.o(o, K::ConditionPresent_).is_some() {
            n >= 1
        } else if let Some(c) = g.o(o, K::ConditionCompare_) {
            g.cmp(c, n, it)
        } else {
            n >= 1
        };
        if !ok { return Ok(false); }
    }

    if let Some(v) = g.o(o, K::ConditionPlayerTurn_) {
        let want = v != 0;
        if (g.s.ap as usize == it.ctl as usize) != want { return Ok(false); }
    }

    if let Some(m) = g.o(o, K::ConditionPhases_) {
        if (m >> g.s.ph) & 1 == 0 { return Ok(false); }
    }

    Ok(true)
}

/// Store the amount used by the effect when RememberAmount$ is present.
fn remember_amount(g: &mut G, it: &It, o: Ix, amount: i32) -> R {
    if g.o(o, K::RememberAmount_).is_some() {
        let n = amount.clamp(0, u16::MAX as i32) as u16;
        g.rel_set(rel::REMN, it.src, Ref::of(n))?;
    }
    Ok(())
}

fn per_type(g: &mut G, it: &It, o: Ix, placer: usize, ct: Option<u8>, mut amount: i32, bolster: bool) -> R {
    if g.o(o, K::Optional_).is_some() && !g.yes(Qk::Yes, it.ctl as usize, it)? {
        return Ok(());
    }

    let mut objs = List::new();
    if bolster {
        if g.s.dirty { g.derive(); }
        let activator = it.ctl as usize;
        let cre = g.s.ty[0] & g.s.ctl[activator] & g.live();
        if cre == 0 { return Ok(()); }
        let mut least = i32::MAX;
        for i in bits(cre) {
            let t = g.tough(g.sref(i));
            if t < least { least = t; }
        }
        let mut cands = List::new();
        for i in bits(cre) {
            let r = g.sref(i);
            if g.tough(r) == least { cands.push(r); }
        }
        if cands.n == 0 { return Ok(()); }
        let r = g.one_of(Qk::Card, activator, it, &cands, false)?;
        if r.some() { objs.push(r); }
    } else {
        objs = g.objs(it, o, D::SelfCard);
    }
    if objs.n == 0 { return Ok(()); }

    let etb = g.o(o, K::ETB_).is_some();
    let remember = g.o(o, K::RememberCards_).is_some() || g.o(o, K::RememberPut_).is_some();
    let divided_random = g.o(o, K::DividedRandomly_).is_some();
    let up_to = g.o(o, K::UpTo_).is_some();
    let each_source = g.o(o, K::EachFromSource_);
    let each_existing = g.o(o, K::EachExistingCounter_).is_some();
    let put_each_other = g.o(o, K::PutOnEachOther_).is_some();
    let put_on_def = g.o(o, K::PutOnDefined_).is_some();
    let only_new = g.o(o, K::OnlyNewKind_).is_some();
    let monstrosity = g.o(o, K::Monstrosity_).is_some();
    let adapt = g.o(o, K::Adapt_).is_some();
    let has_counter_num = g.o(o, K::CounterNum_).is_some() || monstrosity || adapt;
    let divided = g.divided(it, o);

    let mut eit = *it;
    eit.ctl = placer as u8;

    if divided_random {
        let Some(k) = ct else { return Ok(()); };
        let mut targets = List::new();
        for r in objs.s() {
            if r.player().is_none() && g.cur(*r) { targets.push(*r); }
        }
        if targets.n == 0 { return Ok(()); }
        let n = amount.max(0);
        for _ in 0..n {
            let j = g.rnd(targets.n);
            let r = targets.v[j];
            add_ctr(g, &eit, r, k, 1, false, remember)?;
        }
        return Ok(());
    }

    let mut cur_amount = amount;
    for obj in objs.s() {
        let obj = *obj;
        let is_player = obj.player().is_some();
        if !is_player && !g.cur(obj) { continue; }

        // ExistingCounter: either copy every kind already there, or choose one kind
        // and put it on the other/defined cards Forge names.
        if each_existing || put_each_other || put_on_def {
            let mut kinds = [0u8; NCTR + 2];
            let kn = existing_kinds(g, obj, &mut kinds);
            if each_existing {
                for j in 0..kn {
                    add_ctr(g, &eit, obj, kinds[j], cur_amount, false, remember)?;
                }
                continue;
            }
            if kn == 0 { continue; }
            let k = pick_existing_kind(g, it.ctl as usize, it, &kinds[..kn])?;
            if put_each_other {
                if let Some(sel) = g.o(o, K::PutOnEachOther_) {
                    if g.s.dirty { g.derive(); }
                    let bf = g.select(sel, g.live(), it);
                    for i in bits(bf) {
                        let r = g.sref(i);
                        if r.e == obj.e { continue; }
                        add_ctr(g, &eit, r, k, cur_amount, false, remember)?;
                    }
                }
                continue;
            }
            if put_on_def {
                if let Some(d) = g.o(o, K::PutOnDefined_) {
                    let defs = g.defined(d, it);
                    for r in defs.s() {
                        let r = *r;
                        if r.player().is_some() || !g.cur(r) { continue; }
                        if only_new && g.ctrn(r, k) >= 1 { continue; }
                        add_ctr(g, &eit, r, k, cur_amount, false, remember)?;
                    }
                }
                continue;
            }
            continue;
        }

        if let Some(d) = each_source {
            if !is_player {
                let srcs = g.defined(d, it);
                for src in srcs.s() {
                    let mut sc = [(0u8, 0i32); NCTR + 2];
                    let sn = source_counters(g, *src, &mut sc);
                    for j in 0..sn {
                        if !has_counter_num { cur_amount = sc[j].1; }
                        add_ctr(g, &eit, obj, sc[j].0, cur_amount, etb, remember)?;
                    }
                }
            }
            continue;
        }

        let Some(k) = ct else { continue; };

        if is_player {
            add_ctr(g, &eit, obj, k, cur_amount, false, remember)?;
            continue;
        }

        if let Some(a) = g.o(o, K::CounterNumPerDefined_) {
            let mut x = *it;
            x.src = obj;
            cur_amount = g.amt(a, &x);
        }

        if divided {
            cur_amount = g.share(it, obj).unwrap_or(0);
        }

        if up_to {
            cur_amount = g.num(Qk::Number, it.ctl as usize, it, 0, cur_amount)?;
        }

        if monstrosity && is_monstrous(g, obj, it, 0) { continue; }

        // CR 701.46: a creature cannot adapt if it already has +1/+1 counters.
        if adapt && g.ctrn(obj, ck::P1) != 0 { continue; }

        add_ctr(g, &eit, obj, k, cur_amount, etb, remember)?;
        if monstrosity {
            g.rel_add(MONSTROUS, obj, Ref::of(1))?;
            let n = cur_amount.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            g.event(Trig::BecomeMonstrous_, &Ev {
                r: [obj, NO, NO, NO, NO],
                n,
                ..Ev::default()
            })?;
        }
        if adapt {
            g.event(Trig::Adapt_, &Ev {
                r: [obj, NO, NO, NO, NO],
                ..Ev::default()
            })?;
        }
    }
    Ok(())
}

pub fn put_counter(g: &mut G, it: &mut It, o: Ix) -> R {
    if !extra_conditions(g, it, o)? { return Ok(()); }

    let activator = it.ctl as usize;

    if g.o(o, K::RememberTargets_).is_some() {
        for k in 0..it.nt as usize {
            if it.td[k] == it.d && it.t[k].some() {
                g.rel_add(rel::REM, it.src, it.t[k])?;
            }
        }
    }

    let mut placer = activator;
    if let Some(d) = g.o(o, K::Placer_) {
        let l = g.defined(d, it);
        for r in l.s() {
            if let Some(p) = r.player() {
                placer = p;
                break;
            }
        }
    }

    // Forge's buildSpellAbility turns Adapt into "+1/+1 counters, amount = Adapt".
    if let Some(a) = g.o(o, K::Adapt_) {
        let amount = g.amt(a, it);
        per_type(g, it, o, placer, Some(ck::P1), amount, false)?;
        return remember_amount(g, it, o, amount);
    }

    if let Some(b) = g.o(o, K::Bolster_) {
        let amount = g.amt(b, it);
        per_type(g, it, o, placer, Some(ck::P1), amount, true)?;
        return remember_amount(g, it, o, amount);
    }

    if let Some(m) = g.o(o, K::Monstrosity_) {
        let amount = g.amt(m, it);
        per_type(g, it, o, placer, Some(ck::P1), amount, false)?;
        return remember_amount(g, it, o, amount);
    }

    let amount = g.n(o, K::CounterNum_, it, 1);
    if g.o(o, K::EachFromSource_).is_some()
        || g.o(o, K::EachExistingCounter_).is_some()
        || g.o(o, K::PutOnEachOther_).is_some()
        || g.o(o, K::PutOnDefined_).is_some()
    {
        per_type(g, it, o, placer, None, amount, false)?;
        return remember_amount(g, it, o, amount);
    }

    let Some(ct) = g.o(o, K::CounterType_) else {
        return remember_amount(g, it, o, amount);
    };
    per_type(g, it, o, placer, Some(ct as u8), amount, false)?;
    remember_amount(g, it, o, amount)
}
