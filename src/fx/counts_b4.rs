use crate::{ir::*, state::*};

// @count AbilityYouCtrl ability_you_ctrl words
pub fn ability_you_ctrl(g: &G, it: &It, a: u16) -> i32 {
    let base = g.live() & g.s.ctl[it.ctl as usize] & g.s.ty[0];
    let mut n = 0;
    for &w in g.m.li(a) {
        let bit = match w {
            W::Flying => kw::FLYING,
            W::Trample => kw::TRAMPLE,
            W::Haste => kw::HASTE,
            W::Vigilance => kw::VIGILANCE,
            W::Lifelink => kw::LIFELINK,
            W::Deathtouch => kw::DEATHTOUCH,
            W::First_Strike => kw::FIRST,
            W::Double_Strike => kw::DOUBLE,
            W::Reach => kw::REACH,
            W::Defender => kw::DEFENDER,
            W::Menace => kw::MENACE,
            W::Hexproof => kw::HEXPROOF,
            W::Shroud => kw::SHROUD,
            W::Indestructible => kw::INDESTRUCTIBLE,
            W::Flash => kw::FLASH,
            W::Fear => kw::FEAR,
            W::Intimidate => kw::INTIMIDATE,
            W::Shadow => kw::SHADOW,
            W::Horsemanship => kw::HORSEMANSHIP,
            W::Skulk => kw::SKULK,
            W::Infect => kw::INFECT,
            W::Wither => kw::WITHER,
            W::Changeling => kw::CHANGELING,
            W::Phasing => kw::PHASING,
            W::Convoke => kw::CONVOKE,
            W::Delve => kw::DELVE,
            W::Improvise => kw::IMPROVISE,
            W::Split_second => kw::SPLITSECOND,
            W::Devoid => kw::DEVOID,
            W::Decayed => kw::DECAYED,
            W::Exalted => kw::EXALTED,
            W::Flanking => kw::FLANKING,
            W::Prowess => kw::PROWESS,
            W::Banding => kw::BANDING,
            W::Retrace => kw::RETRACE,
            W::Cascade => kw::CASCADE,
            W::Storm => kw::STORM,
            W::Persist => kw::PERSIST,
            W::Undying => kw::UNDYING,
            W::Melee => kw::MELEE,
            W::Dethrone => kw::DETHRONE,
            W::Evolve => kw::EVOLVE,
            W::Riot => kw::RIOT,
            W::Exploit => kw::EXPLOIT,
            W::Training => kw::TRAINING,
            W::Mentor => kw::MENTOR,
            W::Cipher => kw::CIPHER,
            W::Gravestorm => kw::GRAVESTORM,
            W::Rebound => kw::REBOUND,
            W::Fuse => kw::FUSE,
            W::Aftermath => kw::AFTERMATH,
            W::Ascend => kw::ASCEND,
            W::Start_your_engines => kw::START,
            W::Living_Weapon => kw::LIVING,
            W::CumulativeHack => kw::CUMULATIVE,
            W::CantBlock => kw::NOBLOCK,
            W::CantAttack => kw::NOATTACK,
            W::Unblockable => kw::UNBLOCKABLE,
            W::CantRegenerate => kw::NOREGEN,
            W::CanAttackWall => kw::ATTACKWALL,
            W::Enlist => kw::ENLIST,
            W::Soulbond => kw::SOULBOND,
            _ => 0,
        };
        if bit != 0 && bits(base).any(|i| g.kwo(g.sref(i)) & bit != 0) {
            n += 1;
        }
    }
    n
}

// @count ExactManaCostGraveyard exact_mana_cost_graveyard sel
pub fn exact_mana_cost_graveyard(g: &G, it: &It, a: u16) -> i32 {
    let mut costs = [0u16; NE];
    let mut n = 0usize;
    for p in 0..2 {
        for &e in g.list(zn::GY, p) {
            let r = g.now(e);
            if !g.is(a, r, it) {
                continue;
            }
            let f = g.fc(r);
            if f.flags & ff::NOCOST != 0 {
                continue;
            }
            let mut seen = false;
            for k in 0..n {
                if costs[k] == f.cost {
                    seen = true;
                    break;
                }
            }
            if !seen {
                costs[n] = f.cost;
                n += 1;
            }
        }
    }
    n as i32
}

// @count FinishedEndOfTurnsThisTurn finished_end_of_turns_this_turn none
pub fn finished_end_of_turns_this_turn(g: &G, _it: &It, _a: u16) -> i32 {
    (g.s.ph == ph::CLEAN) as i32
}

// @count FinishedUpkeepsThisTurn finished_upkeeps_this_turn none
pub fn finished_upkeeps_this_turn(g: &G, _it: &It, _a: u16) -> i32 {
    (g.s.ph != ph::UNTAP && g.s.ph != ph::UPKEEP) as i32
}
