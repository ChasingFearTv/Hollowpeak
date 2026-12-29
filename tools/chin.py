"""Fair the jaw on both levels of the bound heads, keeping animation data intact.
Run after face.py, with the original bodies directory as the first argument."""
import numpy as np, sys, struct, zlib
from pathlib import Path
def ramp(a,b,x):
 t=np.clip((x-a)/(b-a),0,1)
 return t*t*(3-2*t)
def fair(v,f,man):
 p=v[:,:3].astype(float)
 x,y,z=p.T
 # Preserve the lip seam and neck socket. Lift the jutting tip and round the underside.
 w=ramp(1.517,1.485,y)*ramp(.006,.043,z)*ramp(.065,.031,abs(x))
 y+=w*(.006*ramp(.042,.069,z)-.003*ramp(.052,.035,z))
 z-=.006*w
 a,b,c=f.T
 i=np.r_[a,b,c,b,c,a];j=np.r_[b,c,a,a,b,c]
 n=np.maximum(1,np.bincount(i,minlength=len(p)))
 w=ramp(1.514,1.493,y)*ramp(1.455,1.480,y)*ramp(-.010,.020,z)*ramp(.067,.043,abs(x))
 for _ in range(26):
  for k in range(3):
   q=p[:,k];q+=.52*w*(np.bincount(i,q[j],minlength=len(p))/n-q)
 N=np.cross(p[b]-p[a],p[c]-p[a])
 m=np.stack([np.bincount(i[:len(f)*3],np.tile(col,3),minlength=len(p)) for col in N.T],1)
 m/=np.maximum(np.linalg.norm(m,axis=1,keepdims=True),1e-15)
 d=v[:,3:6];m[np.sum(m*d,1)<0]*=-1
 d+=w[:,None]*(m-d);d/=np.maximum(np.linalg.norm(d,axis=1,keepdims=True),1e-8)
 # Both head LODs meet the same elliptical socket used by anatomy.py.
 # Draw the lower edge just inside it, then slide onto it tangentially.
 rx=.055 if man else .050
 back,front=(.079,.013) if man else (.088,.010)
 rz=(back+front)/2;zc=rz-back
 w=ramp(1.502,1.483,y)*ramp(.035,.012,z)
 r=np.maximum(.2,np.hypot(x/rx,(z-zc)/rz))
 scale=(1-.14*ramp(1.477,1.463,y)+.014*ramp(1.474,1.483,y))/r
 x+=w*x*(scale-1);z+=w*(z-zc)*(scale-1)
 N=np.column_stack((x/rx**2,np.zeros_like(y),(z-zc)/rz**2))
 N/=np.maximum(np.linalg.norm(N,axis=1,keepdims=True),1e-8)
 d+=w[:,None]*(N-d);d/=np.maximum(np.linalg.norm(d,axis=1,keepdims=True),1e-8)
 v[:,:3]=p
for fn in ['woman_head.mesh','man_head.mesh']:
 data=bytearray(zlib.decompress((Path(sys.argv[1])/fn).read_bytes()[4:]))
 i=0
 while i<len(data):
  count,=struct.unpack_from('>i',data,i);i+=4
  for _ in range(count):
   kind,n,t=struct.unpack_from('>3i',data,i);i+=12
   v=np.frombuffer(data,'>f4',n*14,i).reshape(n,14);i+=n*56
   f=np.frombuffer(data,'>i4',t*3,i).reshape(t,3);i+=t*12
   if kind==0:fair(v,f,fn.startswith("man"))
 assert i==len(data)
 (Path('res/bodies')/fn).write_bytes(struct.pack('>i',i)+zlib.compress(data,9))
