use crate::{ir::*, state::*};

// @test NoAbilities no_abilities none
pub fn no_abilities(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() || !r.some() {
        return false;
    }
    if let Some(i) = g.bf(r) {
        return (g.s.noab >> i) & 1 != 0;
    }
    let i = g.lki(r);
    if i != NOS && g.cur(r) && (g.s.phased >> i) & 1 != 0 {
        return false;
    }
    let f = g.fc(r);
    f.abils.n == 0
        && g.kwo(r) == 0
        && f.kick == 0
        && f.fb == 0
        && f.warp == 0
        && f.enchant == 0
}

// @test DefendingPlayerCtrl defending_player_ctrl none
pub fn defending_player_ctrl(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() || !r.some() {
        return false;
    }
    let i = g.lki(r);
    if i != NOS && g.cur(r) && (g.s.phased >> i) & 1 != 0 {
        return false;
    }
    if g.s.ph < ph::BEGIN || g.s.ph > ph::ENDC {
        return false;
    }
    let controller = g.ctl(r);
    let mut attackers = g.s.atk;
    while attackers != 0 {
        let k = attackers.trailing_zeros() as usize;
        attackers &= attackers - 1;
        let defender = g.s.dfn[k];
        if defender.some() && g.ctl(defender) == controller {
            return true;
        }
    }
    false
}


