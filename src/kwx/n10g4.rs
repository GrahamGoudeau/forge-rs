use crate::{keywords::Line, script::Face};

fn is_permanent(f: &Face) -> bool {
    f.types.split_whitespace().any(|t| {
        matches!(
            t,
            "Artifact" | "Creature" | "Enchantment" | "Land" | "Planeswalker" | "Battle"
        )
    })
}

pub fn expand(k: &str, _args: &str, f: &Face) -> Option<Vec<Line>> {
    match k {
        "Suspend" => {
            let mut lines = Vec::new();

            lines.push((
                'T',
                "Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Exile | IsPresent$ Card.Self+suspended | PresentZone$ Exile | Execute$ KwSuspendRemove".to_string(),
                vec![(
                    "KwSuspendRemove".to_string(),
                    "DB$ RemoveCounter | Defined$ Self | CounterType$ TIME | CounterNum$ 1".to_string(),
                )],
            ));

            if is_permanent(f) {
                lines.push((
                    'T',
                    "Mode$ CounterRemoved | TriggerZones$ Exile | ValidCard$ Card.Self | CounterType$ TIME | NewCounterAmount$ 0 | Execute$ KwSuspendPlay".to_string(),
                    vec![
                        (
                            "KwSuspendPlay".to_string(),
                            "DB$ Play | Defined$ Self | WithoutManaCost$ True | Optional$ True | RememberPlayed$ True | SubAbility$ KwSuspendPump".to_string(),
                        ),
                        (
                            "KwSuspendPump".to_string(),
                            "DB$ Pump | Defined$ Remembered | KW$ Haste | PumpZone$ Stack | ConditionDefined$ Remembered | ConditionPresent$ Creature | Duration$ UntilLoseControlOfHost | SubAbility$ KwSuspendCleanup".to_string(),
                        ),
                        (
                            "KwSuspendCleanup".to_string(),
                            "DB$ Cleanup | ClearRemembered$ True".to_string(),
                        ),
                    ],
                ));
            } else {
                lines.push((
                    'T',
                    "Mode$ CounterRemoved | TriggerZones$ Exile | ValidCard$ Card.Self | CounterType$ TIME | NewCounterAmount$ 0 | Execute$ KwSuspendPlay".to_string(),
                    vec![(
                        "KwSuspendPlay".to_string(),
                        "DB$ Play | Defined$ Self | WithoutManaCost$ True | Optional$ True".to_string(),
                    )],
                ));
            }

            Some(lines)
        }
        _ => None,
    }
}
