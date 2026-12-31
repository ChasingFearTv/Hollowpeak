#[allow(unused_imports)]
use crate::prelude::*;

/// How common each ore is, how much of it can be seen from a cave, cliff or crater, and where stars fell: ./run-test.sh hp.OreTest seed
#[derive(Default)]
#[repr(C)]
pub struct OreTest {}
impl rt::Obj for OreTest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 476, name: "hp.OreTest", above: &[] };
}
#[allow(dead_code)]
impl OreTest {
    pub fn new() -> Ref<OreTest> {
        let it = Ref::<OreTest>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn main(a: &Arr<Str>) {
        let seed: i32 = if a.len() > 0 { parse_int(&a[0].clone()) } else { 1337 };
        let sh: Ref<gen_::Shared> = gen_::Shared::new(seed);
        let tl: Local<Ref<Gen>> = Local::with({
            let sh = sh.clone();
            fun!(move || Gen::new(&sh))
        });
        let r: Random = Random::new(seed as i64);
        let cs: List<Arr<i32>> = List::new();
        for i in 0..700 { cs.add(arr![r.next_int_below(400) - 200, r.next_int_below(400) - 200]); }
        let ids: Arr<i32> = arr![Blocks::COAL, Blocks::COPPER, Blocks::IRON, Blocks::GOLD, Blocks::AMBER, Blocks::RUBY, Blocks::SAPPHIRE, Blocks::DIAMOND,
            Blocks::LUMINITE, Blocks::NIGHTGLASS, Blocks::EMBERITE, Blocks::FROSTSTEEL, Blocks::MOONSILVER, Blocks::SKYSILVER, Blocks::STARMETAL];
        let n: Arr<Str> = arr![s!("coal"), s!("copper"), s!("iron"), s!("gold"), s!("amber"), s!("ruby"), s!("sapphire"), s!("diamond"), s!("luminite"),
            s!("nightglass"), s!("emberite"), s!("froststeel"), s!("moonsilver"), s!("skysilver"), s!("starmetal")];
        let t: i64 = nano_time();
        let s: Arr<i64> = cs.parallel().map(|c: &Arr<i32>| {
            let k: Ref<Chunk> = Chunk::new(c[0], c[1]);
            tl.get().generate(&k);
            let o: Arr<i64> = Arr::<i64>::new(45);
            let has: Arr<bool> = Arr::<bool>::new(15);
            for i in 0..Blocks::VOX {
                let id: i32 = k.T.get()[i] as i32 & 255;
                let mut q: i32 = -1;
                if id < Blocks::COAL { continue; }
                for j in 0..15 {
                    if ids[j] == id { q = j; }
                }
                if q < 0 { continue; }
                o.add(q, 1);
                has.set(q, true);
                let y: i32 = i & Blocks::H - 1;
                if y > 0 && y < Blocks::H - 1 && (Blocks::st().KIND[k.T.get()[i + 1] as i32 & 255] as i32 != Blocks::K_SMOOTH as i32
                    || Blocks::st().KIND[k.T.get()[i - 1] as i32 & 255] as i32 != Blocks::K_SMOOTH as i32) { o.add(15 + q, 1); }
            }
            for j in 0..15 {
                if has[j] { o.add(30 + j, 1); }
            }
            return o.clone();
        }).reduce(Arr::<i64>::new(45), |p: &Arr<i64>, q: &Arr<i64>| {
            let o: Arr<i64> = Arr::<i64>::new(45);
            for i in 0..45 { o.set(i, p[i] + q[i]); }
            return o.clone();
        });
        print!("{}", say!(&s!("700 chunks in %.0f ms; per chunk: total, in the open, share of chunks that have it%n"), (nano_time() - t) as f64 / 1e6));
        for j in 0..15 {
            print!("{}", say!(&s!("  %-10s %6.1f %6.2f %4.0f%%%s"), n[j].clone(), s[j] as f64 / 700., s[15 + j] as f64 / 700., s[30 + j] as f64 / 7.,
                if j % 3 == 2 { s!("\n") } else { s!("  |") }));
        }
        let g: Ref<Gen> = tl.get();
        let mut c: i32 = 0;
        let b: Text = Text::new();
        for x in (-3000..3000).step_by(60) {
            for z in (-3000..3000).step_by(60) {
                let q: Arr<f64> = g.craters.near((x + 30) as f64, (z + 30) as f64, 0.);
                if !q.is_null() && q[0] >= x as f64 && q[0] < (x + 60) as f64 && q[1] >= z as f64 && q[1] < (z + 60) as f64 {
                    if rt::num::inc(&mut c) < 6 { b.append(&say!(&s!("  %.0f,%.0f r%.0f"), q[0], q[1], q[2])); }
                }
            }
        }
        println!("{}", &cat!(c, " craters found in 6 x 6 km:", b));
    }
}

