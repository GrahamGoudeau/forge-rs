// Characteristics of every permanent, rebuilt from its face when something they could depend on changed (rule 613).
// @stat Continuous -: AddSVar AffectedZone MayPlay MayPlayWithoutManaCost Affected AffectedDefined AddPower AddToughness SetPower SetToughness AddKeyword AddType RemoveCardTypes RemoveCreatureTypes RemoveLandTypes RemoveSubTypes RemoveArtifactTypes AddAllCreatureTypes SetColor AddColor RemoveAllAbilities AddAbility AddTrigger AddStaticAbility AddReplacementEffect GainControl SetMaxHandSize RaiseMaxHandSize AdjustLandPlays
// @key Affected sel
// @key AffectedDefined def
// @key AddPower amt
// @key AddToughness amt
// @key SetPower amt
// @key SetToughness amt
// @key AddKeyword kws
// @key AddType types
// @key RemoveCardTypes bool
// @key RemoveCreatureTypes bool
// @key RemoveLandTypes bool
// @key RemoveSubTypes bool
// @key RemoveArtifactTypes bool
// @key AddAllCreatureTypes bool
// @key SetColor color
// @key AddColor color
// @key RemoveAllAbilities bool
// @key AddAbility abils
// @key AddTrigger trigs
// @key AddStaticAbility stats
// @key AddReplacementEffect repls
// @key GainControl def
// @key SetMaxHandSize amt
// @key RaiseMaxHandSize amt
// @key AdjustLandPlays amt
// @key AffectedZone zones
// @key AddSVar text
// @key MayPlay bool
// @key MayPlayWithoutManaCost bool
use crate::{ir::*, state::*};
/// In a type list: the type its source chose (rel::TYPE).
pub const CHOSEN: u16 = 0xffff;
#[derive(Clone, Copy, PartialEq)] #[repr(u8)] enum Wh { Perm, Tmp, Fl, Card }
/// One continuous effect while characteristics are being worked out. `set` is fixed the first time it applies (613.6).
#[derive(Clone, Copy)] struct Fe { set: B, ts: u16, ab: Ix, lay: u8, i: u8, w: Wh, on: bool }
const NF: usize = 64; const FZ: Fe = Fe { set: 0, ts: 0, ab: 0, lay: 0, i: 0, w: Wh::Perm, on: false };
impl<'m> G<'m> {
    pub fn ctx(&self, ab: Ix, src: Ref, ctl: usize, x: i16) -> It { let a = &self.m.abils[ab as usize]; It { ab, op: a.op, k: a.k, src, ctl: ctl as u8, x, ..It::default() } }
    #[inline] fn set_ty(&mut self, i: usize, t: u16) { let b = 1 << i; let mut d = self.s.types[i] ^ t; self.s.types[i] = t; while d != 0 { let k = d.trailing_zeros() as usize; d &= d - 1; if k < 13 { self.s.ty[k] ^= b; } } }
    #[inline] fn set_col(&mut self, i: usize, c: u8) { let b = 1 << i; let mut d = self.s.color[i] ^ c; self.s.color[i] = c; while d != 0 { self.s.col[d.trailing_zeros() as usize] ^= b; d &= d - 1; } }
    pub fn derive(&mut self) { #[cfg(feature = "prof")] { self.calls[1] += 1; } crate::prof!(self, 1, self.derive1()) }
    fn derive1(&mut self) {
        let m = self.m; let s = &mut self.s; s.dirty = false; s.quiet = 0; s.gen = s.gen.wrapping_add(1); s.chk = true; s.dyns = false;
        let all = s.ctl[0] | s.ctl[1]; let had = s.ctl[1]; s.ctl = [all & !s.bctl, all & s.bctl]; let on = all & !s.phased;
        s.ty = [0; 13]; s.col = [0; 5]; s.mc = [0; 6]; (s.trg, s.sta, s.rep, s.act, s.man, s.noab, s.subx, s.subo, s.big, s.hst) = (0, 0, 0, 0, 0, 0, 0, 0, 0, 0); s.rman = 0; s.lman = 0; s.saga = 0; s.mayp = false; s.cman = 0; (s.modes, s.smodes, s.rmodes, s.nga, s.nsubx) = (0, 0, 0, 0, 0); s.maxh = [7; 2]; s.xland = [0; 2];
        let mut fe = [FZ; NF]; let mut n = 0; let mut lay = 0u8; let mut kws = 0u64;
        #[cfg(feature = "prof")] let mut t = unsafe { core::arch::x86_64::_rdtsc() };
        let down = Face { types: ty::CREATURE, p: 2, t: 2, ..Face::default() };
        if s.fd & on != 0 {
            for i in bits(on) {
                let b: B = 1 << i; let f = if s.fd & b != 0 { &down } else { &m.faces[s.face[i] as usize] };
                s.pw[i] = f.p as i16; s.tf[i] = f.t as i16; s.kw[i] = f.kw; kws |= f.kw; s.types[i] = f.types; let c = if f.kw & kw::DEVOID != 0 { 0 } else { f.color }; s.color[i] = c;
                let k = f.kinds as B; s.trg |= (k >> Ak::Trig as u8 & 1) << i; s.sta |= (k >> Ak::Stat as u8 & 1) << i; s.rep |= (k >> Ak::Repl as u8 & 1) << i; s.act |= (k >> Ak::Act as u8 & 1 | (f.flags & ff::MODD != 0) as B) << i;
                let mut c = f.mana; if c != 0 { s.man |= b; if f.mn > 1 { s.big |= b; } if f.flags & ff::RMANA != 0 { s.rman |= b; } if f.lmana != 0 { s.lman |= b; } while c != 0 { s.mc[c.trailing_zeros() as usize] |= b; c &= c - 1; } }
                s.modes |= f.trigs; s.smodes |= f.stats; s.rmodes |= f.repls;
                if f.stats >> Stat::Continuous_ as u8 & 1 != 0 { for j in f.abils.at..f.abils.at + f.abils.n { let a = &m.abils[j as usize]; if a.k == Ak::Stat && m.get(a.params, K::MayPlay_).is_some() { s.mayp = true; } if a.k == Ak::Stat && a.mode == Stat::Continuous_ as u8 && a.zones >> zn::BF & 1 != 0 && n < NF && m.get(a.params, K::AffectedZone_).map_or(true, |z| z >> zn::BF & 1 != 0) { fe[n] = Fe { ts: s.tss[i], ab: j, lay: a.lay, i: i as u8, ..FZ }; n += 1; lay |= a.lay | (a.lay == 0) as u8; } } }
                if f.flags & ff::CMANA != 0 { s.dyns = true; s.cman |= b; }
                if m.faces[s.face[i] as usize].saga > 0 { s.saga |= b; }
                if f.flags & ff::DYNS != 0 { s.dyns = true; }
            }
        } else {
            // What each face gives its slot is cached in G by slot and checked against the slot's face; only slots whose face changed are worked out again.
            let c = &mut self.bc;
            let nem: u64 = { #[cfg(all(target_arch = "x86_64", not(feature = "scalar")))] { unsafe { use core::arch::x86_64::*;let ne = |k: usize| _mm512_cmpneq_epi16_mask(_mm512_loadu_si512(s.face.as_ptr().add(k) as *const _), _mm512_loadu_si512(c.face.as_ptr().add(k) as *const _)) as u64; ne(0) | ne(32) << 32 } } #[cfg(not(all(target_arch = "x86_64", not(feature = "scalar"))))] { let mut x = 0u64; for i in 0..NS { if s.face[i] != c.face[i] { x |= 1 << i; } } x } };
            {
                for i in bits(nem & on) { let b: B = 1 << i; let f = &m.faces[s.face[i] as usize]; c.face[i] = s.face[i];
                    c.pw[i] = f.p as i16; c.tf[i] = f.t as i16; c.kw[i] = f.kw; c.types[i] = f.types; c.color[i] = if f.kw & kw::DEVOID != 0 { 0 } else { f.color }; c.tr[i] = f.trigs; c.st[i] = f.stats; c.rp[i] = f.repls;
                    let k = f.kinds as B; let set = |m: &mut B, on: bool| if on { *m |= b } else { *m &= !b };
                    set(&mut c.trg, k >> Ak::Trig as u8 & 1 != 0); set(&mut c.sta, k >> Ak::Stat as u8 & 1 != 0); set(&mut c.rep, k >> Ak::Repl as u8 & 1 != 0); set(&mut c.act, k >> Ak::Act as u8 & 1 != 0 || f.flags & ff::MODD != 0);
                    set(&mut c.man, f.mana != 0); set(&mut c.big, f.mana != 0 && f.mn > 1); set(&mut c.rman, f.mana != 0 && f.flags & ff::RMANA != 0); set(&mut c.lman, f.lmana != 0); set(&mut c.cman, f.flags & ff::CMANA != 0); set(&mut c.saga, f.saga > 0); for q in 0..6 { set(&mut c.mc[q], f.mana >> q & 1 != 0); } set(&mut c.cont, f.stats >> Stat::Continuous_ as u8 & 1 != 0); set(&mut c.dyn_, f.flags & ff::DYNS != 0); }
                #[cfg(all(target_arch = "x86_64", not(feature = "scalar")))] unsafe { use core::arch::x86_64::*;
                let (lo, hi) = (on as u32, (on >> 32) as u32);
                for k in [0, 32] { let mk = if k == 0 { lo } else { hi }; _mm512_mask_storeu_epi16(s.pw.as_mut_ptr().add(k) as *mut _, mk, _mm512_loadu_si512(c.pw.as_ptr().add(k) as *const _)); _mm512_mask_storeu_epi16(s.tf.as_mut_ptr().add(k) as *mut _, mk, _mm512_loadu_si512(c.tf.as_ptr().add(k) as *const _)); _mm512_mask_storeu_epi16(s.types.as_mut_ptr().add(k) as *mut _, mk, _mm512_loadu_si512(c.types.as_ptr().add(k) as *const _)); }
                _mm512_mask_storeu_epi8(s.color.as_mut_ptr() as *mut _, on, _mm512_loadu_si512(c.color.as_ptr() as *const _));
                let (mut tr, mut st, mut rp) = (_mm512_setzero_si512(), _mm512_setzero_si512(), _mm512_setzero_si512());
                for k in 0..8 { let mk = (on >> (8 * k)) as u8; _mm512_mask_storeu_epi64(s.kw.as_mut_ptr().add(8 * k) as *mut _, mk, _mm512_loadu_si512(c.kw.as_ptr().add(8 * k) as *const _));
                    tr = _mm512_mask_or_epi64(tr, mk, tr, _mm512_loadu_si512(c.tr.as_ptr().add(8 * k) as *const _)); st = _mm512_mask_or_epi64(st, mk, st, _mm512_loadu_si512(c.st.as_ptr().add(8 * k) as *const _)); rp = _mm512_mask_or_epi64(rp, mk, rp, _mm512_loadu_si512(c.rp.as_ptr().add(8 * k) as *const _)); }
                s.modes = _mm512_reduce_or_epi64(tr) as u64; s.smodes = _mm512_reduce_or_epi64(st) as u64; s.rmodes = _mm512_reduce_or_epi64(rp) as u64; }
                #[cfg(not(all(target_arch = "x86_64", not(feature = "scalar"))))] { let (mut tr, mut st, mut rp) = (0u64, 0u64, 0u64); for i in bits(on) { s.pw[i] = c.pw[i]; s.tf[i] = c.tf[i]; s.types[i] = c.types[i]; s.color[i] = c.color[i]; s.kw[i] = c.kw[i]; tr |= c.tr[i]; st |= c.st[i]; rp |= c.rp[i]; } s.modes = tr; s.smodes = st; s.rmodes = rp; } }
            s.trg = c.trg & on; s.sta = c.sta & on; s.rep = c.rep & on; s.act = c.act & on; s.man = c.man & on; s.big = c.big & on; s.rman = c.rman & on; s.lman = c.lman & on; s.cman = c.cman & on; s.saga = c.saga & on; for q in 0..6 { s.mc[q] = c.mc[q] & on; } s.dyns = (c.dyn_ | c.cman) & on != 0;
            for i in bits(c.cont & on) { let f = &m.faces[s.face[i] as usize]; for j in f.abils.at..f.abils.at + f.abils.n { let a = &m.abils[j as usize]; if a.k == Ak::Stat && m.get(a.params, K::MayPlay_).is_some() { s.mayp = true; } if a.k == Ak::Stat && a.mode == Stat::Continuous_ as u8 && a.zones >> zn::BF & 1 != 0 && n < NF && m.get(a.params, K::AffectedZone_).map_or(true, |z| z >> zn::BF & 1 != 0) { fe[n] = Fe { ts: s.tss[i], ab: j, lay: a.lay, i: i as u8, ..FZ }; n += 1; lay |= a.lay | (a.lay == 0) as u8; } } }
        }
        // The type and color sets from the per-slot values, 64 slots at a time: one masked test per bit (AVX-512).
        #[cfg(all(target_arch = "x86_64", not(feature = "scalar")))] unsafe { use core::arch::x86_64::*; let t0 = _mm512_loadu_si512(s.types.as_ptr() as *const _); let t1 = _mm512_loadu_si512(s.types.as_ptr().add(32) as *const _);
            for k in 0..13 { let b = _mm512_set1_epi16(1 << k); s.ty[k] = (_mm512_test_epi16_mask(t0, b) as u64 | (_mm512_test_epi16_mask(t1, b) as u64) << 32) & on; }
            let c = _mm512_loadu_si512(s.color.as_ptr() as *const _); for k in 0..5 { s.col[k] = _mm512_test_epi8_mask(c, _mm512_set1_epi8(1 << k)) & on; } }
        #[cfg(not(all(target_arch = "x86_64", not(feature = "scalar"))))] { for k in 0..13 { let mut m = 0u64; for i in 0..NS { if s.types[i] >> k & 1 != 0 { m |= 1 << i; } } s.ty[k] = m & on; } for k in 0..5 { let mut m = 0u64; for i in 0..NS { if s.color[i] >> k & 1 != 0 { m |= 1 << i; } } s.col[k] = m & on; } }
        #[cfg(feature = "prof")] { let u = unsafe { core::arch::x86_64::_rdtsc() }; self.prof[8] += u - t; t = u; }
        let s = &mut self.s;
        for k in 0..s.ntmp as usize { let t = &s.tmp[k]; let l = match t.k { Tk::Regen | Tk::Prevent => 0, Tk::Kw1 => ly::ABIL, Tk::Pump => ly::MOD, Tk::SetPT => ly::SET, Tk::Types => ly::TYPE, Tk::Color => ly::COLOR, Tk::Ctl => ly::CTL, Tk::Switch => ly::SWITCH, Tk::None => 0, _ => ly::ABIL }; if n < NF { fe[n] = Fe { ts: t.ts, lay: l, i: k as u8, w: Wh::Tmp, ..FZ }; n += 1; lay |= l; } }
        for k in 0..s.nfl as usize { let f = &s.fl[k]; for &j in f.abs.iter().flat_map(|l| m.li(*l)) { let a = &m.abils[j as usize]; if a.k == Ak::Stat && m.get(a.params, K::MayPlay_).is_some() { s.mayp = true; } let b = 1u64 << (a.mode & 63); match a.k { Ak::Trig => s.modes |= b, Ak::Repl => s.rmodes |= b, Ak::Stat => { s.smodes |= b; s.dyns |= a.flags & af::DYN != 0; if a.mode == Stat::Continuous_ as u8 && n < NF { fe[n] = Fe { ts: f.ts, ab: j, lay: a.lay, i: k as u8, w: Wh::Fl, ..FZ }; n += 1; lay |= a.lay | (a.lay == 0) as u8; } } _ => {} } } }
        #[cfg(feature = "prof")] { let u = unsafe { core::arch::x86_64::_rdtsc() }; self.prof[9] += u - t; t = u; }
        if m.offs >> Stat::Continuous_ as u8 & 1 != 0 { self.s.dyns = true; for p in 0..2 { for z in [zn::HAND, zn::GY, zn::EXILE] { for q in 0..self.s.zn[p][z as usize] as usize { let e = self.list(z, p)[q]; let f = &m.faces[self.s.ef[e as usize] as usize]; if f.zones >> z & 1 != 0 { for j in f.abils.at..f.abils.at + f.abils.n { let a = &m.abils[j as usize]; if a.k == Ak::Stat && a.mode == Stat::Continuous_ as u8 && a.zones >> z & 1 != 0 && m.get(a.params, K::MayPlay_).is_some() { self.s.mayp = true; } if a.k == Ak::Stat && a.mode == Stat::Continuous_ as u8 && a.flags & af::CDA == 0 && a.zones >> z & 1 != 0 && n < NF { fe[n] = Fe { ts: 0, ab: j, lay: a.lay, i: e, w: Wh::Card, ..FZ }; n += 1; lay |= a.lay | (a.lay == 0) as u8; } } } } } } }
        #[cfg(feature = "prof")] { let u = unsafe { core::arch::x86_64::_rdtsc() }; self.prof[10] += u - t; t = u; }
        #[cfg(feature = "prof")] { if lay == 0 { self.calls[13] += 1; } }
        if lay != 0 {
            for i in 1..n { let mut j = i; while j > 0 && fe[j - 1].ts > fe[j].ts { fe.swap(j - 1, j); j -= 1; } }
            if lay & !ly::MOD == 0 && lay != 0 { self.layer(ly::MOD, &mut fe, &mut n, on); } else { let mut l = lay; while l != 0 { let b = l & l.wrapping_neg(); self.layer(b, &mut fe, &mut n, on); let all = fe[..n].iter().fold(0u8, |x, f| x | f.lay); l = all & !(b | (b - 1)); } self.rules(&fe[..n]); for i in bits(on) { kws |= self.s.kw[i]; } }
        }
        #[cfg(feature = "prof")] { let u = unsafe { core::arch::x86_64::_rdtsc() }; self.prof[11] += u - t; t = u; }
        // tap mana abilities with a condition ("activate only if ..."): their colors count while it holds
        for i in bits(self.s.cman & on) { let f = &m.faces[self.s.face[i] as usize]; for j in f.abils.at..f.abils.at + f.abils.n { let a = &m.abils[j as usize]; if a.k != Ak::Mana || a.cost.n != 1 || m.costs[a.cost.at as usize] != C::Tap { continue; } let op = &m.ops[a.op as usize]; if op.flags & of::REST == 0 || op.flags & of::LIMIT != 0 { continue; } let Some(l) = m.get(op.params, K::Produced_) else { continue }; let it = self.ctx(j, self.sref(i), self.sctl(i), 0); if !self.req(op.params, &it) { continue; } let mut c = m.li(l)[1] as u8; self.s.man |= 1 << i; while c != 0 { self.s.mc[(c.trailing_zeros() as usize).min(5)] |= 1 << i; c &= c - 1; } } }
        let s = &mut self.s; s.plain = lay == 0 && !s.dyns; for i in 0..NS { s.pw[i] += s.p1[i] as i16; s.tf[i] += s.p1[i] as i16; }
        let _ = kws; s.hst = 0; #[cfg(all(target_arch = "x86_64", not(feature = "scalar")))] for k in 0..8 { s.hst |= (unsafe { use core::arch::x86_64::*; _mm512_test_epi64_mask(_mm512_loadu_si512(s.kw.as_ptr().add(8 * k) as *const _), _mm512_set1_epi64(kw::HASTE as i64)) } as B) << (8 * k); } #[cfg(not(all(target_arch = "x86_64", not(feature = "scalar"))))] for i in 0..NS { if s.kw[i] & kw::HASTE != 0 { s.hst |= 1 << i; } } s.hst &= on; // haste after layers, 8 slots a test
        let moved = (had ^ s.ctl[1]) & all; if moved != 0 { s.sick |= moved; s.atk &= !moved; s.blk &= !moved; }
        #[cfg(feature = "prof")] { let u = unsafe { core::arch::x86_64::_rdtsc() }; self.prof[12] += u - t; t = u; }
    }
    /// What derive() would do after one plain permanent entered slot `i` of a plain battlefield that was up to date: only that slot changes (and, as in derive, counters are added again to the slots of objects that left).
    pub fn derive_slot(&mut self, i: usize) -> bool {
        let m = self.m; let s = &mut self.s; let b: B = 1 << i; let down = Face { types: ty::CREATURE, p: 2, t: 2, ..Face::default() }; let f = if s.fd & b != 0 { &down } else { &m.faces[s.face[i] as usize] };
        if !s.plain || f.stats >> Stat::Continuous_ as u8 & 1 != 0 || f.flags & (ff::DYNS | ff::CMANA) != 0 { return false; }
        s.dirty = false; s.quiet = 0; s.gen = s.gen.wrapping_add(1); s.chk = true;
        s.pw[i] = f.p as i16; s.tf[i] = f.t as i16; s.kw[i] = f.kw; s.types[i] = f.types; let c = if f.kw & kw::DEVOID != 0 { 0 } else { f.color }; s.color[i] = c;
        let mut t = f.types & 0x1fff; while t != 0 { s.ty[t.trailing_zeros() as usize] |= b; t &= t - 1; } let mut c = c; while c != 0 { s.col[c.trailing_zeros() as usize] |= b; c &= c - 1; }
        let k = f.kinds as B; s.trg |= (k >> Ak::Trig as u8 & 1) << i; s.sta |= (k >> Ak::Stat as u8 & 1) << i; s.rep |= (k >> Ak::Repl as u8 & 1) << i; s.act |= (k >> Ak::Act as u8 & 1 | (f.flags & ff::MODD != 0) as B) << i;
        let mut c = f.mana; if c != 0 { s.man |= b; if f.mn > 1 { s.big |= b; } if f.flags & ff::RMANA != 0 { s.rman |= b; } if f.lmana != 0 { s.lman |= b; } while c != 0 { s.mc[c.trailing_zeros() as usize] |= b; c &= c - 1; } }
        s.modes |= f.trigs; s.smodes |= f.stats; s.rmodes |= f.repls;
        let on = (s.ctl[0] | s.ctl[1]) & !s.phased; for j in 0..NS { if on >> j & 1 == 0 || j == i { s.pw[j] += s.p1[j] as i16; s.tf[j] += s.p1[j] as i16; } }
        if m.faces[s.face[i] as usize].saga > 0 { s.saga |= b; } if f.kw & kw::HASTE != 0 { s.hst |= b; } true
    }
    fn fe_it(&self, f: &Fe) -> It { match f.w { Wh::Perm => self.ctx(f.ab, self.sref(f.i as usize), self.sctl(f.i as usize), self.s.xp[f.i as usize] as i16), Wh::Fl => { let q = &self.s.fl[f.i as usize]; self.ctx(f.ab, q.id, q.ctl as usize, q.x) } _ => self.ctx(f.ab, self.now(f.i), self.s.own[f.i as usize] as usize, 0) } }
    fn layer(&mut self, l: u8, fe: &mut [Fe; NF], n: &mut usize, on: B) {
        let m = self.m; let mut k = 0;
        while k < *n { let f = fe[k]; k += 1; if f.lay & l == 0 { continue; }
            if f.w == Wh::Tmp { let t = self.s.tmp[f.i as usize]; if let Some(i) = self.bf(t.r) { self.tmp_apply(&t, i, fe, n); } continue; }
            let a = &m.abils[f.ab as usize]; let it = self.fe_it(&f); let g = |q: K| m.get(a.params, q);
            if !f.on { if f.w == Wh::Perm && self.s.noab >> f.i & 1 != 0 && a.flags & af::CDA == 0 { fe[k - 1].lay = 0; continue; } if a.flags & af::COND != 0 && !self.req(a.params, &it) { fe[k - 1].lay = 0; continue; } let set = if a.flags & af::CDA != 0 { 1 << f.i } else { let base = match g(K::AffectedDefined_) { Some(d) => self.dmask(d, &it), None => if g(K::Affected_).is_some() { on } else { 0 } }; match g(K::Affected_) { Some(x) if base != 0 => self.select(x, base, &it), _ => base } }; fe[k - 1].set = set; fe[k - 1].on = true; }
            let set = fe[k - 1].set; if set == 0 { continue; } let each = a.flags & af::EACH != 0;
            match l {
                ly::CTL => if let Some(d) = g(K::GainControl_) { if let Some(p) = self.dl(d, &it, |l| l.s().first().and_then(|r| r.player())) { self.s.ctl[p] |= set; self.s.ctl[p ^ 1] &= !set; } },
                ly::TYPE => { let fl = [(K::RemoveCardTypes_, tyf::REPLACE), (K::RemoveCreatureTypes_, tyf::NOCRE), (K::RemoveSubTypes_, tyf::NOSUB), (K::RemoveLandTypes_, tyf::NOLAND), (K::AddAllCreatureTypes_, tyf::ALLSUB), (K::RemoveArtifactTypes_, 0)].iter().fold(0, |x, q| if g(q.0) == Some(1) { x | q.1 } else { x }); let l = g(K::AddType_).unwrap_or(0); let ch = self.rel_get(rel::TYPE, it.src).map_or(0, |r| r.u()); for i in bits(set) { self.type_apply(i, l, fl, ch); } }
                ly::COLOR => for i in bits(set) { let c = if let Some(c) = g(K::SetColor_) { c as u8 } else { self.s.color[i] | g(K::AddColor_).unwrap_or(0) as u8 }; self.set_col(i, c); },
                ly::ABIL => { if g(K::RemoveAllAbilities_) == Some(1) { for i in bits(set) { self.no_abil(i); } } if let Some(w) = g(K::AddKeyword_) { let w = m.kws[w as usize]; for i in bits(set) { self.s.kw[i] |= w; } } for q in [K::AddAbility_, K::AddTrigger_, K::AddStaticAbility_, K::AddReplacementEffect_] { if let Some(v) = g(q) { for i in bits(set) { self.grant(i, v, f.ts, fe, n); } } } }
                ly::CDA | ly::SET => for i in bits(set) { let j; let q = if each { j = self.affected(&it, i); &j } else { &it }; if let Some(v) = g(K::SetPower_) { self.s.pw[i] = self.amt(v, q) as i16; } if let Some(v) = g(K::SetToughness_) { self.s.tf[i] = self.amt(v, q) as i16; } },
                ly::MOD => { let (vp, vt) = (g(K::AddPower_).unwrap_or(0), g(K::AddToughness_).unwrap_or(0)); if each { for i in bits(set) { let j = self.affected(&it, i); let (p, t) = (self.amt(vp, &j), self.amt(vt, &j)); self.s.pw[i] += p as i16; self.s.tf[i] += t as i16; } } else { let (p, t) = (self.amt(vp, &it) as i16, self.amt(vt, &it) as i16); for i in bits(set) { self.s.pw[i] += p; self.s.tf[i] += t; } } }
                _ => {}
            }
        }
    }
    /// The battlefield slots of a Defined, without building its list for the usual ones (the source, what it is attached to).
    fn dmask(&self, d: Ix, it: &It) -> B { match self.m.defs[d as usize] { D::SelfCard => self.bf(it.src).map_or(0, |i| 1 << i), D::AttachedTo => { let i = self.lki(it.src); if i != NOS && self.s.att[i].some() { self.bf(self.s.att[i]).map_or(0, |j| 1 << j) } else { 0 } } _ => self.dl(d, it, |l| l.s().iter().filter_map(|r| self.bf(*r)).fold(0, |b, i| b | 1 << i)) } }
    fn affected(&self, it: &It, i: usize) -> It { let mut j = *it; j.src = self.sref(i); j.ctl = self.sctl(i) as u8; j }
    fn tmp_apply(&mut self, t: &Tmp, i: usize, fe: &mut [Fe; NF], n: &mut usize) {
        let m = self.m; match t.k { Tk::None | Tk::DieExile => {} Tk::Pump => { self.s.pw[i] += t.a; self.s.tf[i] += t.b; } Tk::Kw => self.s.kw[i] |= m.kws[t.a as usize], Tk::NoKw => self.s.kw[i] &= !m.kws[t.a as usize], Tk::SetPT => { if t.a != i16::MIN { self.s.pw[i] = t.a; } if t.b != i16::MIN { self.s.tf[i] = t.b; } }
            Tk::Types => { let ch = self.rel_get(rel::TYPE, t.src).map_or(0, |r| r.u()); self.type_apply(i, t.a as u16, t.b, ch) } Tk::Color => { let c = if t.b != 0 { t.a as u8 } else { self.s.color[i] | t.a as u8 }; self.set_col(i, c); } Tk::NoAbil => self.no_abil(i), Tk::Abils => self.grant(i, t.a as u16, t.ts, fe, n), Tk::Ctl => { let p = t.a as usize & 1; self.s.ctl[p] |= 1 << i; self.s.ctl[p ^ 1] &= !(1 << i); } Tk::Switch => { let x = self.s.pw[i]; self.s.pw[i] = self.s.tf[i]; self.s.tf[i] = x; } Tk::Kw1 => self.s.kw[i] |= 1u64 << (t.a as u32 & 63), Tk::Regen | Tk::Prevent => {} }
    }
    fn no_abil(&mut self, i: usize) { let b: B = 1 << i; let s = &mut self.s; s.kw[i] = 0; s.noab |= b; s.trg &= !b; s.sta &= !b; s.rep &= !b; s.act &= !b; s.man &= !b; s.big &= !b; for c in &mut s.mc { *c &= !b; } let mut k = 0; for j in 0..s.nga as usize { let g = s.ga[j]; if g.0 as usize != i { s.ga[k] = g; k += 1; } } s.nga = k as u8; }
    fn sub_add(&mut self, i: usize, x: u16) { let s = &mut self.s; if (s.nsubx as usize) < s.sx.len() { s.sx[s.nsubx as usize] = (i as u8, x); s.nsubx += 1; s.subx |= 1 << i; } }
    /// `ch` is the chosen subtype of the source, for CHOSEN in the list.
    fn type_apply(&mut self, i: usize, l: Ix, fl: i16, ch: u16) {
        let m = self.m; let v = m.li(l); let add = v.first().copied().unwrap_or(0); let mut t = self.s.types[i]; if fl & tyf::REPLACE != 0 { t &= !ty::CARD; } self.set_ty(i, t | add);
        let drop = |x: u16| -> bool { let cre = m.cresub[x as usize / 64] >> (x % 64) & 1 != 0; fl & tyf::NOSUB != 0 || fl & tyf::NOCRE != 0 && cre || fl & tyf::NOLAND != 0 && !cre || fl & tyf::REPLACE != 0 && (if cre { (t | add) & (ty::CREATURE | ty::KINDRED) == 0 } else { true }) };
        if fl & (tyf::REPLACE | tyf::NOCRE | tyf::NOSUB | tyf::NOLAND) != 0 { let old = self.s.subo >> i & 1 != 0; let f = &m.faces[self.s.face[i] as usize]; let mut k = 0; let s = &mut self.s; for j in 0..s.nsubx as usize { let x = s.sx[j]; if x.0 as usize != i || !drop(x.1) { s.sx[k] = x; k += 1; } } s.nsubx = k as u8; s.subo |= 1 << i; if !old { for x in &m.lists[f.subs.at as usize..(f.subs.at + f.subs.n) as usize] { if !drop(*x) { self.sub_add(i, *x); } } } if fl & tyf::NOCRE != 0 { self.s.kw[i] &= !kw::CHANGELING; } if fl & tyf::NOLAND != 0 { self.no_abil(i); } }
        if fl & tyf::ALLSUB != 0 { self.s.kw[i] |= kw::CHANGELING; }
        for x in v.iter().skip(1) { let x = &if *x == CHOSEN { if ch == 0 { continue; } ch } else { *x }; self.sub_add(i, *x); if let Some(c) = m.basic.iter().position(|b| b == x) { if self.s.types[i] & ty::LAND != 0 { self.s.man |= 1 << i; self.s.mc[c] |= 1 << i; } } }
    }
    fn grant(&mut self, i: usize, l: Ix, ts: u16, fe: &mut [Fe; NF], n: &mut usize) {
        let m = self.m; for &j in m.li(l) { let a = &m.abils[j as usize]; let b = 1u64 << (a.mode & 63); let q: B = 1 << i; let s = &mut self.s; if (s.nga as usize) < NGA { s.ga[s.nga as usize] = (i as u8, j); s.nga += 1; }
            match a.k { Ak::Trig => { s.trg |= q; s.modes |= b; } Ak::Repl => { s.rep |= q; s.rmodes |= b; } Ak::Stat => { s.sta |= q; s.smodes |= b; s.dyns |= a.flags & af::DYN != 0; if a.mode == Stat::Continuous_ as u8 && *n < NF { fe[*n] = Fe { ts, ab: j, lay: a.lay, i: i as u8, ..FZ }; *n += 1; } } _ => s.act |= q } }
    }
    /// Continuous effects that change what players may do. They have no layer.
    fn rules(&mut self, fe: &[Fe]) { let m = self.m; for f in fe { if f.w == Wh::Tmp || f.ab == 0 { continue; } let a = &m.abils[f.ab as usize]; if a.lay != 0 { continue; } let it = self.fe_it(f); if f.w == Wh::Perm && self.s.noab >> f.i & 1 != 0 || a.flags & af::COND != 0 && !self.req(a.params, &it) { continue; } let g = |q: K| m.get(a.params, q); let Some(who) = g(K::Affected_) else { continue };
        for p in 0..2 { if !self.is(who, pl(p), &it) { continue; } if let Some(v) = g(K::SetMaxHandSize_) { self.s.maxh[p] = self.amt(v, &it).clamp(0, 255) as u8; } if let Some(v) = g(K::RaiseMaxHandSize_) { self.s.maxh[p] = (self.s.maxh[p] as i32 + self.amt(v, &it)).clamp(0, 255) as u8; } if let Some(v) = g(K::AdjustLandPlays_) { self.s.xland[p] = (self.s.xland[p] as i32 + self.amt(v, &it)).clamp(0, 100) as u8; } } } }
}
