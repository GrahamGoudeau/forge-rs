// @fx ChooseCard choose_card: Defined Amount ChoiceZone ChoicesSel DefinedCards IncludeSpellsOnStack AllCards MinAmount Mandatory AtRandom EachBasicType ControlledByPlayer ChooseEach WithTotalPower WithDifferentPowers WithDifferentManaValues EachDifferentPower ControlAndNot RememberChosen ForgetChosen ForgetOtherRemembered ImprintChosen
// @key ChoiceZone zones
// @key DefinedCards def
// @key MinAmount num
// @key Mandatory bool
// @key AtRandom bool
// @key EachBasicType bool
// @key IncludeSpellsOnStack bool
// @key AllCards bool
// @key RememberChosen bool
// @key ForgetChosen bool
// @key ForgetOtherRemembered bool
// @key ImprintChosen bool
// @key ControlledByPlayer word
// @key ChooseEach types
// @key WithTotalPower amt
// @key WithDifferentPowers bool
// @key WithDifferentManaValues bool
// @key EachDifferentPower bool
// @key ControlAndNot bool
use crate::{ir::*, state::*};

fn is_fl(g: &G, e: E) -> bool {
    for k in 0..g.s.nfl as usize {
        if g.s.fl[k].id.e == e {
            return true;
        }
    }
    false
}

fn collect_cards(g: &G, zones: u8) -> List {
    let mut out = List::new();

    if zones & (1u8 << zn::LIB) != 0 {
        for p in [0usize, 1usize] {
            for &e in g.list(zn::LIB, p) {
                out.push(g.now(e));
            }
        }
    }
    if zones & (1u8 << zn::HAND) != 0 {
        for p in [0usize, 1usize] {
            for &e in g.list(zn::HAND, p) {
                out.push(g.now(e));
            }
        }
    }
    if zones & (1u8 << zn::BF) != 0 {
        for i in bits(g.live()) {
            out.push(g.sref(i));
        }
    }
    if zones & (1u8 << zn::GY) != 0 {
        for p in [0usize, 1usize] {
            for &e in g.list(zn::GY, p) {
                out.push(g.now(e));
            }
        }
    }
    if zones & (1u8 << zn::EXILE) != 0 {
        for p in [0usize, 1usize] {
            for &e in g.list(zn::EXILE, p) {
                out.push(g.now(e));
            }
        }
    }
    if zones & (1u8 << zn::STACK) != 0 {
        for k in 0..g.s.nst as usize {
            let x = g.s.st[k];
            if x.k == Ak::Spell && x.id.some() {
                out.push(x.id);
            }
        }
    }
    if zones & (1u8 << zn::COMMAND) != 0 {
        for e in 3..NE {
            if g.s.zone[e] == zn::COMMAND && !is_fl(g, e as E) {
                out.push(g.now(e as E));
            }
        }
    }
    out
}

fn collect_all(g: &G) -> List {
    let mut out = List::new();
    for e in 3..NE {
        let z = g.s.zone[e];
        if z == zn::NONE || is_fl(g, e as E) {
            continue;
        }
        let r = g.now(e as E);
        if z == zn::STACK {
            let Some(k) = g.on_stack(r) else {
                continue;
            };
            if g.s.st[k].k != Ak::Spell {
                continue;
            }
        }
        out.push(r);
    }
    out
}

fn stack_spells(g: &G) -> List {
    let mut out = List::new();
    for k in 0..g.s.nst as usize {
        let x = g.s.st[k];
        if x.k == Ak::Spell && x.id.some() {
            out.push(x.id);
        }
    }
    out
}

fn filter_cards(l: &List) -> List {
    let mut out = List::new();
    for r in l.s() {
        if r.some() && r.player().is_none() {
            out.push(*r);
        }
    }
    out
}

fn remove_at(l: &mut List, i: usize) {
    let mut j = i;
    while j + 1 < l.n {
        l.v[j] = l.v[j + 1];
        j += 1;
    }
    l.n -= 1;
}

fn remove_ref(l: &mut List, r: Ref) {
    let mut i = 0;
    while i < l.n {
        if l.v[i] == r {
            remove_at(l, i);
            return;
        }
        i += 1;
    }
}

fn choose_many(g: &mut G, who: usize, it: &It, l: &List, min: i32, max: i32, optional: bool) -> R<List> {
    let mut out = List::new();
    let hi = if max < 0 { 0 } else { max as usize };
    if l.n == 0 || hi == 0 {
        return Ok(out);
    }
    let lo0 = if min < 0 { 0 } else { min as usize };
    let lo = if lo0 > hi { hi } else { lo0 };

    if !optional {
        return g.some_of(Qk::Card, who, it, l, lo, hi);
    }

    let mut rest = *l;
    let first = g.one_of(Qk::Card, who, it, &rest, true)?;
    if !first.some() {
        return Ok(out);
    }
    out.push(first);
    remove_ref(&mut rest, first);

    if out.n < hi {
        let need = if lo > out.n { lo - out.n } else { 0 };
        let more = g.some_of(Qk::Card, who, it, &rest, need, hi - out.n)?;
        for r in more.s() {
            out.push(*r);
        }
    }
    Ok(out)
}

fn random_cards(g: &mut G, l: &List, n: usize) -> List {
    let mut out = List::new();
    let mut rest = *l;
    let k = if n < rest.n { n } else { rest.n };
    while out.n < k {
        let i = g.rnd(rest.n);
        out.push(rest.v[i]);
        remove_at(&mut rest, i);
    }
    out
}

fn set_chosen(g: &mut G, host: Ref, l: &List) -> R {
    g.rel_clear(rel::CHC, host);
    for r in l.s() {
        g.rel_add(rel::CHC, host, *r)?;
    }
    Ok(())
}

fn forget_remembered(g: &mut G, host: Ref, chosen: &List) -> R {
    let mut cur = List::new();
    g.rel_all(rel::REM, host, &mut cur);
    g.rel_clear(rel::REM, host);
    for r in cur.s() {
        let mut drop = false;
        for c in chosen.s() {
            if c.e == r.e {
                drop = true;
                break;
            }
        }
        if !drop {
            g.rel_add(rel::REM, host, *r)?;
        }
    }
    Ok(())
}

fn push_player(l: &mut List, r: Ref) {
    if r.player().is_some() && !l.has(r) {
        l.push(r);
    }
}

fn controlled_players(g: &G, it: &It, w: u16, chooser: usize) -> List {
    let mut out = List::new();

    if w == W::Chooser as u16 {
        push_player(&mut out, pl(chooser));
    } else if w == W::Left as u16 || w == W::Right as u16 {
        push_player(&mut out, pl(chooser ^ 1));
    } else if w == W::You as u16 {
        push_player(&mut out, pl(it.ctl as usize));
    } else if w == W::Opponent as u16 {
        push_player(&mut out, pl((it.ctl as usize) ^ 1));
    } else if w == W::Player as u16 || w == W::All as u16 || w == W::Each as u16 {
        push_player(&mut out, pl(0));
        push_player(&mut out, pl(1));
    } else if w == W::TriggeredPlayer as u16 || w == W::TriggeredActivator as u16 {
        let r = it.ev[tr::PLAYER as usize];
        push_player(&mut out, r);
    } else if w == W::TriggeredTarget as u16
        || w == W::TriggeredDefendingPlayer as u16
        || w == W::TriggeredAttackedTarget as u16
    {
        let r = it.ev[tr::DEFENDER as usize];
        push_player(&mut out, r);
    } else if w == W::ActivePlayer as u16 {
        push_player(&mut out, pl(g.s.ap as usize));
    } else if w == W::DefendingPlayer as u16 {
        push_player(&mut out, pl((g.s.ap as usize) ^ 1));
    } else if w == W::Targeted as u16
        || w == W::TargetedPlayer as u16
        || w == W::ParentTarget as u16
        || w == W::ParentTargeted as u16
    {
        for k in 0..it.nt as usize {
            push_player(&mut out, it.t[k]);
        }
    } else if w == W::Remembered as u16 {
        let mut l = List::new();
        g.rel_all(rel::REM, it.src, &mut l);
        for r in l.s() {
            push_player(&mut out, *r);
        }
    } else if w == W::ChosenPlayer as u16 {
        let mut l = List::new();
        g.rel_all(rel::CHP, it.src, &mut l);
        for r in l.s() {
            push_player(&mut out, *r);
        }
    }

    out
}

fn filter_controlled_by(g: &G, l: &List, players: &List) -> List {
    let mut out = List::new();
    for r in l.s() {
        let c = g.ctl(*r);
        for p in players.s() {
            if p.player() == Some(c) {
                out.push(*r);
                break;
            }
        }
    }
    out
}

fn creatures_in_play(g: &G, p: usize) -> List {
    let mut out = List::new();
    let m = g.s.ty[0] & g.s.ctl[p] & g.live();
    for i in bits(m) {
        out.push(g.sref(i));
    }
    out
}

fn filter_le_power(g: &G, l: &List, limit: i32) -> List {
    let mut out = List::new();
    for r in l.s() {
        if g.power(*r) <= limit {
            out.push(*r);
        }
    }
    out
}

fn sum_power(g: &G, l: &List) -> i32 {
    let mut n = 0;
    for r in l.s() {
        n += g.power(*r);
    }
    n
}

fn choose_each_body(
    g: &mut G,
    p: usize,
    it: &It,
    arr: &[u16; NLIST],
    n: usize,
    optional: bool,
    p_choices: &List,
) -> R<List> {
    let mut chosen = List::new();

    let mut b = arr[0];
    while b != 0 {
        let bit = 1u16 << (b.trailing_zeros() as u16);
        b &= b - 1;

        let mut valids = List::new();
        for r in p_choices.s() {
            if g.types(*r) & bit != 0 {
                valids.push(*r);
            }
        }
        if valids.n > 0 {
            let c = g.one_of(Qk::Card, p, it, &valids, optional)?;
            if c.some() {
                chosen.push(c);
            }
        }
    }

    for i in 1..n {
        let sub = arr[i];
        let mut valids = List::new();
        for r in p_choices.s() {
            if g.has_sub(*r, sub) {
                valids.push(*r);
            }
        }
        if valids.n > 0 {
            let c = g.one_of(Qk::Card, p, it, &valids, optional)?;
            if c.some() {
                chosen.push(c);
            }
        }
    }

    Ok(chosen)
}

fn choose_each_impl(
    g: &mut G,
    p: usize,
    it: &It,
    l: Ix,
    optional: bool,
    p_choices: &List,
) -> R<List> {
    let mut arr = [0u16; NLIST];
    let n = {
        let v = g.m.li(l);
        let n = v.len().min(NLIST);
        for i in 0..n {
            arr[i] = v[i];
        }
        n
    };
    if n == 0 {
        return Ok(List::new());
    }
    choose_each_body(g, p, it, &arr, n, optional, p_choices)
}

fn choose_diff_powers(g: &mut G, p: usize, it: &It, l: &List, min: i32, max: i32) -> R<List> {
    let mut pool = List::new();
    let mut rest = *l;

    while rest.n > 0 && (pool.n as i32) < max {
        let optional = (pool.n as i32) >= min;
        let c = g.one_of(Qk::Card, p, it, &rest, optional)?;
        if !c.some() {
            break;
        }
        pool.push(c);
        let pow = g.power(c);

        let mut next = List::new();
        for r in rest.s() {
            if g.power(*r) != pow {
                next.push(*r);
            }
        }
        rest = next;
    }

    Ok(pool)
}

fn choose_diff_mana(g: &mut G, p: usize, it: &It, l: &List, min: i32, max: i32) -> R<List> {
    let mut pool = List::new();
    let mut rest = *l;

    while rest.n > 0 && (pool.n as i32) < max {
        let optional = (pool.n as i32) >= min;
        let c = g.one_of(Qk::Card, p, it, &rest, optional)?;
        if !c.some() {
            break;
        }
        pool.push(c);
        let cmc = g.cmc(c);

        let mut next = List::new();
        for r in rest.s() {
            if g.cmc(*r) != cmc {
                next.push(*r);
            }
        }
        rest = next;
    }

    Ok(pool)
}

fn each_diff_power(g: &mut G, p: usize, it: &It, l: &List) -> R<List> {
    let mut powers = [0i32; NLIST];
    let mut np = 0usize;

    for r in l.s() {
        let pow = g.power(*r);
        let mut found = false;
        for k in 0..np {
            if powers[k] == pow {
                found = true;
                break;
            }
        }
        if !found && np < NLIST {
            powers[np] = pow;
            np += 1;
        }
    }

    for i in 1..np {
        let x = powers[i];
        let mut j = i;
        while j > 0 && powers[j - 1] > x {
            powers[j] = powers[j - 1];
            j -= 1;
        }
        powers[j] = x;
    }

    let mut pool = List::new();
    for k in 0..np {
        let pow = powers[k];
        let mut valids = List::new();
        for r in l.s() {
            if g.power(*r) == pow {
                valids.push(*r);
            }
        }
        if valids.n > 0 {
            let c = g.one_of(Qk::Card, p, it, &valids, false)?;
            if c.some() {
                pool.push(c);
            }
        }
    }
    Ok(pool)
}

fn with_total_power(g: &mut G, p: usize, it: &It, tot_p: i32) -> R<List> {
    let all = creatures_in_play(g, p);
    let mut neg = List::new();
    for r in all.s() {
        if g.power(*r) <= -1 {
            neg.push(*r);
        }
    }
    let mut neg_num = sum_power(g, &neg);
    let mut pool = List::new();
    let mut chosen_p = 0;
    let mut creature = filter_le_power(g, &all, tot_p - neg_num);

    while creature.n > 0 {
        let optional = chosen_p <= tot_p;
        let c = g.one_of(Qk::Card, p, it, &creature, optional)?;
        if !c.some() {
            if g.yes(Qk::Yes, p, it)? {
                break;
            }
        } else {
            chosen_p += g.power(c);
            pool.push(c);
            remove_ref(&mut neg, c);
            neg_num = sum_power(g, &neg);

            creature = filter_le_power(g, &all, tot_p - chosen_p - neg_num);
            let mut rem = List::new();
            for r in creature.s() {
                if !pool.has(*r) {
                    rem.push(*r);
                }
            }
            creature = rem;
        }
    }

    Ok(pool)
}

fn control_and_not(
    g: &mut G,
    p: usize,
    it: &It,
    l: &List,
    min: i32,
    max: i32,
    mandatory: bool,
) -> R<List> {
    let ps = List::one(pl(p));
    let mine = filter_controlled_by(g, l, &ps);

    let mut other = List::new();
    for r in l.s() {
        if !mine.has(*r) {
            other.push(*r);
        }
    }

    let a = choose_many(g, p, it, &mine, min, max, !mandatory)?;
    let b = choose_many(g, p, it, &other, min, max, !mandatory)?;

    let mut out = List::new();
    for r in a.s() {
        out.push(*r);
    }
    for r in b.s() {
        out.push(*r);
    }
    Ok(out)
}

pub fn choose_card(g: &mut G, it: &mut It, o: Ix) -> R {
    let mut choices = if g.o(o, K::AllCards_).is_some() {
        collect_all(g)
    } else {
        let z = g.o(o, K::ChoiceZone_).map_or(1u8 << zn::BF, |v| v as u8);
        collect_cards(g, z)
    };

    if let Some(sel) = g.o(o, K::ChoicesSel_) {
        let mut filtered = List::new();
        for r in choices.s() {
            if g.is(sel, *r, it) {
                filtered.push(*r);
            }
        }
        choices = filtered;
    }

    if let Some(d) = g.o(o, K::DefinedCards_) {
        let dl = g.defined(d, it);
        choices = filter_cards(&dl);
    }

    if g.o(o, K::IncludeSpellsOnStack_).is_some() {
        let st = stack_spells(g);
        let mut combined = List::new();
        for r in st.s() {
            combined.push(*r);
        }
        for r in choices.s() {
            combined.push(*r);
        }
        choices = combined;
    }

    let valid = g.n(o, K::Amount_, it, 1);
    let min = g.o(o, K::MinAmount_).map_or(valid, |v| v as i16 as i32);

    if valid <= 0 {
        let empty = List::new();
        set_chosen(g, it.src, &empty)?;
        return Ok(());
    }

    let players = g.objs(it, o, D::You);
    let mandatory = g.o(o, K::Mandatory_).is_some();
    let each_basic = g.o(o, K::EachBasicType_).is_some();
    let at_random = g.o(o, K::AtRandom_).is_some();
    let controlled = g.o(o, K::ControlledByPlayer_);
    let choose_each_l = g.o(o, K::ChooseEach_);
    let has_total_power = g.o(o, K::WithTotalPower_).is_some();
    let diff_powers = g.o(o, K::WithDifferentPowers_).is_some();
    let diff_mana = g.o(o, K::WithDifferentManaValues_).is_some();
    let each_diff = g.o(o, K::EachDifferentPower_).is_some();
    let control_not = g.o(o, K::ControlAndNot_).is_some();

    let mut all_chosen = List::new();

    for pr in players.s() {
        let Some(p) = pr.player() else {
            continue;
        };

        let mut p_choices = choices;
        if let Some(w) = controlled {
            let cps = controlled_players(g, it, w, p);
            p_choices = filter_controlled_by(g, &p_choices, &cps);
        }

        let mut chosen = List::new();

        if each_basic {
            for k in 0..5 {
                let sub = g.m.basic[k];
                let mut l = List::new();
                for r in p_choices.s() {
                    if g.has_sub(*r, sub) {
                        l.push(*r);
                    }
                }
                if l.n > 0 {
                    let c = g.one_of(Qk::Card, p, it, &l, false)?;
                    if c.some() {
                        chosen.push(c);
                    }
                }
            }
        } else if let Some(l) = choose_each_l {
            chosen = choose_each_impl(g, p, it, l, !mandatory, &p_choices)?;
        } else if has_total_power {
            let tot_p = g.n(o, K::WithTotalPower_, it, 0);
            chosen = with_total_power(g, p, it, tot_p)?;
        } else if diff_powers {
            chosen = choose_diff_powers(g, p, it, &p_choices, min, valid)?;
        } else if diff_mana {
            chosen = choose_diff_mana(g, p, it, &p_choices, min, valid)?;
        } else if each_diff {
            chosen = each_diff_power(g, p, it, &p_choices)?;
        } else if control_not {
            chosen = control_and_not(g, p, it, &p_choices, min, valid, mandatory)?;
        } else if at_random && p_choices.n > 0 {
            chosen = random_cards(g, &p_choices, valid as usize);
        } else {
            chosen = choose_many(g, p, it, &p_choices, min, valid, !mandatory)?;
        }

        for r in chosen.s() {
            all_chosen.push(*r);
        }
    }

    set_chosen(g, it.src, &all_chosen)?;

    if g.o(o, K::ForgetOtherRemembered_).is_some() {
        g.rel_clear(rel::REM, it.src);
    }
    if g.o(o, K::RememberChosen_).is_some() {
        for r in all_chosen.s() {
            g.rel_add(rel::REM, it.src, *r)?;
        }
    }
    if g.o(o, K::ForgetChosen_).is_some() {
        forget_remembered(g, it.src, &all_chosen)?;
    }
    if g.o(o, K::ImprintChosen_).is_some() {
        for r in all_chosen.s() {
            g.rel_add(rel::IMP, it.src, *r)?;
        }
    }
    Ok(())
}
