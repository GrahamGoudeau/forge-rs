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
        "Replicate" => vec![(
            'T',
            "Mode$ SpellCast | ValidCard$ Card.Self | CheckSVar$ ReplicateAmount | Secondary$ True | Execute$ KwReplicate"
                .into(),
            sv(&[
                (
                    "KwReplicate",
                    "DB$ CopySpellAbility | Defined$ TriggeredSpellAbility | Amount$ ReplicateAmount | MayChooseTarget$ True"
                        .into(),
                ),
                ("ReplicateAmount", "Count$OptionalKeywordAmount".into()),
            ]),
        )],

        "Spree" => vec![(
            'S',
            "Mode$ RaiseCost | ValidCard$ Card.Self | Type$ Spell | Secondary$ True | Amount$ Spree | EffectZone$ All"
                .into(),
            vec![],
        )],

        "Renown" if !g(0).is_empty() => vec![(
            'T',
            "Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | IsPresent$ Card.Self+!IsRenowned | CombatDamage$ True | Secondary$ True | Execute$ KwRenown"
                .into(),
            sv(&[(
                "KwRenown",
                format!(
                    "DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ {}",
                    g(0)
                ),
            )]),
        )],

        "Strive" if !g(0).is_empty() => vec![(
            'S',
            format!(
                "Mode$ RaiseCost | ValidCard$ Card.Self | Type$ Spell | Amount$ Strive | Cost$ {} | EffectZone$ All",
                g(0)
            ),
            vec![],
        )],

        "Blitz" if !g(0).is_empty() => vec![(
            'S',
            "Mode$ Continuous | Affected$ Card.Self+blitzed+castKeyword | AddKeyword$ Haste | AddTrigger$ Dies | Secondary$ True"
                .into(),
            sv(&[
                (
                    "Dies",
                    "Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self | Execute$ TrigDraw | Secondary$ True"
                        .into(),
                ),
                ("TrigDraw", "DB$ Draw".into()),
            ]),
        )],

        "Job select" => vec![(
            'T',
            "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ KwJobSelect"
                .into(),
            sv(&[
                (
                    "KwJobSelect",
                    "DB$ Token | TokenScript$ c_1_1_hero | TokenOwner$ You | RememberTokens$ True | SubAbility$ KwJobSelectAttach"
                        .into(),
                ),
                (
                    "KwJobSelectAttach",
                    "DB$ Attach | Defined$ Remembered | SubAbility$ KwJobSelectCleanup"
                        .into(),
                ),
                (
                    "KwJobSelectCleanup",
                    "DB$ Cleanup | ClearRemembered$ True".into(),
                ),
            ]),
        )],

        "Specialize" if !g(0).is_empty() => {
            let extra = if g(3).is_empty() {
                String::new()
            } else {
                format!(" | {}", g(3))
            };
            vec![(
                'A',
                format!(
                    "AB$ SetState | Cost$ {} ChooseColor<1> Discard<1/Card.ChosenColor;Card.AssociatedWithChosenColor/card of the chosen color or its associated basic land type> | Mode$ Specialize | SorcerySpeed$ True{}",
                    g(0),
                    extra
                ),
                vec![],
            )]
        }

        "Double team" => vec![(
            'T',
            "Mode$ Attacks | ValidCard$ Card.Self+!token | TriggerZones$ Battlefield | Secondary$ True | Execute$ KwDoubleTeam"
                .into(),
            sv(&[
                (
                    "KwDoubleTeam",
                    "DB$ MakeCard | DefinedName$ Self | Zone$ Hand | RememberMade$ True | Conjure$ True | SubAbility$ KwDoubleTeamPump"
                        .into(),
                ),
                (
                    "KwDoubleTeamPump",
                    "DB$ Pump | RememberObjects$ Self | SubAbility$ KwDoubleTeamAnimate".into(),
                ),
                (
                    "KwDoubleTeamAnimate",
                    "DB$ Animate | Duration$ Perpetual | Defined$ Remembered | RemoveKeywords$ Double team | SubAbility$ KwDoubleTeamCleanup"
                        .into(),
                ),
                (
                    "KwDoubleTeamCleanup",
                    "DB$ Cleanup | ClearRemembered$ True".into(),
                ),
            ]),
        )],

        "Starting intensity" | "Starting" | "Multikicker" | "Double Strike" | "Double" => {
            return None;
        }

        _ => return None,
    })
}
