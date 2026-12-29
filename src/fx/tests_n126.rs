use crate::{ir::*, state::*};

// @test CanEnchantRemembered can_enchant_remembered none
pub fn can_enchant_remembered(g: &G, r: Ref, it: &It, _a: u16) -> bool {
    if r.player().is_some() || r.e < 3 {
        return false;
    }
    let mut rem = List::new();
    g.rel_all(rel::REM, it.src, &mut rem);
    if rem.n == 0 {
        return true;
    }
    let ench = g.fc(r).enchant;
    if ench == 0 {
        return false;
    }
    let mut ctx = *it;
    ctx.src = r;
    ctx.ctl = g.ctl(r) as u8;
    for &x in rem.s() {
        if x.e < 3 || x.player().is_some() {
            return false;
        }
        if !g.is(ench, x, &ctx) {
            return false;
        }
    }
    true
}
