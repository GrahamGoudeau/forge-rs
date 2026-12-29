use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    match k {
        "Scavenge" => {
            let cost = g(0).trim();
            if cost.is_empty() {
                return None;
            }
            let line = format!(
                "AB$ PutCounter | Cost$ {} ExileFromGrave<1/CARDNAME> | ActivationZone$ Graveyard | ValidTgts$ Creature | CounterType$ P1P1 | CounterNum$ ScavengeX | SorcerySpeed$ True",
                cost
            );
            Some(vec![(
                'A',
                line,
                vec![("ScavengeX".to_string(), "Exiled$CardPower".to_string())],
            )])
        }
        "Partner with" => {
            let name = g(0).trim();
            if name.is_empty() {
                return None;
            }
            let name = name.replace(',', ";");
            let trig = "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ KwPartnerWith".to_string();
            let effect = format!(
                "DB$ ChangeZone | ValidTgts$ Player | Origin$ Library | Destination$ Hand | ChangeType$ Card.named{} | Hidden$ True | Chooser$ Targeted | Optional$ True",
                name
            );
            Some(vec![(
                'T',
                trig,
                vec![("KwPartnerWith".to_string(), effect)],
            )])
        }
        _ if k.starts_with("Protection from ") || k == "Protection" => {
            let rest = if let Some(r) = k.strip_prefix("Protection from ") {
                r.trim()
            } else {
                if a.len() > 1 {
                    return None;
                }
                let r = g(0).trim();
                r.strip_prefix("from ").unwrap_or(r).trim()
            };

            let color = match rest.to_ascii_lowercase().as_str() {
                "white" => "White",
                "blue" => "Blue",
                "black" => "Black",
                "red" => "Red",
                "green" => "Green",
                _ => return None,
            };
            let valid = format!("Card.{}", color);

            Some(vec![
                (
                    'S',
                    format!(
                        "Mode$ CantBlockBy | ValidAttacker$ Creature.Self | ValidBlocker$ {}",
                        valid
                    ),
                    vec![],
                ),
                (
                    'S',
                    format!(
                        "Mode$ CantTarget | ValidTarget$ Card.Self | ValidSource$ {}",
                        valid
                    ),
                    vec![],
                ),
                (
                    'S',
                    format!(
                        "Mode$ CantAttach | Target$ Card.Self | ValidCard$ {}",
                        valid
                    ),
                    vec![],
                ),
                (
                    'R',
                    format!(
                        "Event$ DamageDone | Prevent$ True | ActiveZones$ Battlefield | ValidTarget$ Card.Self | ValidSource$ {}",
                        valid
                    ),
                    vec![],
                ),
            ])
        }
        _ => None,
    }
}
