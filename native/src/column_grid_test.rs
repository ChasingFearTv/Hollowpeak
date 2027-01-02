//! Standalone grid and drainage parity checks; no JVM or graphics dependency.
#![allow(dead_code)]
mod noise;
mod world_hash;
mod terrain_base;
mod density_field;
mod river;
mod column_grid;
mod drainage_cache;
mod springs;
thread_local! {
    static FIELD: std::cell::RefCell<Option<(i32,noise::Noise)>> = const { std::cell::RefCell::new(None) };
}
#[test]
fn base_grid_is_scalar_in_original_order() {
    let mut grid=Box::new([[0.;14];column_grid::COUNT]);
    let mut land=terrain_base::BaseLand::new(5);
    let mut scalar=terrain_base::BaseLand::new(5);
    for style in 0..5 {
        for frontier in [false,true] {
            for origin in [[0,0],[-128,96],[15008,-26016]] {
                column_grid::base(&mut land,origin,style,i32::from(frontier),&mut grid);
                // Reverse the scalar order too: cached coast neighborhoods must
                // not influence the result.
                for i in (0..grid.len()).rev() {
                    let [x,z]=column_grid::point(origin,i);
                    let want=scalar.land(x,z,style,frontier);
                    assert_eq!(grid[i].map(f64::to_bits),want.map(f64::to_bits),"style {style}, origin {origin:?}, column {i}");
                }
            }
        }
    }
}
#[test]
fn padded_coordinate_wrap_matches_java() {
    assert_eq!(column_grid::point([i32::MIN,i32::MAX],0),[2147483647.5,2147483646.5]);
    assert_eq!(column_grid::point([i32::MAX,i32::MIN],2),[-2147483647.5,2147483647.5]);
    assert_eq!(column_grid::point([-32,128],1155),[0.5,160.5]);
}
#[test]
fn drainage_blocks_match_original_java_float_words() {
    let mut out=Box::new([0.;column_grid::DRAIN_COUNT]);
    let mut count=0;
    for line in include_str!("../tools/drainage_height_fixtures.txt").lines() {
        let mut p=line.split_whitespace();
        let seed:i32=p.next().unwrap().parse().unwrap();
        let style:usize=p.next().unwrap().parse().unwrap();
        let frontier=p.next().unwrap()=="1";
        let block=std::array::from_fn(|_|p.next().unwrap().parse::<i32>().unwrap());
        let expected=u64::from_str_radix(p.next().unwrap(),16).unwrap();
        assert!(p.next().is_none());
        let mut land=terrain_base::BaseLand::new(seed);
        column_grid::drainage_heights(&mut land,seed,block,style,frontier,&mut out);
        assert!(out.iter().all(|v|v.is_finite()));
        let actual=out.iter().fold(0xcbf29ce484222325u64,|h,v|(h^u64::from(v.to_bits())).wrapping_mul(0x100000001b3));
        assert_eq!(actual,expected,"seed {seed}, style {style}, block {block:?}");
        count+=1;
    }
    assert_eq!(count,10);
}
