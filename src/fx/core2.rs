// Core effects that need engine state: transforming, regeneration and prevention shields, playing a card from an effect, token copies.
// @fx SetState set_state: Mode Defined RememberChanged
// @fx Regenerate regenerate: Defined
// @fx PreventDamage prevent: Amount Defined
// @fx ReplaceCounter replace_counter: Amount ValidCounterType ChooseCounter
// @key ChooseCounter bool
// @fx Play play: Defined Valid ValidZone ValidSA Optional WithoutManaCost Amount Controller
// @fx CopyPermanent copy_permanent: Defined NumCopies Controller TokenTapped SetPower SetToughness
// @key SetPower amt
// @key SetToughness amt
// @key Mode word
// @key RememberChanged bool
// @key Valid sel
// @key ValidZone zones
// @key ValidSA sel
// @key Optional bool
// @key WithoutManaCost bool
// @key Controller def
// @key NumCopies amt
use crate::{ir::*, state::*};
/// Transform (712) or flip (710) turns the permanent to its other face; turning face up shows its face. It stays the same object.
pub fn set_state(g: &mut G, it: &mut It, o: Ix) -> R {
    let w = g.o(o, K::Mode_); let rem = g.o(o, K::RememberChanged_) == Some(1);
    for r in g.objs(it, o, D::SelfCard).s() { let Some(i) = g.bf(*r) else { continue }; let f = &g.m.faces[g.s.face[i] as usize];
        let done = match w { Some(W::Transform) if f.flags & ff::DOUBLE != 0 && f.other != 0 => { g.s.face[i] = f.other; true } Some(W::Flip) if f.flags & ff::FLIP != 0 && f.other != 0 => { g.s.face[i] = f.other; true } Some(W::TurnFaceUp) if g.s.fd >> i & 1 != 0 => { g.s.fd &= !(1 << i); true } Some(W::Transform) | Some(W::Flip) | Some(W::TurnFaceUp) => false, _ => return Err(crate::state::bug()) };
        if done { g.dirt(); if rem { g.rel_add(rel::REM, it.src, *r)?; } } }
    Ok(())
}
/// A regeneration shield until end of turn (701.19): the next destruction is replaced (zone.rs destroy).
pub fn regenerate(g: &mut G, it: &mut It, o: Ix) -> R { for r in g.objs(it, o, D::SelfCard).s() { if g.bf(*r).is_some() { g.tmp_add(Tmp { r: *r, k: Tk::Regen, dur: dur::EOT, a: 1, b: 0, ts: 0, src: it.src, who: it.ctl, turn: 0 })?; } } Ok(()) }
/// Prevent the next N damage to each object or player this turn (Amount$ All: all of it). Divided shields take each target's share.
pub fn prevent(g: &mut G, it: &mut It, o: Ix) -> R {
    let all = g.o(o, K::Amount_).map_or(false, |a| matches!(g.m.amts[a as usize], A::All)); let n = g.n(o, K::Amount_, it, 0);
    for r in g.objs(it, o, D::None).s() { let v = if all { i16::MAX as i32 } else if g.divided(it, o) { g.share(it, *r).unwrap_or(0) } else { n }; if v > 0 { g.tmp_add(Tmp { r: *r, k: Tk::Prevent, dur: dur::EOT, a: v.min(i16::MAX as i32) as i16, b: 0, ts: 0, src: it.src, who: it.ctl, turn: 0 })?; } }
    Ok(())
}
/// Cast (or play) cards now, ignoring timing: Defined$ cards or Valid$ cards in ValidZone$, up to Amount$, optionally, perhaps for free.
pub fn play(g: &mut G, it: &mut It, o: Ix) -> R {
    let who = g.o(o, K::Controller_).and_then(|d| g.defined(d, it).s().first().and_then(|r| r.player())).unwrap_or(it.ctl as usize);
    let mut l = match g.o(o, K::Defined_) { Some(d) => g.defined(d, it), None => match g.o(o, K::Valid_) { Some(s) => g.find(g.o(o, K::ValidZone_).map_or(1 << zn::EXILE, |z| z as u8), s, it), None => g.objs(it, o, D::None) } };
    let spell_only = g.o(o, K::ValidSA_); if let Some(s) = spell_only { let mut k = 0; for q in 0..l.n { let r = l.v[q]; g.as_spell = r; let ok = g.fc(r).types & ty::LAND == 0 && g.is(s, r, it); g.as_spell = NO; if ok { l.v[k] = r; k += 1; } } l.n = k; }
    let max = g.o(o, K::Amount_).map_or(1, |a| if matches!(g.m.amts[a as usize], A::All) { NLIST as i32 } else { g.amt(a, it) }).max(0) as usize; let free = g.o(o, K::WithoutManaCost_) == Some(1); let opt = g.o(o, K::Optional_) == Some(1);
    let mut done = 0; while done < max && l.n > 0 {
        let r = if l.n == 1 && !opt { l.v[0] } else { g.one_of(Qk::Card, who, it, &l, opt)? }; if !r.some() { break; }
        let i = l.s().iter().position(|x| *x == r).unwrap(); l.v.copy_within(i + 1..l.n, i); l.n -= 1; if !g.cur(r) { continue; }
        let f = g.fc(r); let fi = { let j = g.lki(r); if j != NOS { g.s.face[j] } else { g.s.ef[r.e as usize] } };
        let a = if f.types & ty::LAND != 0 { Act { k: 1, kind: 0, r, ab: 0, face: fi } } else { Act { k: 2, kind: free as u8, r, ab: f.spell, face: fi } };
        if a.k == 1 { g.s.lands[who] = g.s.lands[who].saturating_sub(1); } // an effect's land play does not use up the land drop
        if g.take(who, a)? { done += 1; }
    }
    Ok(())
}
/// Tokens that are copies of permanents (707.2): the copiable values are the original's face.
pub fn copy_permanent(g: &mut G, it: &mut It, o: Ix) -> R {
    let n = g.n(o, K::NumCopies_, it, 1); let who = g.o(o, K::Controller_).and_then(|d| g.defined(d, it).s().first().and_then(|r| r.player())).unwrap_or(it.ctl as usize); let tapped = g.o(o, K::TokenTapped_) == Some(1); let (sp, st) = (g.o(o, K::SetPower_).map(|a| g.amt(a, it) as i16), g.o(o, K::SetToughness_).map(|a| g.amt(a, it) as i16));
    for r in g.objs(it, o, D::SelfCard).s() { let j = g.lki(*r); let face = if j != NOS { g.s.face[j] } else { g.s.ef[r.e as usize] }; for _ in 0..n { g.etbtap = tapped; let x = g.token(face, who, it)?; g.etbtap = false; if x.some() && (sp.is_some() || st.is_some()) { g.tmp_add(Tmp { r: x, k: Tk::SetPT, dur: dur::PERM, a: sp.unwrap_or(i16::MIN), b: st.unwrap_or(i16::MIN), ts: 0, src: it.src, who: it.ctl, turn: 0 })?; } } }
    Ok(())
}
// @fx Clone clone: ChoicesSel ChoiceZone Defined CloneTarget
// @fx CopySpellAbility copy_spell: Defined MayChooseTarget Controller Amount
// @key ChoiceZone zones
// @key CloneTarget def
// @key MayChooseTarget bool
/// The target object becomes a copy of the chosen one (707.2, layer 1): its face. "As this enters" clones get the face as they enter.
pub fn clone(g: &mut G, it: &mut It, o: Ix) -> R {
    let from = match g.o(o, K::Defined_) { Some(d) => g.defined(d, it).s().first().copied().unwrap_or(NO), None => match g.o(o, K::ChoicesSel_) { Some(s) => { let l = g.find(g.o(o, K::ChoiceZone_).map_or(1 << zn::BF, |z| z as u8), s, it); let l = { let mut k = List::new(); for r in l.s() { if *r != it.src { k.push(*r); } } k }; g.one_of(Qk::Card, it.ctl as usize, it, &l, false)? } None => NO } };
    if !from.some() { return Ok(()); } let j = g.lki(from); let face = if j != NOS { g.s.face[j] } else { g.s.ef[from.e as usize] };
    let to = match g.o(o, K::CloneTarget_) { Some(d) => g.defined(d, it), None => List::one(it.src) };
    for r in to.s() { if let Some(i) = g.bf(*r) { g.s.face[i] = face; g.dirt(); } else if *r == g.rev.r[0] || r.e == g.rev.r[0].e { g.etbface = face; } }
    Ok(())
}
/// Copies of spells on the stack (707.10): their own object, a token that ceases outside the stack; new targets if allowed.
pub fn copy_spell(g: &mut G, it: &mut It, o: Ix) -> R {
    let n = g.n(o, K::Amount_, it, 1); let who = g.o(o, K::Controller_).and_then(|d| g.defined(d, it).s().first().and_then(|r| r.player())).unwrap_or(it.ctl as usize); let may = g.o(o, K::MayChooseTarget_) == Some(1);
    for r in g.objs(it, o, D::None).s() { let Some(k) = g.on_stack(*r) else { continue }; let orig = g.s.st[k];
        for _ in 0..n { let mut c = orig; let i = g.lki(orig.src); let face = if i != NOS { g.s.face[i] } else { g.s.ef[orig.src.e as usize] }; let e = g.new_ent(face, who)?; g.s.zone[e as usize] = zn::STACK; g.s.etok[e as usize / 64] |= 1 << (e as usize % 64);
            c.id = g.now(e); c.src = c.id; c.ctl = who as u8; c.flags |= itf::COPY; c.face = orig.face;
            if may && c.nt > 0 && g.yes(Qk::Yes, who, &c)? { let save = c; c.nt = 0; if !g.retarget(&mut c, who)? { c = save; c.id = g.now(e); c.src = c.id; } }
            if g.s.nst as usize + g.s.npend as usize >= NSTK { return Err(Stop::Full); } let m = g.s.nst as usize; g.s.st[m] = c; g.s.nst += 1; g.touch(); } }
    Ok(())
}

/// Inside an AddCounter replacement: that many counters instead (Amount reads ReplaceCount$CounterNum as the event's number).
pub fn replace_counter(g: &mut G, it: &mut It, o: Ix) -> R { if let Some(a) = g.o(o, K::Amount_) { g.rev.n = g.amt(a, it).clamp(0, i16::MAX as i32) as i16; } g.upd = true; Ok(()) }
