#!/usr/bin/env python3
# gamejobs.py N SEED : deck files for real decks (lab gauntlet and holdout, tournament lists in meta.json) and N game jobs between random pairs.
import json,os,random,sys,glob
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); L=os.environ['FORGE_LAB']; D=R+'/oracle/decks'; os.makedirs(D,exist_ok=True)
for i,d in enumerate(json.load(open(L+'/data/meta.json'))):
    open(f'{D}/meta-{i:03d}.dck','w').write('[metadata]\nName=meta-%03d\n[Main]\n' % i+''.join(f'{n} {c}\n' for c,n in d['main'].items()))
decks=sorted(glob.glob(D+'/*.dck')+glob.glob(L+'/decks/gauntlet/*.dck')+glob.glob(L+'/decks/holdout/*.dck'))
rng=random.Random(int(sys.argv[2])); n=int(sys.argv[1])
with open(sys.argv[3] if len(sys.argv) > 3 else R+'/oracle/games.jobs','w') as f:
    for k in range(n): a,b=rng.sample(decks,2); f.write(f'G\t{a}\t{b}\t{k}\n')
print(len(decks),'decks',n,'jobs')
