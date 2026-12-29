// What a player can do, and doing it: legal actions, costs, mana, modes, targets, the stack.
// An action copies the state first (`let save = self.s`); if it turns out to be impossible, the copy goes back. Nothing is undone by hand.
use crate::{ir::*, state::*};
// @fx Charm charm: Choices CharmNum MinCharmNum
// @key Choices ops
// @key CharmNum amt
// @key MinCharmNum amt
pub fn charm(g: &mut G, it: &mut It, o: Ix) -> R { let l = g.m.get(g.m.ops[o as usize].params, K::Choices_).map_or(&[][..], |l| g.m.li(l)); for k in 0..4 { let mi = (it.modes >> (4 * k) & 15) as usize; if mi == 0 || mi > l.len() { break; } g.run(it, l[mi - 1], ((k + 1) << 5) as u8)?; } Ok(()) }

impl<'m> G<'m> {
    /// Untapped mana sources p can use now. A creature with summoning sickness cannot tap (302.6).
    #[inline] pub fn sources(&self, p: usize) -> B { let s = &self.s; s.man & s.ctl[p] & self.live() & !s.tap & !(s.sick & s.ty[0] & !s.hst) & !(if self.script { 0 } else { s.rman }) }
    /// The most mana p could make now: a quick upper bound.
    pub fn avail(&self, p: usize) -> i32 { let s = &self.s; let f = self.sources(p); let mut n = f.count_ones() as i32 + s.pool[p].iter().map(|x| *x as i32).sum::<i32>(); for i in bits(f & s.big) { n += self.m.faces[s.face[i] as usize].mn as i32 - 1; } n }
    /// Least flexible free source that can make one of `want` (color bits, 32 colorless).
    fn src1(&self, want: u8, free: B, cs: &[u8; NS]) -> Option<usize> { let mut c = 0; for k in 0..6 { if want >> k & 1 != 0 { c |= self.s.mc[k]; } } let mut best = None; let mut bn = 9; for i in bits(c & free) { let n = cs[i].count_ones(); if n < bn { bn = n; best = Some(i); if n == 1 { break; } } } best }
    /// Pay `m` with X = x from p's pool and sources, not using `excl`. Fills which sources to tap, what is left in the pool and the life paid; false if it cannot be paid.
    pub fn plan(&self, p: usize, m: &Mana, x: i32, excl: B, tap: &mut B, pool: &mut [u8; 6], life: &mut i32) -> bool {
        let s = &self.s; let mut free = self.sources(p) & !excl;
        if self.free { *pool = s.pool[p]; return true; }
        // Every free source makes one mana of one color and the cost has no hybrid: the greedy below takes the lowest free source of each color, then the lowest left, so count instead.
        if free & s.big == 0 && u64::from_ne_bytes(m.hy) == 0 && free & s.lman == 0 { let (mut u, mut t) = (0, 0); for k in 0..6 { u |= s.mc[k] & free; t += (s.mc[k] & free).count_ones(); } if u == free && t == free.count_ones() {
            let mut pl = s.pool[p]; let mut tp = 0; for k in 0..6 { let a = m.c[k].min(pl[k]); pl[k] -= a; let need = (m.c[k] - a) as u32; if need > 0 { let f = s.mc[k] & free; if f.count_ones() < need { return false; } let b = if need >= 64 { f } else { pdep((1u64 << need) - 1, f) }; free ^= b; tp |= b; } }
            let mut gen = (m.gen as i32 + self.cdelta).max(0) + m.x as i32 * x.max(0); for k in (0..6).rev() { if gen <= 0 { break; } let a = (pl[k] as i32).min(gen); pl[k] -= a as u8; gen -= a; }
            if gen > 0 { if (free.count_ones() as i32) < gen { return false; } tp |= if gen >= 64 { free } else { pdep((1u64 << gen) - 1, free) }; }
            if *life > 0 && (s.life[p] as i32) < *life { return false; } *tap |= tp; *pool = pl; return true; } }
        let mut cs = [0u8; NS]; for k in 0..6 { for i in bits(s.mc[k] & free) { cs[i] |= 1 << k; } }
        let mut pl = s.pool[p]; let mut gen = (m.gen as i32 + self.cdelta).max(0) + m.x as i32 * x.max(0);
        macro_rules! use_src { ($i:expr, $k:expr) => {{ let i = $i; free &= !(1 << i); *tap |= 1 << i; { let f = &self.m.faces[s.face[i] as usize]; if f.lmana >> $k & 1 != 0 && f.fmana >> $k & 1 == 0 { *life += f.lpay as i32; } } let n = if s.big >> i & 1 != 0 { self.m.faces[s.face[i] as usize].mn.max(1) } else { 1 }; pl[$k] += n - 1; }} }
        for k in 0..6 { for _ in 0..m.c[k] { if pl[k] > 0 { pl[k] -= 1; continue; } match self.src1(1 << k, free, &cs) { Some(i) => use_src!(i, k), None => return false } } }
        for &h in &m.hy { if h == 0 { continue; } if h == 0x20 { match bits(free & s.ty[11]).next() { Some(i) => { let k = cs[i].trailing_zeros() as usize; use_src!(i, k.min(5)); } None => return false } continue; }
            let c = h & 31; if let Some(k) = (0..5).find(|k| c >> k & 1 != 0 && pl[*k] > 0) { pl[k] -= 1; continue; }
            if let Some(i) = self.src1(c, free, &cs) { let k = (cs[i] & c).trailing_zeros() as usize; use_src!(i, k); continue; }
            if h & 0x40 != 0 { gen += 2; } else if h & 0x80 != 0 { *life += 2; } else { return false; } }
        for _ in 0..gen { if let Some(k) = (0..6).rev().find(|k| pl[*k] > 0) { pl[k] -= 1; continue; } match self.src1(63, free, &cs) { Some(i) => { let f = &self.m.faces[s.face[i] as usize]; let nl = cs[i] & !(f.lmana & !f.fmana); let k = if nl != 0 { nl } else { cs[i] }.trailing_zeros() as usize; use_src!(i, k); } None => return false } }
        if *life > 0 && (s.life[p] as i32) < *life { return false; }
        *pool = pl; true
    }
    pub fn can_mana(&self, p: usize, m: &Mana, x: i32, excl: B) -> bool { let (mut t, mut pl, mut l) = (0, [0; 6], 0); self.plan(p, m, x, excl, &mut t, &mut pl, &mut l) }
    pub fn pay_mana(&mut self, p: usize, m: &Mana, x: i32, excl: B) -> R<bool> {
        if self.script { return self.pay_script(p, m, x, excl); }
        let (mut t, mut pl, mut l) = (0, [0; 6], 0); if !self.plan(p, m, x, excl, &mut t, &mut pl, &mut l) { return Ok(false); }
        // colors spent: what left the pool, and the color of each single-color source tapped (Converge)
        let mut sp = 0u8; for k in 0..6 { if self.s.pool[p][k] > pl[k] { sp |= 1 << k; } } for i in bits(t) { let c = (0..6).fold(0u8, |c, k| c | ((self.s.mc[k] >> i & 1) as u8) << k); if c.count_ones() == 1 { sp |= c; } } self.spent = sp;
        self.s.tap |= t; self.s.pool[p] = pl; self.lose(p, l)?; self.touch(); if self.s.modes >> (Trig::TapsForMana_ as u8 & 63) & 1 != 0 { for i in bits(t) { self.event(Trig::TapsForMana_, &Ev { r: [self.sref(i), crate::state::pl(p), NO, NO, NO], ..Ev::default() })?; } } Ok(true)
    }
    /// When replaying: the pilot names each source to tap (and its color), then the cost is paid from the pool.
    fn pay_script(&mut self, p: usize, m: &Mana, x: i32, excl: B) -> R<bool> {
        let it = It { ctl: p as u8, ..It::default() };
        loop { let free = self.sources(p) & !excl; let mut o = [0u16; NS + 1]; let mut n = 1; for i in bits(free) { o[n] = self.sref(i).u(); n += 1; } let k = self.pick(Qk::TapFor, p, &it, &o[..n])?; if k == 0 { break; } let r = Ref::of(o[k]); let Some(i) = self.bf(r) else { return Err(crate::state::bug()) };
            self.s.tap |= 1 << i; if self.s.modes >> (Trig::TapsForMana_ as u8 & 63) & 1 != 0 { self.event(Trig::TapsForMana_, &Ev { r: [r, pl(p), NO, NO, NO], ..Ev::default() })?; } let mut c = [0u16; 6]; let mut nc = 0; for q in 0..6 { if self.s.mc[q] >> i & 1 != 0 { c[nc] = q as u16; nc += 1; } } if nc == 0 { return Err(crate::state::bug()); } let q = c[self.pick(Qk::Color, p, &it, &c[..nc])?] as usize; { let f = &self.m.faces[self.s.face[i] as usize]; if f.lmana >> q & 1 != 0 && f.fmana >> q & 1 == 0 { let n = f.lpay as i32; self.lose(p, n)?; } if f.ncmana >> q & 1 != 0 && f.fmana >> q & 1 == 0 { self.noctr = true; } } /* a color only the pay-life ability makes */ let amt = if self.s.big >> i & 1 != 0 { self.m.faces[self.s.face[i] as usize].mn.max(1) } else { 1 }; self.s.pool[p][q] = self.s.pool[p][q].saturating_add(amt); }
        let (mut t, mut pl, mut l) = (0, [0; 6], 0); if !self.plan(p, m, x, !0, &mut t, &mut pl, &mut l) { return Ok(false); } self.spent = (0..6).fold(0u8, |c, k| c | ((self.s.pool[p][k] > pl[k]) as u8) << k); self.s.pool[p] = pl; self.lose(p, l)?; self.touch(); Ok(true)
    }
    /// The largest X p could pay for `m` on top of the rest of it.
    pub fn xmax(&self, p: usize, m: &Mana, excl: B) -> i32 { if m.x == 0 { return 0; } let mut hi = (self.avail(p) - m.gen as i32 - m.c.iter().map(|c| *c as i32).sum::<i32>()) / m.x as i32; while hi > 0 && !self.can_mana(p, m, hi, excl) { hi -= 1; } hi.max(0) }

    // ---- costs
    fn excl(&self, c: Span, it: &It) -> B { let m = self.m; if m.costs[c.at as usize..(c.at + c.n) as usize].iter().any(|k| matches!(k, C::Tap | C::Untap | C::SacSelf)) { self.bf(it.src).map_or(0, |i| 1 << i) } else { 0 } }
    fn mine(&self, p: usize, z: u8, sel: Ix, it: &It) -> List { let mut l = List::new(); if z == zn::BF { for i in bits(self.select(sel, self.s.ctl[p] & self.live(), it)) { l.push(self.sref(i)); } } else { for e in self.list(z, p) { let r = self.now(*e); if r != it.src && self.is(sel, r, it) { l.push(r); } } } l }
    pub fn can_cost(&self, c: Span, it: &It, p: usize) -> bool {
        let m = self.m; let s = &self.s; let ex = self.excl(c, it); let src = self.bf(it.src); let sick = |i: usize| s.sick >> i & 1 != 0 && s.ty[0] >> i & 1 != 0 && s.hst >> i & 1 == 0;
        for k in &m.costs[c.at as usize..(c.at + c.n) as usize] { let a = |n: Ix| self.amt(n, it); if !match *k {
            C::None => true, C::Mana(i) => self.can_mana(p, &m.manas[i as usize], it.x as i32, ex), C::Tap => src.map_or(false, |i| s.tap >> i & 1 == 0 && !sick(i)), C::Untap => src.map_or(false, |i| s.tap >> i & 1 != 0 && !sick(i)),
            C::SacSelf => src.is_some(), C::Sac(n, sel) => self.mine(p, zn::BF, sel, it).n as i32 >= a(n), C::Discard(n, sel) => self.mine(p, zn::HAND, sel, it).n as i32 >= a(n), C::DiscardSelf => s.zone[it.src.e as usize] == zn::HAND && self.cur(it.src), C::DiscardHand => true, C::DiscardRandom(n) => self.list(zn::HAND, p).len() as i32 >= a(n),
            C::Life(n) => s.life[p] as i32 >= a(n), C::Behold(n, sel) => self.mine(p, zn::HAND, sel, it).n as i32 + self.mine(p, zn::BF, sel, it).n as i32 >= a(n), C::Blight(_, sel) => self.mine(p, zn::BF, sel, it).n > 0, C::SubCtr(n, k) => self.ctrn(it.src, k) >= a(n), C::AddCtr(..) => true, C::TapX(n, sel) => (self.select(sel, s.ctl[p] & self.live() & !s.tap, it) & !ex).count_ones() as i32 >= a(n),
            C::ExileGy(n, sel) => self.mine(p, zn::GY, sel, it).n as i32 >= a(n), C::ExileSelf => self.cur(it.src), C::ExileHand(n, sel) => self.mine(p, zn::HAND, sel, it).n as i32 >= a(n), C::ExileBf(n, sel) => self.mine(p, zn::BF, sel, it).n as i32 >= a(n),
            C::Return(n, sel) => if n == 0 { src.is_some() } else { self.mine(p, zn::BF, sel, it).n as i32 >= a(n) }, C::Reveal(n, sel) => self.mine(p, zn::HAND, sel, it).n as i32 >= a(n), C::Energy(n) => s.energy[p] as i32 >= a(n), C::Mill(n) => self.list(zn::LIB, p).len() as i32 >= a(n), C::Draw(_) => true,
        } { return false; } } true
    }
    /// Pay a cost. Non-mana parts first, then mana without the sources the cost taps (601.2h lets any order). Ok(false): it could not be paid, and the caller puts the state back.
    pub fn pay_cost(&mut self, c: Span, it: &It, p: usize) -> R<bool> {
        let m = self.m; if !self.can_cost(c, it, p) { return Ok(false); } let ex = self.excl(c, it); let mut mana = None;
        for k in &m.costs[c.at as usize..(c.at + c.n) as usize] { let n = |g: &Self, a: Ix| g.amt(a, it).max(0) as usize; match *k {
            C::None => {} C::Mana(i) => mana = Some(i), C::Tap => { self.tap(it.src, it)?; } C::Untap => { self.untap(it.src); }
            C::SacSelf => { self.rel_add(rel::SAC, it.id, it.src)?; self.sac(it.src, it)?; }
            C::Sac(a, sel) => { let k = n(self, a); let l = self.mine(p, zn::BF, sel, it); let l = self.some_of(Qk::Sac, p, it, &l, k, k)?; for r in l.s() { self.rel_add(rel::SAC, it.id, *r)?; self.sac(*r, it)?; } }
            C::Discard(a, sel) => { let k = n(self, a); let l = self.mine(p, zn::HAND, sel, it); let l = self.some_of(Qk::Discard, p, it, &l, k, k)?; for r in l.s() { self.rel_add(rel::DISC, it.id, *r)?; self.discard(*r, it)?; } }
            C::DiscardSelf => { self.rel_add(rel::DISC, it.id, it.src)?; self.discard(it.src, it)?; } C::DiscardHand => { let l = self.mine(p, zn::HAND, 0, it); for r in l.s() { self.rel_add(rel::DISC, it.id, *r)?; self.discard(*r, it)?; } }
            C::DiscardRandom(a) => for _ in 0..n(self, a) { let h = self.list(zn::HAND, p); if h.is_empty() { break; } let k = h.len(); let k = self.rnd(k); let r = self.now(self.list(zn::HAND, p)[k]); self.rel_add(rel::DISC, it.id, r)?; self.discard(r, it)?; },
            C::Life(a) => { let k = n(self, a) as i32; self.lose(p, k)?; } C::Behold(a, sel) => { let k = n(self, a); let mut l = self.mine(p, zn::HAND, sel, it); for r in self.mine(p, zn::BF, sel, it).s() { l.push(*r); } self.some_of(Qk::Card, p, it, &l, k, k)?; } C::Blight(a, sel) => { let k = n(self, a) as i32; let l = self.mine(p, zn::BF, sel, it); let l = self.some_of(Qk::Card, p, it, &l, 1, 1)?; for r in l.s() { self.ctr_add(*r, ck::M1, k, it)?; } } C::SubCtr(a, k) => { self.ctr_sub(it.src, k, n(self, a) as i32); } C::AddCtr(a, k) => { let x = n(self, a) as i32; self.ctr_add(it.src, k, x, it)?; }
            C::TapX(a, sel) => { let k = n(self, a); let mut l = List::new(); for i in bits(self.select(sel, self.s.ctl[p] & self.live() & !self.s.tap, it) & !ex) { l.push(self.sref(i)); } let l = self.some_of(Qk::Card, p, it, &l, k, k)?; for r in l.s() { self.rel_add(rel::TAP, it.id, *r)?; self.tap(*r, it)?; } }
            C::ExileGy(a, sel) | C::ExileHand(a, sel) | C::ExileBf(a, sel) => { let z = match *k { C::ExileGy(..) => zn::GY, C::ExileHand(..) => zn::HAND, _ => zn::BF }; let k = n(self, a); let l = self.mine(p, z, sel, it); let l = self.some_of(Qk::Exile, p, it, &l, k, k)?; for r in l.s() { let x = self.mv(*r, zn::EXILE, it)?; self.rel_add(rel::EXI, it.id, x)?; } }
            C::ExileSelf => { let x = self.mv(it.src, zn::EXILE, it)?; self.rel_add(rel::EXI, it.id, x)?; }
            C::Return(a, sel) => if a == 0 { self.mv(it.src, zn::HAND, it)?; } else { let k = n(self, a); let l = self.mine(p, zn::BF, sel, it); let l = self.some_of(Qk::Card, p, it, &l, k, k)?; for r in l.s() { self.mv(*r, zn::HAND, it)?; } },
            C::Reveal(a, sel) => { let k = n(self, a); let l = self.mine(p, zn::HAND, sel, it); self.some_of(Qk::Card, p, it, &l, k, k)?; }
            C::Energy(a) => { let k = n(self, a) as i32; self.ctr_sub(pl(p), ck::ENERGY, k); } C::Mill(a) => { let k = n(self, a); self.mill(p, k, it)?; } C::Draw(a) => for _ in 0..n(self, a) { self.draw(p, it)?; },
        } }
        if let Some(i) = mana { if !self.pay_mana(p, &m.manas[i as usize], it.x as i32, ex)? { return Ok(false); } } Ok(true)
    }

    // ---- targets
    pub fn can_target(&self, r: Ref, it: &It) -> bool { if r.player().is_none() { let k = self.kwo(r); if k & kw::SHROUD != 0 || k & kw::HEXPROOF != 0 && self.ctl(r) != it.ctl as usize { return false; } } self.target_ok(r, it) }
    /// Everything this selector could target now, players included.
    pub fn cands(&self, it: &It, sel: Ix, zones: u8) -> List { let mut l = List::new(); for r in self.find(zones, sel, it).s() { if *r != it.id && self.can_target(*r, it) { l.push(*r); } } for p in [it.ctl as usize, it.ctl as usize ^ 1] { if self.is(sel, pl(p), it) { l.push(pl(p)); } } l }
    /// Are there at least `lo` of cands(it, sel, zones), counted without building the lists? Only for the battlefield and players, where no list is ever full.
    fn enough(&self, it: &It, sel: Ix, zones: u8, lo: i32) -> bool {
        if zones & !(1 << zn::BF) != 0 { return self.cands(it, sel, zones).n as i32 >= lo; } let mut n = 0;
        if zones != 0 { for i in bits(self.select(sel, self.live(), it)) { let r = self.sref(i); if r != it.id && self.can_target(r, it) { n += 1; if n >= lo { return true; } } } }
        for p in [it.ctl as usize, it.ctl as usize ^ 1] { if self.is(sel, pl(p), it) { n += 1; } } n >= lo
    }
    fn target1(&mut self, it: &mut It, p: usize, sel: Ix, zones: u8, lo: i32, hi: i32, flags: u8, div: i32, d: u8) -> R<bool> {
        let mut c = self.cands(it, sel, zones); if flags & tf::UNIQUE != 0 { let t = it.t; let nt = it.nt as usize; c.n = { let mut k = 0; for i in 0..c.n { if !t[..nt].contains(&c.v[i]) { c.v[k] = c.v[i]; k += 1; } } k }; }
        if (c.n as i32) < lo { return Ok(false); } it.d = d; let l = self.some_of(Qk::Target, p, it, &c, lo.max(0) as usize, hi.max(0) as usize)?; let first = it.nt as usize;
        for r in l.s() { if it.nt as usize == NT { return Err(Stop::Full); } let k = it.nt as usize; it.t[k] = *r; it.td[k] = d; it.dv[k] = 0; it.nt += 1; }
        for r in l.s() { self.event(Trig::BecomesTarget_, &Ev { r: [*r, pl(it.ctl as usize), *r, it.src, it.id], ..Ev::default() })?; }
        if flags & tf::DIVIDED != 0 && l.n > 0 { let mut left = div; for k in first..it.nt as usize { let last = k + 1 == it.nt as usize; let v = if last { left } else { self.num(Qk::Divide, p, it, 1, left - (it.nt as usize - 1 - k) as i32)? }; it.dv[k] = v.clamp(0, 255) as u8; left -= v; } }
        Ok(true)
    }
    /// The step `d` of the chain: 0.. for the main chain, (k + 1) << 5 | i for step i of the k-th chosen mode.
    pub fn step_op(&self, it: &It, d: u8) -> Ix { let m = self.m; let mut o = if d >> 5 == 0 { it.op } else { let mut c = it.op; while c != 0 && m.ops[c as usize].api != Api::Charm_ as u8 { c = m.ops[c as usize].sub; } let l = m.get(m.ops[c as usize].params, K::Choices_).map_or(&[][..], |l| m.li(l)); let mi = (it.modes >> (4 * ((d >> 5) - 1)) & 15) as usize; if mi == 0 || mi > l.len() { return 0; } l[mi - 1] }; for _ in 0..d & 31 { o = m.ops[o as usize].sub; } o }
    /// Choose modes, then targets for every step that targets (601.2b-c).
    pub fn prepare(&mut self, it: &mut It, p: usize) -> R<bool> {
        let m = self.m; it.nt = 0; it.modes = 0;
        let mut o = it.op; while o != 0 { let op = &m.ops[o as usize]; if op.api == Api::Charm_ as u8 { let l = m.get(op.params, K::Choices_).map_or(&[][..], |l| m.li(l)); let hi = m.get(op.params, K::CharmNum_).map_or(1, |a| self.amt(a, it)).min(4); let lo = m.get(op.params, K::MinCharmNum_).map_or(hi, |a| self.amt(a, it));
                let mut ch = List::new(); for (k, q) in l.iter().enumerate() { if self.can_targets(it, *q) { ch.push(Ref::of(k as u16 + 1)); } } if (ch.n as i32) < lo { return Ok(false); }
                let pick = self.some_of(Qk::Mode, p, it, &ch, lo.max(0) as usize, hi.max(0) as usize)?; for (k, r) in pick.s().iter().enumerate() { it.modes |= (r.u() & 15) << (4 * k); } }
            o = op.sub; }
        if it.k == Ak::Spell && it.op == 0 { let f = &m.faces[it.face as usize]; if f.enchant != 0 && !self.target1(it, p, f.enchant, 1 << zn::BF, 1, 1, 0, 0, 0)? { return Ok(false); } }
        for g in 0..5u8 { if g > 0 && it.modes >> (4 * (g - 1)) & 15 == 0 { break; } let mut d = g << 5; let mut o = self.step_op(it, d); while o != 0 { let op = m.ops[o as usize]; if op.tgt != 0 { let t = m.tgts[op.tgt as usize]; let (lo, hi, dv) = (self.amt(t.min, it), self.amt(t.max, it), self.amt(t.div, it)); if !self.target1(it, p, t.sel, t.zones, lo, hi, t.flags, dv, d)? { return Ok(false); } } o = op.sub; d += 1; } }
        Ok(true)
    }
    /// Choose targets again for every step, keeping the chosen modes (a copy whose controller may choose new targets).
    pub fn retarget(&mut self, it: &mut It, p: usize) -> R<bool> {
        let m = self.m; it.nt = 0; if it.k == Ak::Spell && it.op == 0 { let f = &m.faces[it.face as usize]; if f.enchant != 0 && !self.target1(it, p, f.enchant, 1 << zn::BF, 1, 1, 0, 0, 0)? { return Ok(false); } }
        for g in 0..5u8 { if g > 0 && it.modes >> (4 * (g - 1)) & 15 == 0 { break; } let mut d = g << 5; let mut o = self.step_op(it, d); while o != 0 { let op = m.ops[o as usize]; if op.tgt != 0 { let t = m.tgts[op.tgt as usize]; let (lo, hi, dv) = (self.amt(t.min, it), self.amt(t.max, it), self.amt(t.div, it)); if !self.target1(it, p, t.sel, t.zones, lo, hi, t.flags, dv, d)? { return Ok(false); } } o = op.sub; d += 1; } }
        Ok(true)
    }
    /// Could every step of this chain that must target find enough targets?
    pub fn can_targets(&self, it: &It, mut o: Ix) -> bool { let m = self.m; while o != 0 { let op = &m.ops[o as usize]; if op.tgt != 0 { let t = &m.tgts[op.tgt as usize]; let lo = self.amt(t.min, it); if lo > 0 && !self.enough(it, t.sel, t.zones, lo) { return false; } } o = op.sub; } true }
    /// Is target k still legal when it resolves (608.2b)?
    pub fn tgt_ok(&self, it: &It, k: usize) -> bool {
        let r = it.t[k]; if r.player().is_none() && !self.cur(r) { return false; } let o = self.step_op(it, it.td[k]);
        let (sel, zones) = if o == 0 { (self.m.faces[it.face as usize].enchant, 1 << zn::BF) } else { let t = &self.m.tgts[self.m.ops[o as usize].tgt as usize]; (t.sel, t.zones) };
        if let Some(p) = r.player() { let _ = p; return self.is(sel, r, it); } let z = self.s.zone[r.e as usize]; let zok = if z == zn::BF { zones >> zn::BF & 1 != 0 && self.bf(r).is_some() } else { zones >> z & 1 != 0 }; zok && self.is(sel, r, it) && self.can_target(r, it)
    }

    // ---- actions
    fn push_act(&mut self, a: Act) { let p = self.lp; if self.nact[p] < NLIST { self.acts[p][self.nact[p]] = a; self.nact[p] += 1; } }
    /// Every action p can take now, into `acts`. Sets `later` when something was refused only by a condition that can change without any change of state.
    pub fn legal(&mut self, p: usize) -> usize {
        if self.s.dirty { self.derive(); } let m = self.m; self.lp = p; self.nact[p] = 0;
        let main = self.s.ap as usize == p && self.s.nst == 0 && (self.s.ph == ph::MAIN1 || self.s.ph == ph::MAIN2); let avail = self.avail(p);
        let nh = self.s.zn[p][zn::HAND as usize] as usize; let red = (self.s.smodes | m.offs) >> (Stat::ReduceCost_ as u8 & 63) & 1 != 0; // a cost reduction can make a dearer card castable
        let flash = !main && (self.s.smodes | m.offs) >> (Stat::CastWithFlash_ as u8 & 63) & 1 != 0; // as_flash can say yes only if such a static exists
        // First which cards could be played at all, 32 at a time from the hand info (per-card branches mispredict); then the real checks for those, in hand order.
        let base = ZA_HAND + ZP * p; let valid = if nh >= 32 { !0u32 } else { (1u32 << nh) - 1 };
        #[cfg(all(target_arch = "x86_64", not(feature = "scalar")))] let (cl, cs, ch, cm) = unsafe { use core::arch::x86_64::*; let v = _mm512_loadu_si512(self.s.hi[p].as_ptr() as *const _); let t = |b: u16| _mm512_test_epi16_mask(v, _mm512_set1_epi16(b as i16));
            let land = t(hif::LAND); let le = if red { !0 } else { _mm512_cmple_epu16_mask(_mm512_and_si512(v, _mm512_set1_epi16(0xff)), _mm512_set1_epi16(avail.clamp(0, 255) as i16)) };
            (if main && (self.s.lands[p] as i32) < 1 + self.s.xland[p] as i32 { land & valid } else { 0 }, !land & le & !t(hif::NOCOST) & if main || flash { !0 } else { t(hif::FAST) } & valid, if m.offa >> zn::HAND & 1 != 0 { t(hif::HAB) & valid } else { 0 }, t(hif::ALT) & valid) };
        #[cfg(not(all(target_arch = "x86_64", not(feature = "scalar"))))] let (cl, cs, ch, cm) = { let hv = &self.s.hi[p]; let t = |b: u16| -> u32 { let mut r = 0u32; for q in 0..32 { if hv[q] & b != 0 { r |= 1 << q; } } r };
            let land = t(hif::LAND); let le = if red { !0 } else { let a = avail.clamp(0, 255) as u16; let mut r = 0u32; for q in 0..32 { if hv[q] & 0xff <= a { r |= 1 << q; } } r };
            (if main && (self.s.lands[p] as i32) < 1 + self.s.xland[p] as i32 { land & valid } else { 0 }, !land & le & !t(hif::NOCOST) & if main || flash { !0 } else { t(hif::FAST) } & valid, if m.offa >> zn::HAND & 1 != 0 { t(hif::HAB) & valid } else { 0 }, t(hif::ALT) & valid) };
        let mut c = cl | cs | ch | cm; while c != 0 { let q = c.trailing_zeros() as usize; c &= c - 1; let e = self.s.zs[base + q]; let fi = self.s.ef[e as usize]; let f = &m.faces[fi as usize]; let r = self.now(e);
            if cl >> q & 1 != 0 { self.push_act(Act { k: 1, kind: 0, r, ab: 0, face: fi }); }
            if cm >> q & 1 != 0 { if f.morph != 0 && (main || f.kw & kw::FLASH != 0) && self.can_mana(p, &Mana { gen: 3, ..Mana::default() }, 0, 0) { self.push_act(Act { k: 2, kind: 4, r, ab: 0, face: fi }); } // 702.37: face down for {3}
                else if f.warp != 0 && main && self.can_warp(p, r, fi) { self.push_act(Act { k: 2, kind: 3, r, ab: f.spell, face: fi }); }
                // 715.3: the Adventure half, cast from the hand as its own spell
                if f.flags & ff::ADVENTURE != 0 && f.other != 0 { let ai = f.other; let af = &m.faces[ai as usize]; if (main || af.types & ty::INSTANT != 0 || af.kw & kw::FLASH != 0) && af.spell != 0 && self.can_cast(p, r, ai) { self.push_act(Act { k: 2, kind: 8, r, ab: af.spell, face: ai }); } }
                if f.plot != 0 && main { let l = m.li(f.plot); let it = It { src: r, ctl: p as u8, face: fi, ..It::default() }; if self.can_cost(Span { at: l[0], n: l[1] }, &it, p) { self.push_act(Act { k: 7, kind: 0, r, ab: 0, face: fi }); } } } // 702.170: plot, a special action
            if cs >> q & 1 != 0 && (main || f.types & ty::INSTANT != 0 || f.kw & kw::FLASH != 0 || self.as_flash(p, r)) && self.can_cast(p, r, fi) { self.push_act(Act { k: 2, kind: 0, r, ab: f.spell, face: fi }); }
            if ch >> q & 1 != 0 { for j in f.abils.at..f.abils.at + f.abils.n { if m.abils[j as usize].zones >> zn::HAND & 1 != 0 && self.can_act(p, r, j, main, avail) { self.push_act(Act { k: 3, kind: 0, r, ab: j, face: fi }); } } }
        }
        // Abilities of permanents: what can_act would refuse first (kind, zone, timing, a tapped source, too much mana) from one u16 per ability, without the call.
        let sk = self.s.sick & self.s.ty[0] & !self.s.hst;
        for i in bits((self.s.act | if self.script { self.s.man } else { 0 }) & self.s.ctl[p] & self.live()) { let f = &m.faces[self.s.face[i] as usize]; /* replaying: Forge activates mana abilities of cards that have no other */ let r = self.sref(i); let (tp, sc) = (self.s.tap >> i & 1 != 0, sk >> i & 1 != 0); let mana = self.script || f.flags & ff::MODD != 0;
            for j in f.abils.at..f.abils.at + f.abils.n { let q = self.pre(j); if q & (apre::ACT | if mana { apre::MANA } else { 0 }) == 0 || q & apre::ZBF == 0 || q & apre::SORC != 0 && !main || q & apre::TAP != 0 && (tp || sc) || q & apre::UNTAP != 0 && (!tp || sc) || (q & 0xff) as i32 > avail { continue; }
                if self.can_act(p, r, j, main, avail) { self.push_act(Act { k: 3, kind: 0, r, ab: j, face: self.s.face[i] }); } } }
        for k in 0..self.s.nga as usize { let (i, j) = self.s.ga[k]; let i = i as usize; if self.s.ctl[p] >> i & 1 != 0 && self.can_act(p, self.sref(i), j, main, avail) { self.push_act(Act { k: 3, kind: 0, r: self.sref(i), ab: j, face: self.s.face[i] }); } }
        // a prepared creature: its controller may cast a copy of its prepare spell (the other face)
        if m.alts & 4 != 0 { for i in bits(self.s.ctl[p] & self.live()) { let r = self.sref(i); if self.rel_get(rel::PREPARED, r).is_none() { continue; } let fi = m.faces[self.s.face[i] as usize].other; if fi == 0 { continue; } let f = &m.faces[fi as usize]; if (main || f.types & ty::INSTANT != 0 || f.kw & kw::FLASH != 0) && self.can_cast(p, r, fi) { self.push_act(Act { k: 6, kind: 0, r, ab: f.spell, face: fi }); } } }
        // turning a face-down permanent face up is a special action (116.2b)
        for i in bits(self.s.fd & self.s.ctl[p] & self.live()) { let fi = self.s.ef[self.s.ent[i] as usize]; let f = &m.faces[fi as usize]; if f.morph != 0 { let l = m.li(f.morph); let it = It { src: self.sref(i), ctl: p as u8, ..It::default() }; if self.can_cost(Span { at: l[0], n: l[1] }, &it, p) { self.push_act(Act { k: 5, kind: 0, r: self.sref(i), ab: 0, face: fi }); } } }
        self.legal_other(p, main, avail);
        self.nact[p]
    }
    /// Cards p may play from other zones: flashback from their graveyard, and what a "may play" static allows (kind 1: without paying its mana cost).
    fn legal_other(&mut self, p: usize, main: bool, avail: i32) {
        let m = self.m; let mp = self.s.mayp; if !mp && m.alts == 0 { return; } let red = (self.s.smodes | m.offs) >> (Stat::ReduceCost_ as u8 & 63) & 1 != 0;
        for z in [zn::GY, zn::EXILE, zn::LIB] { for q in [p, p ^ 1] { let n = self.s.zn[q][z as usize] as usize; if n == 0 || z == zn::LIB && q != p { continue; } if !mp && (q != p || z == zn::LIB || z == zn::GY && m.alts & 1 == 0 || z == zn::EXILE && m.alts & 26 == 0) { continue; } let lo = if z == zn::LIB { n - 1 } else { 0 };
            for k in lo..n { let e = self.list(z, q)[k]; let fi = self.s.ef[e as usize]; let f = &m.faces[fi as usize]; let r = self.now(e); let timing = main || f.types & ty::INSTANT != 0 || f.kw & kw::FLASH != 0;
                if z == zn::GY && q == p && f.fb != 0 && timing && self.can_fb(p, r, fi) { self.push_act(Act { k: 2, kind: 2, r, ab: f.spell, face: fi }); }
                else if z == zn::GY && q == p && f.fb == 0 && timing && self.rel_num(rel::FBGRANT, r) == self.s.turn as i32 && ((f.cmc as i32) <= avail || red) && self.can_cast(p, r, fi) { self.push_act(Act { k: 2, kind: 2, r, ab: f.spell, face: fi }); }
                // 702.185: a card exiled by warp may be cast from exile on a later turn
                if z == zn::EXILE && q == p && f.warp != 0 && timing && self.rel_num(rel::WARP, r) > 0 && self.rel_num(rel::WARP, r) < self.s.turn as i32 && ((f.cmc as i32) <= avail || red) && self.can_cast(p, r, fi) { self.push_act(Act { k: 2, kind: 0, r, ab: f.spell, face: fi }); }
                // 715.4: a card on an adventure may be cast from exile
                if z == zn::EXILE && q == p && f.flags & ff::ADVENTURE != 0 && timing && self.rel_num(rel::ADVENT, r) > 0 && ((f.cmc as i32) <= avail || red) && self.can_cast(p, r, fi) { self.push_act(Act { k: 2, kind: 0, r, ab: f.spell, face: fi }); }
                // 702.170d: a plotted card may be cast without paying its mana cost, as a sorcery, on a later turn
                if z == zn::EXILE && q == p && f.plot != 0 && main && self.rel_num(rel::PLOT, r) > 0 && self.rel_num(rel::PLOT, r) < self.s.turn as i32 { self.free = true; let ok = self.can_cast(p, r, fi); self.free = false; if ok { self.push_act(Act { k: 2, kind: 1, r, ab: f.spell, face: fi }); } }
                if !mp { continue; } let Some(free) = self.may_play(p, r, z) else { continue };
                if f.types & ty::LAND != 0 { if main && (self.s.lands[p] as i32) < 1 + self.s.xland[p] as i32 { self.push_act(Act { k: 1, kind: 0, r, ab: 0, face: fi }); } continue; }
                if !timing || f.flags & ff::NOCOST != 0 && !free || !free && !red && (f.cmc as i32) > avail { continue; } self.free = free; let ok = self.can_cast(p, r, fi); self.free = false; if ok { self.push_act(Act { k: 2, kind: free as u8, r, ab: f.spell, face: fi }); } } } }
    }
    /// Some(free) if a static ability lets p play this card from zone z; free: without paying its mana cost.
    pub fn may_play(&self, p: usize, r: Ref, z: u8) -> Option<bool> { let mut free = None; self.stat_any(Stat::Continuous_, |g, j, it| { let a = &g.m.abils[j as usize]; let o = |k: K| g.m.get(a.params, k); if it.ctl as usize == p && o(K::MayPlay_) == Some(1) && o(K::AffectedZone_).map_or(false, |m| m >> z & 1 != 0) && o(K::Affected_).map_or(false, |s| g.is(s, r, it)) { free = Some(o(K::MayPlayWithoutManaCost_) == Some(1)); true } else { false } }); free }
    fn can_warp(&mut self, p: usize, r: Ref, fi: Ix) -> bool { let m = self.m; let f = &m.faces[fi as usize]; let l = m.li(f.warp); let it = It { src: r, ctl: p as u8, face: fi, k: Ak::Spell, ..It::default() }; self.cdelta = self.cost_delta(p, r, true); let ok = self.can_cost(Span { at: l[0], n: l[1] }, &it, p); self.cdelta = 0; ok }
    fn can_fb(&mut self, p: usize, r: Ref, fi: Ix) -> bool { let m = self.m; let f = &m.faces[fi as usize]; let l = m.li(f.fb); let it = It { src: r, ctl: p as u8, ab: f.spell, op: if f.spell != 0 { m.abils[f.spell as usize].op } else { 0 }, face: fi, k: Ak::Spell, ..It::default() }; self.cdelta = self.cost_delta(p, r, true); if f.harm { let c = self.s.ty[0] & self.s.ctl[p] & self.live() & !self.s.tap; self.cdelta -= bits(c).map(|i| self.s.pw[i].max(0) as i32).max().unwrap_or(0); } /* Harmonize: the best creature to tap */ let ok = self.can_cost(Span { at: l[0], n: l[1] }, &it, p); self.cdelta = 0; ok && self.can_targets(&it, it.op) }
    /// The cheap facts about ability j for legal(), worked out once a game (apre bits, the most mana one of its mana costs needs in the low byte).
    #[inline] fn pre(&mut self, j: Ix) -> u16 { let q = self.apre[j as usize]; if q != 0 { return q; } let m = self.m; let a = &m.abils[j as usize]; let mut q = apre::V;
        if a.k == Ak::Act { q |= apre::ACT; } if a.k == Ak::Mana { q |= apre::MANA; } if a.zones >> zn::BF & 1 != 0 { q |= apre::ZBF; } if a.flags & (af::SORCERY | af::LOYALTY) != 0 { q |= apre::SORC; }
        let mut need = 0; for k in &m.costs[a.cost.at as usize..(a.cost.at + a.cost.n) as usize] { match *k { C::Tap => q |= apre::TAP, C::Untap => q |= apre::UNTAP, C::Mana(i) => { let c = &m.manas[i as usize]; need = need.max(c.gen as i32 + c.c.iter().map(|x| *x as i32).sum::<i32>() + c.hy.iter().filter(|h| **h != 0 && **h & 0x80 == 0).count() as i32); } _ => {} } }
        q |= need.min(255) as u16; self.apre[j as usize] = q; q }
    fn can_act(&mut self, p: usize, r: Ref, j: Ix, main: bool, avail: i32) -> bool { #[cfg(feature = "prof")] { self.calls[10] += 1; } let ok = self.can_act1(p, r, j, main, avail); #[cfg(feature = "prof")] { self.calls[11] += ok as u64; } ok }
    fn can_act1(&mut self, p: usize, r: Ref, j: Ix, main: bool, avail: i32) -> bool {
        let m = self.m; let a = &m.abils[j as usize]; if !(a.k == Ak::Act || a.k == Ak::Mana && (self.script || self.fc(r).flags & ff::MODD != 0)) { return false; }
        let bi = self.bf(r); let z = if bi.is_some() { zn::BF } else { self.s.zone[r.e as usize] }; if a.zones >> z & 1 == 0 { return false; }
        if a.flags & (af::SORCERY | af::LOYALTY) != 0 && !main { return false; }
        // Costs that fail on state alone, before restrictions and the full cost check: a tapped source, more mana than p could make.
        { let s = &self.s; for k in &m.costs[a.cost.at as usize..(a.cost.at + a.cost.n) as usize] { match *k {
            C::Tap => if bi.map_or(true, |i| s.tap >> i & 1 != 0 || s.sick >> i & 1 != 0 && s.ty[0] >> i & 1 != 0 && s.hst >> i & 1 == 0) { return false; },
            C::Untap => if bi.map_or(true, |i| s.tap >> i & 1 == 0 || s.sick >> i & 1 != 0 && s.ty[0] >> i & 1 != 0 && s.hst >> i & 1 == 0) { return false; },
            C::Mana(i) => { let c = &m.manas[i as usize]; let need = c.gen as i32 + c.c.iter().map(|x| *x as i32).sum::<i32>() + c.hy.iter().filter(|h| **h != 0 && **h & 0x80 == 0).count() as i32; if need > avail { return false; } }
            _ => {} } } } if a.flags & af::LOYALTY != 0 && self.uses(r, 0xffff) > 0 { return false; } if !self.act_ok(p, r) { return false; }
        let it = self.ctx(j, r, p, 0); let op = &m.ops[a.op as usize];
        if op.flags & of::REST != 0 && !self.req(op.params, &it) { self.later = true; return false; }
        if op.flags & of::LIMIT != 0 { if let Some(l) = m.get(op.params, K::ActivationLimit_) { if self.uses(r, j) >= self.amt(l, &it) { return false; } } if let Some(l) = m.get(op.params, K::GameActivationLimit_) { if self.uses(r, j | 0x8000) >= self.amt(l, &it) { return false; } } }
        self.can_cost(a.cost, &it, p) && self.can_targets(&it, a.op)
    }
    fn can_cast(&mut self, p: usize, r: Ref, fi: Ix) -> bool { #[cfg(feature = "prof")] { self.calls[8] += 1; } self.cdelta = self.cost_delta(p, r, true); let ok = self.can_cast1(p, r, fi); self.cdelta = 0; #[cfg(feature = "prof")] { self.calls[9] += ok as u64; } ok }
    fn can_cast1(&mut self, p: usize, r: Ref, fi: Ix) -> bool {
        if !self.cast_ok(p, r) { return false; }
        let m = self.m; let f = &m.faces[fi as usize]; let it = It { src: r, ctl: p as u8, ab: f.spell, op: if f.spell != 0 { m.abils[f.spell as usize].op } else { 0 }, face: fi, k: Ak::Spell, ..It::default() };
        if f.spell != 0 { let a = &m.abils[f.spell as usize]; let op = &m.ops[a.op as usize]; if op.flags & of::REST != 0 && !self.req(op.params, &it) { self.later = true; return false; } if a.cost.n > 0 && !self.can_cost(a.cost, &it, p) { return false; } }
        if f.spell == 0 || m.abils[f.spell as usize].cost.n == 0 { if !self.can_mana(p, &m.manas[f.cost as usize], 0, 0) { return false; } }
        if f.enchant != 0 && !self.enough(&it, f.enchant, 1 << zn::BF, 1) { return false; }
        self.can_targets(&it, it.op)
    }
    /// Take action `a`. False if it could not be done after all; the state is then as before.
    pub fn take(&mut self, p: usize, a: Act) -> R<bool> {
        if a.k == 1 { self.play_land(p, a)?; self.s.acts += 1; return Ok(true); } // cannot fail, so nothing to save
        // A spell cast the plain way, with a plain mana cost, no kicker, no cost changes and nothing to choose that could fail (no modes, targets or aura target), was just found castable: it cannot fail either.
        if a.k == 2 && a.kind == 0 && !self.script { let m = self.m; let f = &m.faces[a.face as usize]; let cm = 1u64 << (Stat::ReduceCost_ as u8 & 63) | 1u64 << (Stat::RaiseCost_ as u8 & 63);
            if f.enchant == 0 && f.kick == 0 && f.acost == 0 && (self.s.smodes | m.offs) & cm == 0 && (f.spell == 0 || m.abils[f.spell as usize].cost.n == 0 && self.fixed(m.abils[f.spell as usize].op)) { if !self.cast(p, a)? { return Err(crate::state::bug()); } self.s.acts += 1; return Ok(true); } }
        let save = self.s; let ok = match a.k { 2 => self.cast(p, a)?, 5 => self.turn_up(p, a)?, 6 => self.cast_prepared(p, a)?, 7 => self.plot(p, a)?, _ => self.activate(p, a)? };
        if !ok { self.s = save; } else { self.s.acts += 1; } Ok(ok)
    }
    /// Cast a copy of a prepared creature's spell: its own object on the stack (a token copy), paid like that spell; the creature is no longer prepared.
    fn cast_prepared(&mut self, p: usize, a: Act) -> R<bool> {
        let m = self.m; let f = &m.faces[a.face as usize]; let e = self.new_ent(a.face, p)?; self.s.zone[e as usize] = zn::STACK; self.s.etok[e as usize / 64] |= 1 << (e as usize % 64); let r = self.now(e);
        let ab = f.spell; let ac = if ab != 0 { m.abils[ab as usize].cost } else { Span::default() };
        let mut it = It { op: if ab != 0 { m.abils[ab as usize].op } else { 0 }, ab, face: a.face, src: r, id: r, ctl: p as u8, k: Ak::Spell, flags: itf::COPY, ..It::default() };
        if !self.prepare(&mut it, p)? { return Ok(false); } let mana = &m.manas[f.cost as usize];
        let paid = if ac.n > 0 { self.pay_cost(ac, &it, p)? } else { self.pay_mana(p, mana, 0, 0)? }; if !paid { return Ok(false); }
        self.rel_clear(rel::PREPARED, a.r); if self.s.nst as usize + self.s.npend as usize >= NSTK { return Err(Stop::Full); } let n = self.s.nst as usize; self.s.st[n] = it; self.s.nst += 1; self.s.cast[p] = self.s.cast[p].saturating_add(1); self.touch();
        let ev = Ev { r: [r, pl(p), NO, NO, r], ..Ev::default() }; self.event(Trig::SpellCast_, &ev)?; self.event(Trig::SpellCastOrCopy_, &ev)?; Ok(true)
    }
    fn turn_up(&mut self, p: usize, a: Act) -> R<bool> { let m = self.m; let f = &m.faces[a.face as usize]; let l = m.li(f.morph); let it = It { src: a.r, ctl: p as u8, ..It::default() }; if !self.pay_cost(Span { at: l[0], n: l[1] }, &it, p)? { return Ok(false); } let Some(i) = self.bf(a.r) else { return Ok(false) }; self.s.fd &= !(1 << i); self.dirt(); if l[2] == 1 { self.ctr_add(a.r, ck::P1, 1, &it)?; } self.event(Trig::TurnFaceUp_, &Ev { r: [a.r, pl(p), NO, NO, NO], ..Ev::default() })?; Ok(true) }
    /// No step of this chain chooses modes or targets, so prepare() cannot refuse it.
    pub fn fixed(&self, mut o: Ix) -> bool { let m = self.m; while o != 0 { let op = &m.ops[o as usize]; if op.tgt != 0 || op.api == Api::Charm_ as u8 { return false; } o = op.sub; } true }
    fn play_land(&mut self, p: usize, a: Act) -> R<bool> { let it = It { src: a.r, ctl: p as u8, ..It::default() }; self.s.lands[p] += 1; let from = self.s.zone[a.r.e as usize]; let r = self.mv_at(a.r, zn::BF, 0, p, &it)?; self.flush_cz()?; if r.some() { self.event(Trig::LandPlayed_, &Ev { r: [r, pl(p), NO, NO, NO], from, ..Ev::default() })?; } Ok(true) }
    fn cast(&mut self, p: usize, a: Act) -> R<bool> {
        let cd0 = self.cost_delta(p, a.r, true); self.noctr = false; // before it moves: its own "costs less" statics work from the zone it is cast from
        let m = self.m; let f = &m.faces[a.face as usize]; let e = a.r.e as usize; let from = self.s.zone[e]; self.zdel(from, self.s.own[e] as usize, a.r.e); self.s.zcc[e] = self.s.zcc[e].wrapping_add(1); self.s.zone[e] = zn::STACK; let r = self.now(a.r.e);
        let ab = f.spell; let ac = if ab != 0 { m.abils[ab as usize].cost } else { Span::default() };
        let mut it = It { op: if ab != 0 { m.abils[ab as usize].op } else { 0 }, ab, face: a.face, src: r, id: r, ctl: p as u8, k: Ak::Spell, from, ..It::default() };
        // 601.2b: announce kicker before targets; each kicker cost the player pays sets a bit
        if f.kick != 0 { let l = m.li(f.kick); for k in 0..l.len() / 2 { let c = Span { at: l[2 * k], n: l[2 * k + 1] }; if self.can_cost(c, &it, p) && self.yes(Qk::Kick, p, &it)? { it.kick |= 1 << k; } } }
        if !self.prepare(&mut it, p)? { return Ok(false); }
        let mana = &m.manas[if ac.n > 0 { m.costs[ac.at as usize..(ac.at + ac.n) as usize].iter().find_map(|c| if let C::Mana(i) = c { Some(*i) } else { None }).unwrap_or(0) } else { f.cost } as usize];
        if mana.x > 0 { let hi = self.xmax(p, mana, 0); it.x = self.num(Qk::X, p, &it, 0, hi)? as i16; }
        if a.kind == 2 { it.flags |= itf::FLASHBACK; } if a.kind == 8 { it.flags |= itf::ADV; } if a.kind == 3 { it.flags |= itf::WARP; } if a.kind == 4 { it.flags |= itf::DOWN; it.op = 0; it.ab = 0; } self.free = a.kind == 1; self.cdelta = cd0;
        // 702.180a: Harmonize: you may tap an untapped creature you control; the cost is reduced by {X}, X its power
        if a.kind == 2 && f.harm { let c = self.s.ty[0] & self.s.ctl[p] & self.live() & !self.s.tap; if c != 0 && self.yes(Qk::Harm, p, &it)? { let mut l = List::new(); for i in bits(c) { l.push(self.sref(i)); } let t = self.one_of(Qk::HarmTap, p, &it, &l, false)?; if let Some(i) = self.bf(t) { let x = self.s.pw[i].max(0) as i32; self.s.tap |= 1 << i; self.touch(); self.cdelta -= x; } } } if it.modes != 0 { self.cdelta += self.mode_cost(&it); }
        let down = Mana { gen: 3, ..Mana::default() }; let paid = if a.kind == 4 { self.pay_mana(p, &down, 0, 0) } else if a.kind == 2 && f.fb != 0 || a.kind == 3 { let l = m.li(if a.kind == 2 { f.fb } else { f.warp }); self.pay_cost(Span { at: l[0], n: l[1] }, &it, p) } else if ac.n > 0 { self.pay_cost(ac, &it, p) } else { self.pay_mana(p, mana, it.x as i32, 0) }; self.cdelta = 0; self.free = false; if !paid? { return Ok(false); } it.spent = self.spent; if std::mem::take(&mut self.noctr) { it.flags |= itf::NOCTR; }
        if f.acost != 0 { let l = m.li(f.acost); let mut o = [0u16; 4]; let mut n = 0; for k in 0..(l.len() / 2).min(4) { if self.can_cost(Span { at: l[2 * k], n: l[2 * k + 1] }, &it, p) { o[n] = k as u16; n += 1; } } if n == 0 { return Ok(false); } let k = o[self.pick(Qk::Pay, p, &it, &o[..n])?] as usize; if !self.pay_cost(Span { at: l[2 * k], n: l[2 * k + 1] }, &it, p)? { return Ok(false); } }
        if it.kick != 0 { let l = m.li(f.kick); for k in 0..l.len() / 2 { if it.kick >> k & 1 != 0 && !self.pay_cost(Span { at: l[2 * k], n: l[2 * k + 1] }, &it, p)? { return Ok(false); } } }
        if self.s.nst as usize + self.s.npend as usize >= NSTK { return Err(Stop::Full); } let n = self.s.nst as usize; self.s.st[n] = it; self.s.nst += 1; self.s.cast[p] = self.s.cast[p].saturating_add(1); self.touch(); if (self.s.ncast as usize) < 24 { self.s.castlog[self.s.ncast as usize] = (r.e, p as u8); self.s.ncast += 1; }
        self.flush_cz()?; let e = Ev { r: [r, pl(p), NO, NO, r], ..Ev::default() }; self.event(Trig::SpellCast_, &e)?; self.event(Trig::SpellCastOrCopy_, &e)?; Ok(true)
    }
    /// 702.170a: pay the plot cost and exile the card from the hand; it remembers the turn.
    fn plot(&mut self, p: usize, a: Act) -> R<bool> { let m = self.m; let l = m.li(m.faces[a.face as usize].plot); let it = It { src: a.r, id: a.r, ctl: p as u8, face: a.face, ..It::default() }; if !self.pay_cost(Span { at: l[0], n: l[1] }, &it, p)? { return Ok(false); } let r = self.mv(a.r, zn::EXILE, &it)?; if r.some() { self.rel_set(rel::PLOT, r, Ref::of(self.s.turn))?; } Ok(true) }
    /// Tiered: the extra generic mana of the chosen modes (their ModeCost).
    fn mode_cost(&self, it: &It) -> i32 { let m = self.m; let mut c = it.op; while c != 0 && m.ops[c as usize].api != Api::Charm_ as u8 { c = m.ops[c as usize].sub; } if c == 0 { return 0; } let l = m.get(m.ops[c as usize].params, K::Choices_).map_or(&[][..], |l| m.li(l)); let mut x = 0; for k in 0..4 { let mi = (it.modes >> (4 * k) & 15) as usize; if mi == 0 || mi > l.len() { break; } if let Some(a) = m.get(m.ops[l[mi - 1] as usize].params, K::ModeCost_) { x += self.amt(a, it); } } x }
    fn activate(&mut self, p: usize, a: Act) -> R<bool> {
        let m = self.m; let ab = &m.abils[a.ab as usize]; let i = self.lki(a.r); let mut it = self.ctx(a.ab, a.r, p, if i != NOS { self.s.xp[i] as i16 } else { 0 }); it.face = a.face;
        if ab.k == Ak::Mana { it.id = a.r; if !self.pay_cost(ab.cost, &it, p)? { return Ok(false); } self.run(&mut it, ab.op, 0)?; return Ok(true); }
        let e = self.new_ent(a.face, p)?; self.s.zone[e as usize] = zn::STACK; it.id = self.now(e);
        if !self.prepare(&mut it, p)? { return Ok(false); }
        if let Some(C::Mana(k)) = m.costs[ab.cost.at as usize..(ab.cost.at + ab.cost.n) as usize].iter().find(|c| matches!(c, C::Mana(_))) { let mana = &m.manas[*k as usize]; if mana.x > 0 { let hi = self.xmax(p, mana, self.excl(ab.cost, &it)); it.x = self.num(Qk::X, p, &it, 0, hi)? as i16; } }
        if !self.pay_cost(ab.cost, &it, p)? { return Ok(false); }
        if ab.flags & af::LOYALTY != 0 { self.use_once(a.r, 0xffff)?; } let op = &m.ops[ab.op as usize]; if op.flags & of::LIMIT != 0 { if m.get(op.params, K::ActivationLimit_).is_some() { self.use_once(a.r, a.ab)?; } if m.get(op.params, K::GameActivationLimit_).is_some() { self.use_once(a.r, a.ab | 0x8000)?; } }
        if self.s.nst as usize + self.s.npend as usize >= NSTK { return Err(Stop::Full); } let n = self.s.nst as usize; self.s.st[n] = it; self.s.nst += 1; self.touch(); Ok(true)
    }

    // ---- resolving
    /// Run a chain of steps. Conditions are checked as each step comes; a step's own restrictions count as conditions for sub-abilities.
    pub fn run(&mut self, it: &mut It, mut o: Ix, mut d: u8) -> R {
        let m = self.m;
        while o != 0 { let op = &m.ops[o as usize]; it.d = d; let mut go = !(op.flags & of::COND != 0 && !self.cond(op.params, it) || d & 31 != 0 && op.flags & of::REST != 0 && !self.req(op.params, it));
            if go && op.flags & of::UNLESS != 0 { let paid = self.unless(it, o)?; go = paid == (m.get(op.params, K::UnlessSwitched_) == Some(1)); match m.get(op.params, K::UnlessResolveSubs_) { Some(W::WhenPaid) if !paid => return Ok(()), Some(W::WhenNotPaid) if paid => return Ok(()), _ => {} } }
            if crate::state::STEPTRACE.load(std::sync::atomic::Ordering::Relaxed) { eprintln!("   step {} op {o} go {go} src {:?}", APIS.get((op.api as usize).wrapping_sub(1)).map_or("?", |x| x.0), it.src); }
            if go { match API_FN[op.api as usize] { Some(f) => f(self, it, o)?, None => return Err(crate::state::bug()) } }
            o = op.sub; d += 1; }
        Ok(())
    }
    /// "Unless a player pays": each payer in turn may pay. True if someone paid.
    fn unless(&mut self, it: &mut It, o: Ix) -> R<bool> {
        let m = self.m; let ps = m.ops[o as usize].params; let Some(c) = m.get(ps, K::UnlessCost_) else { return Ok(false) }; let c = m.li(c); let c = Span { at: c[0], n: c[1] };
        let who = match m.get(ps, K::UnlessPayer_) { Some(d) => self.defined(d, it), None => { let mut l = List::new(); for k in 0..it.nt as usize { let r = it.t[k]; if r.some() { let q = pl(self.ctl(r)); if !l.has(q) { l.push(q); } } } l } };
        for r in who.s() { let Some(q) = r.player() else { continue }; let mut x = *it; x.ctl = q as u8; if self.can_cost(c, &x, q) && self.yes(Qk::PayUnless, q, &x)? { let save = self.s; if self.pay_cost(c, &x, q)? { return Ok(true); } self.s = save; } }
        Ok(false)
    }
    /// The top of the stack resolves (608).
    pub fn resolve(&mut self) -> R {
        let m = self.m; let n = self.s.nst as usize - 1; let mut it = self.s.st[n]; self.s.nst -= 1; self.touch();
        if it.nt > 0 { let mut any = false; for k in 0..it.nt as usize { if it.t[k].some() { if self.tgt_ok(&it, k) { any = true; } else { it.t[k] = NO; } } } if !any { if it.k == Ak::Spell && it.flags & itf::COPY == 0 { self.mv(it.src, if it.flags & itf::FLASHBACK != 0 { zn::EXILE } else { zn::GY }, &it)?; } else if it.flags & itf::COPY != 0 { self.cease(it.id.e); } else { self.cease(it.id.e); } return Ok(()); } }
        if it.k == Ak::Spell {
            let f = &m.faces[it.face as usize];
            if f.types & ty::PERMANENT != 0 || it.flags & itf::DOWN != 0 { self.etbx = it.x.clamp(0, 255) as u8; self.etbk = it.kick; self.etbdown = it.flags & itf::DOWN != 0; let r = self.mv_at(it.src, zn::BF, 0, it.ctl as usize, &it)?; if it.flags & itf::WARP != 0 { if let Some(i) = self.bf(r) { self.s.warp |= 1 << i; } } if f.enchant != 0 { if let Some(i) = self.bf(r) { self.s.att[i] = it.t[0]; self.dirt(); } } }
            else { { let op = it.op; self.run(&mut it, op, 0)?; } self.flush_cz()?; if self.cur(it.src) && self.s.zone[it.src.e as usize] == zn::STACK { let x = self.mv(it.src, if it.flags & (itf::FLASHBACK | itf::ADV) != 0 { zn::EXILE } else { zn::GY }, &it)?; if it.flags & (itf::ADV | itf::FLASHBACK) == itf::ADV && x.some() && self.s.zone[x.e as usize] == zn::EXILE { self.rel_set(rel::ADVENT, x, Ref::of(1))?; } } }
            return Ok(());
        }
        let a = &m.abils[it.ab as usize];
        let go = if it.k == Ak::Trig { (a.flags & af::COND == 0 || m.get(a.params, K::NoResolvingCheck_) == Some(1) || self.req(a.params, &it)) && match m.get(a.params, K::OptionalDecider_) { Some(d) => match self.dl(d, &it, |l| l.s().first().and_then(|r| r.player())) { Some(q) => self.yes(Qk::Yes, q, &it)?, None => false }, None => true } } else { true };
        if go { let op = it.op; self.run(&mut it, op, 0)?; self.flush_cz()?; if op == m.warpop && op != 0 { let r = self.now(it.src.e); if self.s.zone[r.e as usize] == zn::EXILE { self.rel_set(rel::WARP, r, Ref::of(self.s.turn))?; } } } self.cease(it.id.e); Ok(())
    }
}

/// Deposit the low bits of `x` into the set bits of `m`, lowest first (BMI2 PDEP).
#[inline] fn pdep(x: u64, m: u64) -> u64 { #[cfg(all(target_arch = "x86_64", not(feature = "scalar")))] { unsafe { core::arch::x86_64::_pdep_u64(x, m) } } #[cfg(not(all(target_arch = "x86_64", not(feature = "scalar"))))] { let (mut r, mut m, mut b) = (0u64, m, 1u64); while m != 0 { let low = m & m.wrapping_neg(); if x & b != 0 { r |= low; } m &= m - 1; b <<= 1; } r } }
