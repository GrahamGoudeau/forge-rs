// forge-rs in the browser. The tournament decks from prep are embedded; JavaScript picks a matchup, plays games in batches and reads
// the totals, or plays one game with a trace of every decision point for the table view. Single threaded: each Web Worker has its own instance.
use forge::{compile::B, ir::*, script::Card, state::*};

static CARDS: &str = include_str!("../gen/cards.txt");
static DECKS: &str = include_str!("../gen/decks.txt");
static TYPES: &str = include_str!("../../data/types.txt");
static TOKENS: &str = include_str!("../../data/tokens.txt");

/// Both players: random legal moves, the same policy as the native benchmark.
pub fn pilot(g: &mut G, a: &Ask) -> R<usize> {
    let n = a.opts.len(); Ok(match a.k {
        Qk::Act => if n > 1 && g.rnd(10) < 8 { 1 + g.rnd(n - 1) } else { 0 },
        Qk::Attack => if g.rnd(100) < 65 { 1 + g.rnd(n - 1) } else { 0 },
        Qk::Block => if g.rnd(2) == 0 { 0 } else { 1 + g.rnd(n - 1) },
        Qk::Yes => 1, _ => g.rnd(n),
    })
}

struct W { cards: Vec<Card>, decks: Vec<Vec<(usize, usize)>>, b: B, m: Option<Box<Match>>, play: [Vec<Ix>; 2], cur: (u32, u32), stats: [u32; 48], out: String, last: String }
static mut WS: Option<W> = None;
#[allow(static_mut_refs)] fn ws() -> &'static mut W { unsafe { WS.as_mut().unwrap() } }

/// Parse the embedded cards and decks. Returns the number of decks.
#[no_mangle] pub extern "C" fn init() -> u32 {
    let cards = forge::script::parse_all(CARDS, &mut |_| {});
    let decks: Vec<Vec<(usize, usize)>> = DECKS.lines().map(|l| l.split('\t').skip(1).map(|x| { let (n, p) = x.split_once('=').unwrap(); (n.parse().unwrap(), cards.iter().position(|c| c.path == p).unwrap()) }).collect()).collect();
    let mut b = B::new(TYPES); b.tokens_from(TOKENS); let n = decks.len() as u32;
    unsafe { WS = Some(W { cards, decks, b, m: None, play: [vec![], vec![]], cur: (u32::MAX, u32::MAX), stats: [0; 48], out: String::new(), last: String::new() }); } n
}

fn matchup(a: u32, b: u32) -> bool {
    let w = ws(); if w.cur == (a, b) && w.m.is_some() { return true; }
    w.b.clear(); let mut play: [Vec<Ix>; 2] = [vec![], vec![]];
    for (p, d) in [a, b].iter().enumerate() { for &(n, i) in &w.decks[*d as usize] { let f = w.b.card(&w.cards[i]); for _ in 0..n { play[p].push(f); } } }
    match w.b.build() { Ok(m) => { w.m = Some(m); w.play = play; w.cur = (a, b); true } Err(_) => false }
}

/// Play `n` games of deck `a` against deck `b`, seeds from `seed`, the first player alternating. Returns a pointer to 48 u32:
/// games, P0 wins, P1 wins, draws, turn limits, full states, errors, turns, then a histogram of game length by turn (1 to 40, last bucket 40+).
#[no_mangle] pub extern "C" fn run(a: u32, b: u32, n: u32, seed: u32) -> *const u32 {
    let w = ws(); w.stats = [0; 48]; if !matchup(a, b) { return w.stats.as_ptr(); }
    let m: &'static Match = unsafe { &*(&**w.m.as_ref().unwrap() as *const Match) }; // lives until the next matchup
    for k in 0..n { let s = seed.wrapping_mul(2654435761).wrapping_add(k) as u64 + 1; let mut g = G::new(m, pilot);
        let r = g.setup([&w.play[0], &w.play[1]], s, (k & 1) as usize).and_then(|_| g.game(60));
        let st = &mut w.stats; st[0] += 1; let t = g.s.turn as u32; st[7] += t; st[8 + (t.max(1) as usize - 1).min(39)] += 1;
        st[match r { Ok(()) => match g.s.over { 1 => 1, 2 => 2, 3 => 3, _ => 4 }, Err(Stop::Full) => 5, Err(_) => 6 }] += 1; }
    w.stats.as_ptr()
}

fn frame(g: &G) -> String {
    let s = &g.s; let nm = |f: Ix| { let n = g.m.faces[f as usize].name as usize; ws().b.names.v.get(n.wrapping_sub(1)).cloned().unwrap_or_default() };
    let card = |e: E| format!("[{},{:?}]", e, nm(s.ef[e as usize]));
    let zone = |z: u8, p: usize| g.list(z, p).iter().map(|&e| card(e)).collect::<Vec<_>>().join(",");
    let live = g.live(); let mut bf = [vec![], vec![]];
    for i in bits(live) { let p = if s.ctl[0] >> i & 1 != 0 { 0 } else { 1 }; let bit = |m: u64, v: u32| if m >> i & 1 != 0 { v } else { 0 };
        let fl = bit(s.tap, 1) | bit(s.atk, 2) | bit(s.blk, 4) | bit(s.sick, 8) | bit(s.ty[0], 16) | if s.types[i] & ty::LAND != 0 { 32 } else { 0 };
        bf[p].push(format!("[{},{:?},{},{},{}]", s.ent[i], nm(s.face[i]), fl, s.pw[i], s.tf[i])); }
    let stack: Vec<String> = (0..s.nst as usize).map(|k| format!("{:?}", nm(s.st[k].face))).collect();
    format!("{{\"t\":{},\"a\":{},\"ph\":{},\"l\":[{},{}],\"lb\":[{},{}],\"h\":[[{}],[{}]],\"g\":[[{}],[{}]],\"x\":[[{}],[{}]],\"b\":[[{}],[{}]],\"s\":[{}],\"o\":{}}}",
        s.turn, s.ap, s.ph, s.life[0], s.life[1], g.list(zn::LIB, 0).len(), g.list(zn::LIB, 1).len(), zone(zn::HAND, 0), zone(zn::HAND, 1), zone(zn::GY, 0), zone(zn::GY, 1), zone(zn::EXILE, 0), zone(zn::EXILE, 1),
        bf[0].join(","), bf[1].join(","), stack.join(","), s.over)
}
fn tracer(g: &mut G, a: &Ask) -> R<usize> { let f = frame(g); let w = ws(); if f != w.last { if !w.out.ends_with('[') { w.out.push(','); } w.out.push_str(&f); w.last = f; } pilot(g, a) }

/// Play one game of deck `a` against deck `b` and record a frame at every decision point where something changed.
/// Returns the length of the JSON array; `trace_ptr` gives its bytes.
#[no_mangle] pub extern "C" fn trace(a: u32, b: u32, seed: u32) -> u32 {
    if !matchup(a, b) { return 0; } let w = ws(); w.out = String::from("["); w.last.clear();
    let m: &'static Match = unsafe { &*(&**w.m.as_ref().unwrap() as *const Match) }; let play = w.play.clone(); let mut g = G::new(m, tracer); // m lives until the next matchup
    let _ = g.setup([&play[0], &play[1]], seed as u64 + 1, (seed & 1) as usize).and_then(|_| g.game(60));
    let f = frame(&g); let w = ws(); if !w.out.ends_with('[') { w.out.push(','); } w.out.push_str(&f); w.out.push(']'); w.out.len() as u32
}
#[no_mangle] pub extern "C" fn trace_ptr() -> *const u8 { ws().out.as_ptr() }
