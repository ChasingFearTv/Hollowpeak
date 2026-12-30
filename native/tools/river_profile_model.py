"""Independent exact-bit model of the two-pass width reduction."""
from pathlib import Path
import struct
MASK=(1<<32)-1

def h(seed,a,b,c):
    mix=((seed^0x5bd1e995)*1540483477)&MASK
    v=((a*374761393)^(b*668265263)^(c*1274126177)^mix)&MASK
    v=((v^(v>>13))*1274126177)&MASK;v^=v>>16;v=(v*0x85ebca6b)&MASK;v^=v>>13
    return v/4294967296.
def ch(key):
    key &= (1<<64)-1
    return (((key^(key>>32))*17)+key)&MASK
def decode(x):return struct.unpack('>d',int(x,16).to_bytes(8,'big'))[0]
def bits(x):return struct.pack('>d',x)
def clamp(x,a,b):return max(a,min(b,x))
count=points=falls=old_work=new_work=0
for line in Path(__file__).with_name('river_profile_fixtures.txt').read_text().splitlines():
    a=line.split();seed,n=map(int,a[:2]);ids=list(map(int,a[2:2+n]));arrays=[[decode(x) for x in a[2+i*n:2+(i+1)*n]] for i in range(1,7)]
    lens,level,*expected=arrays;great=[0.]*n;wide=[0.]*n;along=[0.]*n
    for k in range(1,n):along[k]=along[k-1]+lens[k-1]
    k=1
    while k+1<n:
        c=ch(ids[k]);reach=90+150*h(seed,c,4,814)+(110 if level[k]>169 else 0)
        if h(seed,c,3,814)>.8:k+=1;continue
        e=k
        while e+1<n and along[e+1]-along[k]<=reach:e+=1
        if e==k:k+=1;continue
        drop=level[k]-level[e]
        if drop>118:
            while e>k+1 and level[k]-level[e]>118:e-=1
            drop=level[k]-level[e]
        if drop<16 or (level[k]-level[k+1])/max(1,lens[k])<.10:k+=1;continue
        great[k]=drop;level[k+1:e]=[level[e]]*(e-k-1);k=e
    def width(k):return min(clamp(great[k]*.15*(.55+.8*h(seed,ch(ids[k]),5,814)),1.6,8.5),345/great[k])
    for k in range(1,n-1):
        if great[k]==0:continue
        falls+=1;old_work+=n;w=width(k)
        for q in range(k,-1,-1):
            d=along[q]-along[k];new_work+=1
            if d<=-170:break
            t=clamp((d-(-170))/145,0,1);wide[q]=max(wide[q],w*(t*t*(3-2*t)))
    downstream=0.
    for q in range(n):
        new_work+=1
        if q>0 and great[q-1]>0:downstream=max(downstream,width(q-1)*.92)
        wide[q]=max(wide[q],downstream)
    for actual,want in zip([level,great,wide,along],expected):assert list(map(bits,actual))==list(map(bits,want)),count
    count+=1;points+=n
print(f'PASS {count} profiles, {points} resting points, {falls} accepted falls; exact {points*4} output words. Original width visits {old_work}, candidate upstream checks plus suffix scan {new_work} (model, not runtime).')
