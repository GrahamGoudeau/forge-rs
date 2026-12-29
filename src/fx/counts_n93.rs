use crate::{ir::*, state::*};

// @count CardBasePower card_base_power none
pub fn card_base_power(g: &G, it: &It, _a: u16) -> i32 {
    let r = it.src;
    let f = g.fc(r);
    if f.flags & ff::PTX == 0 {
        return f.p as i32;
    }
    let mut j = f.abils.at;
    let end = f.abils.at + f.abils.n;
    while j < end {
        let a = &g.m.abils[j as usize];
        if a.flags & af::CDA != 0 {
            if let Some(v) = g.m.get(a.params, K::SetPower_) {
                let mut ctx = It::default();
                ctx.src = r;
                ctx.ab = j;
                ctx.ctl = g.ctl(r) as u8;
                return g.amt(v, &ctx);
            }
        }
        j += 1;
    }
    f.p as i32
}
