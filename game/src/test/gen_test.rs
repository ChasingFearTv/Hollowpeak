#[allow(unused_imports)]
use crate::prelude::*;

#[derive(Default)]
#[repr(C)]
pub struct GenTest {}
impl rt::Obj for GenTest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 474, name: "GenTest", above: &[] };
}
#[allow(dead_code)]
impl GenTest {
    pub fn new() -> Ref<GenTest> {
        let it = Ref::<GenTest>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn main(a: &Arr<Str>) {
        let seed: i32 = if a.len() > 0 { parse_int(&a[0].clone()) } else { 1337 };
        let sh: Ref<gen_::Shared> = gen_::Shared::new(seed);
        let g: Ref<Gen> = Gen::new(&sh);
        let mut t: i64 = nano_time();
        let sp: Arr<f64> = g.find_spawn();
        print!("{}", say!(&s!("spawn %s in %.0f ms%n"), cat!(&sp), (nano_time() - t) as f64 / 1e6));
        // climate map 6000x6000 at 1/6
        let W: i32 = 1000;
        let im: Board = Board::new(W, W);
        let tl: Local<Ref<Gen>> = Local::with({
            let sh = sh.clone();
            fun!(move || Gen::new(&sh))
        });
        let hs: Arr<f64> = Arr::<f64>::new(W * W);
        let cnt: Arr<i32> = Arr::<i32>::new(Gen::st().BIOMES.len());
        let surface: Arr<i32> = Arr::<i32>::new(cnt.len());
        let water: Arr<i32> = Arr::<i32>::new(4);
        let flat: Arr<i64> = Arr::<i64>::new(4);
        let mx: Arr<f64> = arr![0.];
        List::range(0, W).parallel().for_each(|&j: &i32| {
            let q: Ref<Gen> = tl.get();
            let o: Ref<gen_::Col> = gen_::Col::new();
            for i in 0_i32..W {
                q.column(((i - W / 2) * 6) as f64 + sp[0], ((j - W / 2) * 6) as f64 + sp[1], &o);
                hs.set(i + j * W, o.h.get());
                let mut r: i32 = o.r.get() as i32;
                let mut gg: i32 = o.g.get() as i32;
                let mut b: i32 = o.b.get() as i32;
                if o.bio.get() == 4 {
                    r = 236;
                    gg = 208;
                    b = 150;
                }
                if o.bio.get() == 17 {
                    r = 200;
                    gg = 110;
                    b = 70;
                }
                if o.bio.get() == 7 {
                    r = 232;
                    gg = 240;
                    b = 250;
                }
                if o.h.get() > 146. + o.T.get() * 28. {
                    r = GenTest::g8(245);
                    gg = 248;
                    b = 255;
                }
                if o.wl.get() > 0. {
                    r = 60;
                    gg = 150;
                    b = 210;
                } else if o.h.get() < Blocks::SEA as f64 {
                    let k: f64 = 1. - (Blocks::SEA as f64 - o.h.get()) * 0.02;
                    r = (58. * k) as i32;
                    gg = (140. * k) as i32;
                    b = (178. * k) as i32;
                }
                let s: f64 = if i > 0 { max(0.5, min(1.4, 1. + (hs[i - 1 + j * W] - o.h.get()) * -0.05)) } else { 1. };
                im.set_rgb(i, j, GenTest::c(r as f64 * s) << 16 | GenTest::c(gg as f64 * s) << 8 | GenTest::c(b as f64 * s));
                {
                    let _in = rt::threads::lock_of(cnt.ref_id()).enter(); if o.wl.get() > 0. { water.add(3, 1); }
                    cnt.add(o.bio.get(), 1);
                    surface.add(if o.h.get() < Blocks::SEA as f64 { 10 } else if o.mm.get() > 0.45 { 9 } else { o.surface_bio.get() }, 1);
                    if o.h.get() < Blocks::SEA as f64 { water.add(1, 1); } else if o.mm.get() > 0.45 { water.add(0, 1); }
                    if o.mm.get() > 0.02 { water.add(2, 1); }
                    if i > 0 && o.h.get() >= Blocks::SEA as f64 {
                        let sl: f64 = (hs[i - 1 + j * W] - o.h.get()).abs() / 6.;
                        flat.add(if sl < 0.05 { 0 } else if sl < 0.15 { 1 } else if sl < 0.4 { 2 } else { 3 }, 1);
                    }
                    mx.set(0, max(mx[0], o.h.get()));
                }
            }
        });
        let sb: Text = Text::new();
        for i in 0..cnt.len() {
            if cnt[i] + surface[i] > 0 {
                sb.append(&Gen::st().BIOMES[i].clone()).append(&(' ' as u16)).append(&(round(cnt[i] as f64 * 1000. / (W * W) as f64) as f64 / 10.)).append(&s!("% climate, ")).append(&(round(surface[i] as f64 * 1000. / (W * W) as f64) as f64 / 10.)).append(&s!("% surface  "));
            }
        }
        let all: f64 = (flat[0] + flat[1] + flat[2] + flat[3]) as f64;
        println!("{}", &sb.to_str());
        print!("{}", say!(&s!("rivers and lakes %.1f%%  sea"), water[3] as f64 * 100. / (W * W) as f64));
        print!("{}", say!(&s!(" %.1f%%  peaks %.1f%%  any mountain %.1f%%  max height %.0f  land: flat %.0f%%, gentle %.0f%%, hilly %.0f%%, steep %.0f%%%n"),
            water[1] as f64 * 100. / (W * W) as f64, water[0] as f64 * 100. / (W * W) as f64, water[2] as f64 * 100. / (W * W) as f64, mx[0],
            (flat[0] * 100) as f64 / all, (flat[1] * 100) as f64 / all, (flat[2] * 100) as f64 / all, (flat[3] * 100) as f64 / all));
        let mut vil: i32 = 0;
        for i in -5..5 {
            for j in -5..5 {
                let v: Ref<town::Site> = g.site(i, j);
                if !v.is_null() {
                    vil += 1;
                    let x: i32 = ((v.x.get() as f64 - sp[0]) / 6. + (W / 2) as f64) as i32;
                    let z: i32 = ((v.z.get() as f64 - sp[1]) / 6. + (W / 2) as f64) as i32;
                    for k in -4..=4 {
                        for l in -4..=4 {
                            if x + k >= 0 && z + l >= 0 && x + k < W && z + l < W { im.set_rgb(x + k, z + l, 0xff2020); }
                        }
                    }
                }
            }
        }
        println!("{}", &cat!("villages in 9000x9000: ", vil));
        for k in -6..=6 {
            im.set_rgb(W / 2 + k, W / 2, 0xff00ff);
            im.set_rgb(W / 2, W / 2 + k, 0xff00ff);
        }
        &im.save(&Path::of(&rt::text::setting_or(&s!("gen.shots"), &s!("shots"))).resolve(&s!("map.png")));
        if a.len() > 1 { return; }
        // chunks, warm then timed
        let R: i32 = 10;
        let cx: i32 = floor_div(sp[0] as i32, Blocks::CS);
        let cz: i32 = floor_div(sp[1] as i32, Blocks::CS);
        List::range(0, 200).parallel().for_each(|&i: &i32| {
            let c: Ref<Chunk> = Chunk::new(900 + i % 20, 900 + i / 20);
            tl.get().generate(&c);
        });
        let m: Map<i64, Ref<Chunk>> = Map::new();
        t = nano_time();
        let n: i32 = (2 * R + 1) * (2 * R + 1);
        List::range(0, n).parallel().for_each(|&i: &i32| {
            let c: Ref<Chunk> = Chunk::new(cx - R + i % (2 * R + 1), cz - R + i / (2 * R + 1));
            tl.get().generate(&c);
            m.put_quiet(Chunk::key(c.cx.get(), c.cz.get()), c.clone());
        });
        print!("{}", say!(&cat!("%d chunks (32x32x", Blocks::H, ") in %.0f ms = %.0f chunks/s%n"), n, (nano_time() - t) as f64 / 1e6,
            n as f64 / ((nano_time() - t) as f64 / 1e9)));
        // cross-section through spawn, pointing along the best mountain axis
        let L: i32 = (2 * R + 1) * Blocks::CS;
        let cs: Board = Board::new(L, Blocks::H * 2 + 4);
        for pass in 0..2 {
            for i in 0..L {
                let wx: i32 = if pass == 0 { (cx - R) * Blocks::CS + i } else { sp[0] as i32 };
                let wz: i32 = if pass == 0 { sp[1] as i32 } else { (cz - R) * Blocks::CS + i };
                let c: Ref<Chunk> = m.get(&Chunk::key(floor_div(wx, Blocks::CS), floor_div(wz, Blocks::CS)));
                for y in 0..Blocks::H {
                    let v: i32 = c.t()[Chunk::idx(floor_mod(wx, Blocks::CS), y, floor_mod(wz, Blocks::CS))] as i32 & 0xffff;
                    let id: i32 = v & 255;
                    let mut col: i32 = if id == 0 { 0x9fd0f0 } else { 0 };
                    if id != 0 {
                        let q: Arr<i32> = Blocks::st().MAT[id].clone();
                        let k: Arr<f32> = Blocks::st().CRYSTAL[id].clone();
                        col = if !k.is_null() { (k[0] as i32) << 16 | (k[1] as i32) << 8 | k[2] as i32 } else if !q.is_null() { q[0] << 16 | q[1] << 8 | q[2] } else { 0xffffff };
                        if id == Blocks::GRASS { col = 0x6fbf3e; }
                    }
                    if id == 0 && y < Blocks::SEA + 4 { col = 0x182030; }
                    cs.set_rgb(i, (pass + 1) * (Blocks::H + 2) - 3 - y + pass * 0, col);
                }
            }
        }
        &cs.save(&Path::of(&rt::text::setting_or(&s!("gen.shots"), &s!("shots"))).resolve(&s!("section.png")));
    }
    pub fn g8(v: i32) -> i32 { v }
    pub fn c(v: f64) -> i32 { if v < 0. { 0 } else if v > 255. { 255 } else { v as i32 } }
}

