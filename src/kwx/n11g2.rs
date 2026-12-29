use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    Some(match k {
        "Eternalize" => {
            let cost = g(0).trim();
            if cost.is_empty() {
                return None;
            }
            vec![(
                'A',
                format!(
                    "AB$ CopyPermanent | Cost$ {} ExileFromGrave<1/CARDNAME> | Defined$ Self | ActivationZone$ Graveyard | SorcerySpeed$ True | RemoveCost$ True | SetColor$ Black | AddTypes$ Zombie | SetPower$ 4 | SetToughness$ 4",
                    cost
                ),
                vec![],
            )]
        }

        "Harmonize" => {
            let cost = g(0).trim();
            if cost.is_empty() {
                return None;
            }
            vec![
                (
                    'R',
                    "Event$ Moved | ValidCard$ Card.Self | Origin$ Stack | ExcludeDestination$ Exile | ValidStackSa$ Spell.Harmonize+castKeyword | ReplaceWith$ KwHarmonizeExile".into(),
                    vec![(
                        "KwHarmonizeExile".into(),
                        "DB$ ChangeZone | Defined$ Self | Origin$ Stack | Destination$ Exile".into(),
                    )],
                ),
                (
                    'S',
                    "Mode$ ReduceCost | ValidCard$ Card.Self | ValidSpell$ Spell.Harmonize | Amount$ AffectedX | EffectZone$ All".into(),
                    vec![("AffectedX".into(), "Count$OptionalKeywordAmount".into())],
                ),
            ]
        }

        "Hexproof" => {
            let mut line = String::from("Mode$ CantTarget | ValidTarget$ Card.Self");
            let valid = g(0).trim();
            let desc = g(1);
            if !valid.is_empty() {
                let lower_valid = valid.to_ascii_lowercase();
                let lower_desc = desc.to_ascii_lowercase();
                let from_abilities = lower_desc.contains("abilities") || lower_valid.contains("abilities");
                if from_abilities && lower_valid == "abilities" {
                    return None;
                }
                line.push_str(if from_abilities {
                    " | ValidSA$ "
                } else {
                    " | ValidSource$ "
                });
                line.push_str(valid);
            }
            line.push_str(" | Activator$ Opponent");
            vec![('S', line, vec![])]
        }

        "Gift" => {
            let t = f.types.to_ascii_lowercase();
            let permanent = !t.contains("instant")
                && !t.contains("sorcery")
                && (t.contains("artifact")
                    || t.contains("creature")
                    || t.contains("enchantment")
                    || t.contains("land")
                    || t.contains("planeswalker")
                    || t.contains("battle"));
            if !permanent || !f.svars.contains_key("GiftAbility") {
                return None;
            }
            vec![(
                'T',
                "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self+PromisedGift | Execute$ GiftAbility".into(),
                vec![],
            )]
        }

        _ => return None,
    })
}
