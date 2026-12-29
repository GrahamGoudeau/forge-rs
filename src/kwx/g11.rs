use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");
    let sv = |v: &[(&str, String)]| {
        v.iter()
            .map(|x| (x.0.to_string(), x.1.clone()))
            .collect::<Vec<_>>()
    };

    Some(match k {
        "Extort" if args.is_empty() => vec![(
            'T',
            "Mode$ SpellCast | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ KwExtortLose"
                .to_string(),
            sv(&[
                (
                    "KwExtortLose",
                    "AB$ LoseLife | Cost$ WB | Defined$ Player.Opponent | LifeAmount$ 1 | SubAbility$ KwExtortGain"
                        .to_string(),
                ),
                (
                    "KwExtortGain",
                    "DB$ GainLife | Defined$ You | LifeAmount$ AFLifeLost".to_string(),
                ),
                ("AFLifeLost", "Number$0".to_string()),
            ]),
        )],

        "Fading" => {
            let m = g(0);
            if m.is_empty() {
                return None;
            }
            vec![
                (
                    'R',
                    "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated | ReplaceWith$ KwFadingEtb"
                        .to_string(),
                    sv(&[(
                        "KwFadingEtb",
                        format!(
                            "DB$ PutCounter | Defined$ Self | CounterType$ FADE | CounterNum$ {} | ETB$ True",
                            m
                        ),
                    )]),
                ),
                (
                    'T',
                    "Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ KwFadingUpkeep"
                        .to_string(),
                    sv(&[
                        (
                            "KwFadingUpkeep",
                            "DB$ RemoveCounter | Defined$ Self | CounterType$ FADE | CounterNum$ 1 | RememberRemoved$ True | SubAbility$ KwFadingSacrifice"
                                .to_string(),
                        ),
                        (
                            "KwFadingSacrifice",
                            "DB$ Sacrifice | SacValid$ Self | ConditionCheckSVar$ FadingCheckSVar | ConditionSVarCompare$ EQ0 | SubAbility$ KwFadingCleanup"
                                .to_string(),
                        ),
                        (
                            "KwFadingCleanup",
                            "DB$ Cleanup | ClearRemembered$ True".to_string(),
                        ),
                        ("FadingCheckSVar", "Count$RememberedSize".to_string()),
                    ]),
                ),
            ]
        }

        "Miracle" => {
            let manacost = g(0);
            if manacost.is_empty() {
                return None;
            }
            let mut play = format!(
                "DB$ Play | Defined$ Self | Optional$ True | PlayCost$ {}",
                manacost
            );
            if a.len() > 1 && !a[1].is_empty() {
                play.push_str(&format!(" | PlayReduceCost$ {}", a[1]));
            }
            vec![(
                'T',
                "Mode$ Drawn | ValidCard$ Card.Self | Number$ 1 | OptionalDecider$ You | Static$ True | Execute$ KwMiracleReveal"
                    .to_string(),
                sv(&[
                    (
                        "KwMiracleReveal",
                        "DB$ Reveal | Defined$ You | RevealDefined$ Self | SubAbility$ KwMiracleImmediate"
                            .to_string(),
                    ),
                    (
                        "KwMiracleImmediate",
                        "DB$ ImmediateTrigger | Execute$ KwMiraclePlay".to_string(),
                    ),
                    ("KwMiraclePlay", play),
                ]),
            )]
        }

        "Casualty" => {
            let mut copy =
                "DB$ CopySpellAbility | Defined$ TriggeredSpellAbility | MayChooseTarget$ True"
                    .to_string();
            if a.len() > 1 && !a[1].is_empty() {
                copy.push_str(&format!(" | {}", a[1]));
            }
            vec![(
                'T',
                "Mode$ SpellCast | ValidCard$ Card.Self | TriggerZones$ Stack | CheckSVar$ CasualtyPaid | Execute$ KwCasualtyCopy"
                    .to_string(),
                sv(&[
                    ("CasualtyPaid", "Count$hasOptionalKeywordAmount".to_string()),
                    ("Casualty", "Count$OptionalKeywordAmount".to_string()),
                    ("KwCasualtyCopy", copy),
                ]),
            )]
        }

        "Fabricate" => {
            let n = g(0);
            if n.is_empty() {
                return None;
            }
            vec![(
                'T',
                "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ KwFabricate"
                    .to_string(),
                sv(&[(
                    "KwFabricate",
                    format!(
                        "DB$ Token | TokenAmount$ {} | TokenScript$ c_1_1_a_servo | UnlessCost$ AddCounter<{}/P1P1> | UnlessPayer$ You",
                        n, n
                    ),
                )]),
            )]
        }

        "Squad" => vec![(
            'T',
            "Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self+linkedCastSA | CheckSVar$ SquadAmount | Execute$ KwSquadCopy"
                .to_string(),
            sv(&[
                ("SquadAmount", "Count$OptionalKeywordAmount".to_string()),
                (
                    "KwSquadCopy",
                    "DB$ CopyPermanent | Defined$ TriggeredCardLKICopy | NumCopies$ SquadAmount"
                        .to_string(),
                ),
            ]),
        )],

        "Umbra armor" | "Umbra" if args.is_empty() => vec![(
            'R',
            "Event$ Destroy | ActiveZones$ Battlefield | ValidCard$ Card.EnchantedBy | ReplaceWith$ KwUmbraHeal"
                .to_string(),
            sv(&[
                (
                    "KwUmbraHeal",
                    "DB$ HealDamage | Defined$ ReplacedCard | SubAbility$ KwUmbraDestroy"
                        .to_string(),
                ),
                ("KwUmbraDestroy", "DB$ Destroy | Defined$ Self".to_string()),
            ]),
        )],

        _ => return None,
    })
}
