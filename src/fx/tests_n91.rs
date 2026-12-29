use crate::{ir::*, state::*};

// @test Historic is_historic none
pub fn is_historic(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() {
        return false;
    }
    if g.types(r) & (ty::ARTIFACT | ty::LEGENDARY) != 0 {
        return true;
    }
    if g.fc(r).saga == 0 {
        return false;
    }
    let i = g.lki(r);
    i == NOS || (g.s.subo >> i) & 1 == 0
}

// @test modified is_modified none
pub fn is_modified(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if !r.some() || r.player().is_some() || g.lki(r) == NOS {
        return false;
    }
    if g.ctrn(r, ck::P1) > 0 || g.ctrn(r, ck::M1) > 0 {
        return true;
    }
    if g.s.ctrs[..g.s.nctr as usize]
        .iter()
        .any(|c| c.r == r && c.n > 0)
    {
        return true;
    }
    let ctl = g.ctl(r);
    let creature = g.types(r) & ty::CREATURE != 0;
    for j in bits(g.live()) {
        if g.s.att[j] != r {
            continue;
        }
        let attached = g.sref(j);
        let t = g.types(attached);
        if creature && t & ty::ARTIFACT != 0 && g.fc(attached).enchant == 0 {
            return true;
        }
        if t & ty::ENCHANTMENT != 0 && g.sctl(j) == ctl {
            return true;
        }
    }
    false
}
