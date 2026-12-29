use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    let out = match k {
        "Chapter" => {
            let max: usize = g(0).parse().ok()?;
            let names: Vec<&str> = g(1).split(',').collect();
            if names.len() != max || names.iter().any(|s| s.is_empty()) {
                return None;
            }

            let mut groups: Vec<(&str, Vec<usize>)> = Vec::new();
            for (j, &name) in names.iter().enumerate() {
                let chapter = j + 1;
                if let Some(pos) = groups.iter().position(|(n, _)| *n == name) {
                    groups[pos].1.push(chapter);
                } else {
                    groups.push((name, vec![chapter]));
                }
            }

            let mut lines = Vec::new();
            for (name, chapters) in groups {
                for chapter in chapters {
                    lines.push((
                        'T',
                        format!(
                            "Mode$ CounterAdded | ValidCard$ Card.Self | TriggerZones$ Battlefield | Chapter$ {} | CounterType$ LORE | CounterAmount$ EQ{} | Execute$ {}",
                            chapter, chapter, name
                        ),
                        Vec::new(),
                    ));
                }
            }
            lines
        }
        "Flashback" => vec![(
            'R',
            "Event$ Moved | ValidCard$ Card.Self | Origin$ Stack | ExcludeDestination$ Exile | ValidStackSa$ Spell.Flashback+castKeyword | ReplaceWith$ KwFlashback".to_string(),
            vec![(
                "KwFlashback".to_string(),
                "DB$ ChangeZone | Defined$ Self | Origin$ Stack | Destination$ Exile".to_string(),
            )],
        )],
        "Ward" => {
            if a.len() != 1 || a[0].is_empty() {
                return None;
            }
            vec![(
                'T',
                "Mode$ BecomesTarget | ValidSource$ SpellAbility.OppCtrl | ValidTarget$ Card.Self | TriggerZones$ Battlefield | Execute$ KwWard".to_string(),
                vec![(
                    "KwWard".to_string(),
                    format!(
                        "DB$ Counter | Defined$ TriggeredSourceSA | UnlessCost$ {} | UnlessPayer$ TriggeredSourceSAController",
                        a[0]
                    ),
                )],
            )]
        }
        "Crew" => {
            if g(0).is_empty() {
                return None;
            }
            let mut line = format!(
                "AB$ Animate | Cost$ tapXType<Any/Creature.Other+withTotalPowerGE{}> | Defined$ Self | Types$ Artifact,Creature",
                g(0)
            );
            if a.len() > 1 {
                line.push_str(&format!(" | {}", a[1]));
            }
            vec![('A', line, Vec::new())]
        }
        "etbCounter" => {
            if a.len() < 2 || g(0).is_empty() || g(1).is_empty() {
                return None;
            }
            let typ = g(0);
            let amount = g(1);
            let mut ab = format!(
                "DB$ PutCounter | Defined$ Self | CounterType$ {} | ETB$ True | CounterNum$ {}",
                typ, amount
            );
            if typ.starts_with("EACH") {
                ab = ab.replace("CounterType$ EACH ", "CounterTypes$ ");
            }

            let raw_name = format!("KwEtb{}{}", typ, amount);
            let name: String = raw_name
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '_' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();

            let mut line = String::from(
                "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated",
            );
            if a.len() > 2 {
                let extra = a[2];
                if !extra.is_empty() && extra != "no Condition" {
                    line.push_str(&format!(" | {}", extra));
                }
            }
            line.push_str(&format!(" | ReplaceWith$ {}", name));
            vec![('R', line, vec![(name, ab)])]
        }
        "Landwalk" => {
            if g(0).is_empty() {
                return None;
            }
            vec![(
                'S',
                format!(
                    "Mode$ CantBlockBy | ValidAttacker$ Creature.Self | ValidDefender$ Player.controls{}",
                    g(0)
                ),
                Vec::new(),
            )]
        }
        "ETBReplacement" => {
            if a.len() < 2 || a[0].is_empty() || a[1].is_empty() {
                return None;
            }
            let optional = a.len() >= 3 && a[2].contains("Optional");
            let zone = if a.len() >= 4 { a[3] } else { "" };
            let valid = if a.len() >= 5 { a[4] } else { "Card.Self" };

            let mut line = format!(
                "Event$ Moved | ValidCard$ {} | Destination$ Battlefield | ReplacementResult$ Updated",
                valid
            );
            if optional {
                line.push_str(" | Optional$ True");
            }
            if !zone.is_empty() {
                line.push_str(&format!(" | ActiveZones$ {}", zone));
            }
            line.push_str(&format!(" | ReplaceWith$ {}", a[1]));
            vec![('R', line, Vec::new())]
        }
        _ => return None,
    };

    Some(out)
}
