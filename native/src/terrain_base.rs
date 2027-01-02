//! Canonical Gen.land / Planet.coast arithmetic. River and feature stages remain separate.
//! Native climate is opt-in until independent Windows comparisons qualify it.
use super::noise::Noise;
const SEA: f64 = 114.0;
const BIO: [[f64; 8]; 26] = [
    [0.05, -0.12, -0.12, 122.0, 156.0, 78.0, 0.09, 0.6],
    [0.0, 0.42, -0.3, 92.0, 138.0, 74.0, 0.8, 0.6],
    [-0.22, 0.06, 0.5, 198.0, 150.0, 78.0, 0.62, 0.6],
    [0.2, 0.36, 0.46, 132.0, 170.0, 106.0, 0.42, 0.6],
    [0.86, -0.52, -0.2, 206.0, 180.0, 96.0, 0.05, 0.25],
    [0.46, -0.1, -0.32, 194.0, 170.0, 96.0, 0.1, 0.3],
    [0.62, 0.56, 0.0, 78.0, 140.0, 68.0, 0.95, 0.1],
    [-0.82, -0.2, 0.0, 150.0, 176.0, 136.0, 0.06, 0.1],
    [-0.5, 0.36, -0.16, 84.0, 144.0, 92.0, 0.7, 0.25],
    [0.26, 0.68, -0.52, 116.0, 128.0, 74.0, 0.24, 0.6],
    [-0.4, -0.26, 0.12, 134.0, 136.0, 88.0, 0.05, 0.4],
    [-0.14, 0.66, 0.12, 84.0, 126.0, 70.0, 0.62, 0.5],
    [0.62, -0.44, 0.56, 176.0, 140.0, 92.0, 0.04, 0.5],
    [0.08, 0.62, 0.86, 92.0, 150.0, 122.0, 0.1, 0.7],
    [0.18, -0.32, 0.52, 138.0, 166.0, 84.0, 0.06, 0.6],
    [0.1, -0.04, 0.24, 133.0, 134.0, 93.0, 0.025, 0.75],
    [-0.31, 0.22, -0.54, 70.0, 65.0, 89.0, 0.17, 0.48],
    [0.35, 0.12, 0.1, 186.0, 208.0, 115.0, 0.16, 0.6],
    [-0.22, -0.09, -0.09, 99.0, 153.0, 85.0, 0.12, 0.65],
    [-0.38, 0.54, 0.49, 78.0, 170.0, 162.0, 0.06, 0.6],
    [0.53, -0.34, 0.08, 146.0, 83.0, 61.0, 0.04, 0.45],
    [0.03, 0.28, -0.76, 100.0, 129.0, 179.0, 0.23, 0.5],
    [0.43, 0.55, -0.35, 97.0, 80.0, 99.0, 0.57, 0.55],
    [0.46, -0.05, 0.58, 199.0, 182.0, 142.0, 0.04, 0.6],
    [-0.68, 0.18, 0.39, 167.0, 195.0, 204.0, 0.09, 0.4],
    [0.72, 0.07, -0.2, 199.0, 151.0, 77.0, 0.07, 0.4],
];
const SHAPE: [[f64; 5]; 26] = [
    [2.0, 5.0, 1.6, 0.35, 0.06],
    [5.0, 8.0, 3.0, 0.5, 0.1],
    [9.0, 10.0, 3.6, 0.55, 0.25],
    [4.0, 7.0, 2.4, 0.4, 0.1],
    [4.0, 4.0, 0.6, 0.2, 0.0],
    [4.0, 4.5, 1.1, 0.3, 0.04],
    [8.0, 12.0, 5.0, 0.7, 0.25],
    [5.0, 5.0, 1.4, 0.4, 0.05],
    [14.0, 14.0, 4.4, 0.6, 0.5],
    [-6.3, 0.9, 0.9, 0.55, 0.0],
    [27.0, 12.0, 3.6, 0.6, 0.9],
    [10.0, 9.0, 3.4, 0.6, 0.12],
    [9.0, 4.0, 1.8, 0.5, 0.0],
    [1.0, 5.0, 2.2, 0.45, 0.1],
    [4.0, 7.0, 1.0, 0.25, 0.0],
    [5.0, 4.0, 1.0, 0.28, 0.15],
    [10.0, 8.0, 3.0, 0.5, 0.52],
    [3.0, 5.0, 1.0, 0.22, 0.08],
    [7.0, 7.0, 2.0, 0.35, 0.32],
    [1.0, 5.0, 1.0, 0.38, 0.0],
    [16.0, 12.0, 5.0, 0.66, 0.64],
    [4.0, 6.0, 2.0, 0.4, 0.04],
    [9.0, 7.0, 2.0, 0.55, 0.17],
    [13.0, 8.0, 2.0, 0.45, 0.37],
    [19.0, 9.0, 2.0, 0.5, 0.7],
    [6.0, 4.0, 1.0, 0.28, 0.08],
];
const ID: [usize; 26] = [0,1,2,3,4,5,6,7,8,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30];
const STYLE: [[f64; 10]; 5] = [
    [0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0, 1.0],
    [0.09, 0.34, -0.1, 0.5, 0.08, 0.85, 0.06, 0.92, 1.05, 0.7],
    [-0.5, 0.42, 0.06, 0.75, -0.08, 0.75, -0.13, 1.1, 1.35, 1.05],
    [0.12, 0.62, 0.3, 0.62, 0.42, 0.7, -0.05, 1.18, 1.2, 1.0],
    [0.02, 0.42, 0.4, 0.48, 0.0, 0.95, 0.09, 0.62, 0.95, 1.2],
];
fn ss(a:f64,b:f64,x:f64)->f64 { let t=((x-a)/(b-a)).clamp(0.,1.); t*t*(3.-2.*t) }
fn lerp(a:f64,b:f64,t:f64)->f64 {a+(b-a)*t}
fn crest(n:f64,r:f64)->f64 {1.-(n*n+r).sqrt()+r.sqrt()*0.5}
use super::world_hash::hash;
#[derive(Clone,Copy,Default)]
struct Mass {x:f64,z:f64,r:f64,c:f64,s:f64,w:f64}
#[derive(Clone,Copy,Default)]
struct Isle {x:f64,z:f64,r:f64}
// A single 3x3 neighborhood per kind bounds cache memory even on long journeys.
// Recompute only when the query crosses a continent/island grid boundary.
pub(super) struct BaseLand {
    n:Noise, seed:i32, mass_key:Option<(i32,i32)>, isle_key:Option<(i32,i32)>,
    masses:[Mass;9], isles:[Isle;9],
    /// Blended tree cover of the last column, before local variation.
    /// Ecology applies its own variation to it.
    pub(super) trees:f64,
}
impl BaseLand {
    pub(super) fn new(seed:i32)->Self {Self{n:Noise::new(seed),seed,mass_key:None,isle_key:None,masses:[Mass::default();9],isles:[Isle::default();9],trees:0.}}
    fn inland(&mut self,x:f64,z:f64)->f64 {
        let ci=(x/15000.+0.5).floor() as i32; let cj=(z/15000.+0.5).floor() as i32;
        if self.mass_key!=Some((ci,cj)) {
            for (k,m) in self.masses.iter_mut().enumerate() {
                let i=ci-1+(k/3) as i32; let j=cj-1+(k%3) as i32; let home=i==0&&j==0;
                let h=|a|hash(self.seed,i,j,a); let g=if home{0.08}else{0.27};
                let a=h(605)*3.1416;
                *m=Mass{x:(f64::from(i)+g*(2.*h(601)-1.))*15000.,z:(f64::from(j)+g*(2.*h(602)-1.))*15000.,
                    r:if home{5600.+900.*h(603)}else if h(604)<0.12{900.}else{3700.+2900.*h(603)},c:a.cos(),s:a.sin(),w:1.+0.30*h(606)};
            }
            self.mass_key=Some((ci,cj));
        }
        let mut best=-1.0_f64;
        for m in self.masses {let dx=x-m.x; let dz=z-m.z;let u=(dx*m.c+dz*m.s)/m.w;let v=(dz*m.c-dx*m.s)*m.w.sqrt();best=best.max((1.-(u*u+v*v).sqrt()/m.r).max(-1.));}
        best
    }
    fn isle(&mut self,x:f64,z:f64,rough:f64)->f64 {
        let ci=(x/2600.).floor() as i32;let cj=(z/2600.).floor() as i32;
        if self.isle_key!=Some((ci,cj)) {
            for (k,m) in self.isles.iter_mut().enumerate(){
                let i=ci-1+(k/3) as i32;let j=cj-1+(k%3) as i32;let h=|a|hash(self.seed,i,j,a);
                let g=0.16+0.62*ss(-0.05,0.35,self.n.n2(f64::from(i)*0.31+8.3,f64::from(j)*0.31-2.7));
                let q=h(614); *m=Isle{x:(f64::from(i)+0.18+0.64*h(612))*2600.,z:(f64::from(j)+0.18+0.64*h(613))*2600.,r:if h(611)>g{0.}else{150.+800.*(q*q)}};
            }
            self.isle_key=Some((ci,cj));
        }
        let mut best=-1.0_f64;
        for m in self.isles {if m.r>0.{best=best.max(1.-(x-m.x).hypot(z-m.z)/(m.r*(1.+rough)));}}
        best
    }
    fn coast(&mut self,x:f64,z:f64,wx:f64,wz:f64)->f64 {
        let warped_x=x+700.*self.n.n2(x*0.00021,z*0.00021+61.);
        let warped_z=z+700.*self.n.n2(x*0.00021+47.,z*0.00021);
        let k=self.inland(warped_x,warped_z);
        let fine=self.n.n2(wx*0.0027+50.,wz*0.0027);let mid=self.n.n2(wx*0.00058,wz*0.00058);
        let mut c=1.75*k+0.06+mid*(if k>0.{0.62-0.25*k.min(1.)}else{0.40})+fine*0.24+0.7*(-(x*x+z*z)/1400000.).exp();
        if c<0.5 {let i=self.isle(x,z,0.45*mid+0.30*fine);if i> -0.4 {let e=i*0.85+0.05+fine*0.10;let h=(0.5+0.5*(e-c)/0.2).clamp(0.,1.);c=lerp(c,e,h)+0.2*h*(1.-h);}}
        c
    }
    // [height,mountain,temp,humidity,variety,biome,dry,land,river,r,g,b,tree,surfaceBiome]
    pub(super) fn land(&mut self,x:f64,z:f64,style:usize,frontier:bool)->[f64;14] {
        let wx=x+38.*self.n.n2(x*0.0041+3.1,z*0.0041);let wz=z+38.*self.n.n2(x*0.0041,z*0.0041+9.7);
        let c=self.coast(x,z,wx,wz);let n=&self.n;
        let [t0,t1,h0,h1,v0,v1,ranges,ltall,lswell,trees]=STYLE[style];
        let land=ss(-0.10,0.12,c);let rg=1.-(n.n2(wx*0.00023+300.,wz*0.00023-120.)+0.10*n.n2(wx*0.0016,wz*0.0016+77.)).abs();
        let wh=ss(-0.06,0.24,n.n2(x*0.00036+71.,z*0.00036+23.))*ss(0.02,0.28,c);let wide=rg+0.07*n.n2(wx*0.0011-55.,wz*0.0011+8.);
        let mm=ss(0.40+ranges*0.8,0.97+ranges*0.2,wide)*wh;let foot=ss(0.22+ranges*0.8,0.66+ranges*0.5,wide)*wh;
        let climate=if frontier{2.15}else{1.};
        let t=((n.n2(x*0.00056*climate+100.,z*0.00056*climate)*0.88+n.n2(x*0.0036,z*0.0036+50.)*0.09)*1.22).clamp(-1.,1.);
        let hu=((n.n2(x*0.00064*climate-60.,z*0.00064*climate+210.)*0.88+n.n2(x*0.004+31.,z*0.004)*0.09)*1.22+0.10).clamp(-1.,1.);
        let v=((n.n2(x*0.00078*climate+410.,z*0.00078*climate+77.)*0.88+n.n2(x*0.0044+5.,z*0.0044+8.)*0.09)*1.4).clamp(-1.,1.);
        let t=(t0+(t+0.38*(z*1.047e-4).sin())*t1).clamp(-1.,1.);let hu=(h0+hu*h1).clamp(-1.,1.);let v=(v0+v*v1).clamp(-1.,1.);
        let(mut sw,mut best,mut second)=(0.,-1.,-1.);let(mut bi,mut other)=(0,0);let mut weights=[0.;26];
        let(mut r,mut g,mut b,mut tr,mut lift,mut a1,mut a2,mut a3,mut hi)=(0.,0.,0.,0.,0.,0.,0.,0.,0.);
        let count=if frontier{BIO.len()}else{15};
        for i in 0..count {
            let q=BIO[i];let f=SHAPE[i];let dt=t-q[0];let dh=hu-q[1];let dv=v-q[2];let e=(-17.*(dt*dt+dh*dh*0.85+dv*dv*q[7])).exp()+1e-9;
            weights[i]=e;sw+=e;if e>best{second=best;other=bi;best=e;bi=i;}else if e>second{second=e;other=i;}
            r+=q[3]*e;g+=q[4]*e;b+=q[5]*e;tr+=q[6]*e;lift+=f[0]*e;a1+=f[1]*e;a2+=f[2]*e;a3+=f[3]*e;hi+=f[4]*e;
        }
        let mut surface=ID[bi];let gap=(best-second)/(best+second);
        if gap<0.64 {let patch=0.53*n.n2(x*0.046+113.,z*0.046-61.)+0.26*n.n2(x*0.151-32.,z*0.151+17.)+0.16*n.n2(x*0.44+47.,z*0.44);if (if bi<other{patch}else{-patch})>gap{surface=ID[other];}}
        bi=ID[bi];r/=sw;g/=sw;b/=sw;tr/=sw;lift/=sw;a1/=sw;a2/=sw;a3/=sw;hi/=sw;a1*=lswell;a2*=lswell;tr*=trees;
        let wb=weights[12]/sw;let dune=weights[4]/sw;let wd=wb+dune;let marsh=weights[9]/sw;
        let swell=(n.n2(wx*0.0023,wz*0.0023)*1.7*a1+n.n2(wx*0.0095,wz*0.0095+40.)*1.25*a2+n.n2(x*0.042,z*0.042)*1.4*a3+n.n2(x*0.11,z*0.11+9.)*0.22)*ss(0.,0.3,c);
        let mut h=SEA+7.+lift*ss(0.02,0.34,c)+swell+6.*ss(0.2,0.8,c)*(1.-marsh)+foot*(7.+9.*n.n2(wx*0.0056+21.,wz*0.0056));
        if mm>0. {
            let ux=x+64.*n.n2(x*0.0017+17.,z*0.0017)+7.*n.n2(x*0.0075,z*0.0075+51.);let uz=z+64.*n.n2(x*0.0017,z*0.0017-29.)+7.*n.n2(x*0.0075+51.,z*0.0075);
            let mut a=crest(n.n2(ux*0.0011+11.,uz*0.0011),0.022);let mut d=crest(n.n2(ux*0.0031,uz*0.0031+5.),0.036);let e=crest(n.n2(ux*0.0096+60.,uz*0.0096),0.040);let k=n.n2(ux*0.026+7.,uz*0.026-3.);a*=a;d*=d;
            let tall=0.46+0.70*ss(-0.35,0.30,n.n2(x*0.00041-90.,z*0.00041+140.));let top=ss(0.50,0.90,a);let saddle=n.n2(wx*0.0023+33.,wz*0.0023-71.);
            let mut v=0.15+a*(0.54+0.20*saddle)+d*(0.09+0.15*a)*(1.-0.55*top)+e*(0.045+0.04*a)*(1.-0.90*top)+k*0.014*(1.-0.8*top);if v>0.56{v=0.56+0.36*(1.-((0.56-v)/0.36).exp());}
            let sh=n.n2(ux*0.0047-13.,uz*0.0047+88.);h+=mm*(18.+400.*ltall*tall*v+(ss(0.02,0.22,sh)*26.+ss(0.30,0.50,sh)*24.)*tall*(1.-top*0.8));
        }
        let p=n.n2(wx*0.0038-40.,wz*0.0038+12.);let pm=ss(-0.2,0.15,n.n2(x*0.0016+9.,z*0.0016-31.));
        h+=(ss(0.10,0.21,p)*13.+ss(0.38,0.48,p)*13.)*pm*land*(1.-mm*0.95)*hi.max(foot*0.45);
        if wd>0.02{let du=1.-n.n2(wx*0.014,wz*0.009).abs();let q=n.n2(wx*0.0055+70.,wz*0.0055);h+=(du*du*9.*dune+(ss(0.02,0.09,q)*24.+ss(0.24,0.30,q)*20.+ss(0.42,0.47,q)*14.)*wb)*land;}
        let sea=if c> -0.1{SEA-7.}else{SEA-7.-22.*ss(-0.1,-0.6,c)-30.*ss(-0.5,-1.3,c)+(5.*n.n2(x*0.006,z*0.006+33.)+2.*n.n2(x*0.03,z*0.03))*ss(-0.1,-0.5,c)};
        h=lerp(sea,h,land);if marsh>0.25{let low=SEA+1.1+2.7*n.n2(x*0.021+61.,z*0.021)+1.3*n.n2(x*0.057,z*0.057-44.);h=lerp(h,h.min(low),ss(0.25,0.65,marsh)*land*(1.-foot)*0.92);}
        if h>440.{h=440.+(h-440.)*0.30;}
        let al=mm*0.7;r=lerp(r,112.,al);g=lerp(g,156.,al);b=lerp(b,80.,al);let pt=n.n2(x*0.021,z*0.021)*0.07+n.n2(x*0.006+9.,z*0.006)*0.08;r*=1.+pt*1.2;g*=1.+pt*0.5;b*=1.-pt;
        let tree=tr*ss(-0.35,0.3,n.n2(x*0.013+88.,z*0.013))*1.25;
        self.trees=tr;
        [h,mm,t,hu,v,bi as f64,wd,land,0.,r.clamp(0.,255.),g.clamp(0.,255.),b.clamp(0.,255.),tree,surface as f64]
    }
}
