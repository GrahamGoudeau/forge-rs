use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    Some(match k {
        "Tribute" if !g(0).is_empty() => {
            let n = g(0);
            let key = format!("KwTribute{n}");
            let put = format!(
                "DB$ PutCounter | Defined$ ReplacedCard | CounterType$ P1P1 | CounterNum$ {n} | ETB$ True"
            );
            vec![
                (
                    'T',
                    "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self+notTributed | Execute$ TrigNotTribute"
                        .into(),
                    vec![],
                ),
                (
                    'R',
                    format!(
                        "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated | ReplaceWith$ {key}"
                    ),
                    vec![(key, put)],
                ),
            ]
        }
        _ => return None,
    })
}
