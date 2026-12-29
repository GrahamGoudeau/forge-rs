// @fx Proliferate proliferate: Amount
use crate::{ir::*, state::*};

const MAX_KINDS: usize = 32;

fn add_kind(out: &mut [u8; MAX_KINDS], n: &mut usize, k: u8) {
    let mut i = 0;
    while i < *n {
        if out[i] == k {
            return;
        }
        i += 1;
    }
    if *n < MAX_KINDS {
        out[*n] = k;
        *n += 1;
    }
}

fn has_counters(g: &G, r: Ref) -> bool {
    if g.ctrn(r, ck::P1) > 0
        || g.ctrn(r, ck::M1) > 0
        || g.ctrn(r, ck::POISON) > 0
        || g.ctrn(r, ck::ENERGY) > 0
    {
        return true;
    }
    let total = g.s.nctr as usize;
    let mut i = 0;
    while i < total {
        let c = g.s.ctrs[i];
        if c.r == r && c.n > 0 {
            return true;
        }
        i += 1;
    }
    false
}

fn counter_kinds(g: &G, r: Ref, out: &mut [u8; MAX_KINDS]) -> usize {
    let mut n = 0;
    if r.player().is_some() {
        if g.ctrn(r, ck::POISON) > 0 {
            add_kind(out, &mut n, ck::POISON);
        }
        if g.ctrn(r, ck::ENERGY) > 0 {
            add_kind(out, &mut n, ck::ENERGY);
        }
    } else {
        if g.ctrn(r, ck::P1) > 0 {
            add_kind(out, &mut n, ck::P1);
        }
        if g.ctrn(r, ck::M1) > 0 {
            add_kind(out, &mut n, ck::M1);
        }
    }
    let total = g.s.nctr as usize;
    let mut i = 0;
    while i < total {
        let c = g.s.ctrs[i];
        if c.r == r && c.n > 0 {
            add_kind(out, &mut n, c.k);
        }
        i += 1;
    }
    n
}

pub fn proliferate(g: &mut G, it: &mut It, o: Ix) -> R {
    let num = g.n(o, K::Amount_, it, 1);
    let who = it.ctl as usize;
    let mut round = 0;

    while round < num {
        let mut list = List::new();

        let mut p = 0;
        while p < 2 {
            let r = pl(p);
            if has_counters(g, r) {
                list.push(r);
            }
            p += 1;
        }

        let live = g.live();
        let mut i = 0;
        while i < NS {
            if live >> i & 1 != 0 {
                let r = g.sref(i);
                if has_counters(g, r) {
                    list.push(r);
                }
            }
            i += 1;
        }

        let chosen = g.some_of(Qk::Target, who, it, &list, 0, list.n)?;
        let mut j = 0;
        while j < chosen.n {
            let r = chosen.v[j];
            let mut kinds = [0u8; MAX_KINDS];
            let nk = counter_kinds(g, r, &mut kinds);
            let mut k = 0;
            while k < nk {
                g.ctr_add(r, kinds[k], 1, it)?;
                k += 1;
            }
            j += 1;
        }

        round += 1;
    }

    Ok(())
}
