#[allow(unused_imports)]
use crate::prelude::*;

/// Lists floating isles and checks them: ./run-test.sh hp.IsleTest seed
#[derive(Default)]
#[repr(C)]
pub struct IsleTest {}
impl rt::Obj for IsleTest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 477, name: "hp.IsleTest", above: &[] };
}
#[allow(dead_code)]
impl IsleTest {
    pub fn new() -> Ref<IsleTest> {
        let it = Ref::<IsleTest>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn main(a: &Arr<Str>) {
        let seed: i32 = if a.len() > 0 { parse_int(&a[0].clone()) } else { 1337 };
        let sh: Ref<gen_::Shared> = gen_::Shared::new(seed);
        let g: Ref<Gen> = Gen::new(&sh);
        let t0: i64 = nano_time();
        let l: List<Ref<isles::Isle>> = g.isles.near(0., 0., 3000.);
        let kinds: Arr<i32> = Arr::<i32>::new(4);
        let mut brooks: i32 = 0;
        let mut pools: i32 = 0;
        let mut winds: i32 = 0;
        let mut trees: i32 = 0;
        let size: Arr<f64> = Arr::<f64>::new(l.size());
        let mut k: i32 = 0;
        for s in l.look() {
            kinds.add(s.kind.get(), 1);
            if s.brook.get() { brooks += 1; }
            if s.brook.get() && s.pool_r.get() > 0. { pools += 1; }
            if s.ug.get() > 0. { winds += 1; }
            trees += s.trees.size();
            size.set(rt::num::inc(&mut k), s.R.get());
        }
        size.sort();
        print!("{}", say!(&s!("%d isles within 3 km in %.0f ms: plain %d, crag %d, split %d, ruin %d; %d brooks (%d with their own pool), %d with rising wind, %d trees; radius %.0f / %.0f / %.0f%n"), l.size(), (nano_time() - t0) as f64 / 1e6, kinds[0], kinds[1], kinds[2], kinds[3], brooks, pools, winds, trees, size[0], size[k / 2], size[k - 1]));
        l.sort(|p: &Ref<isles::Isle>, q: &Ref<isles::Isle>| compare(q.R.get(), p.R.get()));
        for i in 0..12 {
            let s: Ref<isles::Isle> = l.get(i);
            print!("{}", say!(&s!("  %d,%d,%d R%.0f kind %d %s%s%s"), s.x.get() as i32, s.y.get() as i32, s.z.get() as i32, s.R.get(), s.kind.get(),
                Gen::st().BIOMES[s.bio.get()].clone(), if s.brook.get() { say!(&s!(" brook at %.0f,%.0f to %.0f"), s.lx.get(), s.lz.get(),
                s.land.get()) } else { s!("") }, if i % 2 == 1 { s!("\n") } else { s!(" |") }));
        }
        // chunks through the ten largest: solid share, water that hangs over air away from the lip, time
        let t1: i64 = nano_time();
        let r: Arr<i32> = Arr::<i32>::new(4);
        let cs: List<Arr<i32>> = List::new();
        {
            let mut i: i32 = 0;
            while i < min(16, l.size()) {
                let s: Ref<isles::Isle> = l.get(i);
                let n: i32 = (s.R.get() / 32.) as i32 + 1;
                for x in -n..=n {
                    for z in -n..=n { cs.add(arr![(s.x.get() as i32 >> 5) + x, (s.z.get() as i32 >> 5) + z]); }
                }
                i += 1;
            }
        }
        let tl: Local<Ref<Gen>> = Local::with({
            let sh = sh.clone();
            fun!(move || Gen::new(&sh))
        });
        let sum: Arr<i32> = cs.parallel().map(|c: &Arr<i32>| {
            let ck: Ref<Chunk> = Chunk::new(c[0], c[1]);
            let q: Ref<Gen> = tl.get();
            q.generate(&ck);
            let o: Arr<i32> = Arr::<i32>::new(4);
            for i in 0..Blocks::CS * Blocks::CS {
                let lv: i32 = ck.level[i] as i32;
                for y in Blocks::SEA + 40..Blocks::H - 2 {
                    let t: i32 = ck.T.get()[i * Blocks::H + y] as i32 & 255;
                    if t == Blocks::SKYSILVER { o.add(0, 1); }
                    if t == Blocks::WATER && ck.T.get()[i * Blocks::H + y - 1] as i32 & 255 == Blocks::AIR && lv > 0 { o.add(1, 1); }
                    if Blocks::smooth(ck.T.get()[i * Blocks::H + y] as i32) && ck.D.get()[i * Blocks::H + y] as i32 <= 0 { o.add(2, 1); }
                }
            }
            return o.clone();
        }).reduce(Arr::<i32>::new(4), |p: &Arr<i32>, q: &Arr<i32>| {
            let sum4: Arr<i32> = Arr::<i32>::new(4);
            for i in 0..4 { sum4.set(i, p[i] + q[i]); }
            return sum4.clone();
        });
        print!("{}", say!(&s!("%d chunks in %.0f ms; skysilver %d, water over air %d, solid without density %d%n"), cs.size(), (nano_time() - t1) as f64 / 1e6,
            sum[0], sum[1], sum[2]));
        if sum[1] != 0 || sum[2] != 0 { Ex::text(ExKind::Error, &cat!(s!("Unsupported water or missing natural density"))).throw(); }
    }
}

