// Reading the state: selectors, defined objects, amounts, conditions. Nothing here changes the game.
use crate::{ir::*, state::*};
impl<'m> G<'m> {
    /// Slots of `base` that the selector accepts. Tests with a ready mask are ANDed; the others run on what is left.
    pub fn select(&self, sel: Ix, base: B, it: &It) -> B {
        let m = self.m; let s = &self.s; let mut out = 0; let mut a = base; let mut slow = [(S::End, false); 8]; let mut ns = 0; let mut not = false; let mut i = sel as usize; let all = base;
        loop {
            let t = m.sels[i]; i += 1;
            let k: B = match t {
                S::End | S::Or => { for (t, n) in &slow[..ns] { if a == 0 { break; } let mut o = 0; for j in bits(a) { let ok = match *t { S::Sub(x) | S::CSub(x) if s.slot[s.ent[j] as usize] as usize == j => self.sub_at(j, x), _ => self.test1(*t, self.sref(j), it) }; if ok != *n { o |= 1 << j; } } a = o; } out |= a; if t == S::End { return out; } a = base; ns = 0; not = false; continue; }
                S::Not => { not = !not; continue; } S::IsCard => all, S::Types(t) if t & !0x1fff == 0 => { let mut k = 0; let mut b = t; while b != 0 { k |= s.ty[b.trailing_zeros() as usize]; b &= b - 1; } k }
                S::YouCtrl => s.ctl[it.ctl as usize], S::OppCtrl => s.ctl[it.ctl as usize ^ 1], S::Tapped => s.tap, S::Attacking => s.atk, S::Blocking => s.blk, S::Blocked => s.blkd & s.atk, S::Unblocked => s.atk & !s.blkd, S::Sick => s.sick, S::Token => s.tok, S::FaceDown => s.fd,
                S::IsSelf => { let i = self.lki(it.src); if i != NOS { 1 << i } else { 0 } } S::Other => { let i = self.lki(it.src); if i != NOS { !(1 << i) } else { !0 } } S::AttachedTo => { let i = self.lki(it.src); if i != NOS { self.bf(s.att[i]).map_or(0, |j| 1 << j) } else { 0 } }
                S::Color(c) => { let mut k = 0; for j in 0..5 { if c >> j & 1 != 0 { k |= s.col[j]; } } k } S::InZone(z) => if z == zn::BF { all } else { 0 }, S::Never | S::Player | S::You | S::Opponent => 0,
                t => { if ns == 8 { return 0; } slow[ns] = (t, not); ns += 1; not = false; continue; }
            };
            a &= if not { !k } else { k }; not = false;
        }
    }
    /// The same question for one object anywhere, or a player.
    pub fn is(&self, sel: Ix, r: Ref, it: &It) -> bool {
        let m = self.m; let mut i = sel as usize; let mut ok = true; let mut not = false;
        loop { let t = m.sels[i]; i += 1; match t { S::End => return ok, S::Or => { if ok { return true; } ok = true; not = false; } S::Not => not = !not, t => { if ok && self.test1(t, r, it) == not { ok = false; } not = false; } } }
    }
    pub fn test1(&self, t: S, r: Ref, it: &It) -> bool {
        let s = &self.s; let you = it.ctl as usize; let p = r.player(); let i = self.lki(r); let on = |b: B| i != NOS && b >> i & 1 != 0;
        if let Some(p) = p { return match t { S::Player => true, S::You | S::YouCtrl | S::YouOwn => p == you, S::Opponent | S::OppCtrl | S::OppOwn | S::Other => p != you, S::Is(d) => self.dl(d, it, |l| l.has(r)), S::Ext(f, a) => TEST_FN[f as usize].map_or(false, |f| f(self, r, it, a)), S::Ctr(c, k, n) => c.t(self.ctrn(r, k), self.amt(n, it)), S::InZone(_) => false, _ => false }; }
        match t {
            S::Player | S::You | S::Opponent | S::Never | S::End | S::Or | S::Not => false, S::IsCard => true, S::Types(t) => self.types(r) & t != 0, S::AllTypes(t) => self.types(r) & t == t, S::Color(c) => self.color(r) & c != 0, S::Colors(c, n) => c.t(self.color(r).count_ones() as i32, n as i32), S::Sub(x) | S::CSub(x) => self.has_sub(r, x), S::Kw(k) => self.kwo(r) >> k & 1 != 0,
            S::IsSelf => r.e == it.src.e, S::Other => r.e != it.src.e, S::YouCtrl => self.ctl(r) == you, S::OppCtrl => self.ctl(r) != you, S::YouOwn => s.own[r.e as usize] as usize == you, S::OppOwn => s.own[r.e as usize] as usize != you,
            S::Token => on(s.tok), S::Tapped => on(s.tap), S::Attacking => on(s.atk), S::Blocking => on(s.blk), S::Blocked => on(s.blkd & s.atk), S::Unblocked => on(s.atk & !s.blkd), S::Sick => on(s.sick), S::FaceDown => on(s.fd),
            S::AttachedTo => { let j = self.lki(it.src); j != NOS && s.att[j].e == r.e } S::AttachedSrc => i != NOS && s.att[i].e == it.src.e, S::Attached => i != NOS && s.att[i].some(), S::Enchanted | S::Equipped => bits(self.live()).any(|j| s.att[j] == r && if t == S::Enchanted { s.types[j] & ty::ENCHANTMENT != 0 } else { s.types[j] & ty::ARTIFACT != 0 }),
            S::Power(c, n) => c.t(self.power(r), self.amt(n, it)), S::Tough(c, n) => c.t(self.tough(r), self.amt(n, it)), S::Cmc(c, n) => c.t(self.cmc(r), self.amt(n, it)), S::Ctr(c, k, n) => c.t(self.ctrn(r, k), self.amt(n, it)),
            S::InZone(z) => if z == zn::BF { self.bf(r).is_some() } else { s.zone[r.e as usize] == z }, S::Named(n) => self.fc(r).name == n, S::CtrlBy(d) => self.dl(d, it, |l| l.has(pl(self.ctl(r)))), S::OwnedBy(d) => self.dl(d, it, |l| l.has(pl(s.own[r.e as usize] as usize))), S::Is(d) => self.dl(d, it, |l| l.s().iter().any(|x| x.e == r.e)),
            S::Spell => r == self.as_spell || self.on_stack(r).map_or(false, |k| s.st[k].k == Ak::Spell), S::Activated => self.on_stack(r).map_or(false, |k| s.st[k].k == Ak::Act), S::Triggered => self.on_stack(r).map_or(false, |k| s.st[k].k == Ak::Trig), S::Ext(f, a) => TEST_FN[f as usize].map_or(false, |f| f(self, r, it, a)),
        }
    }
    /// Every object in these zones (a bit per zone) that the selector accepts.
    pub fn find(&self, zones: u8, sel: Ix, it: &It) -> List {
        let mut l = List::new(); if zones >> zn::BF & 1 != 0 { for i in bits(self.select(sel, self.live(), it)) { l.push(self.sref(i)); } }
        for z in [zn::HAND, zn::LIB, zn::GY, zn::EXILE] { if zones >> z & 1 != 0 { for p in [it.ctl as usize, it.ctl as usize ^ 1] { for e in self.list(z, p) { let r = self.now(*e); if self.is(sel, r, it) { l.push(r); } } } } }
        if zones >> zn::STACK & 1 != 0 { for x in &self.s.st[..self.s.nst as usize] { if self.is(sel, x.id, it) { l.push(x.id); } } } l
    }
    pub fn count(&self, zones: u8, sel: Ix, it: &It) -> i32 { if zones == 1 << zn::BF { return self.select(sel, self.live(), it).count_ones() as i32; } self.find(zones, sel, it).n as i32 }
    fn tg(&self, it: &It, d: u8, l: &mut List) { for k in 0..it.nt as usize { if it.td[k] == d && it.t[k].some() { l.push(it.t[k]); } } }
    /// The step whose targets "Targeted" means here: this one if it targets, else the nearest before it.
    pub fn tstep(&self, it: &It, before: bool) -> u8 { let lim = it.d as i32 - before as i32; it.td[..it.nt as usize].iter().filter(|x| **x >> 5 == it.d >> 5).map(|x| *x as i32).filter(|x| *x <= lim).max().unwrap_or(255) as u8 }
    /// Callers that only read the list use `dl` (or `defined_into`): a list built by small stores and then copied whole on return made the copy wait for them.
    pub fn defined(&self, d: Ix, it: &It) -> List { let mut l = List::new(); self.defined_into(d, it, &mut l); l }
    #[inline(always)] pub fn dl<T>(&self, d: Ix, it: &It, f: impl FnOnce(&List) -> T) -> T { let mut l = List::new(); self.defined_into(d, it, &mut l); f(&l) }
    pub fn defined_into(&self, d: Ix, it: &It, l: &mut List) {
        let s = &self.s;
        match self.m.defs[d as usize] {
            D::None => {} D::SelfCard => l.push(it.src), D::You | D::Activator => l.push(pl(it.ctl as usize)), D::Targeted => self.tg(it, self.tstep(it, false), l), D::ParentTarget => self.tg(it, self.tstep(it, true), l), D::ThisTarget => self.tg(it, it.d, l),
            D::Remembered => self.rel_all(rel::REM, it.src, l), D::Imprinted => self.rel_all(rel::IMP, it.src, l), D::ExiledWith => self.rel_all(rel::EXW, it.src, l), D::ChosenCard => self.rel_all(rel::CHC, it.src, l), D::ChosenPlayer => self.rel_all(rel::CHP, it.src, l),
            D::Sacrificed => self.rel_all(rel::SAC, it.id, l), D::Discarded => self.rel_all(rel::DISC, it.id, l), D::PaidExiled => self.rel_all(rel::EXI, it.id, l), D::PaidTapped => self.rel_all(rel::TAP, it.id, l),
            D::Trig(k) => { let k = if k == tr::NOW { if it.ev[tr::NEW as usize].some() { tr::NEW } else { tr::CARD } } else { k } as usize; if it.ev[k].some() { l.push(it.ev[k]) } } D::Replaced => l.push(it.ev[0]), D::ReplacedPlayer => l.push(it.ev[1]), D::AttachedTo => { let i = self.lki(it.src); if i != NOS && s.att[i].some() { l.push(s.att[i]); } }
            D::EffectSource => l.push(s.fl[..s.nfl as usize].iter().find(|f| f.id == it.src).map_or(it.src, |f| f.src)), D::Players(x) => for p in [it.ctl as usize, it.ctl as usize ^ 1] { if self.is(x, pl(p), it) { l.push(pl(p)); } }, D::Valid(x) => *l = self.find(1 << zn::BF, x, it),
            D::Ctrl(x) => self.dl(x, it, |q| for r in q.s() { let p = pl(self.ctl(*r)); if !l.has(p) { l.push(p); } }), D::Owner(x) => self.dl(x, it, |q| for r in q.s() { let p = pl(s.own[r.e as usize] as usize); if !l.has(p) { l.push(p); } }),
            D::Both(a, b) => { self.defined_into(a, it, l); self.dl(b, it, |q| for r in q.s() { if !l.has(*r) { l.push(*r); } }) } D::TopLib => if let Some(e) = self.list(zn::LIB, it.ctl as usize).last() { l.push(self.now(*e)) },
            D::AttachedBy => { for i in bits(self.live()) { if s.att[i].e == it.src.e && s.att[i].some() { l.push(self.sref(i)); } } } D::CorrectedSelf => l.push(self.now(it.src.e)), D::TargOrCtl => for k in 0..it.nt as usize { let r = it.t[k]; if !r.some() { continue; } let q = if r.player().is_some() { r } else { pl(self.ctl(r)) }; if !l.has(q) { l.push(q); } }, D::ActivePlayer => l.push(pl(s.ap as usize)), D::DefendingPlayer => { let i = self.lki(it.src); l.push(if i != NOS && s.dfn[i].some() { pl(self.ctl(s.dfn[i])) } else { pl(s.ap as usize ^ 1) }) } D::NonTarget => {}
        }
    }
    pub fn prop(&self, p: Pr, r: Ref) -> i32 { let q = r.player(); match p { Pr::Count => 1, Pr::Power => self.power(r), Pr::Tough => self.tough(r), Pr::Cmc => self.cmc(r), Pr::Counters(k) => self.ctrn(r, k), Pr::Colors => self.color(r).count_ones() as i32, _ => { let q = q.unwrap_or_else(|| self.ctl(r)); match p { Pr::Life => self.s.life[q] as i32, Pr::Hand => self.list(zn::HAND, q).len() as i32, Pr::Lib => self.list(zn::LIB, q).len() as i32, Pr::Gy => self.list(zn::GY, q).len() as i32, Pr::Bf => self.s.ctl[q].count_ones() as i32, Pr::StartLife => 20, Pr::Poison => self.s.poison[q] as i32, Pr::LostTurn => self.s.lostl[q] as i32, Pr::LostAny => (self.s.lostl[q] > 0) as i32, Pr::SacTurn => self.s.sacd[q] as i32, Pr::LandsPlayed => self.s.lands[q] as i32, Pr::IsActive => (self.s.ap as usize == q) as i32, _ => 0 } } } }
    pub fn amt(&self, a: Ix, it: &It) -> i32 {
        match self.m.amts[a as usize] {
            A::Zero => 0, A::K(n) => n as i32, A::X => it.x as i32, A::Event => it.n as i32, A::Chosen => self.rel_num(rel::NUM, it.src), A::All => i16::MAX as i32, A::TimesKicked => it.kick.count_ones() as i32, A::Kicked(l) => { let l = self.m.li(l); self.amt(l[if it.kick != 0 { 0 } else { 1 }], it) }
            A::Math(o, a, b) => { let x = self.amt(a, it); let y = self.amt(b, it); match o { M::Plus => x + y, M::Minus => x - y, M::NMinus => y - x, M::Times => x.saturating_mul(y), M::HalfUp => (x + 1).div_euclid(2), M::HalfDown => x.div_euclid(2), M::ThirdUp => (x + 2).div_euclid(3), M::ThirdDown => x.div_euclid(3), M::Max => x.max(y), M::Min => x.min(y), M::Neg => -x, M::Abs => x.abs(), M::Div => if y == 0 { 0 } else { x / y }, M::Mod => if y == 0 { 0 } else { x % y } } }
            A::Valid(z, s) => self.count(z, s, it), A::SumValid(p, s) => bits(self.select(s, self.live(), it)).map(|i| self.prop(p, self.sref(i))).sum(), A::Entered(w, s) => { let (from, to) = (w >> 4, w & 15); if to == zn::BF && from == 15 { bits(self.select(s, self.live(), it)).filter(|&i| self.s.tin[i] == self.s.turn).count() as i32 } else { self.s.mvlog[..self.s.nmv as usize].iter().filter(|(e, z)| z & 15 == to && (from == 15 || z >> 4 == from) && self.s.zone[*e as usize] == to && self.is(s, self.now(*e), it)).count() as i32 } } A::MaxValid(p, s) => bits(self.select(s, self.live(), it)).map(|i| self.prop(p, self.sref(i))).max().unwrap_or(0), A::Of(p, d) => self.dl(d, it, |l| l.s().iter().map(|r| self.prop(p, *r)).sum()), A::MaxOf(p, d) => self.dl(d, it, |l| l.s().iter().map(|r| self.prop(p, *r)).max().unwrap_or(0)), A::MinOf(p, d) => self.dl(d, it, |l| l.s().iter().map(|r| self.prop(p, *r)).min().unwrap_or(0)),
            A::If(c, l, v) => { let v = self.m.li(v); self.amt(v[if c.t(self.amt(l, it), self.amt(v[0], it)) { 1 } else { 2 }], it) } A::Ext(f, a) => COUNT_FN[f as usize].map_or(0, |f| f(self, it, a)),
        }
    }
    pub fn cmp(&self, l: Ix, x: i32, it: &It) -> bool { let l = self.m.li(l); let c = [Cmp::EQ, Cmp::NE, Cmp::LT, Cmp::LE, Cmp::GT, Cmp::GE][l[0] as usize]; c.t(x, self.amt(l[1], it)) }
    /// Condition options of an effect, checked when it resolves.
    pub fn cond(&self, sp: Span, it: &It) -> bool {
        let m = self.m; let g = |k: K| m.get(sp, k); if let Some(x) = g(K::ConditionPresent_) { if !self.present(x, g(K::ConditionCompare_), g(K::ConditionZone_), g(K::ConditionDefined_), None, it) { return false; } }
        if let Some(b) = g(K::ConditionPlayerTurn_) { if (self.s.ap == it.ctl) != (b == 1) { return false; } }
        if let Some(x) = g(K::ConditionCheckSVar_) { let x = self.amt(x, it); if !g(K::ConditionSVarCompare_).map_or(x >= 1, |c| self.cmp(c, x, it)) { return false; } } true
    }
    /// The options that say when an ability may be used, triggers, or applies.
    pub fn req(&self, sp: Span, it: &It) -> bool {
        let m = self.m; let g = |k: K| m.get(sp, k); let you = it.ctl as usize;
        for p in m.par(sp) {
            let k = p.k;
            if k == K::IsPresent_ as u16 && !self.present(p.v, g(K::PresentCompare_), g(K::PresentZone_), g(K::PresentDefined_), g(K::PresentPlayer_), it) { return false; } if k == K::IsPresent2_ as u16 && !self.present(p.v, g(K::PresentCompare2_), g(K::PresentZone2_), None, None, it) { return false; }
            for (a, b) in [(K::CheckSVar_, K::SVarCompare_), (K::CheckSVar2_, K::SVarCompare2_)] { if k == a as u16 { let x = self.amt(p.v, it); if !g(b).map_or(x >= 1, |c| self.cmp(c, x, it)) { return false; } } }
            if k == K::Threshold_ as u16 && !self.condition(W::Threshold, it) { return false; }
            if k == K::PlayerTurn_ as u16 && self.s.ap as usize != you || (k == K::OpponentTurn_ as u16 || k == K::NotPlayerTurn_ as u16) && self.s.ap as usize == you { return false; }
            if k == K::Condition_ as u16 && !self.condition(p.v, it) { return false; }
            if k == K::ActivationPhases_ as u16 && p.v >> self.s.ph & 1 == 0 { return false; }
        } true
    }
    /// Words listed in compile.rs CONDW.
    fn condition(&self, w: u16, it: &It) -> bool { let you = it.ctl as usize; match w { W::Kicked => it.kick != 0, W::PlayerTurn => self.s.ap as usize == you, W::NotPlayerTurn => self.s.ap as usize != you, W::Threshold => self.list(zn::GY, you).len() >= 7, W::Hellbent => self.list(zn::HAND, you).is_empty(), W::Metalcraft => (self.s.ctl[you] & self.s.ty[2]).count_ones() >= 3, W::Delirium => { let t = self.list(zn::GY, you).iter().fold(0, |t, e| t | self.m.faces[self.s.ef[*e as usize] as usize].types); (t & 0x1ff).count_ones() >= 4 } _ => false } }
    fn present(&self, sel: Ix, c: Option<u16>, z: Option<u16>, d: Option<u16>, who: Option<u16>, it: &It) -> bool {
        let n = if let Some(d) = d { self.dl(d, it, |l| l.s().iter().filter(|r| self.is(sel, **r, it)).count() as i32) } else { let mut l = self.find(z.unwrap_or(1 << zn::BF) as u8, sel, it); if let Some(w) = who { let you = it.ctl as usize; let mut n = 0; for i in 0..l.n { let o = self.ctl(l.v[i]); if w == W::Any || (o == you) == (w == W::You) { n += 1; } } l.n = n; } l.n as i32 };
        c.map_or(n >= 1, |c| self.cmp(c, n, it))
    }
}
