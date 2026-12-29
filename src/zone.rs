// Moving objects between zones, and the basic changes effects are made of: draws, life, damage, counters, tokens, effects with an end.
// Every change that can make an action legal calls touch() or dirt() (state.rs).
use crate::{ir::*, state::*};
impl<'m> G<'m> {
    /// Move an object to its owner's zone (top of a library), under its owner's control if it enters the battlefield. Returns what it became, NO if it was gone or the move was replaced.
    pub fn mv(&mut self, r: Ref, to: u8, cause: &It) -> R<Ref> { let p = self.s.own[r.e as usize] as usize; self.mv_at(r, to, usize::MAX, p, cause) }
    /// `pos` in a library: 0 bottom, usize::MAX top, anything else a random place among the unknown cards. `p` controls it on the battlefield.
    pub fn mv_at(&mut self, r: Ref, to: u8, pos: usize, p: usize, cause: &It) -> R<Ref> {
        if r.e < 3 || !self.cur(r) { return Ok(NO); }
        let from = self.s.zone[r.e as usize]; let bm = 1u64 << (Repl::Moved_ as u8 & 63);
        let to = if to == zn::GY && from == zn::BF && self.s.ntmp != 0 && self.s.tmp[..self.s.ntmp as usize].iter().any(|t| t.k == Tk::DieExile && t.r == r) { zn::EXILE } else { to };
        if self.s.rmodes & bm != 0 || self.m.offr & bm != 0 || to == zn::BF && self.fc(r).flags & ff::ETB != 0 {
            let save = self.rev; self.rev = Ev { r: [r, cause.src, pl(p), NO, NO], from, to, ..Ev::default() };
            let go = self.replace(Repl::Moved_ as u8, cause); self.rev = save;
            if !go? { self.netbc = 0; self.etbtap = false; self.etbface = 0; return Ok(NO); }
        }
        self.mv_raw(r, from, to, pos, p, cause)
    }
    /// The move itself, after replacements.
    pub fn mv_raw(&mut self, r: Ref, from: u8, to: u8, pos: usize, p: usize, cause: &It) -> R<Ref> {
        let e = r.e as usize; let own = self.s.own[e] as usize; let mut slot = NOS as u8;
        match from { zn::BF => { if let Some(i) = self.bf(r) { slot = i as u8; self.leave(i); } } zn::STACK => { if let Some(k) = self.on_stack(r) { self.unstack(k); } } zn::LIB | zn::HAND | zn::GY | zn::EXILE => self.zdel(from, own, r.e), _ => {} }
        if (self.s.nmv as usize) < self.s.mvlog.len() { self.s.mvlog[self.s.nmv as usize] = (r.e, from << 4 | to); self.s.nmv += 1; }
        self.s.zcc[e] = self.s.zcc[e].wrapping_add(1); self.s.zone[e] = to; let nr = self.now(r.e);
        match to {
            zn::BF => { for k in 0..self.s.nrel as usize { if self.s.rels[k].h == r { self.s.rels[k].h = nr; } } self.enter(r.e, p)?; if self.m.faces[self.s.face[self.s.slot[e] as usize] as usize].saga > 0 { self.ctr_add(nr, ck::LORE, 1, cause)?; } } // choices made as it entered stay with it (400.7)
            zn::LIB => { let n = self.s.zn[own][0] as usize; let (kb, kn) = (self.s.kb[own] as usize, self.s.kn[own] as usize); let at = if pos == usize::MAX { n } else if pos == 0 { 0 } else { kb + self.rnd(n - kn - kb + 1) }; self.zadd(zn::LIB, own, r.e, at)?; if pos == usize::MAX { self.s.kn[own] += 1; } else if pos == 0 { self.s.kb[own] += 1; } }
            zn::HAND | zn::GY | zn::EXILE => self.zadd(to, own, r.e, usize::MAX)?,
            _ => {}
        }
        if to != zn::BF && (self.s.etok[e / 64] >> (e % 64) & 1 != 0 || self.m.faces[self.s.ef[e] as usize].flags & ff::TOKEN != 0) { if (self.s.ntz as usize) < 8 { self.s.tz[self.s.ntz as usize] = r.e; self.s.ntz += 1; } else { self.cease(r.e); } }
        if from == zn::BF { self.dirt(); } else { self.touch(); self.s.chk = true; } // enter() already rebuilt
        let z = Zc { old: r, new: nr, from, to, slot, own: own as u8, cause: cause.src }; if (self.s.modes | self.m.offt) >> (Trig::ChangesZoneAll_ as u8 & 63) & 1 != 0 && self.nev < NLIST { self.evq[self.nev] = z; self.nev += 1; }
        self.cz(z, cause)?;
        Ok(nr)
    }
    /// A token outside the battlefield stops existing (704.5d).
    pub fn cease(&mut self, e: E) { let z = self.s.zone[e as usize]; if z <= zn::EXILE && z != zn::BF { self.zdel(z, self.s.own[e as usize] as usize, e); } self.s.zone[e as usize] = zn::NONE; self.s.zcc[e as usize] = self.s.zcc[e as usize].wrapping_add(1); }
    fn leave(&mut self, i: usize) { let b: B = 1 << i; let s = &mut self.s; if s.ctl[1] & b != 0 { s.bctl |= b } else { s.bctl &= !b } s.ctl[0] &= !b; s.ctl[1] &= !b; s.tap &= !b; s.sick &= !b; s.atk &= !b; s.blk &= !b; s.blkd &= !b; s.fd &= !b; s.phased &= !b; s.dth &= !b; s.left |= b; }
    /// A new object on the battlefield in the next free slot after the last one used, so a slot that was just left keeps its last known information longest.
    fn enter(&mut self, e: E, p: usize) -> R<usize> {
        let all = self.s.ctl[0] | self.s.ctl[1]; if all == !0 { return Err(Stop::Full); } let was = self.s.dirty;
        let s = &mut self.s; let r = s.rot as u32 & 63; let i = (((!all).rotate_right(r).trailing_zeros() + r) & 63) as usize; s.rot = (i as u8 + 1) & 63; let b: B = 1 << i; let ei = e as usize;
        s.ent[i] = e; s.sz[i] = s.zcc[ei]; s.slot[ei] = i as u8; s.face[i] = if self.etbface != 0 { self.etbface } else { s.ef[ei] }; self.etbface = 0; s.ts = s.ts.wrapping_add(1); s.tss[i] = s.ts; s.tin[i] = s.turn;
        s.ctl[p] |= b; if p == 1 { s.bctl |= b } else { s.bctl &= !b } s.sick |= b; s.p1[i] = 0; s.dmg[i] = 0; s.att[i] = NO; s.dfn[i] = NO; s.bof[i] = 0; s.left &= !b; s.first &= !b; s.dth &= !b;
        s.xp[i] = self.etbx; s.kk[i] = self.etbk; self.etbx = 0; self.etbk = 0;
        let f = &self.m.faces[s.ef[ei] as usize]; if f.flags & ff::TOKEN != 0 || s.etok[ei / 64] >> (ei % 64) & 1 != 0 { s.tok |= b } else { s.tok &= !b } if self.etbtap { s.tap |= b; self.etbtap = false; } else { s.tap &= !b; } if self.etbdown { s.fd |= b; self.etbdown = false; } else { s.fd &= !b; }
        let r = self.now(e); if f.loyalty > 0 { self.ctr_put(r, ck::LOYALTY, f.loyalty as i32); }
        for k in 0..self.netbc { let (c, n) = self.etbc[k]; self.ctr_put(r, c, n as i32); } self.netbc = 0;
        if was || !self.derive_slot(i) { self.derive(); } Ok(i)
    }
    /// Put a new object onto the battlefield with no events: for setting up a board.
    pub fn place(&mut self, e: E, p: usize, tapped: bool, sick: bool) -> R<usize> { self.s.zone[e as usize] = zn::BF; self.etbtap = tapped; let i = self.enter(e, p)?; if !sick { self.s.sick &= !(1 << i); } Ok(i) }
    pub fn unstack(&mut self, k: usize) { let n = self.s.nst as usize; self.s.st.copy_within(k + 1..n, k); self.s.nst -= 1; self.touch(); }

    // ---- libraries. Unordered until a card is seen: the top `kn` and bottom `kb` cards are known, the rest is in no order.
    /// Make the top n cards known. Each new one is taken at random from the unknown cards (or asked, when replaying).
    pub fn know(&mut self, p: usize, n: usize) -> R {
        let a = self.zbase(zn::LIB, p); let len = self.s.zn[p][0] as usize; let n = n.min(len);
        while (self.s.kn[p] as usize) < n { let (lo, hi) = (self.s.kb[p] as usize, len - self.s.kn[p] as usize); if hi == lo { self.s.kb[p] -= 1; self.s.kn[p] += 1; continue; }
            let j = if self.script { let mut o = [0u16; 128]; for k in lo..hi { o[k - lo] = self.s.zs[a + k] as u16; } lo + self.pick(Qk::Top, p, &It { ctl: p as u8, ..It::default() }, &o[..hi - lo])? } else { lo + self.rnd(hi - lo) };
            self.s.zs.swap(a + j, a + hi - 1); self.s.kn[p] += 1; }
        Ok(())
    }
    /// The top n cards of p's library, top first.
    pub fn top(&mut self, p: usize, n: usize) -> R<List> { self.know(p, n)?; let mut l = List::new(); let v = self.list(zn::LIB, p); for e in v.iter().rev().take(n) { l.push(Ref { e: *e, z: self.s.zcc[*e as usize] }); } Ok(l) }
    pub fn shuffle(&mut self, p: usize) { self.s.kn[p] = 0; self.s.kb[p] = 0; self.touch(); }
    /// Draw n cards: one event that replacements of drawing (DrawCards) see first.
    pub fn draw_n(&mut self, p: usize, n: i32, it: &It) -> R { if n <= 0 || self.draw_replaced(p, n, it)? { return Ok(()); } for _ in 0..n { self.draw(p, it)?; } Ok(()) }
    /// True if a replacement of drawing n cards did something else instead (it may have drawn itself).
    pub fn draw_replaced(&mut self, p: usize, n: i32, it: &It) -> R<bool> { let bm = 1u64 << (Repl::DrawCards_ as u8 & 63); if (self.s.rmodes | self.m.offr) & bm == 0 { return Ok(false); } let save = self.rev; self.rev = Ev { r: [NO, pl(p), NO, it.src, NO], n: n as i16, ..Ev::default() }; let go = self.replace(Repl::DrawCards_ as u8, it); self.rev = save; Ok(!go?) }
    /// Drawing from an empty library loses the game at the next check (704.5b).
    pub fn draw(&mut self, p: usize, it: &It) -> R<Ref> {
        if self.s.zn[p][0] == 0 { self.s.lost |= 1 << p; self.s.chk = true; return Ok(NO); }
        let r = self.top(p, 1)?.v[0]; let r = self.mv(r, zn::HAND, it)?; self.s.drawn[p] = self.s.drawn[p].saturating_add(1);
        self.event(Trig::Drawn_, &Ev { r: [r, pl(p), NO, it.src, NO], n: self.s.drawn[p] as i16, ..Ev::default() })?; Ok(r)
    }
    pub fn mill(&mut self, p: usize, n: usize, it: &It) -> R<List> { let l = self.top(p, n)?; let mut out = List::new(); for r in l.s() { let x = self.mv(*r, zn::GY, it)?; if x.some() { out.push(x); } } Ok(out) }
    pub fn discard(&mut self, r: Ref, it: &It) -> R<Ref> { let p = self.s.own[r.e as usize] as usize; self.discarding = true; let x = self.mv(r, zn::GY, it); self.discarding = false; let x = x?; if x.some() { self.event(Trig::Discarded_, &Ev { r: [r, pl(p), NO, it.src, x], ..Ev::default() })?; } Ok(x) }
    pub fn sac(&mut self, r: Ref, it: &It) -> R<Ref> { if self.bf(r).is_none() { return Ok(NO); } let p = self.ctl(r); self.s.sacd[p] = self.s.sacd[p].saturating_add(1); let x = self.mv(r, zn::GY, it)?; self.event(Trig::Sacrificed_, &Ev { r: [r, pl(p), NO, it.src, x], ..Ev::default() })?; Ok(x) }
    /// False if it was indestructible or the move was replaced.
    pub fn destroy(&mut self, r: Ref, regen: bool, it: &It) -> R<bool> { let Some(i) = self.bf(r) else { return Ok(false) }; if self.s.kw[i] & kw::INDESTRUCTIBLE != 0 { return Ok(false); }
        // 701.19c: a regeneration shield taps it, removes its damage and takes it out of combat instead
        if regen && self.s.kw[i] & kw::NOREGEN == 0 { if let Some(k) = (0..self.s.ntmp as usize).find(|k| self.s.tmp[*k].k == Tk::Regen && self.s.tmp[*k].r == r) { let n = self.s.ntmp as usize; self.s.tmp.copy_within(k + 1..n, k); self.s.ntmp -= 1; let b: B = 1 << i; self.s.tap |= b; self.s.dmg[i] = 0; self.s.dth &= !b; self.s.atk &= !b; self.s.blk &= !b; self.dirt(); return Ok(false); } } Ok(self.mv(r, zn::GY, it)?.some()) }
    pub fn tap(&mut self, r: Ref, it: &It) -> R<bool> { let Some(i) = self.bf(r) else { return Ok(false) }; if self.s.tap >> i & 1 != 0 { return Ok(false); } self.s.tap |= 1 << i; self.touch(); self.event(Trig::Taps_, &Ev { r: [r, pl(self.sctl(i)), NO, it.src, NO], ..Ev::default() })?; Ok(true) }
    pub fn untap(&mut self, r: Ref) -> bool { let Some(i) = self.bf(r) else { return false }; if self.s.tap >> i & 1 == 0 { return false; } self.s.tap &= !(1 << i); self.touch(); if self.s.modes >> (Trig::Untaps_ as u8 & 63) & 1 != 0 { let _ = self.event(Trig::Untaps_, &Ev { r: [r, pl(self.sctl(i)), NO, NO, NO], ..Ev::default() }); } true }

    // ---- life and damage
    pub fn gain(&mut self, p: usize, n: i32, it: &It) -> R { if n <= 0 || self.stat_any(Stat::CantGainLife_, |g, j, x| g.sp(j, K::ValidPlayer_).map_or(true, |s| g.is(s, pl(p), x))) { return Ok(()); } self.s.life[p] = (self.s.life[p] as i32 + n).min(i16::MAX as i32) as i16; self.s.gained[p] = self.s.gained[p].saturating_add(n as i16); self.touch(); self.event(Trig::LifeGained_, &Ev { r: [NO, pl(p), NO, it.src, NO], n: n as i16, ..Ev::default() }) }
    pub fn lose(&mut self, p: usize, n: i32) -> R<i32> { if n <= 0 { return Ok(0); } self.s.chk = true; self.s.life[p] = (self.s.life[p] as i32 - n).max(i16::MIN as i32) as i16; self.s.lostl[p] = self.s.lostl[p].saturating_add(n as i16); self.touch(); self.event(Trig::LifeLost_, &Ev { r: [NO, pl(p), NO, NO, NO], n: n as i16, ..Ev::default() })?; Ok(n) }
    /// Damage from `src` to a player or a permanent. Returns the damage dealt after replacement and prevention.
    pub fn damage(&mut self, src: Ref, t: Ref, n: i32, combat: bool, it: &It) -> R<i32> {
        if n <= 0 { return Ok(0); } let mut n = n; let bm = 1u64 << (Repl::DamageDone_ as u8 & 63);
        if self.s.rmodes & bm != 0 || self.m.offr & bm != 0 { let save = self.rev; self.rev = Ev { r: [t, NO, NO, src, NO], n: n as i16, flags: if combat { evf::COMBAT } else { 0 }, ..Ev::default() }; let go = self.replace(Repl::DamageDone_ as u8, it); n = self.rev.n as i32; self.rev = save; if !go? || n <= 0 { return Ok(0); } }
        // prevention shields on the target take damage first (615)
        let mut k = if self.s.ntmp != 0 && self.stat_any(Stat::CantPreventDamage_, |_, _, _| true) { usize::MAX } else { 0 }; while k < self.s.ntmp as usize && n > 0 { let x = self.s.tmp[k]; if x.k == Tk::Prevent && x.r == t { let c = n.min(x.a as i32); n -= c; self.s.tmp[k].a -= c as i16; if self.s.tmp[k].a <= 0 { let m = self.s.ntmp as usize; self.s.tmp.copy_within(k + 1..m, k); self.s.ntmp -= 1; continue; } } k += 1; } if n <= 0 { return Ok(0); }
        let k = self.kwo(src); let sc = self.ctl(src);
        if let Some(p) = t.player() { if k & kw::INFECT != 0 { self.s.poison[p] = self.s.poison[p].saturating_add(n.min(255) as u8); } else { self.lose(p, n)?; } }
        else if let Some(i) = self.bf(t) {
            let ty = self.s.types[i]; if ty & ty::PLANESWALKER != 0 { self.ctr_sub(t, ck::LOYALTY, n); } if ty & ty::BATTLE != 0 { self.ctr_sub(t, ck::DEFENSE, n); }
            if ty & ty::CREATURE != 0 { if k & (kw::INFECT | kw::WITHER) != 0 { self.ctr_put(t, ck::M1, n); } else { self.s.dmg[i] = self.s.dmg[i].saturating_add(n as i16); } if k & kw::DEATHTOUCH != 0 { self.s.dth |= 1 << i; } }
        } else { return Ok(0); }
        self.s.chk = true; self.touch(); if k & kw::LIFELINK != 0 { self.gain(sc, n, it)?; }
        self.event(Trig::DamageDone_, &Ev { r: [t, pl(sc), t, src, NO], n: n as i16, flags: if combat { evf::COMBAT } else { 0 }, ..Ev::default() })?; Ok(n)
    }

    // ---- counters. +1/+1 and -1/-1 on a permanent are one net number in its slot; poison and energy are per player; the rest are a list.
    /// Put counters without events: on entering, and the core's own bookkeeping.
    pub fn ctr_put(&mut self, r: Ref, k: u8, n: i32) {
        if n <= 0 { return; } if let Some(p) = r.player() { match k { ck::POISON => self.s.poison[p] = self.s.poison[p].saturating_add(n.min(255) as u8), ck::ENERGY => self.s.energy[p] = self.s.energy[p].saturating_add(n.min(255) as u8), _ => self.ctr_list(r, k, n) } self.touch(); self.s.chk = true; return; }
        if let Some(i) = self.lki(r).checked_sub(0).filter(|i| *i != NOS && self.cur(r)) { if k == ck::P1 || k == ck::M1 { let d = if k == ck::P1 { n } else { -n }; self.s.p1[i] = (self.s.p1[i] as i32 + d).clamp(-127, 127) as i8; self.dirt(); return; } }
        self.ctr_list(r, k, n); self.dirt();
    }
    fn ctr_list(&mut self, r: Ref, k: u8, d: i32) { let n = self.s.nctr as usize; for c in &mut self.s.ctrs[..n] { if c.r == r && c.k == k { c.n = (c.n as i32 + d).clamp(0, 255) as u8; return; } } if d <= 0 { return; } if n == NCTR { self.gc_ctrs(); } let n = self.s.nctr as usize; if n < NCTR { self.s.ctrs[n] = Ctr { r, k, n: d.min(255) as u8 }; self.s.nctr += 1; } }
    fn gc_ctrs(&mut self) { let mut n = 0; for i in 0..self.s.nctr as usize { let c = self.s.ctrs[i]; if c.n > 0 && (c.r.e < 3 || self.cur(c.r)) { self.s.ctrs[n] = c; n += 1; } } self.s.nctr = n as u8; }
    /// Counters put by an effect: with the CounterAdded event.
    pub fn ctr_add(&mut self, r: Ref, k: u8, n: i32, it: &It) -> R { if n <= 0 { return Ok(()); } let bm = 1u64 << (Repl::AddCounter_ as u8 & 63);
        let n = if self.s.rmodes & bm != 0 || self.m.offr & bm != 0 { let save = self.rev; self.rev = Ev { r: [r, pl(it.ctl as usize), NO, it.src, NO], n: n as i16, k: k as u16, ..Ev::default() }; let go = self.replace(Repl::AddCounter_ as u8, it); let n = self.rev.n as i32; self.rev = save; if !go? || n <= 0 { return Ok(()); } n } else { n }; let e = Ev { r: [r, pl(it.ctl as usize), NO, it.src, NO], n: 1, k: k as u16, ..Ev::default() };
        if self.s.modes >> (Trig::CounterAdded_ as u8 & 63) & 1 != 0 { for _ in 0..n { self.ctr_put(r, k, 1); self.event(Trig::CounterAdded_, &e)?; } } else { self.ctr_put(r, k, n); } self.event(Trig::CounterAddedOnce_, &Ev { n: n as i16, ..e }) }
    /// Remove up to n; returns how many were removed.
    pub fn ctr_sub(&mut self, r: Ref, k: u8, n: i32) -> i32 { let have = self.ctrn(r, k); let n = n.min(have); if n <= 0 { return 0; } if r.player().is_some() && (k == ck::POISON || k == ck::ENERGY) { let p = r.player().unwrap(); if k == ck::POISON { self.s.poison[p] -= n as u8 } else { self.s.energy[p] -= n as u8 } self.touch(); return n; } if k == ck::P1 || k == ck::M1 { let i = self.lki(r); self.s.p1[i] = (self.s.p1[i] as i32 + if k == ck::P1 { -n } else { n }) as i8; } else { self.ctr_list(r, k, -n); } self.dirt(); n }

    // ---- tokens and effects with an end
    pub fn token(&mut self, face: Ix, p: usize, it: &It) -> R<Ref> { let e = self.new_ent(face, p)?; self.s.zone[e as usize] = zn::NONE; self.s.etok[e as usize / 64] |= 1 << (e as usize % 64); let r = self.now(e); self.mv_at(r, zn::BF, 0, p, it) }
    pub fn tmp_add(&mut self, mut t: Tmp) -> R { if self.s.ntmp as usize == NTMP { self.tmp_end(|g, t| !g.cur(t.r) && t.r.player().is_none()); if self.s.ntmp as usize == NTMP { return Err(Stop::Full); } } self.s.ts = self.s.ts.wrapping_add(1); t.ts = self.s.ts; t.turn = self.s.turn; let n = self.s.ntmp as usize; self.s.tmp[n] = t; self.s.ntmp += 1; self.dirt(); Ok(()) }
    /// Remove the effects `f` says have ended.
    pub fn tmp_end(&mut self, f: impl Fn(&Self, &Tmp) -> bool) { let mut n = 0; let old = self.s.ntmp as usize; for i in 0..old { let t = self.s.tmp[i]; if !f(self, &t) { self.s.tmp[n] = t; n += 1; } } if n != old { self.s.ntmp = n as u8; self.dirt(); } }
    /// Remove the effect without a card at index k.
    pub fn fl_del(&mut self, k: usize) { let e = self.s.fl[k].id.e; self.cease(e); let n = self.s.nfl as usize; self.s.fl.copy_within(k + 1..n, k); self.s.nfl -= 1; self.dirt(); }
    /// Remove the effects without a card that `f` says have ended.
    pub fn fl_end(&mut self, f: impl Fn(&Self, &Fl) -> bool) { let mut k = 0; while k < self.s.nfl as usize { if f(self, &self.s.fl[k]) { self.fl_del(k); } else { k += 1; } } }
    /// An object changed zones: effects that last while their source stays, or that watch a remembered object, may end.
    pub fn fl_moved(&mut self, z: Zc) {
        if z.from == zn::BF { let o = z.old; self.tmp_end(|_, t| (t.dur == dur::HOST || t.dur == dur::HOSTEOT) && t.src == o); self.fl_end(|_, f| (f.dur & 15 == dur::HOST || f.dur & 15 == dur::HOSTEOT) && f.src == o); }
        let mut k = 0; while k < self.s.nfl as usize { let f = self.s.fl[k]; let has = self.s.rels[..self.s.nrel as usize].iter().any(|r| r.k == rel::REM && r.h == f.id && r.v == z.old);
            if has && f.ez >> z.from & 1 != 0 { self.fl_del(k); continue; }
            if has && f.fz >> z.from & 1 != 0 && z.to != zn::STACK { let n = self.s.nrel as usize; let mut m = 0; for i in 0..n { let r = self.s.rels[i]; if !(r.k == rel::REM && r.h == f.id && r.v == z.old) { self.s.rels[m] = r; m += 1; } } self.s.nrel = m as u8; if !self.s.rels[..m].iter().any(|r| r.k == rel::REM && r.h == f.id) { self.fl_del(k); continue; } self.dirt(); }
            k += 1; }
    }
    pub fn pump(&mut self, r: Ref, a: i32, b: i32, d: u8, it: &It) -> R { if self.bf(r).is_none() || a == 0 && b == 0 { return Ok(()); } self.tmp_add(Tmp { r, k: Tk::Pump, dur: d, a: a as i16, b: b as i16, ts: 0, src: it.src, who: it.ctl, turn: 0 }) }
}
