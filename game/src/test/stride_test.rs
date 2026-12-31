#[allow(unused_imports)]
use crate::prelude::*;

/// Runs without a window. Checks ground motion independently of terrain and camera.
#[derive(Default)]
#[repr(C)]
pub struct StrideTest {}
impl rt::Obj for StrideTest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 470, name: "StrideTest", above: &[] };
}
#[allow(dead_code)]
impl StrideTest {
    pub fn new() -> Ref<StrideTest> {
        let it = Ref::<StrideTest>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn check(pass: bool, what: &Str) {
        if !pass { Ex::text(ExKind::Error, &cat!(what)).throw(); }
        println!("{}", &cat!("ok  ", what));
    }
    pub fn cycle(speed: f64) {
        let s: Ref<motion::Travel> = motion::Travel::new();
        s.steady.set(true);
        s.forward.set(speed);
        let base: Arr<f64> = Motion::rest();
        let c: Arr<f64> = Motion::rest();
        let other: Arr<f64> = Motion::rest();
        let mut lean: f64 = 0.;
        let mut slide: f64 = 0.;
        let mut peak: f64 = 0.;
        let mut height: f64 = 0.;
        let mut contacts: i32 = 0;
        let mut last: i32 = 0;
        for i in 0_i32..1200 {
            let step: i32 = s.step(1_f64 / 120.);
            if step > 0 {
                if step == last { Ex::text(ExKind::Error, &cat!(s!("same foot landed twice"))).throw(); }
                last = step;
                contacts += 1;
            }
            Motion::travel(&s, &base, &c);
            for x in c.iter() {
                if !x.is_finite() { Ex::text(ExKind::Error, &cat!(s!("non-finite pose"))).throw(); }
            }
            lean = rt::names::max(lean, (c[Motion::HPIT] + c[Motion::CPIT]).abs());
            height = rt::names::max(height, c[Motion::FLY]);
            if i > 0 {
                peak = rt::names::max(peak, (c[Motion::RZ] - other[Motion::RZ]).abs());
                if c[Motion::FLY] < 0.007 && other[Motion::FLY] < 0.007 && c[Motion::FLP] < 0.13 { slide = rt::names::max(slide,
                    (c[Motion::FLZ] - other[Motion::FLZ] + speed / 120.).abs()); }
            }
            c.copy_to(0, &other, 0, Motion::N);
        }
        print!("{}", say!(&s!("%.1f m/s: %d contacts, %.1f degrees of lean, peak planted slide %.3f m/frame, arm %.3f m/frame%n"), speed, contacts,
            (lean * 57.29577951308232), slide, peak));
        StrideTest::check(contacts >= 26 && contacts <= 40 && lean < 0.32, &s!("cadence and torso pitch"));
        StrideTest::check(height > 0.25 && height < 0.55 && slide < 0.02 && peak < 0.05, &s!("foot clearance, contact and arm continuity"));
        s.phase.set(1_f64 - 1e-7);
        Motion::travel(&s, &base, &c);
        s.phase.set(0.);
        Motion::travel(&s, &base, &other);
        for i in 0_i32..Motion::N {
            if (other[i] - c[i]).abs() > 0.00001 { Ex::text(ExKind::Error, &cat!(cat!("loop seam ", i))).throw(); }
        }
        StrideTest::check(true, &s!("stride loop is continuous"));
    }
    pub fn main(args: &Arr<Str>) {
        let s: Ref<motion::Travel> = motion::Travel::new();
        s.steady.set(true);
        let base: Arr<f64> = Motion::rest();
        let c: Arr<f64> = Motion::rest();
        let mut min: f64 = 1.;
        let mut max: f64 = -1.;
        let mut reach: f64 = 0.;
        for i in 0_i32..4800 {
            s.step(0.05);
            Motion::travel(&s, &base, &c);
            min = rt::names::min(min, c[Motion::CPIT]);
            max = rt::names::max(max, c[Motion::CPIT]);
            reach = rt::names::max(reach, rt::names::max(c[Motion::RZ].abs(), c[Motion::LZ].abs()));
            if c[Motion::FLY] != 0. || c[Motion::FRY] != 0. || c[Motion::HX].abs() > 0.03 || c[Motion::NYAW].abs() > 0.04 { Ex::text(ExKind::Error,
                &cat!(s!("idle drift"))).throw(); }
        }
        StrideTest::check(reach < 0.13 && max - min > 0.01 && max - min < 0.04, &s!("four minutes of quiet breathing with planted feet"));
        StrideTest::cycle(4.4);
        StrideTest::cycle(6.9);
        s.ready.set(1.);
        base.set(Motion::RY, 1.33);
        base.set(Motion::RZ, 0.42);
        base.set(Motion::LON, 1.);
        Motion::travel(&s, &base, &c);
        StrideTest::check(c[Motion::RY] == base[Motion::RY] && c[Motion::RZ] == base[Motion::RZ] && c[Motion::LON] == 1., &s!("ready stance keeps its grip"));
    }
}

