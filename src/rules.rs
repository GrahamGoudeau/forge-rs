// Static abilities that change what is legal: who can attack or block, and what spells cost. The engine asks these at its decision points.
// @stat CantBlockBy -: ValidAttacker ValidBlocker ValidDefender
// @key ValidDefender sel
// @stat CantBlock -: ValidCard
// @stat CantAttack -: ValidCard Target UnlessDefender
// @stat ReduceCost -: Type ValidCard Activator Amount
// @stat RaiseCost -: Type ValidCard Activator Amount
// @stat MustAttack -: ValidCreature
// @stat CantTarget -: ValidCard ValidTarget ValidSource Activator
// @stat CantBeCast -: ValidCard Caster
// @stat CastWithFlash -: ValidCard Caster
// @stat CantBeActivated -: ValidCard Activator
// @stat CantAttach -: ValidCard Target
// @stat CantPreventDamage -:
// @stat CantGainLife -: ValidPlayer
// @key ValidCreature sel
// @key Caster sel
// @key ValidAttacker sel
// @key UnlessDefender sel
// @key Activator sel
// @key Type word
// @key ChoicesSel sel
// @test ChosenType chosen_type none
// @test SpellAbility on_stack none
// @test ThisTurnEntered this_turn_entered none
// @test CastSaSource cast_sa_source none
// @test wasCast was_cast none
// @test wasCastByYou was_cast_by_you none
// @test wasCastFromYourHand was_cast_from_your_hand none
// @test AdventureCard adventure_card none
// @test CastSa cast_sa word
// @test Outlaw outlaw none
// @test NotDefinedTriggeredTarget not_trig_target none
// @count ThisTurnCast this_turn_cast sel
// @count Converge converge none
use crate::{ir::*, state::*};
/// The card of the spell this ability belongs to (it.src).
pub fn cast_sa_source(_g: &G, r: Ref, it: &It, _a: u16) -> bool { r.e == it.src.e }
/// A permanent that entered the battlefield this turn.
pub fn this_turn_entered(g: &G, r: Ref, _it: &It, _a: u16) -> bool { g.bf(r).map_or(false, |i| g.s.tin[i] == g.s.turn) }
/// Cast (not a copy, not put onto the battlefield) by `who`, if given: a spell on the stack, or a permanent that came from the stack this turn.
fn cast_by(g: &G, r: Ref, who: Option<u8>) -> bool {
    if let Some(k) = g.on_stack(r) { let s = &g.s.st[k]; return s.k == Ak::Spell && s.flags & itf::COPY == 0 && who.map_or(true, |p| s.ctl == p); }
    g.bf(r).map_or(false, |i| g.s.tin[i] == g.s.turn && g.s.castlog[..g.s.ncast as usize].iter().any(|(e, q)| *e == r.e && who.map_or(true, |p| *q == p)))
}
pub fn was_cast(g: &G, r: Ref, _it: &It, _a: u16) -> bool { cast_by(g, r, None) }
pub fn was_cast_by_you(g: &G, r: Ref, it: &It, _a: u16) -> bool { cast_by(g, r, Some(it.ctl)) }
/// A spell its controller cast from their own hand.
pub fn was_cast_from_your_hand(g: &G, r: Ref, it: &It, _a: u16) -> bool { g.on_stack(r).map_or(false, |k| { let s = &g.s.st[k]; s.k == Ak::Spell && s.flags & itf::COPY == 0 && s.from == zn::HAND && s.ctl == it.ctl }) }
/// How the permanent was cast: Spell.Warp (warped this turn), Spell.MayPlaySource (cast through a may-play permission; not tracked, never).
pub fn cast_sa(g: &G, r: Ref, _it: &It, a: u16) -> bool { match a { W::Spell_Warp => g.bf(r).map_or(false, |i| g.s.warp >> i & 1 != 0) || g.on_stack(r).map_or(false, |k| g.s.st[k].flags & itf::WARP != 0), _ => false } }
/// An Assassin, Mercenary, Pirate, Rogue or Warlock.
pub fn outlaw(g: &G, r: Ref, _it: &It, _a: u16) -> bool { g.m.outlaw.iter().any(|s| g.has_sub(r, *s)) }
/// Not the object the trigger names as its target (BecomesTarget).
pub fn not_trig_target(_g: &G, r: Ref, it: &It, _a: u16) -> bool { it.ev[tr::TARGET as usize].e != r.e }
/// A card that has an Adventure.
pub fn adventure_card(g: &G, r: Ref, _it: &It, _a: u16) -> bool { r.e != 0 && g.m.faces[g.s.ef[r.e as usize] as usize].flags & ff::ADVENTURE != 0 }
/// The number of colors of mana spent to cast the spell.
pub fn converge(_g: &G, it: &It, _a: u16) -> i32 { (it.spent & 31).count_ones() as i32 }
/// Spells cast this turn that fit the selector (as they are now).
pub fn this_turn_cast(g: &G, it: &It, a: u16) -> i32 { g.s.castlog[..g.s.ncast as usize].iter().filter(|(e, _)| g.is(a, g.now(*e), it)).count() as i32 }
/// A spell or ability on the stack.
pub fn on_stack(g: &G, r: Ref, _it: &It, _a: u16) -> bool { g.on_stack(r).is_some() }
/// Has the subtype its source chose.
pub fn chosen_type(g: &G, r: Ref, it: &It, _a: u16) -> bool { g.rel_get(rel::TYPE, it.src).map_or(false, |t| g.has_sub(r, t.u())) }
impl<'m> G<'m> {
    /// Call `f` for each active static ability of this mode (on permanents, granted, and from effects without a card) until it returns true.
    pub fn stat_any(&self, mode: Stat, mut f: impl FnMut(&Self, Ix, &It) -> bool) -> bool {
        let m = self.m; let md = mode as u8; let bm = 1u64 << (md & 63); if (self.s.smodes | m.offs) & bm == 0 { return false; }
        let ok = |g: &Self, j: Ix, it: &It| { let a = &m.abils[j as usize]; a.k == Ak::Stat && a.mode == md && (a.flags & af::COND == 0 || g.req(a.params, it)) };
        for i in bits(self.s.sta & self.live()) { let fc = &m.faces[self.s.face[i] as usize]; if fc.stats & bm == 0 || self.s.noab >> i & 1 != 0 { continue; } for j in fc.abils.at..fc.abils.at + fc.abils.n { let it = self.ctx(j, self.sref(i), self.sctl(i), self.s.xp[i] as i16); if m.abils[j as usize].zones >> zn::BF & 1 != 0 && ok(self, j, &it) && f(self, j, &it) { return true; } } }
        for k in 0..self.s.nga as usize { let (i, j) = self.s.ga[k]; let i = i as usize; let it = self.ctx(j, self.sref(i), self.sctl(i), 0); if self.live() >> i & 1 != 0 && ok(self, j, &it) && f(self, j, &it) { return true; } }
        for k in 0..self.s.nfl as usize { let q = self.s.fl[k]; for &j in m.li(q.abs[0]) { let it = self.ctx(j, q.id, q.ctl as usize, q.x); if ok(self, j, &it) && f(self, j, &it) { return true; } } }
        if m.offs & bm != 0 { for p in 0..2 { for z in [zn::HAND, zn::GY, zn::EXILE, zn::STACK] { let l: &[E] = if z == zn::STACK { &[] } else { self.list(z, p) }; for &e in l { let fc = &m.faces[self.s.ef[e as usize] as usize]; if fc.zones >> z & 1 == 0 || fc.stats & bm == 0 { continue; } for j in fc.abils.at..fc.abils.at + fc.abils.n { let it = self.ctx(j, self.now(e), p, 0); if m.abils[j as usize].zones >> z & 1 != 0 && ok(self, j, &it) && f(self, j, &it) { return true; } } } }
            for k in 0..self.s.nst as usize { let x = self.s.st[k]; if x.k != Ak::Spell { continue; } let fc = &m.faces[x.face as usize]; if fc.zones >> zn::STACK & 1 == 0 || fc.stats & bm == 0 { continue; } for j in fc.abils.at..fc.abils.at + fc.abils.n { let it = self.ctx(j, x.src, x.ctl as usize, x.x); if m.abils[j as usize].zones >> zn::STACK & 1 != 0 && ok(self, j, &it) && f(self, j, &it) { return true; } } } } }
        false
    }
    #[inline] pub fn sp(&self, j: Ix, k: K) -> Option<u16> { self.m.get(self.m.abils[j as usize].params, k) }
    /// May the creature in slot b block the attacker in slot a, by static abilities?
    pub fn block_ok(&self, b: usize, a: usize) -> bool {
        let (rb, ra) = (self.sref(b), self.sref(a));
        !self.stat_any(Stat::CantBlock_, |g, j, it| g.sp(j, K::ValidCard_).map_or(true, |s| g.is(s, rb, it))) && !self.stat_any(Stat::CantBlockBy_, |g, j, it| g.sp(j, K::ValidAttacker_).map_or(true, |s| g.is(s, ra, it)) && g.sp(j, K::ValidBlocker_).map_or(true, |s| g.is(s, rb, it)) && g.sp(j, K::ValidDefender_).map_or(true, |s| g.is(s, pl(g.sctl(b)), it)))
    }
    /// May the creature in slot i attack `d` (a player or planeswalker), by static abilities?
    pub fn attack_ok(&self, i: usize, d: Ref) -> bool {
        let r = self.sref(i); let dp = if d.player().is_some() { d } else { pl(self.ctl(d)) };
        !self.stat_any(Stat::CantAttack_, |g, j, it| g.sp(j, K::ValidCard_).map_or(true, |s| g.is(s, r, it)) && g.sp(j, K::Target_).map_or(true, |s| g.is(s, d, it)) && !g.sp(j, K::UnlessDefender_).map_or(false, |s| g.is(s, dp, it)))
    }
    /// May `a` (an Aura or Equipment) be attached to `to`, by static abilities (protection among them)?
    pub fn attach_ok(&self, a: Ref, to: Ref) -> bool { !self.stat_any(Stat::CantAttach_, |g, j, it| g.sp(j, K::ValidCard_).map_or(true, |s| g.is(s, a, it)) && g.sp(j, K::Target_).map_or(true, |s| g.is(s, to, it))) }
    pub fn must_attack(&self, i: usize) -> bool { let r = self.sref(i); self.stat_any(Stat::MustAttack_, |g, j, it| g.sp(j, K::ValidCreature_).map_or(true, |s| g.is(s, r, it))) }
    /// May this object be targeted by `it`, by static abilities?
    pub fn target_ok(&self, r: Ref, it: &It) -> bool { !self.stat_any(Stat::CantTarget_, |g, j, x| g.sp(j, K::ValidCard_).map_or(true, |s| g.is(s, r, x)) && g.sp(j, K::ValidTarget_).map_or(true, |s| g.is(s, r, x)) && g.sp(j, K::ValidSource_).map_or(true, |s| g.is(s, it.src, x)) && g.sp(j, K::Activator_).map_or(true, |s| g.is(s, pl(it.ctl as usize), x))) }
    pub fn cast_ok(&self, p: usize, r: Ref) -> bool { !self.stat_any(Stat::CantBeCast_, |g, j, it| g.sp(j, K::ValidCard_).map_or(true, |s| g.is(s, r, it)) && g.sp(j, K::Caster_).map_or(true, |s| g.is(s, pl(p), it))) }
    pub fn as_flash(&self, p: usize, r: Ref) -> bool { self.stat_any(Stat::CastWithFlash_, |g, j, it| g.sp(j, K::ValidCard_).map_or(true, |s| g.is(s, r, it)) && g.sp(j, K::Caster_).map_or(true, |s| g.is(s, pl(p), it))) }
    pub fn act_ok(&self, p: usize, r: Ref) -> bool { !self.stat_any(Stat::CantBeActivated_, |g, j, it| g.sp(j, K::ValidCard_).map_or(true, |s| g.is(s, r, it)) && g.sp(j, K::Activator_).map_or(true, |s| g.is(s, pl(p), it))) }
    /// Generic mana added (positive) or taken off (negative) the cost of spell `r` cast by p.
    pub fn cost_delta(&self, p: usize, r: Ref, spell: bool) -> i32 {
        let mut d = 0; let fits = |g: &Self, j: Ix, it: &It| { let t = g.sp(j, K::Type_); (t == Some(W::Spell) && spell || t == Some(W::Ability) && !spell) && g.sp(j, K::ValidCard_).map_or(true, |s| g.is(s, r, it)) && g.sp(j, K::Activator_).map_or(true, |s| g.is(s, pl(p), it)) };
        self.stat_any(Stat::RaiseCost_, |g, j, it| { if fits(g, j, it) { d += g.sp(j, K::Amount_).map_or(1, |a| g.amt(a, it)); } false });
        self.stat_any(Stat::ReduceCost_, |g, j, it| { if fits(g, j, it) { d -= g.sp(j, K::Amount_).map_or(1, |a| g.amt(a, it)); } false }); d
    }
}
