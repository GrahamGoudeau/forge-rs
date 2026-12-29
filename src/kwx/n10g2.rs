use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");
    let sv = |v: &[(&str, String)]| {
        v.iter()
            .map(|x| (x.0.to_string(), x.1.clone()))
            .collect::<Vec<(String, String)>>()
    };

    Some(match k {
        "Dredge" if !g(0).is_empty() => {
            let n = g(0);
            vec![
                (
                    'R',
                    format!(
                        "Event$ Draw | ActiveZones$ Graveyard | ValidPlayer$ You | Optional$ True | CheckSVar$ DredgeCheckLib | SVarCompare$ GE{} | ReplaceWith$ KwDredgeMill",
                        n
                    ),
                    sv(&[
                        ("DredgeCheckLib", "Count$ValidLibrary Card.YouOwn".into()),
                        (
                            "KwDredgeMill",
                            format!(
                                "DB$ Mill | Defined$ You | NumCards$ {} | SubAbility$ KwDredgeMove",
                                n
                            ),
                        ),
                        (
                            "KwDredgeMove",
                            "DB$ ChangeZone | Origin$ Graveyard | Destination$ Hand | Defined$ Self"
                                .into(),
                        ),
                    ]),
                ),
            ]
        }
        "Graft" if !g(0).is_empty() => {
            let n = g(0);
            let mut move_counter =
                "DB$ MoveCounter | Source$ Self | Defined$ TriggeredCardLKICopy | CounterType$ P1P1 | CounterNum$ 1"
                    .to_string();
            if let Some(ai) = f.svars.get("AIGraftPreference") {
                move_counter.push_str(" | AILogic$ ");
                move_counter.push_str(ai);
            }
            vec![
                (
                    'R',
                    "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated | ReplaceWith$ KwGraftCounter"
                        .into(),
                    sv(&[(
                        "KwGraftCounter",
                        format!(
                            "DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | ETB$ True | CounterNum$ {}",
                            n
                        ),
                    )]),
                ),
                (
                    'T',
                    "Mode$ ChangesZone | ValidCard$ Creature.Other | Origin$ Any | Destination$ Battlefield | TriggerZones$ Battlefield | OptionalDecider$ You | IsPresent$ Card.Self+counters_GE1_P1P1 | Execute$ KwGraftMove"
                        .into(),
                    sv(&[("KwGraftMove", move_counter)]),
                ),
            ]
        }
        "Hexproof" if args.is_empty() => vec![
            (
                'S',
                "Mode$ CantTarget | ValidTarget$ Card.Self | Activator$ Opponent".into(),
                vec![],
            ),
        ],
        "Jump-start" if args.is_empty() => vec![
            (
                'R',
                "Event$ Moved | ValidCard$ Card.Self | Origin$ Stack | ExcludeDestination$ Exile | ValidStackSa$ Spell.Jumpstart | ReplaceWith$ KwJumpstartExile"
                    .into(),
                sv(&[(
                    "KwJumpstartExile",
                    "DB$ ChangeZone | Defined$ Self | Origin$ Stack | Destination$ Exile".into(),
                )]),
            ),
        ],
        _ => return None,
    })
}
