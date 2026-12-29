// Generates the vocabularies from header comments in src, so an effect lives in one file and nothing shared is edited.
//   // @key NumCards amt                     option name and the type of its value (see compile.rs value())
//   // @common / @trigopt name type        the same, for options any ability / any trigger, static or replacement can have (core)
//   // @fx Draw draw: NumCards Defined       effect api, function in this file, options it understands
//   // @trig Attacks attacks: ValidCard      trigger mode
//   // @stat CantBlock -: ValidBlocker       static mode ("-" = read by the core, no function)
//   // @repl Moved moved: ValidCard          replacement event
//   // @test IsRemembered is_remembered arg  selector test; arg type: none, amt, def, sel, word, num
//   // @count Domain domain arg              Count$ function; same arg types
use std::{collections::*, fs, path::Path};
fn main() {
    println!("cargo:rerun-if-changed=src");
    let mut files = vec![];
    for d in ["src", "src/fx"] { for f in fs::read_dir(d).unwrap() { let p = f.unwrap().path(); if p.extension().map_or(false, |x| x == "rs") { files.push(p); } } }
    files.sort();
    let (mut keys, mut words) = (BTreeMap::<String, String>::new(), BTreeSet::<String>::new());
    let texts: Vec<String> = files.iter().map(|p| fs::read_to_string(p).unwrap()).collect(); let mut reg: BTreeMap<&str, Vec<(String, String, String)>> = BTreeMap::new();
    let mut mods = String::new(); let mut lists: BTreeMap<&str, Vec<(String, String)>> = BTreeMap::new();
    for (p, s) in files.iter().zip(&texts) { let stem = p.file_stem().unwrap().to_str().unwrap(); let fx = p.starts_with("src/fx");
        if fx { mods += &format!("#[path = \"{}\"] pub mod {};\n", fs::canonicalize(p).unwrap().display(), stem); }
        let path = |f: &str| if f == "-" { "-".to_string() } else if fx { format!("crate::fx::{stem}::{f}") } else { format!("crate::{stem}::{f}") };
        for l in s.lines() {
            if let Some(r) = l.trim().strip_prefix("// @") {
                let mut w = r.split_whitespace(); let kind = w.next().unwrap(); let name = w.next().unwrap().to_string();
                if kind == "key" || kind == "common" || kind == "trigopt" { let t = w.next().unwrap().to_string(); if let Some(o) = keys.insert(name.clone(), t.clone()) { if o != t { panic!("{}: key {name} is {o} elsewhere, {t} here", p.display()); } } if kind != "key" { lists.entry(kind).or_default().push((name, t)); } continue; }
                let f = path(w.next().unwrap_or("-").trim_end_matches(':')); let rest = w.collect::<Vec<_>>().join(" ");
                let k = match kind { "fx" => "Api", "trig" => "Trig", "stat" => "Stat", "repl" => "Repl", "test" => "Test", "count" => "Count", _ => panic!("{}: unknown header @{kind}", p.display()) };
                let v = reg.entry(k).or_default(); if v.iter().any(|x| x.0 == name) { panic!("{}: {k} {name} declared twice", p.display()); } v.push((name, f, rest));
            }
        }
        let mut r = &s[..]; while let Some(i) = r.find("W::") { let pre = r[..i].chars().last(); r = &r[i + 3..]; let n: String = r.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect(); if !n.is_empty() && !pre.map_or(false, |c| c.is_alphanumeric()) { words.insert(n); } }
    }
    let mut o = String::from("#[allow(non_camel_case_types,dead_code)]\n#[derive(Clone,Copy,PartialEq,Eq,Debug)] #[repr(u16)] pub enum K { None_,");
    for k in keys.keys() { o += &format!("{k}_,"); }
    o += "}\npub static KEYS: &[(&str,K,&str)] = &["; for (k, t) in &keys { o += &format!("(\"{k}\",K::{k}_,\"{t}\"),"); }
    o += "];\n"; for (k, n) in [("common", "COMMON"), ("trigopt", "TRIGOPT")] { o += &format!("pub static {n}: &[(&str,&str)] = &["); for (a, t) in &lists[k] { o += &format!("(\"{a}\",\"{t}\"),"); } o += "];\n"; } o += "#[allow(non_upper_case_globals,non_snake_case,dead_code)] pub mod W { "; for (i, w) in words.iter().enumerate() { o += &format!("pub const {w}:u16={};", i + 1); }
    o += "}\npub static WORDS: &[&str] = &["; for w in &words { o += &format!("\"{w}\","); } o += "];\n";
    for (k, sig) in [("Api", "crate::engine::Fx"), ("Trig", "crate::engine::TrigFn"), ("Stat", ""), ("Repl", "crate::engine::ReplFn"), ("Test", "crate::engine::TestFn"), ("Count", "crate::engine::CountFn")] {
        let v = reg.remove(k).unwrap_or_default();
        o += &format!("#[allow(non_camel_case_types)] #[derive(Clone,Copy,PartialEq,Eq,Debug)] #[repr(u8)] pub enum {k} {{ None_,{} }}\n", v.iter().map(|x| x.0.replace(' ', "_") + "_,").collect::<String>());
        o += &format!("pub static {}: &[(&str,{k},&str)] = &[{}];\n", k.to_uppercase() + "S", v.iter().map(|x| format!("(\"{}\",{k}::{}_,\"{}\"),", x.0, x.0.replace(' ', "_"), x.2)).collect::<String>());
        if !sig.is_empty() { o += &format!("pub static {}_FN: &[Option<{sig}>] = &[None,{}];\n", k.to_uppercase(), v.iter().map(|x| if x.1 == "-" { "None,".into() } else { format!("Some({}),", x.1) }).collect::<String>()); }
    }
    let out = std::env::var("OUT_DIR").unwrap(); fs::write(Path::new(&out).join("vocab.rs"), o).unwrap(); fs::write(Path::new(&out).join("fx.rs"), mods).unwrap();
}
