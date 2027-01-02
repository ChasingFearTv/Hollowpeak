"""Independent packed-water model, compared to extracted original Java digests."""
import math,struct
from pathlib import Path
mask=(1<<64)-1
q=lambda v: math.floor(v+0.5)&65535
u=lambda v: int(max(0,min(1,v))*255+0.5)
f=lambda v: struct.unpack('<I',struct.pack('<f',v))[0]
d=lambda v: struct.unpack('<Q',struct.pack('<d',v))[0]
lines=[]; count=0
for case in range(12):
    hash_=0xcbf29ce484222325
    for col in range(1024):
        if (col+case)%5==0:continue
        x,z=col%32,col//32
        hs=[(511 if case==3 else 1+(col+case*17)%490)+((k+case)%4)/8 for k in range(4)]
        nx=(hs[0]+hs[3]-hs[1]-hs[2])/2;nz=(hs[2]+hs[3]-hs[0]-hs[1])/2
        den=abs(nx)+1+abs(nz);normal=q(nx/den*32767)|(q(nz/den*32767)<<16)
        words=[];coords=[]
        for k,h in enumerate(hs):
            cx=x+(k in (1,2));cz=z+(k<2)
            samples=[]
            for j in range(8):
                y=math.floor(h+1.1-.5)+((j>>1)&1)
                if not 0<=y<512:continue
                i=y+512*(cx+15+(j&1)+64*(cz+15+(j>>2)))
                if i%7:samples.append([i%16,(i//2+5)%16,(i//3+10)%16])
            light=[sum(s[c] for s in samples)*(1/(len(samples)*15)) if samples else 0. for c in range(3)]
            words.extend([q((cx+4)*1024)|(q(h*120)<<16),q((cz+4)*1024)|(7<<16),0xffffff|(u(((col+k)%9)/8)<<24),0,u(light[0])|(u(light[1])<<8)|(u(light[2])<<16)|0xff000000,normal,q((1+(k-2)/8*.2)*16384)|(q((1+(col%7/16-.25)*.2)*16384)<<16)])
            coords.extend(map(f,[cx,h,cz,nx,1,nz]))
        for v in words+coords+list(map(d,light)):hash_=((hash_^v)*0x100000001b3)&mask
        count+=1
    lines.append(f'{case} {hash_:016x}')
assert '\n'.join(lines)+'\n'==Path(__file__).with_name('water_emit_fixtures.txt').read_text()
print(f'PASS: {count} wet quads, {count*4} vertices, {count*55} packed/coordinate/light words matched Java')
