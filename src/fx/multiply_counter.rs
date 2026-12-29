// @fx MultiplyCounter multiply_counter: CounterType Defined Multiplier ConditionCheckSVar ConditionSVarCompare ConditionPresent ConditionDefined
// @key Multiplier num
use crate::{ir::*, state::*};

const NSNAP: usize = NCTR + 4;

#[derive(Clone, Copy)]
struct CounterSnap {
    n: usize,
    kind: [u8; NSNAP],
    count: [i32; NSNAP],
}

impl CounterSnap {
    fn new() -> CounterSnap {
        CounterSnap { n: 0, kind: [0; NSNAP], count: [0; NSNAP] }
    }

    fn add(&mut self, k: u8, n: i32) {
        if n > 0 && self.n < NSNAP {
            self.kind[self.n] = k;
            self.count[self.n] = n;
            self.n += 1;
        }
    }
}

/// The battlefield slot of the current object, including while phased out.
fn bf_slot(g: &G, r: Ref) -> usize {
    if r.player().is_some() {
        return NOS;
    }
    let i = g.lki(r);
    if i != NOS && g.cur(r) && g.s.zone[r.e as usize] == zn::BF {
        i
    } else {
        NOS
    }
}

/// The number of counters of one kind, including the special storage of this engine.
fn count_of(g: &G, r: Ref, k: u8) -> i32 {
    if let Some(p) = r.player() {
        if k == ck::POISON {
            return g.s.poison[p] as i32;
        }
        if k == ck::ENERGY {
            return g.s.energy[p] as i32;
        }
    } else {
        let i = bf_slot(g, r);
        if i != NOS {
            if k == ck::P1 {
                return (g.s.p1[i] as i32).max(0);
            }
            if k == ck::M1 {
                return (-(g.s.p1[i] as i32)).max(0);
            }
        }
    }

    let mut n = 0i32;
    let len = g.s.nctr as usize;
    for j in 0..len {
        let c = g.s.ctrs[j];
        if c.r == r && c.k == k {
            n += c.n as i32;
        }
    }
    n
}

/// A snapshot of every kind of counter currently on one object or player.
fn snapshot(g: &G, r: Ref) -> CounterSnap {
    let mut out = CounterSnap::new();
    let player = r.player().is_some();
    let slot = bf_slot(g, r);

    if let Some(p) = r.player() {
        out.add(ck::POISON, g.s.poison[p] as i32);
        out.add(ck::ENERGY, g.s.energy[p] as i32);
    } else if slot != NOS {
        let n = g.s.p1[slot] as i32;
        if n > 0 {
            out.add(ck::P1, n);
        } else if n < 0 {
            out.add(ck::M1, -n);
        }
    }

    let len = g.s.nctr as usize;
    for j in 0..len {
        let c = g.s.ctrs[j];
        if c.r != r || c.n == 0 {
            continue;
        }
        if !player {
            if slot != NOS && (c.k == ck::P1 || c.k == ck::M1) {
                continue;
            }
        } else if c.k == ck::POISON || c.k == ck::ENERGY {
            continue;
        }
        out.add(c.k, c.n as i32);
    }
    out
}

/// Remove counters of one kind. +1/+1 and -1/-1 counters outside the battlefield
/// live in the generic counter list rather than in the battlefield slot.
fn remove_kind(g: &mut G, r: Ref, k: u8, n: i32) {
    if n <= 0 {
        return;
    }
    if r.player().is_some()
        || (k != ck::P1 && k != ck::M1)
        || bf_slot(g, r) != NOS
    {
        let _ = g.ctr_sub(r, k, n);
        return;
    }

    let len = g.s.nctr as usize;
    let mut left = n;
    for j in 0..len {
        let c = g.s.ctrs[j];
        if c.r == r && c.k == k && c.n > 0 {
            let take = (c.n as i32).min(left);
            g.s.ctrs[j].n -= take as u8;
            left -= take;
            if left == 0 {
                break;
            }
        }
    }
    if left == n {
        return;
    }
    let mut m = 0;
    for j in 0..len {
        let c = g.s.ctrs[j];
        if c.n != 0 {
            g.s.ctrs[m] = c;
            m += 1;
        }
    }
    if m != len {
        g.s.nctr = m as u8;
    }
    g.dirt();
}

fn multiply_kind(g: &mut G, r: Ref, k: u8, have: i32, factor: i32, it: &It) -> R {
    if have <= 0 {
        return Ok(());
    }

    let delta = (have as i64) * (factor as i64);
    if delta > 0 {
        g.ctr_add(r, k, delta.min(i32::MAX as i64) as i32, it)?;
    } else if delta < 0 {
        let remove = (-delta).min(i32::MAX as i64) as i32;
        remove_kind(g, r, k, remove);
    }
    Ok(())
}

pub fn multiply_counter(g: &mut G, it: &mut It, o: Ix) -> R {
    let multiplier = g.o(o, K::Multiplier_).map_or(2, |v| v as i16 as i32);
    let factor = multiplier - 1;
    let specific = match g.o(o, K::CounterType_) {
        Some(v) if v != 0 && v <= u8::MAX as u16 => Some(v as u8),
        _ => None,
    };

    let entities = g.objs(it, o, D::SelfCard);
    for j in 0..entities.n {
        let r = entities.v[j];

        // Forge uses the current state of a card and skips it only when it is
        // no longer the same object (same game timestamp).
        if r.player().is_none() && !g.cur(r) {
            continue;
        }

        if let Some(k) = specific {
            let have = count_of(g, r, k);
            multiply_kind(g, r, k, have, factor, it)?;
        } else {
            let snap = snapshot(g, r);
            for q in 0..snap.n {
                multiply_kind(g, r, snap.kind[q], snap.count[q], factor, it)?;
            }
        }
    }
    Ok(())
}
