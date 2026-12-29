# Cuts recordings of spoken lines (sources/suno/*.wav, scripts in sources/suno/lines/<voice>.txt, one "kind|text" per line) into the game's voices:
# res/voices/<voice>.qoa holds all lines of a voice behind each other, res/voices/<voice>.txt says kind, start and end sample and the words of each line.
# A hum or a chord held under the voice is filtered out. python -I tools/voices.py [voice ...]   (-I: recordings come from outside)
import numpy as np, wave, sys, os
R=24000
def load(f):
    w=wave.open(f); r=w.getframerate(); a=np.frombuffer(w.readframes(w.getnframes()),'<i2').reshape(-1,w.getnchannels()).astype(np.float32).mean(1)/32768
    k=r//R; assert k*R==r; n=np.arange(-32,33); c=np.sinc(n/k*.94)*np.hanning(65); c/=c.sum()   # halve the rate, low-passed first
    m=1<<int(np.ceil(np.log2(len(a)+65))); a=np.fft.irfft(np.fft.rfft(a,m)*np.fft.rfft(c,m),m)[32:32+len(a)]; return a[::k].astype(np.float32)
N,H=1024,256; W=np.sqrt(np.hanning(N+1)[:N]).astype(np.float32)
def spectrum(a):
    a=np.pad(a,(N,N*2)); i=np.arange(0,len(a)-N,H); return np.fft.rfft(a[i[:,None]+np.arange(N)]*W,axis=1).astype(np.complex64)
def sound(X,n):
    f=np.fft.irfft(X,N,axis=1)*W; o=np.zeros(len(f)*H+N*2,np.float32); [np.add.at(o,(np.arange(q,len(f),4)[:,None]*H+np.arange(N)),f[q::4]) for q in range(4)]; return o[N:N+n]/2
def hum(P,half=280):
    """What lies under the voice in each frequency: a low percentile over some seconds around each moment."""
    T=len(P); at=np.arange(0,T,60); F=np.array([np.percentile(P[max(0,t-half):t+half],18,axis=0) for t in at]); return np.stack([np.interp(np.arange(T),at,F[:,b]) for b in range(P.shape[1])],1).astype(np.float32)
def clean(a):
    X=spectrum(a); P=np.abs(X)**2; k=np.ones(5)/5; P2=np.apply_along_axis(lambda v:np.convolve(v,k,'same'),0,P); F=hum(P2); g=np.clip(1-2.8*F/(P2+1e-12),.02,1)**.8; g=np.apply_along_axis(lambda v:np.convolve(v,np.ones(3)/3,'same'),0,g); return sound(X*g,len(a)),P2,F
def cut(P,F,lines,show,w=(2.5,3.0,9,16,.5,10)):
    """Where each line starts and ends: a new line begins with a sharp rise out of a quiet moment, and every line lasts about as long as it has letters."""
    b=slice(int(300*N/R),int(9000*N/R)); q=R/H; db=10*np.log10(P[:,b].sum(1)+1e-9); n=len(db); hi=np.percentile(db,95); db=np.maximum(db,hi-60); on=db>hi-24; V=np.concatenate([[0],np.cumsum(on)])
    m=int(.45*q); C=[(0,0.)]
    for t in range(3,n-3):
        a=db[max(0,t-5):t+6]
        if db[t]>a.min() or (C[-1][0]>=t-5 and C[-1][0]>0): continue
        rise=db[t:t+14].max()-db[t]; u=np.nonzero(db[max(0,t-200):t+1]>hi-w[3])[0]; still=min(1,(min(t,200)-u[-1])/q/w[4]) if len(u) else 1
        if rise>w[2] and db[t]<hi-10: C.append((t,float(np.clip((rise-w[2])/25,0,1)*.4+still*.8)))
    C.append((n-1,0.)); K=len(C); L=len(lines); want=np.array([max(4,len(t.replace('.','').replace('!','')))+2 for t in lines],float); per=V[-1]/want.sum(); INF=1e18; D=np.full((L+1,K),INF); G=np.zeros((L+1,K),int); D[0,0]=0
    if V[C[1][0]]<4: D[0,1]=0
    for l in range(1,L+1):
        x=want[l-1]*per
        for k in range(l,K):
            for z in range(max(l-1,k-26),k):
                if D[l-1,z]>=INF: continue
                v=V[C[k][0]]-V[C[z][0]]
                if v<4: continue
                c=w[0]*np.log((v+w[5])/(x+w[5]))**2-w[1]*C[k][1]
                if D[l-1,z]+c<D[l,k]: D[l,k]=D[l-1,z]+c; G[l,k]=z
    k=K-1; out=[]; odd=0
    for l in range(L,0,-1): z=G[l,k]; out.append((z,k)); k=z
    out.reverse(); o=[]
    for (z,k),l,y in zip(out,lines,want):
        s,t=C[z][0],C[k][0]; top=np.sort(db[s:t])[-6:].mean(); on2=np.nonzero(db[s:t]>top-32)[0]; e=s+on2[-1]+2 if len(on2) else t; r=(V[t]-V[s]+10)/(y*per+10); bad=r<.5 or r>2 or C[z][1]<.45; odd+=bad and z>1; o.append((s,min(e,t)))
        if show and (bad or show>1): print('   %6.2f %5.2f border %.2f  %.2f %s %s'%(s/q,(e-s)/q,C[z][1],r,'<<' if bad else '  ',l))
    if show: print('   possible borders',K,'lines',L,'cost %.1f'%D[L,K-1],'odd',odd)
    return o
def bursts(on,a,b,want,q):
    o=[]; i=a
    while i<b:
        if on[i]:
            j=i
            while j<b and on[j]: j+=1
            if o and i-o[-1][1]<.07*q: o[-1][1]=j
            elif j-i>=.05*q or o and i-o[-1][1]<.15*q: o.append([i,j])
            i=j
        else: i+=1
    while len(o)>want: k=min(range(len(o)-1),key=lambda k:o[k+1][0]-o[k][1]); o[k][1]=o[k+1][1]; del o[k+1]
    return [x for x in o if x[1]-x[0]>=.12*q]
def cutwords(P,words,lines,show):
    """The same, when it is known when each word is spoken (sources/suno/lines/<voice>.words.json: word, start, end in seconds)."""
    import difflib
    b=slice(int(300*N/R),int(9000*N/R)); q=R/H; db=10*np.log10(P[:,b].sum(1)+1e-9); n=len(db); hi=np.percentile(db,95); sm=np.convolve(db,np.ones(3)/3,'same')
    A=[]; TA=[]
    for w,s,e in words:
        t=w.lower(); part=t.split('(pause)'); c=[(ch,k==len(part)-1) for k,p in enumerate(part) for ch in p if ch.isalnum()]; m=sum(1 for z in c if z[1]); j=0
        for ch,last in c: A.append(ch); TA.append((s+(e-s)*j/m,s+(e-s)*(j+1)/m) if last else None); j+=last
    B=[]; LB=[]
    for i,l in enumerate(lines):
        for ch in l.lower():
            if ch.isalnum(): B.append(ch); LB.append(i)
    span=[None]*len(lines); hit=[0]*len(lines)
    for i,j,m in difflib.SequenceMatcher(None,A,B,False).get_matching_blocks():
        for k in range(m):
            t=TA[i+k]; l=LB[j+k]
            if t: span[l]=(min(t[0],span[l][0]),max(t[1],span[l][1])) if span[l] else t; hit[l]+=1
    for i,l in enumerate(lines):
        if span[i] and (hit[i]<.6*sum(c.isalnum() for c in l) or span[i][1]-span[i][0]>2.5+.16*len(l)): span[i]=None
    fr=lambda t:int(round(t*q))+N//H   # seconds to frames of the padded spectrum
    def quiet(a,b):
        """The longest quiet stretch between two moments; if there is none, the quietest moment."""
        a=max(0,a); b=min(n,max(b,a+2)); d=sm[a:b]; th=max(d.min()+7,hi-34); best=None; i=0
        while i<len(d):
            if d[i]<=th:
                j=i
                while j<len(d) and d[j]<=th: j+=1
                if best is None or j-i>best[1]-best[0]: best=(i,j)
                i=j
            else: i+=1
        return a+best[0],a+best[1]
    if span[0] is None: # the same at the very start
        k0=next(i for i in range(len(lines)) if span[i]); on=sm>hi-26; c=fr(span[k0][0])+3
        while c>0 and on[c-1]: c-=1
        first=bursts(on,0,c,k0,q)
    else: first=[]
    known=[i for i in range(len(lines)) if span[i]]; out=[None]*len(lines); odd=0
    for k,(l0,l1) in enumerate(first): out[k]=[max(0,l0-3),l1+4,l1]
    for z,i in enumerate(known):
        s,e=fr(span[i][0]),fr(span[i][1])
        if z==0: s0=max(first[-1][1]+2 if first else 0,s-10); s0=s0+int(np.argmin(sm[s0:s+3]))
        else: p=known[z-1]; s0=out[p][2]
        nxt=fr(span[known[z+1]][0]) if z+1<len(known) else min(n,e+int(1.6*q)); gap=z+1<len(known) and known[z+1]>i+1; lost=(i+1,known[z+1]) if gap else None
        if lost: # short cries nobody wrote a time for: the bursts of sound between this line and the next one
            on=sm>hi-26; a=e; c=nxt+3
            while a<c and on[a]: a+=1
            while c>a and on[c-1]: c-=1
            L=bursts(on,a,c,lost[1]-lost[0],q); 
            for k,(l0,l1) in enumerate(L): out[lost[0]+k]=[l0-3,l1+4,l1]
            out[i]=[s0,a+4,(L[-1][1]+2 if L else c)]; out[i][2]=max(out[i][2],min(c,out[i][2])); u,v=quiet(out[i][2],nxt+int(.10*q)); out[i][2]=v-1
        else: u,v=quiet(e-int(.12*q),nxt+int(.10*q)); out[i]=[s0,u+3,v-1]
    for i in range(len(lines)):
        if out[i]: out[i]=(out[i][0],min(out[i][1],out[i][0]+int(12*q))); s,e=out[i]; x=len(lines[i]); bad=(e-s)/q<.22 or (e-s)/q>1.6+x*.12
        else: bad=True
        odd+=bad
        if show and (bad or show>1): print('   ',lines[i],'%.2f %.2f'%(out[i][0]/q,(out[i][1]-out[i][0])/q) if out[i] else 'not heard, left out')
    if show: print('   with word times: odd',odd,'of',len(lines))
    return out
def qoa(a,R=R):
    """Quite OK Audio; a: samples, or samples x channels."""
    import struct
    DQ=[[0]*8 for _ in range(16)]; SF=[round((s+1)**2.75) for s in range(16)]
    for s in range(16):
        for i,v in enumerate((.75,-.75,2.5,-2.5,4.5,-4.5,7,-7)): DQ[s][i]=int(np.floor(abs(SF[s]*v)+.5)*(1 if v>0 else -1))
    from numba import njit
    @njit
    def enc(x,DQ,SF,out):
        Q=np.array([7,7,7,5,5,3,3,1,0,0,2,2,4,4,6,6,6]); n=len(x); o=0; hs=np.zeros(4,np.int64); ws=np.array([0,0,-8192,16384],np.int64); prev=0; state=np.zeros((n//5120+1,8),np.int64); sl=0
        for i in range(0,n,20):
            if i%5120==0:
                state[i//5120,:4]=hs; state[i//5120,4:]=ws
            m=min(20,n-i); best=1<<62; bs=0
            for si in range(16):
                sf=(si+prev)%16; h=hs.copy(); w=ws.copy(); err=0; val=sf
                for j in range(m):
                    p=(h[0]*w[0]+h[1]*w[1]+h[2]*w[2]+h[3]*w[3])>>13; s=x[i+j]; r=s-p; rec=((65536+SF[sf]-1)//SF[sf]); y=(r*rec+32768)>>16; 
                    if y!=0: y=y+(1 if r>0 else -1 if r<0 else 0)-(1 if y>0 else -1)
                    y=max(-8,min(8,y)); q=Q[y+8]; d=DQ[sf,q]; v=max(-32768,min(32767,p+d)); e=s-v; err+=e*e
                    if err>best: break
                    dd=d>>4
                    for t in range(4): w[t]+= -dd if h[t]<0 else dd
                    h[0]=h[1]; h[1]=h[2]; h[2]=h[3]; h[3]=v; val=(val<<3)|q
                else:
                    for _ in range(m,20): val=val<<3
                    if err<best: best=err; bs=val; bh=h; bw=w; bf=sf
            prev=bf; hs=bh; ws=bw; out[sl]=bs; sl+=1
        return state
    a=a.reshape(len(a),-1); C=a.shape[1]; x=np.clip(np.round(a*32767),-32768,32767).astype(np.int64); n=len(x); T=[]
    for c in range(C): out=np.zeros((n+19)//20,np.int64); T.append((out,enc(x[:,c].copy(),np.array(DQ,np.int64),np.array(SF,np.int64),out)))
    b=bytearray(b'qoaf'+struct.pack('>I',n))
    for f,i in enumerate(range(0,n,5120)):
        m=min(5120,n-i); s=np.stack([o[i//20:(i+m+19)//20] for o,_ in T],1).reshape(-1); b+=struct.pack('>Q',C<<56|R<<32|m<<16|8+16*C+8*len(s))
        for _,st in T:
            for part in (st[f,:4],st[f,4:]):
                v=0
                for h in part: v=v<<16|int(h)&0xffff
                b+=struct.pack('>Q',v)
        b+=(s.view(np.uint64)).astype('>u8').tobytes()
    return bytes(b)
if __name__=='__main__':
    D='sources/suno/'; who=dict(l.split() for l in open(D+'lines/voices.txt') if l.strip()); names=[a for a in sys.argv[1:] if a[0]!='-'] or list(who); show=2 if '-all' in sys.argv else 1; os.makedirs('res/voices',exist_ok=True)
    for v in names:
        ls=[x.split('|',1) for x in open(D+'lines/'+v+'.txt',encoding='utf8').read().split('\n') if x]; a=load(D+who[v]+'.wav'); print(v,'%.0f s'%(len(a)/R)); c,P,F=clean(a); jw=D+'lines/'+v+'.words.json'; at=cutwords(P,__import__('json').load(open(jw)),[t for _,t in ls],show) if os.path.exists(jw) else cut(P,F,[t for _,t in ls],show); out=[]; pos=0; tx=[]
        for se,(k,t) in zip(at,ls):
            if se is None: continue
            s,e=se
            i=max(0,s*H-N-int(.05*R)); j=min(len(c),e*H-N+int(.16*R)); x=c[i:j].copy(); n=int(.02*R); m=int(.10*R); x[:n]*=np.linspace(0,1,n); x[-m:]*=np.linspace(1,0,m)**1.5; loud=np.sqrt(np.percentile(np.convolve(x*x,np.ones(1200)/1200,'same'),90)); x*=min(.12/(loud+1e-4),9); top=np.abs(x).max(); x*=min(1,.92/top); out.append(x); tx.append('%s|%d|%d|%s'%(k,pos,pos+len(x),t)); pos+=len(x)
        z=np.concatenate(out); open('res/voices/'+v+'.qoa','wb').write(qoa(z)); open('res/voices/'+v+'.txt','w',encoding='utf8',newline='\n').write('\n'.join(tx)); print('   %d lines, %.0f s, %d KB'%(len(tx),len(z)/R,os.path.getsize('res/voices/'+v+'.qoa')//1024))
