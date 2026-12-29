use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");
    let sv = |v: &[(&str, String)]| {
        v.iter().map(|x| (x.0.to_string(), x.1.clone())).collect::<Vec<_>>()
    };

    Some(match k {
        "Battle cry" => {
            if !args.is_empty() {
                return None;
            }
            vec![(
                'T',
                "Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ KwBattleCry"
                    .into(),
                sv(&[(
                    "KwBattleCry",
                    "DB$ PumpAll | ValidCards$ Creature.attacking+Other | NumAtt$ 1".into(),
                )]),
            )]
        }
        "Champion" => {
            if g(0).is_empty() {
                return None;
            }
            let change_type = g(0)
                .split(',')
                .map(|v| format!("{}.YouCtrl+Other", v))
                .collect::<Vec<_>>()
                .join(",");

            vec![
                (
                    'T',
                    "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ KwChampionExile"
                        .into(),
                    sv(&[
                        (
                            "KwChampionExile",
                            format!(
                                "DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | RememberChanged$ True | Champion$ True | Hidden$ True | Optional$ True | ChangeType$ {} | SubAbility$ KwChampionSac",
                                change_type
                            ),
                        ),
                        (
                            "KwChampionSac",
                            "DB$ Sacrifice | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ EQ0"
                                .into(),
                        ),
                    ]),
                ),
                (
                    'T',
                    "Mode$ ChangesZone | Origin$ Battlefield | ValidCard$ Card.Self | Secondary$ True | Execute$ KwChampionReturn"
                        .into(),
                    sv(&[
                        (
                            "KwChampionReturn",
                            "DB$ ChangeZone | Defined$ Remembered | Origin$ Exile | Destination$ Battlefield | SubAbility$ KwChampionCleanup"
                                .into(),
                        ),
                        (
                            "KwChampionCleanup",
                            "DB$ Cleanup | ClearRemembered$ True".into(),
                        ),
                    ]),
                ),
            ]
        }
        _ => return None,
    })
}
