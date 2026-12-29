// @fx ExchangeZone exchange_zone: Zone2 Object ValidExchange Mandatory
// @key Zone2 zone
// @key ValidExchange sel
use crate::{ir::*, state::*};

/// Is this object currently in zone `z`?
fn in_zone(g: &G, r: Ref, z: u8) -> bool {
    if r.e < 3 || !g.cur(r) {
        return false;
    }
    if z == zn::BF {
        g.bf(r).is_some()
    } else {
        g.s.zone[r.e as usize] == z
    }
}

/// Cards in player `p`'s zone `z`, optionally filtered by the ValidExchange selector.
fn candidates(g: &G, z: u8, p: usize, sel: Option<Ix>, it: &It) -> List {
    let mut l = List::new();
    match z {
        zn::BF => {
            for i in bits(g.live() & g.s.ctl[p]) {
                let r = g.sref(i);
                if sel.map_or(true, |s| g.is(s, r, it)) {
                    l.push(r);
                }
            }
        }
        zn::LIB | zn::HAND | zn::GY | zn::EXILE => {
            for e in g.list(z, p) {
                let r = g.now(*e);
                if sel.map_or(true, |s| g.is(s, r, it)) {
                    l.push(r);
                }
            }
        }
        _ => {}
    }
    l
}

pub fn exchange_zone(g: &mut G, it: &mut It, o: Ix) -> R {
    let p = it.ctl as usize;

    // Object defaults to the host card; only the first defined card is used.
    let r1 = match g.o(o, K::Object_) {
        Some(d) => {
            let l = g.defined(d, it);
            if l.n == 0 { NO } else { l.v[0] }
        }
        None => it.src,
    };

    // Zone1 is left unsupported (only Ante is used in scripts, which the engine cannot store);
    // without that option Forge defaults to the battlefield.
    if r1.e < 3
        || !g.cur(r1)
        || g.bf(r1).is_none()
        || g.s.own[r1.e as usize] as usize != p
    {
        return Ok(());
    }

    // Zone2 defaults to the hand.
    let z2 = g.o(o, K::Zone2_).unwrap_or(zn::HAND as u16) as u8;
    let sel = g.o(o, K::ValidExchange_);
    let list = candidates(g, z2, p, sel, it);
    if list.n == 0 {
        return Ok(());
    }

    // Forge uses sa.hasParam("Mandatory"): present means mandatory even if its value is false.
    let may_skip = g.o(o, K::Mandatory_).is_none();
    let r2 = g.one_of(Qk::Card, p, it, &list, may_skip)?;
    if !r2.some() || !in_zone(g, r2, z2) {
        return Ok(());
    }

    // Zone1 is the battlefield here. An exchange entirely within the battlefield changes nothing.
    if z2 == zn::BF {
        return Ok(());
    }

    // Exchange zones in Forge's order.
    g.mv(r1, z2, it)?;
    g.mv_at(r2, zn::BF, 0, p, it)?;
    Ok(())
}
