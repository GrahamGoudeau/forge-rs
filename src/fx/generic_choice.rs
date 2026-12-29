// @fx GenericChoice generic_choice: Choices Defined UnlessCost NumRandomChoices AtRandom FallbackAbility ChoiceAmount TempRemember
// @key NumRandomChoices amt
// @key FallbackAbility op
// @key ChoiceAmount amt
// @key TempRemember none
use crate::{ir::*, state::*};

pub fn generic_choice(g: &mut G, it: &mut It, o: Ix) -> R {
    let mut choices = [0u16; NLIST];
    let mut len = 0usize;
    if let Some(l) = g.o(o, K::Choices_) {
        let v = g.m.li(l);
        if v.len() > NLIST {
            return Err(Stop::Full);
        }
        len = v.len();
        for i in 0..len {
            choices[i] = v[i];
        }
    }

    if g.o(o, K::NumRandomChoices_).is_some() {
        let n = g.n(o, K::NumRandomChoices_, it, 0);
        while len > 0 && len as i32 > n {
            let k = g.rnd(len);
            choices.copy_within(k + 1..len, k);
            len -= 1;
        }
    }

    let fallback = g.o(o, K::FallbackAbility_).filter(|x| *x != 0);
    let amount = g.n(o, K::ChoiceAmount_, it, 1).max(0) as usize;
    let temp_rem = g.o(o, K::TempRemember_).is_some();
    let at_random = g.o(o, K::AtRandom_) == Some(1);

    let players = g.objs(it, o, D::You);
    for pr in players.s() {
        let Some(p) = pr.player() else { continue };

        let mut available = [0u16; NLIST];
        let mut na = 0usize;
        for i in 0..len {
            let c = choices[i];
            if choice_ok(g, c, it, p) {
                available[na] = c;
                na += 1;
            }
        }

        let mut chosen = [0u16; NLIST];
        let mut nch = 0usize;
        if at_random {
            nch = random_pick(g, &available[..na], amount, &mut chosen);
        } else if na > 0 {
            let mut list = List::new();
            for i in 0..na {
                list.push(Ref::of(available[i]));
            }
            let picked = g.some_of(Qk::Mode, p, it, &list, amount, amount)?;
            nch = picked.n;
            for i in 0..nch {
                chosen[i] = picked.v[i].u();
            }
        }

        let mut preps = [It::default(); NLIST];
        let mut valid = [true; NLIST];
        if !at_random {
            for i in 0..nch {
                match prep_choice(g, it, chosen[i], p)? {
                    Some(q) => preps[i] = q,
                    None => valid[i] = false,
                }
            }
        }

        let mut old = List::new();
        if temp_rem {
            g.rel_all(rel::REM, it.src, &mut old);
            g.rel_clear(rel::REM, it.src);
            for v in old.s() {
                if v.player().is_none() {
                    g.rel_add(rel::REM, it.src, *v)?;
                }
            }
            g.rel_add(rel::REM, it.src, pl(p))?;
        }

        if nch > 0 {
            for i in 0..nch {
                if at_random {
                    run_choice(g, it, chosen[i], None)?;
                } else if valid[i] {
                    run_choice(g, it, chosen[i], Some(&preps[i]))?;
                }
            }
        } else if let Some(fb) = fallback {
            run_choice(g, it, fb, None)?;
        }

        if temp_rem {
            let mut cur = List::new();
            g.rel_all(rel::REM, it.src, &mut cur);
            g.rel_clear(rel::REM, it.src);
            let pp = pl(p);
            for v in cur.s() {
                if *v != pp {
                    g.rel_add(rel::REM, it.src, *v)?;
                }
            }
            for v in old.s() {
                if v.player().is_some() {
                    g.rel_add(rel::REM, it.src, *v)?;
                }
            }
        }
    }

    Ok(())
}

fn choice_ok(g: &G, c: Ix, it: &It, p: usize) -> bool {
    let op = &g.m.ops[c as usize];

    if op.flags & of::REST != 0 && !g.req(op.params, it) {
        return false;
    }

    if let Some(v) = g.m.get(op.params, K::UnlessCost_) {
        let l = g.m.li(v);
        if l.len() < 2 {
            return false;
        }
        let span = Span { at: l[0], n: l[1] };
        let mut payer = *it;
        payer.ctl = p as u8;
        if !g.can_cost(span, &payer, p) {
            return false;
        }
    }

    true
}

fn prep_choice(g: &mut G, it: &It, c: Ix, p: usize) -> R<Option<It>> {
    let mut tmp = *it;
    tmp.op = c;
    tmp.d = 0;
    if g.prepare(&mut tmp, p)? {
        Ok(Some(tmp))
    } else {
        Ok(None)
    }
}

fn run_choice(g: &mut G, it: &It, c: Ix, prep: Option<&It>) -> R {
    let parent_step = g.tstep(it, false);
    let mut ctx = *it;
    ctx.op = c;
    ctx.nt = 0;
    ctx.modes = prep.map_or(0, |q| q.modes);

    if parent_step != 255 {
        for k in 0..it.nt as usize {
            if it.td[k] == parent_step {
                if ctx.nt as usize >= NT {
                    return Err(Stop::Full);
                }
                let n = ctx.nt as usize;
                ctx.t[n] = it.t[k];
                ctx.td[n] = 0;
                ctx.dv[n] = it.dv[k];
                ctx.nt += 1;
            }
        }
    }

    if let Some(q) = prep {
        for k in 0..q.nt as usize {
            if ctx.nt as usize >= NT {
                return Err(Stop::Full);
            }
            let n = ctx.nt as usize;
            ctx.t[n] = q.t[k];
            let td = q.td[k];
            ctx.td[n] = if td < 32 { td + 1 } else { td };
            ctx.dv[n] = q.dv[k];
            ctx.nt += 1;
        }
    }

    g.run(&mut ctx, c, 1)
}

fn random_pick(g: &mut G, pool: &[u16], count: usize, out: &mut [u16]) -> usize {
    let mut tmp = [0u16; NLIST];
    let n = pool.len().min(NLIST).min(out.len());
    for i in 0..n {
        tmp[i] = pool[i];
    }

    if count >= n {
        for i in 0..n {
            out[i] = tmp[i];
        }
        return n;
    }

    let mut left = n;
    let mut got = 0usize;
    while got < count && left > 0 {
        let k = g.rnd(left);
        out[got] = tmp[k];
        got += 1;
        tmp.copy_within(k + 1..left, k);
        left -= 1;
    }
    got
}
