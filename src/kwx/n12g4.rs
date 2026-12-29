use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    Some(match k {
        "Tribute" => {
            let amount = g(0);
            if amount.is_empty() {
                return None;
            }

            let put_counter_svar = format!("KwTribute{}", amount);
            let put_counter = format!(
                "DB$ PutCounter | Defined$ ReplacedCard | CounterType$ P1P1 | CounterNum$ {} | ETB$ True",
                amount
            );

            vec![
                (
                    'R',
                    format!(
                        "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | ReplacementResult$ Updated | ReplaceWith$ {}",
                        put_counter_svar
                    ),
                    vec![(put_counter_svar, put_counter)],
                ),
                (
                    'T',
                    "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self+notTributed | Execute$ TrigNotTribute".to_string(),
                    vec![],
                ),
            ]
        }
        _ => return None,
    })
}
