//! From ItzAngel90's native port of the game.
//! Batched original Mesher water surface preparation. Geometry emission and
//! lighting remain with the caller. No persistent pointers or heap allocations.
const H: usize = 512;
const RS: usize = 64;
const P: usize = 16;
const COLS: usize = RS * RS;
const REGION: usize = COLS * H;
const SMOOTH: u8 = 1;
const WATER: u16 = 30;
const LAVA: u16 = 31;
pub(crate) const SURFACE_WORDS: usize = 32 * 32 * 16;

struct Region<'a> {
    blocks: &'a [u16],
    density: &'a [i8],
    kind: &'a [u8],
    water: [&'a [f32]; 4],
}
impl Region<'_> {
    fn kind(&self, i: usize) -> u8 { self.kind[self.blocks[i] as usize] }
    fn dn(&self, i: usize) -> f64 {
        let d = self.density[i];
        f64::from(if self.kind(i) == SMOOTH { d.max(1) } else { d.clamp(-127, -1) })
    }
    fn ground_y(&self, b: usize, y: usize) -> f64 {
        let d1 = self.dn(b + y - 1);
        let d0 = self.dn(b + y);
        if d1 <= 0. || d0 > 0. { y as f64 } else { y as f64 - 0.5 + d1 / (d1 - d0) }
    }
    fn corner(&self, cx: usize, cz: usize, reference: f64) -> [f64; 4] {
        // Keep the original order of operations and summation. The first
        // nonempty radius wins; never blend across different water levels.
        for r in 1..5 {
            let mut w = 0.;
            let mut a = [0.; 4];
            for z in cz-r..cz+r { for x in cx-r..cx+r {
                let c = x + z * RS;
                let lv = f64::from(self.water[0][c]);
                if lv <= 0. || (lv-reference).abs() > 0.95 { continue; }
                let dx = x as f64 + 0.5 - cx as f64;
                let dz = z as f64 + 0.5 - cz as f64;
                let q = 1. / (0.3 + dx*dx + dz*dz);
                w += q;
                for (s, field) in a.iter_mut().zip(self.water) { *s += f64::from(field[c])*q; }
            }}
            if w > 0. { return a.map(|v| v/w); }
        }
        [reference,0.,0.,0.]
    }
}

/// Output per center column: four [height, current_x, current_z, foam]
/// tuples in original corner order. Zero height denotes no surface. Fluid
/// mask looks at the low byte of water and at all of lava.
pub(crate) fn prepare(cubic: bool, blocks: &[u16], density: &[i8], kind: &[u8], top: &[i32], water: [&[f32];4], surfaces: &mut [f64], fluid: &mut [u8]) -> bool {
    if blocks.len()!=REGION || density.len()!=REGION || kind.len()!=65536 || top.len()!=COLS
        || water.iter().any(|v| v.len()!=COLS || v.iter().any(|x| !x.is_finite()))
        || water[0].iter().any(|&v| v>H as f32)
        || surfaces.len()!=SURFACE_WORDS || fluid.len()!=H { return false; }
    let region = Region { blocks, density, kind, water };
    let mut wet = [false; COLS];
    let mut open_y = [H; COLS];
    for (c, &lv) in water[0].iter().enumerate() {
        if lv > 0. {
            let y = lv.ceil() as usize - 1;
            open_y[c] = y;
            wet[c] = blocks[c*H+y] as u8 == WATER as u8;
        }
    }
    fluid.fill(0);
    for z in P-3..=P+34 { for x in P-3..=P+34 {
        let c = x+z*RS;
        let b = c*H;
        let t = top[c].min((H-2) as i32);
        if t<0 {continue;}
        for y in 0..=t as usize {
            let q=blocks[b+y];
            // the upper half of water names the plant in it
            let water=q&255==WATER;
            if (q==LAVA && blocks[b+y+1]!=q) || water && y<open_y[c] && blocks[b+y+1]&255!=WATER {
                fluid[y] |= if water {1} else {2};
            }
        }
    }}
    surfaces.fill(0.);
    if !wet.iter().any(|&v| v) {return true;}
    for (i, out) in surfaces.chunks_exact_mut(16).enumerate() {
        let rx=P+i%32;
        let rz=P+i/32;
        let c=rx+rz*RS;
        let b=c*H;
        let mut reference=0.;
        if wet[c] {reference=f64::from(water[0][c]);}
        else if !cubic {
            let mut best=99;
            for dz in -3isize..=3 { for dx in -3isize..=3 {
                let d=dx*dx+dz*dz;
                let n=c.wrapping_add_signed(dx+dz*RS as isize);
                if d>=best || !wet[n] {continue;}
                let lv=f64::from(water[0][n]);
                let y=open_y[n];
                if region.kind(b+y)!=SMOOTH && (region.kind(b+y-1)!=SMOOTH || region.ground_y(b,y)<lv-0.15) {continue;}
                best=d;
                reference=lv;
            }}
        }
        if reference==0. {continue;}
        for (k, corner) in out.chunks_exact_mut(4).enumerate() {
            corner.copy_from_slice(&region.corner(rx+usize::from(k==1||k==2),rz+usize::from(k<2),reference));
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_surface_oracle() {
        let mut blocks=vec![0;REGION];
        let mut density=vec![-128;REGION];
        let mut kind=vec![0;65536]; kind[3]=SMOOTH;
        let mut top=vec![0;COLS];
        let mut fields=[vec![0.;COLS],vec![0.;COLS],vec![0.;COLS],vec![0.;COLS]];
        let mut out=vec![0.;SURFACE_WORDS]; let mut fluid=vec![0;H];
        for line in include_str!("../tests/water_surface_fixtures.txt").lines() {
            let mut p=line.split_whitespace();
            let case=p.next().unwrap().parse::<usize>().unwrap();
            let cubic=p.next().unwrap()=="1";
            let expected=u64::from_str_radix(p.next().unwrap(),16).unwrap();
            blocks.fill(0); density.fill(-128);
            for c in 0..COLS {
                let x=c%RS; let z=c/RS;
                let y=if case==15 {511} else {40+(x+z+case)%5};
                let b=c*H;
                let wet=match case {0=>false,12|15=>true,13=>c==16+16*RS,14=>true,_=>(x*3+z*5+case)%7<3};
                let level=if wet { y as f32+0.25+(case%3) as f32*0.125 } else {0.};
                fields[0][c]=level;
                fields[1][c]=(x as i32%9-4) as f32/8.;
                fields[2][c]=(z as i32%7-3) as f32/8.;
                fields[3][c]=((x+z)%11) as f32/16.;
                if wet {blocks[b+y]=if case==14 {0} else if c%13==0 {WATER|256} else {WATER};}
                else if c%3==0 {blocks[b+y]=3; density[b+y]=70;}
                else {blocks[b+y-1]=3; density[b+y-1]=90; density[b+y]=-20;}
                if c%17==0 {blocks[b+12]=LAVA;}
                if c%19==0 {blocks[b+20]=WATER;}
                top[c]=(y+1).min(H-1) as i32;
            }
            assert!(prepare(cubic,&blocks,&density,&kind,&top,fields.each_ref().map(Vec::as_slice),&mut out,&mut fluid));
            let actual=out.iter().map(|v|v.to_bits()).chain(fluid.iter().map(|&v|u64::from(v))).fold(0xcbf29ce484222325u64,|h,v|(h^v).wrapping_mul(0x100000001b3));
            assert_eq!(actual,expected,"case {case}, cubic {cubic}");
        }
        assert!(!prepare(false,&[],&density,&kind,&top,fields.each_ref().map(Vec::as_slice),&mut out,&mut fluid));
        fields[0][0]=f32::NAN;
        assert!(!prepare(false,&blocks,&density,&kind,&top,fields.each_ref().map(Vec::as_slice),&mut out,&mut fluid));
    }
}
