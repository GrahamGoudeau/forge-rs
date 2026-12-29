#!/usr/bin/env python3
# fxjobs.py OUTDIR Api... : one worker prompt per Forge effect. Engine source, Forge's Java for the effect, option use counted over all cards, example lines.
import sys,os,re,glob,collections,subprocess
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if sys.argv[1]=='--fix':
    D=sys.argv[2]
    for e in glob.glob(D+'/fix/*.errors'):
        n=os.path.basename(e)[:-7]; f=f'{D}/failed/{n}.rs'
        base=sorted(glob.glob(f'{R}/jobs/*/{n}.prompt'),key=os.path.getmtime)
        if not os.path.exists(f) or os.path.exists(f'{D}/fix/{n}.prompt') or not base: continue
        open(f'{D}/fix/{n}.prompt','w').write(open(base[-1]).read().split('\n\n===== Your previous file =====')[0]+'\n\n===== Your previous file =====\n```rust\n'+open(f).read()+'\n```\n\n===== It does not build =====\n'+open(e).read()+'\n\nWrite the whole corrected file, following every rule above. A key that already exists keeps its type: use a new key name only if Forge uses a different name.\n')
        print('fix', n)
    sys.exit()
EXT=sys.argv[1]=='--extend'
if EXT: sys.argv.pop(1)
OUT=sys.argv[1]; APIS=sys.argv[2:]; os.makedirs(OUT,exist_ok=True)
J=os.environ['FORGE_LAB']+'/engine/src/forge-game/src/main/java/forge/game/ability/effects/'
SRC=['src/state.rs','src/ir.rs','src/engine.rs','src/select.rs','src/zone.rs','src/event.rs','src/play.rs','src/turn.rs','src/layers.rs','src/compile.rs','src/fx/core.rs','build.rs']
src=''.join(f'\n===== {f} =====\n'+open(os.path.join(R,f)).read() for f in SRC)
voc=open(max(glob.glob(R+'/target/release/build/forge*/*/out/vocab.rs'),key=os.path.getmtime)).read(); keys=re.search(r'pub static KEYS: &\[\(&str,K,&str\)\] = &\[(.*?)\];',voc).group(1)
keys='\n'.join(f'{a} {t}' for a,t in re.findall(r'\("(\w+)",K::\w+,"(\w+)"\)',keys))
use=collections.defaultdict(collections.Counter); ex=collections.defaultdict(list); n=collections.Counter()
for line in open(R+'/data/cards.txt'):
    if '$' not in line: continue
    ps=[p.strip() for p in line.split('|')]; kv=[(p.split('$',1)[0].strip().split(':')[-1], p.split('$',1)[1].strip()) for p in ps if '$' in p]
    api=next((v for k,v in kv if k in('SP','AB','DB','ST')),None)
    if api not in APIS: continue
    n[api]+=1; [use[api].update([k]) for k,v in kv if k not in('SP','AB','DB','ST')]
    if len(ex[api])<14 and line.strip() not in ex[api]: ex[api].append(line.strip())
CLS=dict(re.findall(r'^\s+(\w+)\s*\((\w+)\.class',open(J+'../ApiType.java').read(),re.M))
snake=lambda a: re.sub(r'(?<!^)(?=[A-Z])','_',a).lower()
TASK='''You are writing one file of a Rust rewrite of Forge, the Magic: The Gathering rules engine. Below are the engine's source, Forge's Java for the effect, and how card scripts use its options.

Task: write `src/fx/{file}.rs`, the `{api}` effect (Forge's `{api}Effect.java`).

Rules:
1. Start the file with the header comments the build reads (see build.rs):
   `// @fx {api} {fn}: Option1 Option2 ...` lists the options your function reads. List an option only if your code reads it and does what Forge does with it. A card that uses an option you leave out fails to compile and is counted; that is correct and expected. Never list an option you ignore or handle only partly.
   `// @key Name type` for each listed option that is not already a key. The existing keys and their types are below: reuse them with the same type. Types are those in compile.rs `value()`.
2. Signature: `pub fn {fn}(g: &mut G, it: &mut It, o: Ix) -> R`. Read options with g.o, g.n, g.objs, g.dur (engine.rs). Change the game only through methods of G (zone.rs, play.rs, event.rs, state.rs, layers.rs). Ask every decision through g.pick, g.yes, g.num, g.one_of or g.some_of with a fitting Qk, asking the player Forge asks.
3. No heap: no Vec, Box, String, HashMap, Rc, Arc, dyn, format!, collect. Use List (state.rs) and fixed arrays on the stack.
4. Change no other file. If you need a helper, write it as a private fn in your file that takes `g: &G` or `g: &mut G`.
5. Do what Forge does, including defaults when an option is absent. Where the engine cannot express what Forge does, leave that option out (rule 1).
6. "Remember" options (RememberChanged, RememberObjects and so on) add `g.rel_add(rel::REM, it.src, r)?`.
7. Use `use crate::{{ir::*, state::*}};` and nothing else from outside the crate.
8. With no target and no Defined$, Forge acts on its own card for card effects (AbilityUtils: def == null means "Self") and on its controller for player effects ("You"): use g.objs(it, o, D::SelfCard) or g.objs(it, o, D::You), never D::None, unless Forge's Java for this effect says otherwise.

Output: the whole file in one ```rust block. After it, list the options you left out, one line each, with the reason.

===== Option use over all {ncards} card script lines with this effect (option: lines) =====
{use}

===== Example lines =====
{ex}

===== Existing keys (name type) =====
{keys}

===== Forge: {api}Effect.java =====
{java}

===== Engine source =====
{src}
'''
for a in APIS:
    jf=J+CLS.get(a,a+'Effect')+'.java'; java=open(jf).read() if os.path.exists(jf) else '(no Java file with this name; the effect is in one of the other effect classes)'
    u='\n'.join(f'{k}: {c}' for k,c in use[a].most_common())
    if EXT:
        cur=[f for f in glob.glob(R+'/src/fx/*.rs') if re.search(r'// @fx '+a+r' ',open(f).read())][0]; miss=[l.split() for l in open(os.environ['COV']) if re.match(r'\s+\d+\s+\d+\s+option '+a+r'\.',l)]
        extra='\n\n===== Extend this file =====\nThe file below is src/fx/'+os.path.basename(cur)+'. Cards also use the options listed next (cards blocked, cards where it is the only reason, option), which the file does not read yet. Add as many as the engine can express, following every rule above, and output the whole new file (same file name, same function name). Keep everything the file already does.\n'+'\n'.join(' '.join(x[:2]+[x[3]]) for x in miss[:int(os.environ.get('MAXOPT','60'))])+'\n```rust\n'+open(cur).read()+'\n```\n'
        open(f'{OUT}/{os.path.basename(cur)[:-3]}.base','w').write(subprocess.run(['git','rev-parse','HEAD:'+os.path.relpath(cur,R)],cwd=R,capture_output=True,text=True).stdout.strip())
        open(f'{OUT}/{os.path.basename(cur)[:-3]}.prompt','w').write(TASK.format(file=os.path.basename(cur)[:-3],api=a,fn=snake(a),use=u,ncards=n[a],ex='\n'.join(ex[a]),keys=keys,java=java,src=src)+extra); print('extend',a,len(miss)); continue
    open(f'{OUT}/{snake(a)}.prompt','w').write(TASK.format(file=snake(a),api=a,fn=snake(a),use=u,ncards=n[a],ex='\n'.join(ex[a]),keys=keys,java=java,src=src))
    print(a, n[a], 'lines', len(use[a]), 'options', 'java' if os.path.exists(jf) else 'NO JAVA')
# fxjobs.py --fix JOBDIR : a fix prompt for each JOBDIR/fix/NAME.errors: the original prompt, the worker's file, the errors.
