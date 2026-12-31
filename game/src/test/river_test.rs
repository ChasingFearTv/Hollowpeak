#[allow(unused_imports)]
use crate::prelude::*;

/// Checks fresh water: it never climbs, it is always held by banks, and neighbouring levels only differ at waterfalls.
#[derive(Default)]
#[repr(C)]
pub struct RiverTest {}
impl rt::Obj for RiverTest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 475, name: "hp.RiverTest", above: &[] };
}
#[allow(dead_code)]
impl RiverTest {
    pub fn new() -> Ref<RiverTest> {
        let it = Ref::<RiverTest>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn main(a: &Arr<Str>) {
        let seed: i32 = if a.len() > 0 { parse_int(&a[0].clone()) } else { 1337 };
        let sh: Ref<gen_::Shared> = gen_::Shared::new(seed);
        let g: Ref<Gen> = Gen::new(&sh);
        let all: List<List<Ref<rivers::Seg>>> = g.rivers.rivers_near(0., 0., 3000.);
        let mut up: i32 = 0;
        let mut falls: i32 = 0;
        let mut sea: i32 = 0;
        let mut total: f64 = 0.;
        let mut worst: f64 = 0.;
        let mut longest: f64 = 0.;
        let mut high: f64 = 0.;
        let mut spot: Ref<rivers::Seg> = Ref::NULL;
        let mut big: Ref<rivers::Seg> = Ref::NULL;
        let mut wide: Ref<rivers::Seg> = Ref::NULL;
        let mut lakes: i32 = 0;
        for r in all.look() {
            let mut l: f64 = 1e9;
            let mut len: f64 = 0.;
            let mut last: Ref<rivers::Seg> = Ref::NULL;
            for s in r.look() {
                if s.lake.get() {
                    lakes += 1;
                    if big.is_null() || s.w.get() > big.w.get() { big = s.clone(); }
                    continue;
                }
                let top: f64 = (if s.up.get() > 0. { s.up.get() } else { s.l0.get() }) as f64;
                if top > l + 0.02 {
                    up += 1;
                    worst = max(worst, top - l);
                }
                if s.l1.get() as f64 > s.l0.get() as f64 + 0.001 { up += 1; }
                if s.up.get() > 0. {
                    falls += 1;
                    high = max(high, (s.up.get() - s.l0.get()) as f64);
                    if spot.is_null() || (s.up.get() - s.l0.get()) * s.w.get() > (spot.up.get() - spot.l0.get()) * spot.w.get() { spot = s.clone(); }
                }
                if wide.is_null() || s.w.get() > wide.w.get() { wide = s.clone(); }
                l = s.l1.get() as f64;
                len += hypot((s.x1.get() - s.x0.get()) as f64, (s.z1.get() - s.z0.get()) as f64);
                last = s.clone();
            }
            total += len;
            longest = max(longest, len);
            if !last.is_null() && last.l1.get() as f64 <= Rivers::SEALEVEL + 0.3 { sea += 1; }
        }
        print!("{}", say!(&s!("%d rivers, %.1f km together, longest %.0f m, %d reach the sea, %d lakes and springs, %d waterfalls up to %.1f m%n"), all.size(),
            total / 1000., longest, sea, lakes, falls, high));
        print!("{}", say!(&s!("places water climbs: %d (worst %.2f m)%n"), up, worst));
        if !spot.is_null() {
            print!("{}", say!(&s!("biggest fall at %.0f %.0f (%.1f to %.1f, half width %.1f, facing %.2f %.2f)  biggest lake %.0f %.0f r %.0f level %.1f  widest %.0f %.0f w %.1f level %.1f%n"), spot.x0.get(), spot.z0.get(), spot.up.get(), spot.l0.get(), spot.w.get(), spot.x1.get() - spot.x0.get(), spot.z1.get() - spot.z0.get(), big.x0.get(), big.z0.get(), big.w.get(), big.l0.get(), wide.x0.get(), wide.z0.get(), wide.w.get(), wide.l0.get()));
        }
        let fs: List<Ref<rivers::Seg>> = List::new();
        for r in all.look() {
            for q in r.iter() {
                if q.up.get() > 0. { fs.add(q.clone()); }
            }
        }
        fs.sort(|x: &Ref<rivers::Seg>, y: &Ref<rivers::Seg>| compare(((y.up.get() - y.l0.get()) * (1. + y.w.get())) as f64, ((x.up.get() - x.l0.get()) * (1.
            + x.w.get())) as f64));
        let sb: Text = Text::of(&s!("falls:"));
        {
            let mut i: i32 = 0;
            while i < min(8, fs.size()) {
                let q: Ref<rivers::Seg> = fs.get(i);
                let L: f64 = hypot((q.x1.get() - q.x0.get()) as f64, (q.z1.get() - q.z0.get()) as f64);
                sb.append(&say!(&s!("  %.0f,%.0f,%.0f h%.0f w%.0f d%.1f/%.1f"), q.x0.get(), q.up.get(), q.z0.get(), q.up.get() - q.l0.get(), q.w.get() * 2.,
                    (q.x1.get() - q.x0.get()) as f64 / L, (q.z1.get() - q.z0.get()) as f64 / L));
                i += 1;
            }
        }
        println!("{}", &sb.to_str());
        let by: Arr<i32> = Arr::<i32>::new(7);
        let lim: Arr<f64> = arr![2.5, 6., 12., 20., 35., 55., 999.];
        for q in fs.look() {
            let mut i: i32 = 0;
            while (q.up.get() - q.l0.get()) as f64 > lim[i] { i += 1; }
            by.add(i, 1);
        }
        print!("{}", say!(&s!("falls by height: under 2.5 m %d, to 6 m %d, to 12 m %d, to 20 m %d, to 35 m %d, to 55 m %d, taller %d%n"), by[0], by[1], by[2],
            by[3], by[4], by[5], by[6]));
        // voxel check on chunks that rivers cross
        let cs: Set<i64> = Set::linked();
        let rnd: Random = Random::new(5);
        let segs: List<Ref<rivers::Seg>> = List::new();
        for r in all.look() { segs.add_all(r); }
        segs.shuffle(&rnd);
        for s in segs.look() {
            if cs.size() >= 260 { break; }
            cs.add(Chunk::key(((s.x0.get() / Blocks::CS as f32) as f64).floor() as i32, ((s.z0.get() / Blocks::CS as f32) as f64).floor() as i32));
        }
        let tg: Local<Ref<Gen>> = Local::with({
            let sh = sh.clone();
            fun!(move || Gen::new(&sh))
        });
        let res: Arr<Arr<i32>> = cs.to_list().parallel().map(|&k: &i64| {
            let k = Some(k);
            RiverTest::check(&tg.get(), (k.unwrap_or_else(|| rt::shared::null()) >> 32) as i32, k.unwrap_or_else(|| rt::shared::null()) as i32)
        }).to_arr();
        let t: Arr<i32> = Arr::<i32>::new(8);
        for r in res.slice() {
            for i in 0..5 { t.add(i, r[i]); }
            if r[2] + r[3] + r[1] > 0 && t.inc(5) < 8 {
                print!("{}", say!(&s!("  chunk at %d %d: %d open sides, %d steps, %d hanging, e.g. %d %d %d%n"), r[5], r[6], r[1], r[2], r[3], r[7], r[8],
                    r[9]));
            }
        }
        print!("{}", say!(&s!("%d chunks, %d water columns: %d open sides, %d steps without a fall, %d hanging in the air%n"), cs.size(), t[0], t[1], t[2],
            t[3]));
    }
    /// water columns, sides open to the air, level steps, water over air, then chunk place and an example.
    pub fn check(g: &Ref<Gen>, cx: i32, cz: i32) -> Arr<i32> {
        let c: Ref<Chunk> = Chunk::new(cx, cz);
        g.generate(&c);
        let o: Arr<i32> = Arr::<i32>::new(10);
        o.set(5, cx * Blocks::CS);
        o.set(6, cz * Blocks::CS);
        let k: Ref<gen_::Col> = gen_::Col::new();
        for z in 1_i32..Blocks::CS - 1 {
            for x in 1_i32..Blocks::CS - 1 {
                let i: i32 = x + z * Blocks::CS;
                if c.level[i] as i32 <= 0 { continue; }
                let l: f64 = c.level[i] as f64 / 64.;
                if l < Blocks::SEA as f64 { continue; }
                o.add(0, 1);
                let y: i32 = l.ceil() as i32 - 1;
                let mut fall: bool = c.t()[i * Blocks::H + y + 1] as i32 & 255 == Blocks::WATER;
                g.column((cx * Blocks::CS + x) as f64 + 0.5, (cz * Blocks::CS + z) as f64 + 0.5, &k);
                fall |= k.fall.get() > 0.;
                let mut q: i32 = y;
                while q > 0 && c.t()[i * Blocks::H + q] as i32 & 255 == Blocks::WATER { q -= 1; }
                if Blocks::st().KIND[c.t()[i * Blocks::H + q] as i32 & 255] as i32 == Blocks::K_AIR as i32 {
                    o.add(3, 1);
                    o.set(7, o[5] + x);
                    o.set(8, q);
                    o.set(9, o[6] + z);
                }
                for d in 0_i32..4 {
                    let n: i32 = i + (if d == 0 { 1 } else if d == 1 { -1 } else if d == 2 { Blocks::CS } else { -Blocks::CS });
                    if c.level[n] as i32 > 0 {
                        let dl: f64 = c.level[n] as f64 / 64. - l;
                        g.column((cx * Blocks::CS + n % Blocks::CS) as f64 + 0.5, (cz * Blocks::CS + n / Blocks::CS) as f64 + 0.5, &k);
                        if dl > 0.9 && k.fall.get() <= 0. && !fall {
                            let kk: f64 = c.level[n] as f64 / 64.;
                            let mut near: bool = false;
                            {
                                let mut m: i32 = 0;
                                while m < c.falls.peek().len() {
                                    near |= hypot((c.falls.peek()[m] - o[5] as f32 - x as f32) as f64, (c.falls.peek()[m
                                        + 1] - o[6] as f32 - z as f32) as f64) < (c.falls.peek()[m + 4] + 3.) as f64;
                                    m += Chunk::FALL;
                                }
                            }
                            if !near {
                                o.add(2, 1);
                                o.set(7, o[5] + x);
                                o.set(8, y);
                                o.set(9, o[6] + z);
                            }
                        }
                        continue;
                    }
                    if fall { continue; }
                    let mut top: f64 = RiverTest::surf(&c, n);
                    if Blocks::st().CUBIC.get() {
                        let nb: i32 = Blocks::st().KIND[c.t()[n * Blocks::H + y] as i32 & 255] as i32;
                        if nb == Blocks::K_AIR as i32 || nb == Blocks::K_PLANT as i32 || nb == Blocks::K_LEAF as i32 { top = min(top,
                            y as f64); } else { top = max(top, (y + 1) as f64); }
                    }
                    let mut lip: bool = false;
                    {
                        let mut m: i32 = 0;
                        while m < c.falls.peek().len() {
                            lip |= c.falls.peek()[m + 7] == 1. && (c.falls.peek()[m + 5] as f64 - l).abs() < 0.1
                                && hypot((c.falls.peek()[m] - o[5] as f32 - x as f32) as f64, (c.falls.peek()[m
                                + 1] - o[6] as f32 - z as f32) as f64) < (c.falls.peek()[m + 4] + 5.) as f64;
                            m += Chunk::FALL;
                        }
                    }
                    // a brook leaving its isle
                    if !lip && top < l - 0.02 {
                        g.column((cx * Blocks::CS + n % Blocks::CS) as f64 + 0.5, (cz * Blocks::CS + n / Blocks::CS) as f64 + 0.5, &k);
                        print!("{}", say!(&s!("   open: water %.2f beside ground %.2f; there h %.2f wl %.2f fall %.2f edge %.2f mm %.2f bio %d, chasms %d, in chunk %d %d%n"), l, top, k.h.get(), k.wl.get(), k.fall.get(), k.edge.get(), k.mm.get(), k.bio.get(), g.chasms_near((cx * Blocks::CS + n % Blocks::CS) as f64, (cz * Blocks::CS + n / Blocks::CS) as f64, 64.).size(), n % Blocks::CS, n / Blocks::CS));
                        o.add(1, 1);
                        o.set(7, o[5] + x);
                        o.set(8, y);
                        o.set(9, o[6] + z);
                    }
                }
            }
        }
        o
    }
    /// Height of the smooth ground in a column.
    pub fn surf(c: &Ref<Chunk>, i: i32) -> f64 {
        let mut y: i32 = Blocks::H - 2;
        while y > 0 && Blocks::st().KIND[c.t()[i * Blocks::H + y] as i32 & 255] as i32 != Blocks::K_SMOOTH as i32 { y -= 1; }
        let a: f64 = max(1, c.d()[i * Blocks::H + y] as i32) as f64;
        let b: f64 = min(-1, c.d()[i * Blocks::H + y + 1] as i32) as f64;
        y as f64 + 0.5 + a / (a - b)
    }
}

