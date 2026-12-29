// The future light cone of a position: enumerate every continuation the engine allows to a horizon, and count it at five levels of identity.
// 1 answer histories; 2 exact states (the whole state as a graph keyed by entity: slot positions, list order of unordered zones and
// absolute timestamps are storage, not state); 3 states up to object permutation (color refinement, then an explicit isomorphism on every
// key match); 4 classes after backward refinement of the tree (leaf key, then actor and the multiset or set of child classes, interned
// exactly); 5 outcomes of a stated question. Depth counts the engine's real questions: it does not ask where a player can only pass.
use crate::{ir::*, state::*};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

thread_local! { static SCRIPT: RefCell<(Vec<usize>, usize, Option<(Qk, usize, usize)>)> = RefCell::new((vec![], 0, None)); static QKEY: RefCell<u64> = RefCell::new(0); static QIT: RefCell<Option<It>> = RefCell::new(None); static QOPTS: RefCell<Vec<u16>> = RefCell::new(vec![]); }
/// The search's pilot: answers from the script, then stops at the first question past it and records it.
pub fn pilot(_g: &mut G, a: &Ask) -> R<usize> { SCRIPT.with(|s| { let mut s = s.borrow_mut(); if s.1 < s.0.len() { let x = s.0[s.1]; s.1 += 1; Ok(x) } else { s.2 = Some((a.k, a.who, a.opts.len())); let it = a.it; QIT.with(|q| *q.borrow_mut() = Some(*it)); QOPTS.with(|q| *q.borrow_mut() = a.opts.to_vec()); QKEY.with(|q| *q.borrow_mut() = h(&((a.k as u8, a.who, a.opts, it.op, it.ab, it.face, it.x, it.modes), (it.src.e, it.src.z, it.id.e, it.id.z, it.d, it.nt, it.t[..it.nt as usize].iter().map(|r| (r.e, r.z)).collect::<Vec<_>>(), it.kick, it.k as u8)))); Err(Stop::Ask) } }) }
/// Rule R1: object timestamps (`tss`) are read only by layers.rs, to order continuous static abilities of permanents. With no live permanent
/// that has one, timestamps cannot change any continuation and are left out of the state. true (STRICTTS): always keep them.
pub static TS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn ts_matter(g: &G) -> bool { TS.load(std::sync::atomic::Ordering::Relaxed) || g.s.nga > 0 || bits(g.live()).any(|i| g.m.faces[g.s.face[i] as usize].stats >> (Stat::Continuous_ as u8 & 63) & 1 != 0) }
pub fn h<T: Hash>(x: &T) -> u64 { let mut s = std::collections::hash_map::DefaultHasher::new(); x.hash(&mut s); s.finish() }

/// The whole state as a graph. Nodes: entities in a zone, stack items, temporary effects, relations, counters, effects without a card,
/// use counts. A node's `ent` is its entity (level 2 keys on it), or -1. An edge is (kind, target node), target -2 - p for player p, -1 none.
#[derive(Clone, Debug, Default)] pub struct Graph { pub glob: Vec<i64>, pub feat: Vec<Vec<i64>>, pub ent: Vec<i64>, pub edges: Vec<Vec<(i64, i64)>> }
pub fn graph(g: &G) -> Graph {
    let s = &g.s; let mut gr = Graph::default(); let mut node_of: HashMap<E, usize> = HashMap::new();
    // timestamps by rank: only their order matters
    let mut ts: Vec<u16> = bits(g.live()).map(|i| s.tss[i]).chain(s.tmp[..s.ntmp as usize].iter().map(|t| t.ts)).chain(s.fl[..s.nfl as usize].iter().map(|f| f.ts)).collect(); ts.sort(); ts.dedup(); let with_ts = ts_matter(g); let rank = |t: u16| if with_ts { ts.binary_search(&t).map_or(-1, |k| k as i64) } else { -1 };
    for e in 3..NE { let z = s.zone[e]; if z == zn::NONE { continue; } let e = e as E; let mut f = vec![z as i64, s.own[e as usize] as i64, s.ef[e as usize] as i64];
        if z == zn::BF { if let Some(i) = g.bf(g.now(e)) { f.extend([g.sctl(i) as i64, s.face[i] as i64, (s.tap >> i & 1) as i64, (s.sick >> i & 1) as i64, s.dmg[i] as i64, s.p1[i] as i64, s.pw[i] as i64, s.tf[i] as i64, s.kw[i] as i64, s.types[i] as i64, s.color[i] as i64, rank(s.tss[i]), s.xp[i] as i64, s.kk[i] as i64, (s.tin[i] == s.turn) as i64]);
            for m in [s.phased, s.fd, s.tok, s.first, s.left, s.warp, s.hst, s.dth, s.atk, s.blk, s.blkd] { f.push((m >> i & 1) as i64); } } }
        if z == zn::LIB { let l = g.list(zn::LIB, s.own[e as usize] as usize); f.push(l.iter().position(|x| *x == e).map_or(-1, |k| k as i64)); }
        if z == zn::STACK { f.push(-7); }
        f.push((s.etok[e as usize / 64] >> (e % 64) & 1) as i64); node_of.insert(e, gr.feat.len()); gr.feat.push(f); gr.ent.push(e as i64); gr.edges.push(vec![]); }
    let r2 = |r: Ref| -> (i64, i64) { if let Some(p) = r.player() { return (0, -2 - p as i64); } if r.e < 3 { return (0, -1); } match node_of.get(&r.e) { Some(n) => ((g.cur(r)) as i64, *n as i64), None => (2, -1) } };
    let mut aux = |gr: &mut Graph, f: Vec<i64>, refs: Vec<(i64, Ref)>| { let ed = refs.iter().map(|(k, r)| { let (c, t) = r2(*r); (k * 4 + c, t) }).collect(); gr.feat.push(f); gr.ent.push(-1); gr.edges.push(ed); };
    // relations of battlefield slots
    for i in bits(g.live()) { let Some(&n) = node_of.get(&s.ent[i]) else { continue }; let mut ed = vec![]; let (c, t) = r2(s.att[i]); if t != -1 { ed.push((4 + c, t)); } if s.atk >> i & 1 != 0 { let (c, t) = r2(s.dfn[i]); ed.push((8 + c, t)); } if s.blk >> i & 1 != 0 { let a = s.bof[i] as usize; let (c, t) = r2(g.sref(a)); ed.push((12 + c, t)); } gr.edges[n] = ed; }
    for k in 0..s.nst as usize { let x = &s.st[k]; let mut f = vec![100, k as i64]; it_feat(x, &mut f); let mut refs = vec![(1, x.src), (2, x.id)]; for (j, r) in x.ev.iter().enumerate() { refs.push((3 + j as i64, *r)); } for j in 0..x.nt as usize { refs.push((10 + (x.td[j] as i64) * 256 + x.dv[j] as i64, x.t[j])); } aux(&mut gr, f, refs); }
    for k in 0..s.npend as usize { let x = &s.st[NSTK - 1 - k]; let mut f = vec![101, k as i64]; it_feat(x, &mut f); let mut refs = vec![(1, x.src), (2, x.id)]; for (j, r) in x.ev.iter().enumerate() { refs.push((3 + j as i64, *r)); } aux(&mut gr, f, refs); }
    for t in &s.tmp[..s.ntmp as usize] { aux(&mut gr, vec![102, t.k as i64, t.dur as i64, t.a as i64, t.b as i64, rank(t.ts), t.who as i64, (t.turn == s.turn) as i64], vec![(1, t.r), (2, t.src)]); }
    for r in &s.rels[..s.nrel as usize] { aux(&mut gr, vec![103, r.k as i64, if r.v.e < 3 && r.v.player().is_none() { r.v.e as i64 * 1000 + r.v.z as i64 } else { -1 }], vec![(1, r.h), (2, r.v)]); }
    for c in &s.ctrs[..s.nctr as usize] { aux(&mut gr, vec![104, c.k as i64, c.n as i64], vec![(1, c.r)]); }
    for f in &s.fl[..s.nfl as usize] { aux(&mut gr, vec![105, f.abs[0] as i64, f.abs[1] as i64, f.abs[2] as i64, f.ctl as i64, f.dur as i64, f.x as i64, rank(f.ts), (f.turn == s.turn) as i64, f.ez as i64, f.fz as i64], vec![(1, f.id), (2, f.src)]); }
    for u in &s.used[..s.nused as usize] { aux(&mut gr, vec![106, u.1 as i64, u.2 as i64], vec![(1, u.0)]); }
    for k in 0..s.nga as usize { let (i, j) = s.ga[k]; aux(&mut gr, vec![107, j as i64], vec![(1, g.sref(i as usize))]); }
    for k in 0..s.ncast as usize { let (e, p) = s.castlog[k]; aux(&mut gr, vec![108, k as i64, p as i64], vec![(1, g.now(e))]); }
    for k in 0..s.nmv as usize { let (e, z) = s.mvlog[k]; aux(&mut gr, vec![109, k as i64, z as i64], vec![(1, g.now(e))]); }
    gr.glob = vec![s.turn as i64, s.ph as i64, s.ap as i64, s.pr as i64, s.passes as i64, s.over as i64, s.rng as i64, s.skipdmg as i64, s.again as i64];
    for p in 0..2 { gr.glob.extend([s.life[p] as i64, s.poison[p] as i64, s.energy[p] as i64, s.lands[p] as i64, s.drawn[p] as i64, s.sacd[p] as i64, s.cast[p] as i64, s.gained[p] as i64, s.lostl[p] as i64, s.xland[p] as i64, s.maxh[p] as i64, s.kn[p] as i64, s.kb[p] as i64]); gr.glob.extend(s.pool[p].iter().map(|x| *x as i64)); }
    gr
}
fn it_feat(x: &It, f: &mut Vec<i64>) { f.extend([x.op as i64, x.ab as i64, x.face as i64, x.x as i64, x.n as i64, x.modes as i64, x.ctl as i64, x.k as i64, x.flags as i64, x.nt as i64, x.d as i64, x.kick as i64, x.from as i64, x.spent as i64]); }

/// Level 2: nodes with entities keyed by entity, other nodes by their content; edges to entities by entity.
pub fn exact(gr: &Graph) -> u64 { let tgt = |t: i64| if t >= 0 { if gr.ent[t as usize] >= 0 { 1_000_000 + gr.ent[t as usize] } else { -100 - t } } else { t };
    // an auxiliary node has no entity: identify it by content (its edges by target entity); several identical ones count by multiplicity
    let mut v: Vec<(i64, &Vec<i64>, Vec<(i64, i64)>)> = (0..gr.feat.len()).map(|i| (gr.ent[i], &gr.feat[i], gr.edges[i].iter().map(|(k, t)| (*k, if *t >= 0 && gr.ent[*t as usize] < 0 { -100 } else { tgt(*t) })).collect())).collect(); v.sort(); h(&(&gr.glob, v)) }
/// Level 3 colors: features, then refined by out-edges and in-edges until the number of colors stops growing.
pub fn colors(gr: &Graph) -> Vec<u64> {
    let n = gr.feat.len(); let mut inn: Vec<Vec<(i64, usize)>> = vec![vec![]; n]; for i in 0..n { for (k, t) in &gr.edges[i] { if *t >= 0 { inn[*t as usize].push((*k, i)); } } }
    let mut c: Vec<u64> = gr.feat.iter().map(h).collect(); let mut nc = c.iter().collect::<HashSet<_>>().len();
    loop { let next: Vec<u64> = (0..n).map(|i| { let mut o: Vec<(i64, u64)> = gr.edges[i].iter().map(|(k, t)| (*k, if *t >= 0 { c[*t as usize] } else { *t as u64 })).collect(); let mut ii: Vec<(i64, u64)> = inn[i].iter().map(|(k, j)| (*k, c[*j])).collect(); o.sort(); ii.sort(); h(&(c[i], o, ii)) }).collect();
        let k = next.iter().collect::<HashSet<_>>().len(); c = next; if k == nc { return c; } nc = k; }
}
pub fn canon(gr: &Graph) -> u64 { let mut v = colors(gr); v.sort(); h(&(&gr.glob, v)) }
/// An explicit node permutation from a to b that keeps features, edges and globals (backtracking over nodes of equal color).
/// None: the search budget ran out (undecided).
pub fn iso(a: &Graph, b: &Graph) -> Option<bool> {
    if a.glob != b.glob || a.feat.len() != b.feat.len() { return Some(false); } let (ca, cb) = (colors(a), colors(b)); let mut sa = ca.clone(); let mut sb = cb.clone(); sa.sort(); sb.sort(); if sa != sb { return Some(false); }
    let n = a.feat.len(); let mut m = vec![usize::MAX; n]; let mut used = vec![false; n];
    // order nodes so that rare colors come first (fewer branches)
    let mut cnt: HashMap<u64, usize> = HashMap::new(); for c in &ca { *cnt.entry(*c).or_default() += 1; } let mut order: Vec<usize> = (0..n).collect(); order.sort_by_key(|i| (cnt[&ca[*i]], ca[*i]));
    fn fits(a: &Graph, b: &Graph, m: &[usize], i: usize, j: usize) -> bool { if a.feat[i] != b.feat[j] || a.edges[i].len() != b.edges[j].len() { return false; } let mut x: Vec<(i64, i64)> = a.edges[i].iter().map(|(k, t)| (*k, if *t >= 0 { if m[*t as usize] == usize::MAX { -1000 } else { m[*t as usize] as i64 } } else { *t })).collect(); let mut y: Vec<(i64, i64)> = b.edges[j].iter().map(|(k, t)| (*k, *t)).collect();
        // unmapped targets match any target of the same kind; mapped ones exactly
        // mapped (and player or none) targets first, exactly; then each unmapped target takes any remaining edge of its kind to a node
        x.sort(); y.sort(); let mut used = vec![false; y.len()]; let exact = x.iter().filter(|(_, t)| *t != -1000).all(|(k, t)| { let p = y.iter().enumerate().position(|(q, (k2, t2))| !used[q] && k2 == k && t2 == t); if let Some(q) = p { used[q] = true; true } else { false } });
        exact && x.iter().filter(|(_, t)| *t == -1000).all(|(k, _)| { let p = y.iter().enumerate().position(|(q, (k2, t2))| !used[q] && k2 == k && *t2 >= 0); if let Some(q) = p { used[q] = true; true } else { false } }) }
    fn go(a: &Graph, b: &Graph, ca: &[u64], cb: &[u64], order: &[usize], m: &mut Vec<usize>, used: &mut Vec<bool>, d: usize, budget: &mut u64) -> bool {
        if d == order.len() { return (0..m.len()).all(|i| fits(a, b, m, i, m[i])); } if *budget == 0 { return false; } *budget -= 1; let i = order[d];
        for j in 0..b.feat.len() { if used[j] || ca[i] != cb[j] || !fits(a, b, m, i, j) { continue; } m[i] = j; used[j] = true; if go(a, b, ca, cb, order, m, used, d + 1, budget) { return true; } m[i] = usize::MAX; used[j] = false; } false }
    let mut budget = 1_000_000u64; let r = go(a, b, &ca, &cb, &order, &mut m, &mut used, 0, &mut budget); if !r && budget == 0 { None } else { Some(r) }
}

pub struct Node { pub who: usize, pub kids: Vec<usize>, pub leaf: Option<(u64, u64, Vec<i64>)> /* exact, level 3, question outcome */, pub c3: u64 /* level-3 class of the state here */, pub size: usize /* nodes in its subtree */, pub parent: usize, pub ans: usize /* how it was reached */ }
pub struct Tree { pub keep: bool /* keep one graph per class in `graphs` (for showing pairs); costs memory */, pub order: Vec<usize>, pub hits: u64, pub graphs: HashMap<u64, Graph> /* one graph per level-3 class, for showing pairs */, pub nodes: Vec<Node>, pub histories: u64, pub runs: u64, pub l3rep: HashMap<u64, Vec<Graph>>, pub l3fail: u64, pub l3undecided: u64, pub truncated: bool, pub cap: u64, pub inner_l2: HashSet<u64>, pub inner_l3: HashSet<u64> }
impl Tree { pub fn new(cap: u64) -> Tree { Tree { keep: false, order: vec![], hits: 0, graphs: HashMap::new(), nodes: vec![], histories: 0, runs: 0, l3rep: HashMap::new(), l3fail: 0, l3undecided: 0, truncated: false, cap, inner_l2: HashSet::new(), inner_l3: HashSet::new() } } }

/// Run the engine from the root with this answer prefix: Some(question) if it asks one more, None if the horizon came first
/// (the end of the turn, the game's end, or the step `g.halt`).
/// Every run starts from a clean copy of the engine object (`base`), not only of the state: a run that stopped in the middle of an action
/// leaves working fields set (queued events, a payment in progress), and the next run would inherit them.
/// Turns a run plays: 1 ends at the end of the current turn (or at `g.halt`), 2 at the end of the next, and so on.
pub static TURNS: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
pub fn run<'m>(g: &mut G<'m>, base: &G<'m>, root: &St, from: u8, pre: &[usize]) -> Option<(Qk, usize, usize)> { g.clone_from(base); g.s = *root; g.from = from; g.npick = 0; SCRIPT.with(|s| { let mut s = s.borrow_mut(); s.0 = pre.to_vec(); s.1 = 0; s.2 = None; });
    let n = TURNS.load(std::sync::atomic::Ordering::Relaxed); for k in 0..n { if k > 0 { g.halt = 0xff; } match g.turn() { Ok(()) => {} Err(Stop::Over) => return None, Err(Stop::Ask) => return SCRIPT.with(|s| s.borrow().2), Err(e) => panic!("engine stopped: {e:?}") } } None }
/// The level-3 class: the key, and among graphs with that key the first isomorphic one; a key match without an isomorphism is a new class
/// (counted: refinement could not separate them, or the search budget ran out, which also keeps them apart).
fn note3(t: &mut Tree, gr: Graph) -> u64 { let c = canon(&gr); let reps = t.l3rep.entry(c).or_default(); for (k, r) in reps.iter().enumerate() { match iso(r, &gr) { Some(true) => return h(&(c, k)), Some(false) => t.l3fail += 1, None => t.l3undecided += 1 } } reps.push(gr); h(&(c, reps.len() - 1)) }
/// Depth-first over every answer. `q` is the question's outcome at a leaf. Stops branching (truncated) once the tree has `cap` nodes.
pub fn explore<'m>(g: &mut G<'m>, base: &G<'m>, root: &St, from: u8, pre: &mut Vec<usize>, t: &mut Tree, q: &dyn Fn(&G) -> Vec<i64>) -> usize {
    t.runs += 1; let ask = run(g, base, root, from, pre); let id = t.nodes.len();
    match ask { None => { t.histories += 1; let gr = graph(g); let x = exact(&gr); let c = note3(t, gr.clone()); if t.keep { t.graphs.entry(c).or_insert(gr); } t.nodes.push(Node { who: 9, kids: vec![], leaf: Some((x, c, q(g))), c3: c, size: 1, parent: usize::MAX, ans: 0 }); id }
        Some((_k, who, n)) => { let gr = graph(g); t.inner_l2.insert(exact(&gr)); let c = note3(t, gr.clone()); if t.keep { t.graphs.entry(c).or_insert(gr); } t.nodes.push(Node { who, kids: vec![], leaf: None, c3: c, size: 1, parent: usize::MAX, ans: 0 }); if t.nodes.len() as u64 >= t.cap { t.truncated = true; return id; }
            for a in 0..n { pre.push(a); let k = explore(g, base, root, from, pre, t, q); pre.pop(); t.nodes[k].parent = id; t.nodes[k].ans = a; t.nodes[id].kids.push(k); t.nodes[id].size += t.nodes[k].size; if t.truncated { break; } } id } }
}
/// Exact interning of classes, shared between trees so that classes compare between positions.
#[derive(Default)] pub struct Intern { pub leaf: HashMap<Vec<i64>, u64>, pub inner: HashMap<(usize, Vec<u64>), u64> }
pub fn refine(t: &Tree, it: &mut Intern, leaf_key: &dyn Fn(&Node) -> Vec<i64>, multiset: bool) -> Vec<u64> { let mut c = vec![0u64; t.nodes.len()]; let ord: Vec<usize> = if t.order.is_empty() { (0..t.nodes.len()).rev().collect() } else { t.order.clone() }; for i in ord { let n = &t.nodes[i]; c[i] = match n.leaf { Some(_) => { let k = leaf_key(n); let l = (it.leaf.len() + it.inner.len()) as u64; *it.leaf.entry(k).or_insert(l) } None => { let mut k: Vec<u64> = n.kids.iter().map(|x| c[*x]).collect(); k.sort(); if !multiset { k.dedup(); } let l = (it.leaf.len() + it.inner.len()) as u64; *it.inner.entry((n.who, k)).or_insert(l) } }; } c }
/// Minimax of the question's first number: `max_for` maximizes it, the other player minimizes.
pub fn val(t: &Tree, i: usize, max_for: usize) -> i64 { let n = &t.nodes[i]; match &n.leaf { Some(l) => l.2[0], None => { let v = n.kids.iter().map(|k| val(t, *k, max_for)); if n.who == max_for { v.max().unwrap() } else { v.min().unwrap() } } } }
pub fn outcomes(t: &Tree) -> HashSet<Vec<i64>> { t.nodes.iter().filter_map(|x| x.leaf.as_ref().map(|l| l.2.clone())).collect() }
/// One line of counts for a tree.
pub fn summary(t: &Tree, max_for: usize) -> String {
    let leaves: Vec<&Node> = t.nodes.iter().filter(|x| x.leaf.is_some()).collect(); let ninner = t.nodes.len() - leaves.len();
    let l2: HashSet<u64> = leaves.iter().map(|x| x.leaf.as_ref().unwrap().0).collect(); let l3: HashSet<u64> = leaves.iter().map(|x| x.leaf.as_ref().unwrap().1).collect();
    let mut i3 = Intern::default(); let c4 = refine(t, &mut i3, &|x: &Node| vec![x.leaf.as_ref().unwrap().1 as i64], true); let c4s = refine(t, &mut i3, &|x: &Node| vec![x.leaf.as_ref().unwrap().1 as i64], false);
    let mut iq = Intern::default(); let c4q = refine(t, &mut iq, &|x: &Node| x.leaf.as_ref().unwrap().2.clone(), false);
    let inner = |c: &Vec<u64>| t.nodes.iter().enumerate().filter(|(_, x)| x.leaf.is_none()).map(|(i, _)| c[i]).collect::<HashSet<u64>>().len();
    let v = if t.truncated { "truncated".to_string() } else { val(t, 0, max_for).to_string() };
    format!("histories {} | exact leaves {} inner {} | up to permutation leaves {} (key matches that were not isomorphic {}, undecided {}) | refined inner {}: multiset {} set {} question {} | outcomes {} | value {v}{}", t.histories, l2.len(), t.inner_l2.len(), l3.len(), t.l3fail, t.l3undecided, ninner, inner(&c4), inner(&c4s), inner(&c4q), outcomes(t).len(), if t.truncated { " TRUNCATED" } else { "" })
}

/// Pairs of decision points that are different states (not isomorphic) but have the same future: the same refined class with level-3 leaves
/// (set semantics, so the same reachable end states and the same options at every later choice). Returns (number of such classes, the pair
/// with the smallest larger subtree that still has a choice, as node ids).
pub fn pairs(t: &Tree) -> (usize, Option<(usize, usize)>) {
    let mut it = Intern::default(); let c = refine(t, &mut it, &|x: &Node| vec![x.leaf.as_ref().unwrap().1 as i64], false);
    let mut by: HashMap<u64, Vec<usize>> = HashMap::new(); for (i, n) in t.nodes.iter().enumerate() { if n.leaf.is_none() && n.kids.len() > 1 { by.entry(c[i]).or_default().push(i); } }
    let mut count = 0; let mut best: Option<(usize, usize, usize)> = None;
    for v in by.values() { let mut seen: HashMap<u64, usize> = HashMap::new(); for &i in v { seen.entry(t.nodes[i].c3).or_insert(i); } if seen.len() < 2 { continue; } count += 1;
        let mut w: Vec<usize> = seen.values().copied().collect(); w.sort_by_key(|i| t.nodes[*i].size); let (a, b) = (w[0], w[1]); let s = t.nodes[b].size; if best.map_or(true, |x| s < x.2) { best = Some((a, b, s)); } }
    (count, best.map(|x| (x.0, x.1)))
}
/// The features in which two states differ, node by node in entity order (a human-readable difference).
pub fn diff(a: &Graph, b: &Graph) -> Vec<String> {
    let mut out = vec![]; if a.glob != b.glob { out.push(format!("glob {:?} vs {:?}", a.glob, b.glob)); }
    let key = |g: &Graph, i: usize| if g.ent[i] >= 0 { format!("entity {}", g.ent[i]) } else { format!("aux {:?}", &g.feat[i][..2.min(g.feat[i].len())]) };
    let ma: HashMap<String, usize> = (0..a.feat.len()).map(|i| (key(a, i), i)).collect(); let mb: HashMap<String, usize> = (0..b.feat.len()).map(|i| (key(b, i), i)).collect();
    let mut keys: Vec<&String> = ma.keys().chain(mb.keys()).collect(); keys.sort(); keys.dedup();
    for k in keys { match (ma.get(k), mb.get(k)) { (Some(&i), Some(&j)) => { if a.feat[i] != b.feat[j] || a.edges[i].len() != b.edges[j].len() { out.push(format!("{k}: {:?} {:?} vs {:?} {:?}", a.feat[i], a.edges[i], b.feat[j], b.edges[j])); } } (Some(&i), None) => out.push(format!("{k} only in the first: {:?}", a.feat[i])), (None, Some(&j)) => out.push(format!("{k} only in the second: {:?}", b.feat[j])), _ => {} } }
    out
}

/// The search with an exact transposition table: a decision point is the exact state (level 2) plus the whole question being asked (kind,
/// player, the options, and the ability being built); a point seen before is linked, not explored again. `t.order` lists nodes children first.
/// The key also holds the questions and answers given since the state last changed (`pend`): the engine keeps choices in progress (the
/// first cards of a discard of two) in local variables that neither the state nor the question shows.
pub fn explore_tt<'m>(g: &mut G<'m>, base: &G<'m>, root: &St, from: u8, pre: &mut Vec<usize>, t: &mut Tree, q: &dyn Fn(&G) -> Vec<i64>, memo: &mut HashMap<u64, usize>) -> usize { explore_tt1(g, base, root, from, pre, t, q, memo, &[], 0) }
fn explore_tt1<'m>(g: &mut G<'m>, base: &G<'m>, root: &St, from: u8, pre: &mut Vec<usize>, t: &mut Tree, q: &dyn Fn(&G) -> Vec<i64>, memo: &mut HashMap<u64, usize>, pend: &[(u64, usize)], px: u64) -> usize {
    t.runs += 1; let ask = run(g, base, root, from, pre);
    let gr = graph(g); let x = exact(&gr); let pend: &[(u64, usize)] = if x == px { pend } else { &[] }; let qk = QKEY.with(|q| *q.borrow()); let key = match ask { None => h(&(x, 0u64, pend)), Some(_) => h(&(x, qk, pend)) };
    if let Some(&id) = memo.get(&key) { t.hits += 1; return id; }
    let id = t.nodes.len(); memo.insert(key, id);
    match ask { None => { let c = note3(t, gr.clone()); if t.keep { t.graphs.entry(c).or_insert(gr); } t.nodes.push(Node { who: 9, kids: vec![], leaf: Some((x, c, q(g))), c3: c, size: 1, parent: usize::MAX, ans: 0 }); t.order.push(id); id }
        Some((_k, who, n)) => { t.inner_l2.insert(x); let c = note3(t, gr.clone()); if t.keep { t.graphs.entry(c).or_insert(gr); } t.nodes.push(Node { who, kids: vec![], leaf: None, c3: c, size: 1, parent: usize::MAX, ans: 0 }); if t.nodes.len() as u64 >= t.cap { t.truncated = true; t.order.push(id); return id; }
            for a in 0..n { let mut pc = pend.to_vec(); pc.push((qk, a)); pre.push(a); let k = explore_tt1(g, base, root, from, pre, t, q, memo, &pc, x); pre.pop(); t.nodes[id].kids.push(k); if t.truncated { break; } } t.order.push(id); id } }
}
/// Histories (paths to leaves) of a DAG, by dynamic programming over the children-first order.
pub fn paths(t: &Tree) -> u128 { let mut p = vec![0u128; t.nodes.len()]; for &i in &t.order { let n = &t.nodes[i]; p[i] = if n.leaf.is_some() { 1 } else { n.kids.iter().map(|k| p[*k]).sum() }; } t.order.last().map_or(0, |r| p[*r]) }
/// Minimax over a DAG, memoized; and every optimal answer at the root.
pub fn val_dag(t: &Tree, max_for: usize) -> (i64, Vec<usize>) { let mut v = vec![0i64; t.nodes.len()]; for &i in &t.order { let n = &t.nodes[i]; v[i] = match &n.leaf { Some(l) => l.2[0], None => { let it = n.kids.iter().map(|k| v[*k]); if n.who == max_for { it.max().unwrap() } else { it.min().unwrap() } } }; }
    let r = 0; let best: Vec<usize> = if t.nodes[r].leaf.is_some() { vec![] } else { t.nodes[r].kids.iter().enumerate().filter(|(_, k)| v[**k] == v[r]).map(|(a, _)| a).collect() }; (v[r], best) }
/// The same for a plain tree (no order list): every optimal answer at the root.
pub fn best_tree(t: &Tree, max_for: usize) -> Vec<usize> { let n = &t.nodes[0]; if n.leaf.is_some() { return vec![]; } let v0 = val(t, 0, max_for); n.kids.iter().enumerate().filter(|(_, k)| val(t, **k, max_for) == v0).map(|(a, _)| a).collect() }

/// Audit of the transposition key on a plain tree: answer lists that reach the same key but whose subtrees differ (number of leaves or set of
/// outcomes). Each is a counterexample: the key misses part of the engine's state.
pub fn tt_audit<'m>(g: &mut G<'m>, base: &G<'m>, root: &St, from: u8, cap: u64, q: &dyn Fn(&G) -> Vec<i64>) -> Vec<(Vec<usize>, Vec<usize>, u64, u64)> {
    let mut seen: HashMap<u64, (Vec<usize>, u64, Vec<Vec<i64>>)> = HashMap::new(); let mut bad = vec![]; let mut count = 0u64;
    fn go<'m>(g: &mut G<'m>, base: &G<'m>, root: &St, from: u8, pend: &[(u64, usize)], px: u64, pre: &mut Vec<usize>, q: &dyn Fn(&G) -> Vec<i64>, seen: &mut HashMap<u64, (Vec<usize>, u64, Vec<Vec<i64>>)>, bad: &mut Vec<(Vec<usize>, Vec<usize>, u64, u64)>, count: &mut u64, cap: u64) -> (u64, Vec<Vec<i64>>) {
        *count += 1; let ask = run(g, base, root, from, pre); let gr = graph(g); let x = exact(&gr); let pend: &[(u64, usize)] = if x == px { pend } else { &[] }; let qk = QKEY.with(|q| *q.borrow()); let key = match ask { None => h(&(x, 0u64, pend)), Some(_) => h(&(x, qk, pend)) };
        let (leaves, mut outs) = match ask { None => (1, vec![q(g)]), Some((_, _, n)) => { let mut l = 0; let mut o = vec![]; for a in 0..n { if *count >= cap { break; } pre.push(a); let mut pc = pend.to_vec(); pc.push((qk, a)); let (x, y) = go(g, base, root, from, &pc, x, pre, q, seen, bad, count, cap); pre.pop(); l += x; o.extend(y); } (l, o) } };
        outs.sort(); outs.dedup(); match seen.get(&key) { Some((p, l, o)) => { if (*l != leaves || *o != outs) && bad.len() < 5 { bad.push((p.clone(), pre.clone(), *l, leaves)); } } None => { seen.insert(key, (pre.clone(), leaves, outs.clone())); } } (leaves, outs) }
    let mut pre = vec![]; go(g, base, root, from, &[], 0, &mut pre, q, &mut seen, &mut bad, &mut count, cap); bad
}

/// The ladder of equivalence tests for decision points (inner nodes), weakest first; each implies the one before it.
/// R0 the same set of reachable outcomes; R1 the same minimax value; R2 the same actor, value and the same set of classes (by R3) of the
/// optimal answers; R3 the same actor and the same set of child classes (question leaves), recursively: the same control structure; R4 R3 with
/// multisets (the same number of answers into each class: what a uniform random pilot sees); R5 R4 with full end states (level 3) as leaves.
/// Returns (distinct states at decision points, then the number of classes at R0..R5).
pub fn ladder(t: &Tree, max_for: usize) -> (usize, [usize; 6]) {
    let ord: Vec<usize> = if t.order.is_empty() { (0..t.nodes.len()).rev().collect() } else { t.order.clone() };
    let n = t.nodes.len(); let mut v = vec![0i64; n]; let mut outs: Vec<std::collections::BTreeSet<Vec<i64>>> = vec![Default::default(); n];
    for &i in &ord { let x = &t.nodes[i]; match &x.leaf { Some(l) => { v[i] = l.2[0]; outs[i].insert(l.2.clone()); } None => { let it = x.kids.iter().map(|k| v[*k]); v[i] = if x.who == max_for { it.max().unwrap_or(0) } else { it.min().unwrap_or(0) }; let mut o = std::collections::BTreeSet::new(); for k in &x.kids { o.extend(outs[*k].iter().cloned()); } outs[i] = o; } } }
    let mut i3 = Intern::default(); let c3 = refine(t, &mut i3, &|x: &Node| x.leaf.as_ref().unwrap().2.clone(), false);
    let mut i4 = Intern::default(); let c4 = refine(t, &mut i4, &|x: &Node| x.leaf.as_ref().unwrap().2.clone(), true);
    let mut i5 = Intern::default(); let c5 = refine(t, &mut i5, &|x: &Node| vec![x.leaf.as_ref().unwrap().1 as i64], true);
    let inner: Vec<usize> = (0..n).filter(|i| t.nodes[*i].leaf.is_none() && !t.nodes[*i].kids.is_empty()).collect();
    let states: HashSet<u64> = inner.iter().map(|i| t.nodes[*i].c3).collect();
    let r0: HashSet<Vec<Vec<i64>>> = inner.iter().map(|i| outs[*i].iter().cloned().collect()).collect();
    let r1: HashSet<i64> = inner.iter().map(|i| v[*i]).collect();
    let r2: HashSet<(usize, i64, Vec<u64>)> = inner.iter().map(|&i| { let x = &t.nodes[i]; let mut b: Vec<u64> = x.kids.iter().filter(|k| v[**k] == v[i]).map(|k| c3[*k]).collect(); b.sort(); b.dedup(); (x.who, v[i], b) }).collect();
    let cnt = |c: &Vec<u64>| inner.iter().map(|i| c[*i]).collect::<HashSet<u64>>().len();
    (states.len(), [r0.len(), r1.len(), r2.len(), cnt(&c3), cnt(&c4), cnt(&c5)])
}

/// The answers that reach node i from the root.
pub fn path(t: &Tree, mut i: usize) -> Vec<usize> { let mut p = vec![]; while t.nodes[i].parent != usize::MAX { p.push(t.nodes[i].ans); i = t.nodes[i].parent; } p.reverse(); p }
/// Pairs of decision points with different states (level 3) in the same R3 class (same control structure, question leaves).
pub fn r3_pairs(t: &Tree, max_pairs: usize) -> Vec<(usize, usize)> {
    let mut it = Intern::default(); let c = refine(t, &mut it, &|x: &Node| x.leaf.as_ref().unwrap().2.clone(), false);
    let mut by: HashMap<u64, Vec<usize>> = HashMap::new(); for (i, n) in t.nodes.iter().enumerate() { if n.leaf.is_none() && n.kids.len() > 1 { by.entry(c[i]).or_default().push(i); } }
    let mut out = vec![]; let mut keys: Vec<&u64> = by.keys().collect(); keys.sort();
    for k in keys { let v = &by[k]; let mut seen: HashMap<u64, usize> = HashMap::new(); for &i in v { seen.entry(t.nodes[i].c3).or_insert(i); } let mut w: Vec<usize> = seen.values().copied().collect(); w.sort(); if w.len() >= 2 { out.push((w[0], w[1])); if out.len() >= max_pairs { break; } } }
    out
}

/// A dump of one root's decision graph for the Python lab (program 2): every distinct decision point (transposition table key) with who
/// acts, the number of options, the next node for each option, named features, and for leaves the question's outcome.
/// The item whose question the pilot was last asked (None before the first question).
pub fn asked_item() -> Option<It> { QIT.with(|q| *q.borrow()) }
pub struct Dump { pub nodes: Vec<(usize, Vec<usize>, Vec<(String, i64)>, Option<Vec<i64>>)>, pub truncated: bool }
pub fn dump<'m>(g: &mut G<'m>, base: &G<'m>, root: &St, from: u8, cap: usize, feat: &dyn Fn(&G, &[u16]) -> Vec<(String, i64)>, q: &dyn Fn(&G) -> Vec<i64>) -> Dump {
    let mut d = Dump { nodes: vec![], truncated: false }; let mut memo: HashMap<u64, usize> = HashMap::new();
    fn go<'m>(g: &mut G<'m>, base: &G<'m>, root: &St, from: u8, pre: &mut Vec<usize>, cap: usize, feat: &dyn Fn(&G, &[u16]) -> Vec<(String, i64)>, q: &dyn Fn(&G) -> Vec<i64>, d: &mut Dump, memo: &mut HashMap<u64, usize>, pend: &[(u64, usize)], picked: &[u16], px: u64) -> usize {
        let ask = run(g, base, root, from, pre); let x = exact(&graph(g)); let (pend, picked): (&[(u64, usize)], &[u16]) = if x == px { (pend, picked) } else { (&[], &[]) }; let qk = QKEY.with(|q| *q.borrow()); let opts = QOPTS.with(|q| q.borrow().clone());
        let key = match ask { None => h(&(x, 0u64, pend)), Some(_) => h(&(x, qk, pend)) };
        if let Some(&id) = memo.get(&key) { return id; }
        let id = d.nodes.len(); memo.insert(key, id);
        match ask { None => { d.nodes.push((9, vec![], feat(g, &[]), Some(q(g)))); id }
            Some((k, who, n)) => { let mut f = feat(g, picked); f.extend([("ask_kind".to_string(), k as i64), ("ask_options".to_string(), n as i64), ("answers_this_question".to_string(), pend.len() as i64)]);
                d.nodes.push((who, vec![], f, None)); if d.nodes.len() >= cap { d.truncated = true; return id; }
                for a in 0..n { let mut pc = pend.to_vec(); pc.push((qk, a)); let mut pk = picked.to_vec(); pk.push(opts.get(a).copied().unwrap_or(u16::MAX)); pre.push(a); let k = go(g, base, root, from, pre, cap, feat, q, d, memo, &pc, &pk, x); pre.pop(); d.nodes[id].1.push(k); if d.truncated { break; } } id } }
    }
    let mut pre = vec![]; go(g, base, root, from, &mut pre, cap, feat, q, &mut d, &mut memo, &[], &[], 0); d
}
