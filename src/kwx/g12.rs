use crate::{keywords::Line, script::Face};

fn is_creature(types: &str) -> bool {
    types
        .split(|c: char| !c.is_alphabetic())
        .any(|w| w == "Creature")
}

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");
    let sv = |v: &[(&str, String)]| {
        v.iter()
            .map(|x| (x.0.to_string(), x.1.clone()))
            .collect::<Vec<_>>()
    };

    Some(match k {
        "Embalm" => {
            let cost = g(0);
            if cost.is_empty() {
                return None;
            }
            vec![(
                'A',
                format!(
                    "AB$ CopyPermanent | Cost$ {cost} ExileFromGrave<1/CARDNAME> | ActivationZone$ Graveyard | SorcerySpeed$ True | RemoveCost$ True | SetColor$ White | AddTypes$ Zombie | Defined$ Self"
                ),
                vec![],
            )]
        }

        "Hexproof" => {
            if !args.is_empty() {
                return None;
            }
            vec![(
                'S',
                "Mode$ CantTarget | ValidTarget$ Card.Self | Activator$ Opponent".into(),
                vec![],
            )]
        }

        "Hideaway" => {
            let n = g(0);
            if n.is_empty() {
                return None;
            }
            vec![(
                'T',
                "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ KwHideawayDig".into(),
                sv(&[
                    (
                        "KwHideawayDig",
                        format!(
                            "DB$ Dig | Defined$ You | DigNum$ {n} | DestinationZone$ Exile | ExileFaceDown$ True | RememberChanged$ True | RestRandomOrder$ True | SubAbility$ KwHideawayEffect"
                        ),
                    ),
                    (
                        "KwHideawayEffect",
                        "DB$ Effect | StaticAbilities$ STHideawayEffectLookAtCard | ForgetOnMoved$ Exile | RememberObjects$ Remembered | Duration$ Permanent | SubAbility$ KwHideawayCleanup".into(),
                    ),
                    (
                        "KwHideawayCleanup",
                        "DB$ Cleanup | ClearRemembered$ True".into(),
                    ),
                    (
                        "STHideawayEffectLookAtCard",
                        "Mode$ Continuous | Affected$ Card.IsRemembered | MayLookAt$ EffectSourceController | EffectZone$ Command | AffectedZone$ Exile".into(),
                    ),
                ]),
            )]
        }

        "Mobilize" => {
            let n = g(0);
            if n.is_empty() {
                return None;
            }
            vec![(
                'T',
                "Mode$ Attacks | ValidCard$ Card.Self | Execute$ KwMobilize".into(),
                sv(&[(
                    "KwMobilize",
                    format!(
                        "DB$ Token | TokenAmount$ {n} | TokenScript$ r_1_1_warrior | TokenTapped$ True | TokenAttacking$ True | AtEOT$ Sacrifice"
                    ),
                )]),
            )]
        }

        "Rampage" => {
            let n = g(0);
            if n.is_empty() {
                return None;
            }
            let rampage_svar = format!("Rampage{n}");
            vec![(
                'T',
                "Mode$ AttackerBlocked | ValidCard$ Card.Self | TriggerZones$ Battlefield | ValidBlocker$ Creature | Execute$ KwRampage".into(),
                sv(&[
                    (
                        "KwRampage",
                        format!(
                            "DB$ Pump | Defined$ TriggeredAttackerLKICopy | NumAtt$ Rampage{n} | NumDef$ Rampage{n}"
                        ),
                    ),
                    (
                        rampage_svar.as_str(),
                        format!("SVar$RampageCount/Times.{n}"),
                    ),
                    (
                        "RampageCount",
                        "Count$Valid Creature.blockingTriggeredAttacker/Minus.1".into(),
                    ),
                ]),
            )]
        }

        "Sunburst" => {
            if !args.is_empty() {
                return None;
            }
            let counter = if is_creature(&f.types) {
                "P1P1"
            } else {
                "CHARGE"
            };
            let name = format!("KwEtb{counter}Sunburst");
            vec![(
                'R',
                format!(
                    "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated | ReplaceWith$ {name}"
                ),
                sv(&[
                    (
                        name.as_str(),
                        format!(
                            "DB$ PutCounter | Defined$ Self | CounterType$ {counter} | CounterNum$ Sunburst | ETB$ True"
                        ),
                    ),
                    ("Sunburst", "Count$Converge".into()),
                ]),
            )]
        }

        "Annihilator" => {
            let n = g(0);
            if n.is_empty() {
                return None;
            }
            vec![(
                'T',
                "Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ KwAnnihilator".into(),
                sv(&[(
                    "KwAnnihilator",
                    format!(
                        "DB$ Sacrifice | Defined$ TriggeredDefendingPlayer | SacValid$ Permanent | Amount$ {n}"
                    ),
                )]),
            )]
        }

        _ => return None,
    })
}
