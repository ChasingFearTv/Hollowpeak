"""Independent executable model of CP34 batched water preparation.
Compare raw double-word hashes with extracted original Java fixture outputs.
Not a substitute for Rust or live bridge qualification.
"""
from pathlib import Path
from array import array
from math import ceil
from struct import pack, unpack
H=512; RS=64; COLS=4096
MASK=(1<<64)-1

def fixture(case,cubic):
    blocks=array('H',[0])*(COLS*H); density=array('b',[-128])*(COLS*H)
    top=[]; fields=[[] for _ in range(4)]
    for c in range(COLS):
        x,z=c%64,c//64; y=511 if case==15 else 40+(x+z+case)%5; b=c*H
        wet=False if case==0 else True if case in (12,14,15) else c==16+16*RS if case==13 else (x*3+z*5+case)%7<3
        for field,v in zip(fields,[y+.25+case%3*.125 if wet else 0,(x%9-4)/8,(z%7-3)/8,(x+z)%11/16]):field.append(v)
        if wet:blocks[b+y]=0 if case==14 else 30|256 if c%13==0 else 30
        elif c%3==0:blocks[b+y]=3;density[b+y]=70
        else:blocks[b+y-1]=3;density[b+y-1]=90;density[b+y]=-20
        if c%17==0:blocks[b+12]=31
        if c%19==0:blocks[b+20]=30
        top.append(min(y+1,H-1))
    lv=fields[0]; open_y=[ceil(v)-1 if v>0 else H for v in lv]
    wet=[v>0 and blocks[c*H+open_y[c]]&255==30 for c,v in enumerate(lv)]
    fluid=[0]*H
    for z in range(13,51):
        for x in range(13,51):
            c=x+z*64;b=c*H
            for y in range(min(top[c],H-2)+1):
                q=blocks[b+y]
                if (q==31 or q==30 and y<open_y[c]) and blocks[b+y+1]!=q:fluid[y]|=1 if q==30 else 2
    def dn(i):return max(1,density[i]) if blocks[i]==3 else max(-127,min(-1,density[i]))
    def ground(b,y):
        d1,d0=dn(b+y-1),dn(b+y)
        return y if d1<=0 or d0>0 else y-.5+d1/(d1-d0)
    def corner(cx,cz,ref):
        for r in range(1,5):
            w=0.;a=[0.]*4
            for z in range(cz-r,cz+r):
                for x in range(cx-r,cx+r):
                    c=x+z*64
                    if lv[c]<=0 or abs(lv[c]-ref)>.95:continue
                    dx=x+.5-cx;dz=z+.5-cz;q=1/(.3+dx*dx+dz*dz);w+=q
                    for i,f in enumerate(fields):a[i]+=f[c]*q
            if w>0:return [v/w for v in a]
        return [ref,0,0,0]
    out=[]
    for z in range(16,48):
        for x in range(16,48):
            c=x+z*64;b=c*H;ref=lv[c] if wet[c] else 0
            if not wet[c] and not cubic:
                best=99
                for dz in range(-3,4):
                    for dx in range(-3,4):
                        d=dx*dx+dz*dz;n=c+dx+dz*64
                        if d>=best or not wet[n]:continue
                        y=open_y[n]
                        if blocks[b+y]!=3 and (blocks[b+y-1]!=3 or ground(b,y)<lv[n]-.15):continue
                        best=d;ref=lv[n]
            if ref:
                for k in range(4):out.extend(corner(x+int(k in (1,2)),z+int(k<2),ref))
            else:out.extend([0.]*16)
    h=0xcbf29ce484222325
    for v in [unpack('<Q',pack('<d',x))[0] for x in out]+fluid:h=((h^v)*0x100000001b3)&MASK
    return h

if __name__=='__main__':
    lines=Path(__file__).with_name('water_surface_fixtures.txt').read_text().splitlines()
    for line in lines:
        case,cubic,expected=line.split();actual=fixture(int(case),bool(int(cubic)))
        assert actual==int(expected,16),(line,hex(actual))
    print(f'PASS independent water preparation model: {len(lines)} fixtures, {len(lines)*16384} corner words and {len(lines)*512} fluid mask bytes')
