// @fx MakeCard make_card: Zone DefinedName Defined Amount Tapped WithCounter WithCounterNum RememberMade ImprintMade Optional OptionPrompt LibraryPosition Condition FaceDown TokenCard AttachedTo
// @key DefinedName def
// @key WithCounter ctr
// @key WithCounterNum amt
// @key RememberMade bool
// @key ImprintMade bool
// @key OptionPrompt text
// @key FaceDown bool
// @key TokenCard bool
use crate::{ir::*, state::*};

fn face_named(g: &G<'_>, name: u16) -> Ix {
    if name == 0 {
        return 0;
    }
    let mut i = 1usize;
    while i < N_FACE {
        let f = &g.m.faces[i];
        if f.name == name && f.flags & ff::TOKEN == 0 {
            return i as Ix;
        }
        i += 1;
    }
    0
}

fn push_name(l: &mut List, n: u16) -> R {
    if n == 0 {
        return Ok(());
    }
    if l.n >= NLIST {
        return Err(Stop::Full);
    }
    l.push(Ref::of(n));
    Ok(())
}

fn emit_counters(
    g: &mut G<'_>,
    r: Ref,
    p: usize,
    kind: u8,
    n: i32,
    cause: Ref,
) -> R {
    if n <= 0 {
        return Ok(());
    }
    let e = Ev {
        r: [r, pl(p), NO, cause, NO],
        n: 1,
        k: kind as u16,
        ..Ev::default()
    };
    if g.s.modes >> (Trig::CounterAdded_ as u8 & 63) & 1 != 0 {
        let mut i = 0;
        while i < n {
            g.event(Trig::CounterAdded_, &e)?;
            i += 1;
        }
    }
    let en = if n > i16::MAX as i32 {
        i16::MAX
    } else {
        n as i16
    };
    g.event(Trig::CounterAddedOnce_, &Ev { n: en, ..e })
}

fn put_counters(g: &mut G<'_>, r: Ref, p: usize, kind: u8, n: i32, cause: Ref) -> R {
    if n <= 0 {
        return Ok(());
    }
    let cx = It {
        src: cause,
        ctl: p as u8,
        ..It::default()
    };
    g.ctr_add(r, kind, n, &cx)
}

fn finish_made(
    g: &mut G<'_>,
    made: Ref,
    p: usize,
    with_counter: Option<u16>,
    counter_num: i32,
    battlefield: bool,
    entered_with: bool,
    src: Ref,
    remember_made: bool,
    imprint_made: bool,
) -> R {
    if let Some(k) = with_counter {
        let kind = k as u8;
        if battlefield {
            if entered_with {
                emit_counters(g, made, p, kind, counter_num, src)?;
            } else if counter_num > 255 {
                put_counters(g, made, p, kind, counter_num, src)?;
            }
        } else if counter_num > 0 {
            put_counters(g, made, p, kind, counter_num, src)?;
        }
    }

    if remember_made {
        g.rel_add(rel::REM, src, made)?;
    }
    if imprint_made {
        g.rel_add(rel::IMP, src, made)?;
    }
    Ok(())
}

fn library_position(n: i32) -> R<usize> {
    if n == 0 {
        Ok(usize::MAX) // Forge 0: top of library
    } else if n == -1 {
        Ok(0) // Forge -1: bottom of library
    } else {
        Err(Stop::Bug)
    }
}

pub fn make_card(g: &mut G, it: &mut It, o: Ix) -> R {
    if g.o(o, K::Condition_).is_some() && !g.req(g.m.ops[o as usize].params, it) {
        return Ok(());
    }

    let players = g.objs(it, o, D::You);

    let remember_made = g.o(o, K::RememberMade_) == Some(1);
    let imprint_made = g.o(o, K::ImprintMade_) == Some(1);
    let face_down = g.o(o, K::FaceDown_) == Some(1);
    let token_card = g.o(o, K::TokenCard_) == Some(1);
    let attach = g.o(o, K::AttachedTo_).is_some();

    let mut pi = 0usize;
    while pi < players.n {
        let r = players.v[pi];
        pi += 1;
        let Some(p) = r.player() else {
            continue;
        };

        if g.o(o, K::Optional_) == Some(1) && g.o(o, K::OptionPrompt_).is_some() {
            if !g.yes(Qk::Yes, p, it)? {
                return Ok(());
            }
        }

        let mut names = List::new();
        if let Some(d) = g.o(o, K::DefinedName_) {
            let cards = g.defined(d, it);
            let mut qi = 0usize;
            while qi < cards.n {
                let c = cards.v[qi];
                qi += 1;
                if c.e == 0 || c.player().is_some() {
                    continue;
                }
                let e = c.e as usize;
                if e >= NE {
                    continue;
                }
                let fi = g.s.ef[e];
                if fi == 0 || fi as usize >= N_FACE {
                    continue;
                }
                let n = g.m.faces[fi as usize].name;
                push_name(&mut names, n)?;
            }
        }

        let zbits = if attach {
            1u16 << (zn::BF as u32)
        } else {
            g.o(o, K::Zone_).unwrap_or(1u16 << (zn::LIB as u32))
        };
        if zbits == 0 || zbits.count_ones() != 1 {
            return Ok(());
        }
        let zone = zbits.trailing_zeros() as u8;
        if zone > zn::NONE {
            return Ok(());
        }

        let has_library_pos = g.o(o, K::LibraryPosition_).is_some();
        let pos = if zone == zn::LIB {
            if has_library_pos {
                let n = g.o(o, K::LibraryPosition_).unwrap() as i16 as i32;
                library_position(n)?
            } else {
                usize::MAX
            }
        } else {
            0
        };

        let amount = g.n(o, K::Amount_, it, 1);
        let with_counter = g.o(o, K::WithCounter_);
        let tapped = g.o(o, K::Tapped_) == Some(1);
        let battlefield = zone == zn::BF;

        let mut attach_cards = List::new();
        if attach {
            let d = g.o(o, K::AttachedTo_).unwrap();
            let l = g.defined(d, it);
            let mut ai = 0usize;
            while ai < l.n {
                let a = l.v[ai];
                ai += 1;
                if a.some() && a.player().is_none() {
                    attach_cards.push(a);
                }
            }
            if attach_cards.n == 0 {
                return Ok(());
            }
        }

        let mut ni = 0usize;
        while ni < names.n {
            let nid = names.v[ni].u();
            ni += 1;
            let fi = face_named(g, nid);
            if fi == 0 {
                continue;
            }

            let mut left = amount;
            while left > 0 {
                left -= 1;

                if attach {
                    let mut counter_num = 0;
                    if with_counter.is_some() {
                        counter_num = g.n(o, K::WithCounterNum_, it, 1);
                    }

                    let mut ai = 0usize;
                    while ai < attach_cards.n {
                        let target = attach_cards.v[ai];
                        ai += 1;
                        let first = ai == 1;

                        let e = g.new_ent(fi, p)?;
                        if token_card && first {
                            g.s.etok[e as usize / 64] |= 1 << (e as usize % 64);
                        }
                        let c = g.now(e);

                        let wc = with_counter;
                        g.etbtap = tapped && first;
                        g.etbdown = face_down;
                        g.netbc = 0;
                        let mut entered_with = false;
                        if let Some(k) = wc {
                            if counter_num > 0 && counter_num <= 255 {
                                g.etbc[0] = (k as u8, counter_num as u8);
                                g.netbc = 1;
                                entered_with = true;
                            }
                        }

                        let made_res = g.mv_at(c, zn::BF, 0, p, it);

                        g.etbtap = false;
                        g.etbdown = false;
                        g.netbc = 0;

                        let made = made_res?;
                        if !made.some() {
                            continue;
                        }

                        if let Some(slot) = g.bf(made) {
                            g.s.att[slot] = target;
                            g.dirt();
                        }

                        finish_made(
                            g,
                            made,
                            p,
                            wc,
                            counter_num,
                            true,
                            entered_with,
                            it.src,
                            remember_made,
                            imprint_made,
                        )?;
                    }
                } else {
                    let e = g.new_ent(fi, p)?;
                    if token_card {
                        g.s.etok[e as usize / 64] |= 1 << (e as usize % 64);
                    }
                    let c = g.now(e);

                    let mut counter_num = 0;
                    let mut entered_with = false;
                    if battlefield {
                        if with_counter.is_some() {
                            counter_num = g.n(o, K::WithCounterNum_, it, 1);
                        }
                        g.etbtap = tapped;
                        g.etbdown = face_down;
                        g.netbc = 0;
                        if let Some(k) = with_counter {
                            if counter_num > 0 && counter_num <= 255 {
                                g.etbc[0] = (k as u8, counter_num as u8);
                                g.netbc = 1;
                                entered_with = true;
                            }
                        }
                    }

                    let made_res = g.mv_at(c, zone, pos, p, it);

                    if battlefield {
                        g.etbtap = false;
                        g.etbdown = false;
                        g.netbc = 0;
                    }

                    let made = made_res?;
                    if !made.some() {
                        continue;
                    }

                    if !battlefield && with_counter.is_some() {
                        counter_num = g.n(o, K::WithCounterNum_, it, 1);
                    }

                    finish_made(
                        g,
                        made,
                        p,
                        with_counter,
                        counter_num,
                        battlefield,
                        entered_with,
                        it.src,
                        remember_made,
                        imprint_made,
                    )?;
                }
            }
        }

        g.flush_cz()?;

        if zone == zn::LIB && !has_library_pos {
            g.shuffle(p);
        }
    }

    Ok(())
}
