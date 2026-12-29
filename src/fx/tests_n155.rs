use crate::{ir::*, state::*};

// @test hasKeywordEnchant has_keyword_enchant none~
pub fn has_keyword_enchant(g: &G, r: Ref, _it: &It, _a: u16) -> bool {
    if r.player().is_some() {
        return false;
    }
    let e = g.fc(r).enchant;
    if e == 0 {
        return false;
    }
    let j = e as usize;
    if j + 1 >= N_SEL {
        return false;
    }
    g.m.sels[j] == S::Types(ty::CREATURE) && g.m.sels[j + 1] == S::End
}
