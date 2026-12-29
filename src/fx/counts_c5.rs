use crate::{ir::*, state::*};

// @count SecondMostProminentColor second_most_prominent_color sel
pub fn second_most_prominent_color(g: &G, it: &It, a: u16) -> i32 {
    let mut n = [0i32; 5];
    for i in bits(g.select(a, g.live(), it)) {
        let c = g.color(g.sref(i));
        let mut k = 0usize;
        while k < 5 {
            if c >> k & 1 != 0 {
                n[k] += 1;
            }
            k += 1;
        }
    }
    let mut i = 1usize;
    while i < 5 {
        let mut j = i;
        while j > 0 && n[j] > n[j - 1] {
            let t = n[j];
            n[j] = n[j - 1];
            n[j - 1] = t;
            j -= 1;
        }
        i += 1;
    }
    n[1]
}

// @count TriggeredCardManaCost triggered_card_mana_cost none
pub fn triggered_card_mana_cost(g: &G, it: &It, _a: u16) -> i32 {
    let r = it.ev[tr::CARD as usize];
    if r.some() { g.cmc(r) } else { 0 }
}
