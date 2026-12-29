#!/usr/bin/env python3
# ds.py DIR [parallel] : every DIR/*.prompt without a .out goes to the worker model; writes .out, appends cost to jobs/ledger.jsonl
# Stops taking jobs when the account has less than FLOOR dollars left (exit 3: switch to the fallback worker).
import sys,os,json,time,glob,urllib.request,concurrent.futures as cf
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); D=sys.argv[1]; N=int(sys.argv[2]) if len(sys.argv)>2 else 16; FLOOR=1.0
KEY=open(os.path.expanduser('~/.config/openrouter/key')).read().strip(); MODEL=dict(l.strip().split('=',1) for l in open(R+'/local.env') if '=' in l)['DS_MODEL']
def call(path,body=None,t=900):
    q=urllib.request.Request('https://openrouter.ai/api/v1/'+path,json.dumps(body).encode() if body else None,{'Authorization':'Bearer '+KEY,'Content-Type':'application/json'})
    return json.load(urllib.request.urlopen(q,timeout=t))
def left(): d=call('credits',t=30)['data']; return d['total_credits']-d['total_usage']
def job(f):
    for k in range(4):
        try:
            t=time.time(); r=call('chat/completions',dict(model=MODEL,messages=[dict(role='user',content=open(f).read())],max_tokens=60000,usage=dict(include=True)))
            c=r['choices'][0]; x=c['message'].get('content') or ''; u=r.get('usage',{})
            json.dump(dict(job=f,s=round(time.time()-t),finish=c.get('finish_reason'),inp=u.get('prompt_tokens'),out=u.get('completion_tokens'),cost=u.get('cost')),L); L.write('\n'); L.flush()
            if not x or c.get('finish_reason')=='length': raise RuntimeError('empty or cut off')
            open(f[:-7]+'.out','w').write(x); return f,'ok',u.get('cost')
        except Exception as e: err=f'{type(e).__name__} {str(e)[:120]}'; time.sleep(5*2**k)
    return f,'FAILED '+err,0
L=open(R+'/jobs/ledger.jsonl','a'); J=[f for f in sorted(glob.glob(D+'/*.prompt')) if not os.path.exists(f[:-7]+'.out')]; b=left(); print(f'{len(J)} jobs, ${b:.2f} left',flush=True); rc=0
with cf.ThreadPoolExecutor(N) as X:
    for i in range(0,len(J),N*4):
        if left()<FLOOR: print('BUDGET FLOOR REACHED'); rc=3; break
        for f,s,c in X.map(job,J[i:i+N*4]): print(os.path.basename(f),s,c,flush=True)
sys.exit(rc)
