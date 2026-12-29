// @fx Attach attach: Defined Object Optional RememberAttached Chooser PlayerChoices
// @key Object def
// @key Optional bool
// @key RememberAttached bool
// @key Chooser def
// @key PlayerChoices def
use crate::{ir::*, state::*};

/// Attach one card to a player or to another card.
pub fn attach(g: &mut G, it: &mut It, o: Ix) -> R {
    let source = it.src;
    let activator = it.ctl as usize;

    let mut chooser = activator;
    if let Some(d) = g.o(o, K::Chooser_) {
        let l = g.defined(d, it);
        let mut found = false;
        for r in l.s() {
            if let Some(p) = r.player() {
                chooser = p;
                found = true;
                break;
            }
        }
        if !found {
            return Ok(());
        }
    }

    let object = g.o(o, K::Object_);
    let mut attachments = List::new();
    if let Some(d) = object {
        let l = g.defined(d, it);
        for r in l.s() {
            if r.some() && r.player().is_none() && !attachments.has(*r) {
                attachments.push(*r);
            }
        }
    } else {
        // Without Object (and without the unsupported Choices option), the source attaches.
        attachments.push(source);
    }
    if attachments.n == 0 {
        return Ok(());
    }

    let player_choices = g.o(o, K::PlayerChoices_);
    let attach_to;

    if object.is_some() && player_choices.is_some() {
        let d = player_choices.unwrap();
        let defined = g.defined(d, it);
        let mut choices = List::new();
        for r in defined.s() {
            if !r.some() {
                continue;
            }
            let mut ok = true;
            for a in attachments.s() {
                if !can_attach(g, *a, *r, it) {
                    ok = false;
                    break;
                }
            }
            if ok && !choices.has(*r) {
                choices.push(*r);
            }
        }
        if choices.n == 0 {
            return Ok(());
        }
        attach_to = choose_entity(g, chooser, it, &choices)?;
    } else {
        // Forge's getDefinedEntitiesOrTargeted("Defined"): Defined wins over targets.
        let targets = if let Some(d) = g.o(o, K::Defined_) {
            g.defined(d, it)
        } else {
            g.objs(it, o, D::SelfCard)
        };
        let mut list = List::new();
        for r in targets.s() {
            if r.some() && !list.has(*r) {
                list.push(*r);
            }
        }
        if list.n == 0 {
            return Ok(());
        }
        attach_to = choose_entity(g, chooser, it, &list)?;
    }

    if !attach_to.some() {
        return Ok(());
    }

    let attachments = order_by_owners(g, &attachments, activator);
    let optional = g.o(o, K::Optional_) == Some(1);
    let remember = g.o(o, K::RememberAttached_) == Some(1);

    for a in attachments.s() {
        let attachment = *a;
        if !g.cur(attachment) || g.s.zone[attachment.e as usize] == zn::NONE {
            continue;
        }

        if optional && !g.yes(Qk::Yes, chooser, it)? {
            continue;
        }

        if attach_to_one(g, attachment, attach_to) && remember {
            let mut attached = false;
            if let Some(i) = g.bf(attachment) {
                if g.s.att[i] == attach_to {
                    attached = true;
                }
            }
            if attached {
                g.rel_add(rel::REM, source, attachment)?;
            }
        }
    }

    Ok(())
}

fn attach_to_one(g: &mut G, attachment: Ref, host: Ref) -> bool {
    let Some(i) = g.bf(attachment) else {
        return false;
    };
    g.s.att[i] = host;
    g.dirt();
    true
}

/// Return whether `attachment` can be attached to `host`. An Aura must
/// accept the host through its Enchant selector; non-Auras can attach to a
/// card but not to a player.
fn can_attach(g: &G, attachment: Ref, host: Ref, it: &It) -> bool {
    let f = g.fc(attachment);
    if f.enchant == 0 {
        return host.player().is_none();
    }
    let mut cx = *it;
    cx.src = attachment;
    cx.ctl = g.ctl(attachment) as u8;
    g.is(f.enchant, host, &cx)
}

fn choose_entity(g: &mut G, who: usize, it: &It, l: &List) -> R<Ref> {
    if l.n == 0 {
        return Ok(NO);
    }
    let mut has_player = false;
    let mut has_card = false;
    for r in l.s() {
        if r.player().is_some() {
            has_player = true;
        } else {
            has_card = true;
        }
    }
    let q = if has_player && !has_card {
        Qk::Player
    } else {
        Qk::Card
    };
    g.one_of(q, who, it, l, false)
}

/// GameActionUtil.orderCardsByTheirOwners: cards in the battlefield ordered
/// by owner starting with the activating player, followed by other cards in
/// their original order.
fn order_by_owners(g: &G, l: &List, start: usize) -> List {
    if l.n < 2 {
        return *l;
    }
    let mut out = List::new();
    for p in [start, start ^ 1] {
        for r in l.s() {
            if r.e >= 3 && g.s.zone[r.e as usize] == zn::BF && g.s.own[r.e as usize] as usize == p {
                out.push(*r);
            }
        }
    }
    for r in l.s() {
        if r.e < 3 || g.s.zone[r.e as usize] != zn::BF {
            out.push(*r);
        }
    }
    out
}
