use crate::{ir::*, state::*};

// @test Activated activated word~
pub fn activated(g: &G, r: Ref, it: &It, a: u16) -> bool {
    if a != W::_YouCtrl {
        return false;
    }
    let Some(k) = g.on_stack(r) else {
        return false;
    };
    let s = &g.s.st[k];
    s.k == Ak::Act && s.ctl == it.ctl
}

// @test Triggered triggered word~
pub fn triggered(g: &G, r: Ref, it: &It, a: u16) -> bool {
    if a != W::_YouCtrl {
        return false;
    }
    let Some(k) = g.on_stack(r) else {
        return false;
    };
    let s = &g.s.st[k];
    s.k == Ak::Trig && s.ctl == it.ctl
}
