use crate::{keywords::Line, script::Face};

fn one(name: &str, text: String) -> Vec<(String, String)> {
    vec![(name.to_string(), text)]
}

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    Some(match k {
        "Class" => {
            if a.len() < 3 || a[2].is_empty() {
                return None;
            }
            let level_s = g(0);
            let level: usize = level_s.parse().ok()?;
            let prev = level.checked_sub(1)?;
            let cost = g(1);
            let params = g(2);

            vec![
                (
                    'A',
                    format!(
                        "AB$ ClassLevelUp | Cost$ {} | ClassLevel$ EQ{} | SorcerySpeed$ True",
                        cost, prev
                    ),
                    vec![],
                ),
                (
                    'S',
                    format!(
                        "Mode$ Continuous | Affected$ Card.Self | ClassLevel$ {} | {}",
                        level_s, params
                    ),
                    vec![],
                ),
            ]
        }

        "Bushido" => {
            let n = g(0);
            if n.is_empty() {
                return None;
            }
            let pump = one(
                "KwBushido",
                format!(
                    "DB$ Pump | Defined$ Self | NumAtt$ {} | NumDef$ {}",
                    n, n
                ),
            );

            vec![
                (
                    'T',
                    "Mode$ Blocks | ValidCard$ Card.Self | Execute$ KwBushido".to_string(),
                    pump.clone(),
                ),
                (
                    'T',
                    "Mode$ AttackerBlocked | ValidCard$ Card.Self | Execute$ KwBushido"
                        .to_string(),
                    pump,
                ),
            ]
        }

        "Daybound" => {
            if !args.is_empty() {
                return None;
            }

            vec![
                (
                    'T',
                    "Mode$ Always | TriggerZones$ Battlefield | Static$ True | DayTime$ Neither | Execute$ KwDayboundSetDay"
                        .to_string(),
                    one(
                        "KwDayboundSetDay",
                        "DB$ DayTime | Value$ Day".to_string(),
                    ),
                ),
                (
                    'T',
                    "Mode$ Always | TriggerZones$ Battlefield | Static$ True | DayTime$ Night | IsPresent$ Card.Self+FrontSide | Execute$ KwDayboundTransform"
                        .to_string(),
                    one(
                        "KwDayboundTransform",
                        "DB$ SetState | Mode$ Transform".to_string(),
                    ),
                ),
                (
                    'R',
                    "Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | DayTime$ Night | Layer$ Transform | ReplacementResult$ Updated | ReplaceWith$ KwDayboundETB"
                        .to_string(),
                    one(
                        "KwDayboundETB",
                        "DB$ SetState | Defined$ ReplacedCard | Mode$ Transform | ETB$ True"
                            .to_string(),
                    ),
                ),
                (
                    'S',
                    "Mode$ CantTransform | ValidCard$ Creature.Self | ExceptCause$ SpellAbility.Daybound"
                        .to_string(),
                    vec![],
                ),
            ]
        }

        "Nightbound" => {
            if !args.is_empty() {
                return None;
            }

            vec![
                (
                    'T',
                    "Mode$ Always | TriggerZones$ Battlefield | Static$ True | DayTime$ Neither | IsPresent$ Card.Daybound | PresentCompare$ EQ0 | Execute$ KwNightboundSetNight"
                        .to_string(),
                    one(
                        "KwNightboundSetNight",
                        "DB$ DayTime | Value$ Night".to_string(),
                    ),
                ),
                (
                    'T',
                    "Mode$ Always | TriggerZones$ Battlefield | Static$ True | DayTime$ Day | IsPresent$ Card.Self+BackSide | Execute$ KwNightboundTransform"
                        .to_string(),
                    one(
                        "KwNightboundTransform",
                        "DB$ SetState | Mode$ Transform".to_string(),
                    ),
                ),
                (
                    'S',
                    "Mode$ CantTransform | ValidCard$ Creature.Self | ExceptCause$ SpellAbility.Nightbound"
                        .to_string(),
                    vec![],
                ),
            ]
        }

        "Equip" => {
            let mut kw_args = args;
            if let Some(i) = kw_args.find(":Flavor ") {
                kw_args = &kw_args[..i];
            } else if kw_args.starts_with("Flavor ") {
                kw_args = "";
            }

            let e: Vec<&str> = kw_args.split(':').collect();
            let cost = e.first().copied().unwrap_or("");
            if cost.is_empty() {
                return None;
            }

            let valid = match e.get(1) {
                Some(v) if !v.is_empty() => *v,
                _ => "Creature.YouCtrl",
            };
            let vstr = match e.get(2) {
                Some(v) if !v.is_empty() => *v,
                _ => "creature",
            };
            let extra = if e.len() > 3 { e[3] } else { "" };

            let mut line = format!(
                "AB$ Attach | Cost$ {} | ValidTgts$ {} | TgtPrompt$ Select target {} you control | SorcerySpeed$ True | AILogic$ Pump",
                cost, valid, vstr
            );

            if let Some(attach_ai) = f.svars.get("AttachAi") {
                line.push_str("| ");
                line.push_str(attach_ai);
            }
            if !extra.is_empty() {
                line.push_str(" | ");
                line.push_str(extra);
            }

            vec![('A', line, vec![])]
        }

        "Mutate" => {
            let cost = g(0);
            if cost.is_empty() {
                return None;
            }

            vec![(
                'A',
                format!(
                    "SP$ Mutate | Cost$ {} | ValidTgts$ Creature.sharesOwnerWith+nonHuman",
                    cost
                ),
                vec![],
            )]
        }

        _ => return None,
    })
}
