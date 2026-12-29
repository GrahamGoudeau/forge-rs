#!/usr/bin/env python3
# testjobs.py OUTDIR COVFILE : worker prompts for missing selector words (@test) and Count$ functions (@count), 25 per job, most cards first.
import sys,os,re,glob
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); OUT,COV=sys.argv[1],sys.argv[2]; os.makedirs(OUT,exist_ok=True)
F=os.environ['FORGE_LAB']+'/engine/src/forge-game/src/main/java/forge/game/'
J={'test':[F+'card/CardProperty.java',F+'player/PlayerProperty.java'],'count':[F+'ability/AbilityUtils.java']}
miss={'test':[],'count':[]}
for l in open(COV):
    m=re.match(r'\s+(\d+)\s+(\d+)\s+(test|count) (\S+)',l)
    if m: miss[m.group(3)].append((int(m.group(1)),m.group(4)))
voc=open(max(glob.glob(R+'/target/release/build/forge*/*/out/vocab.rs'),key=os.path.getmtime)).read()
keys='\n'.join(f'{a} {t}' for a,t in re.findall(r'\("(\w+)",K::\w+,"(\w+)"\)',re.search(r'pub static KEYS[^\n]*',voc).group(0)))
def uses(w):
    out=[]
    for l in open(R+'/data/cards.txt'):
        if w in l and len(out)<4: out.append(l.strip()[:300])
    return out
SRC=''.join(f'\n===== {f} =====\n'+open(R+'/'+f).read() for f in ['src/state.rs','src/ir.rs','src/select.rs','src/compile.rs','build.rs'])
for kind in ['test','count']:
    for g in range(int(os.environ.get('SKIP','0')),min(len(miss[kind]),int(os.environ.get('UPTO','125'))),25):
        ws=miss[kind][g:g+25]; name=f'{kind}s_{os.environ.get("TAG","")}{g//25+1}'
        T=f'''You are writing one file of a Rust rewrite of Forge, the Magic: The Gathering engine. Task: write `src/fx/{name}.rs` with {'selector words (tests)' if kind=='test' else 'Count$ functions'} that the compiler does not know yet.

How they work (see build.rs, compile.rs `test` and `count_fn`, select.rs `test1` and `amt`):
''' + ('''- A selector word is declared `// @test Word fn arg` and is a function `pub fn fn(g: &G, r: Ref, it: &It, a: u16) -> bool`: does object or player `r` have this property, for the ability in `it` (it.src is the source card, it.ctl its controller)? `arg` is the type of the value after the word (none, amt, def, sel, word, num, or any value type in compile.rs value()); `a` is that value compiled. If the word carries its argument glued on (like "powerLE2"), end the arg type with ~ (for example `amt~`) and the compiler passes the rest of the word.
- Forge's meaning of each word is in CardProperty.java (cards) and PlayerProperty.java (players).''' if kind=='test' else '''- A Count$ function is declared `// @count Name fn arg` and is a function `pub fn fn(g: &G, it: &It, a: u16) -> i32` returning the number for the ability in `it`. In scripts it is written `Count$Name` followed by ' ', '.' or '_' and its argument; `arg` is the value type of that argument (none, amt, def, sel, word, num, text, or any type in compile.rs value()), `a` the compiled value.
- Forge's meaning is in AbilityUtils.java (xCount and playerXCount).''') + f'''
- Read the game only through G's reading methods (select.rs, state.rs). Never change the state. No heap: no Vec, Box, String, HashMap, format!, collect.
- Write one declaration and one function per word below. If the engine cannot express a word, leave it out entirely (cards using it stay uncompiled, which is correct). Never write a function that only approximates Forge.
- Start the file with `use crate::{{ir::*, state::*}};`. Output only the file in one ```rust block, then one line per word you left out and why.

===== Words (cards blocked, word as the compiler reports it) with example script lines =====
''' + '\n'.join(f'{c} {w}\n   ' + '\n   '.join(uses(w.split(' ')[0].split('.')[0].split('_')[0])) for c,w in ws) + f'''

===== Existing keys (name type) =====
{keys}
''' + ''.join(f'\n===== {os.path.basename(j)} =====\n'+open(j).read() for j in J[kind]) + SRC
        open(f'{OUT}/{name}.prompt','w').write(T); print(name, len(ws), ws[0])
