//! Standalone original Java mesh-stage parity tests, no GPU or assets required.
#![allow(dead_code)]
mod mesh_stage;
use mesh_stage::*;
fn mix(h:u64,n:u64)->u64{(h^n).wrapping_mul(0x100000001b3)}
#[test]
fn original_mesh_stages(){
    for line in include_str!("../tools/mesh_stage_fixtures.txt").lines(){
        let a:Vec<_>=line.split_whitespace().collect();
        let test=a[0].parse::<i32>().unwrap();let ymax=a[1].parse::<usize>().unwrap();
        let want_ed=u64::from_str_radix(a[2],16).unwrap();let want_light=u64::from_str_radix(a[3],16).unwrap();
        let want_count=a[4].parse::<usize>().unwrap();let want_vertices=u64::from_str_radix(a[5],16).unwrap();
        let(mut r,mut rd)=(vec![0u16;REGION],vec![0i8;REGION]);
        let(mut sky,mut warm,mut cool)=(vec![0u8;REGION],vec![0u8;REGION],vec![0u8;REGION]);
        let mut top=vec![-1i32;RS*RS];let mut ed=vec![17.25f32;WINDOW];
        let(mut kind,mut full,mut opaque)=(vec![0u8;65536],vec![0u8;65536],vec![0u8;65536]);
        kind[3]=1;kind[30]=2;kind[81]=6;kind[0x8003]=6;kind[0x151]=6;
        for t in [3,81,0x8003]{full[t]=1;opaque[t]=1;}
        for z in 0..64i32 {for x in 0..64i32 {for y in 0..512i32 {
            let c=(x+64*z) as usize;let i=c*H+y as usize;
            let h=if test==0{52}else if test==1{70+(x*17+z*11)%44}else{490+(x*3+z*5)%20};
            let(mut t,mut d)=(0,-127);
            if test==3{if y<90&&(x+y+z)%2==0{t=3;d=1+(x*3+y*7+z*11)%127;}}
            else if test!=4{
                if y<h{t=3;d=((h-y)*9-4).min(127);
                    if test==1&&y>9&&y<46&&(x*5+y*3+z*7)%23<4{t=0;d=-128;}
                    if test==2&&y>485&&y<500&&(x+y+z)%7==0{t=0;d=-128;}
                }else{d=((h-y)*9-4).max(-127);
                    if test==1&&y<98&&y<h+3{t=30;}
                    if test==1&&y==h&&(x+z)%7==0{t=0x8003;d=70;}
                    if test==1&&y==h+1&&(x+z)%11==0{t=0x151;d=70;}
                }
            }
            r[i]=t as u16;rd[i]=d as i8;if t!=0{top[c]=y;}
            sky[i]=((x+y+z)&15) as u8;warm[i]=((x*3+y*5+z)&15) as u8;cool[i]=((x+y*7+z*3)&15) as u8;
        }}}
        density_window(&r,&rd,&kind,&full,ymax,&mut ed);
        let start=0xcbf29ce484222325u64;
        assert_eq!(ed.iter().fold(start,|h,v|mix(h,u64::from(v.to_bits()))),want_ed,"ED fixture {test}");
        let mut light=vec![0u16;LIGHT];packed_light(&r,&opaque,&sky,&warm,&cool,&top,&mut light);
        assert_eq!(light.iter().fold(start,|h,v|mix(h,u64::from(*v))),want_light,"light fixture {test}");
        let mut ids=vec![0i32;want_count];let mut vertices=vec![0.;want_count*6];
        assert_eq!(surface_vertices(&r,&rd,&kind,&ed,ymax,&mut ids,&mut vertices),Some(want_count));
        let mut digest=start;
        for (id,v) in ids.iter().zip(vertices.chunks_exact(6)){digest=mix(digest,*id as u64);for n in v{digest=mix(digest,n.to_bits());}}
        assert_eq!(digest,want_vertices,"surface vertex fixture {test}");
        if want_count>CAPACITY{assert!(surface_vertices(&r,&rd,&kind,&ed,ymax,&mut ids[..CAPACITY],&mut vertices[..CAPACITY*6]).is_none());}
        if want_count>0{assert!(surface_vertices(&r,&rd,&kind,&ed,ymax,&mut ids[..0],&mut vertices[..0]).is_none());}
    }
}
