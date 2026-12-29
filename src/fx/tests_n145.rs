use crate::{ir::*, state::*};

// @test greatestCMC_CreatureControlledByRemembered greatest_cmc_creature_controlled_by_remembered none
pub fn greatest_cmc_creature_controlled_by_remembered(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let Some(slot) = g.bf(r) else {
        return false;
    };
    if g.types(r) & ty::CREATURE == 0 {
        return false;
    }

    let mut rem = List::new();
    g.rel_all(rel::REM, it.src, &mut rem);

    let ctl = g.sctl(slot);
    let mut controlled = false;
    for q in rem.s() {
        if (*q).player() == Some(ctl) {
            controlled = true;
            break;
        }
    }
    if !controlled {
        return false;
    }

    let mut max = i32::MIN;
    for j in bits(g.live()) {
        let c = g.sref(j);
        if g.types(c) & ty::CREATURE == 0 {
            continue;
        }
        let p = g.sctl(j);
        let mut ok = false;
        for q in rem.s() {
            if (*q).player() == Some(p) {
                ok = true;
                break;
            }
        }
        if !ok {
            continue;
        }
        let v = g.cmc(c);
        if v > max {
            max = v;
        }
    }

    g.cmc(r) == max
}
