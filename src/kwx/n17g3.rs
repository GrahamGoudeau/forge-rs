use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, _f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");
    let sv = |v: &[(&str, String)]| {
        v.iter().map(|x| (x.0.to_string(), x.1.clone())).collect::<Vec<_>>()
    };

    Some(match k {
        "Partner with" => {
            let name = g(0);
            if name.is_empty() {
                return None;
            }
            let name = name.replace(',', ";");
            vec![(
                'T',
                "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ KwPartnerWith"
                    .to_string(),
                sv(&[(
                    "KwPartnerWith",
                    format!(
                        "DB$ ChangeZone | ValidTgts$ Player | Origin$ Library | Destination$ Hand | ChangeType$ Card.named{} | Hidden$ True | Chooser$ Targeted | Optional$ True",
                        name
                    ),
                )]),
            )]
        }
        "Ripple" => {
            let num = g(0);
            if num.is_empty() {
                return None;
            }
            vec![(
                'T',
                "Mode$ SpellCast | ValidCard$ Card.Self | OptionalDecider$ You | Execute$ KwRipplePeek"
                    .to_string(),
                sv(&[
                    (
                        "KwRipplePeek",
                        format!(
                            "DB$ PeekAndReveal | PeekAmount$ {} | RememberRevealed$ True | SubAbility$ KwRipplePlay",
                            num
                        ),
                    ),
                    (
                        "KwRipplePlay",
                        "DB$ Play | Valid$ Card.IsRemembered+sameName | ValidSA$ Spell | ValidZone$ Library | WithoutManaCost$ True | Optional$ True | Amount$ All | SubAbility$ KwRippleBottom"
                            .to_string(),
                    ),
                    (
                        "KwRippleBottom",
                        "DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered | Origin$ Library | Destination$ Library | LibraryPosition$ -1 | SubAbility$ KwRippleCleanup"
                            .to_string(),
                    ),
                    (
                        "KwRippleCleanup",
                        "DB$ Cleanup | ClearRemembered$ True".to_string(),
                    ),
                ]),
            )]
        }
        _ => return None,
    })
}
