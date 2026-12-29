use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    match k {
        "Gift" if args.is_empty() => {
            let is_permanent = !f
                .types
                .split_whitespace()
                .any(|t| t == "Instant" || t == "Sorcery");

            // Forge only adds an ETB trigger for permanent cards. The promise itself is
            // wired to the first spell ability by CardFactoryUtil/rules code and has no
            // standalone script line here.
            if !is_permanent {
                return Some(Vec::new());
            }
            if !f.svars.contains_key("GiftAbility") {
                return None;
            }

            Some(vec![(
                'T',
                "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self+PromisedGift | Execute$ GiftAbility | Secondary$ True".to_string(),
                Vec::new(),
            )])
        }

        "Haunt" => {
            let haunt_svar = args.split(':').next().unwrap_or("");
            if haunt_svar.is_empty() {
                return None;
            }

            let is_creature = f.types.split_whitespace().any(|t| t == "Creature");
            let mut out = Vec::new();

            // Noncreature haunt cards use their haunt SVar as the spell ability too.
            if !is_creature {
                let raw = f.svars.get(haunt_svar)?.clone();
                let spell_text = raw.replace("DB$", "SP$");
                let cost = if f.cost.is_empty() { "0" } else { f.cost.as_str() };
                out.push((
                    'A',
                    format!(
                        "{} | Cost$ {} | StackDescription$ SpellDescription",
                        spell_text, cost
                    ),
                    Vec::new(),
                ));
            }

            let unhaunt_svar = vec![(
                "KwHauntUnhaunt".to_string(),
                "DB$ Haunt".to_string(),
            )];
            let haunt_dies_svar = vec![(
                "KwHauntDies".to_string(),
                "DB$ Haunt | ValidTgts$ Creature | TgtPrompt$ Choose target creature to haunt"
                    .to_string(),
            )];

            // Stop haunting when the haunter leaves exile.
            out.push((
                'T',
                "Mode$ ChangesZone | Origin$ Exile | ValidCard$ Card.Self | Static$ True | Secondary$ True | Execute$ KwHauntUnhaunt".to_string(),
                unhaunt_svar.clone(),
            ));

            // Stop haunting when the haunted creature leaves the battlefield.
            out.push((
                'T',
                "Mode$ ChangesZone | Origin$ Battlefield | ValidCard$ Creature.HauntedBy | Static$ True | Secondary$ True | Execute$ KwHauntUnhaunt".to_string(),
                unhaunt_svar.clone(),
            ));

            // A creature haunts when it enters the battlefield.
            if is_creature {
                out.push((
                    'T',
                    format!(
                        "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ {} | Secondary$ True",
                        haunt_svar
                    ),
                    Vec::new(),
                ));
            }

            // The haunter goes to the graveyard and chooses a creature to haunt.
            let origin = if is_creature {
                "Battlefield"
            } else {
                "Stack | Fizzle$ False"
            };
            out.push((
                'T',
                format!(
                    "Mode$ ChangesZone | Origin$ {} | Destination$ Graveyard | ValidCard$ Card.Self | Secondary$ True | Execute$ KwHauntDies",
                    origin
                ),
                haunt_dies_svar,
            ));

            // The haunted creature dies: execute the haunt SVar effect.
            out.push((
                'T',
                format!(
                    "Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | TriggerZones$ Exile | ValidCard$ Creature.HauntedBy | Execute$ {}",
                    haunt_svar
                ),
                Vec::new(),
            ));

            Some(out)
        }

        "Increment" if args.is_empty() => Some(vec![(
            'T',
            "Mode$ SpellCast | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Secondary$ True | Execute$ KwIncrement"
                .to_string(),
            vec![(
                "KwIncrement".to_string(),
                "DB$ PutCounter | CounterType$ P1P1 | CounterNum$ 1".to_string(),
            )],
        )]),

        // Emerge, Freerunning and Foretell construct or alter Java SpellAbility objects
        // rather than producing standalone script lines. Entwine and Escape are handled
        // by cost/casting rules. Hidden agenda and MayEffectFromOpeningHand are handled
        // during hidden-agenda setup and game-start rules respectively.
        _ => None,
    }
}
