use crate::{keywords::Line, script::Face};

fn svar(name: &str, text: impl Into<String>) -> (String, String) {
    (name.to_string(), text.into())
}

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;

    if k == "Living metal" {
        return Some(vec![(
            'S',
            "Mode$ Continuous | Affected$ Card.Self | AddType$ Creature | Condition$ PlayerTurn".to_string(),
            vec![],
        )]);
    }

    if k == "Living Weapon" || k.eq_ignore_ascii_case("living weapon") {
        return Some(vec![(
            'T',
            "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ KwLivingWeaponToken".to_string(),
            vec![
                svar(
                    "KwLivingWeaponToken",
                    "DB$ Token | TokenScript$ b_0_0_phyrexian_germ | TokenOwner$ You | RememberTokens$ True | SubAbility$ KwLivingWeaponAttach",
                ),
                svar(
                    "KwLivingWeaponAttach",
                    "DB$ Attach | Defined$ Remembered | SubAbility$ KwLivingWeaponCleanup",
                ),
                svar("KwLivingWeaponCleanup", "DB$ Cleanup | ClearRemembered$ True"),
            ],
        )]);
    }

    if k == "Partner with" {
        let partner = args.split(':').next().unwrap_or("").trim();
        if partner.is_empty() {
            return None;
        }
        let partner = partner.replace(',', ";");
        let effect = format!(
            "DB$ ChangeZone | ValidTgts$ Player | Origin$ Library | Destination$ Hand | ChangeType$ Card.named{} | Hidden$ True | Chooser$ Targeted | Optional$ True",
            partner
        );
        return Some(vec![(
            'T',
            "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ KwPartnerWith".to_string(),
            vec![svar("KwPartnerWith", effect)],
        )]);
    }

    if k.starts_with("Protection") {
        let quality = match k.strip_prefix("Protection from ") {
            Some(q) => q.trim().to_ascii_lowercase(),
            None => return None,
        };

        let valid = match quality.as_str() {
            "everything" => "",
            "red" => "Card.Red",
            "white" => "Card.White",
            "blue" => "Card.Blue",
            "black" => "Card.Black",
            "green" => "Card.Green",
            "colorless" => "Card.Colorless",
            "artifact" | "artifacts" => "Card.Artifact",
            "creature" | "creatures" => "Card.Creature",
            "instant" | "instants" => "Card.Instant",
            "sorcery" | "sorceries" => "Card.Sorcery",
            "enchantment" | "enchantments" => "Card.Enchantment",
            "land" | "lands" => "Card.Land",
            "planeswalker" | "planeswalkers" => "Card.Planeswalker",
            "battle" | "battles" => "Card.Battle",
            "multicolored" => "Card.MultiColor",
            "monocolored" => "Card.MonoColor",
            _ => return None,
        };

        let block = if valid.is_empty() {
            "Mode$ CantBlockBy | ValidAttacker$ Creature.Self".to_string()
        } else {
            format!(
                "Mode$ CantBlockBy | ValidAttacker$ Creature.Self | ValidBlocker$ {}",
                valid
            )
        };

        let target = if valid.is_empty() {
            "Mode$ CantTarget | ValidTarget$ Card.Self".to_string()
        } else {
            format!(
                "Mode$ CantTarget | ValidTarget$ Card.Self | ValidSource$ {}",
                valid
            )
        };

        let attach = if valid.is_empty() {
            "Mode$ CantAttach | Target$ Card.Self".to_string()
        } else {
            format!(
                "Mode$ CantAttach | Target$ Card.Self | ValidCard$ {}",
                valid
            )
        };

        let damage = if valid.is_empty() {
            "Event$ DamageDone | Prevent$ True | ActiveZones$ Battlefield | ValidTarget$ Card.Self".to_string()
        } else {
            format!(
                "Event$ DamageDone | Prevent$ True | ActiveZones$ Battlefield | ValidTarget$ Card.Self | ValidSource$ {}",
                valid
            )
        };

        return Some(vec![
            ('S', block, vec![]),
            ('S', target, vec![]),
            ('S', attach, vec![]),
            ('R', damage, vec![]),
        ]);
    }

    None
}
