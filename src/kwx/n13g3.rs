use crate::{keywords::Line, script::Face};

fn protection_valid(full: &str) -> Option<String> {
    let lower = full.trim().to_ascii_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("protection from ") {
        r
    } else if let Some(r) = lower.strip_prefix("protection:from ") {
        r
    } else if let Some(r) = lower.strip_prefix("protection:") {
        r
    } else {
        return None;
    };
    if rest.contains(':') {
        return None; // exception lists are not handled here
    }
    let q = rest.trim();
    let valid = match q {
        "everything" => "",
        "red" => "Card.Red",
        "white" => "Card.White",
        "blue" => "Card.Blue",
        "black" => "Card.Black",
        "green" => "Card.Green",
        "colorless" => "Card.Colorless",
        "multicolored" => "Card.Multicolor",
        "artifact" | "artifacts" => "Card.Artifact",
        "creature" | "creatures" => "Card.Creature",
        "enchantment" | "enchantments" => "Card.Enchantment",
        "land" | "lands" => "Card.Land",
        "instant" | "instants" => "Card.Instant",
        "sorcery" | "sorceries" => "Card.Sorcery",
        "planeswalker" | "planeswalkers" => "Card.Planeswalker",
        "battle" | "battles" => "Card.Battle",
        _ => return None,
    };
    Some(valid.to_string())
}

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();

    match k {
        "Reinforce" => {
            if a.len() < 2 || a[0].is_empty() || a[1].is_empty() {
                return None;
            }
            let amount = a[0];
            let cost = a[1];
            let mut svars = Vec::new();
            if amount == "X" {
                svars.push(("X".to_string(), "Count$xPaid".to_string()));
            }
            Some(vec![
                (
                    'A',
                    format!(
                        "AB$ PutCounter | CounterType$ P1P1 | ActivationZone$ Hand | ValidTgts$ Creature | Cost$ {} Discard<1/CARDNAME> | CounterNum$ {}",
                        cost, amount
                    ),
                    svars,
                ),
            ])
        }
        "Partner with" => {
            if args.is_empty() {
                return None;
            }
            let name = args.replace(',', ";");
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
        _ if k.starts_with("Protection") => {
            let full = if k == "Protection" && !args.is_empty() {
                format!("Protection:{}", args)
            } else if args.is_empty() {
                k.to_string()
            } else {
                format!("{}:{}", k, args)
            };
            let valid = protection_valid(&full)?;

            let block_suffix = if valid.is_empty() {
                String::new()
            } else {
                format!(" | ValidBlocker$ {}", valid)
            };
            let target_suffix = if valid.is_empty() {
                String::new()
            } else {
                format!(" | ValidSource$ {}", valid)
            };
            let attach_suffix = if valid.is_empty() {
                String::new()
            } else {
                format!(" | ValidCard$ {}", valid)
            };
            let damage_suffix = if valid.is_empty() {
                String::new()
            } else {
                format!(" | ValidSource$ {}", valid)
            };

            Some(vec![
                (
                    'S',
                    format!(
                        "Mode$ CantBlockBy | ValidAttacker$ Creature.Self{}",
                        block_suffix
                    ),
                    vec![],
                ),
                (
                    'S',
                    format!("Mode$ CantTarget | ValidTarget$ Card.Self{}", target_suffix),
                    vec![],
                ),
                (
                    'S',
                    format!("Mode$ CantAttach | Target$ Card.Self{}", attach_suffix),
                    vec![],
                ),
                (
                    'R',
                    format!(
                        "Event$ DamageDone | Prevent$ True | ActiveZones$ Battlefield | ValidTarget$ Card.Self{}",
                        damage_suffix
                    ),
                    vec![],
                ),
            ])
        }
        _ => None,
    }
}
