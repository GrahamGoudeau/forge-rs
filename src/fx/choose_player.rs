// @fx ChoosePlayer choose_player: Defined Random Optional ForgetOtherRemembered RememberChosen ChooseSubAbility CantChooseSubAbility
// @key RememberChosen bool
// @key ChooseSubAbility op
// @key CantChooseSubAbility op
use crate::{ir::*, state::*};

pub fn choose_player(g: &mut G, it: &mut It, o: Ix) -> R {
    let choosers = g.objs(it, o, D::You);
    let random = g.o(o, K::Random_) == Some(1);
    let optional = g.o(o, K::Optional_) == Some(1);
    let forget_other = g.o(o, K::ForgetOtherRemembered_) == Some(1);
    let remember_chosen = g.o(o, K::RememberChosen_) == Some(1);
    let choose_sub = g.o(o, K::ChooseSubAbility_);
    let cant_choose_sub = g.o(o, K::CantChooseSubAbility_);
    let d = it.d;

    for k in 0..choosers.n {
        let Some(p) = choosers.v[k].player() else { continue };

        // Without Choices, Forge uses the players in turn order.
        let ap = g.s.ap as usize;
        let mut choices = List::new();
        choices.push(pl(ap));
        choices.push(pl(ap ^ 1));

        let chosen = if random {
            if choices.n == 0 {
                NO
            } else {
                let i = g.rnd(choices.n);
                choices.v[i]
            }
        } else if choices.n == 0 {
            NO
        } else {
            g.one_of(Qk::Player, p, it, &choices, optional)?
        };

        if chosen.some() {
            g.rel_set(rel::CHP, it.src, chosen)?;
            if forget_other {
                g.rel_clear(rel::REM, it.src);
            }
            if remember_chosen {
                g.rel_add(rel::REM, it.src, chosen)?;
            }
            if let Some(sub) = choose_sub {
                g.run(it, sub, d.wrapping_add(1))?;
            }
        } else if let Some(sub) = cant_choose_sub {
            g.run(it, sub, d.wrapping_add(1))?;
        }
    }
    Ok(())
}
