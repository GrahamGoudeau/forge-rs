// @fx BidLife bid_life: BidSubAbility OtherBidder
// @key BidSubAbility op
// @key OtherBidder def
use crate::{ir::*, state::*};

pub fn bid_life(g: &mut G, it: &mut It, o: Ix) -> R {
    let activator = it.ctl as usize;
    let mut bidders = List::new();

    if let Some(d) = g.o(o, K::OtherBidder_) {
        bidders.push(pl(activator));
        let others = g.defined(d, it);
        for r in others.s() {
            if let Some(p) = r.player() {
                let q = pl(p);
                if !bidders.has(q) {
                    bidders.push(q);
                }
            }
        }
    } else {
        // Players in turn order, rotated so the activator starts. With two players
        // this is the activator followed by the other player.
        bidders.push(pl(activator));
        bidders.push(pl(activator ^ 1));
    }

    let mut winner = activator;
    // StartBidding is omitted, so Forge's default of 0 applies.
    let mut bid: i32 = 0;
    let mut will_bid = true;

    while will_bid {
        will_bid = false;
        for k in 0..bidders.n {
            let Some(p) = bidders.v[k].player() else { continue };

            // The current high bidder cannot top their own bid; Forge's
            // confirmBidAction declines immediately for that player.
            if p == winner {
                continue;
            }
            // a bid must be payable: no more life than the bidder has (119.4)
            if bid + 1 > g.s.life[p] as i32 {
                continue;
            }

            if g.yes(Qk::Yes, p, it)? {
                will_bid = true;
                let raise = g.num(Qk::Number, p, it, 1, 9)?;
                bid += raise;
                winner = p;
            }
        }
    }

    // host.setChosenNumber(bid)
    g.rel_set(rel::NUM, it.src, Ref::of(bid as u16))?;
    // host.addRemembered(winner)
    g.rel_add(rel::REM, it.src, pl(winner))?;

    if let Some(sub_op) = g.o(o, K::BidSubAbility_) {
        let mut sub_it = *it;
        let d = sub_it.d.saturating_add(1);
        g.run(&mut sub_it, sub_op, d)?;
    }

    // host.clearRemembered()
    g.rel_clear(rel::REM, it.src);
    Ok(())
}
