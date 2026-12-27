"""Notes of MIDI files: [(start, length, pitch, velocity, channel, track)] in beats, tempo and time signatures"""
import struct,sys
def read(p):
    d=open(p,'rb').read(); i=d.find(b'MThd'); fmt,n,tpq=struct.unpack('>HHH',d[i+8:i+14]); i+=14; out=[];tempo=[];ts=[]
    for t in range(n):
        if d[i:i+4]!=b'MTrk': break
        L=struct.unpack('>I',d[i+4:i+8])[0]; j=i+8; e=min(len(d),j+L); i=e; now=0; st=0; on={}; name='';prog={}
        def v():
            nonlocal j; x=0
            while True:
                b=d[j]; j+=1; x=x<<7|b&127
                if b<128: return x
        while j<e:
            now+=v(); b=d[j]
            if b==255:
                k=d[j+1]; j+=2; l=v(); s=d[j:j+l]; j+=l
                if k==3: name=s.decode('latin1')
                if k==0x51: tempo.append((now,int.from_bytes(s,'big')))
                if k==0x58: ts.append((now,s[0],2**s[1]))
                if k==0x2f: break
                continue
            if b in(0xf0,0xf7): j+=1; l=v(); j+=l; continue
            if b&128: st=b; j+=1
            c=st&15; h=st&240
            if h in(0xc0,0xd0):
                if h==0xc0: prog[c]=d[j]
                j+=1; continue
            a,w=d[j],d[j+1]; j+=2
            if h==0x90 and w: 
                if (c,a) in on: s0,ve=on.pop((c,a)); out.append((s0/tpq,(now-s0)/tpq,a,ve,c,t))
                on[c,a]=(now,w)
            elif h in(0x80,0x90) and (c,a) in on: s0,ve=on.pop((c,a)); out.append((s0/tpq,(now-s0)/tpq,a,ve,c,t))
        out_n=[(t,name,dict(prog))]
        names.append(out_n[0])
    return sorted(out),[(a/tpq,round(60e6/b,1)) for a,b in tempo],[(a/tpq,b,c) for a,b,c in ts]
names=[]
N='C C# D D# E F F# G G# A A# B'.split()
nn=lambda p:N[p%12]+str(p//12-1)
if __name__=='__main__':
    for p in sys.argv[1:]:
        names.clear(); ev,te,ts=read(p); print('#####',p,'tempo',te[:5],len(te),'ts',ts[:3],'len',round(max(e[0]+e[1] for e in ev)))
        nm={t:(n,pr) for t,n,pr in names}
        for k in sorted({(e[5],e[4]) for e in ev}):
            x=[e for e in ev if (e[5],e[4])==k]
            print(k,repr(nm[k[0]][0][:22]),nm[k[0]][1].get(k[1]),'n',len(x),'range',nn(min(e[2] for e in x)),nn(max(e[2] for e in x)),'od',round(x[0][0],1),' '.join(f'{nn(e[2])}@{e[0]:.4g}' for e in x[:14]))
