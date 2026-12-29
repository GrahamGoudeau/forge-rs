#!/usr/bin/env python3
# kwjobs.py OUTDIR GROUP KW... : a worker prompt to expand keywords into script lines, as Forge's CardFactoryUtil does. Output file: src/kwx/GROUP.rs
import sys,os,re,glob
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); OUT,G,KWS=sys.argv[1],sys.argv[2],sys.argv[3:]; os.makedirs(OUT,exist_ok=True)
C=os.environ['FORGE_LAB']+'/engine/src/forge-game/src/main/java/forge/game/card/CardFactoryUtil.java'
voc=open(max(glob.glob(R+'/target/release/build/forge*/*/out/vocab.rs'),key=os.path.getmtime)).read()
names=lambda t: ' '.join(re.findall(r'\("([^"]+)",'+t+r'::',voc))
ex={k:[] for k in KWS}; cur=None
for l in open(R+'/data/cards.txt'):
    if l.startswith('Name:'): cur=l[5:].strip()
    if l.startswith('K:'):
        w=l[2:].split(':')[0].split(' ')[0].strip()
        for k in KWS:
            if (w==k or l[2:].startswith(k)) and len(ex[k])<6: ex[k].append(f'{cur}: {l.strip()}')
P=f'''You are writing one file of a Rust rewrite of Forge, the Magic: The Gathering engine. The compiler turns card scripts into tables. A keyword that is only a shorter way to write abilities is expanded into script lines first, as Forge's CardFactoryUtil does (see src/keywords.rs for the ones done so far).

Task: write `src/kwx/{G}.rs` with
    use crate::{{keywords::Line, script::Face}};
    pub fn expand(k: &str, args: &str, f: &Face) -> Option<Vec<Line>>
returning the expansion for these keywords: {' '.join(KWS)}. `k` is the keyword name (text before the first ':' of the K: line), `args` the rest after that ':' (split it on ':' as Forge does), `f` the card face. Return None for any keyword you do not expand, or for an argument form you cannot express.

Rules:
1. Each Line is (kind, script line, SVars): kind 'A' for an ability (SP$/AB$ line), 'T' trigger, 'S' static, 'R' replacement. The lines must be Forge card-script syntax, the same as Forge generates for this keyword in CardFactoryUtil (copy its strings; replace Java string building with Rust format!). SVars are (name, text) pairs the lines refer to.
2. Only use effects, trigger modes, static modes and replacement events that exist in Forge's scripts. The compiler reports any it does not support; that is expected, do not avoid them.
3. Where Forge implements the keyword in Java rules code rather than as script (for example inside the cost or combat code), return None for it.
4. This is compile-time code: Vec, String and format! are fine. Output only the file in one ```rust block, then one line per keyword: expanded, or None and why.

===== Example K: lines from cards =====
{chr(10).join(x for k in KWS for x in ex[k])}

===== Effects, trigger modes, static modes, replacement events the engine reads now =====
Effects: {names('Api')}
Triggers: {names('Trig')}
Statics: {names('Stat')}
Replacements: {names('Repl')}

===== src/keywords.rs =====
{open(R+'/src/keywords.rs').read()}

===== src/script.rs =====
{open(R+'/src/script.rs').read()}

===== Forge CardFactoryUtil.java =====
{open(C).read()}
'''
open(f'{OUT}/kw_{G}.prompt','w').write(P); print(G,KWS)
