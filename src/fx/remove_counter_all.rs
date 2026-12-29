// @fx RemoveCounterAll remove_counter_all: ValidCards CounterType AllCounters CounterNum ValidZone AllCounterTypes
// @key AllCounters bool
// @key AllCounterTypes bool
use crate::{ir::*, state::*};

pub fn remove_counter_all(g: &mut G, it: &mut It, o: Ix) -> R {
    let valid = g.o(o, K::ValidCards_).unwrap_or(0);
    let zone = g.o(o, K::ValidZone_).map_or(zn::BF, |z| z as u8);
    let mut cards = g.find(1u8 << zone, valid, it);

    // Forge filters to the first targeted player's objects when this ability targets.
    if g.m.ops[o as usize].tgt != 0 {
        let mut targeted_player = None;
        for k in 0..it.nt as usize {
            if it.td[k] == it.d {
                if let Some(p) = it.t[k].player() {
                    targeted_player = Some(p);
                    break;
                }
            }
        }
        if let Some(p) = targeted_player {
            let mut n = 0;
            for i in 0..cards.n {
                let r = cards.v[i];
                if g.ctl(r) == p {
                    cards.v[n] = r;
                    n += 1;
                }
            }
            cards.n = n;
        } else {
            cards.n = 0;
        }
    }

    let all_counter_types = g.o(o, K::AllCounterTypes_) == Some(1);
    let all_counters = g.o(o, K::AllCounters_) == Some(1);
    let ctr = g.o(o, K::CounterType_).map_or(0, |c| c as u8);
    let mut amount = g.n(o, K::CounterNum_, it, 0);

    for i in 0..cards.n {
        let r = cards.v[i];

        if all_counter_types {
            // +1/+1 and -1/-1 are stored as one net value on the battlefield.
            let plus = g.ctrn(r, ck::P1);
            if plus > 0 {
                g.ctr_sub(r, ck::P1, plus);
            }
            let minus = g.ctrn(r, ck::M1);
            if minus > 0 {
                g.ctr_sub(r, ck::M1, minus);
            }

            // Every other kind is in the counter list.
            let nctr = g.s.nctr as usize;
            for j in 0..nctr {
                let c = g.s.ctrs[j];
                if c.r == r && c.n > 0 && c.k != ck::P1 && c.k != ck::M1 {
                    g.ctr_sub(r, c.k, c.n as i32);
                }
            }
            continue;
        }

        if all_counters {
            amount = g.ctrn(r, ctr);
        }

        if amount > 0 {
            g.ctr_sub(r, ctr, amount);
        }
    }

    Ok(())
}
