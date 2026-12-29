use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    Some(match k {
        "Afterlife" if a.len() == 1 && !g(0).is_empty() && g(0).chars().all(|c| c.is_ascii_digit()) => {
            let n = g(0);
            vec![(
                'T',
                "Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self | Secondary$ True | Execute$ KwAfterlife".into(),
                vec![(
                    "KwAfterlife".into(),
                    format!("DB$ Token | TokenAmount$ {} | TokenScript$ wb_1_1_spirit_flying", n),
                )],
            )]
        }
        _ if k.starts_with("All creatures able to block ") => vec![(
            'S',
            format!("Mode$ MustBlock | ValidCreature$ Creature | MustBlock$ Card.Self | Description$ {}", k),
            vec![],
        )],
        _ => return None,
    })
}
