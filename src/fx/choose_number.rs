// @fx ChooseNumber choose_number: Defined Max Min Random ChooseAnyNumber Secretly RemoveChoices Guesser GuessCorrect GuessWrong ChooseNumberSubAbility Lowest NotLowest Highest RememberHighest MatchedAbility UnmatchedAbility RememberChosen
// @key Max amt
// @key Min amt
// @key ChooseAnyNumber bool
// @key Secretly bool
// @key RemoveChoices bool
// @key Guesser def
// @key GuessCorrect op
// @key GuessWrong op
// @key ChooseNumberSubAbility op
// @key Lowest op
// @key NotLowest op
// @key Highest op
// @key RememberHighest bool
// @key MatchedAbility op
// @key UnmatchedAbility op
use crate::{ir::*, state::*};

const MAX_OPTS: usize = 1024;

fn ask_range(g: &mut G, who: usize, it: &It, lo: i32, hi: i32) -> R<i32> {
    let span = hi as i64 - lo as i64 + 1;
    if span <= 0 {
        return Err(crate::state::bug());
    }
    if span as usize > MAX_OPTS {
        return Err(Stop::Full);
    }
    let n = span as usize;
    let mut opts = [0u16; MAX_OPTS];
    for i in 0..n {
        opts[i] = (lo + i as i32) as u16;
    }
    let k = g.pick(Qk::Number, who, it, &opts[..n])?;
    Ok(lo + k as i32)
}

fn ask_values(g: &mut G, who: usize, it: &It, vals: &[u16]) -> R<i32> {
    if vals.is_empty() {
        return Err(crate::state::bug());
    }
    let k = g.pick(Qk::Number, who, it, vals)?;
    Ok(vals[k] as i16 as i32)
}

fn set_chosen(g: &mut G, src: Ref, n: i32) -> R {
    g.rel_set(rel::NUM, src, Ref::of(n as u16))
}

fn clear_chosen(g: &mut G, src: Ref) {
    g.rel_clear(rel::NUM, src);
}

fn clear_remembered(g: &mut G, src: Ref) {
    g.rel_clear(rel::REM, src);
    g.rel_clear(rel::REMN, src);
}

fn forget_remembered_player(g: &mut G, src: Ref, target: Ref) -> R {
    let mut l = List::new();
    g.rel_all(rel::REM, src, &mut l);
    g.rel_clear(rel::REM, src);
    for r in l.s() {
        if *r != target {
            g.rel_add(rel::REM, src, *r)?;
        }
    }
    Ok(())
}

fn resolve_sub(g: &mut G, it: &It, sub: Ix) -> R {
    let mut x = *it;
    g.run(&mut x, sub, 0)
}

/// Forge's ChooseNumberEffect.
pub fn choose_number(g: &mut G, it: &mut It, o: Ix) -> R {
    let src = it.src;
    let random = g.o(o, K::Random_) == Some(1);
    let any_number = g.o(o, K::ChooseAnyNumber_) == Some(1);
    let secretly = g.o(o, K::Secretly_) == Some(1);
    let remove_choices = g.o(o, K::RemoveChoices_) == Some(1);
    let has_guesser = g.o(o, K::Guesser_).is_some();

    let min = g.n(o, K::Min_, it, 0);
    let max = g.n(o, K::Max_, it, 99);

    // The Java HashMap<Player, Integer>, with only the two players possible.
    let mut choose_p = [NO; 2];
    let mut choose_v = [0i32; 2];
    let mut choose_n = 0usize;

    // Forge keeps the RemoveChoices list across choosers and reuses it for the guesser.
    let mut choice_vals = [0u16; MAX_OPTS];
    let mut choice_n = 0usize;

    let mut guessed_correct = false;
    let mut guess_pair: Option<(usize, i32)> = None;

    let players = g.objs(it, o, D::You);
    for rr in players.s() {
        let Some(pi) = rr.player() else {
            continue;
        };

        let chosen: i32;
        if random {
            let span = max as i64 - min as i64 + 1;
            if span <= 0 {
                return Err(crate::state::bug());
            }
            chosen = min + g.rnd(span as usize) as i32;
        } else if any_number {
            chosen = ask_range(g, pi, it, min, max)?;
        } else if remove_choices {
            let mut remembered = List::new();
            g.rel_all(rel::REMN, src, &mut remembered);

            let mut n = min;
            while n <= max {
                if choice_n == MAX_OPTS {
                    return Err(Stop::Full);
                }
                choice_vals[choice_n] = n as u16;
                choice_n += 1;
                if n == max {
                    break;
                }
                n += 1;
            }
            for r in remembered.s() {
                let val = r.u() as i16 as i32;
                let mut at = choice_n;
                for k in 0..choice_n {
                    if choice_vals[k] as i16 as i32 == val {
                        at = k;
                        break;
                    }
                }
                if at < choice_n {
                    let mut k = at;
                    while k + 1 < choice_n {
                        choice_vals[k] = choice_vals[k + 1];
                        k += 1;
                    }
                    choice_n -= 1;
                }
            }
            if choice_n == 0 {
                continue;
            }
            chosen = ask_values(g, pi, it, &choice_vals[..choice_n])?;
        } else {
            chosen = ask_range(g, pi, it, min, max)?;
        }

        if secretly {
            let pref = pl(pi);
            let mut found = false;
            for k in 0..choose_n {
                if choose_p[k] == pref {
                    choose_v[k] = chosen;
                    found = true;
                    break;
                }
            }
            if !found {
                if choose_n >= 2 {
                    return Err(Stop::Full);
                }
                choose_p[choose_n] = pref;
                choose_v[choose_n] = chosen;
                choose_n += 1;
            }
        } else {
            set_chosen(g, src, chosen)?;
        }

        if has_guesser && choice_n > 0 {
            let gd = g.o(o, K::Guesser_).unwrap();
            let defined = g.defined(gd, it);
            let mut gp = List::new();
            for r in defined.s() {
                if r.player().is_some() && !gp.has(*r) {
                    gp.push(*r);
                }
            }
            let gr = g.one_of(Qk::Player, pi, it, &gp, false)?;
            if let Some(gpi) = gr.player() {
                let idx = g.pick(Qk::Number, gpi, it, &choice_vals[..choice_n])?;
                let guess = choice_vals[idx] as i16 as i32;
                guess_pair = Some((gpi, guess));
                for k in 0..choose_n {
                    if choose_v[k] == guess {
                        guessed_correct = true;
                        break;
                    }
                }
            }
        }
    }

    if secretly && choose_n > 0 {
        let mut highest = 0i32;
        let mut lowest = i32::MAX;
        let mut highest_p = [0usize; 2];
        let mut highest_n = 0usize;
        let mut lowest_p = [0usize; 2];
        let mut lowest_n = 0usize;

        for k in 0..choose_n {
            let num = choose_v[k];
            let p = choose_p[k].player().unwrap();
            if num > highest {
                highest_n = 0;
                highest = num;
            }
            if num == highest {
                highest_p[highest_n] = p;
                highest_n += 1;
            }
            if num < lowest {
                lowest_n = 0;
                lowest = num;
            }
            if num == lowest {
                lowest_p[lowest_n] = p;
                lowest_n += 1;
            }
        }

        let matched = highest_n == choose_n;

        if let Some(sub) = g.o(o, K::ChooseNumberSubAbility_) {
            for k in 0..choose_n {
                let p = choose_p[k].player().unwrap();
                g.rel_add(rel::REM, src, pl(p))?;
                set_chosen(g, src, choose_v[k])?;
                resolve_sub(g, it, sub)?;
                clear_remembered(g, src);
            }
        }

        if let Some(sub) = g.o(o, K::Lowest_) {
            for k in 0..lowest_n {
                let p = lowest_p[k];
                g.rel_add(rel::REM, src, pl(p))?;
                set_chosen(g, src, lowest)?;
                resolve_sub(g, it, sub)?;
                clear_remembered(g, src);
            }
        }

        if let Some(sub) = g.o(o, K::NotLowest_) {
            for k in 0..choose_n {
                let p = choose_p[k].player().unwrap();
                let mut is_lowest = false;
                for j in 0..lowest_n {
                    if lowest_p[j] == p {
                        is_lowest = true;
                        break;
                    }
                }
                if !is_lowest {
                    g.rel_add(rel::REM, src, pl(p))?;
                    resolve_sub(g, it, sub)?;
                    clear_remembered(g, src);
                }
            }
        }

        if let Some(sub) = g.o(o, K::Highest_) {
            for k in 0..highest_n {
                let p = highest_p[k];
                g.rel_add(rel::REM, src, pl(p))?;
                set_chosen(g, src, highest)?;
                resolve_sub(g, it, sub)?;
                clear_remembered(g, src);
            }
            if g.o(o, K::RememberHighest_) == Some(1) {
                for k in 0..highest_n {
                    g.rel_add(rel::REM, src, pl(highest_p[k]))?;
                }
            }
        }

        if guessed_correct {
            if let Some(sub) = g.o(o, K::GuessCorrect_) {
                resolve_sub(g, it, sub)?;
            }
        }

        if !guessed_correct {
            if let Some(sub) = g.o(o, K::GuessWrong_) {
                if let Some((gp, guess)) = guess_pair {
                    set_chosen(g, src, guess)?;
                    g.rel_add(rel::REM, src, pl(gp))?;
                    resolve_sub(g, it, sub)?;
                    clear_chosen(g, src);
                    forget_remembered_player(g, src, pl(gp))?;
                }
            }
        }

        if matched {
            if let Some(sub) = g.o(o, K::MatchedAbility_) {
                resolve_sub(g, it, sub)?;
            }
        } else if let Some(sub) = g.o(o, K::UnmatchedAbility_) {
            resolve_sub(g, it, sub)?;
        }
    }

    if g.o(o, K::RememberChosen_) == Some(1) {
        for k in 0..choose_n {
            g.rel_add(rel::REMN, src, Ref::of(choose_v[k] as u16))?;
        }
    }

    Ok(())
}
