use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _f = f;
    let a: Vec<&str> = args.split(':').collect();

    Some(match k {
        "Hidden agenda" => vec![(
            'A',
            "ST$ SetState | Cost$ 0 | PresentDefined$ Self | IsPresent$ Card.faceDown+inZoneCommand | ActivationZone$ Command | Secondary$ True | Mode$ TurnFaceUp | SpellDescription$ Reveal this Hidden Agenda at any time.".to_string(),
            vec![],
        )],
        "Hidden" if args.trim() == "agenda" => vec![(
            'A',
            "ST$ SetState | Cost$ 0 | PresentDefined$ Self | IsPresent$ Card.faceDown+inZoneCommand | ActivationZone$ Command | Secondary$ True | Mode$ TurnFaceUp | SpellDescription$ Reveal this Hidden Agenda at any time.".to_string(),
            vec![],
        )],
        "Impending"
            if a.len() >= 2 && !a[0].trim().is_empty() && !a[1].trim().is_empty() =>
        {
            let amount = a[0].trim();
            vec![
                (
                    'T',
                    "Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | IsPresent$ Card.Self+impended+counters_GE1_TIME | Execute$ KwImpendingRemove".to_string(),
                    vec![(
                        "KwImpendingRemove".to_string(),
                        "DB$ RemoveCounter | Defined$ Self | CounterType$ TIME | CounterNum$ 1".to_string(),
                    )],
                ),
                (
                    'R',
                    "Event$ Moved | ValidCard$ Card.Self+impended | Destination$ Battlefield | ReplacementResult$ Updated | ReplaceWith$ KwImpendingEtb".to_string(),
                    vec![(
                        "KwImpendingEtb".to_string(),
                        format!(
                            "DB$ PutCounter | Defined$ ReplacedCard | CounterType$ TIME | CounterNum$ {} | ETB$ True",
                            amount
                        ),
                    )],
                ),
                (
                    'S',
                    "Mode$ Continuous | Affected$ Card.Self+impended+counters_GE1_TIME | RemoveType$ Creature".to_string(),
                    vec![],
                ),
            ]
        }
        _ => return None,
    })
}
