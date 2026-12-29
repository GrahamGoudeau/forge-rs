use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, _f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");
    let sv = |v: &[(&str, String)]| {
        v.iter()
            .map(|x| (x.0.to_string(), x.1.clone()))
            .collect::<Vec<_>>()
    };

    Some(match k {
        "Amplify" if a.len() == 1 && !g(0).is_empty() => {
            let magnitude = g(0);
            vec![(
                'R',
                "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated | ReplaceWith$ KwAmpReveal".to_string(),
                sv(&[
                    (
                        "KwAmpReveal",
                        "DB$ Reveal | AnyNumber$ True | RevealValid$ Card.YouOwn+sharesCreatureTypeWith+Other+NotDefinedReplacedSimultaneousETB | RememberRevealed$ True | SubAbility$ KwAmpPut".to_string(),
                    ),
                    (
                        "KwAmpPut",
                        "DB$ PutCounter | Defined$ ReplacedCard | CounterType$ P1P1 | CounterNum$ AmpMagnitude | ETB$ True | SubAbility$ KwAmpCleanup".to_string(),
                    ),
                    (
                        "KwAmpCleanup",
                        "DB$ Cleanup | ClearRemembered$ True".to_string(),
                    ),
                    (
                        "AmpMagnitude",
                        format!("SVar$Revealed/Times.{}", magnitude),
                    ),
                    ("Revealed", "Remembered$Amount".to_string()),
                ]),
            )]
        }

        "Compleated" if args.is_empty() => vec![(
            'R',
            "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated | CheckSVar$ PhySpent | SVarCompare$ LT0 | ReplaceWith$ KwCompleated".to_string(),
            sv(&[
                (
                    "KwCompleated",
                    "DB$ PutCounter | Defined$ Self | CounterType$ LOYALTY | ETB$ True | CounterNum$ PhySpent".to_string(),
                ),
                (
                    "PhySpent",
                    "Count$EachPhyrexianPaidWithLife/Negative".to_string(),
                ),
            ]),
        )],

        _ => return None,
    })
}
