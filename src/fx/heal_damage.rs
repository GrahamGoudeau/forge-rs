// @fx HealDamage heal_damage: Defined
use crate::{ir::*, state::*};

pub fn heal_damage(g: &mut G, it: &mut It, o: Ix) -> R {
    let targets = g.objs(it, o, D::SelfCard);
    for k in 0..targets.n {
        heal_one(g, targets.v[k]);
    }
    Ok(())
}

fn heal_one(g: &mut G, r: Ref) {
    let Some(i) = g.bf(r) else { return; };
    let mask = 1u64 << i;
    let changed = g.s.dmg[i] != 0 || g.s.dth & mask != 0;
    if !changed {
        return;
    }
    g.s.dmg[i] = 0;
    g.s.dth &= !mask;
    g.touch();
}
