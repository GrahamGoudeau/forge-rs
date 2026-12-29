use crate::{keywords::Line, script::Face};

fn is_permanent(types: &str) -> bool {
    types
        .split(|c: char| !c.is_ascii_alphabetic())
        .any(|w| matches!(w, "Artifact" | "Creature" | "Enchantment" | "Land" | "Planeswalker" | "Battle"))
}

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    Some(match k {
        "Evoke" if !args.trim().is_empty() => vec![(
            'T',
            "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self+evoked | Secondary$ True | Execute$ KwEvokeSacrifice".to_string(),
            vec![("KwEvokeSacrifice".to_string(), "DB$ Sacrifice".to_string())],
        )],
        "Hexproof" if args.trim().is_empty() => vec![(
            'S',
            "Mode$ CantTarget | ValidTarget$ Card.Self | Secondary$ True | Activator$ Opponent".to_string(),
            vec![],
        )],
        "Gift" if args.trim().is_empty() && is_permanent(&f.types) => {
            let gift = f.svars.get("GiftAbility")?.clone();
            vec![(
                'T',
                "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self+PromisedGift | Secondary$ True | Execute$ GiftAbility".to_string(),
                vec![("GiftAbility".to_string(), gift)],
            )]
        }
        _ => return None,
    })
}
