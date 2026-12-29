#!/usr/bin/env python3
# Work per turn in recorded whole games: stats.py FILE.gz...
import gzip,json,sys,collections as C
def q(v,p): v=sorted(v); return v[min(len(v)-1,int(len(v)*p))] if v else 0
T=C.Counter(); games=turns=0; ents=[]; ch=[]; acts=C.Counter(); meth=C.Counter(); perturn=[]
for f in sys.argv[1:]:
  for l in gzip.open(f,'rt'):
    r=json.loads(l)
    if r['err']: T['err']+=1; continue
    games+=1; last=None; n=0; bf={}
    for e in r['ev']:
      if 's' in e:
        s=e['s']; T['priority points']+=1; n+=1
        if s['turn']!=last:
          turns+=1; last=s['turn']; perturn.append(n); n=0
        ch.append(len(s.get('ob',[])))
        for o in s.get('ob',[]): bf[o['id']]='o' in o
        ents.append(sum(bf.values()))
      elif 'act' in e:
        if e['act']: T['actions']+=1; acts[e['act'][0]['k']]+=1
        else: T['passes']+=1
      elif 'c' in e: T['choices']+=1; meth[e['c']]+=1
      elif 'att' in e: T['attack decl']+=1; T['attackers']+=len(e['att'])
      elif 'blk' in e: T['block decl']+=1; T['blockers']+=len(e['blk'])
      elif 'paid' in e: T['payments']+=1
      elif 'rnd' in e: T['random']+=1
print('games',games,'turns',turns,'turns/game %.1f'%(turns/games))
for k,v in T.most_common(): print('%8.2f per turn  %s'%(v/turns,k))
print('objects changed between priority points: mean %.2f p50 %d p90 %d p99 %d max %d'%(sum(ch)/len(ch),q(ch,.5),q(ch,.9),q(ch,.99),max(ch)))
print('permanents: mean %.1f p50 %d p90 %d p99 %d max %d'%(sum(ents)/len(ents),q(ents,.5),q(ents,.9),q(ents,.99),max(ents)))
print('priority points per turn p50 %d p90 %d p99 %d'%(q(perturn,.5),q(perturn,.9),q(perturn,.99)))
print(acts, meth.most_common(12))
