// Effects that live without a card (Forge's Effect and delayed triggers, kept in `St.fl`), reflexive triggers, and repeating a step.
// @fx Effect effect: Name StaticAbilities Triggers ReplacementEffects RememberObjects Duration ExileOnMoved ForgetOnMoved ImprintCards EffectOwner SetChosenNumber
// @fx DelayedTrigger delayed: DelayedAbil RememberObjects ThisTurn
// @fx ImmediateTrigger immediate: Execute RememberObjects TriggerAmount
// @fx RepeatEach repeat_each: RepeatSubAbility RepeatPlayers RepeatCards Zone DefinedCards UseImprinted ClearRememberedBeforeLoop
// @key Name text
// @key StaticAbilities stats
// @key Triggers trigs
// @key ReplacementEffects repls
// @key RememberObjects def
// @key ExileOnMoved zones
// @key ForgetOnMoved zones
// @key ImprintCards def
// @key EffectOwner def
// @key SetChosenNumber amt
// @key DelayedAbil abils
// @key ThisTurn bool
// @key Execute op
// @key TriggerAmount amt
// @key RepeatSubAbility op
// @key RepeatPlayers def
// @key RepeatCards sel
// @key Zone zones
// @key DefinedCards def
// @key UseImprinted bool
// @key ClearRememberedBeforeLoop bool
use crate::{ir::*, state::*};
fn fl_new(g: &mut G, it: &It, abs: [Ix; 3], ctl: usize, d: u8) -> R<Ref> {
    if g.s.nfl as usize == NFL { return Err(Stop::Full); } let i = g.lki(it.src); let face = if i != NOS { g.s.face[i] } else { g.s.ef[it.src.e as usize] };
    let e = g.new_ent(face, ctl)?; g.s.zone[e as usize] = zn::COMMAND; let id = g.now(e); g.s.ts = g.s.ts.wrapping_add(1);
    let n = g.s.nfl as usize; g.s.fl[n] = Fl { id, src: it.src, abs, ctl: ctl as u8, dur: d, x: it.x, ts: g.s.ts, turn: g.s.turn, ez: 0, fz: 0 }; g.s.nfl += 1; g.dirt(); Ok(id)
}
fn remember(g: &mut G, it: &It, o: Ix, id: Ref) -> R<usize> { let mut n = 0; if let Some(d) = g.o(o, K::RememberObjects_) { for r in g.defined(d, it).s() { g.rel_add(rel::REM, id, *r)?; n += 1; } } Ok(n) }
pub fn effect(g: &mut G, it: &mut It, o: Ix) -> R {
    let d = g.dur(o); if (d == dur::HOST || d == dur::HOSTEOT) && g.bf(it.src).is_none() { return Ok(()); }
    let abs = [g.o(o, K::StaticAbilities_).unwrap_or(0), g.o(o, K::Triggers_).unwrap_or(0), g.o(o, K::ReplacementEffects_).unwrap_or(0)];
    let owners = match g.o(o, K::EffectOwner_) { Some(x) => g.defined(x, it), None => List::one(pl(it.ctl as usize)) };
    for w in owners.s() { let Some(p) = w.player() else { continue };
        let ez = g.o(o, K::ExileOnMoved_).unwrap_or(0) as u8; let fz = g.o(o, K::ForgetOnMoved_).unwrap_or(0) as u8;
        // Forge makes no effect when it must remember objects to know when it ends and there are none
        if (ez | fz) != 0 && g.o(o, K::RememberObjects_).map_or(true, |x| g.defined(x, it).n == 0) { continue; }
        let id = fl_new(g, it, abs, p, d)?; let k = g.s.nfl as usize - 1; g.s.fl[k].ez = ez; g.s.fl[k].fz = fz; remember(g, it, o, id)?;
        if let Some(x) = g.o(o, K::ImprintCards_) { for r in g.defined(x, it).s() { g.rel_add(rel::IMP, id, *r)?; } }
        if let Some(a) = g.o(o, K::SetChosenNumber_) { let v = g.amt(a, it); g.rel_set(rel::NUM, id, Ref::of(v as i16 as u16))?; } else if let Some(v) = g.rel_get(rel::NUM, it.src) { g.rel_set(rel::NUM, id, v)?; }
        for k in [rel::CHC, rel::CHP, rel::TYPE, rel::COL, rel::NAME] { let mut l = List::new(); g.rel_all(k, it.src, &mut l); for v in l.s() { g.rel_add(k, id, *v)?; } }
    }
    Ok(())
}
/// A trigger that waits for its event and fires once. ThisTurn$: it ends at the end of the turn if it has not fired.
pub fn delayed(g: &mut G, it: &mut It, o: Ix) -> R { let Some(l) = g.o(o, K::DelayedAbil_) else { return Err(crate::state::bug()) }; let d = if g.o(o, K::ThisTurn_) == Some(1) { dur::EOT } else { dur::PERM }; let id = fl_new(g, it, [0, l, 0], it.ctl as usize, d | dur::ONCE)?; remember(g, it, o, id)?; Ok(()) }
/// "When you do": the Execute$ step goes on the stack the next time a player would get priority.
pub fn immediate(g: &mut G, it: &mut It, o: Ix) -> R {
    let Some(x) = g.o(o, K::Execute_) else { return Err(crate::state::bug()) }; let n = g.n(o, K::TriggerAmount_, it, 1);
    for _ in 0..n { if g.s.nst as usize + g.s.npend as usize + 1 >= NSTK { return Err(Stop::Full); } let mut t = *it; t.op = x; t.ab = 0; t.k = Ak::Trig; t.nt = 0; t.modes = 0; t.id = NO;
        if let Some(d) = g.o(o, K::RememberObjects_) { let l = g.defined(d, it); let e = g.new_ent(g.s.ef[it.src.e as usize], it.ctl as usize)?; g.s.zone[e as usize] = zn::NONE; t.id = g.now(e); for r in l.s() { g.rel_add(rel::REM, t.id, *r)?; } }
        g.s.npend += 1; g.s.st[NSTK - g.s.npend as usize] = t; g.s.chk = true; }
    Ok(())
}
/// Run RepeatSubAbility$ once for each player or card, with it remembered (or imprinted) while it runs.
pub fn repeat_each(g: &mut G, it: &mut It, o: Ix) -> R {
    let Some(sub) = g.o(o, K::RepeatSubAbility_) else { return Err(crate::state::bug()) }; let k = if g.o(o, K::UseImprinted_) == Some(1) { rel::IMP } else { rel::REM };
    let mut l = List::new(); if let Some(d) = g.o(o, K::RepeatPlayers_) { l = g.defined(d, it); } else if let Some(d) = g.o(o, K::DefinedCards_) { l = g.defined(d, it); } else if let Some(s) = g.o(o, K::RepeatCards_) { l = g.find(g.o(o, K::Zone_).map_or(1 << zn::BF, |z| z as u8), s, it); }
    if g.o(o, K::ClearRememberedBeforeLoop_) == Some(1) { g.rel_clear(rel::REM, it.src); }
    let d = it.d; for r in l.s() { g.rel_add(k, it.src, *r)?; g.run(it, sub, d)?; it.d = d; forget(g, k, it.src, *r); }
    Ok(())
}
fn forget(g: &mut G, k: u8, h: Ref, v: Ref) { let mut n = 0; for i in 0..g.s.nrel as usize { let r = g.s.rels[i]; if !(r.k == k && r.h == h && r.v == v) { g.s.rels[n] = r; n += 1; } } g.s.nrel = n as u8; g.touch(); }
