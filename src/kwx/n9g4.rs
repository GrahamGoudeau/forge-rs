use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, _f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();

    match k {
        "Transmute" => {
            if a.len() != 1 || a[0].is_empty() {
                return None;
            }
            let cost = a[0];
            Some(vec![(
                'A',
                format!(
                    "AB$ ChangeZone | Cost$ {} Discard<1/CARDNAME> | ActivationZone$ Hand | Origin$ Library | Destination$ Hand | ChangeType$ Card.cmcEQTransmuteX | SorcerySpeed$ True",
                    cost
                ),
                vec![("TransmuteX".to_string(), "Count$CardManaCost".to_string())],
            )])
        }
        "Unleash" => {
            if !args.is_empty() {
                return None;
            }
            Some(vec![
                (
                    'R',
                    "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated | Optional$ True | ReplaceWith$ KwUnleashPutCounter".to_string(),
                    vec![(
                        "KwUnleashPutCounter".to_string(),
                        "DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | ETB$ True | CounterNum$ 1".to_string(),
                    )],
                ),
                (
                    'S',
                    "Mode$ CantBlock | ValidCard$ Creature.Self+counters_GE1_P1P1".to_string(),
                    vec![],
                ),
            ])
        }
        _ => None,
    }
}
