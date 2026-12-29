use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    match k {
        "Afflict" => {
            let n = args.split(':').next().unwrap_or("");
            if n.is_empty() {
                return None;
            }
            Some(vec![(
                'T',
                "Mode$ AttackerBlocked | ValidCard$ Card.Self | TriggerZones$ Battlefield | ValidBlocker$ Creature | Execute$ KwAfflict".to_string(),
                vec![(
                    "KwAfflict".to_string(),
                    format!("DB$ LoseLife | Defined$ TriggeredDefendingPlayer | LifeAmount$ {}", n),
                )],
            )])
        }
        "Conspire" if args.is_empty() => Some(vec![(
            'T',
            "Mode$ SpellCast | ValidCard$ Card.Self | CheckSVar$ Conspire | TriggerZones$ Stack | Execute$ KwConspire".to_string(),
            vec![
                ("Conspire".to_string(), "Count$OptionalKeywordAmount".to_string()),
                (
                    "KwConspire".to_string(),
                    "DB$ CopySpellAbility | Defined$ TriggeredSpellAbility | MayChooseTarget$ True".to_string(),
                ),
            ],
        )]),
        _ => None,
    }
}
