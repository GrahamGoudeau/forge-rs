// @fx GainControl gain_control: Defined AllValid NewController LoseControl Untap AddKWs Optional RememberControlled Condition
// @key AllValid sel
// @key NewController def
// @key LoseControl words
// @key Untap bool
// @key AddKWs kws
// @key Optional bool
// @key RememberControlled bool
use crate::{ir::*, state::*};

fn has_lose_word(g: &G, list: Option<u16>, word: u16) -> bool {
    list.map_or(false, |l| g.m.li(l).contains(&word))
}

fn chosen_controller(g: &G, it: &It, o: Ix) -> usize {
    if let Some(d) = g.o(o, K::NewController_) {
        let l = g.defined(d, it);
        for r in l.s() {
            if let Some(p) = r.player() {
                return p;
            }
        }
        return it.ctl as usize;
    }
    // Forge falls back to targeted players when NewController is absent.
    for k in 0..it.nt as usize {
        if it.td[k] == it.d {
            if let Some(p) = it.t[k].player() {
                return p;
            }
        }
    }
    it.ctl as usize
}

pub fn gain_control(g: &mut G, it: &mut It, o: Ix) -> R {
    // A Condition option is checked before resolution as with Forge's effect conditions.
    if g.o(o, K::Condition_).is_some() && !g.req(g.m.ops[o as usize].params, it) {
        return Ok(());
    }

    let activator = it.ctl as usize;
    let lose = g.o(o, K::LoseControl_);
    let lose_eot = has_lose_word(g, lose, W::EOT);
    let lose_combat = has_lose_word(g, lose, W::EndOfCombat);
    let lose_leaves = has_lose_word(g, lose, W::LeavesPlay);
    let lose_next_end = has_lose_word(g, lose, W::UntilTheEndOfYourNextTurn);
    let lose_untap = has_lose_word(g, lose, W::Untap);
    let lose_ctrl = has_lose_word(g, lose, W::LoseControl);

    // Forge checks the LoseControl criteria, in this order, before processing any target.
    if lose_leaves && g.bf(it.src).is_none() {
        return Ok(());
    }
    if lose_ctrl && g.ctl(it.src) != activator {
        return Ok(());
    }
    if lose_untap && !g.bf(it.src).map_or(false, |i| g.s.tap >> i & 1 != 0) {
        return Ok(());
    }

    let new_controller = chosen_controller(g, it, o);
    let optional = g.o(o, K::Optional_) == Some(1);
    let remember = g.o(o, K::RememberControlled_) == Some(1);
    let untap = g.o(o, K::Untap_) == Some(1);
    let keywords = g.o(o, K::AddKWs_);

    let targets = if let Some(sel) = g.o(o, K::AllValid_) {
        let mut l = List::new();
        for i in bits(g.select(sel, g.live(), it)) {
            l.push(g.sref(i));
        }
        l
    } else {
        g.objs(it, o, D::SelfCard)
    };

    // The shortest applicable duration wins. HOSTEOT covers LeavesPlay/LoseControl combined
    // with end of turn, which the engine represents directly.
    let lose_host = lose_leaves || lose_ctrl;
    let control_dur = if lose_host && lose_eot {
        dur::HOSTEOT
    } else if lose_combat {
        dur::COMBAT
    } else if lose_eot {
        dur::EOT
    } else if lose_host {
        dur::HOST
    } else if lose_untap {
        dur::TAPPED
    } else if lose_next_end {
        dur::NEXTEND
    } else {
        dur::PERM
    };

    for k in 0..targets.n {
        let tgt = targets.v[k];

        // Covers objects not on the battlefield, phased out, and otherwise gone.
        if g.bf(tgt).is_none() {
            continue;
        }

        if optional && !g.yes(Qk::Yes, activator, it)? {
            continue;
        }

        g.tmp_add(Tmp {
            r: tgt,
            k: Tk::Ctl,
            dur: control_dur,
            a: new_controller as i16,
            b: 0,
            ts: 0,
            src: it.src,
            who: it.ctl,
            turn: 0,
        })?;

        if untap {
            g.untap(tgt);
        }

        if let Some(kw) = keywords {
            g.tmp_add(Tmp {
                r: tgt,
                k: Tk::Kw,
                dur: dur::EOT,
                a: kw as i16,
                b: 0,
                ts: 0,
                src: it.src,
                who: it.ctl,
                turn: 0,
            })?;
        }

        if remember {
            g.rel_add(rel::REM, it.src, tgt)?;
        }
    }

    Ok(())
}
