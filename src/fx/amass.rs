// @fx Amass amass: Num Defined RememberAmass
// @key Num amt
// @key RememberAmass bool
use crate::{ir::*, state::*};

const ARMY_MARK: Ref = Ref { e: 255, z: 255 };

fn face_has_sub(g: &G, f: &Face, sub: u16) -> bool {
    if sub == 0 {
        return false;
    }
    let n = f.subs.n as usize;
    if n == 0 {
        return false;
    }
    let at = f.subs.at as usize;
    g.m.lists[at..at + n].contains(&sub)
}

/// Try to identify the Army creature subtype from the compiled Army token faces.
fn find_army_sub(g: &G) -> u16 {
    let mut count = [0u16; 512];
    for i in 1..N_FACE {
        let f = &g.m.faces[i];
        if f.flags & ff::TOKEN == 0
            || f.types & ty::CREATURE == 0
            || f.p != 0
            || f.t != 0
            || f.color != 4
            || f.subs.n != 2
        {
            continue;
        }
        let at = f.subs.at as usize;
        for k in 0..2 {
            let sub = g.m.lists[at + k] as usize;
            if sub > 0 && sub < 512 {
                count[sub] += 1;
            }
        }
    }
    let mut best = 0u16;
    let mut best_count = 0u16;
    for sub in 1..512 {
        if count[sub] > best_count {
            best_count = count[sub];
            best = sub as u16;
        }
    }
    if best_count >= 2 {
        best
    } else {
        0
    }
}

fn find_army_face(g: &G, army: u16) -> Ix {
    if army == 0 {
        return 0;
    }
    let mut best = 0u16;
    let mut best_score = i32::MIN;
    for i in 1..N_FACE {
        let f = &g.m.faces[i];
        if f.flags & ff::TOKEN == 0
            || f.types & ty::CREATURE == 0
            || !face_has_sub(g, f, army)
        {
            continue;
        }
        if f.subs.n == 1 && f.p == 0 && f.t == 0 && f.color == 4 {
            return i as Ix;
        }
        let mut score = 0i32;
        if f.p == 0 && f.t == 0 {
            score += 40;
        }
        if f.color == 4 {
            score += 30;
        }
        if f.types & !ty::CREATURE == 0 {
            score += 10;
        }
        if f.kw == 0 && f.abils.n == 0 {
            score += 10;
        }
        score -= (f.subs.n as i32) * 3;
        if score > best_score {
            best_score = score;
            best = i as Ix;
        }
    }
    best
}

fn normalize_army(g: &mut G, r: Ref, f: &Face, it: &It) -> R {
    if f.color != 4 {
        g.tmp_add(Tmp {
            r,
            k: Tk::Color,
            dur: dur::PERM,
            a: 4,
            b: 1,
            ts: 0,
            src: it.src,
            who: it.ctl,
            ..Default::default()
        })?;
    }
    if f.p != 0 || f.t != 0 {
        g.tmp_add(Tmp {
            r,
            k: Tk::SetPT,
            dur: dur::PERM,
            a: 0,
            b: 0,
            ts: 0,
            src: it.src,
            who: it.ctl,
            ..Default::default()
        })?;
    }
    if f.kw != 0 || f.abils.n != 0 {
        g.tmp_add(Tmp {
            r,
            k: Tk::NoAbil,
            dur: dur::PERM,
            a: 0,
            b: 0,
            ts: 0,
            src: it.src,
            who: it.ctl,
            ..Default::default()
        })?;
    }
    Ok(())
}

fn make_army(g: &mut G, p: usize, army: u16, it: &It) -> R<Ref> {
    let fi = find_army_face(g, army);
    if fi == 0 {
        return Ok(NO);
    }
    let f = g.m.faces[fi as usize];
    let r = g.token(fi, p, it)?;
    if !r.some() {
        return Ok(NO);
    }
    normalize_army(g, r, &f, it)?;
    g.rel_add(rel::TYPE, r, ARMY_MARK)?;
    Ok(r)
}

fn is_army(g: &G, r: Ref, army: u16) -> bool {
    if army != 0 && g.has_sub(r, army) {
        return true;
    }
    let mut l = List::new();
    g.rel_all(rel::TYPE, r, &mut l);
    l.has(ARMY_MARK)
}

fn armies_of(g: &G, p: usize, army: u16) -> List {
    let mut l = List::new();
    let bf = g.s.ctl[p] & g.live();
    for i in bits(bf) {
        let r = g.sref(i);
        if is_army(g, r, army) {
            l.push(r);
        }
    }
    l
}

pub fn amass(g: &mut G, it: &mut It, o: Ix) -> R {
    let who = g.objs(it, o, D::You);
    let mut amasser = None;
    for r in who.s() {
        if let Some(p) = r.player() {
            amasser = Some(p);
            break;
        }
    }
    let Some(p) = amasser else {
        return Ok(());
    };

    let amount = g.n(o, K::Num_, it, 1);
    let army = find_army_sub(g);
    let mut armies = armies_of(g, p, army);

    if armies.n == 0 {
        let token = make_army(g, p, army, it)?;
        if !token.some() {
            return Ok(());
        }
        armies = armies_of(g, p, army);
        if armies.n == 0 {
            armies.push(token);
        }
    }

    let tgt = g.one_of(Qk::Card, p, it, &armies, false)?;
    if !tgt.some() {
        return Ok(());
    }

    if g.o(o, K::RememberAmass_) == Some(1) {
        g.rel_add(rel::REM, it.src, tgt)?;
    }

    g.ctr_add(tgt, ck::P1, amount, it)?;
    Ok(())
}
