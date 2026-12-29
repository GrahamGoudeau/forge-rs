// @fx ChangeZone change_zone: Destination Origin Defined ChooseFromDefined ChangeType ChangeNum Tapped Optional Shuffle NoShuffle Mandatory DefinedPlayer RememberChanged RememberTargets RememberLKI Imprint Unimprint ForgetOtherRemembered WithCountersType WithCountersAmount Hidden NoLooking LibraryPosition GainControl ShuffleNonMandatory Chooser AtRandom DestinationAlternative LibraryPositionAlternative AlternativeDecider TargetsWithDefinedController DifferentNames Exactly OriginAlternative DestAltSVar DestAltSVarCompare RandomOrder ShuffleChangedPile RememberSearcher SameNameAsEach WithTotalCMC ForgetChanged Duration Transformed Reorder Condition ConditionManaSpent ThisDefinedAndTgts AttachedToPlayer AttachedTo Attacking FaceDown AtEOT
// @key ChangeType sel
// @key ChangeNum amt
// @key Tapped bool
// @key Optional bool
// @key Shuffle bool
// @key NoShuffle bool
// @key Mandatory bool
// @key DefinedPlayer def
// @key RememberChanged bool
// @key Imprint bool
// @key Unimprint bool
// @key ForgetOtherRemembered bool
// @key WithCountersType ctr
// @key WithCountersAmount amt
// @key Hidden bool
// @key NoLooking bool
// @key Chooser def
// @key ShuffleNonMandatory bool
// @key AtRandom bool
// @key DestinationAlternative zone
// @key LibraryPositionAlternative num
// @key AlternativeDecider def
// @key TargetsWithDefinedController def
// @key DifferentNames bool
// @key Exactly bool
// @key ChooseFromDefined def
// @key OriginAlternative zones
// @key DestAltSVar amt
// @key DestAltSVarCompare cmp
// @key RandomOrder bool
// @key ShuffleChangedPile bool
// @key RememberSearcher bool
// @key SameNameAsEach def
// @key WithTotalCMC amt
// @key ForgetChanged bool
// @key Transformed bool
// @key Reorder bool
// @key ConditionManaSpent color
// @key ThisDefinedAndTgts def
// @key AttachedToPlayer def
use crate::{ir::*, state::*};

#[derive(Clone, Copy, PartialEq)]
enum AttachPick {
    None,
    Player(usize),
    Skip,
}

#[derive(Clone, Copy)]
struct MoveOpts {
    dest: u8,
    tapped: bool,
    face_down: bool,
    attacking: bool,
    ctr: Option<(u8, i32)>,
    remember: bool,
    imprint: bool,
    remember_lki: bool,
    libpos: usize,
    controller: Option<usize>,
    transformed: bool,
}

fn dest_zone(g: &G, o: Ix) -> Option<u8> {
    let m = g.o(o, K::Destination_)?;
    for z in 0..7u8 {
        if (m >> z) & 1 != 0 {
            return Some(z);
        }
    }
    None
}

fn is_phased(g: &G, r: Ref) -> bool {
    if r.e < 3 {
        return false;
    }
    let i = g.s.slot[r.e as usize] as usize;
    i < NS && g.s.zone[r.e as usize] == zn::BF && ((g.s.phased >> i) & 1 != 0)
}

fn libpos_from(v: i16) -> usize {
    if v == 0 {
        usize::MAX
    } else if v < 0 {
        0
    } else {
        v as usize
    }
}

fn library_position(g: &G, o: Ix) -> usize {
    libpos_from(g.o(o, K::LibraryPosition_).unwrap_or(0) as i16)
}

fn list_remove(l: &mut List, r: Ref) {
    if let Some(i) = l.s().iter().position(|x| *x == r) {
        l.v.copy_within(i + 1..l.n, i);
        l.n -= 1;
    }
}

fn shuffle_list(g: &mut G, l: &mut List) {
    if l.n < 2 {
        return;
    }
    let mut i = l.n - 1;
    while i > 0 {
        let j = g.rnd(i + 1);
        l.v.swap(i, j);
        i -= 1;
    }
}

fn reorder_for_move(g: &mut G, it: &It, list: &List, who: usize) -> R<List> {
    if list.n < 2 {
        return Ok(*list);
    }
    let mut rem = *list;
    let mut out = List::new();
    while rem.n > 1 {
        let mut opts = [0u16; NLIST];
        for k in 0..rem.n {
            opts[k] = k as u16;
        }
        let k = g.pick(Qk::Order, who, it, &opts[..rem.n])?;
        let r = rem.v[k];
        out.push(r);
        rem.v.copy_within(k + 1..rem.n, k);
        rem.n -= 1;
    }
    if rem.n == 1 {
        out.push(rem.v[0]);
    }
    Ok(out)
}

fn forget_one(g: &mut G, host: Ref, v: Ref) -> R {
    let mut l = List::new();
    g.rel_all(rel::REM, host, &mut l);
    if !l.has(v) {
        return Ok(());
    }
    g.rel_clear(rel::REM, host);
    for r in l.s() {
        if *r != v {
            g.rel_add(rel::REM, host, *r)?;
        }
    }
    Ok(())
}

fn chooser_of(g: &mut G, it: &It, o: Ix, may_choose: bool) -> R<Option<usize>> {
    let Some(d) = g.o(o, K::Chooser_) else {
        return Ok(None);
    };
    let mut ps = List::new();
    for r in g.defined(d, it).s() {
        if let Some(p) = r.player() {
            if !ps.has(pl(p)) {
                ps.push(pl(p));
            }
        }
    }
    if ps.n == 0 {
        return Ok(None);
    }
    if may_choose && ps.n > 1 {
        let r = g.one_of(Qk::Player, it.ctl as usize, it, &ps, false)?;
        return Ok(r.player());
    }
    Ok(ps.v[0].player())
}

fn zone_match(g: &G, p: usize, z: u8, sel: Option<Ix>, it: &It) -> bool {
    if z == zn::BF {
        let mut m = g.live() & g.s.ctl[p];
        while m != 0 {
            let i = m.trailing_zeros() as usize;
            m &= m - 1;
            let r = g.sref(i);
            if sel.map_or(true, |s| g.is(s, r, it)) {
                return true;
            }
        }
        return false;
    }
    if z <= zn::EXILE {
        for e in g.list(z, p) {
            let r = g.now(*e);
            if sel.map_or(true, |s| g.is(s, r, it)) {
                return true;
            }
        }
    }
    false
}

fn origin_with_alternative(
    g: &mut G,
    it: &It,
    o: Ix,
    origin: u16,
    change_type: Option<Ix>,
    decider: usize,
    player: usize,
    mandatory: &mut bool,
) -> R<u16> {
    let Some(alt0) = g.o(o, K::OriginAlternative_) else {
        return Ok(origin);
    };
    let mut org = origin;
    let mut rem = alt0;

    if !g.yes(Qk::Yes, decider, it)? {
        org = 0;
    }
    while rem != 0 && org.count_ones() + rem.count_ones() != 1 {
        let z = rem.trailing_zeros() as u8;
        rem &= !(1u16 << z);
        if z <= zn::COMMAND && g.yes(Qk::Yes, decider, it)? {
            org |= 1u16 << z;
        }
    }
    if org == 0 {
        org = rem;
    }
    for z in 0..=zn::EXILE {
        if z != zn::LIB && (org >> z) & 1 != 0 && zone_match(g, player, z, change_type, it) {
            *mandatory = true;
        }
    }
    Ok(org)
}

fn pick_attached_player(g: &mut G, it: &It, o: Ix, dest: u8, chooser: usize) -> R<AttachPick> {
    if dest != zn::BF {
        return Ok(AttachPick::None);
    }
    let Some(d) = g.o(o, K::AttachedToPlayer_) else {
        return Ok(AttachPick::None);
    };
    let mut ps = List::new();
    for r in g.defined(d, it).s() {
        if let Some(p) = r.player() {
            let pr = pl(p);
            if !ps.has(pr) {
                ps.push(pr);
            }
        }
    }
    if ps.n == 0 {
        return Ok(AttachPick::Skip);
    }
    let r = g.one_of(Qk::Player, chooser, it, &ps, false)?;
    match r.player() {
        Some(p) => Ok(AttachPick::Player(p)),
        None => Ok(AttachPick::Skip),
    }
}

fn pick_attached_card(
    g: &mut G,
    it: &It,
    o: Ix,
    card: Ref,
    dest: u8,
    chooser: usize,
) -> R<(bool, Ref)> {
    if dest != zn::BF {
        return Ok((false, NO));
    }
    let Some(d) = g.o(o, K::AttachedTo_) else {
        return Ok((false, NO));
    };

    let f = *g.fc(card);
    let is_aura = f.enchant != 0;
    let is_artifact = g.types(card) & ty::ARTIFACT != 0;
    let is_attachment = is_aura || is_artifact;
    let mut list = List::new();

    if is_attachment {
        for r in g.defined(d, it).s() {
            if r.player().is_some() || *r == card || g.bf(*r).is_none() {
                continue;
            }
            if !is_aura && g.types(*r) & ty::CREATURE == 0 {
                continue;
            }
            if is_aura {
                let mut cx = *it;
                cx.src = card;
                cx.ctl = g.ctl(card) as u8;
                if !g.is(f.enchant, *r, &cx) {
                    continue;
                }
            }
            if !list.has(*r) {
                list.push(*r);
            }
        }
    }

    if list.n == 0 {
        return Ok((is_aura, NO));
    }
    let r = g.one_of(Qk::Card, chooser, it, &list, false)?;
    if r.some() {
        Ok((false, r))
    } else {
        Ok((is_aura, NO))
    }
}

fn mark_attacking(g: &mut G, r: Ref) {
    let Some(i) = g.bf(r) else {
        return;
    };
    if g.s.types[i] & ty::CREATURE == 0 {
        return;
    }
    if g.s.ph < ph::ATTACK || g.s.ph > ph::ENDC {
        return;
    }
    let ctl = g.sctl(i);
    let b: B = 1 << i;
    g.s.atk |= b;
    g.s.dfn[i] = pl(ctl ^ 1);
    g.touch();
}

fn move_card(
    g: &mut G,
    it: &It,
    o: Ix,
    r: Ref,
    m: MoveOpts,
    player_chooser: usize,
    card_chooser: usize,
) -> R<Ref> {
    let (skip, attach_card) = pick_attached_card(g, it, o, r, m.dest, card_chooser)?;
    if skip {
        return Ok(NO);
    }
    let ap = pick_attached_player(g, it, o, m.dest, player_chooser)?;
    if ap == AttachPick::Skip {
        return Ok(NO);
    }
    let nr = move_one(g, it, r, m)?;
    if nr.some() {
        if let Some(i) = g.bf(nr) {
            if attach_card.some() {
                g.s.att[i] = attach_card;
                g.dirt();
            }
            if let AttachPick::Player(p) = ap {
                g.s.att[i] = pl(p);
                g.dirt();
            }
        }
    }
    Ok(nr)
}

fn register_eot(g: &mut G, it: &It, o: Ix, moved: &List) -> R {
    if moved.n == 0 {
        return Ok(());
    }
    let Some(trig) = g.o(o, K::AtEOT_) else {
        return Ok(());
    };
    if trig == 0 {
        return Ok(());
    }
    if g.s.nfl as usize >= NFL {
        return Err(Stop::Full);
    }

    // The first moved object carries the remembered set for the delayed trigger, so
    // DelayTriggerRemembered(LKI) resolves against the moved objects.
    let host = moved.v[0];
    let ctl = it.ctl as usize;
    let e = g.new_ent(0, ctl)?;
    g.s.zone[e as usize] = zn::COMMAND;
    let id = g.now(e);
    for r in moved.s() {
        g.rel_add(rel::REM, host, *r)?;
    }
    g.s.ts = g.s.ts.wrapping_add(1);
    let ts = g.s.ts;
    let k = g.s.nfl as usize;
    g.s.fl[k] = Fl {
        id,
        src: host,
        abs: [0, trig, 0],
        ctl: it.ctl,
        dur: dur::ONCE | dur::PERM,
        x: 0,
        ts,
        turn: g.s.turn,
        ez: 0,
        fz: 0,
    };
    g.s.nfl += 1;
    g.dirt();
    Ok(())
}

fn move_one(g: &mut G, it: &It, r: Ref, m: MoveOpts) -> R<Ref> {
    if r.player().is_some() || !g.cur(r) {
        return Ok(NO);
    }
    let owner = g.s.own[r.e as usize] as usize;
    if m.remember_lki {
        g.rel_add(rel::REM, it.src, r)?;
    }

    let nr = if m.dest == zn::BF {
        if m.transformed {
            let f = g.fc(r);
            if f.other == 0 {
                return Ok(NO);
            }
            g.etbface = f.other;
        }
        g.etbtap = m.tapped;
        g.etbdown = m.face_down;
        if let Some((k, n)) = m.ctr {
            g.etbc[0] = (k, n.clamp(0, 255) as u8);
            g.netbc = 1;
        } else {
            g.netbc = 0;
        }
        let ctl = m.controller.unwrap_or(owner);
        let x = g.mv_at(r, zn::BF, 0, ctl, it);
        g.etbdown = false;
        x?
    } else if m.dest == zn::LIB {
        g.mv_at(r, zn::LIB, m.libpos, owner, it)?
    } else {
        g.mv(r, m.dest, it)?
    };

    if nr.some() && m.dest != zn::BF {
        if let Some((k, n)) = m.ctr {
            g.ctr_add(nr, k, n.max(0), it)?;
        }
    }
    if nr.some() && m.dest == zn::BF && m.attacking {
        mark_attacking(g, nr);
    }
    if nr.some() {
        if m.remember {
            g.rel_add(rel::REM, it.src, nr)?;
        }
        if m.imprint {
            g.rel_add(rel::IMP, it.src, nr)?;
        }
    }
    Ok(nr)
}

fn cmp_named(x: u16) -> Cmp {
    match x {
        0 => Cmp::EQ,
        1 => Cmp::NE,
        2 => Cmp::LT,
        3 => Cmp::LE,
        4 => Cmp::GT,
        _ => Cmp::GE,
    }
}

fn alternative_destination(
    g: &mut G,
    it: &It,
    o: Ix,
    dest: u8,
    libpos: usize,
    decider: usize,
) -> R<(u8, usize)> {
    let Some(z) = g.o(o, K::DestinationAlternative_) else {
        return Ok((dest, libpos));
    };
    let d2 = z as u8;
    if d2 >= zn::NONE {
        return Ok((dest, libpos));
    }

    if let Some(sv) = g.o(o, K::DestAltSVar_) {
        let x = g.amt(sv, it);
        let (c, rhs) = if let Some(v) = g.o(o, K::DestAltSVarCompare_) {
            let l = g.m.li(v);
            (cmp_named(l[0]), g.amt(l[1], it))
        } else {
            (Cmp::GE, 1)
        };
        if !c.t(x, rhs) {
            return Ok((dest, libpos));
        }
    }

    let lp2 = libpos_from(g.o(o, K::LibraryPositionAlternative_).unwrap_or(0) as i16);
    let mut who = decider;
    if let Some(d) = g.o(o, K::AlternativeDecider_) {
        for r in g.defined(d, it).s() {
            if let Some(p) = r.player() {
                who = p;
                break;
            }
        }
    }
    if g.yes(Qk::Yes, who, it)? {
        Ok((d2, lp2))
    } else {
        Ok((dest, libpos))
    }
}

fn choose_same_names(
    g: &mut G,
    it: &It,
    names: Ix,
    cand: &List,
    mandatory: bool,
    decider: usize,
) -> R<List> {
    let mut chosen = List::new();
    let named_cards = g.defined(names, it);
    for named in named_cards.s() {
        let nm = g.fc(*named).name;
        let mut opts = List::new();
        for r in cand.s() {
            if g.fc(*r).name == nm && !chosen.has(*r) {
                opts.push(*r);
            }
        }
        if opts.n == 0 {
            continue;
        }
        let r = g.one_of(Qk::Card, decider, it, &opts, !mandatory)?;
        if r.some() {
            chosen.push(r);
        }
    }
    Ok(chosen)
}

fn choose_cards(
    g: &mut G,
    it: &It,
    cand: &mut List,
    change_num: usize,
    mandatory: bool,
    at_random: bool,
    different_names: bool,
    total_cmc: Option<i32>,
    decider: usize,
) -> R<List> {
    let mut chosen = List::new();
    if cand.n == 0 || change_num == 0 {
        return Ok(chosen);
    }

    if let Some(mut left) = total_cmc {
        if left >= 0 {
            for _ in 0..change_num {
                let mut opts = List::new();
                for r in cand.s() {
                    if g.cmc(*r) > left {
                        continue;
                    }
                    if different_names {
                        let nm = g.fc(*r).name;
                        let mut dup = false;
                        for c in chosen.s() {
                            if g.fc(*c).name == nm {
                                dup = true;
                                break;
                            }
                        }
                        if dup {
                            continue;
                        }
                    }
                    opts.push(*r);
                }
                if opts.n == 0 {
                    break;
                }
                let r = if at_random {
                    opts.v[g.rnd(opts.n)]
                } else {
                    g.one_of(Qk::Card, decider, it, &opts, !mandatory)?
                };
                if !r.some() {
                    break;
                }
                left -= g.cmc(r).max(0);
                list_remove(cand, r);
                chosen.push(r);
            }
            return Ok(chosen);
        }
    }

    let cap = change_num.min(cand.n);

    if at_random && !different_names {
        for _ in 0..cap {
            if cand.n == 0 {
                break;
            }
            let k = g.rnd(cand.n);
            let r = cand.v[k];
            list_remove(cand, r);
            chosen.push(r);
        }
        return Ok(chosen);
    }

    if different_names {
        for _ in 0..change_num {
            if cand.n == 0 {
                break;
            }
            let mut filtered = List::new();
            for r in cand.s() {
                let name = g.fc(*r).name;
                let mut dup = false;
                for c in chosen.s() {
                    if g.fc(*c).name == name {
                        dup = true;
                        break;
                    }
                }
                if !dup {
                    filtered.push(*r);
                }
            }
            if filtered.n == 0 {
                break;
            }
            let r = g.one_of(Qk::Card, decider, it, &filtered, !mandatory)?;
            if !r.some() {
                break;
            }
            list_remove(cand, r);
            chosen.push(r);
        }
        return Ok(chosen);
    }

    let hi = cap;
    let lo = if mandatory { hi } else { 0 };
    g.some_of(Qk::Card, decider, it, cand, lo, hi)
}

pub fn change_zone(g: &mut G, it: &mut It, o: Ix) -> R {
    if g.o(o, K::Condition_).is_some() {
        let span = g.m.ops[o as usize].params;
        if !g.req(span, it) {
            return Ok(());
        }
    }
    if let Some(c) = g.o(o, K::ConditionManaSpent_) {
        let want = c as u8;
        let ok = if want == 0 {
            (it.spent & 32) != 0
        } else {
            (it.spent & want) == want
        };
        if !ok {
            return Ok(());
        }
    }
    if g.o(o, K::Duration_).is_some() {
        let d = g.dur(o);
        if (d == dur::HOST || d == dur::HOSTEOT) && g.bf(it.src).is_none() {
            return Ok(());
        }
    }

    let Some(dest) = dest_zone(g, o) else {
        return Ok(());
    };

    let origin = g.o(o, K::Origin_).unwrap_or(0);
    let targets = g.m.ops[o as usize].tgt != 0;
    let has_defined = g.o(o, K::Defined_).is_some();
    let has_change_type = g.o(o, K::ChangeType_).is_some();
    let heuristic_hidden = !targets
        && !has_defined
        && (has_change_type
            || (origin != 0
                && (origin
                    & ((1 << zn::LIB)
                        | (1 << zn::HAND)
                        | (1 << zn::GY)
                        | (1 << zn::EXILE)))
                    != 0));
    let hidden = match g.o(o, K::Hidden_) {
        Some(v) => v == 1,
        None => heuristic_hidden,
    };

    let tapped = g.o(o, K::Tapped_).is_some();
    let transformed = g.o(o, K::Transformed_).is_some();
    let optional = g.o(o, K::Optional_).is_some();
    let remember = g.o(o, K::RememberChanged_).is_some();
    let imprint = g.o(o, K::Imprint_).is_some();
    let remember_lki = g.o(o, K::RememberLKI_).is_some();
    let remember_targets = g.o(o, K::RememberTargets_).is_some();
    let forget_changed = g.o(o, K::ForgetChanged_).is_some();
    let at_random = g.o(o, K::AtRandom_).is_some();
    let different_names = g.o(o, K::DifferentNames_).is_some();
    let exactly = g.o(o, K::Exactly_).is_some();
    let random_order = g.o(o, K::RandomOrder_).is_some();
    let shuffle_changed_pile = g.o(o, K::ShuffleChangedPile_).is_some();
    let remember_searcher = g.o(o, K::RememberSearcher_).is_some();
    let reorder = g.o(o, K::Reorder_).is_some();
    let no_looking = g.o(o, K::NoLooking_).is_some();
    let face_down = g.o(o, K::FaceDown_).is_some();
    let attacking = g.o(o, K::Attacking_).is_some();

    let ctr_kind = g.o(o, K::WithCountersType_);
    let ctr_amount = g.n(o, K::WithCountersAmount_, it, 1).max(0);
    let ctr = ctr_kind.map(|k| (k as u8, ctr_amount));

    if g.o(o, K::Unimprint_).is_some() {
        g.rel_clear(rel::IMP, it.src);
    }
    if g.o(o, K::ForgetOtherRemembered_).is_some() {
        g.rel_clear(rel::REM, it.src);
    }
    if remember_targets {
        let n = it.nt as usize;
        for k in 0..n {
            if it.t[k].some() {
                g.rel_add(rel::REM, it.src, it.t[k])?;
            }
        }
    }

    let gain_controller = if let Some(d) = g.o(o, K::GainControl_) {
        let mut c = None;
        for r in g.defined(d, it).s() {
            if let Some(p) = r.player() {
                c = Some(p);
                break;
            }
        }
        Some(c.unwrap_or(it.ctl as usize))
    } else {
        None
    };

    if hidden {
        let defined_sel = g
            .o(o, K::ChooseFromDefined_)
            .or_else(|| g.o(o, K::Defined_));
        if let Some(dsel) = defined_sel {
            let choose_from = g.o(o, K::ChooseFromDefined_).is_some();
            let mut cand = List::new();
            for r in g.defined(dsel, it).s() {
                if r.player().is_none() && g.cur(*r) && !is_phased(g, *r) {
                    cand.push(*r);
                }
            }
            let mut decider = it.ctl as usize;
            if let Some(c) = chooser_of(g, it, o, true)? {
                decider = c;
            }
            let mut fetcher = it.ctl as usize;
            if let Some(d) = g.o(o, K::DefinedPlayer_) {
                for r in g.defined(d, it).s() {
                    if let Some(p) = r.player() {
                        fetcher = p;
                        break;
                    }
                }
            }
            let mut mandatory = g.o(o, K::Mandatory_).is_some();
            if origin != 0 && g.o(o, K::OriginAlternative_).is_some() {
                let ct = g.o(o, K::ChangeType_);
                let _ = origin_with_alternative(
                    g,
                    it,
                    o,
                    origin,
                    ct,
                    decider,
                    g.s.own[it.src.e as usize] as usize,
                    &mut mandatory,
                )?;
            }
            if optional && !g.yes(Qk::Yes, decider, it)? {
                return Ok(());
            }
            let change_num = if g.o(o, K::ChangeNum_).is_some() {
                g.n(o, K::ChangeNum_, it, 1).max(0) as usize
            } else {
                cand.n
            };
            let chosen = if let Some(names) = g.o(o, K::SameNameAsEach_) {
                choose_same_names(g, it, names, &cand, mandatory, decider)?
            } else if choose_from {
                let total_cmc = g
                    .o(o, K::WithTotalCMC_)
                    .map(|_| g.n(o, K::WithTotalCMC_, it, 0));
                choose_cards(
                    g,
                    it,
                    &mut cand,
                    change_num,
                    mandatory,
                    at_random,
                    different_names,
                    total_cmc,
                    decider,
                )?
            } else {
                let mut l = List::new();
                let n = change_num.min(cand.n);
                for k in 0..n {
                    l.push(cand.v[k]);
                }
                l
            };
            if exactly && chosen.n < change_num {
                return Ok(());
            }

            let mut chosen = chosen;
            if shuffle_changed_pile {
                shuffle_list(g, &mut chosen);
            }

            let (dest, libpos) =
                alternative_destination(g, it, o, dest, library_position(g, o), decider)?;
            if reorder && dest == zn::LIB {
                chosen = reorder_for_move(g, it, &chosen, decider)?;
            }
            let mv = MoveOpts {
                dest,
                tapped,
                face_down,
                attacking,
                ctr,
                remember,
                imprint,
                remember_lki,
                libpos,
                controller: if dest == zn::BF { gain_controller } else { None },
                transformed,
            };
            let mut owners = [false; 2];
            let mut moved_cards = List::new();
            for r in chosen.s() {
                if is_phased(g, *r) {
                    continue;
                }
                owners[g.s.own[r.e as usize] as usize] = true;
                let nr = move_card(g, it, o, *r, mv, fetcher, decider)?;
                if nr.some() {
                    moved_cards.push(nr);
                    if forget_changed {
                        forget_one(g, it.src, nr)?;
                    }
                }
            }
            if g.o(o, K::Shuffle_) == Some(1) {
                for p in 0..2 {
                    if owners[p] {
                        g.shuffle(p);
                    }
                }
            }
            register_eot(g, it, o, &moved_cards)?;
            return Ok(());
        }

        let change_type = g.o(o, K::ChangeType_);
        let change_num = g.n(o, K::ChangeNum_, it, 1).max(0) as usize;
        let mut mandatory = g.o(o, K::Mandatory_).is_some();

        let mut shuffle_mandatory = true;
        if g.o(o, K::NoShuffle_).is_some() || g.o(o, K::Shuffle_) == Some(0) {
            shuffle_mandatory = false;
        }
        let force_shuffle = g.o(o, K::Shuffle_) == Some(1);

        let mut want = [false; 2];
        if let Some(d) = g.o(o, K::DefinedPlayer_) {
            for r in g.defined(d, it).s() {
                if let Some(p) = r.player() {
                    want[p] = true;
                }
            }
        } else {
            want[it.ctl as usize] = true;
        }

        let chosen_chooser = chooser_of(g, it, o, true)?;
        let ap = g.s.ap as usize;
        for p in [ap, ap ^ 1] {
            if !want[p] {
                continue;
            }

            let decider = chosen_chooser.unwrap_or(p);
            let org = origin_with_alternative(
                g,
                it,
                o,
                origin,
                change_type,
                decider,
                p,
                &mut mandatory,
            )?;

            if optional && !g.yes(Qk::Yes, decider, it)? {
                continue;
            }

            if remember_searcher && !no_looking && (org >> zn::LIB) & 1 != 0 {
                g.rel_add(rel::REM, it.src, pl(p))?;
            }

            let mut cand = List::new();

            for z in 0..=zn::EXILE {
                if z == zn::BF || ((org >> z) & 1 == 0) {
                    continue;
                }
                let n = g.list(z, p).len();
                for q in 0..n {
                    let e = g.list(z, p)[q];
                    let r = g.now(e);
                    if change_type.map_or(true, |s| g.is(s, r, it)) {
                        cand.push(r);
                    }
                }
            }

            if (org >> zn::BF) & 1 != 0 {
                let m = g.live() & g.s.ctl[p];
                for i in bits(m) {
                    let r = g.sref(i);
                    if change_type.map_or(true, |s| g.is(s, r, it)) {
                        cand.push(r);
                    }
                }
            }

            let chosen = if let Some(names) = g.o(o, K::SameNameAsEach_) {
                choose_same_names(g, it, names, &cand, mandatory, decider)?
            } else {
                let total_cmc = g
                    .o(o, K::WithTotalCMC_)
                    .map(|_| g.n(o, K::WithTotalCMC_, it, 0));
                choose_cards(
                    g,
                    it,
                    &mut cand,
                    change_num,
                    mandatory,
                    at_random,
                    different_names,
                    total_cmc,
                    decider,
                )?
            };
            if chosen.n == 0 {
                continue;
            }
            if exactly && chosen.n < change_num {
                continue;
            }

            let mut chosen = chosen;
            if shuffle_changed_pile {
                shuffle_list(g, &mut chosen);
            }

            let (dest, libpos) =
                alternative_destination(g, it, o, dest, library_position(g, o), decider)?;

            if (org >> zn::LIB) & 1 != 0 && dest == zn::LIB && shuffle_mandatory {
                g.shuffle(p);
            }
            if reorder && dest == zn::LIB {
                chosen = reorder_for_move(g, it, &chosen, decider)?;
            }

            let mv = MoveOpts {
                dest,
                tapped,
                face_down,
                attacking,
                ctr,
                remember,
                imprint,
                remember_lki,
                libpos,
                controller: if dest == zn::BF { gain_controller } else { None },
                transformed,
            };

            let mut moved_cards = List::new();
            for r in chosen.s() {
                if is_phased(g, *r) {
                    continue;
                }
                let nr = move_card(g, it, o, *r, mv, p, decider)?;
                if nr.some() {
                    moved_cards.push(nr);
                    if forget_changed {
                        forget_one(g, it.src, nr)?;
                    }
                }
            }

            if ((org >> zn::LIB) & 1 != 0 && dest != zn::LIB && shuffle_mandatory)
                || force_shuffle
            {
                g.shuffle(p);
            }
            register_eot(g, it, o, &moved_cards)?;
        }
        return Ok(());
    }

    if g.o(o, K::ShuffleNonMandatory_).is_some() {
        if !g.yes(Qk::Shuffle, it.ctl as usize, it)? {
            return Ok(());
        }
    }

    let chooser = chooser_of(g, it, o, false)?;
    let decider = chooser.unwrap_or(it.ctl as usize);
    let libpos = library_position(g, o);
    let (dest, libpos) = alternative_destination(g, it, o, dest, libpos, decider)?;

    let mut objs = g.objs(it, o, D::SelfCard);
    if targets {
        if let Some(d) = g.o(o, K::ThisDefinedAndTgts_) {
            for r in g.defined(d, it).s() {
                if !objs.has(*r) {
                    objs.push(*r);
                }
            }
        }
    }
    if random_order && dest == zn::LIB && objs.n > 1 && g.o(o, K::Shuffle_) != Some(1) {
        shuffle_list(g, &mut objs);
    }
    if reorder && dest == zn::LIB {
        objs = reorder_for_move(g, it, &objs, decider)?;
    }
    let mv = MoveOpts {
        dest,
        tapped,
        face_down,
        attacking,
        ctr,
        remember,
        imprint,
        remember_lki,
        libpos,
        controller: if dest == zn::BF { gain_controller } else { None },
        transformed,
    };

    let mut owners = [false; 2];
    let mut moved_cards = List::new();
    for r in objs.s() {
        if r.player().is_some() || !g.cur(*r) {
            continue;
        }
        let z = g.s.zone[r.e as usize];
        if z == zn::NONE {
            continue;
        }
        if origin != 0 && ((origin >> z) & 1 == 0) {
            continue;
        }
        if is_phased(g, *r) {
            continue;
        }
        owners[g.s.own[r.e as usize] as usize] = true;

        if optional && !g.yes(Qk::Yes, decider, it)? {
            continue;
        }
        let act = it.ctl as usize;
        let nr = move_card(g, it, o, *r, mv, act, act)?;
        if nr.some() {
            moved_cards.push(nr);
            if forget_changed {
                forget_one(g, it.src, nr)?;
            }
        }
    }
    register_eot(g, it, o, &moved_cards)?;

    if dest == zn::LIB && g.o(o, K::Shuffle_) == Some(1) {
        if let Some(d) = g.o(o, K::TargetsWithDefinedController_) {
            let mut done = [false; 2];
            for r in g.defined(d, it).s() {
                if let Some(p) = r.player() {
                    if !done[p] {
                        done[p] = true;
                        g.shuffle(p);
                    }
                }
            }
        } else {
            if !owners[0] && !owners[1] {
                owners[it.ctl as usize] = true;
            }
            for p in 0..2 {
                if owners[p] {
                    g.shuffle(p);
                }
            }
        }
    }
    Ok(())
}
