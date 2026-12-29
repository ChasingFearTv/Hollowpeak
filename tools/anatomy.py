"""Build the adult bodies. Usage: python tools/anatomy.py <output-directory>
MakeHuman MPFB core mesh and six macro targets, CC0, in sources/anatomy.
Retain Hollowpeak's neck, feet and wrist interfaces so old equipment still fits.
"""
from pathlib import Path
import numpy as np,struct,zlib,sys
from body import smooth,turn,between,unit,raster,outside,SH,EL,WR,HI,KN,AN,H,BAND
source=Path(__file__).resolve().parents[1]/'sources'/'anatomy'
def adult(sex):
 v=[];groups={}
 for line in (source/'base.obj').read_text().splitlines():
  if line.startswith("v "):v.append([float(s) for s in line.split()[1:4]])
  if line.startswith('g '):g=line.split()[1];groups[g]=[]
  if line.startswith('f '):
   ids=[int(s.split('/')[0])-1 for s in line.split()[1:]]
   for j in range(2,len(ids)):groups[g].append([ids[0],ids[j-1],ids[j]])
 v=np.array(v)
 for a in ('african','asian','caucasian'):
  q=np.loadtxt(source/f'{a}-{sex}-young.target.gz')
  v[q[:,0].astype(int)]+=q[:,1:]/3
 f=np.array(groups['body'])
 v[:,1]-=v[f,1].min();v/=v[f,1].max()
 joints={n[6:]:v[np.unique(i)].mean(0) for n,i in groups.items() if n.startswith('joint-')}
 return v,f,joints

def segment(p,a,b,A,B,k):
 u=unit(b-a); v=p-a
 t=v@u
 radial=v-t[:,None]*u
 ax,angle=between(b-a,B-A)
 return A+turn(ax,np.full(len(v),angle),radial*k)+np.outer(t/np.linalg.norm(b-a),B-A)
def fit(v,j,man):
 side=np.sign(v[:,0]);v[:,0]=abs(v[:,0])
 x,y,z=v.T
 sh,el,wr,hip,knee,ankle=[j['l-'+n] for n in ('shoulder','elbow','hand','upper-leg','knee','ankle')]
 k=1.54 if man else 1.58
 def mix(a,b,t): return a+(b-a)*t[:,None]
 levels=[0,ankle[1],knee[1],hip[1],hip[1]+.049,.653,.740,sh[1],j['neck'][1],1]
 torso=np.column_stack((x*np.interp(y,levels,[k,k,k,k,1.52,1.50,1.52,1.59,1.45,1.45]),
     np.interp(y,levels,[0,.085,.4815,.90,.985,1.13,1.285,1.385,1.47,1.76]),
     (z-np.interp(y,[hip[1],.65,.745,sh[1],j['neck'][1]],[hip[2],.008 if man else .021,.014 if man else .022,sh[2],j['neck'][2]]))*1.51))
 leg=mix(segment(v,knee,ankle,KN,AN,1.61),segment(v,hip,knee,HI,KN,1.49),smooth(knee[1]-.04,knee[1]+.04,y))
 base=mix(leg,torso,smooth(hip[1]-.095,hip[1]+.035,y))
 arm=mix(segment(v,el,wr,EL,WR,1.60),segment(v,sh,el,SH,EL,1.59),smooth(-.043,.041,(v-el)@unit(sh-wr)))
 # Keep the inner shoulder connected while rotating the arm into the game's A-pose.
 t=(v-sh)@unit(el-sh)
 weight=smooth(.097,.135,x)*smooth(-.058,.045,t)*smooth(.49,.53,y)
 weight=np.maximum(weight,smooth(.119,.147,x)*smooth(.49,.54,y)*smooth(.77,.714,y))
 out=mix(base,arm,weight);out[:,0]*=side
 return out
def build(name):
 v,f,j=adult('male' if name=='man' else 'female')
 v=fit(v,j,name=='man')
 fn=np.cross(v[f[:,1]]-v[f[:,0]],v[f[:,2]]-v[f[:,0]])
 n=np.stack([sum(np.bincount(f[:,c],fn[:,k],len(v)) for c in range(3)) for k in range(3)],1)
 n/=np.linalg.norm(n,axis=1)[:,None]+1e-12
 data=(source/(name+'.bin')).read_bytes()
 _,nx,ny,nz,h,band,x0,y0,z0=struct.unpack('>4s3i5f',data[:36])
 shape=(nx,ny,nz)
 old=np.frombuffer(zlib.decompress(data[36:]),np.int8).reshape(shape).astype(np.float32)*BAND/127
 d,s=raster(v,n,f,np.array([x0,y0,z0]),H,shape,BAND)
 ext=outside(d>BAND*.8)
 sd=np.minimum(d,BAND)*np.where(d>BAND*.8,np.where(ext==1,1,-1),s).astype(np.float32)
 X=np.arange(nx,dtype='f')[:,None,None]*H;Y=y0+np.arange(ny,dtype='f')[None,:,None]*H
 # Smooth pinched areas in the posed shoulders. Keep joint ridges and the calf taper.
 for i in range(3):
  for k in range(3):sd+=(np.roll(sd,1,k)+np.roll(sd,-1,k)-2*sd)*.22
 wt=smooth(.11,.195,Y)*smooth(1.46,1.396,Y)*smooth(.434,.365,X)
 # Preserve the original game coverage under the permanent base clothes.
 wt*=1-smooth(.13,.045,X)*smooth(.71,.835,Y)*smooth(1.025,.925,Y)
 sd=old+(sd-old)*wt
 # Replace the old neck socket (a flared rim below the skull) by one
 # continuous elliptical section from the trapezius to the nape.
 y=Y; x=X; z=z0+np.arange(nz,dtype='f')[None,None,:]*H
 broad=smooth(1.465,1.360,y)**1.65
 rx=(.055 if name=='man' else .050) + .128*broad
 back=(.079 if name=='man' else .088)+.012*broad
 front=(.013 if name=='man' else .010)+.061*broad
 rz=(front+back)*.5
 neck=np.sqrt((x*rz/rx)**2+(z+back-rz)**2)-rz
 blend=smooth(1.355,1.431,y)*smooth(.172,.104,x)
 # Fill the spinal groove early enough to avoid creating a new fold lower down.
 blend=np.maximum(blend,smooth(1.337,1.395,y)*smooth(.073,.023,x)*smooth(-.023,-.052,z))
 sd+=blend*(np.clip(neck,-BAND,BAND)-sd)
 # Keep the collarbone continuous across the seam where the retargeted
 # upper arm meets the neck. Round the deltoid down into the outer arm.
 outer=smooth(.102,.196,x)
 radius=(.061 if name=='man' else .055)+.018*(1-outer)
 center=-.017+outer*(.017 if name=='man' else .011)
 crest=1.416-.165*(x-.09)-np.maximum(x-.166,0)**2*8
 cap=np.sqrt((z-center)**2+np.maximum(y-crest+radius,0)**2)-radius
 weight=smooth(.081,.126,x)*smooth(.236,.202,x)*smooth(1.341,1.390,y)
 sd+=weight*(np.clip(cap,-BAND,BAND)-sd)


 q=np.clip(np.rint(sd/BAND*127),-127,127).astype(np.int8)
 print(name,[(y,round(np.where((q[:,int((y-y0)/H)]<0).any(1))[0][-1]*H,3)) for y in (.21,.34,.48,.62,.77,.88,1,1.2,1.37)])
 Path(sys.argv[1],name+'.bin').write_bytes(data[:36]+zlib.compress(q.tobytes(),9))
if __name__=='__main__':
 for name in ('woman','man'):build(name)

