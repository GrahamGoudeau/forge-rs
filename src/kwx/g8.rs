use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    // These keywords are implemented by Forge as Java rules code or by
    // copying/mutating an existing spell ability rather than as standalone
    // CardFactoryUtil script strings.
    let _ = (k, args, f);
    match k {
        "Plot"
        | "Choose"
        | "Choose a Background"
        | "Disturb"
        | "Entwine"
        | "MayEffectFromOpeningHand"
        | "Splice"
        | "Overload"
        | "Doctor's"
        | "Doctor's companion"
        | "Gift"
        | "Sneak" => None,
        _ => None,
    }
}
