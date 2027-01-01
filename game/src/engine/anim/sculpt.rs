#[allow(unused_imports)]
use crate::prelude::*;

/// Builds smooth character meshes from simple volumes (tapered capsules, ellipsoids, boxes) that melt into each other.
/// Each group becomes its own surface, so clothes, skin and hair meet in clean lines. Vertices are weighted to bones and split at the rig's cut joints with a
/// cap on both sides.
#[derive(Default)]
#[repr(C)]
pub struct Sculpt {
    pub rig: Fin<Ref<Rig>>,
    pub gs: Fin<List<Ref<Group>>>,
    pub g: Var<Ref<Group>>,
    pub last: Var<Ref<Prim>>,
    pub VO: Fin<Arr<i32>>,
    pub v: Var<Arr<i32>>,
    pub ix: Var<Arr<i32>>,
    pub nv: Var<i32>,
    pub ni: Var<i32>,
    /// Colour of the cross-section shown when a limb is cut off, -1 for none (clothes).
    pub stump: Var<i32>,
    pub detail: Var<f64>,
    pub px: Var<f64>,
    pub py: Var<f64>,
    pub pz: Var<f64>,
    pub ps: Var<f64>,
    pub dx: Var<f64>,
    pub dy: Var<f64>,
    pub dz: Var<f64>,
    pub ribbons: Fin<List<Ref<Ribbon>>>,
    pub webs: Fin<List<Ref<Web>>>,
    pub looks: Fin<List<Ref<Look>>>,
    pub patches: Fin<List<Ref<Patch>>>,
}
impl rt::Obj for Sculpt {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 48, name: "engine.anim.Sculpt", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.rig, to);
        rt::cycles::see(&self.gs, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.last, to);
        rt::cycles::see(&self.VO, to);
        rt::cycles::see(&self.v, to);
        rt::cycles::see(&self.ix, to);
        rt::cycles::see(&self.ribbons, to);
        rt::cycles::see(&self.webs, to);
        rt::cycles::see(&self.looks, to);
        rt::cycles::see(&self.patches, to);
    }
}
/// What all of `Sculpt` share.
#[derive(Default)]
pub struct SculptStatics {
    pub FQ: Fin<Arr<Arr<i32>>>,
    pub CODE: Fin<i64>,
}
static SCULPT_STATICS: rt::shared::Statics<SculptStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Sculpt {
    /// Surface materials; body.frag paints each one differently.
    pub const SKIN: i32 = 0;
    pub const GLOSS: i32 = 1;
    pub const GLOW: i32 = 2;
    pub const FACE: i32 = 3;
    pub const FUR: i32 = 4;
    pub const TEXTURED: i32 = 5;
    pub const CUTOUT: i32 = 6;
    pub const JELLY: i32 = 7;
    pub const STUMP: i32 = 8;
    pub const CLOTH: i32 = 9;
    pub const LEATHER: i32 = 10;
    pub const METAL: i32 = 11;
    pub const HAIR: i32 = 12;
    pub const WOOD: i32 = 13;
    pub const STONE: i32 = 14;
    pub const BONE: i32 = 15;
    pub const KNIT: i32 = 16;
    pub const FEATHER: i32 = 17;
    pub const STRAND: i32 = 18;
    pub const STUBBLE: i32 = 19;
    pub const PAINTED: i32 = 20;
    pub const LIVING: i32 = 21;
    pub const EYE: i32 = 22;
    pub const LASH: i32 = 23;
    pub const MOUTH: i32 = 24;
    #[inline]
    pub fn st() -> &'static SculptStatics { SCULPT_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SculptStatics) {
        Fin::init(&st.FQ, arr![arr![0, 1, 3, 2], arr![0, 4, 5, 1], arr![0, 2, 6, 4]]);
        Fin::init(&st.CODE, Store::code(&arr![s!("engine::anim::sculpt"), s!("engine::anim::body"), s!("engine::anim::visage"), s!("engine::anim::hair"),
            s!("engine::gfx::paint")]));
    }
    pub fn new(r: &Ref<Rig>) -> Ref<Sculpt> {
        let it = Ref::<Sculpt>::alloc(); it.construct(r); it
    }
    pub fn construct(&self, r: &Ref<Rig>) {
        Fin::init(&self.gs, List::new());
        self.v.set(Arr::<i32>::new(1_i32 << 18));
        self.ix.set(Arr::<i32>::new(1_i32 << 18));
        self.stump.set(0xb83a44);
        self.detail.set(1.);
        self.ps.set(1.);
        Fin::init(&self.ribbons, List::new());
        Fin::init(&self.webs, List::new());
        Fin::init(&self.looks, List::new());
        Fin::init(&self.patches, List::new());
        Fin::init(&self.rig, r.clone());
        Fin::init(&self.VO, Arr::NULL);
    }
    /// Starts a new surface with the given detail (size of a cell).
    pub fn group_2(&self, cell: f64, material: i32) -> Ref<Sculpt> {
        self.g.set(Group::new());
        self.g.peek().cell.set(cell);
        self.g.peek().mat.set(material);
        self.gs.add(self.g.get());
        me(self)
    }
    /// How far (in metres) neighbouring bones share the skin of this group; larger bends more softly.
    pub fn blend(&self, w: f64) -> Ref<Sculpt> {
        self.g.peek().blend.set(w);
        me(self)
    }
    /// Everything added from here to the next group lies on top of the surface so far, but only its light is drawn: every vertex gets a second normal, and
    /// body.vert
    /// turns towards it as far as the marks of the drawn body say. This is how muscles come and go without another mesh.
    pub fn fine(&self) -> Ref<Sculpt> {
        let h: Ref<Group> = Group::new();
        h.cell.set(self.g.peek().cell.get());
        h.mat.set(self.g.peek().mat.get());
        h.blend.set(self.g.peek().blend.get());
        h.sides.set(self.g.peek().sides.get());
        h.ps.add_all(&self.g.peek().ps);
        h.less.add_all(&self.g.peek().less);
        self.g.peek().fine.set(h.clone());
        self.g.set(h.clone());
        me(self)
    }
    pub fn prim(&self, t: i32, bone: &Str, a: &Arr<f64>, b: &Arr<f64>, mut r0: f64, mut r1: f64, col: i32, mat: i32, mut k: f64) -> Ref<Sculpt> {
        let mut a = a.clone();
        let mut b = b.clone();
        let p: Ref<Prim> = Prim::new();
        p.type_.set(t);
        if self.ps.get() != 1. || self.dx.get() != 0. || self.dy.get() != 0. || self.dz.get() != 0. {
            a = arr![(a[0] - self.px.get()) * self.ps.get() + self.px.get() + self.dx.get(), (a[1] - self.py.get()) * self.ps.get() + self.py.get()
                + self.dy.get(), (a[2] - self.pz.get()) * self.ps.get() + self.pz.get() + self.dz.get()];
            if t == 0 || t == 4 {
                b = arr![(b[0] - self.px.get()) * self.ps.get() + self.px.get() + self.dx.get(), (b[1] - self.py.get()) * self.ps.get() + self.py.get()
                    + self.dy.get(), (b[2] - self.pz.get()) * self.ps.get() + self.pz.get() + self.dz.get()];
            } else {
                b = if t == 3 { arr![b[0] * self.ps.get(), b[1], 0.] } else { arr![b[0] * self.ps.get(), b[1] * self.ps.get(), b[2] * self.ps.get()] };
            }
            r0 *= self.ps.get();
            r1 *= self.ps.get();
            k *= self.ps.get();
        }
        p.bone.set(self.rig.id(bone));
        p.a.set(a.clone());
        p.b.set(b.clone());
        p.r0.set(r0);
        p.r1.set(r1);
        p.col.set(col);
        p.mat.set(mat);
        p.k.set(k);
        self.g.peek().ps.add(p.clone());
        self.last.set(p.clone());
        me(self)
    }
    /// Tapered capsule from a to b.
    pub fn cone(&self, bone: &Str, ax: f64, ay: f64, az: f64, bx: f64, by: f64, bz: f64, r0: f64, r1: f64, col: i32, k: f64) -> Ref<Sculpt> {
        self.prim(0, bone, &arr![ax, ay, az], &arr![bx, by, bz], r0, r1, col, self.g.peek().mat.get(), k)
    }
    pub fn ball(&self, bone: &Str, x: f64, y: f64, z: f64, rx: f64, ry: f64, rz: f64, col: i32, k: f64) -> Ref<Sculpt> {
        self.prim(1, bone, &arr![x, y, z], &arr![rx, ry, rz], 0., 0., col, self.g.peek().mat.get(), k)
    }
    /// Box with rounded edges; half sizes and corner radius.
    pub fn box_(&self, bone: &Str, x: f64, y: f64, z: f64, hx: f64, hy: f64, hz: f64, r: f64, col: i32, k: f64) -> Ref<Sculpt> {
        self.prim(2, bone, &arr![x, y, z], &arr![hx, hy, hz], r, 0., col, self.g.peek().mat.get(), k)
    }
    /// Ring (torus) lying flat, squashed in z by f.
    pub fn ring(&self, bone: &Str, x: f64, y: f64, z: f64, R: f64, r: f64, f: f64, col: i32, k: f64) -> Ref<Sculpt> {
        self.prim(3, bone, &arr![x, y, z], &arr![R, f, 0.], r, 0., col, self.g.peek().mat.get(), k)
    }
    pub fn mat(&self, m: i32) -> Ref<Sculpt> {
        self.last.peek().mat.set(m);
        me(self)
    }
    pub fn glow(&self, v: f64) -> Ref<Sculpt> {
        self.last.peek().glow.set(v as f32);
        me(self)
    }
    pub fn tint(&self, slot: i32) -> Ref<Sculpt> {
        self.last.peek().tint.set(slot);
        me(self)
    }
    /// Marks the last volume as belonging to a zone (1 to 15) that can be left out when drawing, for example skin under clothes.
    pub fn zone(&self, z: i32) -> Ref<Sculpt> {
        self.last.peek().zone.set(z);
        me(self)
    }
    /// Puts every volume of the current surface into a zone.
    pub fn zones(&self, zone: i32) -> Ref<Sculpt> {
        for p in self.g.peek().ps.look() { p.zone.set(zone); }
        me(self)
    }
    /// Gives every volume of the current surface the same tint and zone.
    pub fn every(&self, tint: i32, zone: i32) -> Ref<Sculpt> {
        for p in self.g.peek().ps.look() {
            p.tint.set(tint);
            p.zone.set(zone);
        }
        me(self)
    }
    /// Left and right of this surface never melt into each other: legs stay two legs. Only for surfaces that are the same on both sides.
    pub fn sides(&self) -> Ref<Sculpt> {
        self.g.peek().sides.set(true);
        me(self)
    }
    /// Everything of this surface between two heights takes another tint: seams, hems and stripes that lie perfectly flat.
    pub fn band(&self, y0: f64, y1: f64, tint: i32) -> Ref<Sculpt> {
        self.g.peek().bands.add(arr![y0, y1, tint as f64]);
        me(self)
    }
    /// Multiplies the colour of every volume from there on.
    pub fn dye(&self, c: i32, from: i32) -> Ref<Sculpt> {
        {
            let mut i: i32 = from;
            while i < self.g.peek().ps.size() {
                let p: Ref<Prim> = self.g.peek().ps.get(i);
                let mut r: i32 = 0;
                for k in (0..24).step_by(8) { r |= (p.col.get() >> k & 255) * (c >> k & 255) / 255 << k; }
                p.col.set(r);
                p.tint.set(0);
                i += 1;
            }
        }
        me(self)
    }
    /// How many volumes the current surface has, for every(tint, zone, from): only volumes added since then are changed.
    pub fn count(&self) -> i32 { self.g.peek().ps.size() }
    pub fn every_3(&self, tint: i32, zone: i32, from: i32) -> Ref<Sculpt> {
        {
            let mut i: i32 = from;
            while i < self.g.peek().ps.size() {
                self.g.peek().ps.at(i).tint.set(tint);
                self.g.peek().ps.at(i).zone.set(zone);
                i += 1;
            }
        }
        me(self)
    }
    /// Another surface, this much larger all around: hair on a head, plate on a chest. The other one is given where it finally is, not moved by about; middle
    /// and half sizes only say where to look.
    pub fn over(&self, bone: &Str, other: &Ref<Group>, by: f64, cx: f64, cy: f64, cz: f64, hx: f64, hy: f64, hz: f64, col: i32, k: f64) -> Ref<Sculpt> {
        self.prim(1, bone, &arr![cx, cy, cz], &arr![hx, hy, hz], 0., 0., col, self.g.peek().mat.get(), k);
        self.last.peek().type_.set(6);
        self.last.peek().of.set(other.clone());
        self.last.peek().r0.set(by);
        me(self)
    }
    /// The volumes so far only say which bones, zones and colours belong where: the surface itself is that of a finished body, thick metres further out. share
    /// (0 to 1) says how much of it
    /// counts at a place. With some thickness it is cloth, which also stays outside of its own volumes. Volumes added later lie on top as usual.
    pub fn given(&self, b: &Ref<crate::engine::anim::body::Body>, thick: f64, share: &Fun<dyn Fn(f64, f64, f64) -> f64>) -> Ref<Sculpt> {
        self.g.peek().given.set(b.clone());
        self.g.peek().thick.set(thick);
        self.g.peek().base.set(self.g.peek().ps.size());
        self.g.peek().share.set(share.clone());
        me(self)
    }
    /// The current surface is a garment for this body: wherever the skin would come nearer than gap to its outside, or through it by up to reach metres, the
    /// cloth goes around the body instead.
    pub fn cover(&self, b: &Ref<crate::engine::anim::body::Body>, gap: f64, reach: f64) -> Ref<Sculpt> {
        self.g.peek().hull.set(b.clone());
        self.g.peek().hull_gap.set(gap);
        self.g.peek().hull_in.set(reach);
        me(self)
    }
    /// Small things sewn onto a garment, belts and cuffs, on every surface without a cover(): whatever would sink into the cloth over this body is moved out
    /// until it lies gap metres
    /// from the skin. Things that hang far off or are large keep their place.
    pub fn lift(&self, b: &Ref<crate::engine::anim::body::Body>, gap: f64) -> Ref<Sculpt> {
        for h in self.gs.look() {
            if h.hull.peek().is_null() && h.given.peek().is_null() {
                for p in h.ps.look() {
                    let disc: bool = p.type_.get() == 1 && Sculpt::centre(b, p, gap) && p.b.peek()[1] < 0.024 && p.b.peek()[0] > 0.030 && p.b.peek()[2] > 0.030;
                    // cuffs: towards the side where the limb is, then a little wider
                    if p.type_.get() == 3 || disc {
                        let f: f64 = if p.type_.get() == 3 { p.b.peek()[1] } else { p.b.peek()[2] / p.b.peek()[0] };
                        let mut R: f64 = p.b.peek()[0];
                        let in_: f64 = if p.type_.get() == 3 { 0. } else { 0.004 };
                        let turn: Arr<f64> = if p.q.peek().is_null() { Arr::NULL } else { Q::inv(p.q.peek()) };
                        for it in 0..3 {
                            let mut most: f64 = 0.;
                            for i in 0..24 {
                                let a: f64 = i as f64 * PI / 12.;
                                let X: f64 = a.sin() * R;
                                let Z: f64 = a.cos() * R * f;
                                let r: Arr<f64> = if turn.is_null() { arr![X, 0., Z] } else { Q::rot(&turn, X, 0., Z) };
                                let e: f64 = b.at(p.a.peek()[0] + r[0], p.a.peek()[1] + r[1], p.a.peek()[2] + r[2]);
                                if e > -0.035 { most = rt::names::max(most, gap + in_ - e); }
                            }
                            R += min(0.02, most);
                            if R > p.b.peek()[0] + 0.012 {
                                R = p.b.peek()[0] + 0.012;
                                break;
                            }
                        }
                        if R > p.b.peek()[0] {
                            p.b.set(p.b.peek().copy());
                            if disc { p.b.peek().mul(2, R / p.b.peek()[0]); }
                            p.b.peek().set(0, R);
                        }
                    } else if p.type_.get() == 0 && rt::names::max(p.r0.get(), p.r1.get()) < 0.024 {
                        let u: Arr<f64> = Sculpt::out(b, p.a.peek(), gap);
                        let v: Arr<f64> = Sculpt::out(b, p.b.peek(), gap);
                        p.a.set(u.clone());
                        p.b.set(v.clone());
                    } else if (p.type_.get() == 1 || p.type_.get() == 2) && min(p.b.peek()[0], min(p.b.peek()[1], p.b.peek()[2])) < 0.020
                        && rt::names::max(p.b.peek()[0], rt::names::max(p.b.peek()[1], p.b.peek()[2])) < 0.050 { p.a.set(Sculpt::out(b, p.a.peek(), gap)); }
                }
            }
        }
        me(self)
    }
    pub fn centre(b: &Ref<crate::engine::anim::body::Body>, p: &Ref<Prim>, gap: f64) -> bool {
        if !(p.b.peek()[1] < 0.024 && p.b.peek()[0] > 0.030 && p.b.peek()[2] > 0.030 && p.b.peek()[0] < 0.11) { return true; }
        let turn: Arr<f64> = if p.q.peek().is_null() { Arr::NULL } else { Q::inv(p.q.peek()) };
        for it in 0..3 {
            let mut sx: f64 = 0.;
            let mut sy: f64 = 0.;
            let mut sz: f64 = 0.;
            for i in 0..24 {
                let a: f64 = i as f64 * PI / 12.;
                let X: f64 = a.sin();
                let Z: f64 = a.cos();
                let r: Arr<f64> = if turn.is_null() { arr![X, 0., Z] } else { Q::rot(&turn, X, 0., Z) };
                let e: f64 = rt::names::max(-0.02, min(0.03, gap - b.at(p.a.peek()[0] + r[0] * p.b.peek()[0], p.a.peek()[1] + r[1] * p.b.peek()[0],
                    p.a.peek()[2] + r[2] * p.b.peek()[0])));
                sx += r[0] * e;
                sy += r[1] * e;
                sz += r[2] * e;
            }
            p.a.set(arr![p.a.peek()[0] + sx / 12., p.a.peek()[1] + sy / 12., p.a.peek()[2] + sz / 12.]);
        }
        true
    }
    pub fn out(b: &Ref<crate::engine::anim::body::Body>, p: &Arr<f64>, gap: f64) -> Arr<f64> {
        let o: Arr<f64> = p.copy();
        for i in 0..4 {
            let e: f64 = gap - b.at(o[0], o[1], o[2]);
            let h: f64 = 0.004;
            if e <= 0. || e > gap + 0.040 { break; }
            let x: f64 = b.at(o[0] + h, o[1], o[2]) - b.at(o[0] - h, o[1], o[2]);
            let y: f64 = b.at(o[0], o[1] + h, o[2]) - b.at(o[0], o[1] - h, o[2]);
            let z: f64 = b.at(o[0], o[1], o[2] + h) - b.at(o[0], o[1], o[2] - h);
            let l: f64 = (x * x + y * y + z * z).sqrt();
            if l < 1e-6 { break; }
            o.add(0, x / l * e);
            o.add(1, y / l * e);
            o.add(2, z / l * e);
        }
        o
    }
    /// Below a height the current surface keeps its bones, soft metres further up it belongs to the head: the same way as a head put there with visage().
    pub fn throat(&self, y: f64, soft: f64) -> Ref<Sculpt> {
        self.g.peek().throat.set(y);
        self.g.peek().throat_soft.set(soft);
        me(self)
    }
    /// The current surface follows the bones just as the skin below it does, so that nothing of that skin can come through, whatever shape the body has.
    pub fn like(&self, skin: &Ref<Group>) -> Ref<Sculpt> {
        self.g.peek().like.set(skin.clone());
        me(self)
    }
    /// Cuts the current surface off along a border given in the space of the volumes (moved with about).
    pub fn limit(&self, l: &Fun<dyn Fn(f64, f64, f64) -> f64>) -> Ref<Sculpt> {
        let X: f64 = self.px.get();
        let Y: f64 = self.py.get();
        let Z: f64 = self.pz.get();
        let k: f64 = self.ps.get();
        let a: f64 = self.dx.get();
        let b: f64 = self.dy.get();
        let c: f64 = self.dz.get();
        self.g.peek().limit.set({
            let l = l.clone();
            fun!(move |x: f64, y: f64, z: f64| (l)((x - a - X) / k + X, (y - b - Y) / k + Y, (z - c - Z) / k + Z) * k)
        });
        me(self)
    }
    /// The current surface, to measure it later with probe().
    pub fn current(&self) -> Ref<Group> { self.g.get() }
    /// How far one can go from a point inside a surface until leaving it for the last time, 0 when never inside.
    pub fn probe(g: &Ref<Group>, x: f64, y: f64, z: f64, dx: f64, dy: f64, dz: f64, max: f64) -> f64 {
        let mut r: f64 = 0.;
        {
            let mut t: f64 = 0.;
            while t < max {
                if Sculpt::field(g, x + dx * t, y + dy * t, z + dz * t) < 0. { r = t; }
                t += 0.001;
            }
        }
        r
    }
    pub fn turn(&self, x: f64, y: f64, z: f64) -> Ref<Sculpt> {
        self.last.peek().q.set(Q::inv(&Q::euler(x, y, z)));
        me(self)
    }
    /// A cloth panel from a to b: half widths at both ends, half thickness, and how deep its folds are at the lower end.
    pub fn sheet(&self, bone: &Str, ax: f64, ay: f64, az: f64, bx: f64, by: f64, bz: f64, w0: f64, w1: f64, thick: f64, fold: f64, col: i32,
        k: f64) -> Ref<Sculpt> {
        self.a(&arr![ax, ay, az, bx, by, bz]);
        self.prim(4, bone, &arr![ax, ay, az], &arr![bx, by, bz], thick, fold, col, self.g.peek().mat.get(), k);
        self.last.peek().sx.set(w0);
        self.last.peek().sy.set(w1);
        self.last.peek().sz.set(fold);
        me(self)
    }
    /// Depth of a sheet's folds at its upper end, so that sheets below each other meet without a step.
    pub fn from(&self, fold: f64) -> Ref<Sculpt> {
        self.last.peek().sz.set(fold);
        me(self)
    }
    pub fn a(&self, v: &Arr<f64>) {
        for d in v.iter() {
            if d.is_nan() { Ex::new(ExKind::IllegalArgument).throw(); }
        }
    }
    /// Everything added after this is scaled around a point and shifted; call with scale 1 and no shift to end it.
    pub fn about(&self, x: f64, y: f64, z: f64, scale: f64, ox: f64, oy: f64, oz: f64) -> Ref<Sculpt> {
        self.px.set(x);
        self.py.set(y);
        self.pz.set(z);
        self.ps.set(scale);
        self.dx.set(ox);
        self.dy.set(oy);
        self.dz.set(oz);
        me(self)
    }
    /// A thin triangle of skin between three points, for wings and fins.
    pub fn fin(&self, bone: &Str, ax: f64, ay: f64, az: f64, bx: f64, by: f64, bz: f64, cx: f64, cy: f64, cz: f64, thick: f64, col: i32,
        k: f64) -> Ref<Sculpt> {
        self.prim(5, bone, &arr![ax, ay, az], &arr![bx, by, bz, cx, cy, cz], thick, 0., col, self.g.peek().mat.get(), k)
    }
    /// Turns the last volume into a hole.
    pub fn hole(&self) -> Ref<Sculpt> {
        self.g.peek().ps.remove(&self.last.get());
        self.g.peek().less.add(self.last.get());
        me(self)
    }
    /// Adds the same volume on the other side (x to -x), with "L" in the bone name replaced by "R".
    pub fn mirror(&self) -> Ref<Sculpt> {
        let p: Ref<Prim> = self.last.get();
        let m: Ref<Prim> = Prim::new();
        let n: Str = self.rig.bones.at(p.bone.get()).name.clone();
        m.type_.set(p.type_.get());
        m.bone.set(if n.ends_with(&s!("L")) { self.rig.id(&cat!(n.substring_to(0, n.len() - 1), "R")) } else { p.bone.get() });
        m.a.set(arr![-p.a.peek()[0], p.a.peek()[1], p.a.peek()[2]]);
        m.sx.set(p.sx.get());
        m.sy.set(p.sy.get());
        m.sz.set(p.sz.get());
        m.b.set(if p.type_.get() == 5 { arr![-p.b.peek()[0], p.b.peek()[1], p.b.peek()[2], -p.b.peek()[3], p.b.peek()[4],
            p.b.peek()[5]] } else if p.type_.get() == 0 || p.type_.get() == 4 { arr![-p.b.peek()[0], p.b.peek()[1],
            p.b.peek()[2]] } else { p.b.peek().copy() });
        m.r0.set(p.r0.get());
        m.r1.set(p.r1.get());
        m.col.set(p.col.get());
        m.mat.set(p.mat.get());
        m.k.set(p.k.get());
        m.tint.set(p.tint.get());
        m.zone.set(p.zone.get());
        m.glow.set(p.glow.get());
        if !p.q.peek().is_null() { m.q.set(arr![p.q.peek()[0], -p.q.peek()[1], -p.q.peek()[2], p.q.peek()[3]]); }
        (if self.g.peek().less.contains(&p) { self.g.peek().less.clone() } else { self.g.peek().ps.clone() }).add(m.clone());
        me(self)
    }
    pub fn d(p: &Ref<Prim>, mut x: f64, mut y: f64, mut z: f64) -> f64 {
        x -= p.a.peek()[0];
        y -= p.a.peek()[1];
        z -= p.a.peek()[2];
        if !p.q.peek().is_null() {
            let r: Arr<f64> = Q::rot(p.q.peek(), x, y, z);
            x = r[0];
            y = r[1];
            z = r[2];
        }
        match p.type_.get() {
            0 => {
                let bx: f64 = p.b.peek()[0] - p.a.peek()[0];
                let by: f64 = p.b.peek()[1] - p.a.peek()[1];
                let bz: f64 = p.b.peek()[2] - p.a.peek()[2];
                let l: f64 = bx * bx + by * by + bz * bz;
                let t: f64 = if l < 1e-12 { 0. } else { rt::names::max(0., min(1., (x * bx + y * by + z * bz) / l)) };
                let qx: f64 = x - bx * t;
                let qy: f64 = y - by * t;
                let qz: f64 = z - bz * t;
                return (qx * qx + qy * qy + qz * qz).sqrt() - (p.r0.get() + (p.r1.get() - p.r0.get()) * t);
            }
            1 => {
                let kx: f64 = x / p.b.peek()[0];
                let ky: f64 = y / p.b.peek()[1];
                let kz: f64 = z / p.b.peek()[2];
                let k0: f64 = (kx * kx + ky * ky + kz * kz).sqrt();
                let k1: f64 = (kx * kx / (p.b.peek()[0] * p.b.peek()[0]) + ky * ky / (p.b.peek()[1] * p.b.peek()[1])
                    + kz * kz / (p.b.peek()[2] * p.b.peek()[2])).sqrt();
                return if k1 < 1e-9 { -min(p.b.peek()[0], min(p.b.peek()[1], p.b.peek()[2])) } else { k0 * (k0 - 1.) / k1 };
            }
            2 => {
                let qx: f64 = x.abs() - p.b.peek()[0] + p.r0.get();
                let qy: f64 = y.abs() - p.b.peek()[1] + p.r0.get();
                let qz: f64 = z.abs() - p.b.peek()[2] + p.r0.get();
                let o: f64 = (Sculpt::sq(rt::names::max(qx, 0.)) + Sculpt::sq(rt::names::max(qy, 0.)) + Sculpt::sq(rt::names::max(qz, 0.))).sqrt();
                return o + min(rt::names::max(qx, rt::names::max(qy, qz)), 0.) - p.r0.get();
            }
            4 => {
                let bx: f64 = p.b.peek()[0] - p.a.peek()[0];
                let by: f64 = p.b.peek()[1] - p.a.peek()[1];
                let bz: f64 = p.b.peek()[2] - p.a.peek()[2];
                let L: f64 = (by * by + bz * bz).sqrt();
                let t: f64 = (y * by + z * bz) / (L * L);
                let c: f64 = rt::names::max(0., min(1., t));
                let px: f64 = x - bx * c;
                let w: f64 = p.sx.get() + (p.sy.get() - p.sx.get()) * c;
                let mut e: f64 = (y * bz - z * by) / L;
                let along: f64 = rt::names::max(-t, t - 1.) * L;
                e -= (p.sz.get() + (p.r1.get() - p.sz.get()) * c) * (px * 62.).cos();
                let qx: f64 = px.abs() - w + p.r0.get();
                let qe: f64 = e.abs() - p.r0.get() * 0.3;
                let qa: f64 = along + p.r0.get() * 0.3;
                return (Sculpt::sq(rt::names::max(qx, 0.)) + Sculpt::sq(rt::names::max(qe, 0.)) + Sculpt::sq(rt::names::max(qa, 0.))).sqrt() + min(0.,
                    rt::names::max(qx, rt::names::max(qe, qa))) - p.r0.get() * 0.7;
            }
            5 => { return Sculpt::triangle(p, x, y, z) - p.r0.get(); }
            6 => {
                return Sculpt::field(p.of.peek(), x + p.a.peek()[0], y + p.a.peek()[1], z + p.a.peek()[2]) - p.r0.get();
            }
            _ => {
                let zz: f64 = z / p.b.peek()[1];
                let q: f64 = (x * x + zz * zz).sqrt() - p.b.peek()[0];
                return (q * q + y * y).sqrt() - p.r0.get();
            }
        }
    }
    pub fn sq(v: f64) -> f64 { v * v }
    /// Distance to the triangle of a fin; x, y and z are measured from its first corner.
    pub fn triangle(p: &Ref<Prim>, x: f64, y: f64, z: f64) -> f64 {
        let bx: f64 = p.b.peek()[0] - p.a.peek()[0];
        let by: f64 = p.b.peek()[1] - p.a.peek()[1];
        let bz: f64 = p.b.peek()[2] - p.a.peek()[2];
        let cx: f64 = p.b.peek()[3] - p.a.peek()[0];
        let cy: f64 = p.b.peek()[4] - p.a.peek()[1];
        let cz: f64 = p.b.peek()[5] - p.a.peek()[2];
        let bb: f64 = bx * bx + by * by + bz * bz;
        let cc: f64 = cx * cx + cy * cy + cz * cz;
        let bc: f64 = bx * cx + by * cy + bz * cz;
        let pb: f64 = x * bx + y * by + z * bz;
        let pc: f64 = x * cx + y * cy + z * cz;
        let D: f64 = bb * cc - bc * bc;
        let u: f64 = (cc * pb - bc * pc) / D;
        let v: f64 = (bb * pc - bc * pb) / D;
        if u >= 0. && v >= 0. && u + v <= 1. {
            return (Sculpt::sq(x - bx * u - cx * v) + Sculpt::sq(y - by * u - cy * v) + Sculpt::sq(z - bz * u - cz * v)).sqrt();
        }
        min(Sculpt::edge(x, y, z, bx, by, bz), min(Sculpt::edge(x, y, z, cx, cy, cz), Sculpt::edge(x - bx, y - by, z - bz, cx - bx, cy - by, cz - bz))).sqrt()
    }
    pub fn edge(x: f64, y: f64, z: f64, ex: f64, ey: f64, ez: f64) -> f64 {
        let t: f64 = rt::names::max(0., min(1., (x * ex + y * ey + z * ez) / (ex * ex + ey * ey + ez * ez)));
        Sculpt::sq(x - ex * t) + Sculpt::sq(y - ey * t) + Sculpt::sq(z - ez * t)
    }
    pub fn field(g: &Ref<Group>, x: f64, y: f64, z: f64) -> f64 {
        let mut m: f64 = 1e9;
        let mut at: i32 = 0;
        for p in g.ps.look() {
            if !g.given.peek().is_null() && rt::num::inc(&mut at) == g.base.get() { m = Sculpt::own(g, m, x, y, z); }
            if g.sides.get() && x * p.a.peek()[0] < 0. { continue; }
            let e: f64 = Sculpt::d(p, x, y, z);
            let k: f64 = p.k.get();
            if k <= 0. || m > 1e8 { m = min(m, e); } else {
                let h: f64 = rt::names::max(k - (m - e).abs(), 0.) / k;
                m = min(m, e) - h * h * k * 0.25;
            }
        }
        if !g.given.peek().is_null() && at == g.base.get() { m = Sculpt::own(g, m, x, y, z); }
        if !g.hull.peek().is_null() && m < g.hull_in.get() + 0.02 {
            let e: f64 = rt::names::max(g.hull.peek().at(x, y, z) - g.hull_gap.get(), m - g.hull_in.get());
            let h: f64 = rt::names::max(0.012 - (m - e).abs(), 0.) / 0.012;
            m = min(m, e) - h * h * 0.003;
        }
        for p in g.less.look() { m = rt::names::max(m, -Sculpt::d(p, x, y, z)); }
        if g.limit.peek().is_null() { m } else { rt::names::max(m, (g.limit.get())(x, y, z)) }
    }
    /// How far the volumes of the fine surface stand out above the plain ones near a place of a finished body: the same muscles, wherever its skin is.
    pub fn relief(g: &Ref<Group>, mut x: f64, mut y: f64, mut z: f64, n: &Arr<f64>) -> f64 {
        for it in 0..4 {
            let e: f64 = rt::names::max(-0.03, min(0.03, Sculpt::plain(g, x, y, z)));
            x -= n[0] * e;
            y -= n[1] * e;
            z -= n[2] * e;
        }
        rt::names::max(0., min(0.014, Sculpt::plain(g, x, y, z) - Sculpt::field(g.fine.peek(), x, y, z)))
    }
    pub fn plain(g: &Ref<Group>, x: f64, y: f64, z: f64) -> f64 {
        if g.bare.peek().is_null() {
            let q: Ref<Group> = Group::new();
            q.ps.add_all(&g.ps);
            q.sides.set(g.sides.get());
            g.bare.set(q.clone());
        }
        Sculpt::field(g.bare.peek(), x, y, z)
    }
    pub fn raised(g: &Ref<Group>, x: f64, y: f64, z: f64, n: &Arr<f64>, c: f64) -> i32 {
        let mut ax: f64 = if n[1].abs() < 0.9 { -n[2] } else { 0. };
        let mut ay: f64 = if n[1].abs() < 0.9 { 0. } else { n[2] };
        let mut az: f64 = if n[1].abs() < 0.9 { n[0] } else { -n[1] };
        let l: f64 = (ax * ax + ay * ay + az * az).sqrt();
        ax /= l;
        ay /= l;
        az /= l;
        let bx: f64 = n[1] * az - n[2] * ay;
        let by: f64 = n[2] * ax - n[0] * az;
        let bz: f64 = n[0] * ay - n[1] * ax;
        let e: f64 = c;
        let mut u: f64 = (Sculpt::relief(g, x + ax * e, y + ay * e, z + az * e, n) - Sculpt::relief(g, x - ax * e, y - ay * e, z - az * e, n)) / (2. * e);
        let mut v: f64 = (Sculpt::relief(g, x + bx * e, y + by * e, z + bz * e, n) - Sculpt::relief(g, x - bx * e, y - by * e, z - bz * e, n)) / (2. * e);
        let k: f64 = rt::names::max(1., hypot(u, v) / 0.7);
        u /= k;
        v /= k;
        Sculpt::oct(n[0] - ax * u - bx * v, n[1] - ay * u - by * v, n[2] - az * u - bz * v)
    }
    pub fn own(g: &Ref<Group>, m: f64, x: f64, y: f64, z: f64) -> f64 {
        let o: f64 = Sculpt::mix_5(g, m, x, y, z);
        // cloth lies on the shoulders and never stands off them
        if g.thick.get() > 0. && y > 1.20 {
            rt::names::max(o, g.given.peek().at(x, y, z) - g.thick.get() - 0.004 - 0.03 * (1. - Sculpt::soft(1.20, 1.28, y)))
        } else { o }
    }
    pub fn mix_5(g: &Ref<Group>, m: f64, x: f64, y: f64, z: f64) -> f64 {
        let w: f64 = (g.share.get())(x, y, z) * (1. - Sculpt::soft(0.055, 0.085, m));
        if w <= 0. { return m; }
        let mut b: f64 = g.given.peek().at(x, y, z) - g.thick.get();
        if g.thick.get() > 0. { b = min(b, m); }
        m + (b - m) * w
    }
    pub fn group(&self, g: &Ref<Group>) {
        let mut x0: f64 = 1e9;
        let mut y0: f64 = 1e9;
        let mut z0: f64 = 1e9;
        let mut x1: f64 = -1e9;
        let mut y1: f64 = -1e9;
        let mut z1: f64 = -1e9;
        for p in g.ps.look() {
            let mut e: f64 = Default::default();
            let mut ax: f64 = Default::default();
            let mut ay: f64 = Default::default();
            let mut az: f64 = Default::default();
            if p.type_.get() == 5 {
                for q in arr![p.a.get(), arr![p.b.peek()[0], p.b.peek()[1], p.b.peek()[2]], arr![p.b.peek()[3], p.b.peek()[4], p.b.peek()[5]]].iter() {
                    x0 = min(x0, q[0] - p.r0.get());
                    y0 = min(y0, q[1] - p.r0.get());
                    z0 = min(z0, q[2] - p.r0.get());
                    x1 = rt::names::max(x1, q[0] + p.r0.get());
                    y1 = rt::names::max(y1, q[1] + p.r0.get());
                    z1 = rt::names::max(z1, q[2] + p.r0.get());
                }
            } else if p.type_.get() == 0 || p.type_.get() == 4 {
                e = if p.type_.get() == 4 { rt::names::max(p.sx.get(), p.sy.get()) + p.r0.get() + p.r1.get() } else { rt::names::max(p.r0.get(), p.r1.get()) };
                for q in arr![p.a.get(), p.b.get()].iter() {
                    x0 = min(x0, q[0] - e);
                    y0 = min(y0, q[1] - e);
                    z0 = min(z0, q[2] - e);
                    x1 = rt::names::max(x1, q[0] + e);
                    y1 = rt::names::max(y1, q[1] + e);
                    z1 = rt::names::max(z1, q[2] + e);
                }
            } else {
                if p.type_.get() == 3 {
                    ax = { az = p.b.peek()[0] + p.r0.get(); az };
                    ay = p.r0.get();
                } else {
                    ax = p.b.peek()[0];
                    ay = p.b.peek()[1];
                    az = p.b.peek()[2];
                }
                if !p.q.peek().is_null() {
                    ax = {
                        ay = { az = (ax * ax + ay * ay + az * az).sqrt(); az }; ay
                    };
                }
                x0 = min(x0, p.a.peek()[0] - ax);
                y0 = min(y0, p.a.peek()[1] - ay);
                z0 = min(z0, p.a.peek()[2] - az);
                x1 = rt::names::max(x1, p.a.peek()[0] + ax);
                y1 = rt::names::max(y1, p.a.peek()[1] + ay);
                z1 = rt::names::max(z1, p.a.peek()[2] + az);
            }
        }
        let c: f64 = g.cell.get() * self.detail.get();
        let mut swell: f64 = 0.;
        for p in g.ps.look() { swell = rt::names::max(swell, p.k.get() * 0.26); }
        if !g.given.peek().is_null() { swell += 0.03 + g.thick.get(); }
        if !g.hull.peek().is_null() { swell += g.hull_in.get(); }
        // where volumes melt together they grow a little
        x0 -= c * 2.3 + swell;
        y0 -= c * 2.3 + swell;
        z0 -= c * 2.3 + swell;
        let nx: i32 = ((x1 + swell - x0) / c) as i32 + 4;
        let ny: i32 = ((y1 + swell - y0) / c) as i32 + 4;
        let nz: i32 = ((z1 + swell - z0) / c) as i32 + 4;
        let f: Arr<f32> = Arr::<f32>::new(nx * ny * nz);
        let X0: f64 = x0;
        let Y0: f64 = y0;
        let Z0: f64 = z0;
        let NX: i32 = nx;
        let NY: i32 = ny;
        List::range(0, nz).parallel().for_each(|&k: &i32| {
            for j in 0..NY {
                for i in 0..NX {
                    f.set(i + NX * (j + NY * k), Sculpt::field(g, X0 + i as f64 * c, Y0 + j as f64 * c, Z0 + k as f64 * c) as f32);
                }
            }
        });
        let id: Arr<i32> = Arr::<i32>::new(f.len());
        id.fill(-1);
        let vs: List<Arr<f64>> = List::new();
        let of: Arr<i32> = arr![0, 1, nx, nx + 1, nx * ny, nx * ny + 1, nx * ny + nx, nx * ny + nx + 1];
        let ed: Arr<Arr<i32>> = arr![arr![0, 1], arr![2, 3], arr![4, 5], arr![6, 7], arr![0, 2], arr![1, 3], arr![4, 6], arr![5, 7], arr![0, 4], arr![1, 5],
            arr![2, 6], arr![3, 7]];
        for k in 0..nz - 1 {
            for j in 0..ny - 1 {
                for i in 0..nx - 1 {
                    let o: i32 = i + nx * (j + ny * k);
                    let mut m: i32 = 0;
                    for q in 0..8 {
                        if f[o + of[q]] < 0. { m |= 1_i32 << q; }
                    }
                    if m == 0 || m == 255 { continue; }
                    let mut sx: f64 = 0.;
                    let mut sy: f64 = 0.;
                    let mut sz: f64 = 0.;
                    let mut cn: i32 = 0;
                    for e in ed.slice() {
                        let a: bool = m >> e[0] & 1 != 0;
                        let b: bool = m >> e[1] & 1 != 0;
                        if a == b { continue; }
                        let t: f64 = (f[o + of[e[0]]] / (f[o + of[e[0]]] - f[o + of[e[1]]])) as f64;
                        sx += (e[0] & 1) as f64 + ((e[1] & 1) - (e[0] & 1)) as f64 * t;
                        sy += (e[0] >> 1 & 1) as f64 + ((e[1] >> 1 & 1) - (e[0] >> 1 & 1)) as f64 * t;
                        sz += (e[0] >> 2) as f64 + ((e[1] >> 2) - (e[0] >> 2)) as f64 * t;
                        cn += 1;
                    }
                    let mut px: f64 = x0 + (i as f64 + sx / cn as f64) * c;
                    let mut py: f64 = y0 + (j as f64 + sy / cn as f64) * c;
                    let mut pz: f64 = z0 + (k as f64 + sz / cn as f64) * c;
                    for it in 0..2 {
                        let n: Arr<f64> = Sculpt::grad(g, px, py, pz, c * 0.3);
                        let e: f64 = rt::names::max(-c * 0.6, min(c * 0.6, Sculpt::field(g, px, py, pz)));
                        px -= n[0] * e;
                        py -= n[1] * e;
                        pz -= n[2] * e;
                    }
                    id.set(o, vs.size());
                    vs.add(arr![px, py, pz]);
                }
            }
        }
        // per vertex: attributes, then triangles are sorted into body parts
        let n0: i32 = vs.size();
        let V: Arr<Ref<Vert>> = Arr::<Ref<Vert>>::new(n0);
        if !g.given.peek().is_null() { Sculpt::plain(g, 0., 0., 0.); }
        List::range(0, n0).parallel().for_each(|&i: &i32| { V.set(i, self.vert(g, vs.at(i)[0], vs.at(i)[1], vs.at(i)[2], c)); });
        let st: Arr<i32> = arr![1, nx, nx * ny];
        for k in 1..nz - 1 {
            for j in 1..ny - 1 {
                for i in 1..nx - 1 {
                    let o: i32 = i + nx * (j + ny * k);
                    for a in 0..3 {
                        let s: bool = f[o] < 0.;
                        let t: bool = f[o + st[a]] < 0.;
                        if s == t { continue; }
                        let u: i32 = st[(a + 1) % 3];
                        let w: i32 = st[(a + 2) % 3];
                        let A: i32 = id[o - u - w];
                        let mut B: i32 = id[o - w];
                        let C: i32 = id[o];
                        let mut D: i32 = id[o - u];
                        if A < 0 || B < 0 || C < 0 || D < 0 { continue; }
                        if !s {
                            let q: i32 = B;
                            B = D;
                            D = q;
                        }
                        self.tri(&V[A], &V[B], &V[C]);
                        self.tri(&V[A], &V[C], &V[D]);
                    }
                }
            }
        }
    }
    pub fn grey(c: i32, k: f64) -> i32 {
        (min(255., (c >> 16 & 255) as f64 * k) as i32) << 16 | (min(255., (c >> 8 & 255) as f64 * k) as i32) << 8 | min(255., (c & 255) as f64 * k) as i32
    }
    /// A ribbon of hair through places on its way (x, y, z and the normal of what it lies on), in tint 1. weights holds one number per place and named bone.
    /// wide: its width, twist: how far
    /// it is turned around its own way, seed: which hairs are painted on it, shade: how dark it is, dense: how many hairs (1 as usual), rank: those with a low
    /// one are kept for people far away.
    pub fn ribbon_10(&self, path: &Arr<Arr<f64>>, bones: &Arr<Str>, weights: &Arr<Arr<f64>>, wide: f64, twist: f64, seed: f64, shade: f64, zone: i32,
        dense: f64, rank: f64) -> Ref<Sculpt> {
        let b: Ref<Ribbon> = Ribbon::new();
        b.p.set(Arr::<Arr<f64>>::new(path.len()));
        for i in 0..path.len() {
            let q: Arr<f64> = path[i].clone();
            let o: Arr<f64> = q.copy();
            o.set(0, (q[0] - self.px.get()) * self.ps.get() + self.px.get() + self.dx.get());
            o.set(1, (q[1] - self.py.get()) * self.ps.get() + self.py.get() + self.dy.get());
            o.set(2, (q[2] - self.pz.get()) * self.ps.get() + self.pz.get() + self.dz.get());
            b.p.peek().set(i, o.clone());
        }
        b.bones.set(Arr::<i32>::new(bones.len()));
        for i in 0..bones.len() { b.bones.get().set(i, self.rig.id(&bones[i])); }
        b.w.set(weights.clone());
        b.wide.set(wide * self.ps.get());
        b.twist.set(twist);
        b.seed.set(seed);
        b.shade.set(shade);
        b.zone.set(zone);
        b.dense.set(dense);
        b.rank.set(rank);
        self.ribbons.add(b.clone());
        me(self)
    }
    pub fn ribbon(&self, b: &Ref<Ribbon>) {
        if b.rank.get() * self.detail.get() * self.detail.get() > 1.0001 { return; }
        let S: i32 = b.p.peek().len() - 1;
        let step: i32 = if self.detail.get() > 1.5 && S > 5 { 2 } else { 1 };
        let mut before: i32 = 0;
        let part: i32 = self.rig.bones.at(b.bones.peek()[0]).part.get();
        let half: f64 = b.wide.get() * 0.5 * (if self.detail.get() > 1. { self.detail.get() * 0.85 } else { 1. });
        let mut len: f64 = 0.;
        let run: Arr<f64> = Arr::<f64>::new(S + 1);
        for i in 1..=S {
            run.set(i, {
                len += (Sculpt::sq(b.p.peek()[i][0] - b.p.peek()[i - 1][0]) + Sculpt::sq(b.p.peek()[i][1] - b.p.peek()[i - 1][1])
                    + Sculpt::sq(b.p.peek()[i][2] - b.p.peek()[i - 1][2])).sqrt(); len
            });
        }
        let mut first: bool = true;
        {
            let mut i: i32 = 0;
            loop {
                let p: Arr<f64> = b.p.peek()[i].clone();
                let q: Arr<f64> = b.p.peek()[rt::names::max(0, i - 1)].clone();
                let o: Arr<f64> = b.p.peek()[min(S, i + 1)].clone();
                let tx: f64 = o[0] - q[0];
                let ty: f64 = o[1] - q[1];
                let tz: f64 = o[2] - q[2];
                let ax: f64 = p[4] * tz - p[5] * ty;
                let ay: f64 = p[5] * tx - p[3] * tz;
                let az: f64 = p[3] * ty - p[4] * tx;
                let l: f64 = (ax * ax + ay * ay + az * az).sqrt() + 1e-12;
                let ct: f64 = b.twist.get().cos();
                let st: f64 = b.twist.get().sin();
                let t: f64 = if len < 1e-9 { 0. } else { run[i] / len };
                let sx: f64 = ax / l * ct + p[3] * st;
                let sy: f64 = ay / l * ct + p[4] * st;
                let sz: f64 = az / l * ct + p[5] * st;
                let h: f64 = half * (if t < 0.25 { 0.72 + 1.12 * t } else { 1. - 0.62 * (t - 0.25) / 0.75 });
                let col: i32 = Sculpt::grey(0xffffff, b.shade.get() * (0.90 + 0.10 * min(1., t * 3.)));
                let mut B: i32 = 0;
                let mut W: i32 = 0;
                let mut left: i32 = 255;
                let mut sum: f64 = 0.;
                let top: Arr<i32> = Arr::<i32>::new(min(4, b.bones.peek().len()));
                let bw: Arr<f64> = b.w.peek()[i].copy();
                for k in 0..top.len() {
                    let mut m: i32 = 0;
                    for e in 1..bw.len() {
                        if bw[e] > bw[m] { m = e; }
                    }
                    top.set(k, m);
                    sum += bw[m];
                    bw.set(m, -1.);
                }
                for k in (0..=top.len() - 1).rev() {
                    let e: i32 = if k == 0 { left } else { round(b.w.peek()[i][top[k]] / sum * 255.) as i32 };
                    left -= e;
                    W |= e << k * 8;
                    B |= b.bones.peek()[top[k]] << k * 8;
                }
                let id: i32 = self.nv.get();
                for e in (-1..=1).step_by(2) {
                    self.raw(p[0] + sx * h * e as f64, p[1] + sy * h * e as f64, p[2] + sz * h * e as f64, p[3] + sx * 0.30 * e as f64, p[4]
                        + sy * 0.30 * e as f64, p[5] + sz * 0.30 * e as f64, col, b.seed.get(), B, W, part, 0, 1 | b.zone.get() << 2, Sculpt::STRAND, 0,
                        if e < 0 { 0. } else { b.dense.get() }, 0.16 * min(1., run[i] / 0.012) + 0.29 * t + 0.55 * (1. - min(1., (len - run[i]) / min(0.065,
                        len * 0.55))));
                }
                if !first {
                    self.idx(before, before + 1, id + 1);
                    self.idx(before, id + 1, id);
                }
                first = false;
                before = id;
                if i == S { break; }
                i = min(S, i + step);
            }
        }
    }
    /// The dark ground below ribbons of hair, as corners (x, y, z, normal) and triangles, in tint 1. far: only for the light version, otherwise only for the
    /// full one.
    pub fn web_7(&self, p: &Arr<Arr<f64>>, t: &Arr<i32>, bones: &Arr<Str>, weights: &Arr<Arr<f64>>, shade: f64, zone: &Arr<i32>, far: bool) -> Ref<Sculpt> {
        let b: Ref<Web> = Web::new();
        b.p.set(Arr::<Arr<f64>>::new(p.len()));
        for i in 0..p.len() {
            let q: Arr<f64> = p[i].clone();
            let o: Arr<f64> = q.copy();
            o.set(0, (q[0] - self.px.get()) * self.ps.get() + self.px.get() + self.dx.get());
            o.set(1, (q[1] - self.py.get()) * self.ps.get() + self.py.get() + self.dy.get());
            o.set(2, (q[2] - self.pz.get()) * self.ps.get() + self.pz.get() + self.dz.get());
            b.p.peek().set(i, o.clone());
        }
        b.bones.set(Arr::<i32>::new(bones.len()));
        for i in 0..bones.len() { b.bones.get().set(i, self.rig.id(&bones[i])); }
        b.t.set(t.clone());
        b.w.set(weights.clone());
        b.shade.set(shade);
        b.zone.set(zone.clone());
        b.far.set(far);
        self.webs.add(b.clone());
        me(self)
    }
    pub fn web(&self, b: &Ref<Web>) {
        if b.far.get() != (self.detail.get() > 1.5) { return; }
        let first: i32 = self.nv.get();
        let col: i32 = Sculpt::grey(0xffffff, b.shade.get());
        let part: i32 = self.rig.bones.at(b.bones.peek()[0]).part.get();
        {
            let mut i: i32 = 0;
            while i < b.p.peek().len() {
                let p: Arr<f64> = b.p.peek()[i].clone();
                let w: Arr<f64> = Arr::<f64>::new(self.rig.size());
                {
                    let mut k: i32 = 0;
                    while k < b.bones.peek().len() {
                        w.add(b.bones.peek()[k], b.w.peek()[i][k]);
                        k += 1;
                    }
                }
                let bi: Arr<i32> = arr![0, 0, 0, 0];
                let bw: Arr<f64> = Arr::<f64>::new(4);
                Sculpt::most(&w, &bi, &bw);
                let all: f64 = bw[0] + bw[1] + bw[2] + bw[3];
                let mut left: i32 = 255;
                let mut W: i32 = 0;
                let mut B: i32 = 0;
                for k in (0..=3).rev() {
                    let q: i32 = if k == 0 { left } else { round(bw[k] / all * 255.) as i32 };
                    left -= q;
                    W |= q << k * 8;
                    B |= bi[k] << k * 8;
                }
                self.raw(p[0], p[1], p[2], p[3], p[4], p[5], col, 0., B, W, part, 0, 1 | b.zone.peek()[i] << 2, Sculpt::HAIR, 0, 0., 0.);
                i += 1;
            }
        }
        {
            let mut i: i32 = 0;
            while i < b.t.peek().len() {
                self.idx(first + b.t.peek()[i], first + b.t.peek()[i + 1], first + b.t.peek()[i + 2]);
                i += 3;
            }
        }
    }
    /// A living head from a finished mesh, k times as large and moved up. Below the height neck it belongs to the chest, soft metres further up only to the
    /// head.
    /// ears: 0 long, 1 pointed, 2 as they are in the mesh.
    pub fn visage_7(&self, v: &Ref<Visage>, ears: i32, tint: i32, k: f64, up: f64, neck: f64, soft: f64) -> Ref<Sculpt> {
        let b: Ref<Look> = Look::new();
        b.v.set(v.clone());
        b.ears.set(ears);
        b.tint.set(tint);
        b.k.set(k);
        b.up.set(up);
        b.neck.set(neck);
        b.soft.set(soft);
        self.looks.add(b.clone());
        me(self)
    }
    pub fn unit(v: f64, most: f64) -> i32 { round(rt::names::max(0., min(1., v / most)) * 255.) as i32 }
    pub fn visage(&self, b: &Ref<Look>) {
        let head: i32 = self.rig.id(&s!("head"));
        let chest: i32 = self.rig.id(&s!("chest"));
        let cut: f64 = self.rig.bones.at(head).y.get();
        for p in b.v.peek().level[if self.detail.get() > 1.5 { 1 } else { 0 }].slice() {
            let n: i32 = p.v.peek().len() / Visage::N;
            let N: i32 = Visage::N;
            let v: Arr<f32> = p.v.peek().copy();
            let skin: bool = p.kind.get() == Visage::SKIN;
            if skin && b.ears.get() < 2 { Sculpt::ears(&v, p.t.peek(), b.ears.get()); }
            let at: Arr<Arr<i32>> = grid![i32; 2, n];
            at[0].clone().fill(-1);
            at[1].clone().fill(-1);
            {
                let mut i: i32 = 0;
                while i < p.t.peek().len() {
                    let mut y: f64 = 0.;
                    for e in 0..3 { y += (v[p.t.peek()[i + e] * N + 1] as f64 * b.k.get() + b.up.get()) / 3.; }
                    let part: i32 = if y < cut { self.rig.bones.at(chest).part.get() } else { self.rig.bones.at(head).part.get() };
                    let s: i32 = if y < cut { 0 } else { 1 };
                    let q: Arr<i32> = Arr::<i32>::new(3);
                    for e in 0_i32..3 {
                        let j: i32 = p.t.peek()[i + e];
                        let o: i32 = j * N;
                        if at[s][j] < 0 {
                            let w: Arr<f64> = Arr::<f64>::new(self.rig.size());
                            let X: f64 = v[o] as f64 * b.k.get();
                            let Y: f64 = v[o + 1] as f64 * b.k.get() + b.up.get();
                            let Z: f64 = v[o + 2] as f64 * b.k.get();
                            let t: f64 = if skin { Sculpt::soft(b.neck.get(), b.neck.get() + b.soft.get(), Y) } else { 1. };
                            w.set(head, t);
                            w.set(chest, 1. - t);
                            let pk: Arr<i32> = self.weigh(X, Y, Z, &w);
                            let ear: bool = skin && v[o].abs() as f64 > 0.092 && (v[o + 1] as f64) < 1.66 && v[o + 1] as f64 > 1.52;
                            let id: i32 = self.raw(X, Y, Z, v[o + 3] as f64, v[o + 4] as f64, v[o + 5] as f64, 0, 0., pk[0], pk[1], part, 0,
                                (if skin { b.tint.get() } else { 0 }) | (if ear { 11 } else { 0 }) << 2, Sculpt::LIVING + p.kind.get(),
                                if p.kind.get() == Visage::LASH { v[o + 13] as i32 } else { 0 }, 0., 0.);
                            at[s].set(j, id);
                            let a: i32 = Sculpt::unit(v[o + 6] as f64, 0.25) | Sculpt::unit(v[o + 7] as f64, 0.25) << 8 | Sculpt::unit(v[o + 8] as f64,
                                1.) << 16 | Sculpt::unit(v[o + 10] as f64, 0.25) << 24;
                            let mut c: i32 = Default::default();
                            if skin { c = Sculpt::unit(v[o + 9] as f64, 1.) | Sculpt::unit(v[o + 11] as f64 * 0.5 + 0.5,
                                1.) << 8; } else if p.kind.get() == Visage::MOUTH {
                                c = Sculpt::unit(v[o + 11] as f64, 1.) | Sculpt::unit(v[o + 12] as f64, 1.) << 8 | Sculpt::unit(v[o + 13] as f64, 1.) << 16;
                            } else {
                                c = (rt::names::max(0., min(1., v[o + 11])) * 16384.) as i32 | ((rt::names::max(0., min(1., v[o + 12])) * 16384.) as i32) << 16;
                            }
                            self.v.peek().set(id * 9 + 4, a);
                            self.v.peek().set(id * 9 + 8, c);
                        }
                        q.set(e, at[s][j]);
                    }
                    self.idx(q[0], q[1], q[2]);
                    i += 3;
                }
            }
        }
    }
    /// Draws the ears out into points.
    pub fn ears(v: &Arr<f32>, t: &Arr<i32>, kind: i32) {
        let N: i32 = Visage::N;
        let moved: Arr<bool> = Arr::<bool>::new(v.len() / N);
        for i in 0_i32..moved.len() {
            let o: i32 = i * N;
            let x: f64 = v[o].abs() as f64;
            let y: f64 = v[o + 1] as f64;
            let m: f64 = Sculpt::soft(0.0910, 0.1010, x) * Sculpt::soft(1.532, 1.552, y) * (1. - Sculpt::soft(1.606, 1.620, y));
            let u: f64 = Sculpt::soft(1.566, 1.612, y);
            if m <= 0. { continue; }
            moved.set(i, true);
            let s: f64 = signum(v[o]) as f64 * m;
            let a: f64 = u * u.sqrt();
            if kind == 0 {
                v.set(o, (v[o] as f64 + s * 0.066 * a) as f32);
                v.set(o + 1, (v[o + 1] as f64 + m * 0.034 * a) as f32);
                v.set(o + 2, (v[o + 2] as f64 - m * 0.046 * a) as f32);
            } else {
                v.set(o, (v[o] as f64 + s * 0.014 * a) as f32);
                v.set(o + 1, (v[o + 1] as f64 + m * 0.026 * a) as f32);
                v.set(o + 2, (v[o + 2] as f64 - m * 0.016 * a) as f32);
            }
        }
        let n: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(moved.len());
        for i in (0..t.len()).step_by(3) {
            let a: i32 = t[i] * N;
            let b: i32 = t[i + 1] * N;
            let c: i32 = t[i + 2] * N;
            if !moved[t[i]] && !moved[t[i + 1]] && !moved[t[i + 2]] { continue; }
            let ux: f64 = (v[b] - v[a]) as f64;
            let uy: f64 = (v[b + 1] - v[a + 1]) as f64;
            let uz: f64 = (v[b + 2] - v[a + 2]) as f64;
            let wx: f64 = (v[c] - v[a]) as f64;
            let wy: f64 = (v[c + 1] - v[a + 1]) as f64;
            let wz: f64 = (v[c + 2] - v[a + 2]) as f64;
            let x: f64 = uy * wz - uz * wy;
            let y: f64 = uz * wx - ux * wz;
            let z: f64 = ux * wy - uy * wx;
            for e in 0..3 {
                let q: Arr<f64> = if n[t[i + e]].is_null() { n.put(t[i + e], Arr::<f64>::new(3)) } else { n[t[i + e]].clone() };
                q.add(0, x);
                q.add(1, y);
                q.add(2, z);
            }
        }
        for i in 0..n.len() {
            if moved[i] && !n[i].is_null() {
                let l: f64 = (Sculpt::sq(n[i][0]) + Sculpt::sq(n[i][1]) + Sculpt::sq(n[i][2])).sqrt() + 1e-12;
                for e in 0..3 { v.set(i * N + 3 + e, (n[i][e] / l) as f32); }
            }
        }
    }
    /// A plate with a picture on it: (nu + 1) times (nv + 1) places, row by row, each x, y, z and its spot in the picture sheet. in lies somewhere on the
    /// inner side. It gets a dark inside
    /// and an edge as thick as said; weights holds one number per place and named bone. Use even numbers for nu and nv, the light version leaves out every
    /// other row.
    pub fn patch_9(&self, nu: i32, nv: i32, grid: &Arr<Arr<f64>>, in_: &Arr<f64>, sheet: i32, tint: i32, thick: f64, bones: &Arr<Str>,
        weights: &Arr<Arr<f64>>) -> Ref<Sculpt> {
        let b: Ref<Patch> = Patch::new();
        b.nu.set(nu);
        b.nv.set(nv);
        b.p.set(grid.clone());
        b.in_.set(in_.clone());
        b.sheet.set(sheet);
        b.tint.set(tint);
        b.thick.set(thick);
        b.w.set(weights.clone());
        b.bones.set(Arr::<i32>::new(bones.len()));
        for i in 0..bones.len() { b.bones.get().set(i, self.rig.id(&bones[i])); }
        self.patches.add(b.clone());
        me(self)
    }
    pub fn patch(&self, b: &Ref<Patch>) {
        let st: i32 = if self.detail.get() > 1.5 { 2 } else { 1 };
        let U: i32 = b.nu.get() / st;
        let V: i32 = b.nv.get() / st;
        let W: i32 = b.nu.get() + 1;
        let part: i32 = self.rig.bones.at(b.bones.peek()[0]).part.get();
        let n: Arr<Arr<f64>> = grid![f64; b.p.peek().len(), 3];
        let mut side: f64 = 0.;
        {
            let mut j: i32 = 0;
            while j <= b.nv.get() {
                {
                    let mut i: i32 = 0;
                    while i <= b.nu.get() {
                        let a: Arr<f64> = b.p.peek()[rt::names::max(0, i - 1) + j * W].clone();
                        let c: Arr<f64> = b.p.peek()[min(b.nu.get(), i + 1) + j * W].clone();
                        let d: Arr<f64> = b.p.peek()[i + rt::names::max(0, j - 1) * W].clone();
                        let e: Arr<f64> = b.p.peek()[i + min(b.nv.get(), j + 1) * W].clone();
                        let o: Arr<f64> = n[i + j * W].clone();
                        let p: Arr<f64> = b.p.peek()[i + j * W].clone();
                        let ux: f64 = c[0] - a[0];
                        let uy: f64 = c[1] - a[1];
                        let uz: f64 = c[2] - a[2];
                        let vx: f64 = e[0] - d[0];
                        let vy: f64 = e[1] - d[1];
                        let vz: f64 = e[2] - d[2];
                        o.set(0, uy * vz - uz * vy);
                        o.set(1, uz * vx - ux * vz);
                        o.set(2, ux * vy - uy * vx);
                        let l: f64 = (Sculpt::sq(o[0]) + Sculpt::sq(o[1]) + Sculpt::sq(o[2])).sqrt() + 1e-15;
                        for k in 0..3 { o.div(k, l); }
                        side += o[0] * (p[0] - b.in_.peek()[0]) + o[1] * (p[1] - b.in_.peek()[1]) + o[2] * (p[2] - b.in_.peek()[2]);
                        i += 1;
                    }
                }
                j += 1;
            }
        }
        let flip: bool = side < 0.;
        if flip {
            for o in n.slice() {
                for k in 0..3 { o.set(k, -o[k]); }
            }
        }
        let first: i32 = self.nv.get();
        let pk: Arr<Arr<i32>> = Arr::<Arr<i32>>::new(b.p.peek().len());
        for s in 0..2 {
            for j in 0..=V {
                for i in 0..=U {
                    let o: i32 = i * st + j * st * W;
                    let p: Arr<f64> = b.p.peek()[o].clone();
                    let m: Arr<f64> = n[o].clone();
                    if s == 0 {
                        let w: Arr<f64> = Arr::<f64>::new(self.rig.size());
                        {
                            let mut k: i32 = 0;
                            while k < b.bones.peek().len() {
                                w.add(b.bones.peek()[k], b.w.peek()[o][k]);
                                k += 1;
                            }
                        }
                        pk.set(o, self.weigh(p[0], p[1], p[2], &w));
                    }
                    let e: f64 = s as f64 * b.thick.get();
                    let g: f64 = (if s == 0 { 1 } else { -1 }) as f64;
                    self.raw(p[0] - m[0] * e, p[1] - m[1] * e, p[2] - m[2] * e, m[0] * g, m[1] * g, m[2] * g, 0xffffff, s as f64, pk[o][0], pk[o][1], part, 0,
                        b.tint.get(), Sculpt::PAINTED, b.sheet.get(), p[3], p[4]);
                }
            }
        }
        let R: i32 = U + 1;
        let back: i32 = R * (V + 1);
        for s in 0..2 {
            for j in 0..V {
                for i in 0..U {
                    let o: i32 = first + s * back + i + j * R;
                    let z: bool = flip ^ (s == 1);
                    self.face(o, o + 1, o + 1 + R, o + R, z);
                }
            }
        }
        // the edge all around, in the colours of the rim
        let len: i32 = 2 * (U + V);
        let at: i32 = self.nv.get();
        for k in 0..=len {
            let q: i32 = k % len;
            let i: i32 = if q < U { q } else if q < U + V { U } else if q < 2 * U + V { 2 * U + V - q } else { 0 };
            let j: i32 = if q < U { 0 } else if q < U + V { q - U } else if q < 2 * U + V { V } else { len - q };
            let o: i32 = i * st + j * st * W;
            let ii: i32 = if i == 0 { 1 } else if i == U { U - 1 } else { i };
            let jj: i32 = if j == 0 { 1 } else if j == V { V - 1 } else { j };
            let p: Arr<f64> = b.p.peek()[o].clone();
            let m: Arr<f64> = n[o].clone();
            let c: Arr<f64> = b.p.peek()[ii * st + jj * st * W].clone();
            let mut dx: f64 = p[0] - c[0];
            let mut dy: f64 = p[1] - c[1];
            let mut dz: f64 = p[2] - c[2];
            let f: f64 = dx * m[0] + dy * m[1] + dz * m[2];
            dx -= m[0] * f;
            dy -= m[1] * f;
            dz -= m[2] * f;
            let l: f64 = (dx * dx + dy * dy + dz * dz).sqrt() + 1e-9;
            for s in 0..2 {
                self.raw(p[0] - m[0] * b.thick.get() * s as f64, p[1] - m[1] * b.thick.get() * s as f64, p[2] - m[2] * b.thick.get() * s as f64, dx / l
                    + m[0] * (if s == 0 { 0.8 } else { -0.2 }), dy / l + m[1] * (if s == 0 { 0.8 } else { -0.2 }), dz / l
                    + m[2] * (if s == 0 { 0.8 } else { -0.2 }), 0xffffff, 0., pk[o][0], pk[o][1], part, 0, b.tint.get(), Sculpt::PAINTED, b.sheet.get(), p[3],
                    p[4]);
            }
            if k < len { self.face(at + k * 2, at + k * 2 + 1, at + k * 2 + 3, at + k * 2 + 2, flip); }
        }
    }
    pub fn face(&self, a: i32, b: i32, c: i32, d: i32, flip: bool) {
        if flip {
            self.idx(a, c, b);
            self.idx(a, d, c);
        } else {
            self.idx(a, b, c);
            self.idx(a, c, d);
        }
    }
    pub fn grad(g: &Ref<Group>, x: f64, y: f64, z: f64, e: f64) -> Arr<f64> {
        let a: f64 = Sculpt::field(g, x + e, y, z) - Sculpt::field(g, x - e, y, z);
        let b: f64 = Sculpt::field(g, x, y + e, z) - Sculpt::field(g, x, y - e, z);
        let c: f64 = Sculpt::field(g, x, y, z + e) - Sculpt::field(g, x, y, z - e);
        let l: f64 = (a * a + b * b + c * c).sqrt();
        if l < 1e-12 { arr![0., 1., 0.] } else { arr![a / l, b / l, c / l] }
    }
    // Use the same band on the skin and the point below its clothing, independent of
    // the thickness of a bicep or a boot. Twist and muscle weights are applied afterwards.
    pub fn hinge(&self, w: &Arr<f64>, dom: i32, x: f64, y: f64, z: f64) {
        let b: Ref<rig::Bone> = self.rig.get(dom);
        let elbow: bool = match b.name.as_str() { "armL" | "armR" | "foreL" | "foreR" => { true } _ => { false } };
        if !elbow && !b.name.equals(&s!("legL")) && !b.name.equals(&s!("legR")) && !b.name.equals(&s!("shinL")) && !b.name.equals(&s!("shinR")) { return; }
        let u: Ref<rig::Bone> = if b.name.starts_with(&(if elbow { s!("arm") } else { s!("leg") })) { b.clone() } else { self.rig.get(b.parent.get()) };
        let l: Ref<rig::Bone> = self.rig.get(u.id.get() + 1);
        if l.parent.get() != u.id.get() || !l.name.starts_with(&(if elbow { s!("fore") } else { s!("shin") })) { return; }
        let t: f64 = Sculpt::along(&u, l.x.get(), l.y.get(), l.z.get(), x, y, z);
        let r: f64 = if elbow { 0.045 } else { 0.063 };
        if t.abs() >= r * 1.8 { return; }
        let mix: f64 = 1. - Sculpt::soft(r, r * 1.8, t.abs());
        let bend: f64 = Sculpt::soft(-r, r, t);
        let mut total: f64 = 0.;
        for i in 0..w.len() {
            total += w[i];
            w.mul(i, 1. - mix);
        }
        w.add(u.id.get(), total * mix * (1. - bend));
        w.add(l.id.get(), total * mix * bend);
    }
    pub fn vert(&self, g: &Ref<Group>, mut x: f64, mut y: f64, mut z: f64, c: f64) -> Ref<Vert> {
        let o: Ref<Vert> = Vert::new();
        o.x.set(x);
        o.y.set(y);
        o.z.set(z);
        let n: Arr<f64> = Sculpt::grad(g, x, y, z, if g.mat.get() == Sculpt::FACE { 0.0105 } else if g.cell.get() < 0.0075 { c * 0.55 } else if g.mat.get() == Sculpt::SKIN || g.mat.get() == Sculpt::CLOTH { 0.012 } else if g.mat.get() == Sculpt::LEATHER || g.mat.get() == Sculpt::METAL { 0.009 } else { c * 0.55 });
        o.nx.set(n[0]);
        o.ny.set(n[1]);
        o.nz.set(n[2]);
        if !g.fine.peek().is_null() && !g.given.peek().is_null() { o.second.set(Sculpt::raised(g, x, y, z, &n, c)); } else if !g.fine.peek().is_null() {
            let mut X: f64 = x;
            let mut Y: f64 = y;
            let mut Z: f64 = z;
            for it in 0..4 {
                let e: f64 = rt::names::max(-0.02, min(0.02, Sculpt::field(g.fine.peek(), X, Y, Z)));
                X -= n[0] * e;
                Y -= n[1] * e;
                Z -= n[2] * e;
            }
            let q: Arr<f64> = Sculpt::grad(g.fine.peek(), X, Y, Z, c * 0.7);
            if q[0] * n[0] + q[1] * n[1] + q[2] * n[2] > 0.15 { o.second.set(Sculpt::oct(q[0], q[1], q[2])); }
        }
        let mut best: Ref<Prim> = Ref::NULL;
        let mut bd: f64 = 1e9;
        let w: Arr<f64> = Arr::<f64>::new(self.rig.size());
        let mut mn: f64 = 1e9;
        let mut ds: Arr<f64> = Arr::<f64>::new(g.ps.size());
        for i in 0..ds.len() {
            ds.set(i, if g.sides.get() && x * g.ps.at(i).a.peek()[0] < 0. { 9. } else { Sculpt::d(g.ps.at(i), x, y, z) });
            if ds[i] < bd {
                bd = ds[i];
                best = g.ps.get(i);
            }
        }
        let mut dom: i32 = best.bone.get();
        let mut ws: List<Ref<Prim>> = g.ps.clone();
        let mut soft: f64 = g.blend.get();
        if !g.like.peek().is_null() {
            ws = g.like.peek().ps.clone();
            soft = g.like.peek().blend.get();
            bd = 1e9;
            for it in 0..4 {
                // from here on the place on the skin counts that lies right below
                let e: f64 = rt::names::max(-0.03, min(0.03, Sculpt::field(g.like.peek(), x, y, z)));
                x -= n[0] * e;
                y -= n[1] * e;
                z -= n[2] * e;
            }
            ds = Arr::<f64>::new(ws.size());
            for i in 0..ds.len() {
                ds.set(i, if g.sides.get() && x * ws.at(i).a.peek()[0] < 0. { 9. } else { Sculpt::d(ws.at(i), x, y, z) });
                if ds[i] < bd {
                    bd = ds[i];
                    dom = ws.at(i).bone.get();
                }
            }
        }
        mn = bd;
        for i in 0..ds.len() {
            let q: f64 = (-(ds[i] - mn) / soft).exp();
            let b: i32 = ws.at(i).bone.get();
            w.set(b, rt::names::max(w[b], q));
        }
        for i in 0..w.len() {
            let pi: i32 = self.rig.bones.at(i).parent.get();
            let pd: i32 = self.rig.bones.at(dom).parent.get();
            if i != dom && pi != dom && pd != i && pi != pd { w.set(i, 0.); }
        }
        // only neighbours in the skeleton share skin, never the other leg
        if !g.given.peek().is_null() || !g.like.peek().is_null() { self.hinge(&w, dom, x, y, z); }
        if self.rig.digits.get() && (best.mat.get() != Sculpt::METAL) | (self.rig.bones.at(dom).digit.get() > 0) | self.rig.bones.at(dom).name.starts_with(&s!("hand")) { self.hand(x, y, z, &w, dom); }
        o.col.set(best.col.get());
        o.mat.set(best.mat.get());
        o.glow.set(best.glow.get());
        if best.mat.get() == Sculpt::STUBBLE && !g.limit.peek().is_null() { o.glow.set(rt::names::max(0., min(1., -(g.limit.get())(x, y, z) / 0.022)) as f32); }
        o.tint.set(best.tint.get());
        o.zone.set(best.zone.get());
        for q in g.bands.look() {
            if y > q[0] && y < q[1] { o.tint.set(q[2] as i32); }
        }
        if g.throat.get() > 0. && o.zone.get() == 1 && y > g.throat.get() - 0.030 && x * x + (z + 0.02) * (z
            + 0.02) < (if g.given.peek().is_null() { 0.0185 } else { 0.0061 }) { o.zone.set(0); }
        // the neck shows above every collar
        if g.throat.get() > 0. && !g.given.peek().is_null() && y > 1.418 && y < 1.49 && x.abs() < 0.09 {
            // Keep the base and socket on exactly the same two bones as visage().
            let a: f64 = Sculpt::soft(1.418, 1.455, y);
            for j in 0..w.len() { w.mul(j, 1. - a); }
            w.add(self.rig.id(&s!("chest")), a);
        }
        if g.throat.get() > 0. && y > g.throat.get() {
            let t: f64 = Sculpt::soft(g.throat.get(), g.throat.get() + g.throat_soft.get(), y);
            let mut all: f64 = 0.;
            for e in w.iter() { all += e; }
            for i in 0..w.len() { w.mul(i, 1. - t); }
            w.add(self.rig.id(&s!("head")), all * t);
        }
        let plain: Arr<f64> = w.copy();
        let bi: Arr<i32> = arr![0, 0, 0, 0];
        let bw: Arr<f64> = Arr::<f64>::new(4);
        Sculpt::most(&plain, &bi, &bw);
        let pack: Arr<i32> = self.weigh(x, y, z, &w);
        o.bones.set(pack[0]);
        o.weights.set(pack[1]);
        let mut part: i32 = self.rig.bones.at(bi[0]).part.get();
        for q in self.rig.cuts.look() {
            let b: Ref<rig::Bone> = self.rig.get(q.bone.get());
            let dx: f64 = x - b.x.get();
            let dy: f64 = y - b.y.get();
            let dz: f64 = z - b.z.get();
            if dx * dx + dy * dy + dz * dz > Sculpt::sq(q.r.get() * 2.4) { continue; }
            let tx: f64 = b.tx.get() - b.x.get();
            let ty: f64 = b.ty.get() - b.y.get();
            let tz: f64 = b.tz.get() - b.z.get();
            let s: f64 = dx * tx + dy * ty + dz * tz;
            if part == q.part.get() && s < 0. { part = q.parent_part.get(); } else if part == q.parent_part.get() && s > 0. && self.under(&bi, &bw,
                q.part.get()) { part = q.part.get(); }
        }
        o.part.set(part);
        o
    }
    /// Skin of hands: every place belongs to its own finger only and bends softly at its joints, and hand and forearm share the wrist.
    pub fn hand(&self, x: f64, y: f64, z: f64, w: &Arr<f64>, dom: i32) {
        let mut b: Ref<rig::Bone> = self.rig.get(dom);
        let fore: bool = b.name.starts_with(&s!("fore"));
        while b.digit.get() > 0 { b = self.rig.get(b.parent.get()); }
        if !fore && !b.name.starts_with(&s!("hand")) { return; }
        let h: Ref<rig::Bone> = if fore { self.rig.get(dom + 1) } else { b.clone() };
        let f: Ref<rig::Bone> = self.rig.get(h.parent.get());
        let k: f64 = self.rig.hand.get();
        let up: f64 = Sculpt::along(&f, h.x.get(), h.y.get(), h.z.get(), x, y, z);
        let s: f64 = Sculpt::soft(-0.016 * k, 0.014 * k, up);
        if fore {
            let all: f64 = w[dom] + w[h.id.get()];
            w.set(dom, all * (1. - s));
            w.set(h.id.get(), all * s);
            return;
        }
        let mut near: f64 = 1e9;
        let mut first: Ref<rig::Bone> = Ref::NULL;
        for c in self.rig.bones.look() {
            if c.digit.get() > 0 && c.knuckle.get() == 0 && c.parent.get() == h.id.get() {
                for i in 0..3 {
                    let q: Ref<rig::Bone> = self.rig.get(c.id.get() + i);
                    let ex: f64 = q.tx.get() - q.x.get();
                    let ey: f64 = q.ty.get() - q.y.get();
                    let ez: f64 = q.tz.get() - q.z.get();
                    let t: f64 = rt::names::max(0., min(1., ((x - q.x.get()) * ex + (y - q.y.get()) * ey + (z - q.z.get()) * ez) / (ex * ex + ey * ey
                        + ez * ez)));
                    let d: f64 = (Sculpt::sq(x - q.x.get() - ex * t) + Sculpt::sq(y - q.y.get() - ey * t)
                        + Sculpt::sq(z - q.z.get() - ez * t)).sqrt() - q.r.get() * 0.5;
                    if d < near {
                        near = d;
                        first = c.clone();
                    }
                }
            }
        }
        w.fill(0.);
        let thumb: bool = first.digit.get() == 5;
        let m: Ref<rig::Bone> = self.rig.get(first.id.get() + 1);
        let e: Ref<rig::Bone> = self.rig.get(first.id.get() + 2);
        let r: f64 = (if thumb { 0.014 } else { 0.0095 }) * k;
        let r1: f64 = (if thumb { 0.010 } else { 0.0075 }) * k;
        let own: f64 = if self.rig.bones.at(dom).digit.get() > 0 { 1. } else { 1. - Sculpt::soft(0.006 * k, 0.020 * k, near) };
        let a: f64 = Sculpt::soft(-r, r * 0.8, Sculpt::along(&first, first.x.get(), first.y.get(), first.z.get(), x, y, z)) * own;
        let c: f64 = Sculpt::soft(-r1, r1, Sculpt::along(&first, m.x.get(), m.y.get(), m.z.get(), x, y, z)) * a;
        let d: f64 = Sculpt::soft(-r1 * 0.9, r1 * 0.9, Sculpt::along(&m, e.x.get(), e.y.get(), e.z.get(), x, y, z)) * c;
        w.set(e.id.get(), d);
        w.set(m.id.get(), c - d);
        w.set(first.id.get(), a - c);
        w.set(h.id.get(), (1. - a) * s);
        w.set(f.id.get(), (1. - a) * (1. - s));
    }
    /// How far a place lies beyond a joint, in the direction of the bone that ends there or starts there.
    pub fn along(b: &Ref<rig::Bone>, jx: f64, jy: f64, jz: f64, x: f64, y: f64, z: f64) -> f64 {
        let ex: f64 = b.tx.get() - b.x.get();
        let ey: f64 = b.ty.get() - b.y.get();
        let ez: f64 = b.tz.get() - b.z.get();
        ((x - jx) * ex + (y - jy) * ey + (z - jz) * ez) / (ex * ex + ey * ey + ez * ez).sqrt()
    }
    pub fn soft(a: f64, b: f64, x: f64) -> f64 {
        let t: f64 = rt::names::max(0., min(1., (x - a) / (b - a)));
        t * t * (3. - 2. * t)
    }
    /// The four bones that matter most, and their weights.
    pub fn most(w: &Arr<f64>, bi: &Arr<i32>, bw: &Arr<f64>) {
        for k in 0..4 {
            let mut m: i32 = -1;
            for i in 0..w.len() {
                if w[i] > 0.02 && (m < 0 || w[i] > w[m]) { m = i; }
            }
            if m < 0 { break; }
            bi.set(k, m);
            bw.set(k, w[m]);
            w.set(m, 0.);
        }
    }
    /// Shares a place between its bones and the flesh around it, and packs the result: bones, weights. w holds the pull of every bone and is used up.
    pub fn weigh(&self, x: f64, y: f64, z: f64, w: &Arr<f64>) -> Arr<i32> {
        let mut all: f64 = 0.;
        for v in w.iter() { all += v; }
        if all > 0. {
            for i in 0..w.len() { w.div(i, all); }
        }
        for b in self.rig.bones.look() {
            if b.twist.get() > 0.7 && w[b.parent.get()] > 0.01 {
                // the forearm turns more and more towards the wrist
                let f: Ref<rig::Bone> = self.rig.get(b.parent.get());
                let t: f64 = rt::names::max(0., min(1., (Sculpt::along(&f, f.x.get(), f.y.get(), f.z.get(), x, y, z) / (Sculpt::sq(f.tx.get() - f.x.get())
                    + Sculpt::sq(f.ty.get() - f.y.get()) + Sculpt::sq(f.tz.get() - f.z.get())).sqrt() - 0.08) / 0.86)) * 2.;
                let m: f64 = w[f.id.get()];
                w.set(f.id.get(), m * rt::names::max(0., 1. - t));
                w.set(b.id.get(), m * rt::names::max(0., t - 1.));
                w.set(b.id.get() - 1, m - w[f.id.get()] - w[b.id.get()]);
            }
        }
        let near: Arr<f64> = Arr::<f64>::new(w.len());
        let sum: Arr<f64> = Arr::<f64>::new(w.len());
        for b in self.rig.bones.look() {
            if !b.flesh.get() || w[b.parent.get()] < 0.02 { continue; }
            let ex: f64 = b.tx.get() - b.x.get();
            let ey: f64 = b.ty.get() - b.y.get();
            let ez: f64 = b.tz.get() - b.z.get();
            let l: f64 = ex * ex + ey * ey + ez * ez;
            let t: f64 = if l < 1e-9 { 0. } else {
                rt::names::max(0., min(1., ((x - b.x.get()) * ex + (y - b.y.get()) * ey + (z - b.z.get()) * ez) / l))
            };
            let d: f64 = (Sculpt::sq(x - b.x.get() - ex * t) + Sculpt::sq(y - b.y.get() - ey * t) + Sculpt::sq(z - b.z.get() - ez * t)).sqrt() / b.reach.get();
            if d >= 1. { continue; }
            let mut v: f64 = 1. - d;
            v = v * v * (3. - 2. * v);
            near.set(b.id.get(), v);
            sum.add(b.parent.get(), v);
        }
        for b in self.rig.bones.look() {
            if near[b.id.get()] > 0. { w.set(b.id.get(), w[b.parent.get()] * near[b.id.get()] / rt::names::max(1., sum[b.parent.get()])); }
        }
        for i in 0..sum.len() {
            if sum[i] > 0. { w.mul(i, rt::names::max(0., 1. - sum[i])); }
        }
        let bi: Arr<i32> = arr![0, 0, 0, 0];
        let bw: Arr<f64> = Arr::<f64>::new(4);
        Sculpt::most(w, &bi, &bw);
        let t: f64 = bw[0] + bw[1] + bw[2] + bw[3];
        let mut left: i32 = 255;
        let mut W: i32 = 0;
        let mut B: i32 = 0;
        for k in (0..=3).rev() {
            let q: i32 = if k == 0 { left } else { round(bw[k] / t * 255.) as i32 };
            left -= q;
            W |= q << k * 8;
            B |= bi[k] << k * 8;
        }
        arr![B, W]
    }
    pub fn under(&self, bi: &Arr<i32>, bw: &Arr<f64>, part: i32) -> bool {
        for k in 0..4 {
            if bw[k] > 0.05 && self.rig.bones.at(bi[k]).part.get() == part { return true; }
        }
        false
    }
    pub fn emit(&self, a: &Ref<Vert>, part: i32) -> i32 {
        if a.at[part] >= 0 { return a.at[part]; }
        let i: i32 = self.raw(a.x.get(), a.y.get(), a.z.get(), a.nx.get(), a.ny.get(), a.nz.get(), a.col.get(), a.glow.get() as f64, a.bones.get(),
            a.weights.get(), part, 0, a.tint.get() | a.zone.get() << 2, a.mat.get(), 0, 0., 0.);
        if a.second.get() != 0 { self.v.peek().set(i * 9 + 8, a.second.get()); }
        a.at.set(part, i);
        i
    }
    pub fn raw(&self, x: f64, y: f64, z: f64, nx: f64, ny: f64, nz: f64, col: i32, glow: f64, bones: i32, weights: i32, part: i32, cap: i32, tint: i32,
        mat: i32, layer: i32, tu: f64, tv: f64) -> i32 {
        if (self.nv.get() + 1) * 9 > self.v.peek().len() { self.v.set(self.v.get().copy_of(self.v.peek().len() * 2)); }
        let o: i32 = self.nv.get() * 9;
        self.v.get().set(o, ((x as f32).to_bits() as i32));
        self.v.get().set(o + 1, ((y as f32).to_bits() as i32));
        self.v.get().set(o + 2, ((z as f32).to_bits() as i32));
        self.v.get().set(o + 3, Sculpt::oct(nx, ny, nz));
        self.v.peek().set(o + 4, col >> 16 & 255 | col & 0xff00 | (col & 255) << 16 | ((min(1., glow) * 255.) as i32) << 24);
        self.v.peek().set(o + 5, bones);
        self.v.peek().set(o + 6, weights);
        self.v.peek().set(o + 7, part | cap << 5 | tint << 10 | mat << 16 | layer << 24);
        self.v.peek().set(o + 8, (tu * 16384.) as i32 & 0xffff | ((tv * 16384.) as i32 & 0xffff) << 16);
        self.nv.inc()
    }
    /// Inverse transpose for a shaft whose x,y scale is k(z). Keep the artist's split normals.
    pub fn taper_normal(packed: i32, x: f64, y: f64, k: f64, slope: f64) -> i32 {
        let mut a: f64 = packed as i16 as f64 / 32767.;
        let mut c: f64 = (packed as u32 >> 16) as i32 as i16 as f64 / 32767.;
        let b: f64 = 1. - a.abs() - c.abs();
        if b < 0. {
            let old: f64 = a;
            a = (1. - c.abs()).copysign(a);
            c = (1. - old.abs()).copysign(c);
        }
        Sculpt::oct(a, b, k * c - slope * (a * x + b * y))
    }
    pub fn oct(mut x: f64, mut y: f64, mut z: f64) -> i32 {
        let mut s: f64 = x.abs() + y.abs() + z.abs();
        if s < 1e-9 {
            y = 1.;
            s = 1.;
        }
        x /= s;
        z /= s;
        if y < 0. {
            let ox: f64 = (1. - z.abs()) * (if x >= 0. { 1 } else { -1 }) as f64;
            z = (1. - x.abs()) * (if z >= 0. { 1 } else { -1 }) as f64;
            x = ox;
        }
        round(x * 32767.) as i32 & 0xffff | (round(z * 32767.) as i32 & 0xffff) << 16
    }
    /// The direction that oct() packed.
    pub fn unoct(o: i32) -> [f64; 3] {
        let (mut x, mut z) = ((o << 16 >> 16) as f64 / 32767., (o >> 16) as f64 / 32767.);
        let y = 1. - x.abs() - z.abs();
        if y < 0. {
            let ox = (1. - z.abs()) * if x >= 0. { 1. } else { -1. };
            z = (1. - x.abs()) * if z >= 0. { 1. } else { -1. };
            x = ox;
        }
        let l = (x * x + y * y + z * z).sqrt().max(1e-9);
        [x / l, y / l, z / l]
    }
    pub fn idx(&self, a: i32, b: i32, c: i32) {
        if self.ni.get() + 3 > self.ix.peek().len() { self.ix.set(self.ix.get().copy_of(self.ix.peek().len() * 2)); }
        self.ix.get().set(self.ni.inc(), a);
        self.ix.get().set(self.ni.inc(), b);
        self.ix.get().set(self.ni.inc(), c);
    }
    pub fn tri(&self, a: &Ref<Vert>, b: &Ref<Vert>, c: &Ref<Vert>) {
        let p: i32 = if a.part.get() == b.part.get() || a.part.get() == c.part.get() { a.part.get() } else { b.part.get() };
        self.idx(self.emit(a, p), self.emit(b, p), self.emit(c, p));
    }
    /// A closed cross-section for both sides of every cut joint, sized by probing the surface around it.
    pub fn caps(&self) {
        if self.stump.get() < 0 { return; }
        for q in self.rig.cuts.look() {
            let b: Ref<rig::Bone> = self.rig.get(q.bone.get());
            let mut tx: f64 = b.tx.get() - b.x.get();
            let mut ty: f64 = b.ty.get() - b.y.get();
            let mut tz: f64 = b.tz.get() - b.z.get();
            let l: f64 = (tx * tx + ty * ty + tz * tz).sqrt();
            tx /= l;
            ty /= l;
            tz /= l;
            let mut ux: f64 = (if ty.abs() < 0.9 { 0 } else { 1 }) as f64;
            let mut uy: f64 = (if ty.abs() < 0.9 { 1 } else { 0 }) as f64;
            let mut uz: f64 = 0.;
            let mut vx: f64 = ty * uz - tz * uy;
            let mut vy: f64 = tz * ux - tx * uz;
            let mut vz: f64 = tx * uy - ty * ux;
            let k: f64 = (vx * vx + vy * vy + vz * vz).sqrt();
            vx /= k;
            vy /= k;
            vz /= k;
            ux = vy * tz - vz * ty;
            uy = vz * tx - vx * tz;
            uz = vx * ty - vy * tx;
            let N: i32 = 18;
            let R: Arr<f64> = Arr::<f64>::new(N);
            for i in 0..N {
                let a: f64 = i as f64 * PI * 2. / N as f64;
                let dx: f64 = ux * a.cos() + vx * a.sin();
                let dy: f64 = uy * a.cos() + vy * a.sin();
                let dz: f64 = uz * a.cos() + vz * a.sin();
                let mut r: f64 = q.r.get() * 0.35;
                {
                    let mut t: f64 = q.r.get() * 0.35;
                    while t < q.r.get() * 1.9 {
                        let mut in_: bool = false;
                        for h in self.gs.look() {
                            if Sculpt::field(h, b.x.get() + dx * t, b.y.get() + dy * t, b.z.get() + dz * t) < 0. {
                                in_ = true;
                                break;
                            }
                        }
                        for h in self.looks.look() {
                            in_ |= h.v.peek().solid.in_(1. / h.k.get(), -h.up.get() / h.k.get()).at(b.x.get() + dx * t, b.y.get() + dy * t, b.z.get()
                                + dz * t) < 0.;
                        }
                        if !in_ { break; }
                        r = t;
                        t += q.r.get() * 0.06;
                    }
                }
                R.set(i, r * 1.02);
            }
            for side in 0..2 {
                let part: i32 = if side == 0 { q.parent_part.get() } else { q.part.get() };
                let bone: i32 = if side == 0 { b.parent.get() } else { b.id.get() };
                let W: i32 = 255;
                let sg: f64 = (if side == 0 { 1 } else { -1 }) as f64;
                let c0: i32 = self.raw(b.x.get() + tx * sg * 0.012, b.y.get() + ty * sg * 0.012, b.z.get() + tz * sg * 0.012, tx * sg, ty * sg, tz * sg,
                    self.stump.get(), 0., bone, W, part, q.part.get(), 0, Sculpt::STUMP, 0, 0.5, 0.5);
                let first: i32 = self.nv.get();
                for i in 0..=N {
                    let a: f64 = i as f64 * PI * 2. / N as f64;
                    let r: f64 = R[i % N];
                    let ca: f64 = a.cos();
                    let sa: f64 = a.sin();
                    let X: f64 = b.x.get() + (ux * ca + vx * sa) * r;
                    let Y: f64 = b.y.get() + (uy * ca + vy * sa) * r;
                    let Z: f64 = b.z.get() + (uz * ca + vz * sa) * r;
                    let one: Arr<f64> = Arr::<f64>::new(self.rig.size());
                    one.set(bone, 1.);
                    let pk: Arr<i32> = self.weigh(X, Y, Z, &one);
                    self.raw(X, Y, Z, tx * sg, ty * sg, tz * sg, self.stump.get(), 0., pk[0], pk[1], part, q.part.get(), 0, Sculpt::STUMP, 0, 0.5 + ca * 0.5,
                        0.5 + sa * 0.5);
                }
                for i in 0..N { self.idx(c0, first + i, first + i + 1); }
            }
        }
    }
    pub fn build(&self) -> Ref<bodies::Mesh> { self.build_1(1.) }
    /// coarse above 1 makes a lighter version for use far away.
    pub fn build_1(&self, coarse: f64) -> Ref<bodies::Mesh> {
        self.nv.set(self.ni.put(0));
        self.detail.set(coarse);
        for h in self.gs.look() {
            if !h.ps.is_empty() { self.group(h); }
        }
        for b in self.ribbons.look() { self.ribbon(b); }
        for b in self.webs.look() { self.web(b); }
        for b in self.patches.look() { self.patch(b); }
        for b in self.looks.look() { self.visage(b); }
        self.caps();
        let m: Ref<bodies::Mesh> = bodies::Mesh::new(&self.v.get().copy_of(self.nv.get() * 9), &self.ix.get().copy_of(self.ni.get()), self.rig.size());
        m
    }
    pub fn vertices(&self) -> i32 { self.nv.get() }
    pub fn triangles(&self) -> i32 { self.ni.get() / 3 }
    /// A number for everything that has been put into this sculpture: the same shapes on the same bones give the same number.
    pub fn sum(&self) -> i64 {
        let mut h: i64 = 1469598103934665603;
        for b in self.rig.bones.look() { h = Sculpt::add(h, &Any::of(b.clone())); }
        for c in self.rig.cuts.look() { h = Sculpt::add(h, &Any::of(c.clone())); }
        for i in self.rig.trunk.iter() { h = Sculpt::mix(h, i as i64); }
        h = Sculpt::mix(h, self.stump.get() as i64);
        for b in self.ribbons.look() { h = Sculpt::add(h, &Any::of(b.clone())); }
        for b in self.webs.look() { h = Sculpt::add(h, &Any::of(b.clone())); }
        for b in self.looks.look() { h = Sculpt::add(h, &Any::of(b.clone())); }
        for b in self.patches.look() { h = Sculpt::add(h, &Any::of(b.clone())); }
        for q in self.gs.look() {
            h = Sculpt::add(h, &Any::of(q.clone()));
            for p in q.ps.look() { h = Sculpt::add(h, &Any::of(p.clone())); }
            h = Sculpt::mix(h, -7);
            for p in q.less.look() { h = Sculpt::add(h, &Any::of(p.clone())); }
            h = Sculpt::mix(h, -8);
            for b in q.bands.look() {
                for e in b.iter() { h = Sculpt::mix(h, (e.to_bits() as i64)); }
            }
            if !q.fine.peek().is_null() {
                for p in q.fine.peek().ps.look() { h = Sculpt::add(h, &Any::of(p.clone())); }
                h = Sculpt::mix(h, -9);
                for p in q.fine.peek().less.look() { h = Sculpt::add(h, &Any::of(p.clone())); }
            }
        }
        h
    }
    pub fn mix(mut h: i64, v: i64) -> i64 {
        h = (h ^ v) * 1099511628211;
        h ^ (h as u64 >> 29) as i64
    }
    pub fn add(h: i64, o: &Any) -> i64 {
        use crate::hand::Summed;
        macro_rules! each {
            ($t:ty: $($f:ident)*) => {
                if o.holds::<Ref<$t>>() {
                    let o = o.take::<Ref<$t>>(); let mut h = h; $(h = o.$f.sum(h);)* return h;
                }
            }
        }
        each!(crate::engine::anim::rig::Bone: name id parent x y z tx ty tz part r soft mid hang drag flesh reach pitch most tense flex digit knuckle twist);
        each!(crate::engine::anim::rig::Cut: part bone parent_part r);
        each!(crate::engine::anim::sculpt::Ribbon: p bones w wide twist seed shade dense rank zone);
        each!(crate::engine::anim::sculpt::Web: p w bones t zone shade far);
        each!(crate::engine::anim::sculpt::Look: v tint ears k up neck soft);
        each!(crate::engine::anim::sculpt::Patch: p w in_ bones nu nv sheet tint thick);
        each!(crate::engine::anim::sculpt::Group: limit ps less cell mat blend fine sides throat throat_soft hull hull_gap hull_in given thick base share bare like bands);
        each!(crate::engine::anim::sculpt::Prim: type_ bone col mat tint zone a b r0 r1 k cut sx sy sz q glow of);
        Ex::text(ExKind::IllegalState, &s!("cannot sum this up")).throw()
    }
    /// The finished sculpture in several levels of detail, taken from the store when these very shapes have been worked out before.
    pub fn build_2(&self, name: &Str, coarse: &Arr<f64>) -> Arr<Ref<bodies::Mesh>> {
        let mut h: i64 = if Sculpt::st().CODE.get() == 0 { 0 } else { self.sum() ^ Sculpt::st().CODE.get() };
        for c in coarse.iter() { h = Sculpt::mix(h, (c.to_bits() as i64)); }
        let d: Arr<Arr<i8>> = Store::get(&cat!("model_", name.replace_char('/' as u16, '_' as u16)), h, &{
            let coarse = coarse.clone();
            let this = me(self);
            fun!(move || {
                let r: Arr<Arr<i8>> = Arr::<Arr<i8>>::new(coarse.len() * 2);
                for i in 0..coarse.len() {
                    let m: Ref<bodies::Mesh> = this.build_1(coarse[i]);
                    r.set(i * 2, Sculpt::bytes(m.v.peek()));
                    r.set(i * 2 + 1, Sculpt::bytes(m.i.peek()));
                }
                return r.clone();
            })
        });
        let r: Arr<Ref<bodies::Mesh>> = Arr::<Ref<bodies::Mesh>>::new(coarse.len());
        for i in 0..r.len() {
            r.set(i, bodies::Mesh::new(&Sculpt::ints(&d[i * 2]), &Sculpt::ints(&d[i * 2 + 1]), self.rig.size()));
        }
        r
    }
    pub fn bytes(v: &Arr<i32>) -> Arr<i8> {
        let b: Buf = Buf::new_big(v.len() * 4).little();
        Ints::of(&b).write(v);
        b.array()
    }
    pub fn ints(b: &Arr<i8>) -> Arr<i32> {
        let v: Arr<i32> = Arr::<i32>::new(b.len() / 4);
        Ints::of(&Buf::of(b).little()).read(&v);
        v
    }
    /// Flat textured shapes for item models (one bone). faces: 4 corners, uv per corner.
    pub fn flat(verts: &List<Arr<f64>>, quads: &List<Arr<i32>>) -> Ref<bodies::Mesh> {
        let a: Arr<i32> = Arr::<i32>::new(verts.size() * 9);
        {
            let mut i: i32 = 0;
            while i < verts.size() {
                let p: Arr<f64> = verts.get(i);
                let o: i32 = i * 9;
                let col: i32 = p[8] as i32;
                a.set(o, ((p[0] as f32).to_bits() as i32));
                a.set(o + 1, ((p[1] as f32).to_bits() as i32));
                a.set(o + 2, ((p[2] as f32).to_bits() as i32));
                a.set(o + 3, Sculpt::oct(p[3], p[4], p[5]));
                a.set(o + 4, col >> 16 & 255 | col & 0xff00 | (col & 255) << 16 | ((p[9] * 255.) as i32) << 24);
                a.set(o + 5, 0);
                a.set(o + 6, 255);
                a.set(o + 7, (p[10] as i32) << 16 | (p[11] as i32) << 24);
                a.set(o + 8, (p[6] * 16384.) as i32 & 0xffff | ((p[7] * 16384.) as i32 & 0xffff) << 16);
                i += 1;
            }
        }
        let ix: Arr<i32> = Arr::<i32>::new(quads.size() * 6);
        let mut n: i32 = 0;
        for q in quads.look() {
            ix.set(rt::num::inc(&mut n), q[0]);
            ix.set(rt::num::inc(&mut n), q[1]);
            ix.set(rt::num::inc(&mut n), q[2]);
            ix.set(rt::num::inc(&mut n), q[0]);
            ix.set(rt::num::inc(&mut n), q[2]);
            ix.set(rt::num::inc(&mut n), q[3]);
        }
        bodies::Mesh::new(&a, &ix, 1)
    }
}

// the pieces of a Visage
#[derive(Default)]
#[repr(C)]
pub struct Prim {
    pub type_: Var<i32>,
    pub bone: Var<i32>,
    pub col: Var<i32>,
    pub mat: Var<i32>,
    pub tint: Var<i32>,
    pub zone: Var<i32>,
    pub a: Var<Arr<f64>>,
    pub b: Var<Arr<f64>>,
    pub r0: Var<f64>,
    pub r1: Var<f64>,
    pub k: Var<f64>,
    pub cut: Var<f64>,
    pub sx: Var<f64>,
    pub sy: Var<f64>,
    pub sz: Var<f64>,
    pub q: Var<Arr<f64>>,
    pub glow: Var<f32>,
    pub of: Var<Ref<Group>>,
}
impl rt::Obj for Prim {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 49, name: "engine.anim.Sculpt$Prim", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.a, to);
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.q, to);
        rt::cycles::see(&self.of, to);
    }
}
#[allow(dead_code)]
impl Prim {
    pub fn new() -> Ref<Prim> {
        let it = Ref::<Prim>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.sx.set(1.);
        self.sy.set(1.);
        self.sz.set(1.);
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Group {
    /// Cuts the surface off where it is above 0, see limit().
    pub limit: Var<Fun<dyn Fn(f64, f64, f64) -> f64>>,
    pub ps: Fin<List<Ref<Prim>>>,
    pub less: Fin<List<Ref<Prim>>>,
    pub cell: Var<f64>,
    pub mat: Var<i32>,
    pub blend: Var<f64>,
    pub fine: Var<Ref<Group>>,
    pub sides: Var<bool>,
    /// See throat().
    pub throat: Var<f64>,
    pub throat_soft: Var<f64>,
    /// See cover().
    pub hull: Var<Ref<crate::engine::anim::body::Body>>,
    pub hull_gap: Var<f64>,
    pub hull_in: Var<f64>,
    /// See given().
    pub given: Var<Ref<crate::engine::anim::body::Body>>,
    pub thick: Var<f64>,
    pub base: Var<i32>,
    pub share: Var<Fun<dyn Fn(f64, f64, f64) -> f64>>,
    /// The same without the finished body.
    pub bare: Var<Ref<Group>>,
    /// Moves exactly like this other surface, see like().
    pub like: Var<Ref<Group>>,
    pub bands: Fin<List<Arr<f64>>>,
}
impl rt::Obj for Group {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 50, name: "engine.anim.Sculpt$Group", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.ps, to);
        rt::cycles::see(&self.less, to);
        rt::cycles::see(&self.fine, to);
        rt::cycles::see(&self.hull, to);
        rt::cycles::see(&self.given, to);
        rt::cycles::see(&self.bare, to);
        rt::cycles::see(&self.like, to);
        rt::cycles::see(&self.bands, to);
    }
}
#[allow(dead_code)]
impl Group {
    pub fn new() -> Ref<Group> {
        let it = Ref::<Group>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.ps, List::new());
        Fin::init(&self.less, List::new());
        self.blend.set(0.022);
        Fin::init(&self.bands, List::new());
    }
}

/// Any border in space: metres, above 0 outside.
pub type Limit = dyn Fn(f64, f64, f64) -> f64;

#[derive(Default)]
#[repr(C)]
pub struct Ribbon {
    pub p: Var<Arr<Arr<f64>>>,
    pub bones: Var<Arr<i32>>,
    pub w: Var<Arr<Arr<f64>>>,
    pub wide: Var<f64>,
    pub twist: Var<f64>,
    pub seed: Var<f64>,
    pub shade: Var<f64>,
    pub dense: Var<f64>,
    pub rank: Var<f64>,
    pub zone: Var<i32>,
}
impl rt::Obj for Ribbon {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 52, name: "engine.anim.Sculpt$Ribbon", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.bones, to);
        rt::cycles::see(&self.w, to);
    }
}
#[allow(dead_code)]
impl Ribbon {
    pub fn new() -> Ref<Ribbon> {
        let it = Ref::<Ribbon>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

#[derive(Default)]
#[repr(C)]
pub struct Web {
    pub p: Var<Arr<Arr<f64>>>,
    pub w: Var<Arr<Arr<f64>>>,
    pub bones: Var<Arr<i32>>,
    pub t: Var<Arr<i32>>,
    pub zone: Var<Arr<i32>>,
    pub shade: Var<f64>,
    pub far: Var<bool>,
}
impl rt::Obj for Web {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 53, name: "engine.anim.Sculpt$Web", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.w, to);
        rt::cycles::see(&self.bones, to);
        rt::cycles::see(&self.t, to);
        rt::cycles::see(&self.zone, to);
    }
}
#[allow(dead_code)]
impl Web {
    pub fn new() -> Ref<Web> {
        let it = Ref::<Web>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

#[derive(Default)]
#[repr(C)]
pub struct Look {
    pub v: Var<Ref<Visage>>,
    pub tint: Var<i32>,
    pub ears: Var<i32>,
    pub k: Var<f64>,
    pub up: Var<f64>,
    pub neck: Var<f64>,
    pub soft: Var<f64>,
}
impl rt::Obj for Look {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 54, name: "engine.anim.Sculpt$Look", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.v, to); }
}
#[allow(dead_code)]
impl Look {
    pub fn new() -> Ref<Look> {
        let it = Ref::<Look>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

#[derive(Default)]
#[repr(C)]
pub struct Patch {
    pub p: Var<Arr<Arr<f64>>>,
    pub w: Var<Arr<Arr<f64>>>,
    pub in_: Var<Arr<f64>>,
    pub bones: Var<Arr<i32>>,
    pub nu: Var<i32>,
    pub nv: Var<i32>,
    pub sheet: Var<i32>,
    pub tint: Var<i32>,
    pub thick: Var<f64>,
}
impl rt::Obj for Patch {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 55, name: "engine.anim.Sculpt$Patch", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.w, to);
        rt::cycles::see(&self.in_, to);
        rt::cycles::see(&self.bones, to);
    }
}
#[allow(dead_code)]
impl Patch {
    pub fn new() -> Ref<Patch> {
        let it = Ref::<Patch>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

#[derive(Default)]
#[repr(C)]
pub struct Vert {
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub nx: Var<f64>,
    pub ny: Var<f64>,
    pub nz: Var<f64>,
    pub col: Var<i32>,
    pub mat: Var<i32>,
    pub tint: Var<i32>,
    pub zone: Var<i32>,
    pub second: Var<i32>,
    pub glow: Var<f32>,
    pub bones: Var<i32>,
    pub weights: Var<i32>,
    pub part: Var<i32>,
    pub at: Fin<Arr<i32>>,
}
impl rt::Obj for Vert {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 56, name: "engine.anim.Sculpt$Vert", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.at, to); }
}
#[allow(dead_code)]
impl Vert {
    pub fn new() -> Ref<Vert> {
        let it = Ref::<Vert>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.at, Arr::<i32>::new(32));
        { self.at.fill(-1); }
    }
}

