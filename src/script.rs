// Reads Forge card scripts into plain text parts. Harness side: allocation is fine here.
use std::collections::HashMap;
#[derive(Clone, Default, Debug)] pub struct Face { pub name: String, pub cost: String, pub types: String, pub pt: String, pub loyalty: String, pub defense: String, pub colors: String, pub kws: Vec<String>, pub abils: Vec<(char, String)>, pub svars: HashMap<String, String> }
#[derive(Clone, Default, Debug)] pub struct Card { pub path: String, pub alt: String, pub faces: Vec<Face> }
/// Lines that never change play.
const IGNORE: &[&str] = &["Oracle", "Text", "DeckHints", "DeckNeeds", "DeckHas", "AI", "Variant", "SetInfo", "Lights", "FlavorName", "Draft", "MeldPair", "HandLifeModifier", "PartnerWith", "Specialize", "NonBasicLandSwap"];
/// "K$ v | K2$ v2" into pairs. A part without "$" keeps its whole text as the key.
pub fn params(s: &str) -> Vec<(&str, &str)> { s.split('|').map(str::trim).filter(|p| !p.is_empty()).map(|p| match p.find('$') { Some(i) => (p[..i].trim(), p[i + 1..].trim()), None => (p, "") }).collect() }
pub fn parse(path: &str, text: &str, odd: &mut dyn FnMut(&str)) -> Card {
    let mut c = Card { path: path.into(), alt: String::new(), faces: vec![Face::default()] };
    for l in text.lines() {
        let l = l.trim(); if l.is_empty() || l.starts_with('#') { continue; } if l == "ALTERNATE" || l.starts_with("SPECIALIZE") { c.faces.push(Face::default()); continue; }
        let Some(i) = l.find(':') else { odd(l); continue }; let (k, v) = (&l[..i], l[i + 1..].trim()); let f = c.faces.last_mut().unwrap();
        match k {
            "Name" => f.name = v.into(), "ManaCost" => f.cost = v.into(), "Types" => f.types = v.into(), "PT" => f.pt = v.into(), "Loyalty" => f.loyalty = v.into(), "Defense" => f.defense = v.into(), "Colors" => f.colors = v.into(), "K" => f.kws.push(v.into()),
            "A" | "T" | "S" | "R" => f.abils.push((k.chars().next().unwrap(), v.into())), "AlternateMode" => c.alt = v.into(),
            "SVar" => match v.find(':') { Some(j) => { f.svars.insert(v[..j].trim().into(), v[j + 1..].trim().into()); } None => odd(l) },
            k if IGNORE.contains(&k) => {} _ => odd(k),
        }
    }
    c
}
/// Every card in data/cards.txt.
pub fn load(file: &str, odd: &mut dyn FnMut(&str)) -> Vec<Card> { parse_all(&std::fs::read_to_string(file).expect("run tools/cards.sh first"), odd) }
/// Every card in a cards.txt text.
pub fn parse_all(s: &str, odd: &mut dyn FnMut(&str)) -> Vec<Card> { let mut v = vec![]; for part in s[3..].split("\n@@ ") { let (p, t) = part.split_once('\n').unwrap(); v.push(parse(p, t, odd)); } v }
