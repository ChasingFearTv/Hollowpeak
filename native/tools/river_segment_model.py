"""Independent Python arithmetic model of the native segment stage; exact Java f32 words."""
from pathlib import Path
import struct,math
f32=lambda x:struct.unpack('>f',struct.pack('>f',x))[0]
word=lambda x:struct.unpack('>I',struct.pack('>f',x))[0]
double=lambda s:struct.unpack('>d',int(s,16).to_bytes(8,'big'))[0]
def clamp(x,a,b):return min(b,max(a,x))
def ss(a,b,x):
    t=clamp((x-a)/(b-a),0,1);return t*t*(3-2*t)
def emit(edges):
    result=[];gone=0.;cliff=None
    for edge,e in enumerate(edges):
        ax,az,bx,bz,u0,u1,la,drop,L,l,wide0,wide1,jitter,falls,great=e;falls=int(falls)
        if l<1e-6:continue
        w=max(wide0+(wide1-wide0)*clamp((u0+u1)/2,0,1),1+6.8*ss(0,1700,gone)+jitter)*(.82 if falls else 1)
        cuts=[u0]+[c for q in range(falls) if u0<(c:=clamp(5/L,.12,.5) if great else (q+.10)/falls)<=u1]+[u1]
        for piece,(c0,c1) in enumerate(zip(cuts,cuts[1:])):
            f0=(c0-u0)/(u1-u0);f1=(c1-u0)/(u1-u0)
            if falls:
                mid=(c0+c1)/2;step=int(mid>clamp(5/L,.12,.5)) if great else math.floor(mid*falls+.90)
                l0=l1=f32(la-drop*step/falls);up=f32(la-drop*(step-1)/falls) if piece else 0.;slope=f32(.02)
            else:l0=f32(la-drop*clamp(c0,0,1));l1=f32(la-drop*clamp(c1,0,1));up=0.;slope=f32(drop/L)
            depth=f32(.55+.36*w);side=f32(.52);ci=-1
            if up>0 and f32(up-l0)>13:cliff=(len(result),up,gone)
            if cliff:
                idx,cu,at=cliff
                if gone-at<260 and f32(cu-l0)>2:
                    ci=idx;side=f32(.52+.75*ss(12,45,f32(cu-l0))*(1-ss(120,260,gone-at)))
                    if idx==len(result):depth=f32(depth+1.5)
                else:cliff=None
            fields=[ax+(bx-ax)*f0,az+(bz-az)*f0,ax+(bx-ax)*f1,az+(bz-az)*f1,l0,l1,w,slope,up,depth,gone,(bx-ax)/l,(bz-az)/l,side]
            result.append([word(v) for v in fields]+[edge,ci&0xffffffff])
        gone+=l
    return result
cases=total=falls=cliffs=0
for line in Path(__file__).with_name('river_segment_fixtures.txt').read_text().splitlines():
    w=line.split();n,count=map(int,w[:2]);data=list(map(double,w[2:2+n*15]));edges=[data[i:i+15] for i in range(0,len(data),15)];expected=list(map(lambda s:int(s,16),w[2+n*15:]));actual=emit(edges)
    flat=[v for row in actual for v in row]
    assert len(actual)==count
    assert flat==expected,(cases,next((i for i,(a,b) in enumerate(zip(flat,expected)) if a!=b),None))
    cases+=1;total+=count;falls+=sum(r[8]!=0 for r in actual);cliffs+=sum(r[15]!=0xffffffff for r in actual)
print(f'PASS {cases} profiles, {total} segments, {total*16} exact words, {falls} fall starts, {cliffs} cliff links')
