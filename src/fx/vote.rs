// @fx Vote vote: Defined Choices VoteTiedAbility VoteCard Zone VoteSubAbility VotePlayer EachVote UpTo RememberVotedObjects
// @key VoteTiedAbility op
// @key VoteCard sel
// @key Zone zones
// @key VoteSubAbility op
// @key VotePlayer sel
// @key EachVote bool
// @key RememberVotedObjects bool
use crate::{ir::*, state::*};

fn is_other(g: &G, sel: Ix) -> bool {
    matches!(g.m.sels[sel as usize], S::Other)
}

fn in_game(g: &G, p: usize) -> bool {
    ((g.s.lost >> p) & 1) == 0
}

fn rel_remove_one(g: &mut G, h: Ref, v: Ref) -> R {
    let mut l = List::new();
    g.rel_all(rel::REM, h, &mut l);
    if !l.has(v) {
        return Ok(());
    }
    let mut removed = false;
    g.rel_clear(rel::REM, h);
    for r in l.s() {
        if !removed && *r == v {
            removed = true;
            continue;
        }
        g.rel_add(rel::REM, h, *r)?;
    }
    Ok(())
}

pub fn vote(g: &mut G, it: &mut It, o: Ix) -> R {
    let host = it.src;
    let act = it.ctl as usize;

    let mut tgt = g.objs(it, o, D::You);

    let up_to = g.o(o, K::UpTo_) == Some(1);
    let each = g.o(o, K::EachVote_) == Some(1);
    let remember_voted = g.o(o, K::RememberVotedObjects_) == Some(1);
    let tied = g.o(o, K::VoteTiedAbility_);
    let vsub = g.o(o, K::VoteSubAbility_);

    let mut opts = [0u16; NLIST];
    let mut nopts = 0usize;
    let mut kind = 0u8; // 1 = Choices, 2 = VoteCard, 3 = VotePlayer
    let mut other = false;

    if let Some(l) = g.o(o, K::Choices_) {
        kind = 1;
        let sl = g.m.li(l);
        if sl.len() > NLIST {
            return Err(Stop::Full);
        }
        for i in 0..sl.len() {
            opts[i] = sl[i];
        }
        nopts = sl.len();
    } else if let Some(sel) = g.o(o, K::VoteCard_) {
        kind = 2;
        let z = g.o(o, K::Zone_).map_or(1u16 << zn::BF, |v| v);
        let found = g.find(z as u8, sel, it);
        nopts = found.n;
        for i in 0..found.n {
            opts[i] = found.v[i].u();
        }
    } else if let Some(sel) = g.o(o, K::VotePlayer_) {
        kind = 3;
        other = is_other(g, sel);
        if other {
            // Forge substitutes the defined player list "Player".
            for p in 0..2usize {
                opts[nopts] = pl(p).u();
                nopts += 1;
            }
        } else {
            for p in 0..2usize {
                if g.is(sel, pl(p), it) {
                    opts[nopts] = pl(p).u();
                    nopts += 1;
                }
            }
        }
    }

    if nopts == 0 {
        return Ok(());
    }

    if let Some(i) = tgt.s().iter().position(|r| r.player() == Some(act)) {
        tgt.v[..tgt.n].rotate_left(i);
    }

    let mut counts = [0u8; NLIST];
    let mut vote_opt = [0u8; NLIST];
    let mut vote_who = [0u8; NLIST];
    let mut nvotes = 0usize;
    let skip = up_to as usize;

    for pr in tgt.s() {
        let Some(p) = pr.player() else { continue };
        if !in_game(g, p) {
            continue;
        }

        let mut cand = [0u16; NLIST + 1];
        let mut nc = 0usize;
        for k in 0..nopts {
            if other && kind == 3 && Ref::of(opts[k]).player() == Some(p) {
                continue;
            }
            if skip + nc < cand.len() {
                cand[skip + nc] = opts[k];
                nc += 1;
            }
        }
        if nc == 0 {
            continue;
        }

        let qk = match kind {
            1 => Qk::Mode,
            2 => Qk::Card,
            _ => Qk::Player,
        };
        let idx = g.pick(qk, p, it, &cand[..skip + nc])?;
        let chosen = cand[idx];
        if chosen == 0 {
            continue;
        }

        let mut oi = usize::MAX;
        for k in 0..nopts {
            if opts[k] == chosen {
                oi = k;
                break;
            }
        }
        if oi == usize::MAX {
            return Err(crate::state::bug());
        }

        counts[oi] = counts[oi].saturating_add(1);
        if nvotes >= NLIST {
            return Err(Stop::Full);
        }
        vote_opt[nvotes] = oi as u8;
        vote_who[nvotes] = p as u8;
        nvotes += 1;
    }

    let sub_d = it.d.wrapping_add(1);

    if each {
        if kind != 1 {
            return Err(crate::state::bug());
        }
        let mut done = [false; NLIST];
        for v in 0..nvotes {
            let oi = vote_opt[v] as usize;
            if done[oi] {
                continue;
            }
            done[oi] = true;
            let mut w = v;
            while w < nvotes {
                if vote_opt[w] as usize == oi {
                    let p = vote_who[w] as usize;
                    let voter = pl(p);
                    g.rel_add(rel::REM, host, voter)?;
                    g.run(it, opts[oi], sub_d)?;
                    rel_remove_one(g, host, voter)?;
                }
                w += 1;
            }
        }
    } else {
        let mut most = [0u8; NLIST];
        let mut nm = 0usize;
        let mut maxc = 0u8;
        let mut seen = [false; NLIST];

        for v in 0..nvotes {
            let oi = vote_opt[v] as usize;
            if seen[oi] {
                continue;
            }
            seen[oi] = true;
            let c = counts[oi];
            if c == maxc {
                if nm < NLIST {
                    most[nm] = oi as u8;
                    nm += 1;
                }
            } else if c > maxc {
                maxc = c;
                most[0] = oi as u8;
                nm = 1;
            }
        }

        let has_tied = matches!(tied, Some(t) if t != 0);
        let has_sub = matches!(vsub, Some(s) if s != 0);

        if has_tied && nm > 1 {
            if let Some(t) = tied {
                g.run(it, t, sub_d)?;
            }
        } else if has_sub {
            let s = vsub.unwrap();
            if kind != 1 {
                for k in 0..nm {
                    let r = Ref::of(opts[most[k] as usize]);
                    g.rel_add(rel::REM, host, r)?;
                }
            }
            g.run(it, s, sub_d)?;
        } else if kind == 1 {
            for k in 0..nm {
                g.run(it, opts[most[k] as usize], sub_d)?;
            }
        }

        if vsub.is_some() {
            g.rel_clear(rel::REM, host);
        }

        if remember_voted && kind != 1 {
            let mut added = [false; NLIST];
            for v in 0..nvotes {
                let oi = vote_opt[v] as usize;
                if added[oi] {
                    continue;
                }
                added[oi] = true;
                let r = Ref::of(opts[oi]);
                g.rel_add(rel::REM, host, r)?;
            }
        }
    }

    Ok(())
}
