// @fx RollDice roll_dice: Amount Sides Defined Modifier IgnoreLower UseHighestRoll UseDifferenceBetweenRolls StoreResults RerollResults RememberHighestPlayer
// @key Sides amt
// @key Modifier amt
// @key IgnoreLower amt
// @key UseHighestRoll bool
// @key UseDifferenceBetweenRolls bool
// @key StoreResults bool
// @key RerollResults bool
// @key RememberHighestPlayer bool
// @key Result amt
// @key NaturalResult amt
// @trig RolledDie rolled_die: ValidPlayer Sides Result NaturalResult
// @trig RolledDieOnce rolled_die_once: ValidPlayer Sides
use crate::{ir::*, state::*};

const MAX_ROLLS: usize = 256;
const STORE_KEY: u8 = 64;
const MAX_STORED: usize = NREL / 2;

fn stored_count(g: &G, h: Ref) -> usize {
    let mut n = 0;
    while n < MAX_STORED && g.rel_get(STORE_KEY + (2 * n) as u8, h).is_some() {
        n += 1;
    }
    n
}

fn stored_get(g: &G, h: Ref, i: usize) -> i32 {
    let lo = match g.rel_get(STORE_KEY + (2 * i) as u8, h) {
        Some(r) => r.u(),
        None => 0,
    };
    let hi = match g.rel_get(STORE_KEY + (2 * i + 1) as u8, h) {
        Some(r) => r.u(),
        None => 0,
    };
    (lo as u32 | ((hi as u32) << 16)) as i32
}

fn stored_append(g: &mut G, h: Ref, values: &[i32]) -> R {
    let mut n = stored_count(g, h);
    for &v in values {
        if n >= MAX_STORED {
            return Err(Stop::Full);
        }
        let u = v as u32;
        let k0 = STORE_KEY + (2 * n) as u8;
        let k1 = k0 + 1;
        g.rel_add(k0, h, Ref::of(u as u16))?;
        if let Err(e) = g.rel_add(k1, h, Ref::of((u >> 16) as u16)) {
            g.rel_clear(k0, h);
            return Err(e);
        }
        n += 1;
    }
    Ok(())
}

fn stored_set(g: &mut G, h: Ref, i: usize, v: i32) -> R {
    let u = v as u32;
    let k0 = STORE_KEY + (2 * i) as u8;
    let k1 = k0 + 1;
    g.rel_set(k0, h, Ref::of(u as u16))?;
    g.rel_set(k1, h, Ref::of((u >> 16) as u16))?;
    Ok(())
}

/// Roll a die for one player, applying ignore-lowest, keep-highest, modifier,
/// run the die-roll triggers, store/use the retained natural rolls, and return
/// the result Forge stores/uses.
fn roll_one(
    g: &mut G,
    it: &It,
    o: Ix,
    p: usize,
    amount: i32,
    sides: i32,
    out: &mut [i32; MAX_ROLLS],
    out_n: &mut usize,
) -> R<i32> {
    *out_n = 0;
    if amount <= 0 {
        return Ok(0);
    }
    if amount > MAX_ROLLS as i32 {
        return Err(Stop::Full);
    }
    if sides <= 0 {
        return Err(Stop::Bug);
    }

    let modifier = g.n(o, K::Modifier_, it, 0);
    let ignore = g.n(o, K::IgnoreLower_, it, 0).max(0);

    let mut rolls = [0i32; MAX_ROLLS];
    let mut n = amount as usize;
    let mut i = 0;
    while i < n {
        rolls[i] = (g.rnd(sides as usize) + 1) as i32;
        i += 1;
    }

    // Natural rolls are kept sorted ascending, as in Forge's rollAction.
    let mut i = 1;
    while i < n {
        let x = rolls[i];
        let mut j = i;
        while j > 0 && rolls[j - 1] > x {
            rolls[j] = rolls[j - 1];
            j -= 1;
        }
        rolls[j] = x;
        i += 1;
    }

    // Remove the lowest `ignore` rolls.
    if ignore > 0 {
        let cut = (ignore as usize).min(n);
        let mut k = 0;
        while cut + k < n {
            rolls[k] = rolls[cut + k];
            k += 1;
        }
        n -= cut;
    }

    // UseHighestRoll: with the list sorted ascending, keep only the last roll.
    if g.o(o, K::UseHighestRoll_) == Some(1) && n > 0 {
        let highest = rolls[n - 1];
        rolls[0] = highest;
        n = 1;
    }

    *out_n = n;
    let mut i = 0;
    while i < n {
        out[i] = rolls[i];
        i += 1;
    }

    let mut total = 0i32;
    let mut i = 0;
    while i < n {
        let modified = rolls[i] + modifier;
        total = total.saturating_add(modified);

        let mut ev = Ev::default();
        ev.r[tr::PLAYER as usize] = pl(p);
        ev.r[tr::TARGET as usize] = Ref::of(rolls[i] as u16);
        ev.r[tr::SOURCE as usize] = it.src;
        ev.n = modified.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        ev.k = sides.clamp(0, u16::MAX as i32) as u16;
        g.event(Trig::RolledDie_, &ev)?;

        i += 1;
    }

    let mut ev = Ev::default();
    ev.r[tr::PLAYER as usize] = pl(p);
    ev.r[tr::SOURCE as usize] = it.src;
    ev.n = total.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    ev.k = sides.clamp(0, u16::MAX as i32) as u16;
    g.event(Trig::RolledDieOnce_, &ev)?;

    // Forge computes this over the natural rolls retained by rollAction.
    if g.o(o, K::UseDifferenceBetweenRolls_) == Some(1) {
        if n == 0 {
            total = 0;
        } else {
            let mut min = rolls[0];
            let mut max = rolls[0];
            let mut i = 1;
            while i < n {
                if rolls[i] < min {
                    min = rolls[i];
                }
                if rolls[i] > max {
                    max = rolls[i];
                }
                i += 1;
            }
            total = max - min;
        }
    }

    if g.o(o, K::StoreResults_) == Some(1) {
        stored_append(g, it.src, &out[..*out_n])?;
    }

    Ok(total)
}

fn reroll_dice(g: &mut G, it: &mut It, o: Ix, p: usize, sides: i32) -> R {
    let h = it.src;
    let n = stored_count(g, h);
    let mut snapshot = [0i32; MAX_STORED];
    let mut i = 0;
    while i < n {
        snapshot[i] = stored_get(g, h, i);
        i += 1;
    }

    let mut to_reroll = [0i32; MAX_STORED];
    let mut nr = 0usize;
    let mut i = 0;
    while i < n {
        if g.yes(Qk::Yes, p, it)? {
            to_reroll[nr] = snapshot[i];
            nr += 1;
        }
        i += 1;
    }

    let mut old_vals = [0i32; MAX_STORED];
    let mut new_vals = [0i32; MAX_STORED];
    let mut nm = 0usize;

    let mut j = 0;
    while j < nr {
        let mut nested = [0i32; MAX_ROLLS];
        let mut nested_n = 0usize;
        let nv = roll_one(g, it, o, p, 1, sides, &mut nested, &mut nested_n)?;
        let ov = to_reroll[j];

        let mut found = false;
        let mut k = 0;
        while k < nm {
            if old_vals[k] == ov {
                new_vals[k] = nv;
                found = true;
                break;
            }
            k += 1;
        }
        if !found {
            if nm >= MAX_STORED {
                return Err(Stop::Full);
            }
            old_vals[nm] = ov;
            new_vals[nm] = nv;
            nm += 1;
        }
        j += 1;
    }

    // Nested rollDice calls may have appended more stored results.
    let cur = stored_count(g, h);
    let mut vals = [0i32; MAX_STORED];
    let mut i = 0;
    while i < cur {
        vals[i] = stored_get(g, h, i);
        i += 1;
    }

    let mut i = 0;
    while i < cur {
        let original = vals[i];
        let mut v = original;
        let mut k = 0;
        while k < nm {
            if old_vals[k] == original {
                v = new_vals[k];
                break;
            }
            k += 1;
        }
        if v != original {
            stored_set(g, h, i, v)?;
        }
        i += 1;
    }

    Ok(())
}

pub fn roll_dice(g: &mut G, it: &mut It, o: Ix) -> R {
    let amount = g.n(o, K::Amount_, it, 1);
    let sides = g.n(o, K::Sides_, it, 6);
    let players = g.objs(it, o, D::You);
    let remember_highest = g.o(o, K::RememberHighestPlayer_) == Some(1);
    let reroll = g.o(o, K::RerollResults_) == Some(1);

    let mut ps = [0u8; 8];
    let mut results = [0i32; 8];
    let mut n = 0usize;

    for r in players.s() {
        let Some(p) = r.player() else { continue };

        if reroll {
            reroll_dice(g, it, o, p, sides)?;
        } else {
            if n >= ps.len() {
                break;
            }
            let mut natural = [0i32; MAX_ROLLS];
            let mut natural_n = 0usize;
            let result = roll_one(g, it, o, p, amount, sides, &mut natural, &mut natural_n)?;
            ps[n] = p as u8;
            results[n] = result;
            n += 1;
        }
    }

    if remember_highest && n > 0 {
        let mut highest = 0i32;
        let mut k = 0;
        while k < n {
            if highest < results[k] {
                highest = results[k];
            }
            k += 1;
        }
        let mut k = 0;
        while k < n {
            if results[k] == highest {
                g.rel_add(rel::REM, it.src, pl(ps[k] as usize))?;
            }
            k += 1;
        }
    }

    Ok(())
}

pub fn rolled_die(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool {
    let ps = g.m.abils[ab as usize].params;

    if let Some(v) = g.m.get(ps, K::ValidPlayer_) {
        if !g.is(v, ev.r[tr::PLAYER as usize], it) {
            return false;
        }
    }
    if let Some(v) = g.m.get(ps, K::Sides_) {
        if g.amt(v, it) != ev.k as i32 {
            return false;
        }
    }
    if let Some(v) = g.m.get(ps, K::Result_) {
        if g.amt(v, it) != ev.n as i32 {
            return false;
        }
    }
    if let Some(v) = g.m.get(ps, K::NaturalResult_) {
        if g.amt(v, it) != ev.r[tr::TARGET as usize].u() as i32 {
            return false;
        }
    }
    true
}

pub fn rolled_die_once(g: &G, ab: Ix, it: &It, ev: &Ev) -> bool {
    let ps = g.m.abils[ab as usize].params;

    if let Some(v) = g.m.get(ps, K::ValidPlayer_) {
        if !g.is(v, ev.r[tr::PLAYER as usize], it) {
            return false;
        }
    }
    if let Some(v) = g.m.get(ps, K::Sides_) {
        if g.amt(v, it) != ev.k as i32 {
            return false;
        }
    }
    true
}
