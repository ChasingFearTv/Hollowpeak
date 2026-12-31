#[allow(unused_imports)]
use crate::prelude::*;

/// Fit in metres, once per model, before either mesh leaves for the GPU.
pub struct Grips;
#[allow(dead_code)]
impl Grips {
    pub const TARGET: f64 = 0.0145;
    pub fn shaft(key: &Str) -> Ref<Shaft> {
        match key.as_str() {
            "pickaxe" => { Shaft::new(0.025, 0.10, 0.46, 0.10) }
            "axe" => { Shaft::new(0.025, 0.10, 0.36, 0.15) }
            "battleaxe" => { Shaft::new(0., 0.29, 0.64, 0.115) }
            "greathammer" => { Shaft::new(0., 0.26, 0.39, 0.135) }
            "shovel" => { Shaft::new(0., 0.20, 0.34, 0.095) }
            "sword" => { Shaft::new(-0.042, 0.059, 0.061, 0.037) }
            "greatsword" => { Shaft::new(-0.060, 0.20, 0.083, 0.056) }
            "twindaggers" => { Shaft::new(0.018, 0.05, 0.054, 0.037) }
            "rapier" => { Shaft::new(0.005, 0.049, 0.045, 0.026) }
            "mace" => { Shaft::new(0.024, 0.09, 0.475, 0.105) }
            "spear" => { Shaft::new(0., 0.55, 1.02, 0.155) }
            "halberd" => { Shaft::new(0., 0.62, 0.72, 0.135) }
            "scythe" => { Shaft::new(-0.135, 0.44, 0.68, 0.25) }
            "staff" => { Shaft::new(-0.20, 0.38, 0.36, 0.135) }
            // The grip of a firearm is behind the trigger. Leave the receiver alone.
            "pistol" => { Shaft::new(-0.021, 0.025, 0.006, 0.042) }
            "rifle" => { Shaft::new_5(-0.052, 0.018, 0.010, 0.064, 0.155) }
            "scattergun" => { Shaft::new_5(-0.036, 0.018, 0.010, 0.066, 0.155) }
            _ => { Ref::NULL }
        }
    }
    // Some tools share an attack style but have very different working ends.
    pub fn support(t: &Ref<items::Tool>) -> f64 {
        match t.type_.get() {
            items::Type::SHOVEL => { 0.235 }
            items::Type::STAFF | items::Type::SCYTHE => { 0.24 }
            items::Type::GREATSWORD | items::Type::HAMMER => { -0.16 }
            items::Type::GREATAXE => { -0.205 }
            items::Type::HALBERD => { 0.375 }
            _ => { t.weapon.kind.get().grip.get() }
        }
    }
    // Intersect edges rather than sampling vertices. Long, low-poly shafts may
    // have no vertices in the hand at all. Ignore the basket of the rapier.
    pub fn section(mesh: &Ref<bodies::Mesh>, plane: f64, limit: f64) -> Ref<Section> {
        let mut x0: f64 = 9.;
        let mut x1: f64 = -9.;
        let mut y0: f64 = 9.;
        let mut y1: f64 = -9.;
        let v: Arr<i32> = mesh.v.get();
        let tri: Arr<i32> = mesh.i.get();
        for i in (0..tri.len()).step_by(3) {
            for e in 0..3 {
                let a: i32 = tri[i + e] * Bodies::VERT;
                let b: i32 = tri[i + (e + 1) % 3] * Bodies::VERT;
                let p: f64 = f32::from_bits(v[a + 2] as u32) as f64 - plane;
                let q: f64 = f32::from_bits(v[b + 2] as u32) as f64 - plane;
                if (p > 0.) == (q > 0.) { continue; }
                let t: f64 = p / (p - q);
                let x: f64 = f32::from_bits(v[a] as u32) as f64 * (1. - t) + f32::from_bits(v[b] as u32) as f64 * t;
                let y: f64 = f32::from_bits(v[a + 1] as u32) as f64 * (1. - t) + f32::from_bits(v[b + 1] as u32) as f64 * t;
                if x * x + y * y > limit * limit { continue; }
                x0 = min(x0, x);
                x1 = max(x1, x);
                y0 = min(y0, y);
                y1 = max(y1, y);
            }
        }
        if x1 < x0 { Ref::NULL } else { Section::new((x1 + x0) / 2., (y1 + y0) / 2., (x1 - x0) / 2., (y1 - y0) / 2.) }
    }
    pub fn fit(l: &Ref<gear::Look>, type_: items::Type) {
        let key: Str = if l.own.get() { Pictures::key(&l.model_name.get()) } else { s!("") };
        let mut s: Ref<Shaft> = Grips::shaft(&key);
        if s.is_null() {
            // New shapes default to a long, even taper, with no name-based opt-out.
            let span: f64 = match type_ {
                items::Type::SWORD | items::Type::RAPIER | items::Type::DAGGERS => { 0.05 }
                items::Type::STAFF | items::Type::SCYTHE | items::Type::SPEAR | items::Type::HALBERD => { 0.31 }
                items::Type::HAMMER | items::Type::GREATAXE => { 0.26 }
                items::Type::GREATSWORD => { 0.165 }
                _ => { if type_.gun() { 0.018 } else { 0.115 } }
            };
            s = Shaft::new(0., span, span, if type_.gun() { 0.045 } else { span + 0.035 });
        }
        let basket: bool = key.equals(&s!("rapier"));
        let grip: Ref<Section> = Grips::section(&l.mesh.get(), s.seat, if basket { 0.037 } else { 0.13 });
        if grip.is_null() || grip.radius() < 0.001 { return; }
        let scale: f64 = min(1., Grips::TARGET / grip.radius());
        Grips::reshape(&l.mesh.get(), &s, &grip, scale, basket);
        if !l.far.peek().is_null() && l.far.get() != l.mesh.get() { Grips::reshape(&l.far.get(), &s, &grip, scale, basket); }
        // Long edges may bridge a transition. Pose the fingers from the final cut.
        let finished: Ref<Section> = Grips::section(&l.mesh.get(), 0., if basket { 0.032 } else { 0.13 });
        l.radius.set(if finished.is_null() { grip.radius() * scale } else { finished.radius() });
        Grips::bounds(l);
        if type_.gun() {
            let end: f64 = l.cz.get() as f64 + l.dz.get() * 0.5;
            let mut lo: f64 = 9.;
            let mut hi: f64 = -9.;
            let v: Arr<i32> = l.mesh.peek().v.get();
            {
                let mut i: i32 = 0;
                while i < v.len() {
                    if f32::from_bits(v[i + 2] as u32) as f64 > end - 0.018 {
                        let y: f64 = f32::from_bits(v[i + 1] as u32) as f64;
                        lo = min(lo, y);
                        hi = max(hi, y);
                    }
                    i += Bodies::VERT;
                }
            }
            l.muzzle_z.set(end);
            l.muzzle_y.set((lo + hi) / 2.);
        }
    }
    pub fn smooth(mut t: f64) -> f64 {
        t = clamp(t, 0., 1.);
        t * t * (3. - 2. * t)
    }
    pub fn reshape(mesh: &Ref<bodies::Mesh>, s: &Ref<Shaft>, grip: &Ref<Section>, scale: f64, basket: bool) {
        let v: Arr<i32> = mesh.v.get();
        {
            let mut i: i32 = 0;
            while i < v.len() {
                let x: f64 = f32::from_bits(v[i] as u32) as f64 - grip.x;
                let y: f64 = f32::from_bits(v[i + 1] as u32) as f64 - grip.y;
                let z: f64 = f32::from_bits(v[i + 2] as u32) as f64 - s.seat;
                let blend: f64 = if z < 0. { s.rear_blend } else { s.blend };
                let t: f64 = clamp(max(z - s.front, -z - s.back) / blend, 0., 1.);
                let mut fade: f64 = Grips::smooth(t);
                let mut slope: f64 = (1. - scale) * 6. * t * (1. - t) * signum(z) / blend;
                if basket {
                    let guard: f64 = Grips::smooth((hypot(x, y) - 0.032) / 0.017);
                    if guard > fade {
                        fade = guard;
                        slope = 0.;
                    }
                }
                let k: f64 = scale + (1. - scale) * fade;
                if k < 1. { v.set(i + 3, Sculpt::taper_normal(v[i + 3], x, y, k, slope)); }
                v.set(i, (((x * k) as f32).to_bits() as i32));
                v.set(i + 1, (((y * k) as f32).to_bits() as i32));
                v.set(i + 2, ((z as f32).to_bits() as i32));
                i += Bodies::VERT;
            }
        }
    }
    pub fn bounds(l: &Ref<gear::Look>) {
        let v: Arr<i32> = l.mesh.peek().v.get();
        let b: Arr<f32> = arr![9., 9., 9., -9., -9., -9.];
        {
            let mut i: i32 = 0;
            while i < v.len() {
                for j in 0..3 {
                    let c: f32 = f32::from_bits(v[i + j] as u32);
                    b.set(j, min(b[j], c));
                    b.set(j + 3, max(b[j + 3], c));
                }
                i += Bodies::VERT;
            }
        }
        l.cx.set((b[0] + b[3]) / 2.);
        l.cy.set((b[1] + b[4]) / 2.);
        l.cz.set((b[2] + b[5]) / 2.);
        l.dx.set((b[3] - b[0]) as f64);
        l.dy.set((b[4] - b[1]) as f64);
        l.dz.set((b[5] - b[2]) as f64);
        l.size.set(max(l.dx.get(), max(l.dy.get(), l.dz.get())) as f32);
    }
}

// The palm occupies about 80 mm. These are the ends of the continuous shaft,
// not the ends of the fist. Fade into the fittings beyond them.
#[derive(Default)]
#[repr(C)]
pub struct Shaft {
    pub seat: f64,
    pub back: f64,
    pub front: f64,
    pub blend: f64,
    pub rear_blend: f64,
}
impl rt::Obj for Shaft {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 246, name: "hp.Grips$Shaft", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.seat, &o.seat) && rt::Key::same(&self.back, &o.back) && rt::Key::same(&self.front, &o.front) && rt::Key::same(&self.blend,
            &o.blend) && rt::Key::same(&self.rear_blend, &o.rear_blend))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.seat)), rt::Key::hash(&self.back)),
            rt::Key::hash(&self.front)), rt::Key::hash(&self.blend)), rt::Key::hash(&self.rear_blend)))
    }
}
#[allow(dead_code)]
impl Shaft {
    pub fn new_5(seat: f64, back: f64, front: f64, blend: f64, rear_blend: f64) -> Ref<Shaft> { Ref::new(Shaft { seat, back, front, blend, rear_blend }) }
    pub fn new(seat: f64, back: f64, front: f64, blend: f64) -> Ref<Shaft> { Self::new_5(seat, back, front, blend, blend) }
}

#[derive(Default)]
#[repr(C)]
pub struct Section {
    pub x: f64,
    pub y: f64,
    pub rx: f64,
    pub ry: f64,
}
impl rt::Obj for Section {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 247, name: "hp.Grips$Section", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.x, &o.x) && rt::Key::same(&self.y, &o.y) && rt::Key::same(&self.rx, &o.rx) && rt::Key::same(&self.ry, &o.ry))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.x)), rt::Key::hash(&self.y)), rt::Key::hash(&self.rx)),
            rt::Key::hash(&self.ry)))
    }
}
#[allow(dead_code)]
impl Section {
    pub fn new(x: f64, y: f64, rx: f64, ry: f64) -> Ref<Section> { Ref::new(Section { x, y, rx, ry }) }
    pub fn radius(&self) -> f64 { (self.rx + self.ry) * 0.5 }
}

