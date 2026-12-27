"""Rows of Amiga ProTracker modules, with the time of each one"""
import struct,sys
from collections import Counter
P=[856,808,762,720,678,640,604,570,538,508,480,453]
PER={}
for o in range(-1,4):
    for i,p in enumerate(P): PER[round(p/2**o)]=36+12*o+i   # 428 -> 48
def pn(p):
    k=min(PER,key=lambda q:abs(q-p)); return PER[k]
def readmod(path):
    """rows: list of (seconds, dur, [cells]) ; cell=(note|None, sample, eff, par); names, finetunes"""
    d=open(path,'rb').read(); names=[];ln=[]
    for i in range(31):
        o=20+30*i; names.append(d[o:o+22].split(b'\0')[0].decode('latin1')); ln.append(struct.unpack('>HBBHH',d[o+22:o+30]))
    n=d[950]; order=list(d[952:952+n]); np=max(d[952:1080])+1; off=1084
    pats=[]
    for p in range(np):
        rows=[]
        for r in range(64):
            c=[]
            for ch in range(4):
                a,b,x,y=d[off+p*1024+r*16+ch*4:][:4]; per=(a&15)<<8|b
                c.append((pn(per) if per else None,a&240|x>>4,x&15,y))
            rows.append(c)
        pats.append(rows)
    speed,bpm,t=6,125,0; out=[]; pos=0;row=0;seen=set()
    while pos<n and (pos,row) not in seen:
        seen.add((pos,row)); c=pats[order[pos]][row]; jump=None
        for _,_,e,q in c:
            if e==15 and q: 
                if q<32: speed=q
                else: bpm=q
            if e==13: jump=(pos+1,(q>>4)*10+(q&15))
            if e==11: jump=(q,0)
        dt=speed*2.5/bpm; out.append((t,dt,pos,row,c)); t+=dt
        if jump: pos,row=jump
        else:
            row+=1
            if row==64: pos,row=pos+1,0
    return out,names,ln,order
N='C-C#D-D#E-F-F#G-G#A-A#B-'
nn=lambda p:N[p%12*2:p%12*2+2]+str(p//12-1) if p is not None else '...'
if __name__=='__main__':
    for p in sys.argv[1:]:
        out,names,ln,order=readmod(p); print('####',p,'len %.0fs'%out[-1][0],'order',order)
        ct=Counter();rg={}
        for t,dt,pos,row,c in out:
            for k,(n,s,e,q) in enumerate(c):
                if n is not None and s: ct[s,k]+=1; rg.setdefault(s,[]).append(n)
        for s in sorted(rg): print(s,repr(names[s-1]),'len',ln[s-1][0]*2,'loop',ln[s-1][4]*2,'n',len(rg[s]),nn(min(rg[s])),nn(max(rg[s])),{k:v for (a,k),v in ct.items() if a==s})
