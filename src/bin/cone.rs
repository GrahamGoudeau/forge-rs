// cone: the future light cone of a constructed position (see src/cone.rs for the levels).
// cone control N FIRST ATTACKER BLOCKER: N creatures a side, P0 active at the beginning of combat, to the end of the turn (HALT=7: until blocks).
// cone pair N FIRST1 BLOCKER1 FIRST2 BLOCKER2: are the two continuation structures, with question leaves, the same? (exact, one intern table)
use forge::{compile::B, cone::*, state::*};
use std::collections::HashSet;

fn control(cards: &[forge::script::Card], n: usize, first: &str, att: &str, blk: &str) -> Tree { control_with(cards, n, first, att, blk, None) }
/// With `show`: run only that answer list and print the state graph at its end.
fn control_with(cards: &[forge::script::Card], n: usize, first: &str, att: &str, blk: &str, show: Option<Vec<usize>>) -> Tree {
    let types = std::fs::read_to_string("data/types.txt").unwrap(); let mut b = B::new(&types); b.load_tokens("data/tokens.txt");
    let card = |nm: &str| cards.iter().position(|c| c.faces[0].name == nm).unwrap_or_else(|| panic!("no card {nm}"));
    let mut seen: std::collections::HashMap<String, forge::ir::Ix> = Default::default(); let mut f = |nm: &str| *seen.entry(nm.to_string()).or_insert_with(|| b.card(&cards[card(nm)])); let (fa, fx, fb) = (f(att), f(first), f(blk)); // each card compiled once: two faces of one card would be two different cards assert!(b.errs.is_empty(), "cards do not compile: {:?}", b.errs);
    let m = b.build().unwrap(); let mut g = G::new(&m, pilot); g.s = St::new(); g.s.turn = 3; g.s.ap = 0; g.s.life = [20, 20]; let it = It::default();
    for p in 0..2 { for k in 0..n { let f = if p == 1 { fb } else if k == 0 { fx } else { fa }; let e = g.new_ent(f, p).unwrap(); g.s.zone[e as usize] = forge::ir::zn::NONE; g.mv_at(g.now(e), forge::ir::zn::BF, 0, p, &it).unwrap(); } }
    g.s.sick = 0; g.derive(); let root = g.s; g.halt = std::env::var("HALT").ok().and_then(|v| v.parse().ok()).unwrap_or(0xff); let base = g.clone();
    // the question: damage to P1, damage to P0, creatures left on each side
    let q = |g: &G| -> Vec<i64> { let live = g.live(); let c = |p: usize| (g.s.ctl[p] & live).count_ones() as i64; vec![20 - g.s.life[1] as i64, 20 - g.s.life[0] as i64, c(0), c(1)] };
    if let Some(ans) = show { let r = run(&mut g, &base, &root, ph::BEGIN, &ans); let gr = graph(&g); println!("after {ans:?}: next question {r:?}\n glob {:?}", gr.glob); for i in 0..gr.feat.len() { println!(" {i} ent {} feat {:?} edges {:?}", gr.ent[i], gr.feat[i], gr.edges[i]); } return Tree::new(0); }
    let mut t = Tree::new(u64::MAX); let mut pre = vec![]; explore(&mut g, &base, &root, ph::BEGIN, &mut pre, &mut t, &q); t
}
fn main() {
    if std::env::var("STRICTTS").is_ok() { TS.store(true, std::sync::atomic::Ordering::Relaxed); }
    if std::env::var("BUGPANIC").is_ok() { BUGPANIC.store(true, std::sync::atomic::Ordering::Relaxed); }
    let arg: Vec<String> = std::env::args().skip(1).collect(); let a = |i: usize, d: &str| arg.get(i).cloned().unwrap_or(d.into());
    let cards = forge::script::load("data/cards.txt", &mut |_| {}); let n: usize = a(1, "3").parse().unwrap();
    match a(0, "control").as_str() {
        "control" => { let t0 = std::time::Instant::now(); let t = control(&cards, n, &a(2, "Eager Cadet"), &a(3, "Eager Cadet"), &a(4, "Eager Cadet")); println!("control n={n} first={:?} attackers={:?} blockers={:?}: {} runs in {:.2?}\n  {}", a(2, "Eager Cadet"), a(3, "Eager Cadet"), a(4, "Eager Cadet"), t.runs, t0.elapsed(), summary(&t, 0)); }
        "pair" => { let (x, y) = (control(&cards, n, &a(2, ""), "Eager Cadet", &a(3, "")), control(&cards, n, &a(4, ""), "Eager Cadet", &a(5, ""))); let mut iq = Intern::default(); let lk = |v: &Node| v.leaf.as_ref().unwrap().2.clone(); let (cx, cy) = (refine(&x, &mut iq, &lk, false), refine(&y, &mut iq, &lk, false));
            let (ox, oy) = (outcomes(&x), outcomes(&y)); println!("pair n={n} [{} vs {}] / [{} vs {}]: same structure {}; values {} {}; outcomes only in the first {:?}, only in the second {:?}", a(2, ""), a(3, ""), a(4, ""), a(5, ""), cx[0] == cy[0], val(&x, 0, 0), val(&y, 0, 0), ox.difference(&oy).collect::<HashSet<_>>(), oy.difference(&ox).collect::<HashSet<_>>()); }
        "show" => { let ans: Vec<usize> = arg[2..].iter().map(|x| x.parse().unwrap()).collect(); control_with(&cards, n, "Eager Cadet", "Eager Cadet", "Eager Cadet", Some(ans)); }
        m => panic!("unknown mode {m}"),
    }
}
