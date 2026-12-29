// @fx ChooseColor choose_color: Defined ColorsFrom Exclude ExcludeColorsFrom OrColors TwoColors UpTo Random
// @key Exclude color
// @key ColorsFrom def
// @key ExcludeColorsFrom def
// @key OrColors bool
// @key TwoColors bool
// @key UpTo bool
// @key Random bool
use crate::{ir::*, state::*};

const ALL_COLORS: u16 = 0x1f;

/// The color bits of every card in a defined set. Players are ignored.
fn colors_of(g: &G<'_>, d: Ix, it: &It) -> u16 {
    let l = g.defined(d, it);
    let mut mask = 0u16;
    for r in l.s() {
        if r.player().is_none() {
            mask |= g.color(*r) as u16;
        }
    }
    mask
}

/// The n-th set color bit, counting from the least significant color bit.
fn nth_color(mut mask: u16, mut n: usize) -> u16 {
    while mask != 0 {
        let b = 1u16 << mask.trailing_zeros();
        if n == 0 {
            return b;
        }
        n -= 1;
        mask &= mask - 1;
    }
    0
}

pub fn choose_color(g: &mut G, it: &mut It, o: Ix) -> R {
    let mut colors = ALL_COLORS;

    if let Some(d) = g.o(o, K::ColorsFrom_) {
        let c = colors_of(g, d, it);
        if c == 0 {
            return Ok(());
        }
        colors = c;
    }

    if let Some(v) = g.o(o, K::Exclude_) {
        colors &= !(v & ALL_COLORS);
    }

    if let Some(d) = g.o(o, K::ExcludeColorsFrom_) {
        let c = colors_of(g, d, it);
        if c != 0 {
            colors &= !c;
            if colors == 0 {
                return Ok(());
            }
        }
    }

    if colors == 0 {
        return Ok(());
    }

    let up_to = g.o(o, K::UpTo_) == Some(1);
    let two_colors = g.o(o, K::TwoColors_) == Some(1);
    let or_colors = g.o(o, K::OrColors_) == Some(1);
    let random = g.o(o, K::Random_) == Some(1);

    let cnt_min = if up_to {
        0
    } else if two_colors {
        2
    } else {
        1
    };
    let cnt_max = if two_colors {
        2
    } else if or_colors {
        colors.count_ones() as usize
    } else {
        1
    };

    let players = g.objs(it, o, D::You);

    for r in players.s() {
        let Some(p) = r.player() else {
            continue;
        };

        let mut chosen = 0u16;

        if random {
            // Forge removes randomly chosen colors from the shared list, so later
            // players in the same effect choose from what remains.
            for _ in 0..cnt_min {
                if colors == 0 {
                    break;
                }
                let n = colors.count_ones() as usize;
                let bit = nth_color(colors, g.rnd(n));
                chosen |= bit;
                colors &= !bit;
            }
        } else {
            let mut choices = List::new();
            for k in 0..5 {
                let b = 1u16 << k;
                if colors & b != 0 {
                    choices.push(Ref::of(b));
                }
            }

            if choices.n > 0 {
                let picked = g.some_of(Qk::Color, p, it, &choices, cnt_min, cnt_max)?;
                for x in picked.s() {
                    chosen |= x.u() & ALL_COLORS;
                }
            }
        }

        if chosen == 0 {
            return Ok(());
        }

        g.rel_set(rel::COL, it.src, Ref::of(chosen))?;
    }

    Ok(())
}
