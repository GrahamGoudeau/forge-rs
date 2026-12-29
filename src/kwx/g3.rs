use crate::{keywords::Line, script::Face};

pub fn expand(k: &str, args: &str, _f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    Some(match k {
        "Echo" => {
            let cost = g(0);
            if cost.is_empty() {
                return None;
            }
            let effect = format!("DB$ Sacrifice | SacValid$ Self | Echo$ {}", cost);
            vec![
                ('T',
                 "Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | IsPresent$ Card.Self+cameUnderControlSinceLastUpkeep | Execute$ KwEcho".to_string(),
                 vec![("KwEcho".to_string(), effect)]),
            ]
        }

        "Ninjutsu" => {
            let cost = g(0);
            if cost.is_empty() {
                return None;
            }
            let mut lines = vec![
                ('A',
                 format!("AB$ ChangeZone | Cost$ {} Return<1/Creature.attacking+unblocked/unblocked attacker> | ActivationZone$ Hand | Origin$ Hand | Destination$ Battlefield | Defined$ Self", cost),
                 vec![]),
            ];
            if a.get(1).copied() == Some("Commander") {
                lines.push((
                    'A',
                    format!("AB$ ChangeZone | Cost$ {} Return<1/Creature.attacking+unblocked/unblocked attacker> | ActivationZone$ Command | Origin$ Command | Destination$ Battlefield | Defined$ Self", cost),
                    vec![],
                ));
            }
            lines
        }

        "Bestow" => {
            let cost = g(0);
            if cost.is_empty() {
                return None;
            }
            vec![
                ('A',
                 format!("SP$ Attach | ValidTgts$ Creature | Cost$ {}", cost),
                 vec![]),
            ]
        }

        "Buyback" => {
            if g(0).is_empty() {
                return None;
            }
            vec![
                ('R',
                 "Event$ Moved | ValidCard$ Card.Self | Origin$ Stack | Destination$ Graveyard | Fizzle$ False | ValidStackSa$ Spell.Buyback | ReplaceWith$ KwBuyback".to_string(),
                 vec![("KwBuyback".to_string(), "DB$ ChangeZone | Defined$ Self | Origin$ Stack | Destination$ Hand".to_string())]),
            ]
        }

        _ => return None,
    })
}
