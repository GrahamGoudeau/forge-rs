// @fx PeekAndReveal peek_and_reveal: Defined PeekAmount RevealValid RevealOptional NoReveal RememberRevealed RememberPeeked ImprintRevealed
// @key PeekAmount amt
// @key RevealValid sel
// @key RevealOptional bool
// @key NoReveal bool
// @key RememberRevealed bool
// @key RememberPeeked bool
// @key ImprintRevealed bool
use crate::{ir::*, state::*};

pub fn peek_and_reveal(g: &mut G, it: &mut It, o: Ix) -> R {
    let remember_revealed = g.o(o, K::RememberRevealed_) == Some(1);
    let imprint_revealed = g.o(o, K::ImprintRevealed_) == Some(1);
    let no_reveal = g.o(o, K::NoReveal_) == Some(1);
    let reveal_optional = g.o(o, K::RevealOptional_) == Some(1);
    let remember_peeked = g.o(o, K::RememberPeeked_) == Some(1);
    let reveal_valid = g.o(o, K::RevealValid_);

    let mut num_peek = g.n(o, K::PeekAmount_, it, 1);
    let players = g.objs(it, o, D::You);
    let peeking_player = it.ctl as usize;

    for pr in players.s() {
        let Some(p) = pr.player() else { continue };

        let zone_len = g.list(zn::LIB, p).len() as i32;
        num_peek = num_peek.min(zone_len);
        let take = num_peek.max(0) as usize;

        let peeked = g.top(p, take)?;

        let mut revealable = List::new();
        for r in peeked.s() {
            let ok = match reveal_valid {
                Some(sel) => g.is(sel, *r, it),
                None => true,
            };
            if ok {
                revealable.push(*r);
            }
        }

        let mut do_reveal = !no_reveal && revealable.n > 0;
        if do_reveal && reveal_optional {
            do_reveal = g.yes(Qk::Yes, peeking_player, it)?;
        }

        if do_reveal {
            if remember_revealed {
                for r in revealable.s() {
                    g.rel_add(rel::REM, it.src, *r)?;
                }
            }
            if imprint_revealed {
                for r in revealable.s() {
                    g.rel_add(rel::IMP, it.src, *r)?;
                }
            }
        } else if remember_peeked {
            for r in revealable.s() {
                g.rel_add(rel::REM, it.src, *r)?;
            }
        }
    }

    Ok(())
}
