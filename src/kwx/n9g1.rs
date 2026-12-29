use crate::{keywords::Line, script::Face};

fn get_param<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split('|').map(str::trim).find_map(|p| {
        let (k, v) = p.split_once('$')?;
        if k.trim() == key {
            Some(v.trim())
        } else {
            None
        }
    })
}

fn set_param(line: &str, key: &str, val: &str) -> String {
    let mut parts: Vec<String> = line
        .split('|')
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();

    let mut found = false;
    for p in &mut parts {
        let matches = p
            .split_once('$')
            .map(|(k, _)| k.trim() == key)
            .unwrap_or(false);
        if matches {
            *p = format!("{}$ {}", key, val);
            found = true;
        }
    }
    if !found {
        parts.push(format!("{}$ {}", key, val));
    }
    parts.join(" | ")
}

fn svars(v: Vec<(&str, String)>) -> Vec<(String, String)> {
    v.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

// Copy an existing SVar subability chain, giving every node a unique name and
// appending `tail` after the last node of the chain.
fn clone_chain_with_tail(
    name: &str,
    f: &Face,
    tail: &str,
    out: &mut Vec<(String, String)>,
    counter: &mut usize,
    depth: usize,
) -> Option<String> {
    if depth > 32 {
        return None;
    }
    let content = f.svars.get(name)?.clone();
    let new_name = format!("KwAwakenChain{}", *counter);
    *counter += 1;

    let mut new_content = content;
    if let Some(sub) = get_param(&new_content, "SubAbility").map(str::to_string) {
        let cloned = clone_chain_with_tail(&sub, f, tail, out, counter, depth + 1)?;
        new_content = set_param(&new_content, "SubAbility", &cloned);
    } else {
        new_content = set_param(&new_content, "SubAbility", tail);
    }

    out.push((new_name.clone(), new_content));
    Some(new_name)
}

pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>> {
    let a: Vec<&str> = args.split(':').collect();
    let g = |i: usize| a.get(i).copied().unwrap_or("");

    match k {
        "Awaken" => {
            let amount = g(0);
            let cost = g(1);
            if amount.is_empty() || cost.is_empty() {
                return None;
            }

            let original = f
                .abils
                .iter()
                .find_map(|(kind, line)| {
                    if *kind == 'A' && line.trim_start().starts_with("SP$") {
                        Some(line.clone())
                    } else {
                        None
                    }
                })?;

            let put_counter = format!(
                "DB$ PutCounter | CounterType$ P1P1 | CounterNum$ {} | ValidTgts$ Land.YouCtrl | TgtPrompt$ Select target land you control | Awaken$ True | SubAbility$ KwAwakenAnimate",
                amount
            );
            let animate = "DB$ Animate | Defined$ ParentTarget | Power$ 0 | Toughness$ 0 | Types$ Creature,Elemental | Duration$ Permanent | Keywords$ Haste".to_string();

            let mut extra_svars = svars(vec![
                ("KwAwakenCounter", put_counter),
                ("KwAwakenAnimate", animate),
            ]);

            let mut line = set_param(&original, "Cost", cost);

            if let Some(sub) = get_param(&original, "SubAbility").map(str::to_string) {
                let mut counter = 0;
                let chain = clone_chain_with_tail(
                    &sub,
                    f,
                    "KwAwakenCounter",
                    &mut extra_svars,
                    &mut counter,
                    0,
                )?;
                line = set_param(&line, "SubAbility", &chain);
            } else {
                line = set_param(&line, "SubAbility", "KwAwakenCounter");
            }

            Some(vec![('A', line, extra_svars)])
        }

        "Battle cry" | "Battle" => Some(vec![(
            'T',
            "Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ KwBattleCry"
                .into(),
            svars(vec![(
                "KwBattleCry",
                "DB$ PumpAll | ValidCards$ Creature.attacking+Other | NumAtt$ 1".to_string(),
            )]),
        )]),

        "Dredge" => {
            let amount = g(0);
            if amount.is_empty() {
                return None;
            }

            let mill = format!(
                "DB$ Mill | Defined$ You | NumCards$ {} | SubAbility$ DredgeMove",
                amount
            );
            let dredge_move =
                "DB$ ChangeZone | Origin$ Graveyard | Destination$ Hand | Defined$ Self"
                    .to_string();

            Some(vec![(
                'R',
                format!(
                    "Event$ Draw | ActiveZones$ Graveyard | ValidPlayer$ You | Optional$ True | CheckSVar$ DredgeCheckLib | SVarCompare$ GE{} | ReplaceWith$ DredgeMill",
                    amount
                ),
                svars(vec![
                    ("DredgeCheckLib", "Count$ValidLibrary Card.YouOwn".to_string()),
                    ("DredgeMill", mill),
                    ("DredgeMove", dredge_move),
                ]),
            )])
        }

        _ => None,
    }
}
