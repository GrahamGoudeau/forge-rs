// The first effects, and the pattern for the rest. One function per effect: read options with g.o/g.n/g.objs, change the game only through the methods in zone.rs.
// @fx Mana mana: Produced Amount Defined RestrictValid AddsNoCounter
// @key RestrictValid sel
// @key AddsNoCounter bool
// @fx Tap tap: Defined ETB
// @fx Untap untap: Defined
// @fx GainLife gain_life: LifeAmount Defined
// @fx LoseLife lose_life: LifeAmount Defined
// @key Produced prod
// @key Amount amt
// @key NumCards amt
// @key NumDmg amt
// @key DamageSource def
// @key NumAtt amt
// @key NumDef amt
// @key KW kws
// @key Duration dur
// @key ETB bool
// @key LifeAmount amt
use crate::{ir::*, state::*};
/// Add mana to the pool of the controller (or Defined players).
pub fn mana(g: &mut G, it: &mut It, o: Ix) -> R {
    // restricted mana is only used in replays, where Forge's payment is copied (DESIGN.md: known gaps)
    if g.o(o, K::RestrictValid_).is_some() && !g.script { return Err(crate::state::bug()); }
    let Some(l) = g.o(o, K::Produced_) else { return Err(crate::state::bug()) }; let l = g.m.li(l); let n = g.n(o, K::Amount_, it, 1).max(0);
    let who = g.objs(it, o, D::You); for r in who.s() { let Some(p) = r.player() else { continue };
        match l[0] { 0 => for k in 0..6 { g.s.pool[p][k] = g.s.pool[p][k].saturating_add((l[2 + k] as i32 * n).min(255) as u8); },
            1 | 2 => { let c = l[1] as u8 & 63; let mut opts = [0u16; 6]; let mut m = 0; for k in 0..6 { if c >> k & 1 != 0 { opts[m] = k as u16; m += 1; } } let each = if l[0] == 1 { n } else { 1 }; for _ in 0..each { let k = opts[g.pick(Qk::Color, p, it, &opts[..m])?] as usize; g.s.pool[p][k] = g.s.pool[p][k].saturating_add(if l[0] == 1 { 1 } else { n.min(255) as u8 }); } }
            _ => { let c = g.rel_num(rel::COL, it.src); if c <= 0 { continue; } let k = (c as u32).trailing_zeros() as usize; g.s.pool[p][k.min(5)] = g.s.pool[p][k.min(5)].saturating_add(n.min(255) as u8); } }
    }
    g.touch(); Ok(())
}
/// With ETB$ True on the object that is entering: it enters tapped.
pub fn tap(g: &mut G, it: &mut It, o: Ix) -> R { let etb = g.o(o, K::ETB_) == Some(1); for r in g.objs(it, o, D::SelfCard).s() { if etb && *r == g.rev.r[0] { g.etbtap = true; } else { g.tap(*r, it)?; } } Ok(()) }
pub fn untap(g: &mut G, it: &mut It, o: Ix) -> R { for r in g.objs(it, o, D::SelfCard).s() { g.untap(*r); } Ok(()) }
pub fn gain_life(g: &mut G, it: &mut It, o: Ix) -> R { let n = g.n(o, K::LifeAmount_, it, 0); for r in g.objs(it, o, D::You).s() { if let Some(p) = r.player() { g.gain(p, n, it)?; } } Ok(()) }
pub fn lose_life(g: &mut G, it: &mut It, o: Ix) -> R { let n = g.n(o, K::LifeAmount_, it, 0); for r in g.objs(it, o, D::You).s() { if let Some(p) = r.player() { g.lose(p, n)?; } } Ok(()) }
