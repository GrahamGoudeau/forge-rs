#!/usr/bin/env python3
# dedup.py FILE... : drop @test/@count declarations (header line and its function) that another src/fx file already declares.
import sys,re,glob,os
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
for f in sys.argv[1:]:
    others=set()
    for g in glob.glob(R+'/src/fx/*.rs'):
        if os.path.abspath(g)!=os.path.abspath(f): others|=set(re.findall(r'^// @(?:test|count) (\S+)',open(g).read(),re.M))
    s=open(f).read(); out=s
    for name,fn in re.findall(r'^// @(?:test|count) (\S+) (\w+)',s,re.M):
        if name in others or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]*', name):
            out=re.sub(r'^// @(?:test|count) '+re.escape(name)+r' .*\n','',out,flags=re.M)
            out=re.sub(r'(?:///[^\n]*\n)*pub fn '+fn+r'\(.*?\n\}\n','',out,flags=re.S); print(os.path.basename(f),'dropped',name)
    open(f,'w').write(out)
