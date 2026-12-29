use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    match k {
        "Modular" => {
            let amount = g(0);
            if amount.is_empty()
                || !(amount == "Sunburst" || amount.parse::<u32>().is_ok())
            {
                return None;
            }

            let put = format!(
                "DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | ETB$ True | CounterNum$ {}",
                amount
            );
            let mut etb_svars = vec![("KwModularEtb".to_string(), put)];
            if amount == "Sunburst" {
                etb_svars.push(("Sunburst".to_string(), "Count$Converge".to_string()));
            }

            let death_svars = vec![
                (
                    "KwModularDeath".to_string(),
                    "DB$ PutCounter | ValidTgts$ Artifact.Creature | TgtPrompt$ Select target artifact creature | CounterType$ P1P1 | CounterNum$ ModularX".to_string(),
                ),
                (
                    "ModularX".to_string(),
                    "TriggeredCard$CardCounters.P1P1".to_string(),
                ),
            ];

            Some(vec![
                (
                    'R',
                    "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | Secondary$ True | ReplacementResult$ Updated | ReplaceWith$ KwModularEtb".to_string(),
                    etb_svars,
                ),
                (
                    'T',
                    "Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Battlefield | Destination$ Graveyard | OptionalDecider$ TriggeredCardController | Secondary$ True | Execute$ KwModularDeath".to_string(),
                    death_svars,
                ),
            ])
        }

        "Bloodthirst" => {
            let n = g(0);
            if n.is_empty() || !(n == "X" || n.parse::<u32>().is_ok()) {
                return None;
            }

            let put = format!(
                "DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | ETB$ True | CounterNum$ {}",
                n
            );
            let mut svars = vec![("KwBloodthirstEtb".to_string(), put)];
            if n == "X" {
                svars.push(("X".to_string(), "Count$BloodthirstAmount".to_string()));
            }

            Some(vec![(
                'R',
                "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | Secondary$ True | ReplacementResult$ Updated | Bloodthirst$ True | ReplaceWith$ KwBloodthirstEtb".to_string(),
                svars,
            )])
        }

        "Myriad" => {
            let copy = "DB$ CopyPermanent | Defined$ Self | TokenTapped$ True | OptionalForEach$ True | TokenAttacking$ RememberedPlayer & Valid Planeswalker.ControlledBy Remembered| ForEach$ OppNonDefendingPlayer | AtEOT$ ExileCombat | CleanupForEach$ True";
            Some(vec![(
                'T',
                "Mode$ Attacks | ValidCard$ Card.Self | Secondary$ True | Execute$ KwMyriad".to_string(),
                vec![("KwMyriad".to_string(), copy.to_string())],
            )])
        }

        "Visit" => {
            let svar = g(0);
            if svar.is_empty() {
                return None;
            }
            Some(vec![(
                'T',
                format!(
                    "Mode$ VisitAttraction | TriggerZones$ Battlefield | ValidCard$ Card.Self | Execute$ {}",
                    svar
                ),
                vec![],
            )])
        }

        "Bargain" => None,

        "Dash" => {
            if g(0).is_empty() {
                return None;
            }
            Some(vec![(
                'S',
                "Mode$ Continuous | Affected$ Card.Self+dashed+castKeyword | AddKeyword$ Haste".to_string(),
                vec![],
            )])
        }

        "Vanishing" => {
            let n = g(0);
            if n.is_empty() {
                return None;
            }

            let put = format!(
                "DB$ PutCounter | Defined$ Self | CounterType$ TIME | ETB$ True | CounterNum$ {}",
                n
            );

            Some(vec![
                (
                    'R',
                    "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | Secondary$ True | ReplacementResult$ Updated | ReplaceWith$ KwVanishingEtb".to_string(),
                    vec![("KwVanishingEtb".to_string(), put)],
                ),
                (
                    'T',
                    "Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | IsPresent$ Card.Self+counters_GE1_TIME | Secondary$ True | Execute$ KwVanishingUpkeep".to_string(),
                    vec![(
                        "KwVanishingUpkeep".to_string(),
                        "DB$ RemoveCounter | Defined$ Self | CounterType$ TIME | CounterNum$ 1".to_string(),
                    )],
                ),
                (
                    'T',
                    "Mode$ CounterRemoved | TriggerZones$ Battlefield | ValidCard$ Card.Self | NewCounterAmount$ 0 | CounterType$ TIME | Secondary$ True | Execute$ KwVanishingSac".to_string(),
                    vec![(
                        "KwVanishingSac".to_string(),
                        "DB$ Sacrifice | SacValid$ Self".to_string(),
                    )],
                ),
            ])
        }

        "Offspring" => {
            if g(0).is_empty() {
                return None;
            }

            let copy = "DB$ CopyPermanent | Defined$ TriggeredCardLKICopy | SetPower$ 1 | SetToughness$ 1";
            Some(vec![(
                'T',
                "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | CheckSVar$ Offspring | Secondary$ True | Execute$ KwOffspring".to_string(),
                vec![
                    ("Offspring".to_string(), "Count$OptionalKeywordAmount".to_string()),
                    ("KwOffspring".to_string(), copy.to_string()),
                ],
            )])
        }

        "Prototype" => None,

        "Reconfigure" => {
            let cost = g(0);
            if cost.is_empty() {
                return None;
            }

            let extra = if a.len() > 1 && !g(1).is_empty() {
                format!(" | AlternateCost$ {}", g(1))
            } else {
                String::new()
            };

            let both = format!(
                "| Cost$ {} | SorcerySpeed$ True | PrecostDesc$ Reconfigure | Secondary$ True{}",
                cost, extra
            );

            let attach = format!(
                "AB$ Attach | ValidTgts$ Creature.YouCtrl+Other | TgtPrompt$ Select target creature you control | AILogic$ Pump | SpellDescription$ Attach {}",
                both
            );
            let unattach = format!(
                "AB$ Unattach | Defined$ Self | SpellDescription$ Unattach | IsPresent$ Card.Self+AttachedTo Creature{}",
                both
            );

            Some(vec![
                ('A', attach, vec![]),
                ('A', unattach, vec![]),
            ])
        }

        _ => None,
    }
}
