//! From ItzAngel90's native port of the game.
//! Pure preparation and surface-net position/normal stages from hp.Mesher.
//! Layouts and evaluation order are deliberately identical to Java.
pub(super) const H:usize=512;
pub(super) const RS:usize=64;
pub(super) const W:usize=34;
pub(super) const C:usize=33;
pub(super) const REGION:usize=RS*RS*H;
pub(super) const WINDOW:usize=W*W*H;
pub(super) const LIGHT:usize=32*32*H;
const RZ:usize=RS*H;
const SMOOTH:u8=1;
const P:usize=16;

pub(super) fn density_window(r:&[u16],rd:&[i8],kind:&[u8],full:&[u8],ymax:usize,ed:&mut [f32]) {
    for z in 0..W {for x in 0..W {
        let src=H*(P-1+x+RS*(P-1+z));let dst=H*(x+W*z);
        for y in 0..=ymax+1 {
            let t=r[src+y] as usize;let q=rd[src+y];
            ed[dst+y]=f32::from(if kind[t]==SMOOTH{q.max(1)}else if full[t]!=0{2}else{q.min(-1)});
        }
    }}
}
/// The chunk's own light as the graphics card reads it, up to height lid. Above it is OPEN.
pub(super) const OPEN:u16=0xf00f;
pub(super) fn packed_light(r:&[u16],opaque:&[u8],sky:&[u8],warm:&[u8],cool:&[u8],top:&[i32],lid:usize,out:&mut [u16]) {
    for z in 0..32 {for x in 0..32 {
        let col=P+x+RS*(P+z);let src=H*col;let dst=lid*(x+32*z);
        let end=((top[col]+17).clamp(-1,511)+1).min(lid as i32);
        for y in 0..end as usize {let i=src+y;out[dst+y]=if opaque[r[i] as usize]!=0{0}else{u16::from(sky[i])<<12|u16::from(warm[i])<<8|u16::from(cool[i])<<4|15};}
        for y in end as usize..lid {let i=src+y;out[dst+y]=OPEN|u16::from(warm[i])<<8|u16::from(cool[i])<<4;}
    }}
}
fn dn(r:&[u16],rd:&[i8],kind:&[u8],i:usize)->f64 {
    let d=rd[i]; f64::from(if kind[r[i] as usize]==SMOOTH{d.max(1)}else{d.clamp(-127,-1)})
}
fn dtri(r:&[u16],rd:&[i8],kind:&[u8],x:f64,y:f64,z:f64)->f64 {
    let ix=x.floor() as usize;let iy=(y.floor() as i32).clamp(0,510) as usize;let iz=z.floor() as usize;
    let i=iy+H*(ix+RS*iz);let fx=x-ix as f64;let fy=(y-iy as f64).clamp(0.,1.);let fz=z-iz as f64;
    let d=|j|dn(r,rd,kind,j);
    let a=d(i)*(1.-fy)+d(i+1)*fy;let b=d(i+H)*(1.-fy)+d(i+H+1)*fy;
    let c=d(i+RZ)*(1.-fy)+d(i+RZ+1)*fy;let e=d(i+RZ+H)*(1.-fy)+d(i+RZ+H+1)*fy;
    (a*(1.-fx)+b*fx)*(1.-fz)+(c*(1.-fx)+e*fx)*fz
}
// Compact records preserve cz/cx/y iteration order. A full scratch buffer is
// reported as overflow, never as a truncated successful mesh. Java then uses
// the original complete loop. No allocation or retained pointers cross FFI.
// Every record has VI cell index and [px,py,pz,nx,ny,nz].
pub(super) fn surface_vertices(r:&[u16],rd:&[i8],kind:&[u8],ed:&[f32],ymax:usize,ids:&mut [i32],out:&mut [f64])->Option<usize> {
    const EA:[usize;12]=[0,2,4,6,0,1,4,5,0,1,2,3];
    const EB:[usize;12]=[1,3,5,7,2,3,6,7,4,5,6,7];
    const OFF:[usize;8]=[0,H,W*H,W*H+H,1,H+1,W*H+1,W*H+H+1];
    const RO:[usize;8]=[0,H,RZ,RZ+H,1,H+1,RZ+1,RZ+H+1];
    let mut count=0;
    for cz in 0..C {for cx in 0..C {
        let a=H*(cx+W*cz);let rb=H*(P-1+cx+RS*(P-1+cz));
        let mask=|i:usize| u8::from(ed[i]>0.)|u8::from(ed[i+H]>0.)<<1|u8::from(ed[i+W*H]>0.)<<2|u8::from(ed[i+W*H+H]>0.)<<3;
        let mut m0=mask(a);
        for y in 0..ymax {
            let m1=mask(a+y+1);let m=m0|(m1<<4);m0=m1;if m==0||m==255{continue;}
            let mut vc=[0.;8];let mut hard=false;let mut cube=false;let mut ns=0;
            for k in 0..8 {let q=ed[a+y+OFF[k]];vc[k]=q;hard|=q== -128.;if q>0.{if kind[r[rb+y+RO[k]] as usize]==SMOOTH{ns+=1;}else{cube=true;}}}
            if ns==0{continue;}
            if count>=ids.len()||count>=out.len()/6{return None;}
            let(mut px,mut py,mut pz)=(0.,0.,0.);let mut n=0;
            for e in 0..12 {let i=EA[e];let j=EB[e];let p=vc[i];let q=vc[j];if (p>0.)==(q>0.){continue;}
                // Java computes the division in float, then widens to double.
                let t=f64::from(p/(p-q));
                px+=(i&1) as f64+if e<4{t}else{0.};pz+=((i>>1)&1) as f64+if e>3&&e<8{t}else{0.};py+=(i>>2) as f64+if e>7{t}else{0.};n+=1;
            }
            px/=f64::from(n);py/=f64::from(n);pz/=f64::from(n);
            if hard{px=px*0.25+0.375;py=py*0.25+0.375;pz=pz*0.25+0.375;}
            if cube{px=0.5;py=0.5;pz=0.5;}
            let gx=(P-1+cx) as f64+px;let gy=y as f64+py;let gz=(P-1+cz) as f64+pz;let h=0.85;
            let d=|x,y,z|dtri(r,rd,kind,x,y,z);
            let mut nx=d(gx-h,gy,gz)-d(gx+h,gy,gz);let mut ny=d(gx,gy-h,gz)-d(gx,gy+h,gz);let mut nz=d(gx,gy,gz-h)-d(gx,gy,gz+h);
            let l=(nx*nx+ny*ny+nz*nz).sqrt();if l<1e-3{nx=0.;ny=1.;nz=0.;}else{nx/=l;ny/=l;nz/=l;}
            ids[count]=(y+H*(cx+C*cz)) as i32;out[count*6..count*6+6].copy_from_slice(&[px,py,pz,nx,ny,nz]);count+=1;
        }
    }}
    Some(count)
}
