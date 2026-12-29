// Games between random mono-colored decks of cards that compile, with a random pilot: bench [matchups] [games each] [cpu]
// Reports cycles per turn and how games stopped. A panic is caught and reported with its matchup and seed.
use forge::{compile::B, ir::*, perf, state::*};
mod sample;
fn pilot(g: &mut G, a: &Ask) -> R<usize> {
    let n = a.opts.len(); Ok(match a.k {
        Qk::Act => if n > 1 && g.rnd(10) < 8 { 1 + g.rnd(n - 1) } else { 0 },
        Qk::Attack => if g.rnd(100) < 65 { 1 + g.rnd(n - 1) } else { 0 },
        Qk::Block => if g.rnd(2) == 0 { 0 } else { 1 + g.rnd(n - 1) },
        Qk::Yes => 1, _ => g.rnd(n),
    })
}
fn main() {
    let arg: Vec<usize> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect(); let (nm, ng, cpu) = (*arg.first().unwrap_or(&100), *arg.get(1).unwrap_or(&50), *arg.get(2).unwrap_or(&5));
    let cards = forge::script::load("data/cards.txt", &mut |_| {}); let types = std::fs::read_to_string("data/types.txt").unwrap(); let mut b = B::new(&types); b.load_tokens("data/tokens.txt");
    // cards that compile, by color: (index, colors)
    let mut ok: Vec<(usize, u8)> = vec![]; for (i, c) in cards.iter().enumerate() { b.clear(); let f = b.card(c); if b.errs.is_empty() { let x = b.faces[f as usize]; if x.types & ty::LAND == 0 && x.cmc >= 1 && x.cmc <= 6 && x.flags & ff::NOCOST == 0 { ok.push((i, x.color)); } } }
    // A frozen pool keeps speed numbers comparable while coverage grows: data/bench-pool.txt, one card path per line (made on the first run).
    let fz = "data/bench-pool.txt"; if let Ok(t) = std::fs::read_to_string(fz) { let keep: std::collections::HashSet<&str> = t.lines().collect(); ok.retain(|x| keep.contains(cards[x.0].path.as_str())); } else { std::fs::write(fz, ok.iter().map(|x| cards[x.0].path.clone() + "\n").collect::<String>()).unwrap(); }
    let basic: Vec<usize> = ["Plains", "Island", "Swamp", "Mountain", "Forest"].iter().map(|n| cards.iter().position(|c| c.faces[0].name == *n && c.faces.len() == 1).unwrap()).collect();
    println!("{} nonland cards compile", ok.len()); perf::pin(cpu); let pc = perf::Perf::new();
    let mut rng = 0x2545F4914F6CDD1Du64 ^ std::env::var("BSEED").map_or(0, |v| v.parse::<u64>().unwrap().wrapping_mul(0x9E3779B97F4A7C15)); let mut rnd = |n: usize| { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; (rng % n as u64) as usize };
    let mut l1 = [0u64; 2]; let (mut cyc, mut ins, mut bm, mut turns, mut prio, mut acts, mut games) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64); let mut ends = [0u32; 6]; let mut fp = 0u64; let mut first_err: Vec<String> = vec![]; let mut prof = [0u64; 16]; let mut calls = [0u64; 16];
    let smp = std::env::var("SAMPLE").is_ok(); if smp { sample::start(); }
    let only: Option<(usize, usize)> = std::env::var("GAME").ok().map(|v| { let (a, b) = v.split_once(':').unwrap(); (a.parse().unwrap(), b.parse().unwrap()) }); if only.is_some() { forge::state::BUGPANIC.store(true, std::sync::atomic::Ordering::Relaxed); }
    for mi in 0..nm {
        b.clear(); let mut decks: [Vec<Ix>; 2] = [vec![], vec![]];
        for p in 0..2 { let c = rnd(5); let pool: Vec<usize> = ok.iter().filter(|x| x.1 == 1 << c).map(|x| x.0).collect(); let land = b.card(&cards[basic[c]]); for _ in 0..24 { decks[p].push(land); }
            for _ in 0..12 { let k = pool[rnd(pool.len())]; let f = b.card(&cards[k]); for _ in 0..3 { decks[p].push(f); } } }
        let m = match b.build() { Ok(m) => m, Err(e) => { println!("matchup {mi}: {e}"); continue; } };
        for gi in 0..ng { if let Some((a, b)) = only { if a != mi || b != gi { continue; } }
            let seed = (mi * 1000 + gi) as u64 + 1; let a = pc.read();
            if only.is_some() { for (fi, f) in m.faces.iter().enumerate().take(b.faces.len()) { for j in f.abils.at..f.abils.at + f.abils.n { let a = &m.abils[j as usize]; if a.k == Ak::Trig && TRIGS.get((a.mode as usize).wrapping_sub(1)).map_or(false, |x| x.0 == "Discarded") { println!("face {fi} {} has a Discarded trigger: {}", b.names.v[f.name as usize - 1], b.texts.v[a.raw as usize - 1]); } } } let mut g = G::new(&m, pilot); let r = g.setup([&decks[0], &decks[1]], (mi * 1000 + gi) as u64 + 1, gi & 1).and_then(|_| g.game(60)); println!("game {mi}:{gi}: {r:?}"); continue; }
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let mut g = G::new(&m, pilot); let r = g.setup([&decks[0], &decks[1]], seed, gi & 1).and_then(|_| g.game(60)); for k in 0..16 { prof[k] += g.prof[k]; calls[k] += g.calls[k]; } (r, g.s.turn, g.s.prio, g.s.acts, g.s.over, g.s.rng) }));
            let z = pc.read(); cyc += z[0] - a[0]; ins += z[1] - a[1]; bm += z[2] - a[2]; l1[0] += z[3] - a[3]; l1[1] += z[4] - a[4]; games += 1;
            match r { Ok((r, t, p, ac, over, h)) => { turns += t as u64 - 1; prio += p as u64; acts += ac as u64; fp = fp.rotate_left(5) ^ h; ends[match r { Ok(()) => if over == 0 { 3 } else { over as usize - 1 }, Err(Stop::Full) => 4, Err(_) => 5 }] += 1; if let Err(e) = r { if e != Stop::Full && first_err.len() < 5 { first_err.push(format!("matchup {mi} game {gi}: {e:?}")); } } }
                Err(_) => { ends[5] += 1; if first_err.len() < 5 { first_err.push(format!("matchup {mi} game {gi}: panic")); } } }
        }
    }
    let t = turns.max(1) as f64; println!("{games} games, {turns} turns ({:.1} a game): {:.0} cycles, {:.0} instructions, {:.1} branch misses per turn; {:.1} priority points and {:.2} actions per turn", t / games as f64, cyc as f64 / t, ins as f64 / t, bm as f64 / t, prio as f64 / t, acts as f64 / t);
    println!("L1 data misses {:.1}, L1 instruction misses {:.1} per turn; counters open {:?}", l1[0] as f64 / t, l1[1] as f64 / t, pc.open());
    println!("ends: P0 won {} P1 won {} draw {} turn limit {} state full {} error {}; fingerprint {fp:x}", ends[0], ends[1], ends[2], ends[3], ends[4], ends[5]); for e in &first_err { println!("  {e}"); }
    if smp { sample::report(30); }
    if prof.iter().any(|x| *x > 0) { let tsc = cyc as f64 / prof.iter().sum::<u64>().max(1) as f64; let _ = tsc; for (k, n) in ["legal", "derive", "sba", "take", "resolve", "combat", "scan", "-", "d:slots", "d:tmp+fl", "d:other zones", "d:layers", "d:tail", "d:no effects"].iter().enumerate() { println!("  {n:8} {:7.0} time stamp counts per turn, {:5.1} calls per turn, {:5.0} per call", prof[k] as f64 / t, calls[k] as f64 / t, prof[k] as f64 / calls[k].max(1) as f64); } }
}
