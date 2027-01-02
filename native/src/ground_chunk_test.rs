//! Standalone original-Java ground producer oracle, independent of FFM/GPU.
#![allow(dead_code)]
mod noise;
mod world_hash;
mod terrain_material;
mod density_field;
mod ground_chunk;

#[test]
fn complete_ground_chunks_match_original_java() {
    let expected=include_str!("../tools/ground_chunk_fixtures.txt");
    let mut mat=[0i32;768];
    // Same original palette as material_test.rs; extracted by the Java oracle.
    for (id,rgb) in [(1,0x6fa03e),(2,0x8e6644),(3,0x9a968e),(4,0xecd096),(5,0xecf3fc),(6,0xcc764c),(7,0xb29e92),(8,0x5e6377),(9,0x628a48),(10,0xb2def0),(21,0x302e3a)] {
        mat[id*3]=rgb>>16&255;mat[id*3+1]=rgb>>8&255;mat[id*3+2]=rgb&255;
    }
    let mut scratch=ground_chunk::Scratch::default();
    for line in expected.lines(){
        let mut tokens=line.split_whitespace();
        let case_id:i32=tokens.next().unwrap().parse().unwrap();
        let want_walls:usize=tokens.next().unwrap().parse().unwrap();
        let want=u64::from_str_radix(tokens.next().unwrap(),16).unwrap();
        let x0=if case_id%2==0 {case_id*64-256}else{1024+case_id*96};
        let z0=384-case_id*160;
        let yg=[115usize,146,210,315,506,175,190,130][case_id as usize];
        let ny=130.min((yg>>2)+3);
        let seed=if case_id%2==0 {1234567+case_id}else{-987654-case_id};
        let mut chasms=Vec::new();
        if case_id%3!=0 {chasms.push([f64::from(x0)+18.25,f64::from(z0)+13.5,9.5]);}
        if case_id%3==2 {chasms.push([f64::from(x0)-52.,f64::from(z0)+4.,11.25]);}
        let mut params=Vec::new();let mut flow=Vec::new();let mut hold=Vec::new();
        for ci in 0i32..1024 {
            let (x,z)=(f64::from(x0+ci%32),f64::from(z0+ci/32));
            let in_h=chasms.iter().any(|c|(c[0]-x).hypot(c[1]-z)<44.);
            let bios=[0.,4.,7.,8.,14.,15.,16.,17.,18.,25.,29.,30.];
            let bio=bios[((ci+case_id)%12) as usize];
            let foam=f64::from(ci%7)*0.2;
            params.push([
                f64::from(98+(ci*7+case_id*11)%((yg as i32-102).max(1))),f64::from(ci%11)*0.5,
                f64::from(ci%9-4)*0.25,f64::from(ci%17)*1.25,foam,f64::from(ci%9)*0.125,
                if ci%5==0 {0.4}else if ci%3==0 {0.8}else{1.}, f64::from(ci%8)*0.1,
                if ci%11==0{1.}else{0.},f64::from(ci%13)*0.2,f64::from(ci%5-2)*0.25,f64::from(ci%7-3)*0.125,
                if ci%4==0{121.25}else{-1.},if ci%8==0{125.}else{0.},f64::from(70+ci%150),f64::from(150-ci%40),f64::from(91+ci%27),bio,bio,
                if in_h{1.}else{0.},
            ]);
            flow.push([f64::from(ci%13-6)*0.75,f64::from(ci%15-7)*0.625]);
            hold.push(if case_id%2==0&&ci%4==0{122}else{0});
        }
        let mut t=vec![0u16;524288];let mut d=vec![-127i8;524288];
        let mut map=vec![0u8;3072];let mut tint=vec![0u8;3072];let mut bio=vec![0u8;1024];
        let mut level=vec![0i16;1024];let mut fx=vec![17i8;1024];let mut fz=vec![-19i8;1024];let mut foam=vec![83u8;1024];
        let mut walls=vec![0i32;8192];
        let wn=scratch.generate(ground_chunk::Input{seed,origin:[x0,z0],top:yg,ny,columns:&params,flow:&flow,hold:&hold,chasms:&chasms,mat:&mat},
            ground_chunk::Output{cells:&mut t,density:&mut d,map:&mut map,walls:&mut walls,tint:&mut tint,bio:&mut bio,level:&mut level,flow_x:&mut fx,flow_z:&mut fz,foam:&mut foam});
        assert_eq!(wn,want_walls,"wall count in case {case_id}");
        let mut hash=0xcbf29ce484222325u64;
        let mut mix=|v:u64|{hash=(hash^v).wrapping_mul(0x100000001b3);};
        for v in t {mix(u64::from(v));}for v in d {mix(u64::from(v as u8));}
        for a in [map,tint,bio] {for v in a {mix(u64::from(v));}}
        for v in level {mix(u64::from(v as u16));}
        for a in [fx,fz] {for v in a {mix(u64::from(v as u8));}}
        for v in foam {mix(u64::from(v));}
        mix(wn as u64);for &v in &walls[..wn]{mix(v as u64);}
        assert_eq!(hash,want,"complete ground chunk {case_id}");
    }
}
