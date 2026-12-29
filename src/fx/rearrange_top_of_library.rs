// @fx RearrangeTopOfLibrary rearrange_top_of_library: NumCards Defined MayShuffle RearrangePlayer
// @key MayShuffle bool
// @key RearrangePlayer def
use crate::{ir::*, state::*};

pub fn rearrange_top_of_library(g: &mut G, it: &mut It, o: Ix) -> R {
    let num_cards = g.n(o, K::NumCards_, it, 0).max(0) as usize;
    let may_shuffle = g.o(o, K::MayShuffle_) == Some(1);

    let arranger = match g.o(o, K::RearrangePlayer_) {
        Some(d) => match g.defined(d, it).s().iter().find_map(|r| r.player()) {
            Some(p) => p,
            None => return Ok(()),
        },
        None => it.ctl as usize,
    };

    let targets = g.objs(it, o, D::You);
    for r in targets.s() {
        let Some(p) = r.player() else {
            continue;
        };
        if (g.s.lost >> p) & 1 != 0 {
            continue;
        }

        let mut remaining = g.top(p, num_cards)?;
        while remaining.n > 0 {
            let chosen = if remaining.n == 1 {
                remaining.v[0]
            } else {
                g.one_of(Qk::Order, arranger, it, &remaining, false)?
            };

            let mut k = 0;
            while k < remaining.n && remaining.v[k] != chosen {
                k += 1;
            }
            if k < remaining.n {
                remaining.v.copy_within(k + 1..remaining.n, k);
                remaining.n -= 1;
            }

            g.mv_at(chosen, zn::LIB, usize::MAX, p, it)?;
        }

        if may_shuffle && g.yes(Qk::Shuffle, arranger, it)? {
            g.shuffle(p);
        }
    }

    Ok(())
}
