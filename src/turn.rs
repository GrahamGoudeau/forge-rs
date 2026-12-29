// The turn: steps, priority, state-based actions, combat. Follows Forge's PhaseHandler and GameAction.checkStateEffects.
// @stat CantAttackUnless -: ValidCard Target Cost
// @key Target sel
// @key Cost cost
use crate::{ir::*, state::*};
impl<'m> G<'m> {
    /// A new game: libraries from the decks (face indices), seven cards each. Player 0 starts unless `first` says otherwise.
    pub fn setup(&mut self, decks: [&[Ix]; 2], seed: u64, first: usize) -> R {
        self.s = St::new(); self.s.rng = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1; self.s.ap = first as u8;
        for p in 0..2 { for &f in decks[p] { let e = self.new_ent(f, p)?; self.s.zone[e as usize] = zn::LIB; self.zadd(zn::LIB, p, e, usize::MAX)?; } }
        let it = It::default(); for p in 0..2 { for _ in 0..7 { self.draw(p, &It { ctl: p as u8, ..it })?; } }
        // 103.6a: cards like the Leylines may begin the game on the battlefield, the starting player's first
        for p in [first, first ^ 1] { let mut q = 0; while q < self.s.zn[p][zn::HAND as usize] as usize { let e = self.list(zn::HAND, p)[q]; q += 1; if !self.m.faces[self.s.ef[e as usize] as usize].open { continue; } let x = It { ctl: p as u8, src: self.now(e), ..it }; if self.yes(Qk::Yes, p, &x)? { self.mv_at(self.now(e), zn::BF, 0, p, &x)?; q -= 1; } } }
        self.derive(); Ok(())
    }
    /// Play until someone wins or `turns` turns have passed.
    pub fn game(&mut self, turns: u16) -> R { while self.s.turn <= turns { match self.turn() { Err(Stop::Over) => return Ok(()), r => r? } } Ok(()) }
    pub fn turn(&mut self) -> R {
        let ap = self.s.ap as usize; let s = &mut self.s; s.gen = s.gen.wrapping_add(1); s.ncast = 0; s.nmv = 0; s.lands = [0; 2]; s.drawn = [0; 2]; s.sacd = [0; 2]; s.cast = [0; 2]; s.gained = [0; 2]; s.lostl = [0; 2]; s.quiet = 0;
        let mut k = 0; for j in 0..s.nused as usize { if s.used[j].1 & 0x8000 != 0 && s.used[j].1 != 0xffff { s.used[k] = s.used[j]; k += 1; } } s.nused = k as u8;
        self.tmp_end(|_, t| t.dur == dur::NEXT && t.who as usize == ap); self.fl_end(|_, f| f.dur & 15 == dur::NEXT && f.ctl as usize == ap);
        let from = self.from; self.from = 0;
        for p in from..13u8 {
            self.s.ph = p; if p == self.halt { return Err(Stop::Ask); } if self.later { self.s.quiet = 0; self.s.gen = self.s.gen.wrapping_add(1); self.later = false; } let mut prio = true;
            if from > 0 && p == from { self.prio()?; continue; } // a game set up in the middle of this step: its beginning already happened
            match p {
                ph::UNTAP => { let b = self.s.ctl[ap]; let mut keep = 0; let um = 1u64 << (Repl::Untap_ as u8 & 63); if (self.s.rmodes | self.m.offr) & um != 0 { for i in bits(self.s.tap & b & self.live()) { let save = self.rev; self.rev = Ev { r: [self.sref(i), NO, pl(ap), NO, NO], ..Ev::default() }; let go = self.replace(Repl::Untap_ as u8, &It { ctl: ap as u8, ..It::default() }); self.rev = save; if !go? { keep |= 1 << i; } } }
                    for i in bits(self.s.tap & b & self.live()) { if self.s.kw[i] & kw::NOUNTAP != 0 { keep |= 1 << i; } } // "doesn't untap during your next untap step": once
                    if keep != 0 { let m = self.m; self.tmp_end(|g, t| t.k == Tk::Kw && m.kws[t.a as usize] & kw::NOUNTAP != 0 && g.bf(t.r).map_or(false, |i| keep >> i & 1 != 0)); }
                    let un = self.s.tap & b & !keep; self.s.tap &= !un; self.s.sick &= !b; self.touch(); if self.s.modes >> (Trig::Untaps_ as u8 & 63) & 1 != 0 { for i in bits(un) { self.event(Trig::Untaps_, &Ev { r: [self.sref(i), pl(ap), NO, NO, NO], ..Ev::default() })?; } } continue; }
                ph::DRAW => { if self.s.turn == 1 { continue; } self.draw_n(ap, 1, &It { ctl: ap as u8, ..It::default() })?; }
                ph::MAIN1 => { // 714.3b: precombat main phase: a lore counter on each Saga
                    for i in bits(self.s.ctl[ap] & self.live() & self.s.saga) { if self.m.faces[self.s.face[i] as usize].saga > 0 { let r = self.sref(i); self.ctr_add(r, ck::LORE, 1, &It { ctl: ap as u8, src: pl(ap), ..It::default() })?; } } }
                ph::BEGIN => { self.s.atk = 0; self.s.blk = 0; self.s.blkd = 0; self.s.first = 0; }
                ph::ATTACK => crate::prof!(self, 5, self.attack())?,
                ph::BLOCK => { if self.s.atk == 0 { continue; } crate::prof!(self, 5, self.block())?; }
                ph::FIRST => { if self.s.atk == 0 { continue; } if !self.firsts() { continue; } prio = self.combat_damage(true)?; }
                ph::DAMAGE => { if self.s.atk == 0 { continue; } prio = crate::prof!(self, 5, self.combat_damage(false))?; }
                ph::END => { let w = self.s.warp & self.live(); self.s.warp = 0; if w != 0 && self.m.warpop != 0 { for i in bits(w) { if self.s.nst as usize + self.s.npend as usize + 1 >= NSTK { return Err(Stop::Full); } let it = It { op: self.m.warpop, src: self.sref(i), ctl: self.sctl(i) as u8, k: Ak::Trig, ..It::default() }; self.s.npend += 1; self.s.st[NSTK - self.s.npend as usize] = it; self.s.chk = true; } } }
                ph::CLEAN => { self.cleanup()?; continue; }
                _ => {}
            }
            self.event(Trig::Phase_, &Ev { r: [NO, pl(ap), NO, NO, NO], k: p as u16, ..Ev::default() })?;
            if prio { self.prio()?; }
            if self.s.pool[0] != [0; 6] || self.s.pool[1] != [0; 6] { self.s.pool = [[0; 6]; 2]; self.touch(); }
            if p == ph::ENDC { self.s.atk = 0; self.s.blk = 0; self.s.blkd = 0; self.tmp_end(|_, t| t.dur == dur::COMBAT); self.fl_end(|_, f| f.dur & 15 == dur::COMBAT); self.touch(); }
        }
        self.s.turn += 1; self.s.ap ^= 1; Ok(())
    }
    /// 514: discard to hand size, damage wears off, "until end of turn" ends. Priority only if that caused something; then cleanup again.
    fn cleanup(&mut self) -> R {
        loop {
            let ap = self.s.ap as usize; let n = self.list(zn::HAND, ap).len() as i32 - self.s.maxh[ap] as i32; let it = It { ctl: ap as u8, ..It::default() };
            if n > 0 { let mut h = List::new(); for e in self.list(zn::HAND, ap) { h.push(self.now(*e)); } let l = self.some_of(Qk::Discard, ap, &it, &h, n as usize, n as usize)?; for r in l.s() { self.discard(*r, &it)?; } }
            if self.s.dmg != [0; NS] || self.s.dth != 0 { self.s.dmg = [0; NS]; self.s.dth = 0; self.touch(); }
            let (ap, turn) = (self.s.ap, self.s.turn); self.tmp_end(|g, t| t.dur == dur::EOT || t.dur == dur::HOSTEOT || t.dur == dur::NEXTEND && t.who == ap && t.turn != turn || t.dur == dur::HOST && g.bf(t.src).is_none() || t.r.player().is_none() && !g.cur(t.r));
            self.fl_end(|_, f| matches!(f.dur & 15, dur::EOT | dur::HOSTEOT) || f.dur & 15 == dur::NEXTEND && f.ctl == ap && f.turn != turn);
            if !self.sba()? { return Ok(()); } self.prio()?;
        }
    }
    /// Priority until all players pass in a row with an empty stack (117.4). After an action the same player gets priority again; after a resolution the active player.
    pub fn prio(&mut self) -> R {
        let ap = self.s.ap as usize; let mut p = ap; let mut passes = 0;
        loop {
            #[cfg(feature = "prof")] { self.calls[2] += 1; } crate::prof!(self, 2, self.sba())?; if self.s.over != 0 { return Err(Stop::Over); }
            if self.act(p)? { passes = 0; continue; }
            passes += 1; if passes >= 2 { if self.s.nst == 0 { return Ok(()); } crate::prof!(self, 4, self.resolve())?; passes = 0; p = ap; continue; }
            p ^= 1;
        }
    }
    /// One decision at priority. A player marked quiet has nothing to do until something changes, so they pass without a list.
    fn act(&mut self, p: usize) -> R<bool> {
        let main = self.s.ap as usize == p && self.s.nst == 0 && (self.s.ph == ph::MAIN1 || self.s.ph == ph::MAIN2); let bit = 1u8 << (p + if main { 2 } else { 0 });
        self.s.prio += 1; if self.s.prio > 20000 { return Err(crate::state::bug()); } if self.fast && self.s.quiet & bit != 0 { return Ok(false); }
        #[cfg(feature = "prof")] { self.calls[0] += 1; } let n = crate::prof!(self, 0, self.legal(p)); if n == 0 { self.s.quiet |= bit | 1 << p; return Ok(false); }
        let it = It { ctl: p as u8, ..It::default() };
        let k = self.pick(Qk::Act, p, &it, &IDX[..n + 1])?; if k == 0 { return Ok(false); } let a = self.acts[p][k - 1]; crate::prof!(self, 3, self.take(p, a))
    }

    /// State-based actions until none apply, then waiting triggers onto the stack (704.3). True if anything happened.
    #[inline(always)] pub fn sba(&mut self) -> R<bool> { if !self.s.chk && !self.s.dirty && self.s.npend == 0 { return Ok(false); } self.sba1() } // the common nothing-to-do case without a call
    #[inline(never)] fn sba1(&mut self) -> R<bool> {
        let mut any = false; let it = It::default();
        for _ in 0..20 {
            if self.s.dirty { self.derive(); } self.s.chk = false;
            let mut lose = self.s.lost; for p in 0..2 { if self.s.life[p] <= 0 || self.s.poison[p] >= 10 { lose |= 1 << p; } } if lose != 0 { self.s.over = match lose { 1 => 2, 2 => 1, _ => 3 }; return Ok(true); }
            let mut done = false; while self.s.ntz > 0 { self.s.ntz -= 1; let e = self.s.tz[self.s.ntz as usize]; if self.s.zone[e as usize] != zn::BF { self.cease(e); } done = true; }
            let live = self.live(); let s = &self.s; let cre = s.ty[0] & live; let (mut die, mut kill, mut gy) = (0u64, 0u64, 0u64);
            // toughness 0 or less, lethal damage (or deathtouch damage) and not indestructible: compares over all 64 slots (AVX-512)
            #[cfg(all(target_arch = "x86_64", not(feature = "scalar")))] unsafe { use core::arch::x86_64::*; let z = _mm512_setzero_si512(); let mut ind = 0u64;
                for k in [0usize, 32] { let tf = _mm512_loadu_si512(s.tf.as_ptr().add(k) as *const _); let dm = _mm512_loadu_si512(s.dmg.as_ptr().add(k) as *const _);
                    die |= (_mm512_cmple_epi16_mask(tf, z) as u64) << k; kill |= ((_mm512_cmpge_epi16_mask(dm, tf) | _mm512_cmpgt_epi16_mask(dm, z) & (s.dth >> k) as u32) as u64) << k; }
                for k in 0..8 { ind |= (_mm512_test_epi64_mask(_mm512_loadu_si512(s.kw.as_ptr().add(8 * k) as *const _), _mm512_set1_epi64(kw::INDESTRUCTIBLE as i64)) as u64) << (8 * k); }
                die &= cre; kill &= cre & !die & !ind; }
            #[cfg(not(all(target_arch = "x86_64", not(feature = "scalar"))))] { let mut ind = 0u64; for i in 0..NS { let (tf, dm) = (s.tf[i], s.dmg[i]); if tf <= 0 { die |= 1 << i; } if dm >= tf || dm > 0 && s.dth >> i & 1 != 0 { kill |= 1 << i; } if s.kw[i] & kw::INDESTRUCTIBLE != 0 { ind |= 1 << i; } } die &= cre; kill &= cre & !die & !ind; }
            for i in bits(s.ty[6] & live & !die) { if self.ctrn(self.sref(i), ck::LOYALTY) <= 0 { gy |= 1 << i; } }
            // 714.4: a Saga with lore counters up to its final chapter and no chapter ability on the stack is sacrificed
            let mut sac = 0u64; for i in bits(live & s.saga) { let n = self.m.faces[s.face[i] as usize].saga; if n > 0 && self.ctrn(self.sref(i), ck::LORE) >= n as i32 && !s.st[..s.nst as usize].iter().any(|x| x.k == Ak::Trig && x.src == self.sref(i)) && s.st[NSTK - s.npend as usize..].iter().all(|x| x.src != self.sref(i)) { sac |= 1 << i; } }
            #[cfg(all(target_arch = "x86_64", not(feature = "scalar")))] let atm = unsafe { use core::arch::x86_64::*; let m = _mm512_set1_epi16(0xff); (_mm512_test_epi16_mask(_mm512_loadu_si512(s.att.as_ptr() as *const _), m) as u64) | (_mm512_test_epi16_mask(_mm512_loadu_si512(s.att.as_ptr().add(32) as *const _), m) as u64) << 32 }; 
            #[cfg(not(all(target_arch = "x86_64", not(feature = "scalar"))))] let atm = { let mut m = 0u64; for i in 0..NS { if s.att[i].e != 0 { m |= 1 << i; } } m }; // slots attached to something
            let mut unatt = 0u64; for i in bits(live & atm) { let a = s.att[i]; if !a.some() { continue; } let f = &self.m.faces[s.face[i] as usize]; let host_ok = a.player().is_some() || self.bf(a).is_some();
                if f.enchant != 0 { if !host_ok || !self.is(f.enchant, a, &self.ctx(0, self.sref(i), self.sctl(i), 0)) || !self.attach_ok(self.sref(i), a) { gy |= 1 << i; } } else if !host_ok || !self.attach_ok(self.sref(i), a) || s.ty[0] >> i & 1 != 0 || s.types[i] & ty::ARTIFACT != 0 && self.bf(a).map_or(true, |j| s.ty[0] >> j & 1 == 0) { unatt |= 1 << i; } }
            for p in 0..2 { let leg = s.ty[9] & s.ctl[p] & live & !die & !kill & !gy; if leg.count_ones() > 1 { for i in bits(leg) { let same = bits(leg).filter(|j| self.m.faces[s.face[*j] as usize].name == self.m.faces[s.face[i] as usize].name).fold(0u64, |m, j| m | 1 << j); if same.count_ones() > 1 && same.trailing_zeros() as usize == i { gy |= same & !(1u64 << (63 - same.leading_zeros())); } } } }
            for i in bits(unatt) { self.s.att[i] = NO; done = true; }
            if die | kill | gy | sac == 0 { if done { any = true; continue; } break; }
            for i in bits(sac) { let r = self.sref(i); self.sac(r, &it)?; }
            any = true; for i in bits(die | gy) { self.mv(self.sref(i), zn::GY, &it)?; } for i in bits(kill) { self.destroy(self.sref(i), true, &it)?; } self.flush_cz()?;
        }
        if self.s.npend > 0 { self.put_pending()?; any = true; } Ok(any)
    }

    // ---- combat
    fn can_attack(&self, i: usize) -> bool { let s = &self.s; s.tap >> i & 1 == 0 && (s.sick >> i & 1 == 0 || s.hst >> i & 1 != 0) && s.kw[i] & (kw::DEFENDER | kw::NOATTACK) == 0 }
    /// 508: each creature that can attack is asked; it attacks the opponent or one of their planeswalkers.
    fn attack(&mut self) -> R {
        if self.s.dirty { self.derive(); } let ap = self.s.ap as usize; let can = self.s.ty[0] & self.s.ctl[ap] & self.live(); let mut o = [0u16; 9]; o[1] = pl(ap ^ 1).u(); let mut n = 2;
        for i in bits(self.s.ty[6] & self.s.ctl[ap ^ 1] & self.live()) { if n < 9 { o[n] = self.sref(i).u(); n += 1; } }
        for i in bits(can) { if !self.can_attack(i) { continue; } let mut oi = [0u16; 9]; let mut ni = 1; for &d in &o[1..n] { if self.attack_ok(i, Ref::of(d)) { oi[ni] = d; ni += 1; } } if ni == 1 { continue; } let it = self.ctx(0, self.sref(i), ap, 0); let k = if self.must_attack(i) { 1 + self.pick(Qk::Attack, ap, &it, &oi[1..ni])? } else { self.pick(Qk::Attack, ap, &it, &oi[..ni])? }; if k > 0 { self.s.atk |= 1 << i; self.s.dfn[i] = Ref::of(oi[k]); } }
        self.attack_costs(ap)?; let atk = self.s.atk; if atk == 0 { return Ok(()); } for i in bits(atk) { if self.s.kw[i] & kw::VIGILANCE == 0 { self.s.tap |= 1 << i; } } self.touch();
        let alone = if atk.count_ones() == 1 { evf::ALONE } else { 0 };
        for i in bits(atk) { let d = self.s.dfn[i]; self.event(Trig::Attacks_, &Ev { r: [self.sref(i), pl(ap), d, NO, NO], flags: alone, ..Ev::default() })?; }
        self.event(Trig::AttackersDeclared_, &Ev { r: [NO, pl(ap), pl(ap ^ 1), NO, NO], n: atk.count_ones() as i16, ..Ev::default() })
    }
    /// "Can't attack unless its controller pays": asked for each attacker and each such static (Forge payCombatCost). Unpaid attackers are removed.
    fn attack_costs(&mut self, ap: usize) -> R {
        let m = self.m; let cm = Stat::CantAttackUnless_ as u8; if self.s.smodes >> (cm & 63) & 1 == 0 { return Ok(()); }
        for i in bits(self.s.atk) { let me = It { src: self.sref(i), id: self.sref(i), ctl: ap as u8, ..It::default() };
            for j in bits(self.s.sta & self.live()) { let f = &m.faces[self.s.face[j] as usize]; for ab in f.abils.at..f.abils.at + f.abils.n { let a = &m.abils[ab as usize]; if a.k != Ak::Stat || a.mode != cm || self.s.atk >> i & 1 == 0 { continue; }
                let x = self.ctx(ab, self.sref(j), self.sctl(j), 0); if a.flags & af::COND != 0 && !self.req(a.params, &x) { continue; }
                if !m.get(a.params, K::ValidCard_).map_or(true, |s| self.is(s, self.sref(i), &x)) || !m.get(a.params, K::Target_).map_or(true, |s| self.is(s, self.s.dfn[i], &x)) { continue; }
                let Some(c) = m.get(a.params, K::Cost_) else { continue }; let c = m.li(c); let c = Span { at: c[0], n: c[1] };
                if !(self.can_cost(c, &me, ap) && self.yes(Qk::PayUnless, ap, &me)? && self.pay_cost(c, &me, ap)?) { self.s.atk &= !(1 << i); self.s.dfn[i] = NO; } } } }
        Ok(())
    }
    fn can_block(&self, b: usize, a: usize) -> bool {
        let s = &self.s; let (ka, kb) = (s.kw[a], s.kw[b]); if ka & kw::UNBLOCKABLE != 0 { return false; }
        if ka & kw::FLYING != 0 && kb & (kw::FLYING | kw::REACH) == 0 { return false; } if (ka ^ kb) & kw::SHADOW != 0 { return false; } if ka & kw::HORSEMANSHIP != 0 && kb & kw::HORSEMANSHIP == 0 { return false; }
        if ka & kw::FEAR != 0 && s.types[b] & ty::ARTIFACT == 0 && s.color[b] & 4 == 0 { return false; } if ka & kw::INTIMIDATE != 0 && s.types[b] & ty::ARTIFACT == 0 && s.color[b] & s.color[a] == 0 { return false; }
        if ka & kw::SKULK != 0 && s.pw[b] > s.pw[a] { return false; } true
    }
    /// 509: each untapped creature of the defender may block one attacker. An attacker with menace blocked by only one creature is not blocked by it.
    fn block(&mut self) -> R {
        if self.s.dirty { self.derive(); } let d = self.s.ap as usize ^ 1; let atk = self.s.atk & self.live(); let can = self.s.ty[0] & self.s.ctl[d] & self.live() & !self.s.tap;
        for b in bits(can) { if self.s.kw[b] & kw::NOBLOCK != 0 { continue; } let mut o = [0u16; 65]; let mut n = 1; for a in bits(atk) { if self.can_block(b, a) && self.block_ok(b, a) { o[n] = a as u16 + 1; n += 1; } } if n == 1 { continue; }
            let it = self.ctx(0, self.sref(b), d, 0); let k = self.pick(Qk::Block, d, &it, &o[..n])?; if k > 0 { let a = o[k] as usize - 1; self.s.blk |= 1 << b; self.s.bof[b] = a as u8; self.s.blkd |= 1 << a; } }
        for a in bits(self.s.blkd & atk) { if self.s.kw[a] & kw::MENACE != 0 { let by = bits(self.s.blk).filter(|b| self.s.bof[*b] as usize == a).fold(0u64, |m, b| m | 1 << b); if by.count_ones() == 1 { self.s.blk &= !by; self.s.blkd &= !(1 << a); } } }
        for a in bits(atk & !self.s.blkd) { self.event(Trig::AttackerUnblocked_, &Ev { r: [self.sref(a), pl(d ^ 1), self.s.dfn[a], NO, NO], ..Ev::default() })?; }
        if self.s.blk == 0 { return Ok(()); } self.touch();
        for b in bits(self.s.blk) { let a = self.s.bof[b] as usize; self.event(Trig::Blocks_, &Ev { r: [self.sref(a), pl(d), NO, self.sref(b), NO], ..Ev::default() })?; }
        for b in bits(self.s.blk) { let a = self.s.bof[b] as usize; self.event(Trig::AttackerBlockedByCreature_, &Ev { r: [self.sref(a), pl(d ^ 1), NO, self.sref(b), NO], ..Ev::default() })?; }
        for a in bits(self.s.blkd & atk) { let b = bits(self.s.blk).find(|b| self.s.bof[*b] as usize == a).unwrap_or(0); self.event(Trig::AttackerBlocked_, &Ev { r: [self.sref(a), pl(d ^ 1), NO, self.sref(b), NO], ..Ev::default() })?; }
        Ok(())
    }
    fn firsts(&self) -> bool { let c = (self.s.atk | self.s.blk) & self.live(); bits(c).any(|i| self.s.kw[i] & (kw::FIRST | kw::DOUBLE) != 0) }
    /// 510: all combat damage of a step, assigned first and then dealt at once. False if nothing was assigned, so the step has no priority.
    fn combat_damage(&mut self, first: bool) -> R<bool> {
        if self.s.dirty { self.derive(); } let live = self.live();
        // a replay asks how each attacker divides its damage among its blockers (as Forge's player chose); rollouts do not ask
        let mut asg = [(0u8, 0u8, 0i32); 64]; let mut na = 0;
        if self.script { for a in bits(self.s.atk & live) { let k = self.s.kw[a] & (kw::FIRST | kw::DOUBLE); if !(if first { k != 0 } else { self.s.first >> a & 1 == 0 || self.s.kw[a] & kw::DOUBLE != 0 }) { continue; } let mut left = self.s.pw[a] as i32; let by = Vec64::of(bits(self.s.blk & live).filter(|b| self.s.bof[*b] as usize == a)); if by.n < 2 && self.s.kw[a] & kw::TRAMPLE == 0 { continue; }
            for &b in by.s() { if left <= 0 || na == 64 { break; } let it = It { src: self.sref(a), ctl: self.sctl(a) as u8, t: [self.sref(b as usize), NO, NO, NO, NO, NO, NO], nt: 1, ..It::default() }; let v = self.num(Qk::Damage, self.sctl(a), &it, 0, left)?; asg[na] = (a as u8, b, v); na += 1; left -= v; } } }
        let s = &self.s;
        let deals = |i: usize| { let k = s.kw[i] & (kw::FIRST | kw::DOUBLE); if first { k != 0 } else { s.first >> i & 1 == 0 || s.kw[i] & kw::DOUBLE != 0 } };
        let mut hit = [(0u8, NO, 0i32); 96]; let mut n = 0; let mut dealt = 0u64;
        for a in bits(s.atk & live) { if !deals(a) { continue; } let mut left = s.pw[a] as i32; if left <= 0 { continue; } dealt |= 1 << a;
            let by: Vec64 = Vec64::of(bits(s.blk & live).filter(|b| s.bof[*b] as usize == a));
            if s.blkd >> a & 1 == 0 || by.n == 0 { if s.blkd >> a & 1 == 0 || s.kw[a] & kw::TRAMPLE != 0 { hit[n] = (a as u8, s.dfn[a], left); n += 1; } continue; }
            // 510.1c: damage is divided freely among blockers. Rollouts give each blocker lethal damage in order; a replay asks, as Forge's player chose.
            for (k, &b) in by.s().iter().enumerate() { let b = b as usize; let lethal = if s.kw[a] & kw::DEATHTOUCH != 0 { 1 } else { (s.tf[b] - s.dmg[b]).max(0) as i32 }; let last = k + 1 == by.n; let give = if self.script && !(last && s.kw[a] & kw::TRAMPLE == 0) { asg[..na].iter().find(|x| x.0 as usize == a && x.1 as usize == b).map_or(0, |x| x.2).min(left) } else if last && s.kw[a] & kw::TRAMPLE == 0 { left } else { lethal.min(left) }; if give > 0 { hit[n] = (a as u8, self.sref(b), give); n += 1; left -= give; } if left == 0 { break; } }
            if left > 0 && s.kw[a] & kw::TRAMPLE != 0 { hit[n] = (a as u8, s.dfn[a], left); n += 1; } }
        for b in bits(s.blk & live) { if !deals(b) { continue; } let a = s.bof[b] as usize; dealt |= 1 << b; if s.pw[b] > 0 && live >> a & 1 != 0 && n < 96 { hit[n] = (b as u8, self.sref(a), s.pw[b] as i32); n += 1; } }
        if first { self.s.first |= dealt; } if n == 0 { return Ok(false); }
        let it = It::default(); let (mut ts, mut nts) = ([(NO, 0i32); 24], 0); let (mut ss, mut nss) = ([(NO, 0i32); 24], 0);
        for (i, t, d) in &hit[..n] { let src = self.sref(*i as usize); let t = if let Some(p) = t.player() { pl(p) } else if t.e < 3 { pl(self.s.ap as usize ^ 1) } else { *t }; let dealt = self.damage(src, t, *d, true, &It { src, ctl: self.ctl(src) as u8, ..it })?; if dealt > 0 { match ts[..nts].iter().position(|x| x.0 == t) { Some(k) => ts[k].1 += dealt, None if nts < 24 => { ts[nts] = (t, dealt); nts += 1; } _ => {} } match ss[..nss].iter().position(|x| x.0 == src) { Some(k) => ss[k].1 += dealt, None if nss < 24 => { ss[nss] = (src, dealt); nss += 1; } _ => {} } } }
        // once for each object or player dealt damage, and once for each source, with all of this step's sources and targets (Forge DamageDoneOnce, DamageDealtOnce)
        self.ndsrc = nss.min(16); for k in 0..self.ndsrc { self.dsrc[k] = ss[k].0; } self.ndtgt = nts.min(16); for k in 0..self.ndtgt { self.dtgt[k] = ts[k].0; }
        for k in 0..nts { self.event(Trig::DamageDoneOnce_, &Ev { r: [ts[k].0, NO, ts[k].0, NO, NO], n: ts[k].1 as i16, flags: evf::COMBAT, ..Ev::default() })?; }
        for k in 0..nss { self.event(Trig::DamageDealtOnce_, &Ev { r: [NO, NO, NO, ss[k].0, NO], n: ss[k].1 as i16, flags: evf::COMBAT, ..Ev::default() })?; } self.ndsrc = 0; self.ndtgt = 0;
        Ok(true)
    }
}
/// Up to 64 slot numbers, on the stack.
struct Vec64 { n: usize, v: [u8; 64] }
impl Vec64 { fn of(it: impl Iterator<Item = usize>) -> Vec64 { let mut x = Vec64 { n: 0, v: [0; 64] }; for i in it { x.v[x.n] = i as u8; x.n += 1; } x } fn s(&self) -> &[u8] { &self.v[..self.n] } }
/// 0, 1, 2 ...: the options of a choice among actions.
const IDX: [u16; NLIST + 1] = { let mut o = [0u16; NLIST + 1]; let mut k = 0; while k <= NLIST { o[k] = k as u16; k += 1; } o };
