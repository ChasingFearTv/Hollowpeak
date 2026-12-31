#[allow(unused_imports)]
use crate::prelude::*;

/// Hard-edged models with one bone: blades, axe heads, guns, crates. Things point along +z, cutting edges face -y.
#[derive(Default)]
#[repr(C)]
pub struct Shape {
    pub v: Fin<List<Arr<f64>>>,
    pub q: Fin<List<Arr<i32>>>,
    pub mat: Var<i32>,
    pub col: Var<i32>,
    pub layer: Var<i32>,
    pub glow: Var<f64>,
    pub ox: Var<f64>,
    pub oy: Var<f64>,
    pub oz: Var<f64>,
}
impl rt::Obj for Shape {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 57, name: "engine.anim.Shape", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.v, to);
        rt::cycles::see(&self.q, to);
    }
}
#[allow(dead_code)]
impl Shape {
    pub fn new() -> Ref<Shape> {
        let it = Ref::<Shape>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.v, List::new());
        Fin::init(&self.q, List::new());
        self.mat.set(Sculpt::METAL);
        self.col.set(0xffffff);
    }
    pub fn paint(&self, material: i32, colour: i32) -> Ref<Shape> {
        self.mat.set(material);
        self.col.set(colour);
        self.glow.set(0.);
        self.layer.set(0);
        me(self)
    }
    pub fn glow(&self, g: f64) -> Ref<Shape> {
        self.glow.set(g);
        me(self)
    }
    pub fn texture(&self, l: i32, tint: i32) -> Ref<Shape> {
        self.layer.set(l);
        self.mat.set(Sculpt::TEXTURED);
        self.col.set(tint);
        self.glow.set(0.);
        me(self)
    }
    pub fn at(&self, x: f64, y: f64, z: f64) -> Ref<Shape> {
        self.ox.set(x);
        self.oy.set(y);
        self.oz.set(z);
        me(self)
    }
    pub fn p(&self, a: &Arr<f64>, n: &Arr<f64>, tu: f64, tv: f64) -> i32 {
        self.v.add(arr![a[0] + self.ox.get(), a[1] + self.oy.get(), a[2] + self.oz.get(), n[0], n[1], n[2], tu, tv, self.col.get() as f64, self.glow.get(),
            self.mat.get() as f64, self.layer.get() as f64]);
        self.v.size() - 1
    }
    /// A flat four-sided face; corners counter-clockwise seen from outside.
    pub fn face(&self, a: &Arr<f64>, b: &Arr<f64>, c: &Arr<f64>, d: &Arr<f64>) -> Ref<Shape> {
        let ux: f64 = c[0] - a[0];
        let uy: f64 = c[1] - a[1];
        let uz: f64 = c[2] - a[2];
        let wx: f64 = d[0] - b[0];
        let wy: f64 = d[1] - b[1];
        let wz: f64 = d[2] - b[2];
        let n: Arr<f64> = arr![uy * wz - uz * wy, uz * wx - ux * wz, ux * wy - uy * wx];
        let l: f64 = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if l < 1e-12 { return me(self); }
        for i in 0..3 { n.div(i, l); }
        self.q.add(arr![self.p(a, &n, 0., 1.), self.p(b, &n, 1., 1.), self.p(c, &n, 1., 0.), self.p(d, &n, 0., 0.)]);
        me(self)
    }
    /// The same with a place on the texture for every corner; the last corner may repeat the one before it.
    pub fn piece(&self, c: &Arr<Arr<f64>>, t: &Arr<Arr<f64>>) -> Ref<Shape> {
        let ux: f64 = c[2][0] - c[0][0];
        let uy: f64 = c[2][1] - c[0][1];
        let uz: f64 = c[2][2] - c[0][2];
        let wx: f64 = c[3][0] - c[1][0];
        let wy: f64 = c[3][1] - c[1][1];
        let wz: f64 = c[3][2] - c[1][2];
        let n: Arr<f64> = arr![uy * wz - uz * wy, uz * wx - ux * wz, ux * wy - uy * wx];
        let l: f64 = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if l < 1e-12 { return me(self); }
        for i in 0..3 { n.div(i, l); }
        let o: Arr<i32> = Arr::<i32>::new(4);
        for i in 0..4 {
            let e: Arr<f64> = t[min(i, t.len() - 1)].clone();
            o.set(i, self.p(&c[i], &n, e[0], e[1]));
        }
        self.q.add(o.clone());
        me(self)
    }
    pub fn d(x: f64, y: f64, z: f64) -> Arr<f64> { arr![x, y, z] }
    pub fn box_(&self, cx: f64, cy: f64, cz: f64, hx: f64, hy: f64, hz: f64) -> Ref<Shape> {
        let a: f64 = cx - hx;
        let b: f64 = cx + hx;
        let c: f64 = cy - hy;
        let e: f64 = cy + hy;
        let f: f64 = cz - hz;
        let g: f64 = cz + hz;
        self.face(&Shape::d(b, c, g), &Shape::d(b, c, f), &Shape::d(b, e, f), &Shape::d(b, e, g));
        self.face(&Shape::d(a, c, f), &Shape::d(a, c, g), &Shape::d(a, e, g), &Shape::d(a, e, f));
        self.face(&Shape::d(a, e, g), &Shape::d(b, e, g), &Shape::d(b, e, f), &Shape::d(a, e, f));
        self.face(&Shape::d(a, c, f), &Shape::d(b, c, f), &Shape::d(b, c, g), &Shape::d(a, c, g));
        self.face(&Shape::d(a, c, g), &Shape::d(b, c, g), &Shape::d(b, e, g), &Shape::d(a, e, g));
        self.face(&Shape::d(b, c, f), &Shape::d(a, c, f), &Shape::d(a, e, f), &Shape::d(b, e, f))
    }
    /// Turned part along z: pairs of z and radius; smooth sides.
    pub fn lathe(&self, sides: i32, sx: f64, sy: f64, zr: &Arr<f64>) -> Ref<Shape> {
        let n: i32 = zr.len() / 2;
        for k in 0..n - 1 {
            let z0: f64 = zr[k * 2];
            let r0: f64 = zr[k * 2 + 1];
            let z1: f64 = zr[k * 2 + 2];
            let r1: f64 = zr[k * 2 + 3];
            let dz: f64 = z1 - z0;
            let dr: f64 = r1 - r0;
            let l: f64 = hypot(dz, dr);
            if l < 1e-9 { continue; }
            let nr: f64 = dz / l;
            let nz: f64 = -dr / l;
            for i in 0..sides {
                let a: f64 = (i * 2) as f64 * PI / sides as f64;
                let b: f64 = ((i + 1) * 2) as f64 * PI / sides as f64;
                let na: Arr<f64> = arr![a.cos() * nr, a.sin() * nr, nz];
                let nb: Arr<f64> = arr![b.cos() * nr, b.sin() * nr, nz];
                self.q.add(arr![self.p(&Shape::d(a.cos() * r0 * sx, a.sin() * r0 * sy, z0), &na, 0., 1.), self.p(&Shape::d(b.cos() * r0 * sx,
                    b.sin() * r0 * sy, z0), &nb, 1., 1.), self.p(&Shape::d(b.cos() * r1 * sx, b.sin() * r1 * sy, z1), &nb, 1., 0.),
                    self.p(&Shape::d(a.cos() * r1 * sx, a.sin() * r1 * sy, z1), &na, 0., 0.)]);
            }
        }
        me(self)
    }
    /// Blade sections of four numbers: z, edge y, back y, half thickness. The edge and back run out to nothing.
    pub fn blade(&self, s: &Arr<f64>) -> Ref<Shape> {
        let n: i32 = s.len() / 4;
        for k in 0..n - 1 {
            let a: Arr<f64> = Arr::<f64>::new(8);
            s.copy_to(k * 4, &a, 0, 8);
            let m0: f64 = a[1] * 0.42 + a[2] * 0.58;
            let m1: f64 = a[5] * 0.42 + a[6] * 0.58;
            let e0: Arr<f64> = Shape::d(0., a[1], a[0]);
            let e1: Arr<f64> = Shape::d(0., a[5], a[4]);
            let b0: Arr<f64> = Shape::d(0., a[2], a[0]);
            let b1: Arr<f64> = Shape::d(0., a[6], a[4]);
            let r0: Arr<f64> = Shape::d(a[3], m0, a[0]);
            let r1: Arr<f64> = Shape::d(a[7], m1, a[4]);
            let l0: Arr<f64> = Shape::d(-a[3], m0, a[0]);
            let l1: Arr<f64> = Shape::d(-a[7], m1, a[4]);
            self.face(&e0, &r0, &r1, &e1);
            self.face(&r0, &b0, &b1, &r1);
            self.face(&b0, &l0, &l1, &b1);
            self.face(&l0, &e0, &e1, &l1);
        }
        let z: f64 = s[0];
        let mm: f64 = s[1] * 0.42 + s[2] * 0.58;
        self.face(&Shape::d(0., s[1], z), &Shape::d(-s[3], mm, z), &Shape::d(0., s[2], z), &Shape::d(s[3], mm, z))
    }
    /// A plate cut from an outline of z,y pairs, thick in the middle and bevelled to a sharp rim.
    pub fn plate(&self, half: f64, bevel: f64, zy: &Arr<f64>) -> Ref<Shape> {
        let n: i32 = zy.len() / 2;
        let mut cz: f64 = 0.;
        let mut cy: f64 = 0.;
        let mut area: f64 = 0.;
        for i in 0..n {
            let j: i32 = (i + 1) % n;
            let c: f64 = zy[i * 2] * zy[j * 2 + 1] - zy[j * 2] * zy[i * 2 + 1];
            area += c;
            cz += (zy[i * 2] + zy[j * 2]) * c;
            cy += (zy[i * 2 + 1] + zy[j * 2 + 1]) * c;
        }
        cz /= 3. * area;
        cy /= 3. * area;
        for i in 0..n {
            let mut j: i32 = if area > 0. { (i + 1) % n } else { (n - i) % n };
            let mut k: i32 = if area > 0. { i } else { (n - i - 1) % n };
            if area < 0. {
                k = n - 1 - i;
                j = floor_mod(k - 1, n);
            }
            let z0: f64 = zy[k * 2];
            let y0: f64 = zy[k * 2 + 1];
            let z1: f64 = zy[j * 2];
            let y1: f64 = zy[j * 2 + 1];
            let f: f64 = 1. - bevel;
            let iz0: f64 = cz + (z0 - cz) * f;
            let iy0: f64 = cy + (y0 - cy) * f;
            let iz1: f64 = cz + (z1 - cz) * f;
            let iy1: f64 = cy + (y1 - cy) * f;
            let o0: Arr<f64> = Shape::d(0., y0, z0);
            let o1: Arr<f64> = Shape::d(0., y1, z1);
            let c: Arr<f64> = Shape::d(half, cy, cz);
            let a: Arr<f64> = Shape::d(half, iy0, iz0);
            let b: Arr<f64> = Shape::d(half, iy1, iz1);
            let c2: Arr<f64> = Shape::d(-half, cy, cz);
            let a2: Arr<f64> = Shape::d(-half, iy0, iz0);
            let b2: Arr<f64> = Shape::d(-half, iy1, iz1);
            self.face(&o1, &o0, &a, &b);
            self.face(&b, &a, &c, &c);
            self.face(&o0, &o1, &b2, &a2);
            self.face(&a2, &b2, &c2, &c2);
        }
        me(self)
    }
    /// A bent bar through points of x, y, z, radius.
    pub fn bar(&self, sides: i32, p4: &Arr<f64>) -> Ref<Shape> {
        let n: i32 = p4.len() / 4;
        for k in 0..n - 1 {
            let a: Arr<f64> = arr![p4[k * 4], p4[k * 4 + 1], p4[k * 4 + 2]];
            let b: Arr<f64> = arr![p4[k * 4 + 4], p4[k * 4 + 5], p4[k * 4 + 6]];
            let r: Arr<f64> = Q::between(0., 0., 1., b[0] - a[0], b[1] - a[1], b[2] - a[2]);
            let r0: f64 = p4[k * 4 + 3];
            let r1: f64 = p4[k * 4 + 7];
            for i in 0..sides {
                let u: f64 = (i * 2) as f64 * PI / sides as f64;
                let w: f64 = ((i + 1) * 2) as f64 * PI / sides as f64;
                let nu: Arr<f64> = Q::rot(&r, u.cos(), u.sin(), 0.);
                let nw: Arr<f64> = Q::rot(&r, w.cos(), w.sin(), 0.);
                self.q.add(arr![self.p(&Shape::d(a[0] + nu[0] * r0, a[1] + nu[1] * r0, a[2] + nu[2] * r0), &nu, 0., 1.), self.p(&Shape::d(a[0] + nw[0] * r0,
                    a[1] + nw[1] * r0, a[2] + nw[2] * r0), &nw, 1., 1.), self.p(&Shape::d(b[0] + nw[0] * r1, b[1] + nw[1] * r1, b[2] + nw[2] * r1), &nw, 1.,
                    0.), self.p(&Shape::d(b[0] + nu[0] * r1, b[1] + nu[1] * r1, b[2] + nu[2] * r1), &nu, 0., 0.)]);
            }
        }
        me(self)
    }
    /// Faceted gem.
    pub fn gem(&self, x: f64, y: f64, z: f64, r: f64) -> Ref<Shape> {
        let t: Arr<f64> = Shape::d(x + r * 0.8, y, z);
        let b: Arr<f64> = Shape::d(x - r * 0.8, y, z);
        for i in 0..6 {
            let a: f64 = i as f64 * PI / 3.;
            let c: f64 = (i + 1) as f64 * PI / 3.;
            let p: Arr<f64> = Shape::d(x, y + a.cos() * r, z + a.sin() * r);
            let s: Arr<f64> = Shape::d(x, y + c.cos() * r, z + c.sin() * r);
            self.face(&t, &p, &s, &s);
            self.face(&b, &s, &p, &p);
        }
        me(self)
    }
    /// Switches textured faces to cut-out (holes where the texture is transparent).
    pub fn cut(&self) -> Ref<Shape> {
        self.mat.set(Sculpt::CUTOUT);
        me(self)
    }
    /// Stands everything built so far upright: +z becomes +y.
    pub fn z_up(&self) -> Ref<Shape> {
        for p in self.v.look() {
            let mut y: f64 = p[1];
            let mut z: f64 = p[2];
            p.set(1, z);
            p.set(2, -y);
            y = p[4];
            z = p[5];
            p.set(4, z);
            p.set(5, -y);
        }
        me(self)
    }
    /// Moves every corner built so far; the first three numbers are its place.
    pub fn warp(&self, w: &Fun<dyn Fn(&Arr<f64>)>) -> Ref<Shape> {
        for p in self.v.iter() { (w)(&p); }
        me(self)
    }
    pub fn build(&self) -> Ref<bodies::Mesh> { Sculpt::flat(&self.v, &self.q) }
    /// Smallest and largest corner of everything so far.
    pub fn bounds(&self) -> Arr<f64> {
        let b: Arr<f64> = arr![9., 9., 9., -9., -9., -9.];
        for p in self.v.look() {
            for i in 0..3 {
                b.set(i, min(b[i], p[i]));
                b.set(i + 3, max(b[i + 3], p[i]));
            }
        }
        b
    }
}

/// How a warp changes places.
pub type Warp = dyn Fn(&Arr<f64>);

