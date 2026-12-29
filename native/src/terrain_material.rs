//! Original Gen.cover and the non-island material classification stage.
//! Floating island columns stay on the original Java path until Isles is ported.
use super::noise::Noise;
const SEA: f64 = 114.;
const GRASS:u16=1; const DIRT:u16=2; const STONE:u16=3; const SAND:u16=4;
const SNOW:u16=5; const REDROCK:u16=6; const CLAY:u16=7; const SLATE:u16=8;
const MOSS:u16=9; const ICE:u16=10; const BEDROCK:u16=21; const WATER:u16=30; const LAVA:u16=31;
// [height, amplitude, temperature, edge, foam, mountain, land, dry, scar,
// slope, slope_x, slope_z, water_level, fall, r, g, b, surface_biome, biome, in_chasm]
fn cover(n:&Noise,p:&[f64;20],ny:f64,y:f64,x:f64,z:f64)->u16 {
    let nn=n.n2(x*0.09,z*0.09);
    let snow=SEA+172.+p[2]*62.+nn*12.;
    let bio=p[17] as i32;
    if p[8]>0.5 { return if nn>0.1 {SLATE} else {STONE}; }
    if ny<0.56+nn*0.06 {return if y>snow&&ny>0.4 {SNOW} else if p[7]+nn*0.10+n.n2(x*0.021+40.,z*0.021)*0.16>0.3 {REDROCK} else {STONE};}
    if p[3]<0.8&&y>SEA-0.5 {return if p[4]>0.5||p[5]>0.15 {STONE} else if nn>0.3 {CLAY} else if nn< -0.3&&p[7]<0.2 {STONE} else {SAND};}
    if y<SEA-1. {return if bio==14 {if nn>0.1 {CLAY} else {DIRT}} else if nn>0.35 {CLAY} else {SAND};}
    if y<SEA+1.6&&(p[6]<0.98||p[7]>0.2)||bio==4 {return SAND;}
    if bio==17 {let q=n.n2(x*0.019+7.,z*0.019);return if q>0.16 {REDROCK} else if q> -0.10 {SAND} else {GRASS};}
    if y>snow {return SNOW;}
    if (bio==16||bio==18)&&p[5]<0.45&&n.n2(x*0.05,z*0.05+9.)>0.30 {return MOSS;}
    if bio==25&&nn> -0.12 {return REDROCK;}
    if bio==30&&nn>0.03 {return SAND;}
    if bio==29 {return SNOW;}
    if bio==15&&nn>0.34 {return STONE;}
    if bio==7||(bio==8&&n.n2(x*0.03,z*0.03)+nn*0.3>0.28) {return SNOW;}
    GRASS
}
fn rounded(v:f64)->i32 {let f=v.floor(); (f+f64::from(u8::from(v-f>=0.5))) as i32}
fn pixel(map:&mut [u8],color:[i32;3],shade:f64){for (v,c) in map.iter_mut().zip(color){*v=(f64::from(c)*shade).clamp(0.,255.) as u8;}}
// Map table is supplied by the original Blocks.MAT, not a second material registry.
#[allow(clippy::too_many_arguments)]
pub fn classify(n:&Noise,x:f64,z:f64,yg:usize,ytop:usize,p:&[f64;20],raw:&[f64],ext:&[u8],t:&mut [u16],d:&mut [i8],map:&mut [u8],walls:&mut [i32],mat:&[i32])->usize{
    let wet=if p[12]<0. {0} else {p[12].max(p[13]-0.3).ceil() as usize};
    let mut depth=99; let mut cv=STONE; let mut top_done=false; let mut wn=0;
    let ns=n.n2(x*0.05,z*0.05);
    let in_h=p[19]!=0.;
    // This noise is column-constant; evaluate it only if a deep interior fluid needs it.
    let mut pool=None;
    for y in (0..=ytop).rev(){
        let v=raw[y];
        if v<=0. {
            d[y]=rounded(v.clamp(-1.,1.)*127.).min(-1) as i8;
            if ext[y]!=0&&y<wet {t[y]=WATER;}
            else if ext[y]!=0&&y<114 {if y==113&&p[2]< -0.62&&p[18]==7. {t[y]=ICE;d[y]=60;} else {t[y]=WATER;}}
            else if ext[y]==0&&y<=13&&y<=yg {t[y]=*pool.get_or_insert_with(||if n.n2(x*0.006+40.,z*0.006)>0.05 {LAVA} else {WATER});}
            depth=-1; continue;
        }
        d[y]=rounded(v.clamp(-1.,1.)*127.).max(1) as i8;
        depth=if depth==99 {0} else {depth+1};
        if y<2 {t[y]=BEDROCK;continue;}
        let nyv=((raw[y-1]-raw[y+1])*0.5).clamp(0.,1.);
        let fy=y as f64;
        let near=p[0]-fy<7.+p[1]*1.2&&!(in_h&&y<92);
        if depth==0 {
            if near {cv=cover(n,p,nyv,fy+0.5,x,z);}
            else {
                let m=n.n3(x*0.045,fy*0.05,z*0.045);
                cv=if fy<56.+ns*10. {SLATE} else {STONE};
                if nyv>0.55&&m>(if in_h {-0.05} else {0.32}) {cv=MOSS;}
                if p[7]>0.4&&y>86 {cv=REDROCK;}
                if wn<walls.len(){walls[wn]=y as i32;wn+=1;}
            }
            t[y]=cv;
            if !top_done {
                top_done=true;
                if y<113 {pixel(map,[58,150,178],1.-(SEA-fy)*0.022);}
                else {
                    let c=if cv==GRASS {[p[14] as i32,p[15] as i32,p[16] as i32]} else {let i=cv as usize*3;[mat[i],mat[i+1],mat[i+2]]};
                    pixel(map,c,(1.-(p[10]+p[11])*0.16).clamp(0.55,1.3)*(0.74+fy/480.));
                }
            }
        } else {
            let mut id=if fy<54.+ns*10. {SLATE} else {STONE};
            if near&&depth<=3 {id=match cv {GRASS=>if p[9]>0.8 {STONE}else{DIRT},SNOW=>if depth==1 {SNOW}else if p[9]>0.7||p[5]>0.3 {STONE}else{DIRT},_=>cv};}
            else if p[7]>0.4&&y>86 {id=REDROCK;}
            t[y]=id;
            if raw[y-1]<=0.&&!near&&wn<walls.len(){walls[wn]=y as i32;wn+=1;}
        }
    }
    wn
}
