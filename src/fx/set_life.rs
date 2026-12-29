// @fx SetLife set_life: LifeAmount Defined PlayerChoices Redistribute
// @key Redistribute bool
use crate::{ir::*, state::*};

pub fn set_life(g: &mut G, it: &mut It, o: Ix) -> R {
    let redistribute = g.o(o, K::Redistribute_) == Some(1);
    let life_amount = if redistribute {
        0
    } else {
        g.n(o, K::LifeAmount_, it, 0)
    };

    let players = if let Some(d) = g.o(o, K::PlayerChoices_) {
        let defined = g.defined(d, it);
        let mut choices = List::new();
        for r in defined.s() {
            if r.player().is_some() && !choices.has(*r) {
                choices.push(*r);
            }
        }
        // Without ChoiceAmount, Forge defaults to choosing exactly one.
        g.some_of(Qk::Player, it.ctl as usize, it, &choices, 1, 1)?
    } else {
        let objs = g.objs(it, o, D::You);
        let mut out = List::new();
        for r in objs.s() {
            if r.player().is_some() && !out.has(*r) {
                out.push(*r);
            }
        }
        // Forge's getTargetPlayers sorts players in APNAP order.
        if out.n == 2 {
            let ap = g.s.ap as usize;
            if out.v[0].player() != Some(ap) && out.v[1].player() == Some(ap) {
                let t = out.v[0];
                out.v[0] = out.v[1];
                out.v[1] = t;
            }
        }
        out
    };

    if players.n == 0 {
        return Ok(());
    }

    let mut totals = [0i32; 2];
    let mut ntotals = 0usize;
    if redistribute {
        for i in 0..players.n {
            if let Some(p) = players.v[i].player() {
                if ntotals < totals.len() {
                    totals[ntotals] = g.s.life[p] as i32;
                    ntotals += 1;
                }
            }
        }
    }

    for i in 0..players.n {
        let Some(p) = players.v[i].player() else {
            continue;
        };

        let amount = if redistribute {
            if ntotals == 0 {
                continue;
            }
            let chosen = if ntotals == 1 {
                totals[0]
            } else {
                let mut opts = [0u16; 2];
                for j in 0..ntotals {
                    opts[j] = totals[j] as i16 as u16;
                }
                let k = g.pick(Qk::Number, it.ctl as usize, it, &opts[..ntotals])?;
                opts[k] as i16 as i32
            };

            let mut at = ntotals;
            for j in 0..ntotals {
                if totals[j] == chosen {
                    at = j;
                    break;
                }
            }
            if at < ntotals {
                for j in at..ntotals - 1 {
                    totals[j] = totals[j + 1];
                }
                ntotals -= 1;
            }
            chosen
        } else {
            life_amount
        };

        set_total(g, p, amount, it)?;
    }

    Ok(())
}

fn set_total(g: &mut G, p: usize, amount: i32, it: &It) -> R {
    let current = g.s.life[p] as i32;
    if amount > current {
        g.gain(p, amount - current, it)?;
    } else if amount < current {
        g.lose(p, current - amount)?;
    }
    Ok(())
}
