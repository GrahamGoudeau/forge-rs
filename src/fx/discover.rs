// @fx Discover discover: Num Defined RememberDiscovered
// @key Num amt
// @key RememberDiscovered bool
use crate::{ir::*, state::*};

const NLIB: usize = 128;

fn keep(g: &G, old: Ref, new: Ref) -> Ref {
    if new.some() {
        new
    } else if g.cur(old) {
        old
    } else {
        NO
    }
}

fn face_of(g: &G, r: Ref) -> Ix {
    if let Some(i) = g.bf(r) {
        g.s.face[i]
    } else {
        g.s.ef[r.e as usize]
    }
}

fn spell_mana_ix(g: &G, face: Ix, spell: Ix) -> usize {
    let m = g.m;
    let c = if spell != 0 {
        m.abils[spell as usize].cost
    } else {
        Span::default()
    };
    if c.n > 0 {
        let a = c.at as usize;
        for k in a..a + c.n as usize {
            if let C::Mana(i) = m.costs[k] {
                return i as usize;
            }
        }
        0
    } else {
        m.faces[face as usize].cost as usize
    }
}

fn mana_cmc(g: &G, i: usize) -> i32 {
    let m = &g.m.manas[i];
    let mut n = m.gen as i32;
    for k in 0..6 {
        n += m.c[k] as i32;
    }
    for h in m.hy {
        if h == 0 {
            continue;
        }
        n += if h & 0x40 != 0 { 2 } else { 1 };
    }
    n
}

fn spell_ok(g: &G, face: Ix, num: i32) -> bool {
    let f = &g.m.faces[face as usize];
    if f.spell == 0 || f.types & ty::LAND != 0 {
        return false;
    }
    let mi = spell_mana_ix(g, face, f.spell);
    mana_cmc(g, mi) <= num
}

fn has_tap_cost(g: &G, spell: Ix) -> bool {
    let c = g.m.abils[spell as usize].cost;
    let a = c.at as usize;
    for k in a..a + c.n as usize {
        if matches!(g.m.costs[k], C::Tap | C::Untap | C::TapX(_, _)) {
            return true;
        }
    }
    false
}

/// Cast from a play effect without paying mana. The engine has no free-cast entry point, so
/// mana is supplied temporarily from the pool and restored afterwards.
fn free_cast(g: &mut G, p: usize, r: Ref, face: Ix, spell: Ix, it: &It) -> R<bool> {
    let save_pool = g.s.pool[p];
    let save_tap = g.s.tap;
    let mi = spell_mana_ix(g, face, spell);
    let m = g.m.manas[mi];
    let mut lock_tap = false;

    if m.x > 0 && !has_tap_cost(g, spell) {
        let mut pool = [0u8; 6];
        let mut ok = true;

        for k in 0..6 {
            let v = pool[k] as u16 + m.c[k] as u16;
            if v > 255 {
                ok = false;
            } else {
                pool[k] = v as u8;
            }
        }

        let mut gen = m.gen as u32;
        for j in 0..8 {
            let h = m.hy[j];
            if h == 0 {
                continue;
            }
            if h & 0x20 != 0 {
                ok = false;
                continue;
            }
            let c = h & 31;
            if c != 0 {
                let k = c.trailing_zeros() as usize;
                if k < 6 && pool[k] < 255 {
                    pool[k] += 1;
                } else {
                    ok = false;
                }
            } else if h & 0x40 != 0 {
                gen += 2;
            }
        }

        if gen > 255 {
            ok = false;
        } else {
            let v = pool[0] as u32 + gen;
            if v > 255 {
                ok = false;
            } else {
                pool[0] = v as u8;
            }
        }

        if ok {
            g.s.pool[p] = pool;
            g.s.tap = !0;
            lock_tap = true;
        } else {
            g.s.pool[p] = [255; 6];
        }
    } else {
        g.s.pool[p] = [255; 6];
    }

    let a = Act { k: 2, kind: 0, r, ab: spell, face };
    let ok = g.take(p, a)?;

    g.s.pool[p] = save_pool;
    if lock_tap {
        g.s.tap = save_tap;
    }
    g.touch();
    let _ = it;
    Ok(ok)
}

pub fn discover(g: &mut G, it: &mut It, o: Ix) -> R {
    let num = g.n(o, K::Num_, it, 1);
    let remember = g.o(o, K::RememberDiscovered_).is_some();
    let players = g.objs(it, o, D::You);

    for pi in 0..players.n {
        let Some(p) = players.v[pi].player() else {
            continue;
        };

        let mut exiled = [NO; NLIB];
        let mut nex = 0usize;
        let mut found_i: Option<usize> = None;

        let lib_len = g.list(zn::LIB, p).len();
        for depth in 0..lib_len {
            g.know(p, depth + 1)?;
            let e = {
                let v = g.list(zn::LIB, p);
                v[v.len() - 1 - depth]
            };
            let r = g.now(e);
            let nonland = g.types(r) & ty::LAND == 0;
            let cmc_ok = g.cmc(r) <= num;

            if nex < NLIB {
                exiled[nex] = r;
                nex += 1;
            }

            if nonland && cmc_ok {
                if nex > 0 {
                    found_i = Some(nex - 1);
                }
                break;
            }
        }

        // Exile each card separately so zone-change triggers are handled per card.
        for i in 0..nex {
            let old = exiled[i];
            let new = g.mv(old, zn::EXILE, it)?;
            exiled[i] = keep(g, old, new);
        }

        let mut found = if let Some(k) = found_i {
            exiled[k]
        } else {
            NO
        };

        if found.some() {
            let origin = g.s.zone[found.e as usize];
            let play = g.yes(Qk::Yes, p, it)?;

            if play {
                let face = face_of(g, found);
                if face != 0 && spell_ok(g, face, num) {
                    let spell = g.m.faces[face as usize].spell;
                    let pre = found;
                    let cast = free_cast(g, p, pre, face, spell, it)?;

                    if cast {
                        let newr = g.now(pre.e);
                        let to = g.s.zone[pre.e as usize];
                        if to != origin {
                            let slot = if origin == zn::BF {
                                g.lki(pre) as u8
                            } else {
                                NOS as u8
                            };
                            let own = g.s.own[pre.e as usize];
                            g.cz(
                                Zc {
                                    old: pre,
                                    new: newr,
                                    from: origin,
                                    to,
                                    slot,
                                    own,
                                    cause: it.src,
                                },
                                it,
                            )?;
                        }
                        found = newr;
                    }
                }
            }

            if !play {
                let old = found;
                let new = g.mv(old, zn::HAND, it)?;
                found = keep(g, old, new);
            }

            if remember && found.some() {
                g.rel_add(rel::REM, it.src, found)?;
            }
        }

        // Put everything else on the bottom in a random order.
        let mut rest = [NO; NLIB];
        let mut nrest = 0usize;
        for i in 0..nex {
            if found_i == Some(i) {
                continue;
            }
            if exiled[i].some() {
                rest[nrest] = exiled[i];
                nrest += 1;
            }
        }

        let mut i = nrest;
        while i > 1 {
            i -= 1;
            let j = g.rnd(i + 1);
            rest.swap(i, j);
        }

        for i in 0..nrest {
            if rest[i].some() {
                let _ = g.mv_at(rest[i], zn::LIB, 0, p, it)?;
            }
        }
    }

    Ok(())
}
