#!/usr/bin/env python3
"""record.py scenarios SEEDS PROCS | games JOBFILE PROCS : run the recorder over many jobs. Resumable: finished chunks are skipped."""
import sys,os,random,subprocess,threading,queue,time,select
H=os.path.dirname(os.path.abspath(__file__)); kind,arg,procs=sys.argv[1],sys.argv[2],int(sys.argv[3])
if kind=='scenarios':
    names=[l.rstrip('\n') for l in open(H+'/names.txt') if not l.startswith('VARIANT')]
    jobs=[f'S\t{n}\t{s}' for s in range(int(arg)) for n in names]; size=250
else: jobs=open(arg).read().splitlines(); size=40
if kind=='scenarios':  # every card at seed 0 first, then seed 1, ...; shuffled inside each seed
    k=len(names); jobs=[j for s in range(int(arg)) for j in random.Random(s).sample(jobs[s*k:(s+1)*k],k)]
q=queue.Queue(); st={'done':0,'uses':0,'err':0,'restart':0}; lk=threading.Lock()
for i in range(0,len(jobs),size):
    if not os.path.exists(f'{H}/cases/{kind}-{i//size:05d}.ok'): q.put((i//size,jobs[i:i+size]))
total=q.qsize()*size
def work():
    while True:
        try: n,js=q.get_nowait()
        except queue.Empty: return
        part=0; left=js
        while left:
            f=f'{H}/cases/{kind}-{n:05d}-{part}.gz'; p=subprocess.Popen(['nice','-n','10',H+'/rec.sh',f] if 0 else ['nice','-n','10','bash','-c',f': > "{f}"; exec "{H}/rec.sh" "{f}"'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
            threading.Thread(target=lambda p=p,left=left:(p.stdin.write('\n'.join(left)+'\n'),p.stdin.close()),daemon=True).start(); got=0
            while True:
                r,_,_=select.select([p.stdout],[],[],150)
                if not r: p.kill(); got+=1; break   # hung: skip the job it hung on
                l=p.stdout.readline()
                if not l: break
                if l.startswith('D\t'):
                    t=l.split('\t'); got+=1
                    with lk: st['done']+=1; st['uses']+=t[2]!='0'; st['err']+=t[4]!=''
            p.wait(); part+=1; left=left[got:] if got else left[1:]
            if left: 
                with lk: st['restart']+=1
        open(f'{H}/cases/{kind}-{n:05d}.ok','w').write(str(part))
ts=[threading.Thread(target=work) for _ in range(procs)]; [t.start() for t in ts]; t0=time.time()
while any(t.is_alive() for t in ts):
    time.sleep(60); d=time.time()-t0; print(f"beat {d:.0f}s done {st['done']}/{total} used {st['uses']} err {st['err']} restarts {st['restart']} left {(total-st['done'])/max(st['done']/d,1e-9)/60:.0f}m",flush=True)
print('FINISHED',st,flush=True)
