// @fx RevealHand reveal_hand: Defined Optional RevealType RememberRevealed ImprintRevealed RememberRevealedPlayer
// @key RevealType types
// @key RememberRevealedPlayer bool
use crate::{ir::*, state::*};

fn matches_type(g: &G, r: Ref, list: Ix) -> bool {
    let v = g.m.li(list);
    if v.is_empty() {
        return false;
    }
    let mask = v[0];
    if mask != 0 && g.types(r) & mask != 0 {
        return true;
    }
    for sub in &v[1..] {
        if g.has_sub(r, *sub) {
            return true;
        }
    }
    false
}

/// RevealHandEffect: reveal (or look at) the hand of each targeted/defined player,
/// optionally asking first, optionally filtering by card type, and remembering or
/// imprinting the revealed cards and remembering which player revealed.
pub fn reveal_hand(g: &mut G, it: &mut It, o: Ix) -> R {
    let optional = g.o(o, K::Optional_) == Some(1);
    let reveal_type = g.o(o, K::RevealType_);
    let remember_revealed = g.o(o, K::RememberRevealed_) == Some(1);
    let imprint_revealed = g.o(o, K::ImprintRevealed_) == Some(1);
    let remember_player = g.o(o, K::RememberRevealedPlayer_) == Some(1);

    let found = g.objs(it, o, D::You);
    let mut players = List::new();
    let ap = g.s.ap as usize;
    if found.has(pl(ap)) {
        players.push(pl(ap));
    }
    let other = ap ^ 1;
    if found.has(pl(other)) {
        players.push(pl(other));
    }

    for pr in players.s() {
        let Some(p) = pr.player() else { continue };
        if g.s.lost >> p & 1 != 0 {
            continue;
        }
        if optional && !g.yes(Qk::Yes, p, it)? {
            continue;
        }

        let mut hand = List::new();
        for e in g.list(zn::HAND, p).iter() {
            hand.push(g.now(*e));
        }

        if let Some(list) = reveal_type {
            let mut filtered = List::new();
            for r in hand.s() {
                if matches_type(g, *r, list) {
                    filtered.push(*r);
                }
            }
            hand = filtered;
        }

        if remember_revealed {
            for r in hand.s() {
                g.rel_add(rel::REM, it.src, *r)?;
            }
        }
        if imprint_revealed {
            for r in hand.s() {
                g.rel_add(rel::IMP, it.src, *r)?;
            }
        }
        if remember_player {
            g.rel_add(rel::REM, it.src, pl(p))?;
        }
    }
    Ok(())
}
