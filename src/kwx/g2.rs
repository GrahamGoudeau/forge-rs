use crate::{keywords::Line, script::Face};

fn protection_valid(keyword: &str) -> Option<String> {
    let s = keyword.trim().to_ascii_lowercase();
    let rest = s.strip_prefix("protection from ")?.trim();
    let valid = match rest {
        "white" => "Card.White",
        "blue" => "Card.Blue",
        "black" => "Card.Black",
        "red" => "Card.Red",
        "green" => "Card.Green",
        "colorless" => "Card.Colorless",
        "artifact" | "artifacts" => "Card.Artifact",
        "creature" | "creatures" => "Card.Creature",
        "enchantment" | "enchantments" => "Card.Enchantment",
        "land" | "lands" => "Card.Land",
        "planeswalker" | "planeswalkers" => "Card.Planeswalker",
        "instant" | "instants" => "Card.Instant",
        "sorcery" | "sorceries" => "Card.Sorcery",
        "battle" | "battles" => "Card.Battle",
        "permanent" | "permanents" => "Card.Permanent",
        "everything" => "",
        _ => return None,
    };
    Some(valid.to_string())
}

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let parts: Vec<&str> = args.split(':').collect();
    let g = |i: usize| parts.get(i).copied().unwrap_or("").trim();

    match k {
        "TypeCycling" => {
            let valid = g(0);
            let cost = g(1);
            if valid.is_empty() || cost.is_empty() {
                return None;
            }
            Some(vec![(
                'A',
                format!(
                    "AB$ ChangeZone | Cost$ {} Discard<1/CARDNAME> | ActivationZone$ Hand | Origin$ Library | Destination$ Hand | ChangeType$ {}",
                    cost, valid
                ),
                vec![],
            )])
        }

        "Cumulative upkeep" => {
            let cost = g(0);
            if cost.is_empty() {
                return None;
            }
            Some(vec![(
                'T',
                "Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | IsPresent$ Card.Self | Secondary$ True | Execute$ KwCumulativeUpkeep".to_string(),
                vec![(
                    "KwCumulativeUpkeep".to_string(),
                    format!("DB$ Sacrifice | SacValid$ Self | CumulativeUpkeep$ {}", cost),
                )],
            )])
        }

        "Affinity" => {
            let t = args.trim();
            if t.is_empty() {
                return None;
            }
            let sep = if t.contains('.') { "+" } else { "." };
            let count = format!("Count$Valid {}{}YouCtrl", t, sep);
            Some(vec![(
                'S',
                "Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ AffinityX | EffectZone$ All".to_string(),
                vec![("AffinityX".to_string(), count)],
            )])
        }

        "Partner" => None,

        "Partner with" => {
            let name = args.trim();
            if name.is_empty() {
                return None;
            }
            let name = name.replace(',', ";");
            Some(vec![(
                'T',
                "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Secondary$ True | Execute$ KwPartnerWith".to_string(),
                vec![(
                    "KwPartnerWith".to_string(),
                    format!(
                        "DB$ ChangeZone | ValidTgts$ Player | Origin$ Library | Destination$ Hand | ChangeType$ Card.named{} | Hidden$ True | Chooser$ Targeted | Optional$ True",
                        name
                    ),
                )],
            )])
        }

        "Station" => Some(vec![(
            'A',
            "AB$ PutCounter | Cost$ tapXType<1/Creature.Other> | Defined$ Self | CounterType$ CHARGE | CounterNum$ StationX | SorcerySpeed$ True | CostDesc$".to_string(),
            vec![(
                "StationX".to_string(),
                "TappedCards$TapPowerValue".to_string(),
            )],
        )]),

        "Madness" => {
            let cost = g(0);
            if cost.is_empty() {
                return None;
            }

            let play = format!(
                "DB$ Play | Defined$ Self | ValidSA$ Spell | PlayCost$ {} | ConditionDefined$ Self | ConditionPresent$ Card.StrictlySelf+inZoneExile | Optional$ True | RememberPlayed$ True | SubAbility$ KwMadnessMove",
                cost
            );
            let move_to_yard = "DB$ ChangeZone | Defined$ Self.StrictlySelf | Origin$ Exile | Destination$ Graveyard | TrackDiscarded$ True | ConditionDefined$ Remembered | ConditionPresent$ Card Card | ConditionCompare$ EQ0 | SubAbility$ KwMadnessCleanup".to_string();
            let cleanup = "DB$ Cleanup | ClearRemembered$ True".to_string();

            let trigger_svars = vec![
                ("KwMadnessPlay".to_string(), play),
                ("KwMadnessMove".to_string(), move_to_yard),
                ("KwMadnessCleanup".to_string(), cleanup),
            ];

            let exile_replacement =
                "DB$ ChangeZone | Hidden$ True | Origin$ All | Destination$ Exile | Defined$ ReplacedCard"
                    .to_string();

            Some(vec![
                (
                    'T',
                    "Mode$ Exiled | ValidCard$ Card.Self | Secondary$ True | Execute$ KwMadnessPlay".to_string(),
                    trigger_svars,
                ),
                (
                    'R',
                    "Event$ Moved | ActiveZones$ Hand | ValidCard$ Card.Self | Discard$ True | Secondary$ True | ReplaceWith$ KwMadnessExile".to_string(),
                    vec![("KwMadnessExile".to_string(), exile_replacement)],
                ),
            ])
        }

        "Unearth" => {
            let cost = g(0);
            if cost.is_empty() {
                return None;
            }
            Some(vec![(
                'A',
                format!(
                    "AB$ ChangeZone | Cost$ {} | Defined$ Self | Origin$ Graveyard | Destination$ Battlefield | SorcerySpeed$ True | ActivationZone$ Graveyard",
                    cost
                ),
                vec![],
            )])
        }

        _ if k.starts_with("Protection") => {
            let phrase = if !args.trim().is_empty() {
                if k == "Protection" {
                    let a = args.trim();
                    if a.to_ascii_lowercase().starts_with("from ") {
                        format!("Protection {}", a)
                    } else {
                        format!("Protection from {}", a)
                    }
                } else {
                    format!("{}:{}", k, args.trim())
                }
            } else {
                k.to_string()
            };

            let valid = protection_valid(&phrase)?;

            let mut rep = String::from(
                "Event$ DamageDone | Prevent$ True | ActiveZones$ Battlefield | ValidTarget$ Card.Self",
            );
            if !valid.is_empty() {
                rep.push_str(&format!(" | ValidSource$ {}", valid));
            }
            rep.push_str(" | Secondary$ True");

            let mut block = String::from(
                "Mode$ CantBlockBy | ValidAttacker$ Creature.Self | Secondary$ True",
            );
            if !valid.is_empty() {
                block.push_str(&format!(" | ValidBlocker$ {}", valid));
            }

            let mut target = String::from(
                "Mode$ CantTarget | ValidTarget$ Card.Self | Secondary$ True",
            );
            if !valid.is_empty() {
                target.push_str(&format!(" | ValidSource$ {}", valid));
            }

            let mut attach = String::from(
                "Mode$ CantAttach | Target$ Card.Self | Secondary$ True",
            );
            if !valid.is_empty() {
                attach.push_str(&format!(" | ValidCard$ {}", valid));
            }

            Some(vec![
                ('R', rep, vec![]),
                ('S', block, vec![]),
                ('S', target, vec![]),
                ('S', attach, vec![]),
            ])
        }

        _ => None,
    }
}
