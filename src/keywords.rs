// Keywords that are only a shorter way to write abilities: (kind, script line, SVars it needs). Same expansions as Forge's CardFactoryUtil.
use crate::script::Face;
pub type Line = (char, String, Vec<(String, String)>);
pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> { let _f = f;
    let a: Vec<&str> = args.split(':').collect(); let g = |i: usize| a.get(i).copied().unwrap_or(""); let sv = |v: &[(&str, String)]| v.iter().map(|x| (x.0.to_string(), x.1.clone())).collect::<Vec<_>>();
    Some(match k {
        "Equip" if a.len() < 3 => vec![('A', format!("AB$ Attach | Cost$ {} | ValidTgts$ {} | SorcerySpeed$ True", g(0), if g(1).is_empty() { "Creature.YouCtrl" } else { g(1) }), vec![])],
        "Cycling" => vec![('A', format!("AB$ Draw | Cost$ {} Discard<1/CARDNAME> | ActivationZone$ Hand", g(0)), vec![])],
        "Prowess" => vec![('T', "Mode$ SpellCast | ValidCard$ Card.nonCreature | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ KwProwess".into(), sv(&[("KwProwess", "DB$ Pump | Defined$ Self | NumAtt$ +1 | NumDef$ +1".into())]))],
        "Exalted" => vec![('T', "Mode$ Attacks | ValidCard$ Creature.YouCtrl | Alone$ True | TriggerZones$ Battlefield | Execute$ KwExalted".into(), sv(&[("KwExalted", "DB$ Pump | Defined$ TriggeredAttackerLKICopy | NumAtt$ +1 | NumDef$ +1".into())]))],
        "etbCounter" if a.len() == 2 => vec![('R', format!("Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated | ReplaceWith$ KwEtb{0}{1}", g(0), g(1)), sv(&[(&format!("KwEtb{}{}", g(0), g(1)), format!("DB$ PutCounter | Defined$ Self | CounterType$ {} | CounterNum$ {} | ETB$ True", g(0), g(1)))]))],
        "ETBReplacement" if a.len() == 2 => vec![('R', format!("Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated | ReplaceWith$ {}", g(1)), vec![])],
        _ => return crate::kwx::expand(k, args, f),
    })
}
