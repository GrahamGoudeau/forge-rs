// The whole game in one Copy struct of fixed arrays. Links are entity ids or slot numbers, never pointers.
// Entity 0 is nothing, 1 and 2 are the players, the rest are cards, tokens, and abilities on the stack.
use crate::ir::*;
pub type E = u8; pub type B = u64; // B: a set of battlefield slots
pub const NS: usize = B::BITS as usize; pub const NE: usize = 256; pub const NT: usize = 7; pub const NSTK: usize = 24; pub const NTMP: usize = 40; pub const NREL: usize = 48; pub const NFL: usize = 12; pub const NCTR: usize = 24; pub const NUSED: usize = 16; pub const NGA: usize = 24; pub const NLIST: usize = 126; pub const NOS: usize = 255;
/// An object as it was at one moment. If it changed zones since (`zcc` moved on), it is a different object (rule 400.7).
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)] #[repr(C)] pub struct Ref { pub e: E, pub z: u8 }
pub const NO: Ref = Ref { e: 0, z: 0 };
pub const fn pl(p: usize) -> Ref { Ref { e: p as E + 1, z: 0 } }
impl Ref { #[inline] pub fn player(self) -> Option<usize> { if self.e == 1 || self.e == 2 { Some(self.e as usize - 1) } else { None } } #[inline] pub fn some(self) -> bool { self.e != 0 } #[inline] pub fn u(self) -> u16 { self.e as u16 | (self.z as u16) << 8 } #[inline] pub fn of(u: u16) -> Ref { Ref { e: u as E, z: (u >> 8) as u8 } } }
/// A spell or ability on the stack, and the context every rule function reads: who, from what, with which targets and event.
#[derive(Clone, Copy, Default, Debug)] #[repr(C)] pub struct It {
    pub op: Ix, pub ab: Ix, pub face: Ix, pub x: i16, pub n: i16 /* number carried by the event */, pub modes: u16 /* 4 bits per chosen mode, plus one */,
    pub src: Ref, pub id: Ref /* itself on the stack */, pub ctl: u8, pub k: Ak, pub flags: u8, pub nt: u8, pub d: u8 /* step of the chain being run */, pub kick: u8, pub from: u8 /* zone it was cast from */, pub spent: u8 /* colors of mana spent to cast it */,
    pub ev: [Ref; 5], pub t: [Ref; NT], pub td: [u8; NT] /* step that chose the target */, pub dv: [u8; NT] /* share of a divided effect */,
}
pub mod itf { pub const COPY: u8 = 1; pub const NOPAY: u8 = 2; pub const FLASHBACK: u8 = 4; pub const LAND: u8 = 8; pub const WARP: u8 = 16; pub const DOWN: u8 = 32; /* cast face down */ pub const ADV: u8 = 64; /* cast as an Adventure */ pub const NOCTR: u8 = 128; /* can't be countered (paid with Cavern of Souls' mana) */ }
/// A continuous effect with an end: from Pump, Animate, GainControl and so on.
#[derive(Clone, Copy, Default, Debug)] #[repr(C)] pub struct Tmp { pub r: Ref, pub k: Tk, pub dur: u8, pub a: i16, pub b: i16, pub ts: u16, pub src: Ref, pub who: u8, pub turn: u16 }
#[derive(Clone, Copy, Default, Debug, PartialEq)] #[repr(u8)] pub enum Tk { #[default] None, Pump /* a power, b toughness */, Kw /* a index in kws */, NoKw, SetPT /* i16::MIN leaves it */, Types /* a list: bits, subtypes; b flags tyf */, Color /* a bits, b 1 = replaces */, NoAbil, Abils /* a list */, Ctl /* a player */, Switch, Kw1 /* a: one keyword's bit */, DieExile /* if it would die, it is exiled instead */, Regen /* a regeneration shield */, Prevent /* a: damage still to prevent */ }
pub mod tyf { pub const REPLACE: i16 = 1; pub const NOCRE: i16 = 2; pub const NOSUB: i16 = 4; pub const NOLAND: i16 = 8; pub const ALLSUB: i16 = 16; }
pub mod dur { pub const EOT: u8 = 0; pub const PERM: u8 = 1; pub const HOST: u8 = 2 /* while src stays on the battlefield */; pub const NEXT: u8 = 3 /* until `who`'s next turn */; pub const COMBAT: u8 = 4; pub const TAPPED: u8 = 5; pub const NEXTEND: u8 = 6 /* until the end of `who`'s next turn */; pub const HOSTEOT: u8 = 7 /* HOST, or end of turn */; pub const ONCE: u8 = 16; }
/// Abilities that belong to no permanent: Effect, emblems, delayed triggers. `id` is an entity in the command zone.
#[derive(Clone, Copy, Default, Debug)] #[repr(C)] pub struct Fl { pub id: Ref, pub src: Ref, pub abs: [Ix; 3] /* lists: statics, triggers, replacements */, pub ctl: u8, pub dur: u8 /* dur, | ONCE for a delayed trigger that fires once */, pub x: i16, pub ts: u16, pub turn: u16 /* made in this turn */, pub ez: u8 /* ends when a remembered object leaves these zones */, pub fz: u8 /* forgets an object that leaves these zones; ends when none is left */ }
#[derive(Clone, Copy, Default, Debug)] #[repr(C)] pub struct Rel { pub k: u8, pub h: Ref, pub v: Ref }
/// What `Rel` holds. Values that are not objects use `Ref::of(number)`.
pub mod rel { pub const UNTIL: u8 = 17; /* returns when h leaves */ pub const UNTILH: u8 = 18; /* returns to the hand */ pub const REM: u8 = 1; pub const IMP: u8 = 2; pub const EXW: u8 = 3; pub const CHC: u8 = 4; pub const CHP: u8 = 5; pub const NUM: u8 = 6; pub const TYPE: u8 = 7; pub const COL: u8 = 8; pub const SAC: u8 = 9; pub const DISC: u8 = 10; pub const EXI: u8 = 11; pub const TAP: u8 = 12; pub const NAME: u8 = 13; pub const PAIR: u8 = 14; pub const REMN: u8 = 15; pub const KICK: u8 = 16; pub const WARP: u8 = 19; /* v: the turn it was exiled by warp */ pub const SUSPECT: u8 = 20; pub const PREPARED: u8 = 21; pub const PLOT: u8 = 22; pub const FBGRANT: u8 = 23; /* v: the turn it gained flashback */ pub const ADVENT: u8 = 24; /* on an adventure in exile (715.4) */ /* v: the turn it was plotted */ }
#[derive(Clone, Copy, Default, Debug)] #[repr(C)] pub struct Ctr { pub r: Ref, pub k: u8, pub n: u8 }
#[derive(Clone, Copy, Default, Debug, PartialEq)] #[repr(u8)] pub enum At { #[default] Begin, Check, Act, Resolve, End }
pub mod ph { pub const UNTAP: u8 = 0; pub const UPKEEP: u8 = 1; pub const DRAW: u8 = 2; pub const MAIN1: u8 = 3; pub const BEGIN: u8 = 4; pub const ATTACK: u8 = 5; pub const BLOCK: u8 = 6; pub const FIRST: u8 = 7; pub const DAMAGE: u8 = 8; pub const ENDC: u8 = 9; pub const MAIN2: u8 = 10; pub const END: u8 = 11; pub const CLEAN: u8 = 12; }
// where each zone list lives in `zs`: (start, room) for player 0; player 1 follows at +ZP
const ZA: [(usize, usize); 5] = [(0, 128), (128, 32), (0, 0), (160, 128), (288, 64)]; pub const ZP: usize = 352; pub const ZA_HAND: usize = ZA[1].0;
#[derive(Clone, Copy)] #[repr(C, align(64))] pub struct St {
    // battlefield sets
    pub ctl: [B; 2], pub tap: B, pub sick: B, pub atk: B, pub blk: B, pub blkd: B, pub tok: B, pub fd: B, pub phased: B, pub dth: B, pub bctl: B /* set: player 1, before effects; after it left, its last controller */,
    // derived by layers.rs
    pub ty: [B; 13] /* by type bit number */, pub col: [B; 5], pub trg: B, pub sta: B, pub rep: B, pub act: B, pub man: B, pub noab: B, pub subx: B, pub subo: B, pub mc: [B; 6] /* one tap makes this color */, pub big: B /* one tap makes more than one */, pub lman: B /* makes a color only for life */, pub rman: B /* its tap mana is restricted: not used by the automatic payer */, pub saga: B /* its face is a Saga (derived, for the state-based check) */, pub cman: B /* has tap mana abilities with a condition */, pub mayp: bool /* some static lets a player play cards from another zone */, pub etok: [u64; 4] /* entities that are tokens (copies of cards included) */, pub castlog: [(E, u8); 24], pub mvlog: [(E, u8); 16] /* moves this turn: from << 4 | to */, pub nmv: u8 /* spells cast this turn: entity, caster */, pub ncast: u8, pub tin: [u16; NS] /* turn it entered the battlefield */, pub hst: B /* haste */, pub maxh: [u8; 2], pub xland: [u8; 2], pub modes: u64, pub rmodes: u64, pub smodes: u64,
    pub rng: u64, pub life: [i16; 2], pub turn: u16, pub ts: u16, pub ap: u8, pub pr: u8, pub ph: u8, pub at: At, pub passes: u8, pub nst: u8, pub npend: u8, pub over: u8 /* 1 + winner, 3 a draw */, pub dirty: bool, pub chk: bool, pub dyns: bool /* a live static depends on more than characteristics */, pub plain: bool /* the last rebuild found no continuous effect and no such static */, pub quiet: u8 /* player p has no legal action: bit p at instant speed, bit p + 2 in the own main phase */, pub rot: u8,
    pub ntmp: u8, pub nrel: u8, pub nfl: u8, pub nctr: u8, pub nused: u8, pub nga: u8, pub nsubx: u8, pub ne: u8, pub kn: [u8; 2] /* known cards on top of the library */, pub kb: [u8; 2] /* and at its bottom */, pub skipdmg: bool, pub again: bool, pub first: B /* dealt first-strike damage */, pub left: B /* left the battlefield since the last derive; their triggers still look back */, pub warp: B /* cast for warp: exiled at the next end step */, pub tz: [E; 8] /* tokens that left the battlefield and cease to exist */, pub ntz: u8, pub lost: u8, pub prio: u32, pub acts: u32, pub gen: u32 /* changes whenever `quiet` is cleared: what was legal may have changed */,
    pub pool: [[u8; 6]; 2], pub poison: [u8; 2], pub energy: [u8; 2], pub lands: [u8; 2], pub drawn: [u8; 2], pub sacd: [u8; 2] /* permanents sacrificed this turn */, pub cast: [u8; 2], pub gained: [i16; 2], pub lostl: [i16; 2], pub zn: [[u8; 5]; 2],
    // per slot
    pub pw: [i16; NS], pub tf: [i16; NS], pub dmg: [i16; NS], pub face: [Ix; NS], pub types: [u16; NS], pub tss: [u16; NS], pub kw: [u64; NS], pub ent: [E; NS], pub sz: [u8; NS], pub p1: [i8; NS], pub color: [u8; NS], pub xp: [u8; NS] /* X paid */, pub kk: [u8; NS] /* kicks paid */, pub att: [Ref; NS], pub bof: [u8; NS], pub dfn: [Ref; NS],
    // per entity
    pub ef: [Ix; NE], pub zone: [u8; NE], pub own: [u8; NE], pub zcc: [u8; NE], pub slot: [u8; NE],
    pub zs: [E; ZP * 2], pub hi: [[u16; 32]; 2] /* for each card in hand, what legal() first looks at: hand_info */, pub rels: [Rel; NREL], pub ctrs: [Ctr; NCTR], pub tmp: [Tmp; NTMP], pub fl: [Fl; NFL], pub used: [(Ref, Ix, u8); NUSED], pub ga: [(u8, Ix); NGA] /* granted abilities, derived */, pub sx: [(u8, u16); 32] /* extra subtypes, derived */,
    pub st: [It; NSTK] /* stack from the bottom, waiting triggers from the end */,
}
impl St { pub fn new() -> St { let mut s: St = unsafe { std::mem::zeroed() }; s.zone = [zn::NONE; NE]; s.slot = [NOS as u8; NE]; s.ne = 3; s.life = [20; 2]; s.rng = 1; s.dirty = true; s.turn = 1; s } }
/// A hand card for legal(): mana value, then flags.
pub mod hif { pub const LAND: u16 = 1 << 8; pub const NOCOST: u16 = 1 << 9; pub const FAST: u16 = 1 << 10 /* instant or flash */; pub const HAB: u16 = 1 << 11 /* has abilities that work in the hand */; pub const ALT: u16 = 1 << 12 /* can be cast face down or warped */; }
#[inline] pub fn hand_info(f: &Face) -> u16 { f.cmc as u16 | if f.types & ty::LAND != 0 { hif::LAND } else { 0 } | if f.flags & ff::NOCOST != 0 { hif::NOCOST } else { 0 } | if f.types & ty::INSTANT != 0 || f.kw & kw::FLASH != 0 { hif::FAST } else { 0 } | if f.zones >> zn::HAND & 1 != 0 { hif::HAB } else { 0 } | if f.morph != 0 || f.warp != 0 || f.plot != 0 || f.flags & ff::ADVENTURE != 0 { hif::ALT } else { 0 } }
pub mod apre { pub const V: u16 = 1 << 15; pub const ACT: u16 = 1 << 14; pub const MANA: u16 = 1 << 13; pub const ZBF: u16 = 1 << 12; pub const SORC: u16 = 1 << 11; pub const TAP: u16 = 1 << 10; pub const UNTAP: u16 = 1 << 9; }
pub struct Bits(pub B); impl Iterator for Bits { type Item = usize; #[inline] fn next(&mut self) -> Option<usize> { if self.0 == 0 { None } else { let i = self.0.trailing_zeros(); self.0 &= self.0 - 1; Some(i as usize) } } }
#[inline] pub fn bits(m: B) -> Bits { Bits(m) }
#[inline] pub fn bit(i: usize) -> B { if i < NS { 1 << i } else { 0 } }

/// A short list on the stack frame.
#[derive(Clone, Copy)] pub struct List { pub n: usize, pub v: [Ref; NLIST] }
impl List { #[inline] pub fn new() -> List { List { n: 0, v: [NO; NLIST] } } #[inline] pub fn one(r: Ref) -> List { let mut l = List::new(); l.push(r); l } #[inline] pub fn push(&mut self, r: Ref) { if self.n < NLIST { self.v[self.n] = r; self.n += 1; } } #[inline] pub fn s(&self) -> &[Ref] { &self.v[..self.n] } pub fn has(&self, r: Ref) -> bool { self.s().contains(&r) } }
/// What happened, for triggers and replacements. `r` slots are named in ir::tr.
#[derive(Clone, Copy, Default, Debug)] pub struct Ev { pub r: [Ref; 5], pub n: i16, pub from: u8, pub to: u8, pub flags: u8, pub k: u16 /* counter kind, phase and so on */ }
pub mod evf { pub const COMBAT: u8 = 1; pub const ALONE: u8 = 2; pub const FIRST: u8 = 4; pub const LOOKBACK: u8 = 8; }

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Stop { Ask, Over, Full, Bug }
pub type R<T = ()> = Result<T, Stop>;
/// Where the engine finds something it cannot do. With BUGPANIC set it panics, so a backtrace shows the place (for finding the cause).
pub static BUGPANIC: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Print each effect step as it runs (for finding causes).
pub static STEPTRACE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cold] pub fn bug() -> Stop { if BUGPANIC.load(std::sync::atomic::Ordering::Relaxed) { panic!("engine bug"); } Stop::Bug }
/// Time a part: prof!(self, 2, expr). Free without the `prof` feature. Parts: 0 legal, 1 derive, 2 sba, 3 take, 4 resolve, 5 combat, 6 scan, 7 setup.
#[macro_export] macro_rules! prof { ($g:expr, $k:expr, $e:expr) => {{ #[cfg(feature = "prof")] let t0 = unsafe { core::arch::x86_64::_rdtsc() }; let r = $e; #[cfg(feature = "prof")] { $g.prof[$k] += unsafe { core::arch::x86_64::_rdtsc() } - t0; } r }} }
/// Every decision. `opts` are Refs packed with `Ref::u`, action indices, or plain numbers; 0 means "none" or "stop" where it is offered.
#[derive(Clone, Copy, PartialEq, Debug)] #[repr(u8)] pub enum Qk { Act, Target, Mode, X, Number, Yes, Kick, Attack, Block, Order, Pay, Color, Card, Discard, Sac, Exile, TapFor, Damage, Scry, Surveil, Counter, Type, Name, Player, Keyword, Repl, Divide, PayUnless, Trigger, Top, Shuffle, Rnd, Harm /* Harmonize: tap a creature? */, HarmTap /* which creature */ }
pub struct Ask<'a> { pub k: Qk, pub who: usize, pub it: &'a It, pub opts: &'a [u16] }
#[derive(Clone, Copy, Debug, Default, PartialEq)] pub struct Act { pub k: u8 /* 1 land, 2 cast, 3 activate, 4 mana, 5 turn face up */, pub kind: u8 /* index into ALT, 0 is the plain cost */, pub r: Ref, pub ab: Ix, pub face: Ix }
#[derive(Clone, Copy, Default, Debug)] pub struct Zc { pub old: Ref, pub new: Ref, pub from: u8, pub to: u8, pub slot: u8, pub own: u8, pub cause: Ref }

/// What each face gives the slot it is in, by slot, as derive() would write it; `face` says which face each slot's values are for.
#[derive(Clone)] pub struct Base { pub face: [Ix; NS], pub pw: [i16; NS], pub tf: [i16; NS], pub types: [u16; NS], pub color: [u8; NS], pub kw: [u64; NS], pub tr: [u64; NS], pub st: [u64; NS], pub rp: [u64; NS], pub trg: B, pub sta: B, pub rep: B, pub act: B, pub man: B, pub big: B, pub lman: B /* makes a color only for life */, pub rman: B, pub cman: B, pub saga: B, pub mc: [B; 6], pub cont: B, pub dyn_: B }
#[derive(Clone)] pub struct G<'m> {
    pub m: &'m Match, pub s: St,
    pub ask: fn(&mut G<'m>, &Ask) -> R<usize>, pub ans: [u16; 96], pub na: usize, pub ia: usize, // answers already given to this step, used first
    pub evq: [Zc; NLIST], pub nev: usize, pub fast: bool, pub from: u8 /* step the next turn starts at */, pub script: bool /* `ask` also decides payments and chance, as recorded */, pub later: bool /* something illegal now becomes legal without a change of state */, pub acts: [[Act; NLIST]; 2], pub nact: [usize; 2], pub lp: usize /* player being listed */, pub cdelta: i32 /* generic mana added to the cost being paid (rules.rs cost_delta) */, pub npick: u32 /* questions asked this game */, pub discarding: bool /* the move under way is a discard */, pub spent: u8 /* colors the last mana payment used */, pub free: bool /* the cost being paid needs no mana */, pub as_spell: Ref /* selectors treat this card as a spell (Play's ValidSA) */, pub dsrc: [Ref; 16], pub ndsrc: usize, pub dtgt: [Ref; 16], pub ndtgt: usize /* sources and targets of the damage batch now triggering */,
    pub halt: u8 /* research horizon: the turn stops (Stop::Ask) at the start of this step; 0xff never */, pub noctr: bool /* the mana just paid makes the spell uncounterable */, pub rev: Ev /* the event being replaced */, pub upd: bool /* the replacement changed it, so it still happens */, pub rused: [(Ref, Ix); 12], pub nru: usize,
    pub prof: [u64; 16], pub calls: [u64; 16], // time stamp counts per part, with the `prof` feature (see prof!)
    pub bc: Base, pub apre: [u16; N_ABIL] /* play.rs pre(): cheap facts about each ability, 0 until worked out */,
    pub dtr: Ref /* the delayed trigger now triggering */, pub etbface: Ix /* the next object to enter the battlefield enters as a copy of this face */, pub etbdown: bool, pub etbc: [(u8, u8); 4], pub netbc: usize, pub etbtap: bool, pub etbx: u8, pub etbk: u8, // what the next object to enter the battlefield gets
}
impl<'m> G<'m> {
    pub fn new(m: &'m Match, ask: fn(&mut G<'m>, &Ask) -> R<usize>) -> G<'m> { G { m, s: St::new(), ask, halt: 0xff, noctr: false, ans: [0; 96], na: 0, ia: 0, evq: [Zc::default(); NLIST], nev: 0, fast: true, from: 0, script: false, later: false, acts: [[Act::default(); NLIST]; 2], nact: [0; 2], lp: 0, cdelta: 0, npick: 0, discarding: false, spent: 0, free: false, as_spell: NO, dsrc: [NO; 16], ndsrc: 0, dtgt: [NO; 16], ndtgt: 0, rev: Ev::default(), upd: false, rused: [(NO, 0); 12], nru: 0, prof: [0; 16], calls: [0; 16], apre: [0; N_ABIL], bc: Base { face: [Ix::MAX; NS], pw: [0; NS], tf: [0; NS], types: [0; NS], color: [0; NS], kw: [0; NS], tr: [0; NS], st: [0; NS], rp: [0; NS], trg: 0, sta: 0, rep: 0, act: 0, man: 0, big: 0, lman: 0, rman: 0, cman: 0, saga: 0, mc: [0; 6], cont: 0, dyn_: 0 }, dtr: NO, etbface: 0, etbdown: false, etbc: [(0, 0); 4], netbc: 0, etbtap: false, etbx: 0, etbk: 0 } }
    #[inline] pub fn rnd(&mut self, n: usize) -> usize { let s = &mut self.s.rng; *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; (((*s >> 32) * n as u64) >> 32) as usize }
    /// Index of the chosen option. One option is no choice and is not asked.
    pub fn pick(&mut self, k: Qk, who: usize, it: &It, opts: &[u16]) -> R<usize> {
        if opts.len() < 2 { return if opts.is_empty() { Err(crate::state::bug()) } else { Ok(0) }; }
        self.npick += 1; if self.npick > 1_000_000 { return Err(crate::state::bug()); } // a loop of questions: stop the game
        if self.ia < self.na { let a = self.ans[self.ia] as usize; self.ia += 1; return if a < opts.len() { Ok(a) } else { Err(crate::state::bug()) }; }
        (self.ask)(self, &Ask { k, who, it, opts })
    }
    pub fn yes(&mut self, k: Qk, who: usize, it: &It) -> R<bool> { Ok(self.pick(k, who, it, &[0, 1])? == 1) }
    pub fn num(&mut self, k: Qk, who: usize, it: &It, lo: i32, hi: i32) -> R<i32> { if hi <= lo { return Ok(lo); } let mut o = [0u16; 64]; let n = ((hi - lo + 1) as usize).min(64); for i in 0..n { o[i] = (lo + i as i32) as u16; } Ok(lo + self.pick(k, who, it, &o[..n])? as i32) }
    pub fn one_of(&mut self, k: Qk, who: usize, it: &It, l: &List, may_skip: bool) -> R<Ref> { if l.n == 0 { return Ok(NO); } let mut o = [0u16; NLIST + 1]; let s = may_skip as usize; for i in 0..l.n { o[i + s] = l.v[i].u(); } let i = self.pick(k, who, it, &o[..l.n + s])?; Ok(Ref::of(o[i])) }
    /// Between `lo` and `hi` of them, one question each.
    pub fn some_of(&mut self, k: Qk, who: usize, it: &It, l: &List, lo: usize, hi: usize) -> R<List> { let mut out = List::new(); let mut rest = *l; while out.n < hi && rest.n > 0 { if out.n < lo && rest.n <= lo - out.n { for r in rest.s() { out.push(*r); } break; } let r = self.one_of(k, who, it, &rest, out.n >= lo)?; if !r.some() { break; } out.push(r); let i = rest.s().iter().position(|x| *x == r).unwrap(); rest.v.copy_within(i + 1..rest.n, i); rest.n -= 1; } Ok(out) }

    // ---- objects
    #[inline] pub fn live(&self) -> B { (self.s.ctl[0] | self.s.ctl[1]) & !self.s.phased }
    #[inline] pub fn now(&self, e: E) -> Ref { Ref { e, z: self.s.zcc[e as usize] } }
    #[inline] pub fn cur(&self, r: Ref) -> bool { r.e != 0 && self.s.zcc[r.e as usize] == r.z }
    #[inline] pub fn sref(&self, i: usize) -> Ref { Ref { e: self.s.ent[i], z: self.s.sz[i] } }
    /// Its slot if this object is on the battlefield now.
    #[inline] pub fn bf(&self, r: Ref) -> Option<usize> { let i = self.s.slot[r.e as usize] as usize; if i < NS && self.cur(r) && self.s.zone[r.e as usize] == zn::BF && self.live() >> i & 1 != 0 { Some(i) } else { None } }
    /// The slot that holds what this object is, or was when it left the battlefield; NOS if it was never there or the slot was reused.
    #[inline] pub fn lki(&self, r: Ref) -> usize { let i = self.s.slot[r.e as usize] as usize; if i < NS && self.s.ent[i] == r.e && self.s.sz[i] == r.z { i } else { NOS } }
    #[inline] pub fn sctl(&self, i: usize) -> usize { (self.s.ctl[1] >> i & 1) as usize }
    /// Controller: of a permanent (or its last one), of a stack object, or the owner.
    pub fn ctl(&self, r: Ref) -> usize { if let Some(p) = r.player() { return p; } let i = self.lki(r); if i != NOS { let on = (self.s.ctl[0] | self.s.ctl[1]) >> i & 1 != 0 && self.cur(r); return ((if on { self.s.ctl[1] } else { self.s.bctl }) >> i & 1) as usize; } if let Some(k) = self.on_stack(r) { return self.s.st[k].ctl as usize; } for f in &self.s.fl[..self.s.nfl as usize] { if f.id == r { return f.ctl as usize; } } self.s.own[r.e as usize] as usize }
    pub fn on_stack(&self, r: Ref) -> Option<usize> { self.s.st[..self.s.nst as usize].iter().position(|i| i.id == r) }
    #[inline] pub fn fc(&self, r: Ref) -> &'m Face { let i = self.lki(r); let m = self.m; &m.faces[if i != NOS { self.s.face[i] } else { self.s.ef[r.e as usize] } as usize] }
    pub fn types(&self, r: Ref) -> u16 { let i = self.lki(r); if i != NOS { self.s.types[i] } else { self.fc(r).types } }
    pub fn color(&self, r: Ref) -> u8 { let i = self.lki(r); if i != NOS { self.s.color[i] } else { let f = self.fc(r); if f.kw & kw::DEVOID != 0 { 0 } else { f.color } } }
    pub fn kwo(&self, r: Ref) -> u64 { let i = self.lki(r); if i != NOS { self.s.kw[i] } else { self.fc(r).kw } }
    pub fn power(&self, r: Ref) -> i32 { let i = self.lki(r); if i != NOS { self.s.pw[i] as i32 } else { let f = self.fc(r); if f.flags & ff::PTX != 0 { self.ptx(r, f, K::SetPower_) } else { f.p as i32 } } }
    pub fn tough(&self, r: Ref) -> i32 { let i = self.lki(r); if i != NOS { self.s.tf[i] as i32 } else { let f = self.fc(r); if f.flags & ff::PTX != 0 { self.ptx(r, f, K::SetToughness_) } else { f.t as i32 } } }
    /// Power or toughness that an ability of the card defines, away from the battlefield.
    fn ptx(&self, r: Ref, f: &Face, k: K) -> i32 { for j in f.abils.at..f.abils.at + f.abils.n { let a = &self.m.abils[j as usize]; if a.flags & af::CDA != 0 { if let Some(v) = self.m.get(a.params, k) { return self.amt(v, &self.ctx(j, r, self.ctl(r), 0)); } } } 0 }
    pub fn cmc(&self, r: Ref) -> i32 { let f = self.fc(r); let mut n = f.cmc as i32; if let Some(k) = self.on_stack(r) { n += self.s.st[k].x as i32 * self.m.manas[f.cost as usize].x as i32; } n }
    pub fn ctrn(&self, r: Ref, k: u8) -> i32 { let i = self.lki(r); if k == 1 { return if i != NOS { self.s.p1[i].max(0) as i32 } else { 0 }; } if k == 2 { return if i != NOS { (-(self.s.p1[i] as i32)).max(0) as i32 } else { 0 }; } if let Some(p) = r.player() { if k == 3 { return self.s.poison[p] as i32; } if k == 4 { return self.s.energy[p] as i32; } } self.s.ctrs[..self.s.nctr as usize].iter().filter(|c| c.r == r && c.k == k).map(|c| c.n as i32).sum() }
    /// has_sub for the object in slot i, when slot i is where that object is.
    #[inline] pub fn sub_at(&self, i: usize, sub: u16) -> bool { let s = &self.s; if s.subx >> i & 1 != 0 && s.sx[..s.nsubx as usize].iter().any(|x| x.0 as usize == i && x.1 == sub) { return true; } if s.subo >> i & 1 != 0 { return false; } if s.kw[i] & kw::CHANGELING != 0 && self.m.cresub[sub as usize / 64] >> (sub % 64) & 1 != 0 { return true; } let f = &self.m.faces[s.face[i] as usize]; self.m.lists[f.subs.at as usize..(f.subs.at + f.subs.n) as usize].contains(&sub) }
    pub fn has_sub(&self, r: Ref, sub: u16) -> bool { let i = self.lki(r); let f = self.fc(r); if i != NOS && self.s.subx >> i & 1 != 0 && self.s.sx[..self.s.nsubx as usize].iter().any(|x| x.0 as usize == i && x.1 == sub) { return true; } if i != NOS && self.s.subo >> i & 1 != 0 { return false; } if self.kwo(r) & kw::CHANGELING != 0 && self.m.cresub[sub as usize / 64] >> (sub % 64) & 1 != 0 { return true; } self.m.lists[f.subs.at as usize..(f.subs.at + f.subs.n) as usize].contains(&sub) }

    // ---- zone lists; the end of a library is its top
    #[inline] pub fn list(&self, z: u8, p: usize) -> &[E] { if z == zn::BF || z > zn::EXILE { return &[]; } let a = ZA[z as usize].0 + ZP * p; &self.s.zs[a..a + self.s.zn[p][z as usize] as usize] }
    pub fn zadd(&mut self, z: u8, p: usize, e: E, at: usize) -> R { let (a, room) = ZA[z as usize]; let a = a + ZP * p; let n = self.s.zn[p][z as usize] as usize; if n == room { return Err(Stop::Full); } let at = at.min(n); self.s.zs.copy_within(a + at..a + n, a + at + 1); self.s.zs[a + at] = e; self.s.zn[p][z as usize] += 1; if z == zn::HAND { let h = &mut self.s.hi[p]; h.copy_within(at..n, at + 1); h[at] = hand_info(&self.m.faces[self.s.ef[e as usize] as usize]); } Ok(()) }
    pub fn zdel(&mut self, z: u8, p: usize, e: E) { let a = ZA[z as usize].0 + ZP * p; let n = self.s.zn[p][z as usize] as usize; if let Some(i) = self.s.zs[a..a + n].iter().rposition(|x| *x == e) { self.s.zs.copy_within(a + i + 1..a + n, a + i); self.s.zn[p][z as usize] -= 1; if z == zn::HAND { self.s.hi[p].copy_within(i + 1..n, i); } if z == zn::LIB { if i + self.s.kn[p] as usize >= n { self.s.kn[p] -= 1; } if i < self.s.kb[p] as usize { self.s.kb[p] -= 1; } } } }
    #[inline] pub fn zbase(&self, z: u8, p: usize) -> usize { ZA[z as usize].0 + ZP * p }
    pub fn new_ent(&mut self, face: Ix, own: usize) -> R<E> { for _ in 0..NE { let e = self.s.ne; self.s.ne = if e as usize == NE - 1 { 3 } else { e + 1 }; if self.s.zone[e as usize] == zn::NONE { let i = e as usize; self.s.etok[i / 64] &= !(1 << (i % 64)); self.s.ef[i] = face; self.s.own[i] = own as u8; self.s.zcc[i] = self.s.zcc[i].wrapping_add(1); self.s.slot[i] = NOS as u8; return Ok(e); } } Err(Stop::Full) }

    // ---- relations: remembered, imprinted, chosen and so on
    pub fn rel_add(&mut self, k: u8, h: Ref, v: Ref) -> R { let n = self.s.nrel as usize; if self.s.rels[..n].iter().any(|r| r.k == k && r.h == h && r.v == v) { return Ok(()); } let n = if n == NREL { self.gc(); if self.s.nrel as usize == NREL { return Err(Stop::Full); } self.s.nrel as usize } else { n }; self.s.rels[n] = Rel { k, h, v }; self.s.nrel += 1; self.touch(); Ok(()) }
    pub fn rel_set(&mut self, k: u8, h: Ref, v: Ref) -> R { self.rel_clear(k, h); self.rel_add(k, h, v) }
    pub fn rel_clear(&mut self, k: u8, h: Ref) { let mut n = 0; for i in 0..self.s.nrel as usize { let r = self.s.rels[i]; if !(r.h == h && (k == 0 || r.k == k)) { self.s.rels[n] = r; n += 1; } } if n != self.s.nrel as usize { self.s.nrel = n as u8; self.touch(); } }
    pub fn rel_get(&self, k: u8, h: Ref) -> Option<Ref> { self.s.rels[..self.s.nrel as usize].iter().rev().find(|r| r.k == k && r.h == h).map(|r| r.v) }
    pub fn rel_num(&self, k: u8, h: Ref) -> i32 { self.rel_get(k, h).map_or(0, |v| v.u() as i16 as i32) }
    pub fn rel_all(&self, k: u8, h: Ref, out: &mut List) { for r in &self.s.rels[..self.s.nrel as usize] { if r.k == k && r.h == h { out.push(r.v); } } }

    /// Drop what belongs to objects that no longer exist and that nothing on the stack or in a delayed effect refers to.
    fn gc(&mut self) { let keep = |g: &Self, h: Ref| h.e < 3 || g.cur(h) || g.lki(h) != NOS || g.s.st.iter().any(|x| x.src == h || x.id == h) || g.s.fl[..g.s.nfl as usize].iter().any(|f| f.id == h || f.src == h); let mut n = 0; for i in 0..self.s.nrel as usize { let r = self.s.rels[i]; if keep(self, r.h) { self.s.rels[n] = r; n += 1; } } self.s.nrel = n as u8; let mut n = 0; for i in 0..self.s.nctr as usize { let r = self.s.ctrs[i]; if keep(self, r.r) { self.s.ctrs[n] = r; n += 1; } } self.s.nctr = n as u8; }
    /// Something changed that a static ability or a characteristic could depend on.
    #[inline] pub fn dirt(&mut self) { self.s.dirty = true; self.s.chk = true; self.s.quiet = 0; self.s.gen = self.s.gen.wrapping_add(1); }
    /// Something changed that can make an action legal, but no characteristic of a permanent by itself. Whatever can make a state-based action due sets `chk` itself.
    #[inline] pub fn touch(&mut self) { self.s.quiet = 0; self.s.gen = self.s.gen.wrapping_add(1); if self.s.dyns { self.s.dirty = true; } }
}
impl Match {
    #[inline] pub fn par(&self, s: Span) -> &[Param] { &self.params[s.at as usize..(s.at + s.n) as usize] }
    #[inline] pub fn get(&self, s: Span, k: K) -> Option<u16> { for p in self.par(s) { if p.k == k as u16 { return Some(p.v); } } None }
    #[inline] pub fn li(&self, i: Ix) -> &[u16] { let i = i as usize; &self.lists[i + 1..i + 1 + self.lists[i] as usize] } // a list with its length first
}
/// Counter kinds with a fixed number (compile.rs CTRS).
pub mod ck { pub const P1: u8 = 1; pub const M1: u8 = 2; pub const POISON: u8 = 3; pub const ENERGY: u8 = 4; pub const LOYALTY: u8 = 5; pub const LORE: u8 = 6; pub const STUN: u8 = 7; pub const SHIELD: u8 = 8; pub const DEFENSE: u8 = 9; }
