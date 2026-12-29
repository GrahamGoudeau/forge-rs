// @fx Connive connive: Defined ConniveNum
// @key ConniveNum amt
use crate::{ir::*, state::*};

pub fn connive(g: &mut G, it: &mut It, o: Ix) -> R {
    let num = g.n(o, K::ConniveNum_, it, 1);
    let cards = g.objs(it, o, D::SelfCard);
    if cards.n == 0 {
        return Ok(());
    }

    let ap = g.s.ap as usize;
    let mut by_player = [List::new(); 2];
    for r in cards.s() {
        if !r.some() || r.player().is_some() {
            continue;
        }
        let p = g.ctl(*r);
        if p < 2 && !by_player[p].has(*r) {
            by_player[p].push(*r);
        }
    }

    // Players act in turn order, starting with the active player.
    for turn_pos in 0..2 {
        let p = (ap + turn_pos) & 1;
        let mut connivers = by_player[p];

        while connivers.n > 0 {
            let chosen_i = if connivers.n > 1 {
                let chosen = g.one_of(Qk::Card, p, it, &connivers, false)?;
                connivers
                    .s()
                    .iter()
                    .position(|x| *x == chosen)
                    .ok_or(Stop::Bug)?
            } else {
                0
            };

            let conniver = connivers.v[chosen_i];
            for j in chosen_i..connivers.n - 1 {
                connivers.v[j] = connivers.v[j + 1];
            }
            connivers.n -= 1;

            // ReplacementType.Connive is not representable by the engine.

            if num > 0 {
                g.draw_n(p, num, it)?;
            }
            g.flush_cz()?;

            // Triggered abilities from drawing wait until this effect finishes.
            let mut hand = List::new();
            for e in g.list(zn::HAND, p) {
                hand.push(g.now(*e));
            }

            if num > 0 && hand.n > 0 {
                let amt = hand.n.min(num as usize);
                let chosen = g.some_of(Qk::Discard, p, it, &hand, amt, amt)?;

                let mut nonlands = 0i32;
                for r in chosen.s() {
                    if g.types(*r) & ty::LAND == 0 {
                        nonlands += 1;
                    }
                }

                let was_battlefield =
                    g.cur(conniver) && g.s.zone[conniver.e as usize] == zn::BF;

                for r in chosen.s() {
                    g.discard(*r, it)?;
                }

                if was_battlefield
                    && nonlands > 0
                    && g.cur(conniver)
                    && g.s.zone[conniver.e as usize] == zn::BF
                {
                    let mut counter_it = *it;
                    counter_it.ctl = p as u8;
                    g.ctr_add(conniver, ck::P1, nonlands, &counter_it)?;
                }
                g.flush_cz()?;
            }

            // TriggerType.Connives is not available in the engine.
        }
    }

    Ok(())
}
