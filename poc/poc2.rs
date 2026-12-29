// Throwaway: a small engine in the planned layout, to measure what a turn costs before the real one is built.
#[path = "../src/perf.rs"] mod perf;
use std::hint::black_box;
type R<T> = Result<T, ()>;
#[derive(Clone, Copy, PartialEq)] enum S { End, Cre, You, Opp, Other, PowLe(i16), PowGe(i16), Kw(u8), NonLand }
#[derive(Clone, Copy, PartialEq)] #[repr(u16)] enum K { Num, Def, Sel, Pow, Tou }
#[derive(Clone, Copy, PartialEq)] enum Api { None, Draw, Damage, Destroy, Pump, Gain, PumpAll, Counter }
#[derive(Clone, Copy)] struct Op { api: Api, at: u16, n: u16, tgt: u8, players: bool, sub: u16 }
#[derive(Clone, Copy)] struct Face { cre: bool, land: u8, inst: bool, col: u8, pips: u8, cmc: u8, p: i16, t: i16, kw: u64, spell: u16, etb: u16, dies: u16, atk: u16, act: u16, act_cost: u8, anth: i16, asel: u8 }
struct M { f: Vec<Face>, ops: Vec<Op>, pr: Vec<(K, i16)>, sel: Vec<[S; 5]> }
const FLY: u64 = 1; const TRM: u64 = 2; const HST: u64 = 4; const VIG: u64 = 8; const LL: u64 = 16; const FS: u64 = 32; const DT: u64 = 64;
#[derive(Clone, Copy)] #[repr(C)] struct It { op: u16, src: u8, sslot: u8, ent: u8, ctl: u8, tgt: u8, tz: u8, x: i16, face: u16, spell: bool, pad: [u8; 3] }
#[derive(Clone, Copy)] #[repr(C)] struct Tmp { slot: u8, z: u8, p: i8, t: i8 }
#[derive(Clone, Copy)] #[repr(C, align(64))] struct St {
    ctl: [u64; 2], cre: u64, land: u64, tap: u64, sick: u64, atk: u64, blk: u64, stat: u64, lcol: [u64; 2], act: u64, dirty: u64, rng: u64, trig: u32,
    life: [i16; 2], turn: u16, ap: u8, nst: u8, nh: [u8; 2], nl: [u8; 2], ng: [u8; 2], ntmp: u8, rot: u8, landed: bool, over: u8, quiet: u8, chk: bool, prio: u32, acts: u32,
    pw: [i16; 64], tf: [i16; 64], dmg: [i16; 64], face: [u16; 64], ent: [u8; 64], ctr: [i8; 64], bof: [u8; 64], kw: [u64; 64],
    hand: [[u8; 16]; 2], lib: [[u8; 60]; 2], gy: [[u8; 60]; 2], tmp: [Tmp; 16], st: [It; 16],
    ef: [u8; 122], ez: [u8; 122], zcc: [u8; 122], slot: [u8; 122],
}
struct It64(u64); impl Iterator for It64 { type Item = usize; #[inline] fn next(&mut self) -> Option<usize> { if self.0 == 0 { None } else { let i = self.0.trailing_zeros(); self.0 &= self.0 - 1; Some(i as usize) } } }
#[inline] fn bits(m: u64) -> It64 { It64(m) }
#[derive(Clone, Copy)] struct Act { e: u8, slot: u8, op: u16, tgt: u8, kind: u8 }
struct G<'m> { m: &'m M, s: St, fast: bool, trace: [u64; 4] }
impl<'m> G<'m> {
    #[inline] fn rnd(&mut self, n: u32) -> u32 { let s = &mut self.s.rng; *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; (((*s >> 32) * n as u64) >> 32) as u32 }
    #[inline] fn get(&self, o: &Op, k: K) -> i16 { for p in &self.m.pr[o.at as usize..(o.at + o.n) as usize] { if p.0 == k { return p.1; } } 0 }
    fn select(&self, sel: u8, c: usize, me: usize, base: u64) -> u64 {
        let s = &self.s; let mut m = base; let mut slow = [S::End; 4]; let mut n = 0;
        for t in &self.m.sel[sel as usize] { match *t { S::End => break, S::Cre => m &= s.cre, S::You => m &= s.ctl[c], S::Opp => m &= s.ctl[c ^ 1], S::Other => m &= !(1u64.checked_shl(me as u32).unwrap_or(0)), S::NonLand => m &= !s.land, x => { slow[n] = x; n += 1; } } }
        for t in &slow[..n] { let mut o = 0; match *t { S::PowLe(v) => for i in bits(m) { if s.pw[i] <= v { o |= 1 << i } }, S::PowGe(v) => for i in bits(m) { if s.pw[i] >= v { o |= 1 << i } }, S::Kw(k) => for i in bits(m) { if s.kw[i] >> k & 1 != 0 { o |= 1 << i } }, _ => {} } m = o; }
        m
    }
    fn derive(&mut self) { // characteristics of dirty permanents
        let d = self.s.dirty & (self.s.ctl[0] | self.s.ctl[1]); self.s.dirty = 0; self.s.quiet = 0; self.s.chk = true;
        for i in bits(d) { let f = &self.m.f[self.s.face[i] as usize]; self.s.pw[i] = f.p + self.s.ctr[i] as i16; self.s.tf[i] = f.t + self.s.ctr[i] as i16; self.s.kw[i] = f.kw; }
        for j in bits(self.s.stat) { let f = &self.m.f[self.s.face[j] as usize]; let c = (self.s.ctl[1] >> j & 1) as usize; for i in bits(self.select(f.asel, c, j, d)) { self.s.pw[i] += f.anth; self.s.tf[i] += f.anth; } }
        for k in 0..self.s.ntmp as usize { let t = self.s.tmp[k]; let i = t.slot as usize; if d >> i & 1 != 0 && self.s.zcc[self.s.ent[i] as usize] == t.z { self.s.pw[i] += t.p as i16; self.s.tf[i] += t.t as i16; } }
    }
    fn trigger(&mut self, slot: usize, c: usize, op: u16) { if op != 0 { let mut tg = 255; let o = self.m.ops[op as usize]; if o.tgt != 0 { let t = self.targets(&o, c, slot); if t.0 == 0 && t.1 == 0 { return; } tg = self.pick_t(t, c); } self.push(It { op, src: slot as u8, sslot: slot as u8, ent: self.s.ent[slot], ctl: c as u8, tgt: tg, tz: self.tz(tg), x: 0, face: self.s.face[slot], spell: false, pad: [0; 3] }); } }
    #[inline] fn tz(&self, t: u8) -> u8 { if t < 64 { self.s.zcc[self.s.ent[t as usize] as usize] } else { 0 } }
    fn push(&mut self, i: It) { let n = self.s.nst as usize; if n < 16 { self.s.st[n] = i; self.s.nst += 1; } }
    #[inline] fn targets(&self, o: &Op, c: usize, me: usize) -> (u64, u8) { (self.select(o.tgt, c, me, self.s.ctl[0] | self.s.ctl[1]), if o.players { 3 } else { 0 }) }
    fn pick_t(&mut self, t: (u64, u8), c: usize) -> u8 { let n = t.0.count_ones() + (t.1 != 0) as u32; let k = self.rnd(n); if t.1 != 0 && k == n - 1 { return 64 + (c as u8 ^ 1); } let mut m = t.0; for _ in 0..k { m &= m - 1; } m.trailing_zeros() as u8 }
    fn enter(&mut self, e: usize, c: usize) {
        let live = self.s.ctl[0] | self.s.ctl[1]; if live == !0 { return; }
        let r = self.s.rot as u32; let i = ((!live).rotate_right(r).trailing_zeros() + r) as usize & 63; self.s.rot = (i as u8 + 1) & 63;
        let fi = self.s.ef[e] as usize; let f = self.m.f[fi]; let b = 1u64 << i; let s = &mut self.s;
        s.ctl[c] |= b; s.face[i] = fi as u16; s.ent[i] = e as u8; s.slot[e] = i as u8; s.ez[e] = 2; s.zcc[e] = s.zcc[e].wrapping_add(1); s.dmg[i] = 0; s.ctr[i] = 0; s.tap &= !b; s.atk &= !b; s.blk &= !b; s.sick |= b;
        s.cre = s.cre & !b | (f.cre as u64) << i; s.land = s.land & !b | ((f.land != 0) as u64) << i; for k in 0..2 { s.lcol[k] = s.lcol[k] & !b | ((f.land >> k & 1) as u64) << i; } s.act = s.act & !b | ((f.act != 0) as u64) << i;
        if f.anth != 0 { s.stat |= b; s.dirty = !0; } else { s.dirty |= b; } s.trig |= (f.dies != 0) as u32 | ((f.atk != 0) as u32) << 1;
        self.derive(); self.trigger(i, c, f.etb);
    }
    fn leave(&mut self, i: usize) { self.s.quiet = 0; self.s.chk = true; let b = 1u64 << i; let c = (self.s.ctl[1] >> i & 1) as usize; let s = &mut self.s; let e = s.ent[i] as usize; s.ctl[c] &= !b; s.ez[e] = 3; s.zcc[e] = s.zcc[e].wrapping_add(1); let o = (e >= 60) as usize; if s.ng[o] < 60 { s.gy[o][s.ng[o] as usize] = e as u8; s.ng[o] += 1; } if s.stat & b != 0 { s.stat &= !b; s.dirty = !0; } let f = self.m.f[s.face[i] as usize].dies; if self.s.trig & 1 != 0 { self.trigger(i, c, f); } }
    fn sba(&mut self) { if !self.s.chk && self.s.dirty == 0 { return; } self.s.chk = false; loop { if self.s.dirty != 0 { self.derive(); } if self.s.life[0] <= 0 || self.s.life[1] <= 0 { self.s.over = 1; return; } let mut d = 0u64; for i in bits(self.s.cre & (self.s.ctl[0] | self.s.ctl[1])) { d |= ((self.s.dmg[i] >= self.s.tf[i]) as u64) << i; } if d == 0 { return; } for i in bits(d) { self.leave(i); } } }
    fn draw(&mut self, c: usize) { self.s.quiet &= !(1 << c); let n = self.s.nl[c]; if n == 0 { self.s.over = 1; return; } let k = self.rnd(n as u32) as usize; let e = self.s.lib[c][k]; self.s.lib[c][k] = self.s.lib[c][n as usize - 1]; self.s.nl[c] -= 1; let h = self.s.nh[c] as usize; if h < 16 { self.s.hand[c][h] = e; self.s.nh[c] += 1; } self.s.ez[e as usize] = 1; }
    fn hurt(&mut self, t: u8, z: u8, n: i16, c: usize, kw: u64) { self.s.chk = true; if t >= 64 { if t != 255 { self.s.life[t as usize - 64] -= n; } } else if self.tz(t) == z { self.s.dmg[t as usize] += if kw & DT != 0 && n > 0 { 99 } else { n }; } if kw & LL != 0 { self.s.life[c] += n; } }
    fn run(&mut self, it: &It) -> R<()> { let mut o = it.op; while o != 0 { let op = self.m.ops[o as usize]; let c = it.ctl as usize;
        match op.api { Api::Draw => for _ in 0..self.get(&op, K::Num) { self.draw(c) }, Api::Gain => { self.s.life[c] += self.get(&op, K::Num) } Api::Damage => { let n = self.get(&op, K::Num); self.hurt(it.tgt, it.tz, n, c, 0) }
            Api::Destroy => if it.tgt < 64 && self.tz(it.tgt) == it.tz { self.leave(it.tgt as usize) }, Api::Counter => { let i = it.sslot as usize; if self.s.ent[i] == it.ent && (self.s.ctl[0] | self.s.ctl[1]) >> i & 1 != 0 { self.s.ctr[i] += 1; self.s.dirty |= 1 << i; } }
            Api::Pump => if it.tgt < 64 && (self.s.ntmp as usize) < 16 { self.s.tmp[self.s.ntmp as usize] = Tmp { slot: it.tgt, z: it.tz, p: self.get(&op, K::Pow) as i8, t: self.get(&op, K::Tou) as i8 }; self.s.ntmp += 1; self.s.dirty |= 1 << it.tgt; }
            Api::PumpAll => { let sel = self.get(&op, K::Sel) as u8; for i in bits(self.select(sel, c, it.sslot as usize, self.s.ctl[0] | self.s.ctl[1])) { if self.s.ntmp < 16 { self.s.tmp[self.s.ntmp as usize] = Tmp { slot: i as u8, z: self.tz(i as u8), p: self.get(&op, K::Pow) as i8, t: self.get(&op, K::Tou) as i8 }; self.s.ntmp += 1; self.s.dirty |= 1 << i; } } } Api::None => {} } o = op.sub; } Ok(()) }
    #[inline] fn pay_ok(&self, f: &Face, c: usize, un: u64) -> bool { un.count_ones() >= f.cmc as u32 && (f.pips == 0 || (un & self.s.lcol[f.col as usize]).count_ones() >= f.pips as u32) }
    fn legal(&self, c: usize, out: &mut [Act; 128]) -> usize { // every legal action with every target
        let mut n = 0; let un = self.s.ctl[c] & self.s.land & !self.s.tap; let main = self.s.ap as usize == c && self.s.nst == 0 && self.s.prio >> 31 != 0;
        if self.fast && !main && un == 0 { return 0; }
        for h in 0..self.s.nh[c] as usize { let e = self.s.hand[c][h]; let f = &self.m.f[self.s.ef[e as usize] as usize];
            if f.land != 0 { if main && !self.s.landed { out[n] = Act { e, slot: h as u8, op: 0, tgt: 255, kind: 0 }; n += 1; } continue; }
            if !(main || f.inst) || !self.pay_ok(f, c, un) { continue; }
            if f.spell != 0 && self.m.ops[f.spell as usize].tgt != 0 { let t = self.targets(&self.m.ops[f.spell as usize], c, 64); for i in bits(t.0) { if n < 120 { out[n] = Act { e, slot: h as u8, op: f.spell, tgt: i as u8, kind: 1 }; n += 1; } } if t.1 != 0 { for p in 0..2 { out[n] = Act { e, slot: h as u8, op: f.spell, tgt: 64 + p, kind: 1 }; n += 1; } } }
            else { out[n] = Act { e, slot: h as u8, op: f.spell, tgt: 255, kind: 1 }; n += 1; } if n > 118 { break; } }
        for i in bits(self.s.act & self.s.ctl[c]) { let f = &self.m.f[self.s.face[i] as usize]; if un.count_ones() >= f.act_cost as u32 && n < 120 { out[n] = Act { e: self.s.ent[i], slot: i as u8, op: f.act, tgt: 255, kind: 2 }; n += 1; } }
        n
    }
    fn pay(&mut self, col: u8, pips: u8, cmc: u8, c: usize) { let mut un = self.s.ctl[c] & self.s.land & !self.s.tap; let mut a = un & self.s.lcol[col as usize]; for _ in 0..pips { let b = a & a.wrapping_neg(); self.s.tap |= b; a ^= b; un &= !b; } let off = un & !self.s.lcol[col as usize]; let _ = off; for _ in 0..cmc - pips { let b = un & un.wrapping_neg(); self.s.tap |= b; un ^= b; } }
    fn prio(&mut self) -> R<()> { // both players in turn until all pass on an empty stack
        let mut p = self.s.ap as usize; let mut passes = 0; let mut buf = [Act { e: 0, slot: 0, op: 0, tgt: 0, kind: 0 }; 128];
        loop { self.sba(); if self.s.over != 0 { return Ok(()); } self.s.prio += 1; let mp = self.s.prio >> 31 != 0 && self.s.ap as usize == p && self.s.nst == 0;
            if self.s.nst == 0 && passes == 0 && self.s.quiet == 3 && !mp { return Ok(()); }
            let n = if !mp && self.s.quiet >> p & 1 != 0 { 0 } else { let n = self.legal(p, &mut buf); if n == 0 && !mp { self.s.quiet |= 1 << p; } n }; self.trace[0] += n as u64;
            let main = self.s.prio >> 31 != 0 && self.s.ap as usize == p; let go = n > 0 && self.rnd(100) < if main { 85 } else { 12 };
            if !go { passes += 1; if passes == 2 { if self.s.nst == 0 { return Ok(()); } self.s.nst -= 1; let it = self.s.st[self.s.nst as usize]; self.run(&it)?; if it.spell { let f = self.m.f[it.face as usize]; if f.cre || f.anth != 0 { self.enter(it.ent as usize, it.ctl as usize); } else { let o = it.ctl as usize; let k = self.s.ng[o] as usize; if k < 60 { self.s.gy[o][k] = it.ent; self.s.ng[o] += 1; } } } passes = 0; p = self.s.ap as usize; continue; } p ^= 1; continue; }
            let a = buf[self.rnd(n as u32) as usize]; passes = 0; self.s.acts += 1;
            if a.kind < 2 { let k = self.s.nh[p] as usize - 1; self.s.hand[p][a.slot as usize] = self.s.hand[p][k]; self.s.nh[p] -= 1; }
            match a.kind { 0 => { self.s.landed = true; self.enter(a.e as usize, p); self.trace[1] += 1; } 1 => { let fi = self.s.ef[a.e as usize] as u16; let f = self.m.f[fi as usize]; self.pay(f.col, f.pips, f.cmc, p); self.s.ez[a.e as usize] = 5; self.push(It { op: a.op, src: 255, sslot: 64, ent: a.e, ctl: p as u8, tgt: a.tgt, tz: self.tz(a.tgt), x: 0, face: fi, spell: true, pad: [0; 3] }); } _ => { let f = self.m.f[self.s.face[a.slot as usize] as usize]; self.pay(0, 0, f.act_cost, p); self.push(It { op: a.op, src: a.slot, sslot: a.slot, ent: a.e, ctl: p as u8, tgt: 255, tz: 0, x: 0, face: 0, spell: false, pad: [0; 3] }); } } } }
    fn combat(&mut self) -> R<()> { let c = self.s.ap as usize; let mut at = 0u64; let can = self.s.ctl[c] & self.s.cre & !self.s.tap; for i in bits(can) { if (self.s.sick >> i & 1 == 0 || self.s.kw[i] & HST != 0) && self.s.pw[i] > 0 && self.rnd(100) < 65 { at |= 1 << i; } }
        if at == 0 { return Ok(()); } self.s.atk = at; for i in bits(at) { if self.s.kw[i] & VIG == 0 { self.s.tap |= 1 << i; } self.s.bof[i] = 255; } if self.s.trig & 2 != 0 { for i in bits(at) { let f = self.m.f[self.s.face[i] as usize].atk; self.trigger(i, c, f); } } self.prio()?; if self.s.over != 0 { return Ok(()); }
        let live = |g: &Self| g.s.ctl[0] | g.s.ctl[1]; let mut bl = 0u64; for i in bits(self.s.ctl[c ^ 1] & self.s.cre & !self.s.tap) { if self.rnd(100) < 45 { let mut ok = self.s.atk & self.s.ctl[c] & !bl; let mut m = 0; for a in bits(ok) { if self.s.kw[a] & FLY == 0 || self.s.kw[i] & FLY != 0 { m |= 1 << a; } } ok = m; if ok != 0 { let a = ok.trailing_zeros() as usize; bl |= 1 << a; self.s.bof[a] = i as u8; self.s.blk |= 1 << i; } } }
        self.prio()?; if self.s.over != 0 { return Ok(()); }
        for step in 0..2 { let any = bits((self.s.atk | self.s.blk) & live(self)).any(|i| self.s.kw[i] & FS != 0); if step == 0 && !any { continue; } let mut hits = [(0u8, 0u8, 0i16, 0u8, 0u64); 64]; let mut n = 0;
            for a in bits(self.s.atk & live(self)) { let kw = self.s.kw[a]; let b = self.s.bof[a]; let bok = b != 255 && live(self) >> b & 1 != 0; if (kw & FS != 0) == (step == 0) { let p = self.s.pw[a]; if b == 255 { hits[n] = (64 + (c as u8 ^ 1), 0, p, c as u8, kw); n += 1; } else if bok { let need = if kw & DT != 0 { 1 } else { self.s.tf[b as usize] - self.s.dmg[b as usize] }; let q = if kw & TRM != 0 { p.min(need.max(0)) } else { p }; hits[n] = (b, self.tz(b), q, c as u8, kw); n += 1; if p > q { hits[n] = (64 + (c as u8 ^ 1), 0, p - q, c as u8, kw); n += 1; } } } if bok && (self.s.kw[b as usize] & FS != 0) == (step == 0) { hits[n] = (a as u8, self.tz(a as u8), self.s.pw[b as usize], c as u8 ^ 1, self.s.kw[b as usize]); n += 1; } }
            for h in &hits[..n] { self.hurt(h.0, h.1, h.2, h.3 as usize, h.4); } self.prio()?; if self.s.over != 0 { return Ok(()); } }
        self.s.atk = 0; self.s.blk = 0; Ok(()) }
    fn game(&mut self) -> R<()> { for c in 0..2 { for _ in 0..7 { self.draw(c); } }
        while self.s.over == 0 && self.s.turn < 60 { self.s.turn += 1; let c = self.s.ap as usize; self.s.landed = false; self.s.quiet &= !(1 << c); self.s.tap &= !self.s.ctl[c]; self.s.sick &= !self.s.ctl[c]; self.prio()?; if self.s.turn > 1 { self.draw(c); } self.prio()?;
            self.s.prio |= 1 << 31; self.prio()?; self.s.prio &= !(1 << 31); if self.s.over != 0 { break; } self.prio()?; self.combat()?; if self.s.over != 0 { break; } self.prio()?; self.s.prio |= 1 << 31; self.prio()?; self.s.prio &= !(1 << 31); self.prio()?;
            while self.s.nh[c] > 7 { self.s.nh[c] -= 1; } for k in 0..self.s.ntmp as usize { self.s.dirty |= 1 << self.s.tmp[k].slot; } self.s.ntmp = 0; self.s.dmg = [0; 64]; self.s.ap ^= 1; } Ok(()) }
}
fn world() -> M {
    let z = Face { cre: false, land: 0, inst: false, col: 0, pips: 0, cmc: 0, p: 0, t: 0, kw: 0, spell: 0, etb: 0, dies: 0, atk: 0, act: 0, act_cost: 0, anth: 0, asel: 0 };
    let e = S::End; let sel = vec![[e; 5], [S::Cre, e, e, e, e], [S::Cre, S::Opp, S::PowLe(3), e, e], [S::Cre, S::You, S::Other, e, e], [S::Cre, S::You, e, e, e], [S::Cre, S::Opp, e, e, e], [S::NonLand, S::Opp, S::PowGe(4), e, e], [S::Cre, S::Kw(0), e, e, e]];
    let mut pr = vec![]; let mut ops = vec![Op { api: Api::None, at: 0, n: 0, tgt: 0, players: false, sub: 0 }];
    let mut op = |api, ps: &[(K, i16)], tgt, players, sub| { let at = pr.len() as u16; pr.extend_from_slice(ps); ops.push(Op { api, at, n: ps.len() as u16, tgt, players, sub }); (ops.len() - 1) as u16 };
    let draw = op(Api::Draw, &[(K::Def, 0), (K::Num, 1)], 0, false, 0); let gain = op(Api::Gain, &[(K::Def, 0), (K::Num, 1)], 0, false, 0); let bolt = op(Api::Damage, &[(K::Def, 0), (K::Num, 3)], 1, true, 0); let kill = op(Api::Destroy, &[], 5, false, 0); let kill3 = op(Api::Destroy, &[], 2, false, gain);
    let pump = op(Api::Pump, &[(K::Def, 0), (K::Pow, 3), (K::Tou, 3)], 4, false, draw); let ping = op(Api::Damage, &[(K::Num, 2)], 1, true, 0); let all = op(Api::PumpAll, &[(K::Sel, 4), (K::Pow, 1), (K::Tou, 1)], 0, false, 0); let grow = op(Api::Counter, &[], 0, false, 0); let draw2 = op(Api::Draw, &[(K::Num, 2)], 0, false, 0);
    let mut f = vec![Face { land: 1, ..z }, Face { land: 2, ..z }, Face { land: 3, ..z }];
    let cr = |col, pips, cmc, p, t, kw| Face { cre: true, col, pips, cmc, p, t, kw, ..z };
    for c in 0..2u8 { f.extend_from_slice(&[cr(c, 1, 1, 2, 1, 0), cr(c, 1, 2, 2, 2, FLY), Face { etb: draw, ..cr(c, 1, 3, 2, 2, 0) }, Face { dies: gain, ..cr(c, 1, 2, 3, 1, 0) }, Face { atk: grow, ..cr(c, 1, 2, 2, 2, 0) }, Face { anth: 1, asel: 3, ..cr(c, 2, 3, 2, 2, 0) }, Face { etb: ping, ..cr(c, 2, 4, 3, 3, TRM) }, cr(c, 2, 5, 4, 4, FLY | LL), Face { act: grow, act_cost: 3, ..cr(c, 1, 2, 1, 3, VIG) }, cr(c, 1, 4, 4, 5, DT), cr(c, 2, 3, 3, 2, HST | FS),
        Face { inst: true, spell: bolt, col: c, pips: 1, cmc: 1, ..z }, Face { inst: true, spell: kill, col: c, pips: 2, cmc: 3, ..z }, Face { inst: true, spell: kill3, col: c, pips: 1, cmc: 2, ..z }, Face { inst: true, spell: pump, col: c, pips: 1, cmc: 2, ..z }, Face { spell: all, col: c, pips: 1, cmc: 2, ..z }, Face { spell: draw2, col: c, pips: 1, cmc: 3, ..z }, Face { anth: 1, asel: 4, col: c, pips: 2, cmc: 3, ..z }]); }
    M { f, ops, pr, sel }
}
fn start(m: &M, seed: u64) -> St { let mut s: St = unsafe { std::mem::zeroed() }; s.rng = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1; s.life = [20; 2]; s.nl = [60; 2]; for e in 0..120 { let c = e / 60; let k = e % 60; s.lib[c][k] = e as u8; s.ef[e] = if k < 24 { if k < 16 { 2 } else { (c ^ (k & 1)) as u8 } } else { let j = (k as u64 * 7 + seed * (3 + c as u64)) % 36; 3 + j as u8 }; let _ = &m; } s }
fn rate(n: u64, p: &perf::Perf, name: &str, mut f: impl FnMut(u64)) { let mut best = [u64::MAX; 5]; for _ in 0..30 { let a = p.read(); for i in 0..n { f(i); } let b = p.read(); if b[0] - a[0] < best[0] { for k in 0..5 { best[k] = b[k] - a[k]; } } } println!("{name:58} {:8.1} cycles {:8.1} instr", best[0] as f64 / n as f64, best[1] as f64 / n as f64); }
fn scale(m: &M) { for (n, name) in [(1usize, "1 thread"), (24, "24 threads, one per core"), (48, "48 threads")] { let t = std::time::Instant::now(); let done = std::sync::atomic::AtomicU64::new(0); let turns = std::sync::atomic::AtomicU64::new(0); let hash = std::sync::atomic::AtomicU64::new(0);
        std::thread::scope(|s| for k in 0..n { let (done, turns, hash) = (&done, &turns, &hash); s.spawn(move || { perf::pin(k); let (mut g, mut tu, mut h) = (0u64, 0u64, 0u64); while t.elapsed().as_millis() < 3000 { for _ in 0..200 { let mut x = G { m, s: start(m, g * 48 + k as u64 + 1), fast: true, trace: [0; 4] }; x.game().unwrap(); tu += x.s.turn as u64; h ^= x.s.rng; g += 1; } } use std::sync::atomic::Ordering::Relaxed; done.fetch_add(g, Relaxed); turns.fetch_add(tu, Relaxed); hash.fetch_xor(h, Relaxed); }); });
        let e = t.elapsed().as_secs_f64(); println!("{name:28} {:>12.0} games/s  {:>12.0} turns/s  ({:x})", done.load(std::sync::atomic::Ordering::Relaxed) as f64 / e, turns.load(std::sync::atomic::Ordering::Relaxed) as f64 / e, hash.load(std::sync::atomic::Ordering::Relaxed)); } }
fn story(m: &M) { let mut fp = 0u64; let mut end = [0u32; 4]; let mut len = [0u32; 7]; for g in 0..20000u64 { let mut x = G { m, s: start(m, g + 1), fast: true, trace: [0; 4] }; x.game().unwrap(); fp ^= x.s.rng.rotate_left((g % 63) as u32); let s = &x.s; end[if s.life[0] <= 0 { 1 } else if s.life[1] <= 0 { 0 } else if s.over != 0 { 2 } else { 3 }] += 1; len[(s.turn as usize / 10).min(6)] += 1; } println!("20,000 games: P0 wins {} P1 wins {} library ran out {} turn limit {}; fingerprint {:x} by length {:?}", end[0], end[1], end[2], end[3], fp, len); }
fn main() {
    let m = world(); if std::env::args().nth(1).as_deref() == Some("scale") { story(&m); return scale(&m); } let p = perf::Perf::new(); perf::pin(std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(5));
    println!("counters open {:?} raw {:?}", p.open(), p.read()); { let t = std::time::Instant::now(); let a = p.read(); let mut x = 0u64; while t.elapsed().as_millis() < 200 { x += 1; } let b = p.read(); println!("clock check: {:.2} GHz while busy", (b[0] - a[0]) as f64 / t.elapsed().as_nanos() as f64); } println!("state {} bytes, stack item {}, hot part (through kw) {}", std::mem::size_of::<St>(), std::mem::size_of::<It>(), std::mem::offset_of!(St, hand));
    for fast in [false, true] { let mut best = [f64::MAX; 5]; let mut info = String::new(); for rep in 0..12 { let (mut turns, mut pr, mut ac, mut lg, mut bf) = (0u64, 0u64, 0u64, 0u64, 0u64); let a = p.read(); for g in 0..3000u64 { let mut x = G { m: &m, s: start(&m, g + 1), fast, trace: [0; 4] }; x.game().unwrap(); turns += x.s.turn as u64; pr += x.s.prio as u64; ac += x.s.acts as u64; lg += x.trace[0]; bf += (x.s.ctl[0] | x.s.ctl[1]).count_ones() as u64; } let b = p.read(); if rep > 0 && ((b[0] - a[0]) as f64 / (turns as f64)) < best[0] { for k in 0..5 { best[k] = (b[k] - a[k]) as f64 / turns as f64; } info = format!("turns/game {:.1} priority points/turn {:.1} actions/turn {:.2} legal actions/point {:.1} final board {:.1}", turns as f64 / 3000., pr as f64 / turns as f64, ac as f64 / turns as f64, lg as f64 / pr as f64, bf as f64 / 3000.); } }
        println!("\nWHOLE GAMES early-out={fast}: {info}"); for k in 0..5 { print!("  {} {:.0}/turn", perf::NAMES[k], best[k]); } println!(); }
    // a mid-game position for the unit costs
    let mut g = G { m: &m, s: start(&m, 8), fast: false, trace: [0; 4] }; for e in 0..7 { g.enter(e, 0); g.enter(60 + e, 1); } for e in 24..31 { g.enter(e, 0); } for e in 84..91 { g.enter(e, 1); } for c in 0..2 { for _ in 0..5 { g.draw(c); } } g.s.nst = 0; g.s.prio = 1 << 31; g.sba(); let base = g.s; println!("\nUNIT COSTS, board of {}, {} static abilities", (base.ctl[0] | base.ctl[1]).count_ones(), base.stat.count_ones());
    let live = base.ctl[0] | base.ctl[1]; let mut dst = base; rate(2000, &p, "copy the whole state", |_| { dst = black_box(base); black_box(&dst); });
    rate(5000, &p, "select: creatures you control", |i| { black_box(g.select(black_box(4), (i & 1) as usize, 64, live)); }); rate(5000, &p, "select: opponent's creatures with power 3 or less", |i| { black_box(g.select(black_box(2), (i & 1) as usize, 64, live)); });
    rate(5000, &p, "rebuild one permanent", |i| { g.s.dirty = 1 << (i % 28); g.derive(); }); rate(2000, &p, "rebuild every permanent", |_| { g.s.dirty = !0; g.derive(); }); rate(5000, &p, "state-based checks, nothing to do", |_| { g.sba(); black_box(&g.s); });
    let mut buf = [Act { e: 0, slot: 0, op: 0, tgt: 0, kind: 0 }; 128]; let mut n = 0; rate(3000, &p, "all legal actions with all targets, own main phase", |_| { n = black_box(&g).legal(0, &mut buf); black_box(&buf); }); println!("    ({n} actions)"); g.s.prio = 0; rate(3000, &p, "all legal actions, other player's turn", |_| { n = black_box(&g).legal(1, &mut buf); black_box(&buf); }); println!("    ({n} actions)");
    // the same selector with one struct per permanent, and with pointers, for comparison
    #[derive(Clone)] struct Fat { ty: Vec<String>, ctl: u8, pw: i16, kw: Vec<String>, pad: [u64; 12] } let v: Vec<Box<Fat>> = bits(live).map(|i| Box::new(Fat { ty: vec![if base.cre >> i & 1 != 0 { "Creature".into() } else { "Land".into() }], ctl: (base.ctl[1] >> i & 1) as u8, pw: base.pw[i], kw: vec!["Flying".into()], pad: [i as u64; 12] })).collect();
    rate(2000, &p, "same selector, objects behind pointers, text types", |i| { let r: Vec<&Box<Fat>> = black_box(&v).iter().filter(|x| x.ty.iter().any(|t| t == "Creature") && x.ctl != (i & 1) as u8 && x.pw <= 3).collect(); black_box(&r); }); rate(200, &p, "same board, clone of the pointer version", |_| { black_box(black_box(&v).clone()); });
    let _ = (&v[0].kw, v[0].pad);
}
