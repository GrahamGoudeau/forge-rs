// @fx RemoveCounter remove_counter: CounterType CounterNum Defined Optional UpTo CounterNumShared RememberAmount
// @key CounterNum amt
// @key Optional bool
// @key UpTo bool
// @key CounterNumShared bool
// @key RememberAmount bool
use crate::{ir::*, state::*};

const MAXC: usize = 32;

#[derive(Clone, Copy)]
struct CtList {
    n: usize,
    k: [u8; MAXC],
    c: [i32; MAXC],
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    One,
    All,
    Any,
}

fn gather(g: &G, r: Ref) -> CtList {
    let mut out = CtList { n: 0, k: [0; MAXC], c: [0; MAXC] };
    if r.e == 0 {
        return out;
    }

    macro_rules! add {
        ($k:expr, $c:expr) => {{
            let kk = $k;
            let cc = $c;
            if cc > 0 && out.n < MAXC {
                let mut found = false;
                for z in 0..out.n {
                    if out.k[z] == kk {
                        out.c[z] += cc;
                        found = true;
                        break;
                    }
                }
                if !found {
                    out.k[out.n] = kk;
                    out.c[out.n] = cc;
                    out.n += 1;
                }
            }
        }};
    }

    if let Some(p) = r.player() {
        add!(ck::POISON, g.s.poison[p] as i32);
        add!(ck::ENERGY, g.s.energy[p] as i32);
    } else {
        let i = g.lki(r);
        if i != NOS {
            let v = g.s.p1[i] as i32;
            if v > 0 {
                add!(ck::P1, v);
            } else if v < 0 {
                add!(ck::M1, -v);
            }
        }
    }

    for j in 0..g.s.nctr as usize {
        let c = g.s.ctrs[j];
        if c.r == r && c.n > 0 {
            // +1/+1 and -1/-1 on permanents live in the slot's net value.
            if c.k == ck::P1 || c.k == ck::M1 {
                continue;
            }
            add!(c.k, c.n as i32);
        }
    }

    out
}

fn remove_all_counters(g: &mut G, r: Ref) -> i32 {
    let set = gather(g, r);
    let mut removed = 0;
    for i in 0..set.n {
        let k = set.k[i];
        let n = set.c[i];
        if n > 0 {
            removed += g.ctr_sub(r, k, n);
        }
    }
    removed
}

fn remove_any_type(g: &mut G, it: &It, r: Ref, cnt_to_remove: i32, up_to: bool) -> R<i32> {
    let mut set = gather(g, r);
    let mut left = cnt_to_remove;
    let mut removed = 0;
    let who = it.ctl as usize;

    while left > 0 && set.n > 0 {
        let mut opts = [0u16; MAXC];
        for i in 0..set.n {
            opts[i] = set.k[i] as u16;
        }
        let idx = g.pick(Qk::Counter, who, it, &opts[..set.n])?;
        let chosen_type = set.k[idx];
        let have = set.c[idx];
        let max = left.min(have);

        // The chosen type is taken out of the candidate multiset so it cannot be chosen again.
        for j in (idx + 1)..set.n {
            set.k[j - 1] = set.k[j];
            set.c[j - 1] = set.c[j];
        }
        set.n -= 1;

        let mut remaining = 0;
        for j in 0..set.n {
            remaining += set.c[j];
        }

        let min = if up_to { 0 } else { (max - remaining).max(1) };
        let amount = g.num(Qk::Number, who, it, min, max)?;
        if amount > 0 {
            let actual = g.ctr_sub(r, chosen_type, amount);
            removed += actual;
            left -= amount;
        } else if up_to {
            break;
        }
    }

    Ok(removed)
}

pub fn remove_counter(g: &mut G, it: &mut It, o: Ix) -> R {
    let Some(ct_raw) = g.o(o, K::CounterType_) else {
        return Ok(());
    };
    let ct = ct_raw as u8;

    // Compiler sentinels for the special counter types All and Any.
    let mode = if ct == 255 {
        Mode::All
    } else if ct == 254 {
        Mode::Any
    } else {
        Mode::One
    };

    let num_opt = g.o(o, K::CounterNum_);
    let num_all = num_opt.map_or(false, |a| matches!(g.m.amts[a as usize], A::All));
    let cnt_to_remove = if num_all { 0 } else { g.n(o, K::CounterNum_, it, 1) };

    let src_cards = g.objs(it, o, D::SelfCard);
    let src_players = g.objs(it, o, D::You);
    let activator = it.ctl as usize;

    if g.o(o, K::Optional_) == Some(1) && !g.yes(Qk::Yes, activator, it)? {
        return Ok(());
    }

    let remember_amount = g.o(o, K::RememberAmount_) == Some(1);
    let shared = g.o(o, K::CounterNumShared_) == Some(1);
    let up_to = g.o(o, K::UpTo_) == Some(1);

    let mut total_removed = 0;

    // Players first, as in Forge.
    for idx in 0..src_players.n {
        let r = src_players.v[idx];
        if r.player().is_none() {
            continue;
        }

        match mode {
            Mode::All => {
                total_removed += remove_all_counters(g, r);
            }
            Mode::Any => {
                let (n, any_up_to) = if num_all {
                    (i32::MAX, true)
                } else {
                    (cnt_to_remove, up_to)
                };
                total_removed += remove_any_type(g, it, r, n, any_up_to)?;
            }
            Mode::One => {
                let n = if num_all { g.ctrn(r, ct) } else { cnt_to_remove };
                if n > 0 {
                    total_removed += g.ctr_sub(r, ct, n);
                }
            }
        }
    }

    // Then cards.
    for idx in 0..src_cards.n {
        let r = src_cards.v[idx];
        if r.player().is_some() || !r.some() || !g.cur(r) {
            continue;
        }

        let zone = g.s.zone[r.e as usize];

        match mode {
            Mode::All => {
                total_removed += remove_all_counters(g, r);
            }
            Mode::Any => {
                let (n, any_up_to) = if num_all {
                    (i32::MAX, true)
                } else {
                    (cnt_to_remove, up_to)
                };
                total_removed += remove_any_type(g, it, r, n, any_up_to)?;
            }
            Mode::One => {
                let mut base = cnt_to_remove;
                if !num_all && shared {
                    base -= total_removed;
                    if base < 1 {
                        break;
                    }
                }

                let have = g.ctrn(r, ct);
                if have <= 0 {
                    continue;
                }

                let mut remove_from_card = if num_all { have } else { base.min(have) };

                if (zone == zn::BF || zone == zn::EXILE) && up_to {
                    remove_from_card = g.num(Qk::Number, activator, it, 0, remove_from_card.max(0))?;
                }

                if remove_from_card > 0 {
                    total_removed += g.ctr_sub(r, ct, remove_from_card);
                }
            }
        }
    }

    if total_removed > 0 && remember_amount {
        g.rel_add(rel::REMN, it.src, Ref::of(total_removed.min(65535) as u16))?;
    }

    Ok(())
}
