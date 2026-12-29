use crate::{ir::*, state::*};


// @test ThisTurnEnteredFrom_Library this_turn_entered_from_library none
pub fn this_turn_entered_from_library(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !g.cur(r) {
        return false;
    }
    let z = g.s.zone[r.e as usize];
    if z == zn::NONE {
        return false;
    }
    for &(e, movement) in &g.s.mvlog[..g.s.nmv as usize] {
        if e == r.e && (movement >> 4) == zn::LIB && (movement & 15) == z {
            return true;
        }
    }
    false
}



fn single_target(g: &G, r: Ref, want_spell: bool) -> bool {
    let Some(k) = g.on_stack(r) else {
        return false;
    };
    let st = &g.s.st[k];
    let kind_ok = if want_spell {
        st.k == Ak::Spell
    } else {
        matches!(st.k, Ak::Act | Ak::Trig)
    };
    if !kind_ok {
        return false;
    }
    let mut n = 0usize;
    for t in &st.t[..st.nt as usize] {
        if t.some() {
            n += 1;
        }
    }
    n == 1
}


fn defined_has(g: &G, d: Ix, it: &It, target: Ref) -> bool {
    let mut l = List::new();
    resolve_defined(g, d, it, &mut l);
    l.has(target)
}

fn resolve_defined(g: &G, d: Ix, it: &It, out: &mut List) {
    match g.m.defs[d as usize] {
        D::Players(sel) => {
            for p in 0..2 {
                if player_selector(g, sel, p, it) {
                    out.push(pl(p));
                }
            }
        }
        D::Both(a, b) => {
            resolve_defined(g, a, it, out);
            resolve_defined(g, b, it, out);
        }
        D::Ctrl(x) => {
            let mut tmp = List::new();
            resolve_defined(g, x, it, &mut tmp);
            for r in tmp.s() {
                let q = pl(g.ctl(*r));
                if !out.has(q) {
                    out.push(q);
                }
            }
        }
        D::Owner(x) => {
            let mut tmp = List::new();
            resolve_defined(g, x, it, &mut tmp);
            for r in tmp.s() {
                let q = pl(g.s.own[r.e as usize] as usize);
                if !out.has(q) {
                    out.push(q);
                }
            }
        }
        _ => g.defined_into(d, it, out),
    }
}

fn player_selector(g: &G, sel: Ix, p: usize, it: &It) -> bool {
    let mut i = sel as usize;
    let mut ok = true;
    let mut not = false;
    loop {
        let t = g.m.sels[i];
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
            S::Not => not = !not,
            S::AttachedTo => {
                let src = g.lki(it.src);
                let attached = src != NOS && g.s.att[src].player() == Some(p);
                if ok && attached == not {
                    ok = false;
                }
                not = false;
            }
            _ => {
                let hit = g.test1(t, pl(p), it);
                if ok && hit == not {
                    ok = false;
                }
                not = false;
            }
        }
    }
}
