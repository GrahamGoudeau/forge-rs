#!/usr/bin/env python3
# auditjobs.py OUTDIR : one prompt per worker effect file: compare it with Forge's Java and fix defaults and semantics; reply OK when nothing is wrong.
import sys,os,re,glob,subprocess
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); OUT=sys.argv[1]; os.makedirs(OUT,exist_ok=True)
J=os.environ['FORGE_LAB']+'/engine/src/forge-game/src/main/java/forge/game/ability/effects/'
CLS=dict(re.findall(r'^\s+(\w+)\s*\((\w+)\.class',open(J+'../ApiType.java').read(),re.M))
SRC=''.join(f'\n===== {f} =====\n'+open(os.path.join(R,f)).read() for f in ['src/state.rs','src/ir.rs','src/engine.rs','src/select.rs','src/zone.rs','src/play.rs'])
SAE=open(os.environ['FORGE_LAB']+'/engine/src/forge-game/src/main/java/forge/game/ability/SpellAbilityEffect.java').read()
n=0
for f in sorted(glob.glob(R+'/src/fx/*.rs')):
    name=os.path.basename(f)[:-3]
    if name in ('core','core2','effect','token') or name.startswith('tests') or name.startswith('counts'): continue
    t=open(f).read(); apis=re.findall(r'^// @fx (\w+) ',t,re.M)
    if not apis: continue
    java=''.join(f'\n===== Forge {CLS.get(a,a+"Effect")}.java =====\n'+open(J+CLS.get(a,a+'Effect')+'.java').read() for a in apis if os.path.exists(J+CLS.get(a,a+'Effect')+'.java'))
    P=f'''You are reviewing one file of a Rust rewrite of Forge, the Magic: The Gathering engine: src/fx/{name}.rs, which implements Forge's {', '.join(apis)} effect. Compare it with Forge's Java below and fix anything that behaves differently from Forge for the options the file declares.

Check especially:
1. Defaults when an option is absent. Forge (SpellAbilityEffect, AbilityUtils): with no target and no Defined$, card effects act on the host card ("Self") and player effects on the activating player ("You"). In this engine: g.objs(it, o, D::SelfCard) or g.objs(it, o, D::You). A helper that returns nobody in that case is wrong.
2. Bool options: Forge treats "Opt$ True" as true; "False" means false. In this engine a bool option is Some(1) or Some(0): test == Some(1), not is_some().
3. Who is asked each choice (the player Forge asks), and that every choice goes through g.pick/g.yes/g.num/g.one_of/g.some_of.
4. Anything else that differs from the Java for the declared options.

Keep the file's header lines (// @fx, // @key) unless an option must be removed because it cannot be done as Forge does. Same rules as before: no heap (no Vec, Box, String, HashMap, format!, collect), only methods of G, use crate::{{ir::*, state::*}}.

If the file is correct, reply with exactly: OK
Otherwise output the whole corrected file in one ```rust block, then one line per change.

===== src/fx/{name}.rs =====
{t}
{java}
===== Forge SpellAbilityEffect.java =====
{SAE}
===== Engine source =====
{SRC}
'''
    open(f'{OUT}/{name}.prompt','w').write(P); open(f'{OUT}/{name}.base','w').write(subprocess.run(['git','rev-parse','HEAD:src/fx/'+name+'.rs'],cwd=R,capture_output=True,text=True).stdout.strip()); n+=1
print(n,'audit jobs')
