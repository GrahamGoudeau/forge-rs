// @fx Unattach unattach: Defined
use crate::{ir::*, state::*};

/// Detach each defined or targeted object that is still the same object on the
/// battlefield and is currently attached to an entity.
pub fn unattach(g: &mut G, it: &mut It, o: Ix) -> R {
    let l = g.objs(it, o, D::SelfCard);
    for k in 0..l.n {
        let r = l.v[k];
        let Some(i) = g.bf(r) else { continue };
        if g.s.att[i].some() {
            g.s.att[i] = NO;
            g.dirt();
        }
    }
    Ok(())
}
