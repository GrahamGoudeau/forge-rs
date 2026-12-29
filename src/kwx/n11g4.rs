use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let sv = |v: &[(&str, String)]| {
        v.iter()
            .map(|x| (x.0.to_string(), x.1.clone()))
            .collect::<Vec<_>>()
    };

    match k {
        "Ravenous" if args.is_empty() => Some(vec![
            (
                'T',
                "Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Any | Destination$ Battlefield | CheckSVar$ Count$xPaid | SVarCompare$ GE5 | Execute$ KwRavenousDraw".into(),
                sv(&[("KwRavenousDraw", "DB$ Draw".into())]),
            ),
            (
                'R',
                "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated | ReplaceWith$ KwRavenousCounter".into(),
                sv(&[
                    (
                        "KwRavenousCounter",
                        "DB$ PutCounter | CounterType$ P1P1 | ETB$ True | CounterNum$ X".into(),
                    ),
                    ("X", "Count$xPaid".into()),
                ]),
            ),
        ]),
        _ => None,
    }
}
