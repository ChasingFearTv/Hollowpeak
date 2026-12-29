# Cuts the songs of sources/suno into pieces at their quietest moment and packs them: res/sounds/tune_<moment>.<n>.qoa.   python -I tools/songs.py
import numpy as np, wave, sys, os, importlib.util
q=importlib.util.spec_from_file_location('voices','tools/voices.py'); V=importlib.util.module_from_spec(q); q.loader.exec_module(V)
def go(l):
    id,name,first,at=l; w=wave.open('sources/suno/'+id+'.wav'); r=w.getframerate(); a=np.frombuffer(w.readframes(w.getnframes()),'<i2').reshape(-1,w.getnchannels()).astype(np.float32)/32768
    c=[0]+([int(float(at)*r)] if float(at) else [])+[len(a)]; o=[]
    for k in range(len(c)-1):
        x=a[c[k]:c[k+1]].copy(); i=min(len(x)//4,int((.05 if k==0 else 1.5)*r)); j=int((3 if k<len(c)-2 else 1.5)*r); x[:i]*=np.linspace(0,1,i)[:,None]; x[-j:]*=np.linspace(1,0,j)[:,None]**1.4
        e=np.sqrt((x[:len(x)//r*r].reshape(-1,r,2)**2).mean((1,2))); g=min(.115/np.sqrt((np.sort(e)[len(e)//2:]**2).mean()),.98/np.abs(x).max()); f='res/sounds/tune_%s.%d.qoa'%(name,int(first)+k); open(f,'wb').write(V.qoa(x*g,r)); o.append('%s %.0f s, level x%.2f, %d KB'%(f,len(x)/r,g,os.path.getsize(f)//1024))
    return '\n'.join(o)
if __name__=='__main__':
    from concurrent.futures import ProcessPoolExecutor
    L=[l.split() for l in open('sources/suno/lines/songs.txt') if l.strip() and l[0]!='#']
    with ProcessPoolExecutor(6) as p: print('\n'.join(p.map(go,L)))
