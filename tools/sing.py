# Lets the recorded voices of the villagers and the lizard folk sing: takes a steady vowel out of their own spoken lines and lays it on the melodies of the band songs, period by period.
# Writes res/sing/<voice>_<song>.qoa (one time through, all voices of a song keep the same time) and h_<voice>_<song>.qoa (hummed with a closed mouth).   python -I tools/sing.py
import numpy as np, wave, sys, os, importlib.util
q=importlib.util.spec_from_file_location('voices','tools/voices.py'); V=importlib.util.module_from_spec(q); q.loader.exec_module(V); R=24000
# name: people, slower by, seconds of rest at the end, notes as midi,start,end
S={}
def song(k,people,slow,rest,t): S[k]=(people,slow,rest,[tuple(float(x) for x in n.split(',')) for n in t.strip('[]').split('],[')])
exec(open('tools/songs_notes.py').read())
def samples(v):
    d=open('res/voices/'+v+'.qoa','rb').read(); import struct
    ch,rate=d[8],int.from_bytes(d[9:12],'big'); n=struct.unpack('>I',d[4:8])[0]; SC=[1,7,21,45,84,138,211,304,421,562,731,928,1157,1419,1715,2048]; Q=[.75,-.75,2.5,-2.5,4.5,-4.5,7,-7]; DQ=[[int(np.ceil(s*x-.5)) if x<0 else int(np.floor(s*x+.5)) for x in Q] for s in SC]
    o=[]; p=8; got=0
    while got<n and got<R*75:
        ln=int.from_bytes(d[p+4:p+6],'big'); p+=8; h=list(struct.unpack('>4h',d[p:p+8])); w=list(struct.unpack('>4h',d[p+8:p+16])); p+=16
        for s in range(0,ln,20):
            z=int.from_bytes(d[p:p+8],'big'); p+=8; dq=DQ[z>>60]
            for i in range(min(20,ln-s)):
                r=dq[(z>>(57-3*i))&7]; x=max(-32768,min(32767,((h[0]*w[0]+h[1]*w[1]+h[2]*w[2]+h[3]*w[3])>>13)+r)); e=r>>4
                for k in range(4): w[k]+=-e if h[k]<0 else e
                h=[h[1],h[2],h[3],x]; o.append(x)
        got+=ln
    return np.array(o,np.float32)/32768,rate
def pitch(a,lo,hi):   # per 10 ms: frequency and how clean the tone is
    W=1200; f=[]; 
    for i in range(0,len(a)-W,240):
        x=a[i:i+W]; x=x-x.mean(); e=float((x*x).mean()); X=np.fft.rfft(x*np.hanning(W),4096); c=np.fft.irfft(np.abs(X)**2); c/=c[0]+1e-9; w=np.fft.irfft(np.abs(np.fft.rfft(np.hanning(W),4096))**2); w/=w[0]; c=c[:600]/np.maximum(.1,w[:600]); a0,a1=int(R/hi),int(R/lo); k=a0+int(np.argmax(c[a0:a1])); f.append((R/k,c[k],e))
    return np.array(f)
def vowel(v):
    a,r=samples(v); assert r==R; man=v in('m1','m2','g1','l1','l2'); lo,hi=(60,240) if man else (130,380); f=pitch(a,lo,hi); best=[]; L=11; loud=np.percentile(f[:,2],80)
    F=np.fft.rfftfreq(2048,1/R)
    for i in range(0,len(f)-L):
        g=f[i:i+L]; w=g[:,0]; 
        if g[:,1].min()<.80 or g[:,2].min()<loud*.5 or w.std()/w.mean()>.045: continue
        x=a[i*240:i*240+L*240+960]; P=[np.log(np.abs(np.fft.rfft(x[k:k+2048]*np.hanning(2048)))**2+1e-7) for k in (0,600,1200)]; B=[np.array([p[(F>=b)&(F<b*1.35)].mean() for b in (200,270,365,492,665,898,1212,1636,2209,2982,4026)]) for p in P]; mv=np.abs(B[2]-B[0]).mean(); m=np.mean(B,0)
        # open round vowels (ah, oh): strong between 500 and 1200, falling above
        best.append((mv*.5+w.std()/w.mean()*18+(1-g[:,1].mean())*5-(m[3:7].mean()-m[8:].mean())*.35-(m[4:6].mean()-m[:2].mean())*.12,i))
    best.sort(); i=best[0][1]; return a[i*240:i*240+(L+4)*240],float(np.median(f[i:i+L,0])),len(best)
def periods(x,f0):   # two-period windows centred on the pitch marks
    T=R/f0; m=[int(np.argmax(np.abs(x[int(T):int(2*T)])))+int(T)]; s=np.sign(x[m[0]])
    while m[-1]+2.2*T<len(x): c=int(m[-1]+T); d=int(T*.18); y=x[c-d:c+d+1]*s; m.append(c-d+int(np.argmax(y)))
    n=int(T); return [x[k-n:k+n]*np.hanning(2*n) for k in m if k-n>=0 and k+n<=len(x)]
def lp(x,f,o=2):
    X=np.fft.rfft(x); w=np.fft.rfftfreq(len(x),1/R); return np.fft.irfft(X/(1+(w/f)**(2*o)),len(x))
def render(v,k,G,f0,hum):
    people,slow,rest,N=S[k]; rng=np.random.default_rng(abs(hash((v,k)))%2**31 if False else sum(map(ord,v+k))); t0=N[0][1]; N=[(m,(a-t0)*slow+.05,(b-t0)*slow+.05) for m,a,b in N]; end=N[-1][2]; total=end+rest
    mid={'w':60,'l':43}.get(v[0],54)+(12 if v=='l3' else 0); med=np.median([n[0] for n in N]); shift=12*round((mid-med)/12); n=int(total*R); out=np.zeros(n+4000); late=rng.uniform(-.012,.018) # nobody is exactly on time
    # curves per millisecond
    M=int(total*1000)+1; pc=np.zeros(M); am=np.zeros(M); na=np.zeros(M); 
    for i,(m,a,b) in enumerate(N):
        nx=N[i+1][1] if i+1<len(N) else end+9; tied=nx-b<.06; e=nx if tied else min(b+.03,nx); A,B=int((a+late)*1000),min(M,int((e+late)*1000)); A=max(0,A); d=B-A
        if d<20: continue
        tt=np.arange(d)/1000.; p=np.full(d,m+shift,float); 
        if i and N[i-1][2]>a-.08: p+=(N[i-1][0]-m)*np.exp(-tt/.022)     # slides from the last note
        else: p-=.9*np.exp(-tt/.045)
        p+=np.sin(2*np.pi*(5.1+rng.uniform(-.3,.3))*tt)*.28*np.clip((tt-.22)/.3,0,1); pc[A:B]=p
        g=np.minimum(1,tt/.03+(.35 if i and tied else 0))*np.minimum(1,(d/1000.-tt)/(.05 if not tied else .02)+(.35 if tied else 0)); g*=.82+.18*np.sin(np.pi*np.minimum(1,tt/(d/1000.))); am[A:B]=np.maximum(am[A:B],g); na[A:B]=np.maximum(0,1-tt/.055)
    pc+=np.interp(np.arange(M),np.arange(0,M+200,200),rng.normal(0,.10,len(np.arange(0,M+200,200))))
    t=.0; j=0; nas=np.zeros(n+4000); q=len(G)
    order=[]; 
    while t<total-.05:
        ms=min(M-1,int(t*1000)); 
        if am[ms]<.01: t+=.002; continue
        f=440*2**((pc[ms]-69)/12)*(1+rng.normal(0,.004)); z=int(j)%(2*q-2); g=G[z if z<q else 2*q-2-z]; T=R/f; i=int(t*R)-len(g)//2; h=am[ms]*(1+rng.normal(0,.03))*np.sqrt(f0/f)
        w=g*h
        if i>=0 and i+len(w)<len(out): (out if True else nas)[i:i+len(w)]+=w; nas[i:i+len(w)]+=w*na[ms]
        j+=.5; t+=1/f
    # the start of each note is an m or n: closed mouth, only the low part is heard
    if hum: y=lp(out,520,2)*1.0+lp(out,1500,2)*.06; br=lp(rng.normal(0,1,len(out)),2600,1)
    else: y=out-nas+lp(nas,420,2)*.9; br=lp(rng.normal(0,1,len(out)),5000,1)
    env=np.interp(np.arange(len(y))/R*1000,np.arange(M),am); e=np.sqrt((y**2).mean()); y=y+br*env*e*(.05 if hum else .035); y=y[:n]; act=np.sqrt((y[env[:n]>.3]**2).mean()); y*=min(.13/act,.9/np.abs(y).max())
    return y.astype(np.float32)
def go(v):
    x,f0,c=vowel('l2' if v=='l3' else v); G=periods(x,f0); e=[np.sqrt((g**2).mean()) for g in G]; G=[g*np.mean(e)/a for g,a in zip(G,e)]; r=[]; os.makedirs('res/sing',exist_ok=True)
    for k in S:
        for hum in (0,1):
            y=render(v,k,G,f0,hum); open('res/sing/%s%s_%s.qoa'%('h_' if hum else '',v,k),'wb').write(V.qoa(y[:,None],R)); r.append((k,len(y)/R))
            if len(sys.argv)>1: w=wave.open(sys.argv[1]+'/%s_%s%d.wav'%(v,k,hum),'wb'); w.setnchannels(1); w.setsampwidth(2); w.setframerate(R); w.writeframes((y*32000).astype('<i2').tobytes()); w.close()
            f=pitch(y,60,900); g=f[(f[:,1]>.8)&(f[:,2]>1e-3)]; r[-1]+=(round(float(np.median(12*np.log2(g[:,0]/440)+69)),1),)
    return '%s: vowel at %.0f Hz of %d, %d periods; '%(v,f0,c,len(G))+' '.join('%s %.1fs %s'%a for a in r)
if __name__=='__main__':
    from concurrent.futures import ProcessPoolExecutor
    with ProcessPoolExecutor(8) as p:
        for l in p.map(go,['w1','w2','m1','m2','g1','l1','l2','l3']): print(l)
