use crate::{ir::*, state::*};

// @test attackingAlone attacking_alone none
pub fn attacking_alone(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.e < 3 {
        return false;
    }
    let i = g.lki(r);
    i != NOS && g.s.atk & bit(i) != 0 && g.s.atk.count_ones() == 1
}

// @test blockingRemembered blocking_remembered none
pub fn blocking_remembered(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.e < 3 {
        return false;
    }
    let i = g.lki(r);
    if i == NOS || g.s.blk & bit(i) == 0 {
        return false;
    }
    let attacker = g.s.bof[i] as usize;
    if attacker == 0 || attacker > NS {
        return false;
    }
    let ai = attacker - 1;
    if g.s.atk & bit(ai) == 0 {
        return false;
    }
    let ar = g.sref(ai);
    for rr in &g.s.rels[..(g.s.nrel as usize)] {
        if rr.k == rel::REM && rr.h == it.src && rr.v == ar {
            return true;
        }
    }
    false
}

// @test card card none
pub fn card(_g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.player().is_none() && r.some()
}

// @test controlsCreature controls_creature text~
pub fn controls_creature(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    let p = match r.player() {
        Some(p) => p,
        None => return false,
    };
    let live = g.s.ctl[p] & g.live();
    for j in bits(live) {
        let ar = g.sref(j);
        if g.types(ar) & ty::CREATURE == 0 {
            continue;
        }
        for rr in &g.s.rels[..(g.s.nrel as usize)] {
            if rr.k == rel::REM && rr.h == it.src && rr.v == ar {
                return true;
            }
        }
    }
    false
}

// @test equalPT equal_pt none
pub fn equal_pt(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.e >= 3 && g.power(r) == g.tough(r)
}

// @test hasNonManaActivatedAbility has_nonmana_activated_ability none
pub fn has_nonmana_activated_ability(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.e < 3 {
        return false;
    }
    let i = g.lki(r);
    if i != NOS {
        (g.s.act >> i) & 1 != 0
    } else {
        g.fc(r).kinds & (1u8 << (Ak::Act as u8)) != 0
    }
}


// @test Above above none
pub fn above(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.e < 3 {
        return false;
    }
    let p = g.s.own[r.e as usize] as usize;
    let gy = g.list(zn::GY, p);
    let posr = if g.cur(r) && g.s.zone[r.e as usize] == zn::GY {
        gy.iter().position(|e| *e == r.e).map_or(-1, |x| x as i32)
    } else {
        -1
    };
    let sr = it.src;
    let poss = if sr.e >= 3
        && g.cur(sr)
        && g.s.zone[sr.e as usize] == zn::GY
        && g.s.own[sr.e as usize] as usize == p
    {
        gy.iter()
            .position(|e| *e == sr.e)
            .map_or(-1, |x| x as i32)
    } else {
        -1
    };
    poss < posr
}

// @test All all none
pub fn all(_g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.some()
}

// @test Artifact artifact_desc text~
pub fn artifact_desc(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    r.e >= 3 && g.types(r) & ty::ARTIFACT != 0
}

// @test ChosenColorSource chosen_color_source none
pub fn chosen_color_source(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.e < 3 {
        return false;
    }
    let mask = match g.rel_get(rel::COL, it.src) {
        Some(v) => v.u() as u8,
        None => return false,
    };
    mask != 0 && g.color(r) & mask != 0
}
