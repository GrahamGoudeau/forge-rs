use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");
    let sv = |v: &[(&str, String)]| {
        v.iter()
            .map(|x| (x.0.to_string(), x.1.clone()))
            .collect::<Vec<_>>()
    };

    Some(match k {
        "Affinity" => {
            let t = g(0);
            if t.is_empty() {
                return None;
            }
            let plus = if t.contains('.') { "+" } else { "." };
            vec![(
                'S',
                "Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ AffinityX | EffectZone$ All"
                    .into(),
                sv(&[("AffinityX", format!("Count$Valid {}{}YouCtrl", t, plus))]),
            )]
        }

        "Afflict" => {
            let n = g(0);
            if n.is_empty() {
                return None;
            }
            vec![(
                'T',
                "Mode$ AttackerBlocked | ValidCard$ Card.Self | TriggerZones$ Battlefield | ValidBlocker$ Creature | Execute$ KwAfflict".into(),
                sv(&[(
                    "KwAfflict",
                    format!("DB$ LoseLife | Defined$ TriggeredDefendingPlayer | LifeAmount$ {}", n),
                )]),
            )]
        }

        "Afterlife" => {
            let n = g(0);
            if n.is_empty() {
                return None;
            }
            vec![(
                'T',
                "Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self | Execute$ KwAfterlife".into(),
                sv(&[(
                    "KwAfterlife",
                    format!(
                        "DB$ Token | TokenAmount$ {} | TokenScript$ wb_1_1_spirit_flying",
                        n
                    ),
                )]),
            )]
        }

        "Annihilator" => {
            let n = g(0);
            if n.is_empty() {
                return None;
            }
            vec![(
                'T',
                "Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ KwAnnihilator".into(),
                sv(&[(
                    "KwAnnihilator",
                    format!(
                        "DB$ Sacrifice | Defined$ TriggeredDefendingPlayer | SacValid$ Permanent | Amount$ {}",
                        n
                    ),
                )]),
            )]
        }

        "Beam me up" | "Beam" => vec![(
            'R',
            "Event$ Moved | ValidCard$ Card.Self | Origin$ Stack | ExcludeDestination$ Exile | ValidStackSa$ Spell.BeamMeUp+castKeyword | ReplaceWith$ KwBeamMeUp".into(),
            sv(&[(
                "KwBeamMeUp",
                "DB$ ChangeZone | Defined$ Self | Origin$ Stack | Destination$ Exile".into(),
            )]),
        )],

        _ => return None,
    })
}
