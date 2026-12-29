use crate::{ir::*, state::*};

// @count YourTurns your_turns none
pub fn your_turns(g: &G, it: &It, _a: u16) -> i32 {
    let p = (it.ctl & 1) as usize;
    let t = g.s.turn as i32;
    if p == g.s.ap as usize { (t + 1) / 2 } else { t / 2 }
}

// @count Chroma chroma color
pub fn chroma(g: &G, it: &It, a: u16) -> i32 {
    let p = (it.ctl & 1) as usize;
    let mask = if a == 0 { 31u8 } else { (a as u8) & 31 };
    let mut n = 0i32;
    let mut add = |r: Ref| {
        let f = g.fc(r);
        let m = &g.m.manas[f.cost as usize];
        let mut k = 0i32;
        for c in 0..5 {
            if (mask >> c) & 1 != 0 {
                k += m.c[c] as i32;
            }
        }
        for &h in &m.hy {
            if h & mask != 0 {
                k += 1;
            }
        }
        n += k;
    };
    for i in bits(g.s.ctl[p] & g.live()) {
        add(g.sref(i));
    }
    for e in g.list(zn::GY, p) {
        add(g.now(*e));
    }
    n
}

// @count MostCardName most_card_name sel
pub fn most_card_name(g: &G, it: &It, a: u16) -> i32 {
    let set = g.select(a, g.live(), it);
    let mut max = 0i32;
    let mut x = set;
    while x != 0 {
        let i = x.trailing_zeros() as usize;
        x &= x - 1;
        let name = g.fc(g.sref(i)).name;
        let mut c = 0i32;
        let mut y = set;
        while y != 0 {
            let j = y.trailing_zeros() as usize;
            y &= y - 1;
            if g.fc(g.sref(j)).name == name {
                c += 1;
            }
        }
        if c > max {
            max = c;
        }
    }
    max
}

// @count MostProminentCreatureType most_prominent_creature_type sel
pub fn most_prominent_creature_type(g: &G, it: &It, a: u16) -> i32 {
    let set = g.select(a, g.live(), it);
    let mut max = 0i32;
    for sub in 1u16..512 {
        let si = sub as usize;
        if ((g.m.cresub[si / 64] >> (si % 64)) & 1) == 0 {
            continue;
        }
        let mut c = 0i32;
        let mut x = set;
        while x != 0 {
            let i = x.trailing_zeros() as usize;
            x &= x - 1;
            if g.has_sub(g.sref(i), sub) {
                c += 1;
            }
        }
        if c > max {
            max = c;
        }
    }
    max
}

// @count TotalOppPoisonCounters total_opp_poison_counters none
pub fn total_opp_poison_counters(g: &G, it: &It, _a: u16) -> i32 {
    let p = (it.ctl as usize) & 1;
    g.s.poison[p ^ 1] as i32
}

// @count ValidSelf valid_self sel
pub fn valid_self(g: &G, it: &It, a: u16) -> i32 {
    if it.src.some() && g.is(a, it.src, it) { 1 } else { 0 }
}

// @count ChosenSize chosen_size none
pub fn chosen_size(g: &G, it: &It, _a: u16) -> i32 {
    let mut n = 0i32;
    for r in &g.s.rels[..g.s.nrel as usize] {
        if r.k == rel::CHC && r.h == it.src {
            n += 1;
        }
    }
    n
}

// @count DifferentCounterKinds different_counter_kinds sel
pub fn different_counter_kinds(g: &G, it: &It, a: u16) -> i32 {
    let set = g.select(a, g.live(), it);
    let mut kinds = [0u8; NCTR + 2];
    let mut nk = 0usize;
    let mut add = |k: u8| {
        if k == 0 {
            return;
        }
        for i in 0..nk {
            if kinds[i] == k {
                return;
            }
        }
        if nk < kinds.len() {
            kinds[nk] = k;
            nk += 1;
        }
    };
    let mut x = set;
    while x != 0 {
        let i = x.trailing_zeros() as usize;
        x &= x - 1;
        let np = g.s.p1[i];
        if np > 0 {
            add(ck::P1);
        } else if np < 0 {
            add(ck::M1);
        }
        let r = g.sref(i);
        for c in &g.s.ctrs[..g.s.nctr as usize] {
            if c.r == r && c.n > 0 {
                add(c.k);
            }
        }
    }
    nk as i32
}
