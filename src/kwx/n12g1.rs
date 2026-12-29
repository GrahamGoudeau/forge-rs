use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();

    Some(match k {
        "Affinity" if a.len() == 1 && !a[0].is_empty() => {
            let t = a[0];
            let sep = if t.contains('.') { "+" } else { "." };
            vec![(
                'S',
                "Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ AffinityX | EffectZone$ All"
                    .to_string(),
                vec![(
                    "AffinityX".to_string(),
                    format!("Count$Valid {}{}YouCtrl", t, sep),
                )],
            )]
        }

        "Afflict" if a.len() == 1 && !a[0].is_empty() => {
            let n = a[0];
            vec![(
                'T',
                "Mode$ AttackerBlocked | ValidCard$ Card.Self | TriggerZones$ Battlefield | ValidBlocker$ Creature | Secondary$ True | Execute$ KwAfflict"
                    .to_string(),
                vec![(
                    "KwAfflict".to_string(),
                    format!(
                        "DB$ LoseLife | Defined$ TriggeredDefendingPlayer | LifeAmount$ {}",
                        n
                    ),
                )],
            )]
        }

        "Conspire" if args.is_empty() => {
            vec![(
                'T',
                "Mode$ SpellCast | ValidCard$ Card.Self | CheckSVar$ Conspire | TriggerZones$ Stack | Secondary$ True | Execute$ KwConspireCopy"
                    .to_string(),
                vec![
                    (
                        "Conspire".to_string(),
                        "Count$OptionalKeywordAmount".to_string(),
                    ),
                    (
                        "KwConspireCopy".to_string(),
                        "DB$ CopySpellAbility | Defined$ TriggeredSpellAbility | MayChooseTarget$ True"
                            .to_string(),
                    ),
                ],
            )]
        }

        _ => return None,
    })
}
