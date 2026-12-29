use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;

    if k == "Partner with" {
        let name = args.split(':').next().unwrap_or("").trim();
        if name.is_empty() {
            return None;
        }
        let valid_name = name.replace(',', ";");
        let effect = format!(
            "DB$ ChangeZone | ValidTgts$ Player | Origin$ Library | Destination$ Hand | ChangeType$ Card.named{} | Hidden$ True | Chooser$ Targeted | Optional$ True",
            valid_name
        );
        return Some(vec![(
            'T',
            "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ KwPartnerWith"
                .to_string(),
            vec![("KwPartnerWith".to_string(), effect)],
        )]);
    }

    if k.starts_with("Protection") {
        let valid = protection_valid(k, args)?;

        let mut lines = Vec::new();

        let mut block = "Mode$ CantBlockBy | ValidAttacker$ Creature.Self".to_string();
        if !valid.is_empty() {
            block.push_str(&format!(" | ValidBlocker$ {}", valid));
        }
        lines.push(('S', block, vec![]));

        let mut target = "Mode$ CantTarget | ValidTarget$ Card.Self".to_string();
        if !valid.is_empty() {
            target.push_str(&format!(" | ValidSource$ {}", valid));
        }
        lines.push(('S', target, vec![]));

        let mut attach = "Mode$ CantAttach | Target$ Card.Self".to_string();
        if !valid.is_empty() {
            attach.push_str(&format!(" | ValidCard$ {}", valid));
        }
        lines.push(('S', attach, vec![]));

        let mut replacement =
            "Event$ DamageDone | Prevent$ True | ActiveZones$ Battlefield | ValidTarget$ Card.Self"
                .to_string();
        if !valid.is_empty() {
            replacement.push_str(&format!(" | ValidSource$ {}", valid));
        }
        lines.push(('R', replacement, vec![]));

        return Some(lines);
    }

    None
}

fn protection_valid(k: &str, args: &str) -> Option<String> {
    let quality = if let Some(rest) = k.strip_prefix("Protection from ") {
        rest.trim()
    } else if let Some(rest) = k.strip_prefix("Protection:") {
        rest.split(':').next().unwrap_or("").trim()
    } else if k == "Protection" {
        args.split(':').next().unwrap_or("").trim()
    } else {
        return None;
    };

    let quality = quality.strip_prefix("from ").unwrap_or(quality).trim();
    if quality.is_empty() || quality.contains(',') {
        return None;
    }

    match quality.to_ascii_lowercase().as_str() {
        "red" => Some("Card.Red".to_string()),
        "blue" => Some("Card.Blue".to_string()),
        "black" => Some("Card.Black".to_string()),
        "white" => Some("Card.White".to_string()),
        "green" => Some("Card.Green".to_string()),
        "colorless" => Some("Card.Colorless".to_string()),
        "multicolored" => Some("Card.Multicolor".to_string()),
        "everything" | "all" => Some(String::new()),
        _ => None,
    }
}
