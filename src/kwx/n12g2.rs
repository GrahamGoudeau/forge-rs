use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    match k {
        "Gift" => {
            if !args.is_empty() || !is_permanent(f) {
                return None;
            }
            // Forge attaches GiftAbility to the first spell ability in Java and,
            // for permanents, adds this ETB trigger directly.
            Some(vec![(
                'T',
                "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self+PromisedGift | Execute$ GiftAbility"
                    .to_string(),
                Vec::new(),
            )])
        }
        _ => None,
    }
}

fn is_permanent(f: &Face) -> bool {
    const PERMANENT_TYPES: &[&str] = &[
        "Artifact",
        "Battle",
        "Creature",
        "Enchantment",
        "Land",
        "Planeswalker",
    ];
    PERMANENT_TYPES.iter().any(|t| f.types.contains(t))
}
