//! Direct ports of Gen's ore and final cubic-bank stages and Chunk.pack (unlit).
//! The adapter checks all array extents; these functions contain no JVM state.
const CS: usize = 32;
const H: usize = 512;
const W: usize = 34;
pub const VOX: usize = CS * CS * H;
const SEA: f64 = 114.;
const GRASS: u16 = 1;
const DIRT: u16 = 2;
const STONE: u16 = 3;
const REDROCK: u16 = 6;
const SLATE: u16 = 8;
const MOSS: u16 = 9;
const COAL: u16 = 12;
const COPPER: u16 = 13;
const IRON: u16 = 14;
const GOLD: u16 = 15;
const RUBY: u16 = 16;
const SAPPHIRE: u16 = 17;
const DIAMOND: u16 = 18;
const LUMINITE: u16 = 19;
const AMBER: u16 = 20;
const NIGHTGLASS: u16 = 120;
const EMBERITE: u16 = 121;
const FROSTSTEEL: u16 = 122;
const MOONSILVER: u16 = 123;
const STARMETAL: u16 = 125;
const PESO_ORE: u16 = 126;
const PESO_DEEP: u16 = 127;

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let t = (self.0 ^ (self.0 >> 15)).wrapping_mul(1 | self.0);
        let t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4294967296.
    }
    fn index(&mut self, n: usize) -> usize {
        (self.next() * n as f64) as usize
    }
}
fn ore(t: &mut [u16], rng: &mut Rng, x: i32, y: i32, z: i32, id: u16, r: f64) {
    let a = r.ceil() as i32;
    for dz in -a..=a {
        for dx in -a..=a {
            for dy in -a..=a {
                let (x, y, z) = (x + dx, y + dy, z + dz);
                // Java short-circuit: out-of-bounds candidates never consume RNG.
                if !(0..32).contains(&x) || !(0..32).contains(&z) || !(3..=504).contains(&y) {
                    continue;
                }
                if f64::from(dx * dx + dy * dy + dz * dz) > r * r * (0.6 + rng.next() * 0.6) {
                    continue;
                }
                let i = y as usize + H * (x as usize + CS * z as usize);
                if matches!(t[i], STONE | SLATE | REDROCK | MOSS) { t[i] = id; }
            }
        }
    }
}
fn vein(t: &mut [u16], rng: &mut Rng, spec: (u16, i32, i32, i32, f64)) {
    let (id, n, y0, y1, r) = spec;
    let count = (f64::from(n) + rng.next()) as i32;
    for _ in 0..count {
        let x = rng.index(CS) as i32;
        let y = y0 + (rng.next() * f64::from(y1 - y0)) as i32;
        let z = rng.index(CS) as i32;
        let radius = r + rng.next() * 0.6;
        ore(t, rng, x, y, z, id, radius);
    }
}
pub fn ores(t: &mut [u16], walls: &[i32], seed: i32, flags: u32) {
    let mut rng = Rng(seed as u32);
    for spec in [(COAL,50,44,380,1.3),(COPPER,34,32,260,1.2),(IRON,36,10,280,1.1),
        (GOLD,15,6,86,1.),(AMBER,7,44,210,0.9),(RUBY,6,6,74,0.9),
        (SAPPHIRE,6,6,74,0.9),(DIAMOND,7,4,42,0.9),(PESO_ORE,13,50,340,0.9),(PESO_DEEP,7,5,66,0.9)] {
        vein(t, &mut rng, spec);
    }
    for (bit,spec) in [(1,(EMBERITE,26,60,250,1.)),(2,(FROSTSTEEL,34,154,460,1.)),
        (4,(MOONSILVER,26,24,130,1.)),(8,(STARMETAL,14,330,478,1.))] {
        if flags & bit != 0 { vein(t,&mut rng,spec); }
    }
    let wn = walls.len();
    if wn <= 12 { return; }
    let count = (6. + wn as f64 * 0.018).min(80.) as usize;
    for _ in 0..count {
        let i = walls[rng.index(wn)] as usize;
        let (c,y) = (i / H, i % H);
        let r = rng.next();
        let id = if y < 30 && r < 0.16 { NIGHTGLASS }
        else if y < 40 && r > 0.90 { EMBERITE }
        else if y < 64 {
            if r < 0.2 { LUMINITE } else if r < 0.4 { IRON } else if r < 0.52 { GOLD }
            else if r < 0.62 { RUBY } else if r < 0.72 { SAPPHIRE } else if r < 0.8 { DIAMOND }
            else if r < 0.87 { COAL } else if r < 0.94 { PESO_DEEP } else { AMBER }
        } else if r < 0.34 { COAL } else if r < 0.58 { COPPER } else if r < 0.78 { IRON }
        else if r < 0.86 { PESO_ORE } else if r < 0.94 { LUMINITE } else { AMBER };
        let radius = 0.9 + rng.next() * 0.5;
        ore(t,&mut rng,(c%CS) as i32,y as i32,(c/CS) as i32,id,radius);
    }
}
pub fn seal_banks(t: &mut [u16], d: &mut [i8], level: &[i16], water: &[f64], kind: &[u8]) {
    for z in 0..CS {
        for x in 0..CS {
            let ci = x+z*CS;
            if level[ci] != 0 { continue; }
            let b = ci*H;
            let k = x+1+(z+1)*W;
            for q in [k+1,k-1,k+W,k-W] {
                let wl = water[q*2];
                if wl < SEA || water[q*2+1] != 0. { continue; }
                let y = wl.ceil() as usize - 1;
                // The bridge rejects out-of-world water levels before invoking us.
                let mut low = y;
                while low > 3 && low > y-6 && kind[(t[b+low]&255) as usize] == 0 { low -= 1; }
                if low == y { continue; }
                let m = t[b+low];
                let id = if m == GRASS { DIRT } else if kind[(m&255) as usize] == 1 && m&0x8000 == 0 { m } else { STONE };
                t[b+low+1..=b+y].fill(id);
                d[b+low+1..=b+y].fill(127);
            }
        }
    }
}
// Identical unlit Chunk.pack wire format; reusable caller-owned output buffer.
pub const PACK_CAPACITY: usize = 1+5*VOX;
fn pack_runs<T: Copy+PartialEq>(src: &[T], out: &mut [u8], pos: &mut usize, value: impl Fn(T,&mut [u8],&mut usize)) {
    let mut i=0;
    while i<src.len() {
        let v=src[i];
        let mut j=i+1;
        while j<src.len() && src[j]==v { j+=1; }
        let mut r=j-i;
        while r>127 { out[*pos]=(r as u8)|128; *pos+=1; r>>=7; }
        out[*pos]=r as u8; *pos+=1;
        value(v,out,pos);
        i=j;
    }
}
pub fn pack(t: &[u16], d: &[i8], out: &mut [u8]) -> usize {
    out[0]=0;
    let mut pos=1;
    pack_runs(t,out,&mut pos,|v,o,p| { o[*p..*p+2].copy_from_slice(&v.to_le_bytes()); *p+=2; });
    pack_runs(d,out,&mut pos,|v,o,p| { o[*p]=v as u8; *p+=1; });
    pos
}

#[cfg(test)]
mod tests {
    use super::*;
    const JAVA_ORE_HASHES: [u64;16] = [0x09ab87b00c0ddeabu64,0x42ccd6bcd600ec38u64,0x75ba1a8251a15810u64,0x992b72883ed1818cu64,0x719abf479b92ac63u64,0x82e0a19fa8fa6b89u64,0x0e80b60060ec0a52u64,0xe938eb960bac31d9u64,0x21f606f93808d212u64,0xccf285190a42c354u64,0x7f9b7c567f196202u64,0x5771e9e99af7daa3u64,0xb38004a50a8a4a13u64,0xd50b9c1659413a83u64,0x50db1dddc7034308u64,0xf616a104a82b7aa5u64];
    const JAVA_BANK_HASHES: [u64;4] = [0xafe8b2b16bf82cbcu64,0x7d3919b068cf24bbu64,0x24f3c582abc7f75eu64,0xdff3a441ee0de11cu64];
    const JAVA_PACK_HASHES: [u64;4] = [0xdc7c21af2142e4e5u64,0x763425538b597e3au64,0x371bc9aeec898bcau64,0x332f01c7a43061a6u64];
    fn mix(h:u64,v:u64)->u64{(h^v).wrapping_mul(0x100000001b3)}
    fn hash(t:&[u16],d:&[i8])->u64{
        t.iter().map(|&v|u64::from(v)).chain(d.iter().map(|&v|u64::from(v as u8))).fold(0xcbf29ce484222325,mix)
    }
    #[test]
    fn java_ore_oracle(){
        let materials=[STONE,SLATE,REDROCK,MOSS,0,GRASS,0x8003];
        let d=vec![0i8;VOX];
        for (test,&expected) in JAVA_ORE_HASHES.iter().enumerate(){
            let mut t:Vec<_>=(0..VOX).map(|i|materials[(i/29+i/512+test)%materials.len()]).collect();
            let wn=match test{0=>0,1=>12,2=>13,3=>8192,_=>128};
            let walls:Vec<_>=(0..wn).map(|i|((i*7919+test*37)%VOX) as i32).collect();
            let seed=if test%2==0{i32::MAX-test as i32}else{i32::MIN+test as i32};
            ores(&mut t,&walls,seed,test as u32);
            assert_eq!(hash(&t,&d),expected,"ore fixture {test}");
        }
    }
    #[test]
    fn java_bank_oracle(){
        let mut kind=[0u8;256];kind[1..30].fill(1);kind[120..128].fill(1);kind[80]=6;
        let types=[GRASS,STONE,0x8003,80,0,SLATE];
        for (test,&expected) in JAVA_BANK_HASHES.iter().enumerate(){
            let mut t=vec![0u16;VOX];let mut d=vec![0i8;VOX];let mut level=[0i16;1024];
            let mut water=[0f64;W*W*2];
            for i in 0..W*W{water[i*2]=if (i+test)%4==0{-1.}else{114.+((i*7+test)%15) as f64/4.};water[i*2+1]=if (i+test)%7==0{1.}else{0.};}
            for c in 0..1024{level[c]=if (c+test)%5==0{123}else{0};let top=110+(c+test)%5;t[c*H..c*H+top].fill(types[(c+test)%6]);}
            seal_banks(&mut t,&mut d,&level,&water,&kind);
            assert_eq!(hash(&t,&d),expected,"bank fixture {test}");
        }
    }
    #[test]
    fn java_pack_oracle(){
        let mut out=vec![0;PACK_CAPACITY];
        for (test,&expected) in JAVA_PACK_HASHES.iter().enumerate(){
            let (t,d):(Vec<u16>,Vec<i8>)=(0..VOX).map(|i|{let k=match test{0=>0,1=>i,2=>i/128,_=>i/16384};((k*7919) as u16,(k*31) as i8)}).unzip();
            let n=pack(&t,&d,&mut out);
            assert_eq!(mix(out[..n].iter().map(|&v|u64::from(v)).fold(0xcbf29ce484222325,mix),n as u64),expected,"pack fixture {test}");
            if test==1 {assert_eq!(n,PACK_CAPACITY);}
        }
    }
}
