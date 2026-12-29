use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;
    match k {
        "Undaunted" if args.is_empty() => Some(vec![(
            'S',
            "Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Secondary$ True | Amount$ Undaunted | EffectZone$ All".to_string(),
            Vec::new(),
        )]),
        _ => None,
    }
}
