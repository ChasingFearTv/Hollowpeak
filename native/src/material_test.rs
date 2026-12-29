//! Standalone rustc --test target for the independent Java material fixtures.
#![allow(dead_code)]
mod noise;
mod terrain_material;
mod world_hash;
#[test]
fn java_material_oracle() {
    let expected=[0x711f1b0601422bb6u64,0x98c4a545bd0b91ef,0x986b82919e3688ee,0x432d4046ead4954c,0x6b0a0dcfdff7d90c,0xe0f780c97a480039,0xe97a1ccc41ea16a9,0x420fbd2f96512f31,0xc6d423c98cc7d69d,0x5dd453482baeef5c,0xc045a7dac87f3288,0x7aa2ed62992b74a7];
    let mut mat=[0i32;768];
    for (id,rgb) in [(1,0x6fa03e),(2,0x8e6644),(3,0x9a968e),(4,0xecd096),(5,0xecf3fc),(6,0xcc764c),(7,0xb29e92),(8,0x5e6377),(9,0x628a48),(10,0xb2def0),(21,0x302e3a)] {
        mat[id*3]=rgb>>16&255;mat[id*3+1]=rgb>>8&255;mat[id*3+2]=rgb&255;
    }
    let mix=|h:u64,v:u64|(h^v).wrapping_mul(0x100000001b3);
    for (test,want) in expected.into_iter().enumerate() {
        let test=test as i32;
        let mut hash=0xcbf29ce484222325u64;
        let n=noise::Noise::new(if test%2==0 {1234567+test}else{-987654-test});
        for c in 0i32..64 {
            let x=c*17-511+test*3; let z=307-c*13-test*5;
            let bios=[0.,4.,7.,8.,14.,15.,16.,17.,18.,25.,29.,30.];
            let bio=bios[((test+c)%12) as usize];
            let h=f64::from(98+(test*11+c*7)%271);
            let p=[h,f64::from(c%6)*0.5,f64::from(c%9-4)*0.25,f64::from(c%5)*0.4,f64::from(c%3)*0.4,
                f64::from(c%7)*0.1,if c%3==0 {0.8}else{1.},f64::from(c%8)*0.1,if c%11==0 {1.}else{0.},
                f64::from(c%7)*0.2,f64::from(c%5-2)*0.25,f64::from(c%7-3)*0.125,
                if c%4==0 {121.25}else{-1.},if c%8==0 {125.}else{0.},70.,150.,91.,bio,bio,if c%3==0 {1.}else{0.}];
            let yg=(h as usize+8).min(506);let ytop=yg+3;
            let mut raw=[0.;514];let mut ext=[0u8;514];
            let mut t=[0u16;512];let mut d=[-127i8;512];let mut map=[0u8;3];let mut walls=[0i32;512];
            for y in 0..514 {
                raw[y]=(h-y as f64-0.5)*(0.25+f64::from(c%5)*0.125);ext[y]=u8::from(raw[y]<=0.);
                if y>2&&(y as f64)<h-4.&&((y as i32+c*3)%31<6||y<12&&c%2==0){raw[y]=-2.25;ext[y]=0;}
                if y>yg {raw[y]=-5.;ext[y]=1;}
            }
            let wn=terrain_material::classify(&n,f64::from(x),f64::from(z),yg,ytop,&p,&raw,&ext,&mut t,&mut d,&mut map,&mut walls,&mat,0,&[]);
            for v in t {hash=mix(hash,u64::from(v));} for v in d {hash=mix(hash,u64::from(v as u8));}
            for v in map {hash=mix(hash,u64::from(v));} hash=mix(hash,wn as u64);
            for v in &walls[..wn] {hash=mix(hash,*v as u64);}
        }
        assert_eq!(hash,want,"material fixture {test}");
    }
}
