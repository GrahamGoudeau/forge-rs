use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();

    Some(match k {
        "MayFlashSac" => {
            let trigger = "Mode$ SpellCast | ValidCard$ Card.Self | ValidSA$ Spell.MayPlaySource | Static$ True | Secondary$ True | Execute$ KwMayFlashSacDelayed".to_string();
            let delayed = "DB$ DelayedTrigger | Mode$ Phase | Phase$ Cleanup | RememberObjects$ Self | Execute$ KwMayFlashSacSac".to_string();
            let sac = "DB$ SacrificeAll | Defined$ DelayTriggerRememberedLKI".to_string();
            let stat = "Mode$ Continuous | EffectZone$ All | Affected$ Card.Self | Secondary$ True | MayPlay$ True | MayPlayDontGrantZonePermissions$ True | MayPlayNotSorcerySpeed$ True | MayPlayWithFlash$ True | MayPlayText$ Sacrifice at the next cleanup step | AffectedZone$ Exile,Graveyard,Hand,Library,Stack".to_string();

            vec![
                (
                    'T',
                    trigger,
                    vec![
                        ("KwMayFlashSacDelayed".to_string(), delayed),
                        ("KwMayFlashSacSac".to_string(), sac),
                    ],
                ),
                ('S', stat, vec![]),
            ]
        }

        "Partner with" => {
            let partner = a.first().copied().unwrap_or("").trim();
            if partner.is_empty() {
                return None;
            }
            let trigger = "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Secondary$ True | Execute$ KwPartnerWith".to_string();
            let effect = format!(
                "DB$ ChangeZone | ValidTgts$ Player | Origin$ Library | Destination$ Hand | ChangeType$ Card.named{} | Hidden$ True | Chooser$ Targeted | Optional$ True",
                partner.replace(',', ";")
            );
            vec![(
                'T',
                trigger,
                vec![("KwPartnerWith".to_string(), effect)],
            )]
        }

        "Read ahead" => {
            let replacement = "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | Secondary$ True | ReplacementResult$ Updated | ReplaceWith$ KwReadAheadCounter".to_string();
            let put_counter = "DB$ PutCounter | Defined$ Self | CounterType$ LORE | ETB$ True | UpTo$ True | UpToMin$ 1 | CounterNum$ FinalChapterNr".to_string();
            let final_chapter = "Count$FinalChapterNr".to_string();
            let stat = "Mode$ DisableTriggers | ValidCard$ Card.Self+ThisTurnEntered | ValidTrigger$ Triggered.ChapterNotLore | Secondary$ True".to_string();

            vec![
                (
                    'R',
                    replacement,
                    vec![
                        ("KwReadAheadCounter".to_string(), put_counter),
                        ("FinalChapterNr".to_string(), final_chapter),
                    ],
                ),
                ('S', stat, vec![]),
            ]
        }

        _ => return None,
    })
}
