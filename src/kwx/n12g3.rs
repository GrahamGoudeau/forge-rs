use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    if k.starts_with("Protection") {
        return expand_protection(k, args);
    }

    match k {
        "Overload" => {
            let cost = g(0);
            if cost.is_empty() {
                return None;
            }
            expand_overload(cost, f)
        }
        "Partner with" => {
            let name = g(0);
            if name.is_empty() {
                return None;
            }
            let name = name.replace(',', ";");
            let trigger = "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Secondary$ True | Execute$ KwPartnerWith".to_string();
            let effect = format!(
                "DB$ ChangeZone | ValidTgts$ Player | Origin$ Library | Destination$ Hand | ChangeType$ Card.named{} | Hidden$ True | Chooser$ Targeted | Optional$ True",
                name
            );
            Some(vec![(
                'T',
                trigger,
                vec![("KwPartnerWith".to_string(), effect)],
            )])
        }
        "Prototype" => {
            if a.len() < 3 || g(0).is_empty() || g(1).is_empty() || g(2).is_empty() {
                return None;
            }
            expand_prototype(g(0), g(1), g(2), f)
        }
        "Reinforce" => {
            let amount = g(0);
            let cost = g(1);
            if amount.is_empty() || cost.is_empty() {
                return None;
            }
            let line = format!(
                "AB$ PutCounter | CounterType$ P1P1 | ActivationZone$ Hand | ValidTgts$ Creature | Cost$ {} Discard<1/CARDNAME> | CounterNum$ {}",
                cost, amount
            );
            let svars = if amount == "X" {
                vec![("X".to_string(), "Count$xPaid".to_string())]
            } else {
                vec![]
            };
            Some(vec![('A', line, svars)])
        }
        "Sneak" => {
            let cost = g(0);
            if cost.is_empty() {
                return None;
            }
            let extra = if a.len() > 1 && !g(1).is_empty() {
                Some(g(1))
            } else {
                None
            };
            expand_sneak(cost, extra, f)
        }
        _ => None,
    }
}

fn expand_overload(cost: &str, f: &Face) -> Option<Vec<Line>> {
    let mut parts = spell_parts(f)?;
    let valid = get_param(&parts, "ValidTgts")?;
    if valid.is_empty() {
        return None;
    }

    let target_type = get_param(&parts, "TargetType");
    let zones = get_param(&parts, "TgtZone")
        .or_else(|| get_param(&parts, "TgtZones"))
        .unwrap_or_default();

    let defined = if can_target_player(&valid) {
        valid
    } else {
        let zone_list: Vec<&str> = zones
            .split(',')
            .map(str::trim)
            .filter(|z| !z.is_empty())
            .collect();
        let zone_def = if zone_list.is_empty()
            || zone_list
                .iter()
                .any(|z| z.eq_ignore_ascii_case("Battlefield"))
        {
            String::new()
        } else {
            zone_list.join(",")
        };

        let mut valid = if let Some(t) = target_type {
            valid.replace("Card", &t)
        } else {
            valid
        };
        if zone_def.is_empty() {
            format!("Valid {}", valid)
        } else {
            format!("Valid{} {}", zone_def, valid)
        }
    };

    remove_params(
        &mut parts,
        &[
            "ValidTgts",
            "TgtPrompt",
            "TgtZone",
            "TgtZones",
            "Targets",
            "Targeting",
        ],
    );

    set_param(&mut parts, "Cost", cost);
    set_param(&mut parts, "Defined", &defined);
    set_param(&mut parts, "PrecostDesc", "Overload");
    set_param(&mut parts, "CostDesc", cost);
    set_param(&mut parts, "AlternativeCost", "Overload");
    if is_instant_or_sorcery(f) {
        set_param(&mut parts, "Secondary", "True");
    }

    Some(vec![('A', parts.join(" | "), vec![])])
}

fn expand_prototype(cost: &str, power: &str, toughness: &str, f: &Face) -> Option<Vec<Line>> {
    let mut parts = spell_parts(f)?;
    set_param(&mut parts, "Cost", cost);
    set_param(&mut parts, "SetManaCost", cost);
    set_param(&mut parts, "SetColorByManaCost", "True");
    set_param(&mut parts, "SetPower", power);
    set_param(&mut parts, "SetToughness", toughness);
    set_param(&mut parts, "Prototype", "True");
    Some(vec![('A', parts.join(" | "), vec![])])
}

fn expand_sneak(cost: &str, extra: Option<&str>, f: &Face) -> Option<Vec<Line>> {
    let mut parts = spell_parts(f)?;
    let full_cost = format!(
        "{} Return<1/Creature.attacking+unblocked/unblocked attacker>",
        cost
    );
    set_param(&mut parts, "Cost", &full_cost);
    if let Some(extra) = extra {
        set_param(&mut parts, "ValidAfterStack", extra);
    }
    set_param(&mut parts, "Secondary", "True");
    set_param(&mut parts, "InstantSpeed", "True");
    set_param(&mut parts, "AlternativeCost", "Sneak");
    Some(vec![('A', parts.join(" | "), vec![])])
}

fn expand_protection(k: &str, args: &str) -> Option<Vec<Line>> {
    let full = if args.is_empty() {
        k.to_string()
    } else {
        format!("{}:{}", k, args)
    };

    let info_src = protection_info(&full, true)?;
    let info = protection_info(&full, false)?;

    let mut rep = String::from(
        "Event$ DamageDone | Prevent$ True | ActiveZones$ Battlefield | ValidTarget$ Card.Self",
    );
    if !info_src.valid.is_empty() {
        rep.push_str(&format!(" | ValidSource$ {}", info_src.valid));
    }
    rep.push_str(" | Secondary$ True");

    let mut block = String::from(
        "Mode$ CantBlockBy | ValidAttacker$ Creature.Self | Secondary$ True",
    );
    if !info.valid.is_empty() {
        block.push_str(&format!(" | ValidBlocker$ {}", info.valid));
    }

    let mut target = String::from(
        "Mode$ CantTarget | ValidTarget$ Card.Self | Secondary$ True",
    );
    if !info.valid.is_empty() {
        target.push_str(&format!(" | ValidSource$ {}", info.valid));
    }

    let mut attach = String::from(
        "Mode$ CantAttach | Target$ Card.Self | Secondary$ True",
    );
    if !info.valid.is_empty() {
        attach.push_str(&format!(" | ValidCard$ {}", info.valid));
    }
    if let Some(exceptions) = info.exceptions {
        attach.push_str(&format!(" | Exceptions$ {}", exceptions));
    }
    if info.exception_sba {
        attach.push_str(" | ExceptionSBA$ True");
    }

    Some(vec![
        ('R', rep, vec![]),
        ('S', block, vec![]),
        ('S', target, vec![]),
        ('S', attach, vec![]),
    ])
}

struct ProtectionInfo {
    valid: String,
    exceptions: Option<String>,
    exception_sba: bool,
}

fn protection_info(full: &str, source: bool) -> Option<ProtectionInfo> {
    let (suffix, exceptions, exception_sba) = if let Some(rest) =
        full.strip_prefix("Protection from ")
    {
        (rest.trim().to_string(), None, false)
    } else if full.starts_with("Protection:") {
        let parts: Vec<&str> = full.split(':').collect();
        let mut suffix = parts.get(1).copied().unwrap_or("").trim().to_string();
        if suffix.to_ascii_lowercase().starts_with("from ") {
            suffix = suffix[5..].trim().to_string();
        }
        let exceptions = parts
            .get(3)
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim().to_string());
        let exception_sba = parts.len() > 4;
        (suffix, exceptions, exception_sba)
    } else {
        return None;
    };

    let valid = protection_valid(&suffix, source)?;
    Some(ProtectionInfo {
        valid,
        exceptions,
        exception_sba,
    })
}

fn protection_valid(suffix: &str, source: bool) -> Option<String> {
    let mut normalized = suffix.trim().to_string();
    normalized = normalized.replace(" and from ", ",");
    normalized = normalized.replace(" and ", ",");
    normalized = normalized.replace(" or ", ",");

    if normalized.contains(',') {
        let mut out = Vec::new();
        for part in normalized.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            out.push(protection_valid_one(part, source)?);
        }
        if out.is_empty() {
            return None;
        }
        return Some(out.join(","));
    }

    protection_valid_one(normalized.trim(), source)
}

fn protection_valid_one(suffix: &str, source: bool) -> Option<String> {
    let _ = source;
    let lower = suffix.trim().to_ascii_lowercase();
    match lower.as_str() {
        "everything" => Some(String::new()),
        "each color" | "all colors" | "colored" => Some("Card.nonColorless".to_string()),
        "colored spells" => Some("Card.nonColorless+Spell".to_string()),
        "white" => Some("Card.White".to_string()),
        "blue" => Some("Card.Blue".to_string()),
        "black" => Some("Card.Black".to_string()),
        "red" => Some("Card.Red".to_string()),
        "green" => Some("Card.Green".to_string()),
        "colorless" => Some("Card.Colorless".to_string()),
        "artifact" | "artifacts" => Some("Card.Artifact".to_string()),
        "creature" | "creatures" => Some("Card.Creature".to_string()),
        "enchantment" | "enchantments" => Some("Card.Enchantment".to_string()),
        "land" | "lands" => Some("Card.Land".to_string()),
        "planeswalker" | "planeswalkers" => Some("Card.Planeswalker".to_string()),
        "instant" | "instants" => Some("Card.Instant".to_string()),
        "sorcery" | "sorceries" => Some("Card.Sorcery".to_string()),
        "permanent" | "permanents" => Some("Card.Permanent".to_string()),
        "spell" | "spells" => Some("Card.Spell".to_string()),
        "battle" | "battles" => Some("Card.Battle".to_string()),
        _ => {
            if lower.is_empty()
                || lower.contains(' ')
                || lower.chars().any(|c| c.is_ascii_digit())
                || lower.contains('/')
            {
                return None;
            }
            let mut word = lower;
            if word.ends_with('s') && word.len() > 3 {
                word.pop();
            }
            let mut chars = word.chars();
            let first = chars.next()?.to_ascii_uppercase();
            Some(format!("Card.{}{}", first, chars.as_str()))
        }
    }
}

fn spell_parts(f: &Face) -> Option<Vec<String>> {
    if let Some((_, line)) = f
        .abils
        .iter()
        .find(|(kind, line)| *kind == 'A' && line.trim_start().starts_with("SP$"))
    {
        let parts: Vec<String> = line
            .split('|')
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect();
        if parts.is_empty() {
            None
        } else {
            Some(parts)
        }
    } else if is_instant_or_sorcery(f) {
        None
    } else {
        Some(vec!["SP$ Permanent".to_string()])
    }
}

fn is_instant_or_sorcery(f: &Face) -> bool {
    f.types
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| w.eq_ignore_ascii_case("Instant") || w.eq_ignore_ascii_case("Sorcery"))
}

fn can_target_player(valid: &str) -> bool {
    valid.split(',').any(|part| {
        let p = part.trim();
        p.eq_ignore_ascii_case("Any")
            || p.eq_ignore_ascii_case("Player")
            || p.eq_ignore_ascii_case("Opponent")
            || p.to_ascii_lowercase().starts_with("player.")
            || p.to_ascii_lowercase().ends_with(".player")
    })
}

fn param_key(segment: &str) -> Option<&str> {
    let s = segment.trim();
    s.find('$').map(|i| s[..i].trim())
}

fn get_param(parts: &[String], key: &str) -> Option<String> {
    for p in parts {
        if let Some(i) = p.find('$') {
            if p[..i].trim().eq_ignore_ascii_case(key) {
                return Some(p[i + 1..].trim().to_string());
            }
        }
    }
    None
}

fn set_param(parts: &mut Vec<String>, key: &str, value: &str) {
    for p in parts.iter_mut() {
        if let Some(i) = p.find('$') {
            if p[..i].trim().eq_ignore_ascii_case(key) {
                *p = format!("{}$ {}", key, value);
                return;
            }
        }
    }
    parts.push(format!("{}$ {}", key, value));
}

fn remove_params(parts: &mut Vec<String>, keys: &[&str]) {
    parts.retain(|p| {
        let Some(k) = param_key(p) else {
            return true;
        };
        !keys.iter().any(|x| k.eq_ignore_ascii_case(x))
    });
}
