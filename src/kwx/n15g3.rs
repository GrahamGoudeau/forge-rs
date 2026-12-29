use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    match k {
        "Partner with" if !g(0).is_empty() => {
            let names = g(0).replace(',', ";");
            Some(vec![
                (
                    'T',
                    "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ KwPartnerWith"
                        .to_string(),
                    vec![
                        (
                            "KwPartnerWith".to_string(),
                            format!(
                                "DB$ ChangeZone | ValidTgts$ Player | Origin$ Library | Destination$ Hand | ChangeType$ Card.named{} | Hidden$ True | Chooser$ Targeted | Optional$ True",
                                names
                            ),
                        ),
                    ],
                ),
            ])
        }
        "Provoke" if args.is_empty() => Some(vec![
            (
                'T',
                "Mode$ Attacks | ValidCard$ Card.Self | OptionalDecider$ You | Execute$ KwProvokeBlock"
                    .to_string(),
                vec![
                    (
                        "KwProvokeBlock".to_string(),
                        "DB$ MustBlock | Duration$ UntilEndOfCombat | ValidTgts$ Creature.ControlledBy TriggeredDefendingPlayer | SubAbility$ KwProvokeUntap"
                            .to_string(),
                    ),
                    (
                        "KwProvokeUntap".to_string(),
                        "DB$ Untap | Defined$ Targeted".to_string(),
                    ),
                ],
            ),
        ]),
        "Recover" if !g(0).is_empty() => {
            let cost = g(0);
            let trigger_object = if f.types.contains("Creature") {
                "Creature.Other+YouOwn"
            } else {
                "Creature.YouOwn"
            };
            Some(vec![
                (
                    'T',
                    format!(
                        "Mode$ ChangesZone | ValidCard$ {} | Origin$ Battlefield | Destination$ Graveyard | TriggerZones$ Graveyard | Execute$ KwRecoverChange",
                        trigger_object
                    ),
                    vec![
                        (
                            "KwRecoverChange".to_string(),
                            format!(
                                "DB$ ChangeZone | Defined$ Self | Origin$ Graveyard | Destination$ Hand | UnlessCost$ {} | UnlessPayer$ You | UnlessSwitched$ True | UnlessResolveSubs$ WhenNotPaid | SubAbility$ KwRecoverExile",
                                cost
                            ),
                        ),
                        (
                            "KwRecoverExile".to_string(),
                            "DB$ ChangeZone | Defined$ Self | Origin$ Graveyard | Destination$ Exile"
                                .to_string(),
                        ),
                    ],
                ),
            ])
        }
        _ => None,
    }
}
