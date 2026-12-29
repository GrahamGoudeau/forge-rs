use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    Some(match k {
        "Escalate" if !g(0).is_empty() => vec![(
            'S',
            format!(
                "Mode$ RaiseCost | ValidCard$ Card.Self | Type$ Spell | Amount$ Escalate | Cost$ {} | EffectZone$ All",
                g(0)
            ),
            vec![],
        )],
        "Ingest" if args.is_empty() => vec![(
            'T',
            "Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | TriggerZones$ Battlefield | Execute$ KwIngest".into(),
            vec![(
                "KwIngest".into(),
                "DB$ Dig | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | Defined$ TriggeredTarget".into(),
            )],
        )],
        "MayFlashCost" if !g(0).is_empty() => vec![(
            'S',
            format!(
                "Mode$ CastWithFlash | ValidCard$ Card.Self | Cost$ {} | EffectZone$ All",
                g(0)
            ),
            vec![],
        )],
        _ => return None,
    })
}
