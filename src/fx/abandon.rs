// @fx Abandon abandon: Optional RememberAbandoned UnlessCost UnlessPayer UnlessSwitched ConditionCheckSVar ConditionSVarCompare ConditionDefined ConditionPresent
// @key RememberAbandoned bool
use crate::{ir::*, state::*};

pub fn abandon(g: &mut G, it: &mut It, o: Ix) -> R {
    let controller = g.ctl(it.src);

    if g.o(o, K::Optional_).is_some() && !g.yes(Qk::Yes, controller, it)? {
        return Ok(());
    }

    if g.o(o, K::RememberAbandoned_).is_some() {
        g.rel_add(rel::REM, it.src, it.src)?;
    }

    // SchemeDeck aliases zn::NONE in the engine; cease removes the card from its
    // current zone (Command) and advances its zcc without firing a zone-change event.
    g.cease(it.src.e);
    g.touch();
    Ok(())
}
