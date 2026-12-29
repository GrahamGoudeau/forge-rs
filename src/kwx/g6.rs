use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");
    Some(match k {
        "Backup" if !g(0).is_empty() && !g(1).is_empty() => {
            let magnitude = g(0);
            let backup_var = f.svars.get(g(1))?.clone();
            let put_counter = format!(
                "DB$ PutCounter | ValidTgts$ Creature | CounterNum$ {} | CounterType$ P1P1 | SubAbility$ KwBackupSub",
                magnitude
            );
            let add_ability = format!(
                "{} | ConditionDefined$ Targeted | ConditionPresent$ Card.Other | Defined$ Targeted",
                backup_var
            );
            vec![(
                'T',
                "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Secondary$ True | Execute$ KwBackup".to_string(),
                vec![
                    ("KwBackup".to_string(), put_counter),
                    ("KwBackupSub".to_string(), add_ability),
                ],
            )]
        }
        "Encore" if !g(0).is_empty() => {
            let cost = g(0);
            let extra = if g(1).is_empty() {
                String::new()
            } else {
                format!(" | {}", g(1))
            };
            let main = format!(
                "AB$ CopyPermanent | Cost$ {} ExileFromGrave<1/CARDNAME> | ActivationZone$ Graveyard | SorcerySpeed$ True | Defined$ Self | PumpKeywords$ Haste | RememberTokens$ True | ForEach$ Opponent | AtEOT$ Sacrifice{} | SubAbility$ KwEncoreRepeat",
                cost, extra
            );
            let repeat = "DB$ RepeatEach | DefinedCards$ Remembered | UseImprinted$ True | RepeatSubAbility$ KwEncoreEffect".to_string();
            let effect = "DB$ Effect | RememberObjects$ Imprinted & ImprintedRemembered | ExileOnMoved$ Battlefield | StaticAbilities$ KwEncoreAttack | SubAbility$ KwEncoreCleanup".to_string();
            let attack = "Mode$ MustAttack | ValidCreature$ Card.IsRemembered | MustAttack$ RememberedPlayer".to_string();
            let cleanup = "DB$ Cleanup | Defined$ Imprinted | ForgetDefined$ Remembered".to_string();
            vec![(
                'A',
                main,
                vec![
                    ("KwEncoreRepeat".to_string(), repeat),
                    ("KwEncoreEffect".to_string(), effect),
                    ("KwEncoreAttack".to_string(), attack),
                    ("KwEncoreCleanup".to_string(), cleanup),
                ],
            )]
        }
        "Level up" if !g(0).is_empty() => vec![(
            'A',
            format!(
                "AB$ PutCounter | Cost$ {} | SorcerySpeed$ True | Secondary$ True | CounterType$ LEVEL",
                g(0)
            ),
            vec![],
        )],
        "Soulshift" if !g(0).is_empty() => vec![(
            'T',
            "Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | Secondary$ True | OptionalDecider$ You | ValidCard$ Card.Self | Execute$ KwSoulshift".to_string(),
            vec![(
                "KwSoulshift".to_string(),
                format!(
                    "DB$ ChangeZone | Origin$ Graveyard | Destination$ Hand | ValidTgts$ Spirit.YouOwn+cmcLE{}",
                    g(0)
                ),
            )],
        )],
        "Devour" if !g(0).is_empty() => {
            let amount = g(0);
            let valid = if g(1).is_empty() { "Creature" } else { g(1) };
            let sac = format!(
                "DB$ Sacrifice | Defined$ You | Amount$ DevourSacX | RememberSacrificed$ True | Optional$ True | SacValid$ {}.Other | SubAbility$ KwDevourCounter",
                valid
            );
            let sac_x = format!("Count$Valid {}.YouCtrl+Other", valid);
            let counter = "DB$ PutCounter | ETB$ True | Defined$ Self | CounterType$ P1P1 | CounterNum$ DevourX | SubAbility$ KwDevourCleanup".to_string();
            let devour_x = format!("Count$RememberedSize/Times.{}", amount);
            let cleanup = "DB$ Cleanup | ClearRemembered$ True".to_string();
            vec![(
                'R',
                "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated | ReplaceWith$ KwDevourSac".to_string(),
                vec![
                    ("KwDevourSac".to_string(), sac),
                    ("DevourSacX".to_string(), sac_x),
                    ("KwDevourCounter".to_string(), counter),
                    ("DevourX".to_string(), devour_x),
                    ("KwDevourCleanup".to_string(), cleanup),
                ],
            )]
        }
        "Craft" if !g(0).is_empty() => vec![(
            'A',
            format!(
                "AB$ ChangeZone | Cost$ Exile<1/CARDNAME> {} | Origin$ Exile | Destination$ Battlefield | Transformed$ True | Defined$ CorrectedSelf | XAnnounceTitle$ Craft | SorcerySpeed$ True",
                g(0)
            ),
            vec![],
        )],
        _ => return None,
    })
}
