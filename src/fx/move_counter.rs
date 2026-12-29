// @fx MoveCounter move_counter: CounterType CounterNum Source Defined ValidSource ValidDefined RememberAmount
// @key Source def
// @key ValidDefined sel
use crate::{ir::*, state::*};

const MAX_ACC: usize = NCTR + 4;

#[derive(Clone, Copy)]
struct Acc {
    n: usize,
    k: [u8; MAX_ACC],
    v: [i32; MAX_ACC],
}

impl Acc {
    fn new() -> Acc {
        Acc { n: 0, k: [0; MAX_ACC], v: [0; MAX_ACC] }
    }

    fn add(&mut self, k: u8, n: i32) {
        if n <= 0 {
            return;
        }
        for i in 0..self.n {
            if self.k[i] == k {
                self.v[i] += n;
                return;
            }
        }
        if self.n < MAX_ACC {
            self.k[self.n] = k;
            self.v[self.n] = n;
            self.n += 1;
        }
    }
}

#[derive(Clone, Copy)]
struct Kinds {
    n: usize,
    k: [u8; MAX_ACC],
}

impl Kinds {
    fn new() -> Kinds {
        Kinds { n: 0, k: [0; MAX_ACC] }
    }

    fn push(&mut self, k: u8) {
        if self.n >= MAX_ACC || self.k[..self.n].contains(&k) {
            return;
        }
        self.k[self.n] = k;
        self.n += 1;
    }
}

fn targets(it: &It) -> List {
    let mut l = List::new();
    for i in 0..it.nt as usize {
        if it.td[i] == it.d && it.t[i].some() {
            l.push(it.t[i]);
        }
    }
    l
}

/// Forge's getDefinedCardsOrTargeted(sa) / getDefinedCardsOrTargeted(sa, "Source").
fn defined_or_targeted(g: &G, it: &It, o: Ix, use_source: bool) -> List {
    if use_source {
        if let Some(d) = g.o(o, K::Source_) {
            return g.defined(d, it);
        }
    } else if let Some(d) = g.o(o, K::Defined_) {
        return g.defined(d, it);
    }
    if g.m.ops[o as usize].tgt != 0 {
        return targets(it);
    }
    List::one(it.src)
}

/// 0: ordinary amount, 1: CounterNum$ Any, 2: CounterNum$ All.
fn num_mode(g: &G, o: Ix) -> u8 {
    let Some(a) = g.o(o, K::CounterNum_) else {
        return 0;
    };
    match g.m.amts[a as usize] {
        A::All => 2,
        A::K(-1) => 1,
        A::Ext(_, v) if v == W::Any => 1,
        _ => 0,
    }
}

fn kinds(g: &G, r: Ref) -> Kinds {
    let mut ks = Kinds::new();
    if g.ctrn(r, ck::P1) > 0 {
        ks.push(ck::P1);
    }
    if g.ctrn(r, ck::M1) > 0 {
        ks.push(ck::M1);
    }
    if let Some(p) = r.player() {
        if g.s.poison[p] > 0 {
            ks.push(ck::POISON);
        }
        if g.s.energy[p] > 0 {
            ks.push(ck::ENERGY);
        }
    }
    for c in &g.s.ctrs[..g.s.nctr as usize] {
        if c.r == r && c.n > 0 {
            ks.push(c.k);
        }
    }
    ks
}

fn has_counters(g: &G, r: Ref) -> bool {
    kinds(g, r).n > 0
}

fn with_kind(g: &G, src: &List, k: u8) -> List {
    let mut out = List::new();
    for i in 0..src.n {
        let r = src.v[i];
        if g.ctrn(r, k) > 0 {
            out.push(r);
        }
    }
    out
}

fn with_counters(g: &G, src: &List) -> List {
    let mut out = List::new();
    for i in 0..src.n {
        let r = src.v[i];
        if has_counters(g, r) {
            out.push(r);
        }
    }
    out
}

fn ask_number(g: &mut G, who: usize, it: &It, lo: i32, hi: i32) -> R<i32> {
    if hi <= lo {
        return Ok(lo);
    }
    let span = hi - lo + 1;
    if span <= 64 {
        return g.num(Qk::Number, who, it, lo, hi);
    }
    let mut opts = [0u16; 256];
    let n = span.min(256) as usize;
    for i in 0..n {
        opts[i] = (lo + i as i32) as u16;
    }
    let pick = g.pick(Qk::Number, who, it, &opts[..n])?;
    Ok(lo + pick as i32)
}

/// Forge's removeCounter.
fn remove_counter(
    g: &mut G,
    it: &It,
    o: Ix,
    src: Ref,
    dest: Ref,
    k: u8,
    acc: &mut Acc,
) -> R<i32> {
    // Rule 121.5: if the source and destination are the same object, nothing happens.
    if src.e == dest.e {
        return Ok(0);
    }

    let cmax = g.ctrn(src, k);
    if cmax <= 0 {
        return Ok(0);
    }

    let mode = num_mode(g, o);
    let cnum = if mode == 2 {
        cmax
    } else if mode == 1 {
        ask_number(g, it.ctl as usize, it, 0, cmax)?
    } else {
        let amount = g.n(o, K::CounterNum_, it, 1);
        if amount <= 0 {
            0
        } else {
            cmax.min(amount)
        }
    };

    if cnum <= 0 {
        return Ok(0);
    }

    let removed = g.ctr_sub(src, k, cnum);
    if removed > 0 {
        acc.add(k, removed);
    }
    Ok(removed)
}

fn add_accumulated(g: &mut G, it: &It, dest: Ref, acc: &Acc) -> R {
    for i in 0..acc.n {
        if acc.v[i] > 0 {
            g.ctr_add(dest, acc.k[i], acc.v[i], it)?;
        }
    }
    Ok(())
}

fn remember_amount(g: &mut G, it: &It, o: Ix, total: i32) -> R {
    if g.o(o, K::RememberAmount_) != Some(1) {
        return Ok(());
    }
    let n = total.max(0).min(i16::MAX as i32) as u16;
    g.rel_set(rel::REMN, it.src, Ref::of(n))?;
    Ok(())
}

pub fn move_counter(g: &mut G, it: &mut It, o: Ix) -> R {
    let Some(counter_type) = g.o(o, K::CounterType_) else {
        return Ok(());
    };
    let ct_all = counter_type == W::All;
    let ct_any = counter_type == W::Any;
    let ct_each_not_on = counter_type == W::EachNotOn;
    let concrete = !ct_all && !ct_any && !ct_each_not_on;
    let k = counter_type as u8;
    let activator = it.ctl as usize;

    // Multiple sources, one defined/targeted destination.
    if let Some(valid_source) = g.o(o, K::ValidSource_) {
        // This branch needs either a given counter type or CounterType$ All.
        if ct_any || ct_each_not_on {
            return Ok(());
        }
        let mut srcs = g.find(1u8 << zn::BF, valid_source, it);
        let dests = defined_or_targeted(g, it, o, false);
        if dests.n == 0 {
            return Ok(());
        }
        let dest = dests.v[0];
        if !g.cur(dest) {
            return Ok(());
        }

        let mode = num_mode(g, o);
        if ct_all {
            if mode == 1 {
                srcs = with_counters(g, &srcs);
                srcs = g.some_of(Qk::Card, activator, it, &srcs, 0, srcs.n)?;
            }
        } else {
            srcs = with_kind(g, &srcs, k);
            if mode == 1 {
                srcs = g.some_of(Qk::Card, activator, it, &srcs, 0, srcs.n)?;
            }
        }

        let mut acc = Acc::new();
        let mut total = 0;
        for i in 0..srcs.n {
            let src = srcs.v[i];
            if ct_all {
                let ks = kinds(g, src);
                for j in 0..ks.n {
                    total += remove_counter(g, it, o, src, dest, ks.k[j], &mut acc)?;
                }
            } else {
                total += remove_counter(g, it, o, src, dest, k, &mut acc)?;
            }
        }
        add_accumulated(g, it, dest, &acc)?;
        remember_amount(g, it, o, total)?;
        return Ok(());
    }

    // One source, many valid defined destinations.
    if let Some(valid_defined) = g.o(o, K::ValidDefined_) {
        // This branch needs a given counter type.
        if !concrete {
            return Ok(());
        }
        let srcs = defined_or_targeted(g, it, o, true);
        if srcs.n == 0 {
            return Ok(());
        }
        let source = srcs.v[0];
        if g.ctrn(source, k) <= 0 {
            return Ok(());
        }

        let mut dests = g.find(1u8 << zn::BF, valid_defined, it);
        if num_mode(g, o) == 1 {
            dests = g.some_of(Qk::Card, activator, it, &dests, 0, dests.n)?;
        }
        let mut total = 0;

        for i in 0..dests.n {
            let dest = dests.v[i];
            // Rule 121.5: if the first and second objects are the same object, nothing happens.
            if source.e == dest.e {
                continue;
            }
            if !g.cur(dest) {
                continue;
            }

            let have = g.ctrn(source, k);
            if have <= 0 {
                continue;
            }

            let cnum = ask_number(g, activator, it, 0, have)?;
            if cnum > 0 {
                let removed = g.ctr_sub(source, k, cnum);
                if removed > 0 {
                    g.ctr_add(dest, k, removed, it)?;
                    total += removed;
                }
            }
        }

        remember_amount(g, it, o, total)?;
        return Ok(());
    }

    // Normal path: one source, one or more destinations.
    let mut dests = defined_or_targeted(g, it, o, false);
    let source: Ref;

    let target_slot = g.m.ops[o as usize].tgt;
    let targets_two = target_slot != 0
        && g.amt(g.m.tgts[target_slot as usize].min, it) == 2;

    if targets_two {
        if dests.n < 2 {
            return Ok(());
        }
        source = dests.v[0];
        for i in 1..dests.n {
            dests.v[i - 1] = dests.v[i];
        }
        dests.n -= 1;
    } else {
        let srcs = defined_or_targeted(g, it, o, true);
        if srcs.n == 0 {
            return Ok(());
        }
        source = srcs.v[0];
    }

    if !has_counters(g, source) {
        return Ok(());
    }

    let mode = num_mode(g, o);
    let mut total = 0;
    for i in 0..dests.n {
        let dest = dests.v[i];
        if source.e == dest.e {
            continue;
        }
        if !g.cur(dest) {
            continue;
        }

        let mut acc = Acc::new();
        if ct_all {
            let ks = kinds(g, source);
            for j in 0..ks.n {
                total += remove_counter(g, it, o, source, dest, ks.k[j], &mut acc)?;
            }
        } else if ct_each_not_on {
            let ks = kinds(g, source);
            for j in 0..ks.n {
                if g.ctrn(dest, ks.k[j]) > 0 {
                    continue;
                }
                total += remove_counter(g, it, o, source, dest, ks.k[j], &mut acc)?;
            }
        } else if ct_any {
            let ks = kinds(g, source);
            let mut choices = [0u16; MAX_ACC];
            let mut nc = 0;
            for j in 0..ks.n {
                if g.ctrn(source, ks.k[j]) > 0 {
                    choices[nc] = ks.k[j] as u16;
                    nc += 1;
                }
            }
            if nc == 0 {
                return Ok(());
            }
            loop {
                let chosen = g.pick(Qk::Counter, activator, it, &choices[..nc])?;
                let kind = choices[chosen] as u8;
                total += remove_counter(g, it, o, source, dest, kind, &mut acc)?;
                if mode != 1 {
                    break;
                }
                for x in chosen..nc - 1 {
                    choices[x] = choices[x + 1];
                }
                nc -= 1;
                if nc == 0 {
                    break;
                }
            }
        } else {
            total += remove_counter(g, it, o, source, dest, k, &mut acc)?;
        }
        add_accumulated(g, it, dest, &acc)?;
    }

    remember_amount(g, it, o, total)?;
    Ok(())
}
