// @fx ReorderZone reorder_zone: Zone Defined Random
use crate::{ir::*, state::*};

pub fn reorder_zone(g: &mut G, it: &mut It, o: Ix) -> R {
    // `Zone` already exists as a `zones` key, so the value comes back as a bit mask.
    let mut zm = g.o(o, K::Zone_).unwrap_or(0);
    // True means random ordering; absent or False means the player chooses the order.
    let random = g.o(o, K::Random_) == Some(1);
    let players = g.objs(it, o, D::You);

    while zm != 0 {
        let z = zm.trailing_zeros() as u8;
        zm &= zm - 1;
        for r in players.s() {
            let Some(p) = r.player() else { continue };
            reorder_player_zone(g, p, z, random, it)?;
        }
    }
    Ok(())
}

fn reorder_player_zone(g: &mut G, p: usize, z: u8, random: bool, it: &It) -> R {
    // Battlefield order is not represented, and the stack/command zone are not player zone lists here.
    if z == zn::BF || z > zn::EXILE {
        return Ok(());
    }

    let n = g.list(z, p).len();
    if n == 0 {
        if z == zn::LIB && random {
            g.shuffle(p);
        }
        return Ok(());
    }

    let mut original = [0u8; 128];
    for (i, &e) in g.list(z, p).iter().enumerate() {
        if i < original.len() {
            original[i] = e;
        }
    }

    let mut order = [0u8; 128];
    if random {
        order[..n].copy_from_slice(&original[..n]);
        let mut i = n;
        while i > 1 {
            i -= 1;
            let j = g.rnd(i + 1);
            order.swap(i, j);
        }
    } else {
        ask_order(g, p, it, &original[..n], &mut order)?;
    }

    for &e in &original[..n] {
        g.zdel(z, p, e);
    }
    for i in 0..n {
        g.zadd(z, p, order[i], i)?;
    }

    if z == zn::LIB {
        if random {
            g.shuffle(p);
        } else {
            // The controller ordered the whole library, so the engine must not
            // randomize it when the cards are later looked at or drawn.
            g.s.kn[p] = n as u8;
            g.s.kb[p] = 0;
        }
    }
    g.touch();
    Ok(())
}

fn ask_order(g: &mut G, p: usize, it: &It, ents: &[u8], out: &mut [u8; 128]) -> R {
    let n = ents.len();
    let mut rest = [0u8; 128];
    rest[..n].copy_from_slice(ents);

    let mut rem = n;
    for pos in 0..n {
        if rem == 1 {
            out[pos] = rest[0];
            rem = 0;
            break;
        }

        let mut opts = [0u16; 128];
        for j in 0..rem {
            opts[j] = g.now(rest[j]).u();
        }

        let k = g.pick(Qk::Order, p, it, &opts[..rem])?;
        out[pos] = rest[k];
        rest.copy_within(k + 1..rem, k);
        rem -= 1;
    }
    Ok(())
}
