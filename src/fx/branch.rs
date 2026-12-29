// @fx Branch branch: BranchConditionSVar BranchConditionSVarCompare TrueSubAbility FalseSubAbility
// @key BranchConditionSVar amt
// @key BranchConditionSVarCompare cmp
// @key TrueSubAbility op
// @key FalseSubAbility op
use crate::{ir::*, state::*};

pub fn branch(g: &mut G, it: &mut It, o: Ix) -> R {
    let value = g.n(o, K::BranchConditionSVar_, it, 0);
    let taken = match g.o(o, K::BranchConditionSVarCompare_) {
        Some(cmp) => g.cmp(cmp, value, it),
        None => value >= 1, // Forge's default is GE1
    };

    let sub = if taken {
        g.o(o, K::TrueSubAbility_)
    } else {
        g.o(o, K::FalseSubAbility_)
    };

    if let Some(sub) = sub {
        if sub != 0 {
            // Resolve as an additional sub-ability at the next chain step, so targets
            // chosen for the Branch step remain visible as Targeted/ParentTarget.
            let step = it.d + 1;
            g.run(it, sub, step)?;
        }
    }

    Ok(())
}
