#[allow(unused_imports)]
use crate::prelude::*;

/// Pictures somebody painted and dropped into a folder (-Dengine.art, otherwise art): found by name, cleaned up and brought into the shape the engine needs.
/// File names are matched without
/// regard to case, spaces, dashes and a "(1)" at the end. PNG and JPEG.
pub struct Pictures;
/// What all of `Pictures` share.
#[derive(Default)]
pub struct PicturesStatics {
    pub dir: Var<Path>,
    pub KEYS: Fin<Map<Str, Str>>,
}
static PICTURES_STATICS: rt::shared::Statics<PicturesStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Pictures {
    #[inline]
    pub fn st() -> &'static PicturesStatics { PICTURES_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PicturesStatics) {
        st.dir.set(Pictures::find());
        Fin::init(&st.KEYS, Map::new());
    }
    /// A packaged game that still lies in the folder it was made in (folder/dist/name/app) looks into folder/art itself, so that new pictures show without
    /// making the package again.
    pub fn find() -> Path {
        let p: Path = Path::of(&rt::text::setting_or(&s!("engine.art"), &s!("art"))).to_absolute_path().normalize();
        let q: Path = p.get_parent();
        if !q.is_null() && q.ends_with(&s!("app")) && q.get_name_count() > 3 && q.get_parent().get_parent().ends_with(&s!("dist")) {
            let own: Path = q.get_parent().get_parent().resolve_sibling(&s!("art"));
            if Files::is_directory(&own) { return own; }
        }
        p
    }
    pub fn key(s: &Str) -> Str {
        let mut k: Str = Pictures::st().KEYS.get(s);
        if k.is_null() {
            Pictures::st().KEYS.put_quiet(s.clone(), { k = Pictures::plain(s); k.clone() });
        }
        k
    }
    pub fn plain(s: &Str) -> Str {
        s.to_lower_case().replace_all(&s!("\\.(png|jpe?g)$"), &s!("")).replace_all(&s!("\\s*\\(\\d+\\)$"), &s!("")).replace_all(&s!("[^a-z0-9]"), &s!(""))
    }
    /// All pictures in these folders by key; an earlier folder wins.
    pub fn list(subs: &Arr<Str>) -> Map<Str, Path> {
        let m: Map<Str, Path> = Map::sorted();
        for s in subs.slice() {
            let d: Path = Pictures::st().dir.peek().resolve(s);
            if !Files::is_directory(&d) { continue; }
            {
                let end = attempt(|| -> Flow<()> {
                    let q: List<Path> = Files::walk(&d, 3);
                    let end = attempt(|| -> Flow<()> {
                        for p in q.sorted().iter() {
                            if Files::is_regular_file(&p) {
                                if p.to_str().to_lower_case().matches(&s!(".*\\.(png|jpe?g)")) { m.put_if_absent(Pictures::key(&p.get_file_name().to_str()),
                                    p.clone()); } else if p.to_str().to_lower_case().matches(&s!(".*\\.(webp|gif|bmp|avif|tiff?)")) { Log::info(&cat!("picture not read, save it as PNG: ", p)); }
                            }
                        }
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    #[allow(unreachable_code)] Flow::On
                });
                match end {
                    Ok(Flow::On) => {}
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(e) if e.is(Catch::Io) => { Log::error(&cat!("pictures in ", d), &e); }
                    Err(e) => e.throw(),
                }
            }
        }
        m
    }
    pub fn load(f: &Path) -> Ref<Img> {
        match std::fs::read(f.real()).map_err(|e| e.to_string()).and_then(|b| pic::read(&b).map_err(|e| e.into())) {
            Ok(p) => {
                let q: Vec<i32> = if p.grey {
                    p.px.chunks_exact(4).map(|c| {
                        let v = pic::grey(c[0]); (c[3] as i32) << 24 | v << 16 | v << 8 | v
                    }).collect()
                } else {
                    p.px.chunks_exact(4).map(|c| (c[3] as i32) << 24 | (c[0] as i32) << 16 | (c[1] as i32) << 8 | c[2] as i32).collect()
                }; Img::new_3(p.w as i32, p.h as i32, &Arr::from_vec(q))
            }
            Err(e) => { Log::error(&cat!("picture ", f, ": ", &*e), &Ex::NULL); Ref::NULL }
        }
    }
    pub fn near(a: i32, b: i32, t: i32) -> bool {
        ((a >> 16 & 255) - (b >> 16 & 255)).abs() <= t && ((a >> 8 & 255) - (b >> 8 & 255)).abs() <= t && ((a & 255) - (b & 255)).abs() <= t
    }
    pub fn grey(c: i32) -> bool {
        let r: i32 = c >> 16 & 255;
        let g: i32 = c >> 8 & 255;
        let b: i32 = c & 255;
        max(r, max(g, b)) - min(r, min(g, b)) < 14
    }
    /// Takes away a plain background, or a painted chequerboard that was meant to be clear. A picture that is clear already, or whose border is full of
    /// detail, stays as it is.
    pub fn clear(a: &Ref<Img>) -> Ref<Img> {
        let mut n: i32 = 0;
        let w: i32 = a.w.get();
        let h: i32 = a.h.get();
        for c in a.p.iter() {
            if ((c as u32 >> 24) as i32) < 16 { n += 1; }
        }
        if n > a.p.len() / 200 { return a.clone(); }
        let edge: Arr<i32> = Arr::<i32>::new(2 * (w + h));
        let mut e: i32 = 0;
        for x in 0..w {
            edge.set(rt::num::inc(&mut e), a.p[x]);
            edge.set(rt::num::inc(&mut e), a.p[x + (h - 1) * w]);
        }
        for y in 0..h {
            edge.set(rt::num::inc(&mut e), a.p[y * w]);
            edge.set(rt::num::inc(&mut e), a.p[w - 1 + y * w]);
        }
        let c1: i32 = Pictures::common(&edge, 0, false);
        let c2: i32 = Pictures::common(&edge, c1, true);
        let mut one: i32 = 0;
        let mut two: i32 = 0;
        for c in edge.iter() {
            if Pictures::near(c, c1, 26) { one += 1; } else if Pictures::near(c, c2, 26) { two += 1; }
        }
        let board: bool = Pictures::grey(c1) && Pictures::grey(c2) && two > e / 6;
        if ((one + (if board { two } else { 0 })) as f64) < e as f64 * 0.8 { return a.clone(); }
        let lo: i32 = min(c1 & 255, c2 & 255) - 18;
        let hi: i32 = max(c1 & 255, c2 & 255) + 18;
        let out: Arr<bool> = Arr::<bool>::new(w * h);
        let q: Arr<i32> = Arr::<i32>::new(w * h);
        let mut head: i32 = 0;
        let mut tail: i32 = 0;
        for i in 0..w * h {
            let x: i32 = i % w;
            let y: i32 = i / w;
            if (x == 0 || y == 0 || x == w - 1 || y == h - 1) && Pictures::back(a.p[i], c1, board, lo, hi) {
                out.set(i, true);
                q.set(rt::num::inc(&mut tail), i);
            }
        }
        while head < tail {
            let i: i32 = q[rt::num::inc(&mut head)];
            let x: i32 = i % w;
            for k in 0..4 {
                let j: i32 = if k == 0 { if x > 0 { i - 1 } else { -1 } } else if k == 1 { if x < w - 1 { i
                    + 1 } else { -1 } } else if k == 2 { i - w } else { i + w };
                if j < 0 || j >= w * h || out[j] || !Pictures::back(a.p[j], c1, board, lo, hi) { continue; }
                out.set(j, true);
                q.set(rt::num::inc(&mut tail), j);
            }
        }
        let o: Ref<Img> = Img::new(w, h);
        for i in 0_i32..w * h {
            if out[i] { continue; }
            let x: i32 = i % w;
            let mut c: i32 = a.p[i] | 0xff000000_u32 as i32;
            let rim: bool = x > 0 && out[i - 1] || x < w - 1 && out[i + 1] || i >= w && out[i - w] || i < w * (h - 1) && out[i + w];
            if rim {
                let mut d: f64 = 0.;
                for k in (0_i32..24).step_by(8) { d = max(d, ((c >> k & 255) - (c1 >> k & 255)).abs() as f64); }
                let al: f64 = max(0.12, min(1., d / 90.));
                let mut r: i32 = ((al * 255.) as i32) << 24;
                for k in (0..24).step_by(8) {
                    r |= (max(0., min(255., ((c >> k & 255) as f64 - (c1 >> k & 255) as f64 * (1. - al)) / al)) as i32) << k;
                }
                c = r;
            }
            o.p.set(i, c);
        }
        o
    }
    pub fn back(c: i32, c1: i32, board: bool, lo: i32, hi: i32) -> bool {
        if board { Pictures::grey(c) && c & 255 >= lo && c & 255 <= hi } else { Pictures::near(c, c1, 26) }
    }
    pub fn common(p: &Arr<i32>, not: i32, other: bool) -> i32 {
        let m: Map<i32, Arr<i32>> = Map::new();
        let mut best: Arr<i32> = arr![0, 0, 0, 0];
        for c in p.iter() {
            if other && Pictures::near(c, not, 26) { continue; }
            let q: Arr<i32> = m.compute_if_absent(c >> 4 & 0xf0f0f, |&k: &i32| {
                let k = Some(k);
                Arr::<i32>::new(4)
            });
            q.add(0, 1);
            q.add(1, c >> 16 & 255);
            q.add(2, c >> 8 & 255);
            q.add(3, c & 255);
            if q[0] > best[0] { best = q.clone(); }
        }
        let n: i32 = max(1, best[0]);
        0xff000000_u32 as i32 | best[1] / n << 16 | best[2] / n << 8 | best[3] / n
    }
    /// Without the empty border.
    pub fn trim(a: &Ref<Img>) -> Ref<Img> {
        let mut x0: i32 = a.w.get();
        let mut y0: i32 = a.h.get();
        let mut x1: i32 = -1;
        let mut y1: i32 = -1;
        {
            let mut i: i32 = 0;
            while i < a.p.len() {
                if (a.p[i] as u32 >> 24) as i32 > 20 {
                    let x: i32 = i % a.w.get();
                    let y: i32 = i / a.w.get();
                    x0 = min(x0, x);
                    x1 = max(x1, x);
                    y0 = min(y0, y);
                    y1 = max(y1, y);
                }
                i += 1;
            }
        }
        if x1 < 0 { a.clone() } else { Pictures::cut(a, x0, y0, x1 - x0 + 1, y1 - y0 + 1) }
    }
    pub fn cut(a: &Ref<Img>, x: i32, y: i32, w: i32, h: i32) -> Ref<Img> {
        let o: Ref<Img> = Img::new(w, h);
        for j in 0..h { a.p.copy_to(x + (y + j) * a.w.get(), &o.p, j * w, w); }
        o
    }
    /// The middle, as large as fits.
    pub fn square(a: &Ref<Img>) -> Ref<Img> {
        let s: i32 = min(a.w.get(), a.h.get());
        if a.w.get() == a.h.get() { a.clone() } else { Pictures::cut(a, (a.w.get() - s) / 2, (a.h.get() - s) / 2, s, s) }
    }
    /// Puts b onto a with its corner at x, y.
    pub fn put(a: &Ref<Img>, b: &Ref<Img>, x: i32, y: i32) {
        {
            let mut j: i32 = max(0, -y);
            while j < b.h.get() && y + j < a.h.get() {
                {
                    let mut i: i32 = max(0, -x);
                    while i < b.w.get() && x + i < a.w.get() {
                        'c1: {
                            let s: i32 = b.p[i + j * b.w.get()];
                            let k: i32 = x + i + (y + j) * a.w.get();
                            let d: i32 = a.p[k];
                            let sa: f64 = (s as u32 >> 24) as i32 as f64 / 255.;
                            let da: f64 = (d as u32 >> 24) as i32 as f64 / 255.;
                            let oa: f64 = sa + da * (1. - sa);
                            if sa == 0. { break 'c1; }
                            let mut r: i32 = (round(oa * 255.) as i32) << 24;
                            for c in (0..24).step_by(8) {
                                r |= (round(((s >> c & 255) as f64 * sa + (d >> c & 255) as f64 * da * (1. - sa)) / oa) as i32) << c;
                            }
                            a.p.set(k, r);
                        }
                        i += 1;
                    }
                }
                j += 1;
            }
        }
    }
    /// Any size, larger or smaller, without jagged edges or dark rims.
    pub fn scale(a: &Ref<Img>, W: i32, H: i32) -> Ref<Img> {
        if a.w.get() == W && a.h.get() == H { return a.clone(); }
        let mut s: Arr<f32> = Arr::<f32>::new(a.w.get() * a.h.get() * 4);
        {
            let mut i: i32 = 0;
            while i < a.p.len() {
                let c: i32 = a.p[i];
                let al: f32 = (c as u32 >> 24) as i32 as f32;
                s.set(i * 4, (c >> 16 & 255) as f32 * al);
                s.set(i * 4 + 1, (c >> 8 & 255) as f32 * al);
                s.set(i * 4 + 2, (c & 255) as f32 * al);
                s.set(i * 4 + 3, al);
                i += 1;
            }
        }
        s = Pictures::line(&Pictures::line(&s, a.w.get(), a.h.get(), W), a.h.get(), W, H);
        let o: Ref<Img> = Img::new(W, H);
        {
            let mut i: i32 = 0;
            while i < o.p.len() {
                'c2: {
                    let al: f32 = s[i * 4 + 3];
                    if al < 0.5 { break 'c2; }
                    o.p.set(i, Pictures::c8(al) << 24 | Pictures::c8(s[i * 4] / al) << 16 | Pictures::c8(s[i * 4 + 1] / al) << 8 | Pictures::c8(s[i * 4
                        + 2] / al));
                }
                i += 1;
            }
        }
        o
    }
    /// Scales the rows of a w by h picture to a new width and turns it on its side, so that doing it twice does both directions.
    pub fn line(s: &Arr<f32>, w: i32, h: i32, W: i32) -> Arr<f32> {
        let o: Arr<f32> = Arr::<f32>::new(W * h * 4);
        let r: f64 = w as f64 / W as f64;
        let reach: f64 = max(1., r);
        for x in 0_i32..W {
            let c: f64 = (x as f64 + 0.5) * r - 0.5;
            let a: i32 = (c - reach).ceil() as i32;
            let b: i32 = (c + reach).floor() as i32;
            let k: Arr<f64> = Arr::<f64>::new(b - a + 1);
            let mut sum: f64 = 0.;
            for i in a..=b { sum += k.put(i - a, max(0., 1. - (i as f64 - c).abs() / reach)); }
            for y in 0..h {
                for i in a..=b {
                    let f: f32 = (k[i - a] / sum) as f32;
                    let q: i32 = (max(0, min(w - 1, i)) + y * w) * 4;
                    let d: i32 = (y + x * h) * 4;
                    for j in 0..4 { o.add(d + j, s[q + j] * f); }
                }
            }
        }
        o
    }
    pub fn c8(v: f32) -> i32 { max(0, min(255, round_f(v))) }
    pub fn lum(c: i32) -> f64 { (c >> 16 & 255) as f64 * 0.30 + (c >> 8 & 255) as f64 * 0.59 + (c & 255) as f64 * 0.11 }
    /// Lets a square picture repeat without a visible border: if the two sides do not meet, a strip of one runs over into the other.
    pub fn seamless(a: &Ref<Img>) -> Ref<Img> {
        let mut a = a.clone();
        for turn in 0..2 {
            if Pictures::gap(&a) > 1.7 { a = Pictures::join(&a); }
            a = Pictures::flip(&a);
        }
        a.clone()
    }
    /// How much harder the step over the border is than the usual step between neighbours.
    pub fn gap(a: &Ref<Img>) -> f64 {
        let mut e: f64 = 0.;
        let mut in_: f64 = 0.;
        {
            let mut y: i32 = 0;
            while y < a.h.get() {
                let o: i32 = y * a.w.get();
                e += (Pictures::lum(a.p[o]) - Pictures::lum(a.p[o + a.w.get() - 1])).abs();
                for k in 1_i32..9 {
                    let x: i32 = k * a.w.get() / 9;
                    in_ += (Pictures::lum(a.p[o + x]) - Pictures::lum(a.p[o + x - 1])).abs() / 8.;
                }
                y += 1;
            }
        }
        e / max(a.h.get() as f64 * 0.8, in_)
    }
    pub fn join(a: &Ref<Img>) -> Ref<Img> {
        let m: i32 = a.w.get() / 9;
        let W: i32 = a.w.get() - m;
        let o: Ref<Img> = Img::new(W, a.h.get());
        {
            let mut y: i32 = 0;
            while y < a.h.get() {
                for x in 0..W {
                    let mut c: i32 = a.p[x + y * a.w.get()];
                    if x < m {
                        let mut t: f64 = (x as f64 + 0.5) / m as f64;
                        t = t * t * (3. - 2. * t);
                        let b: i32 = a.p[x + W + y * a.w.get()];
                        let mut r: i32 = 0;
                        for k in (0..32).step_by(8) {
                            r |= (round(((c as u32 >> k) as i32 & 255) as f64 * t + ((b as u32 >> k) as i32 & 255) as f64 * (1. - t)) as i32) << k;
                        }
                        c = r;
                    }
                    o.p.set(x + y * W, c);
                }
                y += 1;
            }
        }
        o
    }
    pub fn flip(a: &Ref<Img>) -> Ref<Img> {
        let o: Ref<Img> = Img::new(a.h.get(), a.w.get());
        {
            let mut y: i32 = 0;
            while y < a.h.get() {
                {
                    let mut x: i32 = 0;
                    while x < a.w.get() {
                        o.p.set(y + x * a.h.get(), a.p[x + y * a.w.get()]);
                        x += 1;
                    }
                }
                y += 1;
            }
        }
        o
    }
    /// Takes out large bright and dark patches, which would show as a pattern of tiles when the picture repeats. amount from 0 to 1.
    pub fn even(a: &Ref<Img>, amount: f64) -> Ref<Img> {
        let G: i32 = 6;
        let g: Arr<f64> = Arr::<f64>::new(G * G);
        let b: Arr<f64> = Arr::<f64>::new(G * G);
        let n: Arr<i32> = Arr::<i32>::new(G * G);
        let mut mean: f64 = 0.;
        {
            let mut i: i32 = 0;
            while i < a.p.len() {
                let k: i32 = i % a.w.get() * G / a.w.get() + i / a.w.get() * G / a.h.get() * G;
                let l: f64 = Pictures::lum(a.p[i]) + 4.;
                g.add(k, l);
                n.add(k, 1);
                mean += l / a.p.len() as f64;
                i += 1;
            }
        }
        for i in 0..G * G { g.div(i, n[i] as f64); }
        for y in 0..G {
            for x in 0..G {
                b.set(x + y * G, g[x + y * G] * 0.5 + (g[(x + 1) % G + y * G] + g[(x + G - 1) % G + y * G] + g[x + (y + 1) % G * G] + g[x + (y
                    + G - 1) % G * G]) * 0.125);
            }
        }
        let o: Ref<Img> = Img::new(a.w.get(), a.h.get());
        {
            let mut i: i32 = 0;
            while i < a.p.len() {
                let u: f64 = ((i % a.w.get()) as f64 + 0.5) * G as f64 / a.w.get() as f64 - 0.5 + G as f64;
                let v: f64 = ((i / a.w.get()) as f64 + 0.5) * G as f64 / a.h.get() as f64 - 0.5 + G as f64;
                let x: i32 = u as i32;
                let y: i32 = v as i32;
                let s: f64 = u - x as f64;
                let t: f64 = v - y as f64;
                let l: f64 = (b[x % G + y % G * G] * (1. - s) + b[(x + 1) % G + y % G * G] * s) * (1. - t) + (b[x % G + (y + 1) % G * G] * (1. - s) + b[(x
                    + 1) % G + (y + 1) % G * G] * s) * t;
                let k: f64 = (mean / l).powf(amount);
                let c: i32 = a.p[i];
                let mut r: i32 = c & 0xff000000_u32 as i32;
                for j in (0..24).step_by(8) { r |= (min(255., (c >> j & 255) as f64 * k) as i32) << j; }
                o.p.set(i, r);
                i += 1;
            }
        }
        o
    }
    /// Mean colour of what can be seen, 0 to 255 each.
    pub fn mean(a: &Ref<Img>) -> Arr<f64> {
        let m: Arr<f64> = Arr::<f64>::new(3);
        let mut n: f64 = 1e-9;
        for c in a.p.iter() {
            let al: f64 = (c as u32 >> 24) as i32 as f64 / 255.;
            m.add(0, (c >> 16 & 255) as f64 * al);
            m.add(1, (c >> 8 & 255) as f64 * al);
            m.add(2, (c & 255) as f64 * al);
            n += al;
        }
        for k in 0..3 { m.div(k, n); }
        m
    }
    /// How high every spot stands, 0 to 255: light ones up, dark ones down, measured against the picture's own contrast.
    pub fn height(a: &Ref<Img>) -> Arr<i8> {
        let mut m: f64 = 0.;
        let mut v: f64 = 0.;
        for c in a.p.iter() { m += Pictures::lum(c); }
        m /= a.p.len() as f64;
        for c in a.p.iter() { v += (Pictures::lum(c) - m) * (Pictures::lum(c) - m); }
        let d: f64 = max(9., (v / a.p.len() as f64).sqrt());
        let o: Arr<i8> = Arr::<i8>::new(a.p.len());
        for i in 0..o.len() { o.set(i, max(0., min(255., (0.55 + (Pictures::lum(a.p[i]) - m) / d * 0.17) * 255.)) as i32 as i8); }
        o
    }
}

/// Colours as 0xAARRGGBB, row by row from the top.
#[derive(Default)]
#[repr(C)]
pub struct Img {
    pub w: Fin<i32>,
    pub h: Fin<i32>,
    pub p: Fin<Arr<i32>>,
}
impl rt::Obj for Img {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 107, name: "engine.gfx.Pictures$Img", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.p, to); }
}
#[allow(dead_code)]
impl Img {
    pub fn new_3(w: i32, h: i32, p: &Arr<i32>) -> Ref<Img> {
        let it = Ref::<Img>::alloc(); it.construct_3(w, h, p); it
    }
    pub fn construct_3(&self, w: i32, h: i32, p: &Arr<i32>) {
        Fin::init(&self.w, w);
        Fin::init(&self.h, h);
        Fin::init(&self.p, p.clone());
    }
    pub fn new(w: i32, h: i32) -> Ref<Img> {
        let it = Ref::<Img>::alloc(); it.construct(w, h); it
    }
    pub fn construct(&self, w: i32, h: i32) { self.construct_3(w, h, &Arr::<i32>::new(w * h)); }
}

