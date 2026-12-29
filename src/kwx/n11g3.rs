use crate::{keywords::Line, script::Face};

fn protection_valid(keyword: &str) -> Option<&'static str> {
    let lower = keyword.to_ascii_lowercase();
    let what = if let Some(rest) = lower.strip_prefix("protection from ") {
        rest.trim()
    } else if let Some(rest) = lower.strip_prefix("protection:") {
        let rest = rest.trim();
        rest.strip_prefix("from ").unwrap_or(rest).trim()
    } else {
        return None;
    };
    match what {
        "red" => Some("Card.Red"),
        "white" => Some("Card.White"),
        "blue" => Some("Card.Blue"),
        "black" => Some("Card.Black"),
        "green" => Some("Card.Green"),
        "colorless" => Some("Card.Colorless"),
        "artifact" | "artifacts" => Some("Card.Artifact"),
        "creature" | "creatures" => Some("Card.Creature"),
        "enchantment" | "enchantments" => Some("Card.Enchantment"),
        "land" | "lands" => Some("Card.Land"),
        "planeswalker" | "planeswalkers" => Some("Card.Planeswalker"),
        "instant" | "instants" => Some("Card.Instant"),
        "sorcery" | "sorceries" => Some("Card.Sorcery"),
        "everything" => Some("Card"),
        _ => None,
    }
}

pub fn expand(k: &str, args: &str, _f: &Face) -> Option<Vec<Line>> {
    match k {
        "Outlast" => {
            let cost = args.split(':').next().unwrap_or("").trim();
            if cost.is_empty() {
                return None;
            }
            Some(vec![(
                'A',
                format!(
                    "AB$ PutCounter | Cost$ {} T | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1 | SorcerySpeed$ True",
                    cost
                ),
                vec![],
            )])
        }

        "Partner with" => {
            let name = args.split(':').next().unwrap_or("").trim();
            if name.is_empty() {
                return None;
            }
            let name = name.replace(',', ";");
            let effect = format!(
                "DB$ ChangeZone | ValidTgts$ Player | Origin$ Library | Destination$ Hand | ChangeType$ Card.named{} | Hidden$ True | Chooser$ Targeted | Optional$ True",
                name
            );
            Some(vec![(
                'T',
                "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Secondary$ True | Execute$ KwPartnerWith".to_string(),
                vec![("KwPartnerWith".to_string(), effect)],
            )])
        }

        _ if k == "Protection"
            || k.starts_with("Protection from ")
            || k.starts_with("Protection:") =>
        {
            let keyword = if k == "Protection" {
                let arg = args.split(':').next().unwrap_or("").trim();
                if arg.is_empty() {
                    return None;
                }
                format!("Protection:{}", arg)
            } else {
                if !args.is_empty() {
                    return None;
                }
                k.to_string()
            };

            let valid = protection_valid(&keyword)?;
            Some(vec![
                (
                    'R',
                    format!(
                        "Event$ DamageDone | Prevent$ True | ActiveZones$ Battlefield | ValidTarget$ Card.Self | ValidSource$ {} | Secondary$ True | Description$ {}",
                        valid, keyword
                    ),
                    vec![],
                ),
                (
                    'S',
                    format!(
                        "Mode$ CantBlockBy | ValidAttacker$ Creature.Self | Secondary$ True | ValidBlocker$ {} | Description$ {}",
                        valid, keyword
                    ),
                    vec![],
                ),
                (
                    'S',
                    format!(
                        "Mode$ CantTarget | ValidTarget$ Card.Self | Secondary$ True | ValidSource$ {} | Description$ {}",
                        valid, keyword
                    ),
                    vec![],
                ),
                (
                    'S',
                    format!(
                        "Mode$ CantAttach | Target$ Card.Self | Secondary$ True | ValidCard$ {} | Description$ {}",
                        valid, keyword
                    ),
                    vec![],
                ),
            ])
        }

        _ => None,
    }
}
