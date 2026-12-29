// @fx AddOrRemoveCounter add_or_remove_counter: CounterNum CounterType Defined EachExistingCounter Optional RemoveConditionSVar RemoveConditionSVarCompare RememberRemovedCards
// @key EachExistingCounter bool
// @key RememberRemovedCards bool
// @key RemoveConditionSVar amt
// @key RemoveConditionSVarCompare cmp
use crate::{ir::*, state::*};

fn has_counters(g: &G, r: Ref) -> bool {
    if g.ctrn(r, ck::P1) > 0 || g.ctrn(r, ck::M1) > 0 {
        return true;
    }
    for c in &g.s.ctrs[..g.s.nctr as usize] {
        if c.r == r && c.n > 0 && c.k != ck::P1 && c.k != ck::M1 {
            return true;
        }
    }
    false
}

fn existing_counters(g: &G, r: Ref) -> List {
    let mut l = List::new();
    if g.ctrn(r, ck::P1) > 0 {
        l.push(Ref::of(ck::P1 as u16));
    }
    if g.ctrn(r, ck::M1) > 0 {
        l.push(Ref::of(ck::M1 as u16));
    }
    for c in &g.s.ctrs[..g.s.nctr as usize] {
        if c.r == r && c.n > 0 && c.k != ck::P1 && c.k != ck::M1 {
            l.push(Ref::of(c.k as u16));
        }
    }
    l
}

fn can_receive(g: &G, r: Ref, ctype: Option<u8>) -> bool {
    let Some(k) = ctype else { return true };
    if k == ck::LOYALTY {
        return g.types(r) & ty::PLANESWALKER != 0;
    }
    if k == ck::DEFENSE {
        return g.types(r) & ty::BATTLE != 0;
    }
    true
}

fn can_remove(g: &G, r: Ref, ctype: Option<u8>) -> bool {
    let Some(k) = ctype else { return has_counters(g, r) };
    if k == ck::LOYALTY && g.types(r) & ty::PLANESWALKER == 0 {
        return false;
    }
    if k == ck::DEFENSE && g.types(r) & ty::BATTLE == 0 {
        return false;
    }
    g.ctrn(r, k) > 0
}

fn one_counter(g: &mut G, it: &It, o: Ix, r: Ref, ctype: Option<u8>, amount: i32, pl: usize, remember: bool) -> R {
    let chosen = if let Some(k) = ctype {
        k
    } else {
        let l = existing_counters(g, r);
        if l.n == 0 {
            return Ok(());
        }
        g.one_of(Qk::Counter, pl, it, &l, false)?.u() as u8
    };

    let put = if let Some(sv) = g.o(o, K::RemoveConditionSVar_) {
        let value = g.amt(sv, it);
        let condition = if let Some(c) = g.o(o, K::RemoveConditionSVarCompare_) {
            g.cmp(c, value, it)
        } else {
            value >= 1
        };
        !condition
    } else {
        let receive = can_receive(g, r, ctype);
        let remove = can_remove(g, r, ctype);
        if !receive && !remove {
            return Ok(());
        }
        if receive && !remove {
            true
        } else if !receive && remove {
            false
        } else {
            g.yes(Qk::Yes, pl, it)?
        }
    };

    if put {
        g.ctr_add(r, chosen, amount, it)?;
    } else {
        g.ctr_sub(r, chosen, amount);
        if remember {
            g.rel_add(rel::REM, it.src, r)?;
        }
    }
    Ok(())
}

pub fn add_or_remove_counter(g: &mut G, it: &mut It, o: Ix) -> R {
    let amount = g.n(o, K::CounterNum_, it, 1);
    if amount <= 0 {
        return Ok(());
    }

    let ctype = g.o(o, K::CounterType_).map(|v| v as u8);
    let pl = it.ctl as usize;
    let each_existing = g.o(o, K::EachExistingCounter_) == Some(1);
    let optional = g.o(o, K::Optional_) == Some(1);
    let remember = g.o(o, K::RememberRemovedCards_) == Some(1);

    let objs = g.objs(it, o, D::SelfCard);
    for idx in 0..objs.n {
        let r = objs.v[idx];
        if r.player().is_some() || !g.cur(r) || g.s.zone[r.e as usize] == zn::NONE {
            continue;
        }

        if optional && !g.yes(Qk::Yes, pl, it)? {
            continue;
        }

        if has_counters(g, r) {
            if each_existing {
                let list = existing_counters(g, r);
                for j in 0..list.n {
                    let k = list.v[j].u() as u8;
                    one_counter(g, it, o, r, Some(k), amount, pl, remember)?;
                }
            } else {
                one_counter(g, it, o, r, ctype, amount, pl, remember)?;
            }
        } else if !each_existing {
            if let Some(k) = ctype {
                g.ctr_add(r, k, amount, it)?;
            }
        }
    }
    Ok(())
}
