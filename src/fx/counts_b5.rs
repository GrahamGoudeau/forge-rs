use crate::{ir::*, state::*};

// @count TotalTurns total_turns none
pub fn total_turns(g: &G, _it: &It, _a: u16) -> i32 {
    g.s.turn as i32
}

// @count TriggeredManaCostDevotion triggered_mana_cost_devotion color
pub fn triggered_mana_cost_devotion(g: &G, it: &It, a: u16) -> i32 {
    let r = it.ev[tr::CARD as usize];
    if !r.some() {
        return 0;
    }
    let cost = g.fc(r).cost;
    let m = &g.m.manas[cost as usize];
    let colors = a as u8;
    let mut n = 0;
    for i in 0..5 {
        if colors & (1 << i) != 0 {
            n += m.c[i] as i32;
        }
    }
    for h in m.hy {
        if h & 0x1f & colors != 0 {
            n += 1;
        }
    }
    n
}
