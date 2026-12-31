#[allow(unused_imports)]
use crate::prelude::*;

/// Looks for the summits that have something on top: SummitTest [seed] [cells across].
#[derive(Default)]
#[repr(C)]
pub struct SummitTest {}
impl rt::Obj for SummitTest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 460, name: "hp.SummitTest", above: &[] };
}
#[allow(dead_code)]
impl SummitTest {
    pub fn new() -> Ref<SummitTest> {
        let it = Ref::<SummitTest>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn main(a: &Arr<Str>) {
        let seed: i32 = if a.len() > 0 { parse_int(&a[0].clone()) } else { 1337 };
        let n: i32 = if a.len() > 1 { parse_int(&a[1].clone()) } else { 8 };
        List::of_arr(&Lands::values()).parallel().for_each(|&l: &Lands| {
            let g: Ref<Gen> = Gen::new(&gen_::Shared::new_2(seed, l));
            let k: Arr<i32> = Arr::<i32>::new(3);
            let mut hi: f64 = 0.;
            let mut slow: f64 = 0.;
            let mut all: i32 = 0;
            let mut first: Str = s!("");
            for j in -n / 2..n / 2 {
                for i in -n / 2..n / 2 {
                    let t: i64 = nano_time();
                    let s: Ref<summit::Site> = Summit::find(&g, i, j);
                    if s.is_null() {
                        slow = max(slow, (nano_time() - t) as f64 / 1e6);
                        continue;
                    }
                    Summit::new_3(&g, &s, &gen_::Feature::new());
                    slow = max(slow, (nano_time() - t) as f64 / 1e6);
                    all += 1;
                    k.add(s.type_.get().ordinal(), 1);
                    hi = max(hi, s.y.get() as f64);
                    if all <= 4 {
                        first = cat!(first, cat!("  ", s.name.get(), " ", s.type_.get(), " ", s.x.get(), " ", s.y.get(), " ", s.z.get()));
                    }
                }
            }
            let km: f64 = (n * Summit::CELL) as f64 / 1000.;
            print!("{}", say!(&s!("%s: %d summits on %.0f x %.0f km (%d lairs, %d forges, %d sages), highest %.0f, slowest %.0f ms%s%n"), l.title, all, km, km,
                k[0], k[1], k[2], hi, slow, first));
        });
    }
    pub fn all(g: &Ref<Game>, x: f64, z: f64, r: f64) -> List<Ref<Summit>> {
        let q: Ref<Gen> = g.world.peek().gen_();
        let C: i32 = Summit::CELL;
        let i0: i32 = ((x - r) / C as f64).floor() as i32;
        let i1: i32 = ((x + r) / C as f64).floor() as i32;
        let j0: i32 = ((z - r) / C as f64).floor() as i32;
        let j1: i32 = ((z + r) / C as f64).floor() as i32;
        let w: i32 = i1 - i0 + 1;
        List::range(0, w * (j1 - j0 + 1)).parallel().map(|&k: &i32| q.feature(7, i0 + k % w, j0
            + k / w)).filter(|a0: &Ref<gen_::Feature>| !Any::of(a0.clone()).is_null()).map(|f: &Ref<gen_::Feature>| f.summit.get())
    }
    pub fn find(g: &Ref<Game>, kind: i32, x: f64, z: f64) -> Ref<Summit> {
        let mut b: Ref<Summit> = Ref::NULL;
        let mut best: f64 = 1e18;
        {
            let mut r: f64 = 2500.;
            while b.is_null() && r < 30000. {
                for s in SummitTest::all(g, x, z, r).iter() {
                    let d: f64 = hypot(s.site.x.get() as f64 - x, s.site.z.get() as f64 - z);
                    if s.site.type_.get().ordinal() == kind && d < best {
                        best = d;
                        b = s.clone();
                    }
                }
                r *= 2.;
            }
        }
        b
    }
    pub fn prompt(g: &Ref<Game>, p: &Arr<i32>) -> Str { g.heights.use_(p[0], p[1], p[2]) }
    pub fn use_(g: &Ref<Game>, p: &Arr<i32>) -> bool { g.heights.used(p[0], p[1], p[2]) }
}

