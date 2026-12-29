use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let _ = f;

    match k {
        "Partner with" if !args.is_empty() => {
            let name = args.replace(',', ";");
            let effect = format!(
                "DB$ ChangeZone | ValidTgts$ Player | Origin$ Library | Destination$ Hand | ChangeType$ Card.named{} | Hidden$ True | Chooser$ Targeted | Optional$ True",
                name
            );
            Some(vec![(
                'T',
                "Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ KwPartnerWith"
                    .to_string(),
                vec![("KwPartnerWith".to_string(), effect)],
            )])
        }
        _ if k.starts_with("Prevent all ") => {
            let (is_combat, from, to) = match k {
                "Prevent all combat damage that would be dealt to and dealt by CARDNAME." => {
                    (true, true, true)
                }
                "Prevent all combat damage that would be dealt by CARDNAME." => (true, true, false),
                "Prevent all combat damage that would be dealt to CARDNAME." => (true, false, true),
                "Prevent all damage that would be dealt to and dealt by CARDNAME." => {
                    (false, true, true)
                }
                "Prevent all damage that would be dealt by CARDNAME." => (false, true, false),
                "Prevent all damage that would be dealt to CARDNAME." => (false, false, true),
                _ => return None,
            };

            let base = if is_combat {
                "Event$ DamageDone | Prevent$ True | IsCombat$ True"
            } else {
                "Event$ DamageDone | Prevent$ True"
            };

            let mut lines = Vec::new();
            if from {
                lines.push((
                    'R',
                    format!("{} | ValidSource$ Card.Self", base),
                    vec![],
                ));
            }
            if to {
                lines.push((
                    'R',
                    format!("{} | ValidTarget$ Card.Self", base),
                    vec![],
                ));
            }

            if lines.is_empty() {
                None
            } else {
                Some(lines)
            }
        }
        _ => None,
    }
}
