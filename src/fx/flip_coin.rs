// @fx FlipCoin flip_coin: WinSubAbility LoseSubAbility HeadsSubAbility TailsSubAbility Flipper Amount NoCall FlipUntilYouLose ForEachPlayer RememberNumber RememberLoser RememberWinner
// @key WinSubAbility op
// @key LoseSubAbility op
// @key HeadsSubAbility op
// @key TailsSubAbility op
// @key Flipper def
// @key NoCall bool
// @key FlipUntilYouLose bool
// @key ForEachPlayer def
// @key RememberNumber word
// @key RememberLoser bool
// @key RememberWinner bool
use crate::{ir::*, state::*};

/// Forge FlipCoinEffect.resolve.
pub fn flip_coin(g: &mut G, it: &mut It, o: Ix) -> R {
    let no_call = g.o(o, K::NoCall_) == Some(1);
    let has_amount = g.o(o, K::Amount_).is_some();
    let amount = g.n(o, K::Amount_, it, 1);
    let for_each = g.o(o, K::ForEachPlayer_);

    // AbilityUtils.getDefinedPlayers(host, Flipper, sa): absent means the controller.
    let mut flippers = List::new();
    if let Some(d) = g.o(o, K::Flipper_) {
        let l = g.defined(d, it);
        for k in 0..l.n {
            let r = l.v[k];
            if r.player().is_some() {
                flippers.push(r);
            }
        }
    } else {
        flippers.push(pl(it.ctl as usize));
    }

    for k in 0..flippers.n {
        let flipper_ref = flippers.v[k];
        let Some(flipper) = flipper_ref.player() else { continue };

        if no_call {
            let count_heads = flip_coins(g, flipper, it, o, amount, true)?;
            let count_tails = (count_heads - amount).abs();

            if count_heads > 0 {
                if let Some(sub) = g.o(o, K::HeadsSubAbility_) {
                    let x = if has_amount { Some(clamp_i16(count_heads)) } else { None };
                    run_sub(g, it, sub, x)?;
                }
            }
            if count_tails > 0 {
                if let Some(sub) = g.o(o, K::TailsSubAbility_) {
                    let x = if has_amount { Some(clamp_i16(count_tails)) } else { None };
                    run_sub(g, it, sub, x)?;
                }
            }
        } else if let Some(d) = for_each {
            let targets = g.defined(d, it);
            let mut won_for = List::new();
            let mut lost_for = List::new();
            let mut count_wins = 0;
            let mut count_losses = 0;

            for q in 0..targets.n {
                let Some(p) = targets.v[q].player() else { continue };
                let win = flip_coins(g, flipper, it, o, 1, false)?;
                if win > 0 {
                    count_wins += 1;
                    won_for.push(pl(p));
                } else {
                    count_losses += 1;
                    lost_for.push(pl(p));
                }
            }

            if count_wins > 0 {
                if let Some(sub) = g.o(o, K::WinSubAbility_) {
                    run_with_remembered(g, it.src, &won_for, it, sub, Some(clamp_i16(count_wins)))?;
                }
            }
            if count_losses > 0 {
                if let Some(sub) = g.o(o, K::LoseSubAbility_) {
                    run_with_remembered(g, it.src, &lost_for, it, sub, Some(clamp_i16(count_losses)))?;
                }
            }
        } else {
            let count_wins = flip_coins(g, flipper, it, o, amount, false)?;
            let count_losses = (count_wins - amount).abs();

            if count_wins > 0 {
                if g.o(o, K::RememberWinner_) == Some(1) {
                    g.rel_add(rel::REM, it.src, pl(flipper))?;
                }
                if let Some(sub) = g.o(o, K::WinSubAbility_) {
                    run_sub(g, it, sub, Some(clamp_i16(count_wins)))?;
                }
            }
            if count_losses > 0 {
                if g.o(o, K::RememberLoser_) == Some(1) {
                    g.rel_add(rel::REM, it.src, pl(flipper))?;
                }
                if let Some(sub) = g.o(o, K::LoseSubAbility_) {
                    run_sub(g, it, sub, Some(clamp_i16(count_losses)))?;
                }
            }

            if let Some(w) = g.o(o, K::RememberNumber_) {
                let n = if w == W::Win {
                    Some(count_wins)
                } else if w == W::Loss {
                    Some(count_losses)
                } else {
                    None
                };
                if let Some(n) = n {
                    let v = n.clamp(0, u16::MAX as i32) as u16;
                    g.rel_add(rel::REM, it.src, Ref::of(v))?;
                }
            }
        }
    }
    Ok(())
}

fn clamp_i16(n: i32) -> i16 {
    n.clamp(i16::MIN as i32, i16::MAX as i32) as i16
}

/// Forge FlipCoinEffect.flipCoins. Static flip modifiers are not represented by this engine.
fn flip_coins(g: &mut G, flipper: usize, it: &It, o: Ix, amount: i32, no_call: bool) -> R<i32> {
    let until_lose = g.o(o, K::FlipUntilYouLose_) == Some(1);
    let mut result = 0;
    let mut won = false;

    loop {
        won = false;
        let mut i = 0;
        while i < amount {
            won = flip_coin_once(g, flipper, it, no_call)?;
            if won {
                result += 1;
            }
            i += 1;
        }
        if !(until_lose && won) {
            break;
        }
    }
    Ok(result)
}

/// One coin flip. Returns true for "won the flip" or, with NoCall, "heads".
fn flip_coin_once(g: &mut G, flipper: usize, it: &It, no_call: bool) -> R<bool> {
    let call = if no_call {
        true
    } else {
        // Heads is true, Tails is false, matching MyRandom.nextBoolean()/HeadsOrTails.
        g.yes(Qk::Yes, flipper, it)?
    };

    let result = if g.script {
        g.pick(Qk::Rnd, flipper, it, &[0, 1])? == 1
    } else {
        g.rnd(2) != 0
    };

    Ok(result == call)
}

/// Resolve an additional ability named by one of the *SubAbility options.
/// Future target steps of the parent chain are hidden from it, while the current
/// and earlier targets remain visible to Targeted/ParentTarget.
fn run_sub(g: &mut G, it: &It, sub: Ix, x: Option<i16>) -> R {
    if sub == 0 {
        return Ok(());
    }
    let mut s = *it;
    if let Some(v) = x {
        s.x = v;
    }
    s.op = sub;
    let d = s.d;
    for k in 0..s.nt as usize {
        if s.td[k] > d {
            s.td[k] = 255;
        }
    }
    g.run(&mut s, sub, d.saturating_add(1))
}

/// Temporarily replace the host's remembered set while an additional ability resolves,
/// preserving anything that ability itself remembers, like Forge's
/// removeRemembered/addRemembered pairing.
fn run_with_remembered(g: &mut G, host: Ref, set: &List, it: &It, sub: Ix, x: Option<i16>) -> R {
    let mut old = List::new();
    g.rel_all(rel::REM, host, &mut old);

    g.rel_clear(rel::REM, host);
    for k in 0..set.n {
        g.rel_add(rel::REM, host, set.v[k])?;
    }

    let res = run_sub(g, it, sub, x);

    let mut after = List::new();
    g.rel_all(rel::REM, host, &mut after);
    g.rel_clear(rel::REM, host);

    // Forge removes the temporary set and then restores the original remembered objects.
    for k in 0..after.n {
        let v = after.v[k];
        if !set.has(v) {
            g.rel_add(rel::REM, host, v)?;
        }
    }
    for k in 0..old.n {
        g.rel_add(rel::REM, host, old.v[k])?;
    }

    res
}
