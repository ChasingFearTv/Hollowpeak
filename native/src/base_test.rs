//! Standalone compiler gate for the exact original Java reference fixtures.
#![allow(dead_code)]
mod noise;
mod terrain_base;
mod world_hash;
#[test]
fn original_base_land() {
    let mut seed=None;
    let mut land=terrain_base::BaseLand::new(0);
    let mut rows=0;
    for line in include_str!("../tools/terrain_base_fixtures.txt").lines() {
        let mut fields=line.split_whitespace();
        let s=fields.next().unwrap().parse::<i32>().unwrap();
        let style=fields.next().unwrap().parse::<usize>().unwrap();
        let frontier=fields.next().unwrap()=="1";
        let x=fields.next().unwrap().parse::<f64>().unwrap();
        let z=fields.next().unwrap().parse::<f64>().unwrap();
        let expected: [f64;14]=std::array::from_fn(|_|fields.next().unwrap().parse().unwrap());
        assert!(fields.next().is_none());
        if seed!=Some(s){land=terrain_base::BaseLand::new(s);seed=Some(s);}
        let actual=land.land(x,z,style,frontier);
        for (i,(a,b)) in actual.into_iter().zip(expected).enumerate(){
            let tol=if i==5||i==13{0.}else{1e-9};
            assert!(a.is_finite()&&b.is_finite()&&(a-b).abs()<=tol,"seed {s} style {style} frontier {frontier} {x},{z} field {i}: Rust {a} Java {b}");
        }
        rows+=1;
    }
    assert_eq!(rows,5120);
}
