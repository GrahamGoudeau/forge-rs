// @fx NameCard name_card: Defined ValidCards AtRandom ChooseFromDefinedCards ExcludeChosen
// @key ChooseFromDefinedCards def
// @key ExcludeChosen bool
use crate::{ir::*, state::*};

pub fn name_card(g: &mut G, it: &mut It, o: Ix) -> R {
    let valid = g.o(o, K::ValidCards_);
    let random_choice = g.o(o, K::AtRandom_) == Some(1);
    let from_defined = g.o(o, K::ChooseFromDefinedCards_);
    let exclude_chosen = g.o(o, K::ExcludeChosen_) == Some(1);
    let players = g.objs(it, o, D::You);

    for k in 0..players.n {
        let Some(p) = players.v[k].player() else {
            continue;
        };
        if g.s.over != 0 || (g.s.lost >> p) & 1 != 0 {
            continue;
        }

        let mut opts = [0u16; N_FACE];
        let mut n = 0usize;

        if let Some(d) = from_defined {
            let cards = g.defined(d, it);
            for j in 0..cards.n {
                let r = cards.v[j];
                if r.player().is_some() {
                    continue;
                }
                if let Some(sel) = valid {
                    if !g.is(sel, r, it) {
                        continue;
                    }
                }
                let f = g.fc(r);
                add_name(&mut opts, &mut n, f.name);
                // Forge also offers the other half of split cards.
                if f.flags & ff::SPLIT != 0 && f.other != 0 {
                    let other = g.m.faces[f.other as usize].name;
                    add_name(&mut opts, &mut n, other);
                }
            }
            sort_names(&mut opts[..n]);
        } else {
            for fi in 1..N_FACE {
                let f = &g.m.faces[fi];
                if f.name == 0 || f.flags & ff::TOKEN != 0 {
                    continue;
                }
                if let Some(sel) = valid {
                    if !face_ok(g, sel, f, it) {
                        continue;
                    }
                    if exclude_chosen && named_on_host(g, it.src, f.name) {
                        continue;
                    }
                }
                add_name(&mut opts, &mut n, f.name);
            }
        }

        let chosen = if n == 0 {
            0
        } else if from_defined.is_some() || !random_choice {
            let i = g.pick(Qk::Name, p, it, &opts[..n])?;
            opts[i]
        } else {
            opts[g.rnd(n)]
        };

        if chosen != 0 {
            g.rel_add(rel::NAME, it.src, Ref::of(chosen))?;
        }
        if !random_choice {
            g.rel_set(rel::NAME, pl(p), Ref::of(chosen))?;
        }
    }
    Ok(())
}

fn add_name(opts: &mut [u16; N_FACE], n: &mut usize, name: u16) {
    if name == 0 {
        return;
    }
    for i in 0..*n {
        if opts[i] == name {
            return;
        }
    }
    if *n < N_FACE {
        opts[*n] = name;
        *n += 1;
    }
}

fn sort_names(a: &mut [u16]) {
    for i in 1..a.len() {
        let x = a[i];
        let mut j = i;
        while j > 0 && a[j - 1] > x {
            a[j] = a[j - 1];
            j -= 1;
        }
        a[j] = x;
    }
}

fn named_on_host(g: &G, host: Ref, name: u16) -> bool {
    for r in &g.s.rels[..g.s.nrel as usize] {
        if r.k == rel::NAME && r.h == host && r.v.u() == name {
            return true;
        }
    }
    false
}

fn face_has_sub(g: &G, f: &Face, sub: u16) -> bool {
    let at = f.subs.at as usize;
    let to = at + f.subs.n as usize;
    if g.m.lists[at..to].contains(&sub) {
        return true;
    }
    if f.kw & kw::CHANGELING != 0 {
        let i = sub as usize;
        if i / 64 < g.m.cresub.len() && (g.m.cresub[i / 64] >> (i % 64)) & 1 != 0 {
            return true;
        }
    }
    false
}

fn face_ok(g: &G, sel: Ix, f: &Face, it: &It) -> bool {
    let m = g.m;
    let mut i = sel as usize;
    let mut ok = true;
    let mut not = false;
    loop {
        let t = m.sels[i];
        i += 1;
        match t {
            S::End => return ok,
            S::Or => {
                if ok {
                    return true;
                }
                ok = true;
                not = false;
            }
            S::Not => {
                not = !not;
            }
            _ => {
                if ok && face_test(g, t, f, it) == not {
                    ok = false;
                }
                not = false;
            }
        }
    }
}

fn face_test(g: &G, t: S, f: &Face, it: &It) -> bool {
    match t {
        S::Never => false,
        S::IsCard => true,
        S::Types(ts) => f.types & ts != 0,
        S::AllTypes(ts) => f.types & ts == ts,
        S::Color(mask) => {
            let c = if f.kw & kw::DEVOID != 0 { 0 } else { f.color };
            c & mask != 0
        }
        S::Colors(cmp, n) => {
            let c = if f.kw & kw::DEVOID != 0 { 0 } else { f.color };
            cmp.t(c.count_ones() as i32, n as i32)
        }
        S::Sub(x) | S::CSub(x) => face_has_sub(g, f, x),
        S::Kw(k) => k < 64 && ((f.kw >> k) & 1) != 0,
        S::Power(cmp, a) => cmp.t(f.p as i32, g.amt(a, it)),
        S::Tough(cmp, a) => cmp.t(f.t as i32, g.amt(a, it)),
        S::Cmc(cmp, a) => cmp.t(f.cmc as i32, g.amt(a, it)),
        S::Named(n) => f.name == n,
        S::Token => f.flags & ff::TOKEN != 0,
        _ => false,
    }
}
