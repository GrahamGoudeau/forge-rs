// Card scripts to tables. Every word it does not know is recorded in `errs`, and a card with any error is not playable: nothing is skipped silently.
use crate::{ir::*, script};
use std::collections::{HashMap, HashSet};
#[derive(Default)] pub struct B { pub fbgrant: bool,
    pub faces: Vec<Face>, pub abils: Vec<Abil>, pub ops: Vec<Op>, pub params: Vec<Param>, pub sels: Vec<S>, pub amts: Vec<A>, pub defs: Vec<D>, pub costs: Vec<C>, pub manas: Vec<Mana>, pub tgts: Vec<Tgt>, pub lists: Vec<u16>, pub kws: Vec<u64>,
    pub names: Names, pub subs: Names, pub ctrs: Names, pub texts: Names, pub errs: Vec<String>, pub known: HashSet<String>,
    pub tokens: HashMap<String, script::Card>, warpop: Ix, clue: Ix, tok: HashMap<String, Ix>, sv: HashMap<String, String>, memo: HashMap<(char, String), Ix>, depth: u8, off: (u64, u64, u64, u8), creature: HashSet<String>,
}
#[derive(Default)] pub struct Names { pub v: Vec<String>, m: HashMap<String, u16> }
impl Names { pub fn id(&mut self, s: &str) -> u16 { if let Some(i) = self.m.get(s) { return *i; } self.v.push(s.into()); let i = self.v.len() as u16; self.m.insert(s.into(), i); i } }
/// Options that only help a person or the old AI.
const COSMETIC: &[&str] = &["SpellDescription", "TriggerDescription", "Description", "StackDescription", "TgtPrompt", "ValidTgtsDesc", "ValidDescription", "ChangeTypeDesc", "ChoiceTitle", "ChoicePrompt", "SelectPrompt", "PrecostDesc", "CostDesc", "AITgts", "AIValid", "OptionQuestion", "ShowCard", "ShowChoice", "Announce_", "References", "AITgtBeforeCostEval", "NeverAttach", "PreventAutoCast", "ActivationNumberSacrifice", "StackDesc", "ChooseTitle", "ChoiceTitleAppend", "SpellDescriptionX", "IsCurse", "NoCombatTrick", "Image", "Boon", "NoReveal", "Reveal", "RevealTitle", "ShowCardToActivator", "MayLookAt", "MayPlayText"];
const TGT: &[&str] = &["ValidTgts", "TargetMin", "TargetMax", "TgtZone", "TargetType", "TargetUnique", "TargetValidTargeting", "DividedAsYouChoose"];

fn cmp(s: &str) -> Option<(Cmp, &str)> { let c = match s.get(..2)? { "EQ" => Cmp::EQ, "NE" => Cmp::NE, "LT" => Cmp::LT, "LE" => Cmp::LE, "GT" => Cmp::GT, "GE" => Cmp::GE, _ => return None }; Some((c, &s[2..])) }
/// "LE2" at the end of `s` after `head`.
fn tail<'a>(s: &'a str, head: &str) -> Option<(Cmp, &'a str)> { s.strip_prefix(head).and_then(cmp) }
pub fn color(s: &str) -> Option<u8> { Some(match s { "White" | "white" | "W" => 1, "Blue" | "blue" | "U" => 2, "Black" | "black" | "B" => 4, "Red" | "red" | "R" => 8, "Green" | "green" | "G" => 16, _ => return None }) }
fn typ(s: &str) -> Option<u16> { TYPES.iter().find(|x| x.0 == s).map(|x| x.1) }
fn zone(s: &str) -> Option<u8> { ZONES.iter().find(|x| x.0 == s).map(|x| x.1) }
pub fn phase(s: &str) -> Option<u16> { const P: &[(&str, u16)] = &[("Untap", 1), ("Upkeep", 2), ("Draw", 4), ("Main1", 8), ("Main2", 1024), ("BeginCombat", 16), ("Declare Attackers", 32), ("Declare Blockers", 64), ("First Strike Damage", 128), ("Combat Damage", 256), ("EndCombat", 512), ("End of Turn", 2048), ("Cleanup", 4096), ("Main", 1032)]; if let Some((a, b)) = s.split_once("->") { let (a, b) = (phase(a.trim())?, if b.is_empty() { 4096 } else { phase(b.trim())? }); let lo = a.trailing_zeros(); let hi = 15 - b.leading_zeros(); return Some((lo..=hi).fold(0, |m, i| m | 1 << i)); } P.iter().find(|x| x.0 == s).map(|x| x.1) }

impl B {
    pub fn new(types: &str) -> B { let mut b = B::default(); b.zero(); let mut cre = false; for l in types.lines() { if l.starts_with('[') { cre = l.contains("Creature"); } if !l.starts_with('[') && !l.is_empty() { let w = l.split(':').next().unwrap().trim(); b.known.insert(w.into()); if cre { b.creature.insert(w.into()); } } } b }
    fn zero(&mut self) { self.faces.push(Face::default()); self.abils.push(Abil::default()); self.ops.push(Op::default()); self.params.push(Param::default()); self.sels.push(S::End); self.amts.push(A::Zero); self.defs.push(D::None); self.costs.push(C::None); self.manas.push(Mana::default()); self.tgts.push(Tgt::default()); self.lists.push(0); self.kws.push(0); for k in CTRS { self.ctrs.id(k); } }
    /// Empty the tables, keep the type list. For counting coverage one card at a time.
    pub fn clear(&mut self) { let k = std::mem::take(&mut self.known); let c = std::mem::take(&mut self.creature); let t = std::mem::take(&mut self.tokens); *self = B { known: k, creature: c, tokens: t, ..B::default() }; self.zero(); }
    /// Token scripts, from data/tokens.txt (tools/cards.sh), by script name.
    pub fn load_tokens(&mut self, file: &str) { self.tokens_from(&std::fs::read_to_string(file).expect("run tools/cards.sh first")) }
    pub fn tokens_from(&mut self, text: &str) { for c in script::parse_all(text, &mut |_| {}) { self.tokens.insert(c.path.clone(), c); } }
    /// A token's face, compiled the first time it is named. Compiling it saves and restores the state of the card being compiled.
    fn token(&mut self, n: &str) -> Ix { if let Some(i) = self.tok.get(n) { return *i; } let Some(c) = self.tokens.get(n).cloned() else { return self.err("token script", "missing") }; let (sv, memo, d) = (std::mem::take(&mut self.sv), std::mem::take(&mut self.memo), self.depth); let i = self.faces.len() as Ix; self.tok.insert(n.into(), i); let f = self.card(&c); for k in f as usize..self.faces.len() { self.faces[k].flags |= ff::TOKEN; } (self.sv, self.memo, self.depth) = (sv, memo, d); f }
    fn err(&mut self, kind: &str, what: &str) -> Ix { self.errs.push(format!("{kind} {what}")); 0 }
    fn list(&mut self, v: &[u16]) -> Ix { let at = self.lists.len(); self.lists.push(v.len() as u16); self.lists.extend_from_slice(v); at as Ix } // length first
    fn a(&mut self, a: A) -> Ix { if let Some(i) = self.amts.iter().position(|x| *x == a) { return i as Ix; } self.amts.push(a); (self.amts.len() - 1) as Ix }
    fn d(&mut self, d: D) -> Ix { if let Some(i) = self.defs.iter().position(|x| *x == d) { return i as Ix; } self.defs.push(d); (self.defs.len() - 1) as Ix }

    // ---- selectors: "Creature.YouCtrl+nonBlack,Player"
    pub fn sel(&mut self, t: &str) -> Ix {
        let key = ('s', t.to_string()); if let Some(i) = self.memo.get(&key) { return *i; }
        let mut v: Vec<S> = vec![];
        for (n, alt) in t.split(',').enumerate() {
            if n > 0 { v.push(S::Or); } let alt = alt.trim(); let (head, rest) = alt.split_once('.').unwrap_or((alt, ""));
            if head == "Any" { v.extend([S::Types(ty::CREATURE | ty::PLANESWALKER | ty::BATTLE), S::InZone(zn::BF)]); let r: Vec<_> = rest.split('+').filter(|x| !x.is_empty()).collect(); for w in &r { self.word(w, &mut v); } v.extend([S::Or, S::Player]); for w in &r { self.word(w, &mut v); } continue; }
            self.word(head, &mut v); for w in rest.split('+').filter(|x| !x.is_empty()) { self.word(w, &mut v); }
        }
        v.push(S::End); let at = self.sels.len() as Ix; self.sels.extend(v); self.memo.insert(key, at); at
    }
    fn word(&mut self, w: &str, v: &mut Vec<S>) { let w = w.trim(); if let Some(r) = w.strip_prefix('!') { v.push(S::Not); return self.word(r, v); } if let Some(s) = self.test(w) { v.extend(s); return; } if let Some(r) = w.strip_prefix("non") { let r = r.trim_start_matches('-'); if let Some(s) = self.test(r) { if s.len() == 1 { v.push(S::Not); v.extend(s); return; } } } self.err("test", w); v.push(S::Never); }
    fn test(&mut self, w: &str) -> Option<Vec<S>> {
        let one = match w {
            "Card" => S::IsCard, "Permanent" => S::Types(ty::PERMANENT), "Player" | "Each" => S::Player, "You" => S::You, "Opponent" => S::Opponent, "Spell" => S::Spell, "Activated" => S::Activated, "Triggered" => S::Triggered,
            "Self" => S::IsSelf, "Other" | "StrictlyOther" => S::Other, "YouCtrl" => S::YouCtrl, "OppCtrl" | "YouDontCtrl" => S::OppCtrl, "YouOwn" => S::YouOwn, "OppOwn" | "YouDontOwn" => S::OppOwn, "token" => S::Token, "tapped" => S::Tapped, "untapped" => return Some(vec![S::Not, S::Tapped]),
            "attacking" => S::Attacking, "blocking" => S::Blocking, "blocked" => S::Blocked, "unblocked" => S::Unblocked, "faceDown" => S::FaceDown, "EnchantedBy" | "EquippedBy" | "AttachedBy" => S::AttachedTo, "Attached" | "AttachedTo" => S::AttachedSrc, "enchanted" => S::Enchanted, "equipped" => S::Equipped,
            "Colorless" => S::Colors(Cmp::EQ, 0), "MultiColor" | "Multicolor" => S::Colors(Cmp::GE, 2), "MonoColor" | "Monocolored" => S::Colors(Cmp::EQ, 1), "IsRemembered" => S::Is(self.d(D::Remembered)), "IsImprinted" => S::Is(self.d(D::Imprinted)), "ExiledWithSource" => S::Is(self.d(D::ExiledWith)), "ChosenCard" => S::Is(self.d(D::ChosenCard)),
            _ => {
                if let Some(t) = typ(w) { S::Types(t) } else if let Some(c) = color(w) { S::Color(c) } else if self.known.contains(w) { S::Sub(self.subs.id(w)) }
                else if let Some(k) = w.strip_prefix("without") { let i = kwix(k)?; return Some(vec![S::Not, S::Kw(i)]); } else if let Some(i) = w.strip_prefix("with").and_then(kwix) { S::Kw(i) }
                else if let Some(z) = w.strip_prefix("inZone").and_then(zone) { S::InZone(z) } else if let Some(n) = w.strip_prefix("named") { S::Named(self.names.id(&n.replace(';', ","))) }
                else if let Some((c, r)) = tail(w, "power") { S::Power(c, self.amt(r)) } else if let Some((c, r)) = tail(w, "toughness") { S::Tough(c, self.amt(r)) } else if let Some((c, r)) = tail(w, "cmc") { S::Cmc(c, self.amt(r)) }
                else if let Some(r) = w.strip_prefix("counters_") { let (l, k) = r.split_once('_')?; let (c, n) = cmp(l)?; S::Ctr(c, self.ctrs.id(k) as u8, self.amt(n)) }
                else if let Some(r) = w.strip_prefix("ControlledBy ") { S::CtrlBy(self.def(r)) } else if let Some(r) = w.strip_prefix("OwnedBy ") { S::OwnedBy(self.def(r)) }
                else { let (n, r) = w.split_once(' ').unwrap_or((w, "")); let i = TESTS.iter().position(|x| x.0 == n || (x.2 != "none" && r.is_empty() && w.starts_with(x.0) && x.2.ends_with('~')))?; let (n, _, t) = TESTS[i]; let arg = if r.is_empty() { &w[n.len()..] } else { r }; let a = self.value(t.trim_end_matches('~'), arg); S::Ext(i as u8 + 1, a) }
            }
        };
        Some(vec![one])
    }

    // ---- amounts: "3", "+X", "Count$Valid Creature.YouCtrl/Plus.1", "Targeted$CardPower"
    pub fn amt(&mut self, t: &str) -> Ix {
        let t = t.trim(); if let Some(r) = t.strip_prefix('+') { return self.amt(r); } if let Ok(n) = t.parse::<i16>() { return self.a(A::K(n)); } if let Some(r) = t.strip_prefix('-') { let i = self.amt(r); return self.a(A::Math(M::Neg, i, 0)); }
        if t == "Double" { let d = self.d(D::Targeted); return self.a(A::Of(Pr::Power, d)); } // NumAtt$ Double: as much again as its power
        if t == "All" { return self.a(A::All); } let key = ('n', t.to_string()); if let Some(i) = self.memo.get(&key) { return *i; }
        self.depth += 1; let r = if self.depth > 20 { self.err("amount", "loop") } else if let Some(s) = self.sv.get(t).cloned() { self.count(&s) } else if t.contains('$') { self.count(t) } else if t == "X" { self.a(A::X) } else { self.err("amount name", if t.len() < 3 { t } else { "other" }) };
        self.depth -= 1; self.memo.insert(key, r); r
    }
    fn count(&mut self, t: &str) -> Ix {
        let t = t.trim(); let Some((obj, prop)) = t.split_once('$') else { return self.amt(t) };
        if obj == "Number" { return self.math(prop, |b, p| b.amt(p)); }
        if obj == "Count" { return self.math(prop, |b, p| b.count_fn(p)); }
        if obj == "SVar" { return self.math(prop, |b, p| b.amt(p)); }
        // Forge AbilityUtils: PlayerCount<who>$<property of each player>: Amount (how many), Highest.., Lowest.., or the sum
        if let Some(h) = obj.strip_prefix("PlayerCount") { let d = match h { "" | "Players" => { let s = self.sel("Player"); self.d(D::Players(s)) } "Opponents" | "RegisteredOpponents" => { let s = self.sel("Opponent"); self.d(D::Players(s)) } "PropertyYou" => self.d(D::You), "Remembered" => self.d(D::Remembered), _ => return self.err("count", "PlayerCount group") };
            let pp = |p: &str| -> Option<Pr> { Some(match p { "LifeTotal" => Pr::Life, "CardsInHand" => Pr::Hand, "CardsInGraveyard" => Pr::Gy, "CardsInLibrary" => Pr::Lib, "LifeLostThisTurn" => Pr::LostTurn, "LandsPlayed" => Pr::LandsPlayed, "PoisonCounters" => Pr::Poison, "HasPropertyActive" => Pr::IsActive, "HasPropertyLostLifeThisTurn" => Pr::LostAny, "SacrificedThisTurn Permanent" | "SacrificedThisTurn_Permanent" => Pr::SacTurn, _ => return None }) };
            return self.math(prop, |b, p| if p == "Amount" { b.a(A::Of(Pr::Count, d)) } else if let Some(x) = p.strip_prefix("Highest").and_then(pp) { b.a(A::MaxOf(x, d)) } else if let Some(x) = p.strip_prefix("Lowest").and_then(pp) { b.a(A::MinOf(x, d)) } else if let Some(x) = pp(p) { b.a(A::Of(x, d)) } else { b.err("count", "PlayerCount property") }); }
        if matches!(obj, "TriggerCount" | "ReplaceCount") { return self.math(prop, |b, _| b.a(A::Event)); }
        let d = match obj { "Sacrificed" => self.d(D::Sacrificed), "Discarded" => self.d(D::Discarded), "Exiled" | "ExiledCards" => self.d(D::PaidExiled), "Tapped" => self.d(D::PaidTapped), "TriggeredCard" => self.d(D::Trig(tr::CARD)), o if DEFS.iter().any(|x| x.0 == o) => self.def(o), o => return self.err("amount of", o) };
        self.math(prop, |b, p| match prop_of(p, b) { Some(x) => b.a(A::Of(x, d)), None => b.err("property", p) })
    }
    fn math(&mut self, t: &str, f: impl Fn(&mut B, &str) -> Ix) -> Ix {
        // operators follow "/", chained with "." for their argument; a selector may itself contain "." so split at the last "/"
        let mut p = t.split('/'); let mut i = f(self, p.next().unwrap());
        for o in p { let (n, a) = o.split_once('.').unwrap_or((o, "")); let m = match n { "Plus" => M::Plus, "Minus" => M::Minus, "NMinus" => M::NMinus, "Times" => M::Times, "Twice" => { let k = self.a(A::K(2)); i = self.a(A::Math(M::Times, i, k)); continue; } "Thrice" => { let k = self.a(A::K(3)); i = self.a(A::Math(M::Times, i, k)); continue; } "HalfUp" => M::HalfUp, "HalfDown" => M::HalfDown, "ThirdUp" => M::ThirdUp, "ThirdDown" => M::ThirdDown, "Negative" => M::Neg, "Abs" => M::Abs, "LimitMax" => M::Min, "LimitMin" => M::Max, "DivideEvenlyDown" => M::Div, "Mod" => M::Mod, _ => { self.err("operator", n); return 0; } }; let k = if a.is_empty() { 0 } else { self.amt(a) }; i = self.a(A::Math(m, i, k)); }
        i
    }
    fn count_fn(&mut self, p: &str) -> Ix {
        let (w, r) = p.split_once(' ').unwrap_or((p, ""));
        if w == "xPaid" { return self.a(A::X); } if w == "OptionalKeywordAmount" { let v = [self.amt("1"), self.amt("0")]; let l = self.list(&v); return self.a(A::Kicked(l)); } if w == "TimesKicked" { return self.a(A::TimesKicked); } if w == "ChosenNumber" { return self.a(A::Chosen); }
        if let Some(rest) = w.strip_prefix("ThisTurnEntered_") { let t: Vec<&str> = rest.split('_').collect(); let (to, from, sel) = match t.as_slice() { [to, "from", from, sel @ ..] => (zone(to), zone(from), sel.join(" ")), [to, sel @ ..] => (zone(to), Some(15), sel.join(" ")), _ => (None, None, String::new()) }; let (Some(to), Some(from)) = (to, from) else { return self.err("count", "ThisTurnEntered zone") }; let s = self.sel(&sel); return self.a(A::Entered(from << 4 | to, s)); }
        if let Some(z) = w.strip_prefix("Valid") { let mut m = 0; if z.is_empty() { m = 1 << zn::BF; } else { for x in z.split(',') { match zone(x) { Some(k) => m |= 1 << k, None if x == "All" => m = 0xff, None => { return self.err("count", w); } } } } let (s, tail) = r.split_once('$').unwrap_or((r, "")); let s = self.sel(s); if tail.is_empty() { return self.a(A::Valid(m, s)); } if let Some(t) = tail.strip_prefix("Greatest") { if m != 1 << zn::BF { return self.err("count sum", tail); } return match prop_of(t, self) { Some(x) => self.a(A::MaxValid(x, s)), None => self.err("count sum", tail) }; } return match prop_of(tail.trim_start_matches("Sum"), self) { Some(x) if m == 1 << zn::BF => self.a(A::SumValid(x, s)), _ => self.err("count sum", tail) }; }
        for (h, x) in [("SumPower_", Pr::Power), ("SumToughness_", Pr::Tough), ("SumCMC_", Pr::Cmc)] { if let Some(s) = p.strip_prefix(h) { let s = self.sel(s); return self.a(A::SumValid(x, s)); } }
        if let Some((k, a)) = p.split_once('.') { if matches!(k, "Kicked" | "Bargain" | "OptionalGenericCostPaid") { let v: Vec<u16> = a.splitn(2, '.').map(|x| self.amt(x)).collect(); let l = self.list(&v); return self.a(A::Kicked(l)); } if k == "Compare" { return self.err("count", "Compare"); } }
        if let Some(r) = p.strip_prefix("Compare ") { let mut it = r.splitn(2, ' '); let l = self.amt(it.next().unwrap()); if let Some((c, x)) = it.next().and_then(cmp) { let v: Vec<_> = x.splitn(3, '.').collect(); if v.len() == 3 { let u: Vec<u16> = v.iter().map(|q| self.amt(q)).collect(); let li = self.list(&u); return self.a(A::If(c, l, li)); } } return self.err("count", "Compare form"); }
        let d = if p.contains("You") { D::You } else { D::SelfCard }; let q = match p { "YourLifeTotal" => Some(Pr::Life), "InYourHand" => Some(Pr::Hand), "InYourLibrary" => Some(Pr::Lib), "InYourYard" => Some(Pr::Gy), "YourStartingLife" => Some(Pr::StartLife), "CardPower" => Some(Pr::Power), "CardToughness" => Some(Pr::Tough), "CardManaCost" => Some(Pr::Cmc), "CardNumColors" => Some(Pr::Colors), _ => p.strip_prefix("CardCounters.").map(|k| Pr::Counters(self.ctrs.id(k) as u8)) };
        if let Some(q) = q { let d = self.d(d); return self.a(A::Of(q, d)); }
        let (n, r) = p.split_once([' ', '.', '_']).unwrap_or((p, "")); if let Some(i) = COUNTS.iter().position(|x| x.0 == n) { let v = self.value(COUNTS[i].2, r); return self.a(A::Ext(i as u8 + 1, v)); } self.err("count", n)
    }

    // ---- defined objects
    pub fn def(&mut self, t: &str) -> Ix {
        let t = t.trim(); if t.is_empty() { return 0; } if let Some((a, b)) = t.split_once(" & ") { let (x, y) = (self.def(a), self.def(b)); return self.d(D::Both(x, y)); }
        if t == "True" { return self.d(D::You); } // GainControl$ True, OptionalDecider$ True: you
        match t { "ImprintedRemembered" => { let (a, b) = (self.d(D::Imprinted), self.d(D::Remembered)); return self.d(D::Both(a, b)); } "TargetedAndYou" => { let (a, b) = (self.d(D::Targeted), self.d(D::You)); return self.d(D::Both(a, b)); } _ => {} }
        if let Some(x) = DEFS.iter().find(|x| x.0 == t) { return self.d(x.1); }
        if let Some(r) = t.strip_prefix("Valid ") { let s = self.sel(r); return self.d(D::Valid(s)); }
        for (e, own) in [("Controller", false), ("Owner", true)] { if let Some(r) = t.strip_suffix(e) { let r = match r { "Card" => "Self", r => r }; if let Some(x) = DEFS.iter().find(|x| x.0 == r) { let i = self.d(x.1); return self.d(if own { D::Owner(i) } else { D::Ctrl(i) }); } } }
        if t.split('.').next().map_or(false, |h| matches!(h, "Player" | "Opponent" | "You")) { let s = self.sel(t); return self.d(D::Players(s)); }
        self.err("defined", t)
    }

    // ---- costs: "1 G T Sac<1/Creature.Other/another creature>"
    pub fn mana(&mut self, t: &str) -> Option<Ix> {
        let mut m = Mana::default(); let mut h = 0; for s in t.split_whitespace() { if let Ok(n) = s.parse::<u8>() { m.gen += n; continue; } if s == "X" { m.x += 1; continue; } if s.len() == 1 { if let Some(c) = color(s) { m.c[c.trailing_zeros() as usize] += 1; continue; } if s == "C" { m.c[5] += 1; continue; } }
            let mut b = 0u8; if s == "S" { b = 0x20; } else { for ch in s.chars() { match ch { '2' => b |= 0x40, 'P' => b |= 0x80, '/' => {} 'C' => return None, c => b |= color(&c.to_string())? } } } if h == 8 { return None; } m.hy[h] = b; h += 1; }
        if let Some(i) = self.manas.iter().position(|x| *x == m) { return Some(i as Ix); } self.manas.push(m); Some((self.manas.len() - 1) as Ix)
    }
    pub fn cost(&mut self, t: &str) -> Span {
        let mut v = vec![]; let mut mana = String::new(); let mut parts = vec![]; let (mut d, mut s) = (0, String::new()); for ch in t.chars() { match ch { '<' => d += 1, '>' => d -= 1, _ => {} } if ch == ' ' && d == 0 { parts.push(std::mem::take(&mut s)); } else { s.push(ch); } } parts.push(s);
        for p in parts.iter().filter(|p| !p.is_empty()) {
            let (k, r) = p.split_once('<').map_or((&p[..], ""), |(k, r)| (k, r.trim_end_matches('>'))); let a: Vec<&str> = r.split('/').collect(); let g = |i: usize| a.get(i).copied().unwrap_or(""); let own = g(1) == "CARDNAME" || g(1) == "NICKNAME";
            let c = match k { "T" => C::Tap, "Q" | "Untap" => C::Untap, "Sac" if own => C::SacSelf, "Discard" if own => C::DiscardSelf, "Discard" if g(1) == "Hand" => C::DiscardHand, "Discard" if g(1) == "Random" => C::DiscardRandom(self.amt(g(0))), "ExileFromGrave" | "ExileFromHand" | "Exile" if own => C::ExileSelf, "Return" if own => { let i = self.d(D::SelfCard); C::Return(0, i) }
                "Sac" => C::Sac(self.amt(g(0)), self.csel(g(1))), "Discard" => C::Discard(self.amt(g(0)), self.csel(g(1))), "PayLife" => C::Life(self.amt(g(0))), "Behold" => C::Behold(self.amt(g(0)), self.csel(g(1))), "Blight" => C::Blight(self.amt(g(0)), self.sel("Creature")), "PayEnergy" => C::Energy(self.amt(g(0))), "tapXType" => C::TapX(self.amt(g(0)), self.csel(g(1))), "ExileFromGrave" => C::ExileGy(self.amt(g(0)), self.csel(g(1))), "ExileFromHand" => C::ExileHand(self.amt(g(0)), self.csel(g(1))), "Exile" => C::ExileBf(self.amt(g(0)), self.csel(g(1))), "Return" => C::Return(self.amt(g(0)), self.csel(g(1))), "Reveal" => C::Reveal(self.amt(g(0)), self.csel(g(1))), "Mill" => C::Mill(self.amt(g(0))), "Draw" if g(1).is_empty() || g(1) == "You" => C::Draw(self.amt(g(0))),
                "SubCounter" if a.len() < 3 || own3(g(2)) => C::SubCtr(self.amt(g(0)), self.ctrs.id(g(1)) as u8), "AddCounter" if a.len() < 3 || own3(g(2)) => C::AddCtr(self.amt(g(0)), self.ctrs.id(g(1)) as u8),
                _ if r.is_empty() && k.chars().all(|c| "0123456789WUBRGCXSP/".contains(c)) => { mana += k; mana.push(' '); continue; } _ => { self.err("cost", k); continue; } }; v.push(c);
        }
        if !mana.is_empty() { match self.mana(&mana) { Some(i) => v.insert(0, C::Mana(i)), None => { self.err("mana cost", &mana); } } } let at = self.costs.len() as u16; let n = v.len() as u16; self.costs.extend(v); Span { at, n }
    }
    fn csel(&mut self, t: &str) -> Ix { let t = if t.is_empty() { "Card".into() } else { t.replace(';', ",") }; self.sel(&t) }

    // ---- one option value
    pub fn value(&mut self, t: &str, v: &str) -> u16 {
        match t {
            "none" => 0, "amt" => self.amt(v), "sel" => self.sel(v), "def" => self.def(v), "op" => self.op_named(v), "ops" => { let l: Vec<u16> = v.split(',').map(|x| self.op_named(x.trim())).collect(); self.list(&l) }
            "trigs" | "stats" | "repls" | "abils" => { let k = match t { "trigs" => 'T', "stats" => 'S', "repls" => 'R', _ => 'A' }; let l: Vec<u16> = v.split([',', '&']).map(|x| self.abil_named(k, x.trim())).collect(); self.list(&l) }
            "bool" => match v { "True" | "true" | "TRUE" | "Yes" | "" => 1, "False" | "false" => 0, _ => self.err("bool", v) }, "num" => v.parse::<i16>().map(|x| x as u16).unwrap_or_else(|_| self.err("number", v)),
            "cmp" => match cmp(v) { Some((c, r)) => { let a = self.amt(r); self.list(&[c as u16, a]) } None => self.err("compare", v) },
            "zone" => zone(v).map(|z| z as u16).unwrap_or_else(|| self.err("zone", v)), "zones" => { let mut m = 0; for z in v.split(',') { match zone(z.trim()) { Some(k) => m |= 1 << k, None if z == "All" || z == "Any" => m |= 0xff, None => { self.err("zone", z); } } } m }
            "phases" => { let mut m = 0; for p in v.split(',') { match phase(p.trim()) { Some(k) => m |= k, None => { self.err("phase", p); } } } m }
            "ctr" => self.ctrs.id(v), "ctrs" => { let l: Vec<u16> = v.split(',').map(|x| self.ctrs.id(x.trim())).collect(); self.list(&l) } "sub" => self.subs.id(v), "text" => self.texts.id(v), "name" => self.names.id(v),
            "cost" => { let c = self.cost(v); self.list(&[c.at, c.n]) } "color" => { let mut m = 0; for c in v.split([',', ' ']) { match (c, color(c)) { (_, Some(k)) => m |= k as u16, ("All" | "all", _) => m |= 31, ("Colorless" | "colorless" | "", _) => {} _ => { self.err("color", c); } } } m }
            "kws" => { let mut m = 0; for k in v.split(" & ") { let k = k.trim(); let k = k.strip_prefix("HIDDEN ").unwrap_or(k); let w: Vec<&str> = match k { "CARDNAME can't block." => vec!["CantBlock"], "CARDNAME can't attack." => vec!["CantAttack"], "CARDNAME can't attack or block." => vec!["CantAttack", "CantBlock"], k => vec![k] };
                for k in w { if k == "Prowess" || k == "Exalted" { self.err("granted keyword", k); continue; } /* granting gives the bit, not the trigger */ match kwix(k) { Some(i) => m |= 1u64 << i, None => { self.err("granted keyword", k.split(':').next().unwrap()); } } } } self.kws.push(m); (self.kws.len() - 1) as u16 }
            "types" => { let mut l = vec![0]; for x in v.split([',', '&', ' ']).map(str::trim).filter(|x| !x.is_empty()) { if let Some(b) = typ(x) { l[0] |= b; } else if self.known.contains(x) { l.push(self.subs.id(x)); } else if x == "ChosenType" { l.push(crate::layers::CHOSEN); } else { self.err("type", x); } } self.list(&l) }
            // what a mana ability makes: kind (0 all of it, 1 a choice per unit, 2 one choice for all, 3 the chosen color), colors, then how much of each
            "prod" => { let mut l = [0u16; 8]; let (k, rest) = if let Some(r) = v.strip_prefix("Combo ") { (1, r) } else { (0, v) }; l[0] = k; for w in rest.split_whitespace() { match w { "Any" | "AnyDifferent" => { l[1] |= 31; if k == 0 { l[0] = 2; } } "Chosen" => l[0] = 3, "C" | "1" => { l[1] |= 32; l[7] += 1; } w => match color(w) { Some(c) => { l[1] |= c as u16; l[2 + c.trailing_zeros() as usize] += 1; } None => { self.err("mana", w); } } } } self.list(&l) }
            "condw" => if v == "Bargain" || v == "OptionalCost" { self.value("word", "Kicked") } else if CONDW.contains(&v) { self.value("word", v) } else { self.err("condition", v) },
            "token" => { let l: Vec<u16> = v.split(',').map(|x| self.token(x.trim())).collect(); self.list(&l) }
            "kwl" => { let l: Vec<u16> = v.split(',').map(|k| match kwix(k.trim()) { Some(i) => i as u16, None => self.err("keyword choice", k.trim()) }).collect(); self.list(&l) }
            "dur" => if DURW.contains(&v) { self.value("word", v) } else { self.err("duration", v) },
            "word" => WORDS.iter().position(|x| *x == v.replace([' ', '.'], "_")).map(|i| i as u16 + 1).unwrap_or_else(|| self.err("word", v)), "words" => { let l: Vec<u16> = v.split(',').map(|x| self.value("word", x.trim())).collect(); self.list(&l) }
            _ => panic!("option type {t} is not in value()"),
        }
    }
    fn op_named(&mut self, n: &str) -> Ix { let key = ('o', n.to_string()); if let Some(i) = self.memo.get(&key) { return *i; } let Some(t) = self.sv.get(n).cloned() else { return self.err("missing SVar", "for an ability") }; let at = self.ops.len() as Ix; self.ops.push(Op::default()); self.memo.insert(key, at); let (mut o, a) = self.op(&t);
        // a named ability with a cost (a triggered ability's Execute, a sub-ability): "you may pay; if you do" = an unless cost the controller pays to make it happen
        if a.cost.n > 0 { let l = self.list(&[a.cost.at, a.cost.n]); let you = self.d(D::You); let mut v: Vec<Param> = self.params[o.params.at as usize..(o.params.at + o.params.n) as usize].to_vec(); v.extend([Param { k: K::UnlessCost_ as u16, v: l }, Param { k: K::UnlessSwitched_ as u16, v: 1 }, Param { k: K::UnlessPayer_ as u16, v: you }]); o.params = self.span(v); o.flags |= of::UNLESS; }
        self.ops[at as usize] = o; at }
    fn abil_named(&mut self, k: char, n: &str) -> Ix { let key = (k, n.to_string()); if let Some(i) = self.memo.get(&key) { return *i; }
        // AtEOT$ Sacrifice and the like: a delayed trigger at the next end step for what the effect remembered
        if k == 'T' && !self.sv.contains_key(n) { let fx = match n { "Sacrifice" | "SacrificeCtrl" => Some("DB$ SacrificeAll | Defined$ DelayTriggerRememberedLKI"), "Exile" => Some("DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Battlefield | Destination$ Exile"), "Hand" => Some("DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Battlefield | Destination$ Hand"), "Destroy" => Some("DB$ Destroy | Defined$ DelayTriggerRememberedLKI"), _ => None };
            if let Some(fx) = fx { let x = format!("AtEOT{n}_"); self.sv.insert(x.clone(), fx.to_string()); self.sv.insert(n.to_string(), format!("Mode$ Phase | Phase$ End of Turn | Execute$ {x} | TriggerDescription$ At the beginning of the next end step, {n}.")); } }
        let Some(t) = self.sv.get(n).cloned() else { return self.err("missing SVar", "for a trigger or static") }; let at = self.abils.len() as Ix; self.abils.push(Abil::default()); self.memo.insert(key, at); let a = self.abil(k, &t); self.abils[at as usize] = a; at }
    fn span(&mut self, v: Vec<Param>) -> Span { let at = self.params.len() as u16; let n = v.len() as u16; self.params.extend(v); Span { at, n } }
    /// One option, or a counted reason. `extra` are names this ability declares.
    fn opt(&mut self, own: &str, k: &str, v: &str, common: &[(&str, &str)], extra: &str, out: &mut Vec<Param>) {
        if COSMETIC.contains(&k) || k.starts_with("AI") { return; }
        // Choices$ is a list of modes for Charm and GenericChoice, and a selector everywhere else: the selector form has its own key
        let k = if k == "Choices" && !matches!(own, "Charm" | "GenericChoice") { "ChoicesSel" } else { k };
        let key = KEYS.iter().find(|x| x.0 == k); if let Some((_, t)) = common.iter().find(|x| x.0 == k) { if *t == "none" { return; } let x = self.value(t, v); out.push(Param { k: key.unwrap().1 as u16, v: x }); return; }
        match key { Some((_, id, t)) if extra.split_whitespace().any(|e| e == k) => { let x = self.value(t, v); out.push(Param { k: *id as u16, v: x }); } _ => { self.err("option", &format!("{own}.{k}")); } }
    }
    /// An effect and its options. Also returns the parts that belong to the ability around it.
    fn op(&mut self, t: &str) -> (Op, Abil) {
        self.depth += 1; if self.depth > 40 { self.depth -= 1; self.err("ability", "loop"); return Default::default(); }
        let fbg = t.contains("KW$ Flashback") && t.contains("PumpZone$ Graveyard"); let t2; let t = if fbg { self.fbgrant = true; t2 = t.replace("KW$ Flashback", "GrantFlashback$ True").replace(" | PumpZone$ Graveyard", ""); &t2[..] } else { t }; // a card in a graveyard gains flashback (its mana cost)
        if t.contains("ReplaceCounter") && t.contains("ChooseCounter$ True") && !t.contains("ValidCounterType") { self.err("option", "ReplaceCounter.ChooseCounter without ValidCounterType"); }
        let ps = script::params(t); let mut o = Op::default(); let mut a = Abil::default(); let mut v = vec![]; let mut extra = ""; let mut own = "?"; self.texts.id(t); o.raw = self.texts.id(t); a.raw = o.raw;
        for (k, x) in &ps { let kind = match *k { "SP" => Ak::Spell, "AB" => Ak::Act, "DB" | "ST" => Ak::None, _ => continue }; a.k = kind; own = x; match APIS.iter().find(|y| y.0 == *x) { Some(y) => { o.api = y.1 as u8; extra = y.2; } None => { self.err("effect", x); } } }
        if ps.iter().any(|p| p.0 == "ValidTgts") { let g = |n: &str| ps.iter().find(|p| p.0 == n).map(|p| p.1); let sel = self.sel(g("ValidTgts").unwrap()); let min = self.amt(g("TargetMin").unwrap_or("1")); let max = self.amt(g("TargetMax").unwrap_or(g("TargetMin").unwrap_or("1"))); let mut tg = Tgt { sel, min, max, zones: 1 << zn::BF, flags: 0, div: 0 };
            if let Some(z) = g("TgtZone") { tg.zones = self.value("zones", z) as u8; } if let Some(z) = g("TargetType") { tg.flags |= tf::STACK; tg.zones = 1 << zn::STACK; for w in z.split(',') { self.word(w, &mut vec![]); } } if g("TargetUnique").is_some() { tg.flags |= tf::UNIQUE; } if let Some(d) = g("DividedAsYouChoose") { tg.flags |= tf::DIVIDED; tg.div = self.amt(d); } if g("TargetValidTargeting").is_some() { self.err("target", "TargetValidTargeting"); }
            // Forge AbilityFactory.adjustChangeZoneTarget: ChangeZone targets in its Origin unless it can target players
            if matches!(own, "ChangeZone" | "ChangeZoneAll") && g("TgtZone").is_none() { if let Some(o) = g("Origin") { if !self.sels[sel as usize..].iter().take_while(|x| **x != S::End || false).any(|x| matches!(x, S::Player | S::You | S::Opponent)) { tg.zones = self.value("zones", o) as u8; } } }
            self.tgts.push(tg); o.tgt = (self.tgts.len() - 1) as Ix; }
        if own == "Investigate" && self.clue == 0 { self.clue = self.token("c_a_clue_draw"); }
        if own == "DelayedTrigger" { let t: Vec<String> = ps.iter().filter(|p| !DELAY_OWN.contains(&p.0)).map(|p| format!("{}$ {}", p.0, p.1)).collect(); let ab = self.abil('T', &t.join(" | ")); self.abils.push(ab); let l = self.list(&[(self.abils.len() - 1) as u16]); v.push(Param { k: K::DelayedAbil_ as u16, v: l }); }
        for (k, x) in &ps { match *k { "SP" | "AB" | "DB" | "ST" => {} k if own == "DelayedTrigger" && !DELAY_OWN.contains(&k) => {} "Cost" => a.cost = self.cost(x), "SubAbility" => o.sub = self.op_named(x), "SorcerySpeed" => a.flags |= af::SORCERY, "ActivationZone" => a.zones = self.value("zones", x) as u8, "Planeswalker" => a.flags |= af::LOYALTY, k if TGT.contains(&k) => {} k if self.sv_key(k, own) => {} k => self.opt(own, k, x, COMMON, extra, &mut v) } }
        o.flags = self.oflags(&v) | if o.tgt != 0 || o.sub != 0 && self.ops[o.sub as usize].flags & of::TARGETS != 0 { of::TARGETS } else { 0 }; o.params = self.span(v); if a.zones == 0 { a.zones = 1 << zn::BF; } if own == "Mana" && a.k == Ak::Act && o.tgt == 0 && a.flags & af::LOYALTY == 0 { a.k = Ak::Mana; } self.depth -= 1; (o, a)
    }
    fn oflags(&self, v: &[Param]) -> u8 { let mut f = 0; for p in v { let n = KEYS.iter().find(|x| x.1 as u16 == p.k).unwrap().0; f |= match n { "UnlessCost" => of::UNLESS, "ActivationLimit" | "GameActivationLimit" => of::LIMIT, "IsPresent" | "IsPresent2" | "CheckSVar" | "ActivationPhases" | "PlayerTurn" | "OpponentTurn" | "ActivationFirstCombat" => of::REST, n if n.starts_with("Condition") => of::COND, _ => 0 }; } f }
    /// Does this static have to be worked out again when something other than a permanent's characteristics changes?
    fn dynamic(&self, v: &[Param]) -> bool { v.iter().any(|p| match KEYS.iter().find(|x| x.1 as u16 == p.k).unwrap().2 { "amt" => !matches!(self.amts[p.v as usize], A::K(_)), "sel" => self.sels[p.v as usize..].iter().take_while(|s| **s != S::End).any(|s| matches!(s, S::Tapped | S::Attacking | S::Blocking | S::Blocked | S::Unblocked | S::Sick | S::Is(_) | S::CtrlBy(_) | S::OwnedBy(_) | S::Ext(..))), _ => false }) }
    fn sv_key(&mut self, _k: &str, _own: &str) -> bool { false }
    pub fn abil(&mut self, kind: char, t: &str) -> Abil {
        if kind == 'A' { let (o, mut a) = self.op(t); self.ops.push(o); a.op = (self.ops.len() - 1) as Ix; return a; }
        let mut ps = script::params(t); for p in ps.iter_mut() { if kind == 'T' && p.0 == "Valiant" { *p = ("ActivationLimit", "1"); } } // Valiant: the first time each turn
        let (head, k) = match kind { 'T' => ("Mode", Ak::Trig), 'S' => ("Mode", Ak::Stat), _ => ("Event", Ak::Repl) }; let Some(m) = ps.iter().find(|p| p.0 == head).map(|p| p.1) else { self.err("ability", "without a mode"); return Abil::default() };
        let mut a = Abil { k, raw: self.texts.id(t), ..Abil::default() }; let found = match k { Ak::Trig => TRIGS.iter().find(|x| x.0 == m).map(|x| (x.1 as u8, x.2)), Ak::Stat => STATS.iter().find(|x| x.0 == m).map(|x| (x.1 as u8, x.2)), _ => REPLS.iter().find(|x| x.0 == m).map(|x| (x.1 as u8, x.2)) };
        let own = format!("{}:{m}", match k { Ak::Trig => "trigger", Ak::Stat => "static", _ => "replacement" }); let Some((id, extra)) = found else { self.err(own.split(':').next().unwrap(), m); return a }; a.mode = id; a.zones = 1 << zn::BF; let mut v = vec![];
        for (k, x) in &ps { match *k { k if k == head => {} "Execute" | "ReplaceWith" => a.op = self.op_named(x), "TriggerZones" | "ActiveZones" | "EffectZone" => a.zones = self.value("zones", x) as u8, "CharacteristicDefining" => { a.flags |= af::CDA; a.zones = 0xff; } "Static" => a.flags |= af::STATIC_TRIG, k => self.opt(&own, k, x, TRIGOPT, extra, &mut v) } }
        let g = |n: &str| ps.iter().find(|p| p.0 == n).map(|p| p.1); if self.oflags(&v) & (of::REST | of::COND | of::LIMIT) != 0 || g("CheckSVar2").is_some() || g("NotPlayerTurn").is_some() || g("Threshold").is_some() || g("Condition").is_some() { a.flags |= af::COND; }
        if k == Ak::Trig && g("TriggerZones").is_none() { let own = g("ValidCard").map_or(false, |x| x.contains(".Self")); a.zones = if own && (m == "ChangesZone" && g("Destination") != Some("Battlefield") && g("Origin") != Some("Battlefield") || matches!(m, "SpellCast" | "SpellCastOrCopy" | "Discarded" | "Cycled" | "Milled" | "Exiled" | "SpellCopied" | "Drawn")) { 0xff } else { 1 << zn::BF }; }
        if k == Ak::Repl && g("ActiveZones").is_none() && g("ValidCard").map_or(false, |x| x.contains(".Self")) { a.zones = 0xff; }
        if k == Ak::Stat && m == "Continuous" { if let Some(z) = g("AffectedZone") { if z != "Battlefield" { for (n, _) in &ps { if !matches!(*n, "Mode" | "Affected" | "AffectedZone" | "MayPlay" | "MayPlayWithoutManaCost" | "EffectZone" | "Description" | "MayLookAt" | "MayPlayText" | "Secondary" | "IsPresent" | "PresentCompare" | "PresentZone" | "CheckSVar" | "SVarCompare" | "Condition" | "PlayerTurn") { self.err("option", &format!("static:Continuous.AffectedZone with {n}")); } } } } }
        if k == Ak::Stat { if a.flags & af::COND != 0 || self.dynamic(&v) { a.flags |= af::DYN; } if g("AddPower").map_or(false, |x| x.contains("Affected")) || g("AddToughness").map_or(false, |x| x.contains("Affected")) { a.flags |= af::EACH | af::DYN; }
            for (n, _) in &ps { a.lay |= match *n { "GainControl" => ly::CTL, "AddType" | "RemoveCardTypes" | "RemoveCreatureTypes" | "RemoveLandTypes" | "RemoveSubTypes" | "RemoveType" | "AddAllCreatureTypes" => ly::TYPE, "SetColor" | "AddColor" => ly::COLOR, "AddKeyword" | "AddAbility" | "AddTrigger" | "AddStaticAbility" | "AddReplacementEffect" | "RemoveAllAbilities" | "RemoveKeyword" => ly::ABIL, "SetPower" | "SetToughness" => if a.flags & af::CDA != 0 { ly::CDA } else { ly::SET }, "AddPower" | "AddToughness" => ly::MOD, _ => 0 }; } }
        a.params = self.span(v); a
    }

    /// The finished tables as one block. Fails if a table is too small, or if any card had an error.
    pub fn build(&mut self) -> Result<Box<Match>, String> {
        if let Some(e) = self.errs.first() { return Err(e.clone()); } let mut m: Box<Match> = unsafe { Box::<Match>::new_zeroed().assume_init() };
        macro_rules! put { ($($f:ident)*) => { $(if self.$f.len() > m.$f.len() { return Err(format!("table {} is full", stringify!($f))); } m.$f[..self.$f.len()].copy_from_slice(&self.$f);)* } } put!(faces abils ops params sels amts defs costs manas tgts lists kws);
        for (i, n) in ["Plains", "Island", "Swamp", "Mountain", "Forest"].iter().enumerate() { m.basic[i] = self.subs.id(n); } for (i, n) in ["Assassin", "Mercenary", "Pirate", "Rogue", "Warlock"].iter().enumerate() { m.outlaw[i] = self.subs.id(n); } if self.subs.v.len() >= 512 { return Err("too many subtypes".into()); } for (i, n) in self.subs.v.iter().enumerate() { if self.creature.contains(n) { m.cresub[(i + 1) / 64] |= 1 << ((i + 1) % 64); } }
        (m.offt, m.offs, m.offr, m.offa) = self.off; m.warpop = self.warpop; m.clue = self.clue; m.alts = self.faces.iter().fold(self.fbgrant as u8, |a, f| a | (f.fb != 0) as u8 | ((f.warp != 0) as u8) << 1 | ((f.flags & ff::PREP != 0) as u8) << 2 | ((f.plot != 0) as u8) << 3 | ((f.flags & ff::ADVENTURE != 0) as u8) << 4); Ok(m)
    }

    // ---- a whole card; returns its first face
    pub fn card(&mut self, c: &script::Card) -> Ix {
        let first = self.faces.len() as Ix; if !c.alt.is_empty() && !matches!(&c.alt[..], "DoubleFaced" | "Modal" | "Adventure" | "Split" | "Omen" | "Prepare") { self.err("two-part card", &c.alt); }
        for _ in &c.faces { self.faces.push(Face::default()); } let prep = c.alt == "Prepare";
        for (n, f) in c.faces.iter().enumerate() {
            self.sv = f.svars.clone(); self.memo.clear(); let mut o = Face { name: self.names.id(&f.name), other: if c.faces.len() > 1 { first + (n as Ix ^ 1) } else { 0 }, ..Face::default() }; if c.alt == "Adventure" { o.flags |= ff::ADVENTURE; }
            let mut subs = vec![]; for w in f.types.split_whitespace() { match typ(w) { Some(b) => o.types |= b, None => subs.push(self.subs.id(w)) } } o.subs = Span { at: self.lists.len() as u16, n: subs.len() as u16 }; self.lists.extend(&subs);
            let cost = f.cost.replace("no cost", ""); if let Some(i) = self.mana(&cost) { o.cost = i; let m = self.manas[i as usize]; o.cmc = m.gen + m.c.iter().sum::<u8>() + m.hy.iter().filter(|x| **x != 0).map(|x| if x & 0x40 != 0 { 2 } else { 1 }).sum::<u8>(); for k in 0..5 { if m.c[k] > 0 { o.color |= 1 << k; } } for h in m.hy { o.color |= h & 31; } } else { self.err("mana cost", &cost); } if f.cost.contains("no cost") { o.flags |= ff::NOCOST; } if !f.colors.is_empty() { o.color = self.value("color", &f.colors.to_string()) as u8; }
            if let Some((p, t)) = f.pt.split_once('/') { let g = |x: &str| x.trim().parse::<i8>().ok(); match (g(p), g(t)) { (Some(p), Some(t)) => { o.p = p; o.t = t; } _ => { o.p = g(p).unwrap_or(0); o.t = g(t).unwrap_or(0); o.flags |= ff::PTX; } } } if !f.loyalty.is_empty() { match f.loyalty.parse() { Ok(n) => o.loyalty = n, _ => { self.err("loyalty", &f.loyalty); } } } if !f.defense.is_empty() { self.err("type", "battle"); }
            // optional additional costs paid as the card is cast are kicker costs: Bargain, and a static OptionalCost of the card itself
            let mut opt: Vec<String> = f.abils.iter().filter(|(k, t)| *k == 'S' && t.contains("Mode$ OptionalCost") && t.contains("ValidCard$ Card.Self")).filter_map(|(_, t)| script::params(t).iter().find(|p| p.0 == "Cost").map(|p| p.1.to_string())).collect();
            for k in &f.kws { if let Some(c) = k.strip_prefix("Offspring:") { opt.push(c.to_string()); } } // 702.175: an optional additional cost; the trigger from its expansion reads OptionalKeywordAmount
            if f.kws.iter().any(|k| k == "Bargain") { opt.push("Sac<1/Artifact;Enchantment;Permanent.token/artifact, enchantment, or token>".to_string()); }
            let mut ab: Vec<Abil> = f.abils.iter().filter(|(k, t)| !(*k == 'S' && t.contains("Mode$ OptionalCost") && t.contains("ValidCard$ Card.Self"))).map(|(k, t)| self.abil(*k, t)).collect();
            if !opt.is_empty() { let mut l = vec![]; for c in &opt { let s = self.cost(c); l.extend([s.at, s.n]); } o.kick = self.list(&l); }
            for k in &f.kws { if k == "Bargain" || k == "Tiered" { continue; } if k.starts_with("MayEffectFromOpeningHand:FromHand") { o.open = true; continue; } /* Tiered: each mode carries its ModeCost */ if let Some(i) = kwix(k) { o.kw |= 1 << i; if k != "Prowess" && k != "Exalted" { continue; } } /* Prowess and Exalted: the bit says it has the keyword, the expansion is the trigger */ let (w, r) = k.split_once(':').unwrap_or((k, "")); if w == "Enchant" { let s = r.split(':').next().unwrap(); o.enchant = self.sel(s); continue; } if (w == "Morph" || w == "Megamorph") && !r.is_empty() && !r.contains('$') { let s = self.cost(r); o.morph = self.list(&[s.at, s.n, (w == "Megamorph") as u16]); continue; } if w == "Chapter" { o.saga = r.split(':').next().and_then(|x| x.parse().ok()).unwrap_or(0); } if w == "Warp" && !r.is_empty() && !r.contains('$') { let s = self.cost(r); o.warp = self.list(&[s.at, s.n]); if self.warpop == 0 { let save = std::mem::take(&mut self.sv); let (op, _) = self.op("DB$ ChangeZone | Defined$ Self | Origin$ Battlefield | Destination$ Exile"); self.ops.push(op); self.warpop = (self.ops.len() - 1) as Ix; self.sv = save; } continue; } if w == "Harmonize" && !r.is_empty() && !r.contains('$') { let s = self.cost(r); o.fb = self.list(&[s.at, s.n]); o.harm = true; continue; } /* 702.180: flashback whose cost tapping a creature reduces */ if w == "Flashback" && !r.is_empty() && !r.contains('$') { let s = self.cost(r); o.fb = self.list(&[s.at, s.n]); continue; } if w == "Plot" && !r.is_empty() && !r.contains('$') { let s = self.cost(r); o.plot = self.list(&[s.at, s.n]); continue; } if w == "AlternateAdditionalCost" { let mut l = vec![]; for c in r.split(':').filter(|c| !c.is_empty()) { let s = self.cost(c); l.extend([s.at, s.n]); } o.acost = self.list(&l); continue; } if w == "Kicker" { let mut l = vec![]; for c in r.split(':').filter(|c| !c.is_empty()) { let s = self.cost(c); l.extend([s.at, s.n]); } o.kick = self.list(&l); continue; } match crate::keywords::expand(w, r, f) { Some(v) => for (kind, t, sv) in v { for (a, b) in sv { self.sv.insert(a, b); } let a = self.abil(kind, &t); ab.push(a); }, None => { self.err("keyword", w); } } }
            for (n, c) in [("Plains", "W"), ("Island", "U"), ("Swamp", "B"), ("Mountain", "R"), ("Forest", "G")] { if o.types & ty::LAND != 0 && f.types.split_whitespace().any(|w| w == n) { let a = self.abil('A', &format!("AB$ Mana | Cost$ T | Produced$ {c}")); ab.push(a); } }
            for a in &ab { let life = if a.cost.n == 2 && self.costs[a.cost.at as usize] == C::Tap { if let C::Life(x) = self.costs[a.cost.at as usize + 1] { match self.amts[x as usize] { A::K(n) => Some(n as u8), _ => None } } else { None } } else { None }; if a.k != Ak::Mana || (a.cost.n != 1 || self.costs[a.cost.at as usize] != C::Tap) && life.is_none() { continue; } let p = self.ops[a.op as usize]; if p.flags & of::LIMIT != 0 { continue; } if p.flags & of::REST != 0 { o.flags |= ff::CMANA; continue; } /* conditional: layers.rs adds its colors while the condition holds */ let g = |n: &str| self.params[p.params.at as usize..(p.params.at + p.params.n) as usize].iter().find(|q| KEYS[q.k as usize - 1].0 == n).map(|q| q.v); if g("RestrictValid").is_some() { o.flags |= ff::RMANA; } let Some(l) = g("Produced") else { continue }; let l = &self.lists[l as usize + 1..l as usize + 9]; let n = g("Amount").map_or(1, |a| match self.amts[a as usize] { A::K(n) => n as u16, _ => 1 }); if let Some(k) = life { o.lmana |= l[1] as u8; o.lpay = k; } else { o.fmana |= l[1] as u8; } if g("AddsNoCounter") == Some(1) { o.ncmana |= l[1] as u8; } o.mana |= l[1] as u8; o.mn = o.mn.max((if l[0] == 0 { l[2..].iter().sum::<u16>() } else { 1 } * n) as u8); }
            for (i, a) in ab.iter_mut().enumerate() { if a.k == Ak::Spell && o.spell == 0 { o.spell = (self.abils.len() + i) as Ix; } let ps = a.params; let me = |n: &str, v: u16| self.params[ps.at as usize..(ps.at + ps.n) as usize].iter().any(|q| KEYS[q.k as usize - 1].0 == n && (v == 0 && self.sels[q.v as usize..].starts_with(&[S::IsCard, S::IsSelf, S::End]) || v != 0 && q.v == v)); if me("ValidCard", 0) { if a.k == Ak::Trig && TRIGS[a.mode as usize - 1].0 == "ChangesZone" { o.flags |= ff::SELFCZ; a.flags |= af::SELF; continue; } if a.k == Ak::Repl && REPLS[a.mode as usize - 1].0 == "Moved" && me("Destination", 1 << zn::BF) { o.flags |= ff::ETB; a.flags |= af::SELF; continue; } } o.kinds |= 1 << a.k as u8; if !matches!(a.k, Ak::Spell | Ak::None) { o.zones |= a.zones; } let b = 1u64 << (a.mode % 64); match a.k { Ak::Trig => o.trigs |= b, Ak::Stat => o.stats |= b, Ak::Repl => o.repls |= b, _ => {} } if a.zones & !(1 << zn::BF) != 0 && a.flags & af::CDA == 0 { match a.k { Ak::Trig => self.off.0 |= b, Ak::Stat => self.off.1 |= b, Ak::Repl => self.off.2 |= b, Ak::Act | Ak::Mana => self.off.3 |= a.zones, _ => {} } } } o.abils = Span { at: self.abils.len() as u16, n: ab.len() as u16 }; self.abils.extend(ab); if prep { o.flags |= ff::PREP; } self.faces[first as usize + n] = o;
        }
        first
    }
}
/// `Condition$` words that select.rs condition() reads.
/// Options of DelayedTrigger that belong to the effect; the rest make up the trigger it waits with.
const DELAY_OWN: &[&str] = &["SP", "AB", "DB", "ST", "RememberObjects", "ThisTurn", "SubAbility", "Cost", "SpellDescription", "StackDescription", "AILogic"];
/// `Duration$` words that state.rs `dur` covers (engine.rs dur_of).
const DURW: &[&str] = &["Permanent", "UntilHostLeavesPlay", "UntilYourNextTurn", "UntilEndOfCombat", "UntilTheEndOfYourNextTurn", "UntilHostLeavesPlayOrEOT", "AsLongAsInPlay"];
const CONDW: &[&str] = &["Kicked", "PlayerTurn", "NotPlayerTurn", "Threshold", "Hellbent", "Metalcraft", "Delirium"];
/// Counter kinds with a fixed number, in order from 1. See `ck` in state.rs.
const CTRS: &[&str] = &["P1P1", "M1M1", "POISON", "ENERGY", "LOYALTY", "LORE", "STUN", "SHIELD", "DEFENSE"];
fn own3(t: &str) -> bool { t.is_empty() || t == "CARDNAME" || t == "NICKNAME" }
pub fn kwix(k: &str) -> Option<u8> { KWS.iter().find(|x| x.0 == k).map(|x| x.1.trailing_zeros() as u8) }
fn prop_of(p: &str, b: &mut B) -> Option<Pr> { Some(match p { "Amount" => Pr::Count, "CardPower" => Pr::Power, "CardToughness" => Pr::Tough, "CardManaCost" | "CMC" => Pr::Cmc, "CardNumColors" => Pr::Colors, "LifeTotal" => Pr::Life, "CardsInHand" => Pr::Hand, _ => return p.strip_prefix("CardCounters.").map(|k| Pr::Counters(b.ctrs.id(k) as u8)) }) }
const DEFS: &[(&str, D)] = &[("Self", D::SelfCard), ("CARDNAME", D::SelfCard), ("You", D::You), ("Targeted", D::Targeted), ("ThisTargetedCard", D::ThisTarget), ("TargetedPlayer", D::Targeted), ("ParentTarget", D::ParentTarget), ("ParentTargeted", D::ParentTarget), ("Remembered", D::Remembered), ("RememberedCard", D::Remembered), ("RememberedLKI", D::Remembered), ("DelayTriggerRemembered", D::Remembered), ("DelayTriggerRememberedLKI", D::Remembered), ("Imprinted", D::Imprinted), ("ExiledWith", D::ExiledWith), ("ChosenCard", D::ChosenCard), ("ChosenPlayer", D::ChosenPlayer), ("Player.Chosen", D::ChosenPlayer), ("ReplacedCard", D::Replaced), ("ReplacedPlayer", D::ReplacedPlayer), ("Enchanted", D::AttachedTo), ("Equipped", D::AttachedTo), ("AttachedTo", D::AttachedTo), ("EffectSource", D::EffectSource), ("Sacrificed", D::Sacrificed), ("Discarded", D::Discarded), ("TopOfLibrary", D::TopLib), ("ActivePlayer", D::ActivePlayer), ("DefendingPlayer", D::DefendingPlayer), ("TriggeredSourceSA", D::Trig(tr::SPELL)), ("AttachedBy", D::AttachedBy), ("CorrectedSelf", D::CorrectedSelf), ("TargetedOrController", D::TargOrCtl), ("DirectRemembered", D::Remembered), ("OriginalHost", D::EffectSource), ("TriggeredAttackingPlayer", D::Trig(tr::PLAYER)), ("ThisTargetedPlayer", D::ThisTarget), ("ReplacedTarget", D::Replaced),
    ("TriggeredCard", D::Trig(tr::NOW)), ("TriggeredCardLKICopy", D::Trig(tr::CARD)), ("TriggeredNewCardLKICopy", D::Trig(tr::NEW)), ("TriggeredNewCard", D::Trig(tr::NEW)), ("TriggeredPlayer", D::Trig(tr::PLAYER)), ("TriggeredActivator", D::Trig(tr::PLAYER)), ("TriggeredTarget", D::Trig(tr::TARGET)), ("TriggeredTargetLKICopy", D::Trig(tr::TARGET)), ("TriggeredSource", D::Trig(tr::SOURCE)), ("TriggeredSourceLKICopy", D::Trig(tr::SOURCE)), ("TriggeredSpellAbility", D::Trig(tr::SPELL)), ("TriggeredAttacker", D::Trig(tr::ATTACKER)), ("TriggeredAttackerLKICopy", D::Trig(tr::ATTACKER)), ("TriggeredBlocker", D::Trig(tr::BLOCKER)), ("TriggeredBlockerLKICopy", D::Trig(tr::BLOCKER)), ("TriggeredDefendingPlayer", D::Trig(tr::DEFENDER)), ("TriggeredAttackedTarget", D::Trig(tr::DEFENDER))];
