// @fx Investigate investigate: Num Optional Defined RememberInvestigatingPlayers
// @key RememberInvestigatingPlayers bool
use crate::{ir::*, state::*};

/// Find the compiled Clue token face (an artifact token with an activated draw ability).
fn clue_face(g: &G) -> R<Ix> {
    if g.m.clue != 0 { return Ok(g.m.clue); } // the compiler adds the Clue token when a card investigates
    let m = g.m;
    for i in 1..m.faces.len() {
        let f = &m.faces[i];
        if f.flags & ff::TOKEN == 0 || f.types & ty::ARTIFACT == 0 {
            continue;
        }
        let at = f.abils.at as usize;
        let n = f.abils.n as usize;
        for j in at..at + n {
            let a = &m.abils[j];
            if a.k != Ak::Act {
                continue;
            }
            let mut op = a.op;
            while op != 0 {
                let q = &m.ops[op as usize];
                if q.api == Api::Draw_ as u8 {
                    return Ok(i as Ix);
                }
                op = q.sub;
            }
        }
    }
    Err(crate::state::bug())
}

pub fn investigate(g: &mut G, it: &mut It, o: Ix) -> R {
    let amount = g.n(o, K::Num_, it, 1);
    let optional = g.o(o, K::Optional_) == Some(1);
    let remember = g.o(o, K::RememberInvestigatingPlayers_) == Some(1);

    if amount <= 0 {
        return Ok(());
    }

    let face = clue_face(g)?;
    let players = g.objs(it, o, D::You);

    // Investigate in sequence: each repetition makes one Clue for every player.
    for _ in 0..amount {
        for r in players.s() {
            let Some(p) = r.player() else {
                continue;
            };
            if optional && !g.yes(Qk::Yes, p, it)? {
                continue;
            }

            g.token(face, p, it)?;

            if remember {
                g.rel_add(rel::REM, it.src, pl(p))?;
            }
        }
        g.flush_cz()?;
    }

    Ok(())
}
