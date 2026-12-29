// Events: which triggered abilities trigger, which replacement effects apply, and putting waiting triggers on the stack.
// One bit per mode in `modes`/`rmodes` (and the Match's `offt`/`offr` for other zones) says whether anything could listen; most events stop there.
use crate::{ir::*, state::*};
// @key ValidCard sel
// @key Origin zones
// @key Destination zones
// @key ExcludedDestinations zones
// @key ExcludedOrigins zones
// @key ExcludeDestination zones
// @key ValidCause sel
// @key Phase phases
// @key ValidPlayer sel
// @key Attacked sel
// @key Alone bool
// @key AttackingPlayer sel
// @key ValidBlocked sel
// @key ValidBlocker sel
// @key ValidActivatingPlayer sel
// @key ValidSource sel
// @key ValidTarget sel
// @key CombatDamage bool
// @key IsCombat bool
// @key Prevent bool
// @key Number amt
// @key CounterType ctr
// @trig ChangesZone t_cz: ValidCard Origin Destination ExcludedDestinations ExcludedOrigins ValidCause
// @trig Phase t_phase: Phase ValidPlayer
// @trig Attacks t_attacks: ValidCard Attacked Alone
// @trig AttackersDeclared t_declared: AttackingPlayer ValidAttackers
// @key ValidAttackers sel
// @trig Blocks t_blocks: ValidCard ValidBlocked
// @trig AttackerBlocked t_blocked: ValidCard ValidBlocker
// @trig SpellCast t_cast: ValidCard ValidActivatingPlayer ActivatorThisTurnCast TargetsValid IsSingleTarget
// @key IsSingleTarget bool
// @key ActivatorThisTurnCast cmp
// @key TargetsValid sel
// @trig DamageDone t_damage: ValidSource ValidTarget CombatDamage
// @trig Drawn t_drawn: ValidCard ValidPlayer Number
// @trig LifeGained t_player: ValidPlayer
// @trig Discarded t_card: ValidCard ValidPlayer ValidCause
// @trig Sacrificed t_card: ValidCard ValidPlayer ValidCause Origin Destination
// @trig CounterAdded t_counter: ValidCard CounterType CounterAmount
// @trig BecomesTarget t_target: ValidTarget ValidSource
// @trig TurnFaceUp t_card: ValidCard
// @trig AttackerBlockedByCreature t_blocked: ValidCard ValidBlocker
// @trig AttackerUnblocked t_card: ValidCard
// @trig LandPlayed t_land: ValidCard Origin
// @trig Untaps t_card: ValidCard
// @trig SpellCastOrCopy t_cast: ValidCard ValidActivatingPlayer
// @trig LifeLost t_player: ValidPlayer
// @trig TapsForMana t_mana: ValidCard Activator
// @trig DamageDoneOnce t_done_once: ValidTarget ValidSource CombatDamage
// @trig DamageDealtOnce t_dealt_once: ValidSource ValidTarget CombatDamage
// @trig CounterAddedOnce t_counter: ValidCard CounterType ValidSource CounterAmount
// @key CounterAmount cmp
// @trig ChangesZoneAll t_cz_all: ValidCards Origin Destination ValidCause
// @repl Untap r_untap: ValidCard ValidStepTurnToController
// @repl Counter r_counter: ValidCard ValidSA ValidCause
// @repl AddCounter r_addctr: ValidCard ValidCounterType ValidSource
// @key ValidCounterType ctr
// @repl DrawCards r_drawcards: ValidPlayer
// @key ValidCards sel
// @key ValidStepTurnToController bool
// @trig Taps t_card: ValidCard ValidPlayer ValidCause
// @repl Moved r_moved: ValidCard Origin Destination ExcludeDestination ValidCause Optional Discard
// @key Discard bool
// @repl DamageDone r_damage: ValidSource ValidTarget IsCombat Prevent
#[inline] fn o(g: &G, ab: Ix, k: K) -> Option<u16> { g.m.get(g.m.abils[ab as usize].params, k) }
#[inline] fn ok(g: &G, ab: Ix, k: K, r: Ref, it: &It) -> bool { o(g, ab, k).map_or(true, |s| r.some() && g.is(s, r, it)) } // nothing never fits a selector
#[inline] fn zin(g: &G, ab: Ix, k: K, z: u8, dflt: bool) -> bool { o(g, ab, k).map_or(dflt, |m| m >> z & 1 != 0) }
pub fn t_cz(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool {
    if !zin(g, ab, K::Origin_, ev.from, true) || !zin(g, ab, K::Destination_, ev.to, true) || zin(g, ab, K::ExcludedOrigins_, ev.from, false) || zin(g, ab, K::ExcludedDestinations_, ev.to, false) { return false; }
    // what it was when it left the battlefield, or left a graveyard for anywhere but the battlefield; else what it became
    let r = if ev.from == zn::BF || ev.from == zn::GY && ev.to != zn::BF { ev.r[tr::CARD as usize] } else { ev.r[tr::NEW as usize] };
    ok(g, ab, K::ValidCard_, r, it) && ok(g, ab, K::ValidCause_, ev.r[tr::SOURCE as usize], it)
}
pub fn t_phase(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { o(g, ab, K::Phase_).map_or(false, |m| m >> ev.k & 1 != 0) && ok(g, ab, K::ValidPlayer_, ev.r[tr::PLAYER as usize], it) }
pub fn t_attacks(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidCard_, ev.r[tr::ATTACKER as usize], it) && ok(g, ab, K::Attacked_, ev.r[tr::DEFENDER as usize], it) && o(g, ab, K::Alone_).map_or(true, |a| (a == 1) == (ev.flags & evf::ALONE != 0)) }
pub fn t_declared(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::AttackingPlayer_, ev.r[tr::PLAYER as usize], it) && o(g, ab, K::ValidAttackers_).map_or(true, |s| bits(g.s.atk & g.live()).any(|i| g.is(s, g.sref(i), it))) }
pub fn t_blocks(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidCard_, ev.r[tr::BLOCKER as usize], it) && ok(g, ab, K::ValidBlocked_, ev.r[tr::ATTACKER as usize], it) }
pub fn t_blocked(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidCard_, ev.r[tr::ATTACKER as usize], it) && ok(g, ab, K::ValidBlocker_, ev.r[tr::BLOCKER as usize], it) }
pub fn t_cast(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidCard_, ev.r[tr::CARD as usize], it) && ok(g, ab, K::ValidActivatingPlayer_, ev.r[tr::PLAYER as usize], it)
    // the activator's spells this turn that fit ValidCard$, this one included (Forge TriggerSpellAbilityCastOrCopy)
    && o(g, ab, K::ActivatorThisTurnCast_).map_or(true, |c| { let p = ev.r[tr::PLAYER as usize].player().unwrap_or(9) as u8; let v = o(g, ab, K::ValidCard_); let n = g.s.castlog[..g.s.ncast as usize].iter().filter(|(e, q)| *q == p && v.map_or(true, |s| g.is(s, g.now(*e), it))).count() as i32; g.cmp(c, n, it) })
    && o(g, ab, K::TargetsValid_).map_or(true, |s| g.on_stack(ev.r[tr::SPELL as usize]).map_or(false, |k| { let x = &g.s.st[k]; x.t[..x.nt as usize].iter().any(|t| t.some() && g.is(s, *t, it)) }))
    && (o(g, ab, K::IsSingleTarget_) != Some(1) || g.on_stack(ev.r[tr::SPELL as usize]).map_or(false, |k| { let x = &g.s.st[k]; let t = &x.t[..x.nt as usize]; !t.is_empty() && t.iter().all(|r| *r == t[0]) })) }
pub fn t_damage(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidSource_, ev.r[tr::SOURCE as usize], it) && ok(g, ab, K::ValidTarget_, ev.r[tr::TARGET as usize], it) && o(g, ab, K::CombatDamage_).map_or(true, |c| (c == 1) == (ev.flags & evf::COMBAT != 0)) }
pub fn t_drawn(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidCard_, ev.r[tr::CARD as usize], it) && ok(g, ab, K::ValidPlayer_, ev.r[tr::PLAYER as usize], it) && o(g, ab, K::Number_).map_or(true, |n| g.amt(n, it) == ev.n as i32) }
pub fn t_player(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidPlayer_, ev.r[tr::PLAYER as usize], it) }
pub fn t_card(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidCard_, ev.r[tr::CARD as usize], it) && ok(g, ab, K::ValidPlayer_, ev.r[tr::PLAYER as usize], it) && ok(g, ab, K::ValidCause_, ev.r[tr::SOURCE as usize], it) }
pub fn t_counter(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidCard_, ev.r[tr::CARD as usize], it) && o(g, ab, K::CounterType_).map_or(true, |k| k == ev.k) && ok(g, ab, K::ValidSource_, ev.r[tr::SOURCE as usize], it) && o(g, ab, K::CounterAmount_).map_or(true, |c| g.cmp(c, g.ctrn(ev.r[tr::CARD as usize], ev.k as u8), it)) } // CounterAmount: counters of that kind it has now
pub fn t_target(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidTarget_, ev.r[tr::TARGET as usize], it) && ok(g, ab, K::ValidSource_, ev.r[tr::SPELL as usize], it) } // the source is the spell or ability that targets
pub fn t_land(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidCard_, ev.r[tr::CARD as usize], it) && zin(g, ab, K::Origin_, ev.from, true) }
pub fn t_mana(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidCard_, ev.r[tr::CARD as usize], it) && ok(g, ab, K::Activator_, ev.r[tr::PLAYER as usize], it) }
fn combat(g: &G, ab: Ix, ev: &Ev) -> bool { o(g, ab, K::CombatDamage_).map_or(true, |c| (c == 1) == (ev.flags & evf::COMBAT != 0)) }
/// One event for each object or player dealt damage at once; ValidSource$ asks whether any source of the batch fits.
pub fn t_done_once(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidTarget_, ev.r[tr::TARGET as usize], it) && combat(g, ab, ev) && o(g, ab, K::ValidSource_).map_or(true, |s| g.dsrc[..g.ndsrc].iter().any(|r| g.is(s, *r, it))) }
pub fn t_dealt_once(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool { ok(g, ab, K::ValidSource_, ev.r[tr::SOURCE as usize], it) && combat(g, ab, ev) && o(g, ab, K::ValidTarget_).map_or(true, |s| g.dtgt[..g.ndtgt].iter().any(|r| g.is(s, *r, it))) }
/// Any zone change of the batch just done (G.evq) fits.
pub fn t_cz_all(g: &G, ab: Ix, it: &It, _ev: &Ev) -> bool { g.evq[..g.nev].iter().any(|z| zin(g, ab, K::Origin_, z.from, true) && zin(g, ab, K::Destination_, z.to, true) && o(g, ab, K::ValidCards_).map_or(true, |s| g.is(s, if z.from == zn::BF { z.old } else { z.new }, it)) && o(g, ab, K::ValidCause_).map_or(true, |s| g.is(s, z.cause, it))) }
/// Counters about to be put on rev.r[0]: rev.k the kind, rev.n how many, rev.r[3] the source.
pub fn r_addctr(g: &G, ab: Ix, it: &It) -> bool { ok(g, ab, K::ValidCard_, g.rev.r[0], it) && o(g, ab, K::ValidCounterType_).map_or(true, |k| k == g.rev.k) && ok(g, ab, K::ValidSource_, g.rev.r[3], it) }
pub fn r_counter(g: &G, ab: Ix, it: &It) -> bool { ok(g, ab, K::ValidCard_, g.rev.r[0], it) && ok(g, ab, K::ValidSA_, g.rev.r[0], it) && ok(g, ab, K::ValidCause_, g.rev.r[1], it) }
pub fn r_drawcards(g: &G, ab: Ix, it: &It) -> bool { ok(g, ab, K::ValidPlayer_, g.rev.r[1], it) }
pub fn r_untap(g: &G, ab: Ix, it: &It) -> bool { ok(g, ab, K::ValidCard_, g.rev.r[0], it) }
pub fn r_moved(g: &G, ab: Ix, it: &It) -> bool { let e = &g.rev; (o(g, ab, K::Discard_) != Some(1) || g.discarding) && zin(g, ab, K::Origin_, e.from, true) && zin(g, ab, K::Destination_, e.to, true) && !zin(g, ab, K::ExcludeDestination_, e.to, false) && ok(g, ab, K::ValidCard_, e.r[0], it) && ok(g, ab, K::ValidCause_, e.r[1], it) }
pub fn r_damage(g: &G, ab: Ix, it: &It) -> bool { let e = &g.rev; ok(g, ab, K::ValidTarget_, e.r[0], it) && ok(g, ab, K::ValidSource_, e.r[3], it) && o(g, ab, K::IsCombat_).map_or(true, |c| (c == 1) == (e.flags & evf::COMBAT != 0)) }

impl<'m> G<'m> {
    /// May the spell `r` be countered by `by`? Replacements of the Counter event ("can't be countered") say no.
    pub fn counter_ok(&mut self, r: Ref, by: &It) -> R<bool> { if let Some(k) = self.on_stack(r) { if self.s.st[k].flags & itf::NOCTR != 0 { return Ok(false); } } let bm = 1u64 << (Repl::Counter_ as u8 & 63); if (self.s.rmodes | self.m.offr) & bm == 0 { return Ok(true); } let save = self.rev; self.rev = Ev { r: [r, by.src, NO, NO, NO], ..Ev::default() }; let go = self.replace(Repl::Counter_ as u8, by); self.rev = save; go }
    /// Trigger ChangesZoneAll for the zone changes recorded since the last call.
    pub fn flush_cz(&mut self) -> R { if self.nev == 0 { return Ok(()); } let r = self.event(Trig::ChangesZoneAll_, &Ev::default()); self.nev = 0; r }
    /// An event for one trigger mode.
    #[inline] pub fn event(&mut self, t: Trig, ev: &Ev) -> R { let bm = 1u64 << (t as u8 & 63); if (self.s.modes | self.m.offt) & bm == 0 { return Ok(()); } crate::prof!(self, 6, self.scan(t as u8, ev, 0)) }
    /// A zone change: the object's own abilities about itself, then everything listening for zone changes. Permanents that just left the battlefield still look back (603.10).
    pub fn cz(&mut self, z: Zc, _cause: &It) -> R {
        let m = self.m; let ct = Trig::ChangesZone_ as u8; let ev = Ev { r: [z.old, pl(z.own as usize), NO, z.cause, z.new], from: z.from, to: z.to, ..Ev::default() };
        let f = &m.faces[if z.slot as usize != NOS { self.s.face[z.slot as usize] } else { self.s.ef[z.new.e as usize] } as usize];
        if f.flags & ff::SELFCZ != 0 { let src = if z.to == zn::BF { z.new } else { z.old }; let c = self.ctl(src); for j in f.abils.at..f.abils.at + f.abils.n { let a = &m.abils[j as usize]; if a.k == Ak::Trig && a.mode == ct && a.flags & af::SELF != 0 { self.try_trig(j, src, c, &ev)?; } } }
        if (self.s.modes | m.offt) >> (ct & 63) & 1 != 0 { self.scan(ct, &ev, if z.from == zn::BF { self.s.left } else { 0 })?; }
        if self.s.nfl > 0 || self.s.ntmp > 0 && z.from == zn::BF { self.fl_moved(z); }
        Ok(())
    }
    /// Every triggered ability of this mode: on permanents (and those in `extra`, which just left), granted ones, ones without a card, and cards in other zones.
    pub fn scan(&mut self, mode: u8, ev: &Ev, extra: B) -> R {
        let m = self.m; let bm = 1u64 << (mode & 63); let on = self.live() | extra;
        if self.s.modes & bm != 0 || extra != 0 {
            for i in bits(self.s.trg & on) { let f = &m.faces[self.s.face[i] as usize]; if f.trigs & bm == 0 { continue; } let src = self.sref(i); let c = if self.live() >> i & 1 != 0 { self.sctl(i) } else { (self.s.bctl >> i & 1) as usize };
                for j in f.abils.at..f.abils.at + f.abils.n { let a = &m.abils[j as usize]; if a.k == Ak::Trig && a.mode == mode && a.flags & af::SELF == 0 && a.zones >> zn::BF & 1 != 0 { self.try_trig(j, src, c, ev)?; } } }
            let mut k = 0; while k < self.s.nga as usize { let (i, j) = self.s.ga[k]; k += 1; let a = &m.abils[j as usize]; if a.k == Ak::Trig && a.mode == mode && on >> i & 1 != 0 { let i = i as usize; self.try_trig(j, self.sref(i), self.ctl(self.sref(i)), ev)?; } }
            let mut k = 0; while k < self.s.nfl as usize { let f = self.s.fl[k]; k += 1; let np = self.s.npend; for &j in m.li(f.abs[1]) { let a = &m.abils[j as usize]; if a.k == Ak::Trig && a.mode == mode { self.dtr = if f.dur & dur::ONCE != 0 { f.id } else { NO }; self.try_trig(j, if f.dur & dur::ONCE != 0 { f.src } else { f.id }, f.ctl as usize, ev)?; self.dtr = NO; } } if f.dur & dur::ONCE != 0 && self.s.npend != np { k -= 1; self.fl_del(k); } }
        }
        if m.offt & bm != 0 { for p in 0..2 { for z in [zn::HAND, zn::GY, zn::EXILE] { let mut q = 0; while q < self.s.zn[p][z as usize] as usize { let e = self.list(z, p)[q]; q += 1; let f = &m.faces[self.s.ef[e as usize] as usize]; if f.zones >> z & 1 == 0 || f.trigs & bm == 0 { continue; }
            for j in f.abils.at..f.abils.at + f.abils.n { let a = &m.abils[j as usize]; if a.k == Ak::Trig && a.mode == mode && a.flags & af::SELF == 0 && a.zones >> z & 1 != 0 { self.try_trig(j, self.now(e), p, ev)?; } } } } }
            // spells on the stack ("when you cast this spell")
            let mut k = 0; while k < self.s.nst as usize { let x = self.s.st[k]; k += 1; if x.k != Ak::Spell { continue; } let f = &m.faces[x.face as usize]; if f.zones >> zn::STACK & 1 == 0 || f.trigs & bm == 0 { continue; } for j in f.abils.at..f.abils.at + f.abils.n { let a = &m.abils[j as usize]; if a.k == Ak::Trig && a.mode == mode && a.flags & af::SELF == 0 && a.zones >> zn::STACK & 1 != 0 { self.try_trig(j, x.src, x.ctl as usize, ev)?; } } } }
        Ok(())
    }
    fn try_trig(&mut self, ab: Ix, src: Ref, ctl: usize, ev: &Ev) -> R {
        let m = self.m; let a = &m.abils[ab as usize]; let Some(f) = TRIG_FN[a.mode as usize] else { return Err(crate::state::bug()) };
        let i = self.lki(src); let mut it = self.ctx(ab, src, ctl, if i != NOS { self.s.xp[i] as i16 } else { 0 }); if i != NOS { it.kick = self.s.kk[i]; } it.k = Ak::Trig; it.ev = ev.r; it.n = ev.n;
        if !f(self, ab, &it, ev) || a.flags & af::COND != 0 && !self.req(a.params, &it) { return Ok(()); }
        if let Some(l) = m.get(a.params, K::ActivationLimit_) { if self.uses(src, ab) >= self.amt(l, &it) { return Ok(()); } self.use_once(src, ab)?; }
        if a.flags & af::STATIC_TRIG != 0 { return self.run(&mut it, a.op, 0); }
        if self.dtr.some() { it.id = self.dtr; } // a delayed trigger keeps what it remembered: put() moves it to the ability on the stack
        if self.s.nst as usize + self.s.npend as usize >= NSTK { return Err(Stop::Full); }
        self.s.npend += 1; self.s.st[NSTK - self.s.npend as usize] = it; self.s.chk = true; Ok(())
    }
    /// Waiting triggers onto the stack: the active player's first, each player choosing the order of their own (603.3b).
    pub fn put_pending(&mut self) -> R {
        let ap = self.s.ap as usize;
        for p in [ap, ap ^ 1] { loop {
            let mut o = [0u16; NSTK]; let mut n = 0; for k in 0..self.s.npend as usize { if self.s.st[NSTK - 1 - k].ctl as usize == p { o[n] = k as u16; n += 1; } } if n == 0 { break; }
            let c = if n > 1 { let it = self.s.st[NSTK - 1 - o[0] as usize]; self.pick(Qk::Order, p, &it, &o[..n])? } else { 0 };
            let k = o[c] as usize; let it = self.s.st[NSTK - 1 - k]; let np = self.s.npend as usize; for j in k..np - 1 { self.s.st[NSTK - 1 - j] = self.s.st[NSTK - 2 - j]; } self.s.npend -= 1;
            self.put(it, p)?;
        } }
        Ok(())
    }
    /// A triggered or activated ability onto the stack: an entity for it, modes, targets. A trigger without legal targets is removed (603.3d).
    fn put(&mut self, mut it: It, p: usize) -> R {
        let fixed = self.fixed(it.op); let save = if fixed { None } else { Some(self.s) }; let i = self.lki(it.src); let face = if i != NOS { self.s.face[i] } else { self.s.ef[it.src.e as usize] };
        let e = self.new_ent(face, p)?; self.s.zone[e as usize] = zn::STACK; let old = it.id; it.id = self.now(e); if old.some() { for k in 0..self.s.nrel as usize { if self.s.rels[k].h == old { self.s.rels[k].h = it.id; } } }
        if !self.prepare(&mut it, p)? { match save { Some(x) => self.s = x, None => return Err(crate::state::bug()) } return Ok(()); }
        if self.s.nst as usize + self.s.npend as usize >= NSTK { return Err(Stop::Full); } let n = self.s.nst as usize; self.s.st[n] = it; self.s.nst += 1; self.touch(); Ok(())
    }

    /// Apply replacement effects to `self.rev`. Ok(true): the event still happens, maybe changed; Ok(false): something else happened instead.
    pub fn replace(&mut self, ev: u8, it: &It) -> R<bool> {
        let m = self.m; let Some(f) = REPL_FN[ev as usize] else { return Err(crate::state::bug()) }; let nru = self.nru; let mut go = true;
        loop {
            let mut c = [(NO, 0 as Ix, 0u8); 8]; let mut n = 0; let bm = 1u64 << (ev & 63);
            let mut try1 = |g: &G<'m>, j: Ix, src: Ref, ctl: usize, n: &mut usize| { let a = &m.abils[j as usize]; if a.k != Ak::Repl || a.mode != ev || *n == 8 || g.rused[..g.nru].iter().any(|u| *u == (src, j)) { return; } let x = g.ctx(j, src, ctl, 0); if f(g, j, &x) && (a.flags & af::COND == 0 || g.req(a.params, &x)) { c[*n] = (src, j, ctl as u8); *n += 1; } };
            if self.s.rmodes & bm != 0 { for i in bits(self.s.rep & self.live()) { let fc = &m.faces[self.s.face[i] as usize]; if fc.repls & bm == 0 && self.s.nga == 0 { continue; } for j in fc.abils.at..fc.abils.at + fc.abils.n { if m.abils[j as usize].flags & af::SELF == 0 { try1(self, j, self.sref(i), self.sctl(i), &mut n); } } }
                for k in 0..self.s.nga as usize { let (i, j) = self.s.ga[k]; try1(self, j, self.sref(i as usize), self.sctl(i as usize), &mut n); } for k in 0..self.s.nfl as usize { let fl = self.s.fl[k]; for &j in m.li(fl.abs[2]) { try1(self, j, fl.id, fl.ctl as usize, &mut n); } } }
            // the object's own: "As this enters" and "If this would ..."
            let r0 = self.rev.r[0]; if r0.e >= 3 { let fc = self.fc(r0); if fc.flags & ff::ETB != 0 || fc.zones != 0 && m.offr & bm != 0 { for j in fc.abils.at..fc.abils.at + fc.abils.n { let a = &m.abils[j as usize]; if a.flags & af::SELF != 0 || a.zones >> self.s.zone[r0.e as usize] & 1 != 0 && self.bf(r0).is_none() { try1(self, j, r0, self.ctl(r0), &mut n); } } } }
            if n == 0 { break; }
            let who = self.rev.r[0].player().unwrap_or_else(|| self.ctl(self.rev.r[0])); let mut o = [0u16; 8]; for k in 0..n { o[k] = k as u16; } let k = self.pick(Qk::Repl, who, it, &o[..n])?; let (src, j, ctl) = c[k];
            if self.nru < self.rused.len() { self.rused[self.nru] = (src, j); self.nru += 1; }
            let a = &m.abils[j as usize]; if m.get(a.params, K::Optional_) == Some(1) && !self.yes(Qk::Yes, ctl as usize, &self.ctx(j, src, ctl as usize, 0))? { continue; } // an optional replacement: its controller may decline
            if m.get(a.params, K::Prevent_) == Some(1) { go = false; break; }
            let mut x = self.ctx(j, src, ctl as usize, 0); x.ev = self.rev.r; x.n = self.rev.n; if src.e == self.rev.r[0].e { x.x = self.etbx as i16; x.kick = self.etbk; } /* its own entering: X and kicks of the spell it was */ self.upd = false; self.run(&mut x, a.op, 0)?; if std::mem::take(&mut self.upd) { continue; } // the replacement changed the event; it still happens
            match m.get(a.params, K::ReplacementResult_) { Some(W::Updated) | Some(W::NotReplaced) => {} _ => { go = false; break; } }
        }
        self.nru = nru; Ok(go)
    }
    /// How often this ability of this object was used this turn.
    pub fn uses(&self, src: Ref, ab: Ix) -> i32 { self.s.used[..self.s.nused as usize].iter().find(|u| u.0 == src && u.1 == ab).map_or(0, |u| u.2 as i32) }
    pub fn use_once(&mut self, src: Ref, ab: Ix) -> R { let n = self.s.nused as usize; for u in &mut self.s.used[..n] { if u.0 == src && u.1 == ab { u.2 = u.2.saturating_add(1); return Ok(()); } } if n == NUSED { return Err(Stop::Full); } self.s.used[n] = (src, ab, 1); self.s.nused += 1; Ok(()) }
}
