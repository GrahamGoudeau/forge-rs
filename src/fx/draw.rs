// @fx Draw draw: NumCards Defined OptionalDecider Upto RememberDrawn
// @key Upto bool
// @key RememberDrawn bool
// Draw: NumCards$ cards for each Defined$ player (default you).
// OptionalDecider$/Upto$ make the draw optional; RememberDrawn$ remembers the cards actually drawn.
use crate::{ir::*, state::*};

pub fn draw(g: &mut G, it: &mut It, o: Ix) -> R {
    let num = g.n(o, K::NumCards_, it, 1);
    let upto = g.o(o, K::Upto_) == Some(1);
    let optional = g.o(o, K::OptionalDecider_).is_some() || upto;
    let remember = g.o(o, K::RememberDrawn_) == Some(1);
    let who = if let Some(d) = g.o(o, K::Defined_) {
        g.defined(d, it)
    } else {
        g.objs(it, o, D::You)
    };

    // Forge sorts the list APNAP, then iterates it as a linked set while
    // multiplying each player's share by how often that player occurs in it.
    let ap = g.s.ap as usize;
    for k in 0..2 {
        let p = (ap + k) & 1;
        let mut freq = 0i32;
        for j in 0..who.n {
            if who.v[j].player() == Some(p) {
                freq += 1;
            }
        }
        if freq == 0 || g.s.lost & (1u8 << p) != 0 {
            continue;
        }

        let mut actual = num * freq;

        if optional && !upto && !can_draw(g, p, actual) {
            continue;
        }
        if optional && !g.yes(Qk::Yes, p, it)? {
            continue;
        }
        if upto {
            actual = can_draw_amount(g, p, actual);
        }
        if actual <= 0 {
            continue;
        }
        if upto {
            actual = g.num(Qk::Number, p, it, 0, actual)?;
        }

        if g.draw_replaced(p, actual, it)? {
            continue;
        }
        for _ in 0..actual {
            let r = g.draw(p, it)?;
            if remember && r.some() {
                g.rel_add(rel::REM, it.src, r)?;
            }
        }
    }
    Ok(())
}

// Player.canDraw(n): n <= 0 is allowed; otherwise enough cards must remain.
// The engine has no static CantDraw ability, so the library check is the whole condition.
fn can_draw(g: &G, p: usize, n: i32) -> bool {
    n <= 0 || g.list(zn::LIB, p).len() as i32 >= n
}

// Forge caps an "up to" choice by StaticAbilityCantDraw.canDrawAmount, which in
// this engine is only limited by how many cards can actually be drawn.
fn can_draw_amount(g: &G, p: usize, n: i32) -> i32 {
    if n <= 0 {
        return n;
    }
    n.min(g.list(zn::LIB, p).len() as i32)
}
