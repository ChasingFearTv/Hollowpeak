#[allow(unused_imports)]
use crate::prelude::*;

/// Follows the upper arm through every recorded move and tells where it rolls suddenly, how far the biceps swings, and whether a big muscle still sits on its
/// bone.
pub struct ArmTest;
#[allow(dead_code)]
impl ArmTest {
    /// Turn of q around the axis a, in radians.
    pub fn roll(q: &Arr<f64>, a: &Arr<f64>) -> f64 { 2. * (q[0] * a[0] + q[1] * a[1] + q[2] * a[2]).atan2(q[3]) }
    pub fn wrap(mut a: f64) -> f64 {
        while a > PI { a -= 2. * PI; }
        while a < -PI { a += 2. * PI; }
        a
    }
    pub fn main(x: &Arr<Str>) {
        crate::test::arm_body::ArmBody::run(&fun!(move |rig: &Ref<Rig>, girth: &Arr<Arr<f64>>, shape: &Arr<Arr<f64>>, joint: &Arr<Arr<f64>>| {
            let p: Ref<Pose> = Pose::new(rig);
            p.girth.set(girth.clone());
            p.shape.set(shape.clone());
            p.joint.set(joint.clone());
            let fl: Ref<Flesh> = Flesh::new(rig);
            let ax: Arr<f64> = arr![0.5, -0.866, 0.];
            let ar: Arr<f64> = arr![-0.5, -0.866, 0.];
            let mut bad: i32 = 0;
            let mut leg: f64 = 0.;
            let mut who: Str = s!("");
            let tell: bool = rt::text::setting_is(&s!("tell"));
            let out: List<Str> = List::new();
            let f: Arr<Str> = Files::names(&Path::of(&s!("res/moves")));
            f.sort();
            for n0 in f.iter() {
                let n: Str = n0.replace(&s!(".bin"), &s!(""));
                let c: Ref<motion::Clip> = Moves::of(&n);
                if c.is_null() { continue; }
                let ch: Arr<f64> = Arr::<f64>::new(Motion::N);
                let mut last: Arr<f64> = Arr::NULL;
                let mut last2: Arr<f64> = Arr::NULL;
                let mut last_l: Arr<f64> = Arr::NULL;
                let mut last_r: Arr<f64> = Arr::NULL;
                let mut most: f64 = 0.;
                let mut at: f64 = 0.;
                let mut sway: f64 = 0.;
                fl.reset();
                {
                    let mut t: f64 = 0.;
                    while t < c.length.get() {
                        c.at(t, &ch);
                        Motion::solve(&p, &ch, 0.3, &Arr::NULL, &Arr::NULL);
                        p.solve(0., 0., 0., &Q::id(), 1.);
                        fl.update(&p, 1., 1_f64 / 60.);
                        let l: i32 = rig.id(&s!("armL"));
                        let r: i32 = rig.id(&s!("armR"));
                        let a: Arr<f64> = p.q[l].copy();
                        let b: Arr<f64> = p.q[r].copy();
                        if !last.is_null() {
                            let d: f64 = max(ArmTest::wrap(ArmTest::roll(&Q::mul(&Q::inv(&last), &a), &ax)).abs(),
                                ArmTest::wrap(ArmTest::roll(&Q::mul(&Q::inv(&last2), &b), &ar)).abs());
                            if d > most {
                                most = d;
                                at = t;
                            }
                            if tell && n.equals(&rt::text::setting(&s!("move"))) && d > 0.2 {
                                print!("{}", say!(&s!("   %.3f s: roll %.0f, hyaw %.2f cyaw %.2f hpit %.2f, er %.2f el %.2f, r %.2f %.2f %.2f, l %.2f %.2f %.2f, open %.1f %.1f%n"), t, (d * 57.29577951308232), ch[Motion::HYAW], ch[Motion::CYAW], ch[Motion::HPIT], ch[Motion::ER], ch[Motion::EL], ch[Motion::RX], ch[Motion::RY], ch[Motion::RZ], ch[Motion::LX], ch[Motion::LY], ch[Motion::LZ], ch[Motion::GR], ch[Motion::GL]));
                            }
                        }
                        last = a.clone();
                        last2 = b.clone();
                        let g: i32 = rig.id(&s!("legL"));
                        let h: i32 = rig.id(&s!("legR"));
                        let lg: Arr<f64> = p.q[g].copy();
                        let rg: Arr<f64> = p.q[h].copy();
                        let dn: Arr<f64> = arr![0., -1., 0.];
                        if !last_l.is_null() {
                            let d: f64 = max(ArmTest::wrap(ArmTest::roll(&Q::mul(&Q::inv(&last_l), &lg), &dn)).abs(),
                                ArmTest::wrap(ArmTest::roll(&Q::mul(&Q::inv(&last_r), &rg), &dn)).abs());
                            if d > leg {
                                leg = d;
                                who = n.clone();
                            }
                        }
                        last_l = lg.clone();
                        last_r = rg.clone();
                        for m in arr![s!("bicepsL"), s!("bicepsR")].iter() {
                            let w: Arr<f64> = p.sway.get()[rig.id(&m)].clone();
                            sway = max(sway, (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt());
                        }
                        t += 1_f64 / 60.;
                    }
                }
                out.add(say!(&s!("%-10s roll %5.0f deg in one frame at %.2f s, swing %.1f mm"), n, (most * 57.29577951308232), at, sway * 1000.));
                if (most * 57.29577951308232) > 12. { bad += 1; }
            }
            out.sort(|a: &Str, b: &Str| compare(parse_double(&b.substring_to(16, 21).trim()), parse_double(&a.substring_to(16, 21).trim())));
            for i in 0..8 { println!("{}", &cat!("  ", out.get(i))); }
            println!("{}", &cat!("  ", bad, " of ", out.size(), " moves roll more than 12 degrees in a frame; thighs at most ",
                round((leg * 57.29577951308232)), " (", who, ")"));
            // a point on the elbow as the upper arm carries it and as the forearm does
            Motion::solve(&p, &Motion::rest(), 0.3, &Arr::NULL, &Arr::NULL);
            p.solve(0., 0., 0., &Q::id(), 1.);
            let m: Arr<f32> = p.matrices(0., 0., 0., 1.);
            let a: i32 = rig.id(&s!("armL"));
            let e: i32 = rig.id(&s!("foreL"));
            let bi: i32 = rig.id(&s!("bicepsL"));
            let E: Ref<rig::Bone> = rig.get(e);
            let u: Arr<f64> = ArmTest::put(&m, a, E.x.get(), E.y.get(), E.z.get());
            let v: Arr<f64> = ArmTest::put(&m, e, E.x.get(), E.y.get(), E.z.get());
            print!("{}", say!(&s!("  elbow of the upper arm is %.1f mm beside the elbow of the forearm%n"), 1000. * (ArmTest::sq(u[0] - v[0])
                + ArmTest::sq(u[1] - v[1]) + ArmTest::sq(u[2] - v[2])).sqrt()));
            let A: Ref<rig::Bone> = rig.get(a);
            let B: Ref<rig::Bone> = rig.get(bi);
            let dx: f64 = B.tx.get() - B.x.get();
            let dy: f64 = B.ty.get() - B.y.get();
            let l: f64 = hypot(dx, dy);
            let c0: Arr<f64> = ArmTest::put(&m, bi, B.x.get(), B.y.get(), B.z.get());
            let c1: Arr<f64> = ArmTest::put(&m, bi, B.tx.get(), B.ty.get(), B.tz.get());
            let j: Arr<f64> = ArmTest::put(&m, a, A.x.get(), A.y.get(), A.z.get());
            let wx: f64 = u[0] - j[0];
            let wy: f64 = u[1] - j[1];
            let wz: f64 = u[2] - j[2];
            let wl: f64 = (wx * wx + wy * wy + wz * wz).sqrt();
            let gx: f64 = v[0] - j[0];
            let gy: f64 = v[1] - j[1];
            let gz: f64 = v[2] - j[2];
            let gl: f64 = (gx * gx + gy * gy + gz * gz).sqrt();
            let cx: f64 = c1[0] - c0[0];
            let cy: f64 = c1[1] - c0[1];
            let cz: f64 = c1[2] - c0[2];
            let cl: f64 = (cx * cx + cy * cy + cz * cz).sqrt();
            print!("{}", say!(&s!("  biceps lies %.1f degrees across the arm bone%n"), (min(1., (cx * gx + cy * gy
                + cz * gz) / cl / gl).acos() * 57.29577951308232)));
        }));
    }
    pub fn sq(v: f64) -> f64 { v * v }
    pub fn put(m: &Arr<f32>, i: i32, x: f64, y: f64, z: f64) -> Arr<f64> {
        let o: Arr<f64> = Arr::<f64>::new(3);
        for k in 0..3 {
            o.set(k, m[i * 12 + k * 4] as f64 * x + m[i * 12 + k * 4 + 1] as f64 * y + m[i * 12 + k * 4 + 2] as f64 * z + m[i * 12 + k * 4 + 3] as f64);
        }
        o
    }
}

pub type Body = dyn Fn(&Ref<Rig>, &Arr<Arr<f64>>, &Arr<Arr<f64>>, &Arr<Arr<f64>>);

