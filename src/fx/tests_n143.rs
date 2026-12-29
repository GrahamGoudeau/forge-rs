use crate::{ir::*, state::*};

fn is_phased_out(g: &G, r: Ref) -> bool {
    if r.player().is_some() {
        return false;
    }
    let e = r.e as usize;
    if e == 0 || e >= NE || !g.cur(r) || g.s.zone[e] != zn::BF {
        return false;
    }
    let i = g.lki(r);
    i != NOS && (g.s.phased >> i) & 1 != 0
}

// @test tokenCreated token_created none
pub fn token_created(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() || is_phased_out(g, r) {
        return false;
    }
    let e = r.e as usize;
    if e == 0 || e >= NE {
        return false;
    }
    let is_token = (g.s.etok[e / 64] >> (e % 64)) & 1 != 0
        || (g.fc(r).flags & ff::TOKEN) != 0;
    if !is_token {
        return false;
    }
    if let Some(k) = g.on_stack(r) {
        if g.s.st[k].flags & itf::COPY != 0 {
            return false;
        }
    }
    true
}

// @test ThisTurnEnteredFrom_Graveyard this_turn_entered_from_graveyard none
pub fn this_turn_entered_from_graveyard(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() || r.e == 0 || is_phased_out(g, r) {
        return false;
    }
    let e = r.e;
    let moves = &g.s.mvlog[..g.s.nmv as usize];
    if g.cur(r) {
        let z = g.s.zone[e as usize];
        let mut last = None;
        for &(ce, mv) in moves {
            if ce == e {
                last = Some(mv);
            }
        }
        match last {
            Some(mv) => (mv >> 4) == zn::GY && (mv & 15) == z,
            None => false,
        }
    } else {
        let i = g.lki(r);
        if i == NOS || g.s.tin[i] != g.s.turn {
            return false;
        }
        moves.iter().any(|&(ce, mv)| {
            ce == e && (mv >> 4) == zn::GY && (mv & 15) == zn::BF
        })
    }
}

// @test basePowerEQ1 base_power_eq1 none
pub fn base_power_eq1(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() || r.e == 0 || is_phased_out(g, r) {
        return false;
    }
    let power = if let Some(i) = g.bf(r) {
        g.bc.pw[i] as i32
    } else if !g.cur(r) {
        let i = g.lki(r);
        if i != NOS {
            g.bc.pw[i] as i32
        } else {
            g.power(r)
        }
    } else {
        g.power(r)
    };
    power == 1
}
