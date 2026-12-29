// How much of Magic the compiler understands, and what stops the rest: cover [N reasons] [card name to explain]
use std::collections::{BTreeSet, HashMap};
fn main() {
    let arg: Vec<String> = std::env::args().collect(); let top = arg.get(1).and_then(|x| x.parse().ok()).unwrap_or(40); let t = std::time::Instant::now();
    let cards = forge::script::load("data/cards.txt", &mut |_| {}); let types = std::fs::read_to_string("data/types.txt").unwrap(); let mut b = forge::compile::B::new(&types); b.load_tokens("data/tokens.txt");
    let want: std::collections::HashSet<String> = arg.get(2).filter(|n| n.starts_with('@')).map(|n| std::fs::read_to_string(&n[1..]).unwrap().lines().map(String::from).collect()).unwrap_or_default();
    let (mut ok, mut big) = (0, 0); let mut all: HashMap<String, usize> = HashMap::new(); let mut only: HashMap<String, usize> = HashMap::new();
    for c in &cards { b.clear(); b.card(c); let r: BTreeSet<String> = b.errs.drain(..).collect(); if arg.get(2).map_or(false, |n| c.faces[0].name == *n || n.starts_with('@') && want.contains(&c.faces[0].name)) { println!("{}\t{}", c.faces[0].name, r.iter().cloned().collect::<Vec<_>>().join("\t")); } big = big.max(b.params.len()); if r.is_empty() { ok += 1; } else if r.len() == 1 { *only.entry(r.iter().next().unwrap().clone()).or_default() += 1; } for x in r { *all.entry(x).or_default() += 1; } }
    println!("{ok} of {} cards compile ({:.1}%), {} different reasons, most options on one card {big}, {:?}", cards.len(), 100. * ok as f64 / cards.len() as f64, all.len(), t.elapsed());
    let mut kinds: HashMap<&str, (usize, usize)> = HashMap::new(); for (k, n) in &all { let e = kinds.entry(k.split(' ').next().unwrap()).or_default(); e.0 += 1; e.1 += n; } let mut k: Vec<_> = kinds.into_iter().collect(); k.sort_by_key(|x| std::cmp::Reverse(x.1 .1)); println!("by kind (different, cards): {k:?}");
    let mut v: Vec<_> = all.into_iter().collect(); v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0))); for (k, n) in v.iter().take(top) { println!("{n:6} {:6}  {k}", only.get(k).unwrap_or(&0)); }
}
