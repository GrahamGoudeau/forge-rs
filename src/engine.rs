// Function types the generated vocabularies point at.
use crate::state::*;
/// An effect step. Runs with `it.d` set to the step.
pub type Fx = for<'m> fn(&mut G<'m>, &mut It, crate::ir::Ix) -> R;
/// Does this trigger ability match the event?
pub type TrigFn = for<'m> fn(&G<'m>, crate::ir::Ix, &It, &Ev) -> bool;
/// Does this replacement apply to the event being replaced (`G.rev`)?
pub type ReplFn = for<'m> fn(&G<'m>, crate::ir::Ix, &It) -> bool;
pub type TestFn = for<'m> fn(&G<'m>, Ref, &It, u16) -> bool;
pub type CountFn = for<'m> fn(&G<'m>, &It, u16) -> i32;
use crate::ir::*;
// Helpers every effect uses.
impl<'m> G<'m> {
    /// An option of step `o`.
    #[inline] pub fn o(&self, o: Ix, k: K) -> Option<u16> { self.m.get(self.m.ops[o as usize].params, k) }
    /// An amount option, or `d` when absent.
    #[inline] pub fn n(&self, o: Ix, k: K, it: &It, d: i32) -> i32 { self.o(o, k).map_or(d, |a| self.amt(a, it)) }
    /// What a step acts on: its targets if it targets, else `Defined$`, else `dflt` (SelfCard, You or None).
    pub fn objs(&self, it: &It, o: Ix, dflt: D) -> List {
        if self.m.ops[o as usize].tgt != 0 { let mut l = List::new(); for k in 0..it.nt as usize { if it.td[k] == it.d && it.t[k].some() { l.push(it.t[k]); } } return l; }
        if let Some(d) = self.o(o, K::Defined_) { return self.defined(d, it); }
        match dflt { D::SelfCard => List::one(it.src), D::You => List::one(pl(it.ctl as usize)), _ => List::new() }
    }
    pub fn divided(&self, _it: &It, o: Ix) -> bool { let t = self.m.ops[o as usize].tgt; t != 0 && self.m.tgts[t as usize].flags & tf::DIVIDED != 0 }
    /// The share of a divided effect given to this target.
    pub fn share(&self, it: &It, r: Ref) -> Option<i32> { (0..it.nt as usize).find(|k| it.td[*k] == it.d && it.t[*k] == r).map(|k| it.dv[k] as i32) }
    /// `Duration$` of a step as a state.rs `dur`; absent means until end of turn.
    pub fn dur(&self, o: Ix) -> u8 { match self.o(o, K::Duration_) { None => dur::EOT, Some(W::Permanent) => dur::PERM, Some(W::UntilHostLeavesPlay) => dur::HOST, Some(W::UntilYourNextTurn) => dur::NEXT, Some(W::UntilEndOfCombat) => dur::COMBAT, Some(W::UntilTheEndOfYourNextTurn) => dur::NEXTEND, Some(W::UntilHostLeavesPlayOrEOT) => dur::HOSTEOT, Some(W::AsLongAsInPlay) => dur::HOST, Some(_) => dur::EOT } }
}
// @key Defined def
