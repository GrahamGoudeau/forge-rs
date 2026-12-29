use crate::{ir::*, state::*};

// @count Devotion count_devotion word
pub fn count_devotion(g: &G, it: &It, a: u16) -> i32 {
    let p = it.ctl as usize;
    let mask = devotion_word_mask(g, it, a);
    devotion_base(g, p, mask) + devotion_mod(g, p)
}

// @count DevotionDual count_devotion_dual sel
pub fn count_devotion_dual(g: &G, it: &It, a: u16) -> i32 {
    let p = it.ctl as usize;
    let m = g.m;
    let mut mask = 0u8;
    let mut chosen = false;
    let mut i = a as usize;
    while i < m.sels.len() {
        match m.sels[i] {
            S::End => break,
            S::Color(c) => mask |= c,
            S::Or => {}
            _ => chosen = true,
        }
        i += 1;
    }
    if chosen {
        mask |= chosen_color(g, it);
    }
    devotion_base(g, p, mask) + devotion_mod(g, p)
}

fn chosen_color(g: &G, it: &It) -> u8 {
    g.rel_get(rel::COL, it.src)
        .map_or(0, |r| (r.u() as u8) & 31)
}

fn devotion_word_mask(g: &G, it: &It, a: u16) -> u8 {
    if a == W::White || a == W::W || a == W::white || a == W::w {
        1
    } else if a == W::Blue || a == W::U || a == W::blue || a == W::u {
        2
    } else if a == W::Black || a == W::B || a == W::black || a == W::b {
        4
    } else if a == W::Red || a == W::R || a == W::red || a == W::r {
        8
    } else if a == W::Green || a == W::G || a == W::green || a == W::g {
        16
    } else if a == W::Chosen || a == W::ChosenColor {
        chosen_color(g, it)
    } else {
        0
    }
}

fn devotion_base(g: &G, p: usize, mask: u8) -> i32 {
    let mut n = 0;
    let mut b = g.s.ctl[p] & g.live();
    while b != 0 {
        let slot = b.trailing_zeros() as usize;
        b &= b - 1;
        let face = g.s.face[slot] as usize;
        let cost = g.m.faces[face].cost;
        if cost != 0 {
            let ma = &g.m.manas[cost as usize];
            for k in 0..5 {
                if mask & (1u8 << k) != 0 {
                    n += ma.c[k] as i32;
                }
            }
            for h in ma.hy {
                if (h & 31 & mask) != 0 {
                    n += 1;
                }
            }
        }
    }
    n
}

fn devotion_mod(g: &G, p: usize) -> i32 {
    let mode = match STATS.iter().find(|x| x.0 == "Devotion") {
        Some(x) => x.1 as u8,
        None => return 0,
    };
    let mut n = 0;

    let mut b = g.live();
    while b != 0 {
        let slot = b.trailing_zeros() as usize;
        b &= b - 1;

        let src = g.sref(slot);
        let ctl = g.sctl(slot);
        let face = g.s.face[slot];

        if ((g.s.fd >> slot) & 1) == 0 && ((g.s.noab >> slot) & 1) == 0 {
            let sp = g.m.faces[face as usize].abils;
            let mut j = sp.at as usize;
            let end = sp.at as usize + sp.n as usize;
            while j < end {
                let ab = &g.m.abils[j];
                if dev_static(
                    g,
                    ab,
                    j as Ix,
                    src,
                    ctl,
                    p,
                    mode,
                    1u8 << zn::BF,
                    face,
                ) {
                    n += 1;
                }
                j += 1;
            }
        }

        for &(sl, ai) in &g.s.ga[..g.s.nga as usize] {
            if sl as usize == slot {
                let ab = &g.m.abils[ai as usize];
                if dev_static(
                    g,
                    ab,
                    ai,
                    src,
                    ctl,
                    p,
                    mode,
                    1u8 << zn::BF,
                    face,
                ) {
                    n += 1;
                }
            }
        }
    }

    let mut e = 3usize;
    while e < NE {
        let z = g.s.zone[e];
        if z != zn::NONE && z != zn::BF {
            let r = g.now(e as E);
            let face = g.s.ef[e];
            let ctl = g.ctl(r);
            let need = 1u8 << z;
            let sp = g.m.faces[face as usize].abils;
            let mut j = sp.at as usize;
            let end = sp.at as usize + sp.n as usize;
            while j < end {
                let ab = &g.m.abils[j];
                if dev_static(
                    g,
                    ab,
                    j as Ix,
                    r,
                    ctl,
                    p,
                    mode,
                    need,
                    face,
                ) {
                    n += 1;
                }
                j += 1;
            }
        }
        e += 1;
    }

    for f in &g.s.fl[..g.s.nfl as usize] {
        let l = f.abs[0];
        if l != 0 {
            let src = if f.src.some() { f.src } else { f.id };
            for &ai in g.m.li(l) {
                let ab = &g.m.abils[ai as usize];
                if dev_static(g, ab, ai, src, f.ctl as usize, p, mode, 0, 0) {
                    n += 1;
                }
            }
        }
    }

    n
}

fn dev_static(
    g: &G,
    ab: &Abil,
    ix: Ix,
    src: Ref,
    ctl: usize,
    p: usize,
    mode: u8,
    need: u8,
    face: Ix,
) -> bool {
    if ab.k != Ak::Stat || ab.mode != mode {
        return false;
    }
    if need != 0 && (ab.zones & need) == 0 {
        return false;
    }

    let mut c = It::default();
    c.src = src;
    c.ab = ix;
    c.op = ab.op;
    c.ctl = ctl as u8;
    c.k = Ak::Stat;
    c.face = face;

    if !g.req(ab.params, &c) {
        return false;
    }

    match g.m.get(ab.params, K::ValidPlayer_) {
        Some(sel) => g.is(sel, pl(p), &c),
        None => p == ctl,
    }
}
