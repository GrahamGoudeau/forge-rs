// prep [DECK DIRS]: pick the decks (default ../oracle/decks, tournament lists) that compile completely and play cleanly, and write what the browser build embeds:
// gen/cards.txt (their card scripts), gen/decks.txt (one deck a line: name, then count=card path) and site/decks.json (names, colors, card lists).
use forge::{compile::B, ir::*, state::*};
fn pilot(g: &mut G, a: &Ask) -> R<usize> { forge_web::pilot(g, a) }
fn main() {
    let text = std::fs::read_to_string("../data/cards.txt").unwrap(); let cards = forge::script::parse_all(&text, &mut |_| {});
    let parts: Vec<&str> = text[3..].split("\n@@ ").collect();
    let types = std::fs::read_to_string("../data/types.txt").unwrap(); let mut b = B::new(&types); b.load_tokens("../data/tokens.txt");
    let by_name = |n: &str| cards.iter().position(|c| c.faces.first().map_or(false, |f| f.name == n));
    let mut dirs: Vec<String> = std::env::args().skip(1).collect(); if dirs.is_empty() { dirs.push("../oracle/decks".into()); }
    let mut files: Vec<_> = dirs.iter().flat_map(|d| std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path())).collect(); files.sort();
    let (mut seen, mut out, mut used) = (std::collections::HashSet::new(), vec![], std::collections::BTreeSet::new());
    'deck: for f in files {
        let mut list = vec![]; let mut main = false; let mut title = String::new();
        for l in std::fs::read_to_string(&f).unwrap().lines() { if let Some(t) = l.strip_prefix("Name=") { title = t.into(); } if l.starts_with('[') { main = l == "[Main]"; continue; } if !main || l.trim().is_empty() { continue; }
            let (n, name) = l.split_once(' ').unwrap(); let name = name.split('|').next().unwrap().split(" // ").next().unwrap().trim();
            let Some(i) = by_name(name) else { if std::env::var("WHY").is_ok() { println!("{}: no card {name}", f.display()); } continue 'deck }; list.push((n.parse::<usize>().unwrap(), i)); }
        b.clear(); let mut deck: Vec<Ix> = vec![]; let mut fis = vec![]; for &(n, i) in &list { let fi = b.card(&cards[i]); if !b.errs.is_empty() { if std::env::var("WHY").is_ok() { println!("{}: {} does not compile", f.display(), cards[i].faces[0].name); } continue 'deck; } fis.push(fi); for _ in 0..n { deck.push(fi); } }
        if deck.len() < 60 { continue; }
        let Ok(m) = b.build() else { continue };
        // fifty games against itself: no error, no engine panic, no full state
        let mut ok = 0; for gi in 0..50u64 { let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let mut g = G::new(&m, pilot); g.setup([&deck, &deck], gi + 1, (gi & 1) as usize).and_then(|_| g.game(60)) })); if matches!(r, Ok(Ok(()))) { ok += 1; } }
        if ok < 50 { if std::env::var("WHY").is_ok() { println!("{}: {ok} of 50 games clean", f.display()); } continue; }
        // colors of the nonland cards, and the signature card: most copies, then highest mana value
        let mut col = 0u8; let mut sig = (0, 0, 0usize); for (&(n, i), &fi) in list.iter().zip(&fis) { let x = &m.faces[fi as usize]; if x.types & ty::LAND == 0 { col |= x.color; if (n, x.cmc as usize) > (sig.0, sig.1) { sig = (n, x.cmc as usize, i); } } }
        let key = (col, sig.2); if !seen.insert(key) { continue; }
        let cs: String = (0..5).filter(|k| col >> k & 1 != 0).map(|k| ['W', 'U', 'B', 'R', 'G'][k]).collect();
        let guild = match cs.as_str() { "W" => "Mono-White", "U" => "Mono-Blue", "B" => "Mono-Black", "R" => "Mono-Red", "G" => "Mono-Green", "WU" => "Azorius", "UB" => "Dimir", "BR" => "Rakdos", "RG" => "Gruul", "WG" => "Selesnya", "WB" => "Orzhov", "UR" => "Izzet", "BG" => "Golgari", "WR" => "Boros", "UG" => "Simic", "WUB" => "Esper", "UBR" => "Grixis", "BRG" => "Jund", "WRG" => "Naya", "WUG" => "Bant", "WBG" => "Abzan", "WUR" => "Jeskai", "UBG" => "Sultai", "WBR" => "Mardu", "URG" => "Temur", "" => "Colorless", _ => "Four-Color" };
        for &(_, i) in &list { used.insert(i); }
        // tournament lists are named by colors and signature card; the classic decks in web/decks keep their own names
        let classic = !title.starts_with("meta-"); let name = if classic { title.clone() } else { format!("{guild} {}", cards[sig.2].faces[0].name) };
        out.push((name, cs, list, classic));
    }
    std::fs::create_dir_all("gen").unwrap();
    std::fs::write("gen/cards.txt", format!("@@ {}", used.iter().map(|&i| parts[i]).collect::<Vec<_>>().join("\n@@ "))).unwrap();
    std::fs::write("gen/decks.txt", out.iter().map(|(n, _, l, _)| format!("{n}\t{}\n", l.iter().map(|(c, i)| format!("{c}={}", cards[*i].path)).collect::<Vec<_>>().join("\t"))).collect::<String>()).unwrap();
    let js: Vec<String> = out.iter().map(|(n, c, l, k)| format!("{{\"name\":{:?},\"colors\":{:?},\"kind\":{:?},\"cards\":[{}]}}", n, c, if *k { "classic" } else { "tournament" }, l.iter().map(|(k, i)| format!("[{k},{:?}]", cards[*i].faces[0].name)).collect::<Vec<_>>().join(","))).collect();
    std::fs::write("site/decks.json", format!("[{}]\n", js.join(",\n"))).unwrap();
    println!("{} decks, {} distinct cards", out.len(), used.len()); for (n, c, _, _) in &out { println!("  {n} ({c})"); }
}
