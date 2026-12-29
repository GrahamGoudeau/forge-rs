use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, _f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    Some(match k {
        "Saddle" if !g(0).is_empty() => vec![(
            'A',
            format!(
                "AB$ AlterAttribute | Cost$ tapXType<Any/Creature.Other+withTotalPowerGE{}> | Attributes$ Saddle | Defined$ Self | SorcerySpeed$ True",
                g(0)
            ),
            vec![],
        )],
        "Firebending" if !g(0).is_empty() => vec![(
            'T',
            "Mode$ Attacks | ValidCard$ Card.Self | Execute$ KwFirebending".into(),
            vec![(
                "KwFirebending".into(),
                format!(
                    "DB$ Mana | Defined$ You | CombatMana$ True | Produced$ R | Amount$ {}",
                    g(0)
                ),
            )],
        )],
        _ => return None,
    })
}
