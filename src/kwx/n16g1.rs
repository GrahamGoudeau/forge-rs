use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;

    match k {
        "Demonstrate" if args.is_empty() => {
            let svars = vec![
                (
                    "KwDemonstrateYouCopy".to_string(),
                    "DB$ CopySpellAbility | Defined$ TriggeredSpellAbility | MayChooseTarget$ True | Optional$ True | RememberCopies$ True | IgnoreFreeze$ True | SubAbility$ KwDemonstrateChooseOpp".to_string(),
                ),
                (
                    "KwDemonstrateChooseOpp".to_string(),
                    "DB$ ChoosePlayer | Defined$ You | Choices$ Player.Opponent | ConditionDefined$ Remembered | ConditionPresent$ Spell | SubAbility$ KwDemonstrateOppCopy".to_string(),
                ),
                (
                    "KwDemonstrateOppCopy".to_string(),
                    "DB$ CopySpellAbility | Controller$ ChosenPlayer | Defined$ TriggeredSpellAbility | MayChooseTarget$ True | ConditionDefined$ Remembered | ConditionPresent$ Spell | SubAbility$ KwDemonstrateCleanup".to_string(),
                ),
                (
                    "KwDemonstrateCleanup".to_string(),
                    "DB$ Cleanup | ClearRemembered$ True | ClearChosenPlayer$ True".to_string(),
                ),
            ];

            Some(vec![(
                'T',
                "Mode$ SpellCast | ValidCard$ Card.Self | TriggerZones$ Stack | Execute$ KwDemonstrateYouCopy".to_string(),
                svars,
            )])
        }
        _ => None,
    }
}
