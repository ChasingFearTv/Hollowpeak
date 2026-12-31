#[allow(unused_imports)]
use crate::prelude::*;

/// The further shapes a building block can have, from boards and ledges to arches, round pillars and domes. Each is a list of flat
/// faces inside the cell from 0 to 1, with a normal and a place on the texture for every corner, and a few boxes to stand on and to
/// aim at. Families of four look towards +x, -x, +z, -z (the tall or solid side), corners towards +x+z, -x+z, -x-z, +x-z.
pub struct Shapes;
/// What all of `Shapes` share.
#[derive(Default)]
pub struct ShapesStatics {
    pub FACES: Fin<Arr<Arr<Ref<Face>>>>,
    pub BOX: Fin<Arr<Arr<Arr<f32>>>>,
    /// Keeps the light out, like a slab.
    pub SHUT: Fin<Arr<bool>>,
    pub N: Fin<Arr<Arr<f64>>>,
    // ------------------------------------------------------------ choosing
    /// Everything a block can be made into, as the player chooses it.
    pub NAMES: Fin<Arr<Str>>,
    /// What it does, for the chooser.
    pub ABOUT: Fin<Arr<Str>>,
    pub RIGHT: Fin<Arr<i32>>,
}
static SHAPES_STATICS: rt::shared::Statics<ShapesStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Shapes {
    #[inline]
    pub fn st() -> &'static ShapesStatics { SHAPES_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static ShapesStatics) {
        Fin::init(&st.FACES, Arr::<Arr<Ref<Face>>>::new(128));
        Fin::init(&st.BOX, Arr::<Arr<Arr<f32>>>::new(128));
        Fin::init(&st.SHUT, Arr::<bool>::new(128));
        Fin::init(&st.N, arr![arr![1., 0., 0.], arr![-1., 0., 0.], arr![0., 1., 0.], arr![0., -1., 0.], arr![0., 0., 1.], arr![0., 0., -1.]]);
        Fin::init(&st.NAMES, arr![s!("Block"), s!("Slab"), s!("Stairs"), s!("Slope"), s!("Pillar"), s!("Panel"), s!("Fence"), s!("Natural ground"),
            s!("Corner stairs"), s!("Inner corner stairs"), s!("Standing slab"), s!("Ledge"), s!("Quarter pillar"), s!("Small block"), s!("Thin board"),
            s!("Low ramp"), s!("High ramp"), s!("Roof corner"), s!("Roof valley"), s!("Arch"), s!("Diagonal wall"), s!("Round pillar"), s!("Pole"),
            s!("Window frame"), s!("Lattice"), s!("Low wall"), s!("Point"), s!("Dome"), s!("Ball")]);
        Fin::init(&st.ABOUT, arr![s!("A whole block"), s!("Half a block, on the ground or under the ceiling"), s!("Steps up in the direction you look"),
            s!("Rises where you look; upside down under a ceiling"), s!("Square and slim"), s!("A thin wall"), s!("Joins its neighbours"),
            s!("As it lies in the wild"), s!("Stairs around an outer corner"), s!("Stairs into an inner corner"),
            s!("Half a block standing at the side you click"), s!("A narrow step along the edge you click"),
            s!("A quarter of a pillar, in the corner you click"), s!("An eighth of a block, exactly where you click"),
            s!("A board on whatever you click: floor, wall or ceiling"), s!("The first half of a gentle slope"), s!("The second half of a gentle slope"),
            s!("Where two roof slopes meet outside"), s!("Where two roof slopes meet inside"), s!("Half an arch: two of them span an opening"),
            s!("Cuts a corner at an angle"), s!("Upright on the floor, lying when put on a wall"), s!("Upright on the floor, lying when put on a wall"),
            s!("For windows and pictures"), s!("For hedges, gates and railings"), s!("Half as high, to sit on"), s!("For the tip of a tower"),
            s!("For the top of a pillar or a small roof"), s!("For gateposts and playgrounds")]);
        Fin::init(&st.RIGHT, arr![2, 3, 1, 0]);
        {
            for s in 0..=10 { Shapes::st().SHUT.set(s, true); }
            for s in Blocks::S_STAIR_TOP..Blocks::S_SLOPE_TOP { Shapes::st().SHUT.set(s, true); }
            let shut: Arr<i32> = arr![Blocks::S_SLOPE_TOP, Blocks::S_SIDE, Blocks::S_RAMP, Blocks::S_RAMP_HIGH, Blocks::S_OUTER, Blocks::S_OUTER_TOP,
                Blocks::S_INNER, Blocks::S_INNER_TOP];
            for f in shut.iter() {
                for d in 0..4 { Shapes::st().SHUT.set(f + d, true); }
            }
            Shapes::st().SHUT.set(Blocks::S_BOARD_FLOOR, Shapes::st().SHUT.put(Blocks::S_BOARD_TOP, Shapes::st().SHUT.put(Blocks::S_DOME,
                Shapes::st().SHUT.put(Blocks::S_POINT, true))));
            for d in 0..4 {
                let mut m: Ref<Maker> = Maker::new();
                m.prism(d, &arr![arr![0., 1.], arr![1., 1.], arr![1., 0.]], &arr![arr![0, 1, 2]], &Arr::NULL);
                for k in 0..4 { m.box_(&Shapes::at(d, k as f64 * 0.25, k as f64 * 0.25 + 0.25, 0.75 - k as f64 * 0.25, 1.)); }
                m.done(Blocks::S_SLOPE_TOP + d);
                m = Maker::new();
                m.prism(d, &arr![arr![0., 0.], arr![1., 0.], arr![1., 0.5]], &arr![arr![0, 1, 2]], &Arr::NULL);
                for k in 0..4 { m.box_(&Shapes::at(d, k as f64 * 0.25, k as f64 * 0.25 + 0.25, 0., 0.125 + k as f64 * 0.125)); }
                m.done(Blocks::S_RAMP + d);
                m = Maker::new();
                m.prism(d, &arr![arr![0., 0.], arr![1., 0.], arr![1., 1.], arr![0., 0.5]], &arr![arr![0, 1, 2, 3]], &Arr::NULL);
                for k in 0..4 { m.box_(&Shapes::at(d, k as f64 * 0.25, k as f64 * 0.25 + 0.25, 0., 0.625 + k as f64 * 0.125)); }
                m.done(Blocks::S_RAMP_HIGH + d);
                // the opening of an arch is a quarter of a circle around its low outer corner
                let n: i32 = 10;
                let R: f64 = 0.84;
                let o: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(n + 5);
                let s: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(n + 5);
                let t: Arr<Arr<i32>> = Arr::<Arr<i32>>::new(n);
                let a: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(n + 1);
                let e: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(n + 1);
                for i in 0..=n {
                    let w: f64 = PI / 2. * i as f64 / n as f64;
                    let c: f64 = w.cos();
                    let z: f64 = w.sin();
                    let l: f64 = max(c, z);
                    a.set(i, arr![c * R, z * R]);
                    e.set(i, arr![c / l, z / l]);
                }
                for i in 0..=n {
                    o.set(i, a[i].clone());
                    s.set(i, arr![-a[i][0] / R, -a[i][1] / R]);
                }
                o.set(n + 1, arr![0., 1.]);
                o.set(n + 2, arr![1., 1.]);
                o.set(n + 3, arr![1., 0.]);
                m = Maker::new();
                let all: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(2 * n + 2);
                a.copy_to(0, &all, 0, n + 1);
                e.copy_to(0, &all, n + 1, n + 1);
                let ring: Arr<Arr<f64>> = o.copy_of(n + 4);
                let soft: Arr<Arr<f64>> = s.copy_of(n + 4);
                m.prism(d, &ring, &Arr::<Arr<i32>>::new(0), &soft);
                for i in 0..n {
                    for k in 0..2 {
                        let p: Arr<Arr<f64>> = arr![Maker::at(d, a[i][0], a[i][1], k as f64), Maker::at(d, e[i][0], e[i][1], k as f64), Maker::at(d, e[i
                            + 1][0], e[i + 1][1], k as f64), Maker::at(d, a[i + 1][0], a[i + 1][1], k as f64)];
                        let x: Arr<f64> = Maker::at(d, 0., 0., 0.);
                        let y: Arr<f64> = Maker::at(d, 0., 0., 1.);
                        let g: f64 = (if k == 0 { -1 } else { 1 }) as f64;
                        m.face(&arr![(y[0] - x[0]) * g, 0., (y[2] - x[2]) * g], &p);
                    }
                }
                m.box_(&Shapes::at(d, 0.84, 1., 0., 1.));
                m.box_(&Shapes::at(d, 0.70, 0.84, 0.47, 1.));
                m.box_(&Shapes::at(d, 0.47, 0.70, 0.70, 1.));
                m.box_(&Shapes::at(d, 0., 0.47, 0.84, 1.));
                m.done(Blocks::S_ARCH + d);
                Maker::new().skin(&Shapes::at(d, 0.5, 1., 0., 1.)).done(Blocks::S_SIDE + d);
                Maker::new().skin(&Shapes::at(d, 0.5, 1., 0., 0.5)).done(Blocks::S_LEDGE + d);
                Maker::new().skin(&Shapes::at(d, 0.5, 1., 0.5, 1.)).done(Blocks::S_LEDGE_TOP + d);
                Maker::new().skin(&Shapes::at(d, 0.875, 1., 0., 1.)).done(Blocks::S_BOARD + d);
                let low: Arr<f64> = arr![0., 0., 0., 1., 0.5, 1.];
                let high: Arr<f64> = arr![0., 0.5, 0., 1., 1., 1.];
                let x1: i32 = d;
                let x2: i32 = d + 1 & 3;
                let x3: i32 = d + 3 & 3;
                Maker::new().skin(&Shapes::join(&arr![low.clone(), Shapes::in_(d, 0.5, 1.)])).done(Blocks::S_OUTER + d);
                Maker::new().skin(&Shapes::join(&arr![high.clone(), Shapes::in_(d, 0., 0.5)])).done(Blocks::S_OUTER_TOP + d);
                Maker::new().skin(&Shapes::join(&arr![low.clone(), Shapes::in_(x1, 0.5, 1.), Shapes::in_(x2, 0.5, 1.), Shapes::in_(x3, 0.5,
                    1.)])).done(Blocks::S_INNER + d);
                Maker::new().skin(&Shapes::join(&arr![high.clone(), Shapes::in_(x1, 0., 0.5), Shapes::in_(x2, 0., 0.5), Shapes::in_(x3, 0.,
                    0.5)])).done(Blocks::S_INNER_TOP + d);
                Maker::new().skin(&Shapes::in_(d, 0., 1.)).done(Blocks::S_QUARTER + d);
                Maker::new().skin(&Shapes::in_(d, 0., 0.5)).done(Blocks::S_BIT + d);
                Maker::new().skin(&Shapes::in_(d, 0.5, 1.)).done(Blocks::S_BIT_TOP + d);
                m = Maker::new();
                let hx: f64 = (if d == 0 || d == 3 { 1 } else { 0 }) as f64;
                let hz: f64 = (if d < 2 { 1 } else { 0 }) as f64;
                let lx: f64 = 1. - hx;
                let lz: f64 = 1. - hz;
                let r: f64 = (0.5_f64).sqrt();
                let c: Arr<Arr<f64>> = arr![arr![hx, hz], arr![lx, hz], arr![hx, lz]];
                for y in 0..2 {
                    m.face(&arr![0., (if y == 0 { -1 } else { 1 }) as f64, 0.], &arr![arr![c[0][0], y as f64, c[0][1]], arr![c[1][0], y as f64, c[1][1]],
                        arr![c[2][0], y as f64, c[2][1]]]);
                }
                m.face(&arr![0., 0., hz * 2. - 1.], &arr![arr![hx, 0., hz], arr![lx, 0., hz], arr![lx, 1., hz], arr![hx, 1., hz]]);
                m.face(&arr![hx * 2. - 1., 0., 0.], &arr![arr![hx, 0., hz], arr![hx, 0., lz], arr![hx, 1., lz], arr![hx, 1., hz]]);
                let q: Arr<f64> = arr![(lx - hx) * r, 0., (lz - hz) * r];
                m.face_4(&arr![q.clone(), q.clone(), q.clone(), q.clone()], &arr![arr![0., 1.], arr![1.414, 1.], arr![1.414, 0.], arr![0., 0.]], 1,
                    &arr![arr![lx, 0., hz], arr![hx, 0., lz], arr![hx, 1., lz], arr![lx, 1., hz]]);
                for k in 0..4 {
                    let z0: f64 = if hz > 0.5 { k as f64 * 0.25 } else { 0.75 - k as f64 * 0.25 };
                    let w: f64 = (k + 1) as f64 * 0.25;
                    m.box_(&arr![if hx > 0.5 { 1. - w } else { 0. }, 0., z0, if hx > 0.5 { 1. } else { w }, 1., z0 + 0.25]);
                }
                m.done(Blocks::S_WEDGE + d);
            }
            Maker::new().skin(&arr![0., 0., 0., 1., 0.125, 1.]).done(Blocks::S_BOARD_FLOOR);
            Maker::new().skin(&arr![0., 0.875, 0., 1., 1., 1.]).done(Blocks::S_BOARD_TOP);
            // Rotate geometry together with its local material axes so the cut ends stay at the ends.
            let post: Ref<Maker> = Maker::new().skin(&arr![0.36, 0., 0.36, 0.64, 1., 0.64]);
            post.done(Blocks::S_POLE);
            post.lying(Blocks::S_POLE + 1, true);
            post.lying(Blocks::S_POLE + 2, false);
            let r: Ref<Maker> = Maker::new();
            r.lathe(16, false, &arr![0., 0., 0.42, 0.]).lathe(16, false, &arr![0.42, 1., 0., 1.]);
            for i in 0..16 {
                let a: f64 = (i as f64 + 0.5) * PI / 8.;
                let b: f64 = (i as f64 + 1.5) * PI / 8.;
                r.face_4(&arr![arr![a.sin(), 0., a.cos()], arr![b.sin(), 0., b.cos()], arr![b.sin(), 0., b.cos()], arr![a.sin(), 0., a.cos()]],
                    &arr![arr![i as f64 / 16., 1.], arr![(i as f64 + 1.) / 16., 1.], arr![(i as f64 + 1.) / 16., 0.], arr![i as f64 / 16., 0.]], 1,
                    &arr![Maker::ring(0.42, 0., a), Maker::ring(0.42, 0., b), Maker::ring(0.42, 1., b), Maker::ring(0.42, 1., a)]);
            }
            r.box_(&arr![0.08, 0., 0.30, 0.92, 1., 0.70]).box_(&arr![0.30, 0., 0.08, 0.70, 1., 0.92]).box_(&arr![0.18, 0., 0.18, 0.82, 1., 0.82]);
            r.done(Blocks::S_ROUND);
            r.lying(Blocks::S_ROUND + 1, true);
            r.lying(Blocks::S_ROUND + 2, false);
            let A: f64 = 0.42;
            let B: f64 = 0.58;
            for k in 0..2 {
                let f: Arr<Arr<f64>> = arr![arr![0., 0., 1., 0.14], arr![0., 0.86, 1., 1.], arr![0., 0.14, 0.14, 0.86], arr![0.86, 0.14, 1., 0.86]];
                let g: Arr<Arr<f64>> = arr![arr![0., 0., 1., 0.10], arr![0., 0.90, 1., 1.], arr![0., 0.10, 0.10, 0.90], arr![0.90, 0.10, 1., 0.90], arr![0.30,
                    0.10, 0.37, 0.90], arr![0.63, 0.10, 0.70, 0.90], arr![0.10, 0.30, 0.90, 0.37], arr![0.10, 0.63, 0.90, 0.70]];
                Maker::new().skin(&Shapes::flat(&f, A, B, k)).done(Blocks::S_FRAME + k);
                Maker::new().skin(&Shapes::flat(&g, 0.45, 0.55, k)).done(Blocks::S_LATTICE + k);
                Shapes::st().BOX.set(Blocks::S_LATTICE + k, arr![if k == 0 { arr![0., 0., 0.45, 1., 1., 0.55] } else { arr![0.45, 0., 0., 0.55, 1., 1.] }]);
                Maker::new().skin(&(if k == 0 { arr![0., 0., 0.30, 1., 0.5, 0.70] } else { arr![0.30, 0., 0., 0.70, 0.5, 1.] })).done(Blocks::S_LOW + k);
            }
            let mut p: Ref<Maker> = Maker::new();
            let tip: Arr<f64> = arr![0.5, 1., 0.5];
            let c: Arr<Arr<f64>> = arr![arr![0., 0., 0.], arr![1., 0., 0.], arr![1., 0., 1.], arr![0., 0., 1.]];
            for i in 0..4 {
                let a: Arr<f64> = c[i].clone();
                let b: Arr<f64> = c[(i + 1) % 4].clone();
                let nx: f64 = (a[0] + b[0]) / 2. - 0.5;
                let nz: f64 = (a[2] + b[2]) / 2. - 0.5;
                let l: f64 = hypot(hypot(nx, nz), 0.25);
                p.face(&arr![nx / l, 0.25 / l, nz / l], &arr![a.clone(), b.clone(), tip.clone()]);
            }
            p.face(&arr![0., -1., 0.], &arr![c[0].clone(), c[1].clone(), c[2].clone(), c[3].clone()]);
            for k in 0..4 {
                p.box_(&arr![k as f64 * 0.125, k as f64 * 0.25, k as f64 * 0.125, 1. - k as f64 * 0.125, k as f64 * 0.25 + 0.25, 1. - k as f64 * 0.125]);
            }
            p.done(Blocks::S_POINT);
            p = Maker::new();
            let mut h: Arr<f64> = Arr::<f64>::new(18);
            for i in 0..9 {
                let w: f64 = PI / 2. * i as f64 / 8.;
                h.set(i * 2, w.cos() * 0.5);
                h.set(i * 2 + 1, w.sin() * 0.5);
            }
            p.mid.set(0.);
            p.lathe(16, false, &arr![0., 0., 0.5, 0.]).lathe(16, true, &h).box_(&arr![0., 0., 0.25, 1., 0.25, 0.75, 0.25, 0., 0., 0.75, 0.25, 1., 0.15, 0.,
                0.15, 0.85, 0.30, 0.85, 0.25, 0.30, 0.25, 0.75, 0.47, 0.75]).done(Blocks::S_DOME);
            p = Maker::new();
            h = Arr::<f64>::new(34);
            for i in 0..17 {
                let w: f64 = PI * i as f64 / 16. - PI / 2.;
                h.set(i * 2, w.cos() * 0.5);
                h.set(i * 2 + 1, 0.5 + w.sin() * 0.5);
            }
            p.mid.set(0.5);
            p.lathe(16, true, &h).box_(&arr![0.15, 0.15, 0.15, 0.85, 0.85, 0.85, 0.30, 0., 0.30, 0.70, 1., 0.70, 0., 0.30, 0.30, 1., 0.70, 0.70, 0.30, 0.30,
                0., 0.70, 0.70, 1.]).done(Blocks::S_BALL);
        }
    }
    /// The shape bits for a choice. yaw: where the builder looks; top: into the upper half; p: where in the cell the click was (0 to 1), n: which way the
    /// clicked surface looks. Both may be null, then the direction of the builder decides.
    pub fn form(k: i32, dir: i32, yaw: f64, top: bool, p: &Arr<f64>, n: &Arr<f64>) -> i32 {
        let lx: f64 = yaw.sin();
        let lz: f64 = -yaw.cos();
        let far: i32 = if lx > 0. { if lz > 0. { 0 } else { 3 } } else if lz > 0. { 1 } else { 2 };
        let wall: bool = !n.is_null() && n[1].abs() < 0.5;
        let mut side: i32 = dir;
        if wall {
            side = if n[0].abs() > n[2].abs() { if n[0] > 0. { 1 } else { 0 } } else if n[2] > 0. { 3 } else { 2 };
        } else if !p.is_null() {
            let a: f64 = 1. - p[0];
            let b: f64 = p[0];
            let c: f64 = 1. - p[2];
            let d: f64 = p[2];
            let m: f64 = min(min(a, b), min(c, d));
            side = if m == a { 0 } else if m == b { 1 } else if m == c { 2 } else { 3 };
        }
        let mut near: i32 = if p.is_null() { far } else if p[0] > 0.5 { if p[2] > 0.5 { 0 } else { 3 } } else if p[2] > 0.5 { 1 } else { 2 };
        if wall && !p.is_null() {
            // a wall that was clicked is where the piece belongs
            let x: bool = side == 0 || side != 1 && p[0] > 0.5;
            let z: bool = side == 2 || side != 3 && p[2] > 0.5;
            near = if x { if z { 0 } else { 3 } } else if z { 1 } else { 2 };
        }
        let axis: i32 = if !wall { 0 } else if n[0].abs() > n[2].abs() { 1 } else { 2 };
        match k {
            1 => { if top { Blocks::S_SLAB_TOP } else { Blocks::S_SLAB } }
            2 => { (if top { Blocks::S_STAIR_TOP } else { Blocks::S_STAIR }) + dir }
            3 => { (if top { Blocks::S_SLOPE_TOP } else { Blocks::S_SLOPE }) + dir }
            4 => { Blocks::S_PILLAR }
            5 => { if dir < 2 { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X } }
            6 => { Blocks::S_FENCE }
            8 => { (if top { Blocks::S_OUTER_TOP } else { Blocks::S_OUTER }) + far }
            9 => { (if top { Blocks::S_INNER_TOP } else { Blocks::S_INNER }) + far }
            10 => { Blocks::S_SIDE + side }
            11 => { (if top { Blocks::S_LEDGE_TOP } else { Blocks::S_LEDGE }) + side }
            12 => { Blocks::S_QUARTER + near }
            13 => { (if top { Blocks::S_BIT_TOP } else { Blocks::S_BIT }) + near }
            14 => {
                if wall { Blocks::S_BOARD + side } else if !n.is_null() && n[1] < 0. { Blocks::S_BOARD_TOP } else { Blocks::S_BOARD_FLOOR }
            }
            15 => { Blocks::S_RAMP + dir }
            16 => { Blocks::S_RAMP_HIGH + dir }
            17 => { Blocks::S_CORNER + far }
            18 => { Blocks::S_VALLEY + far }
            19 => { Blocks::S_ARCH + (if wall { side } else { dir }) }
            20 => { Blocks::S_WEDGE + far }
            21 => { Blocks::S_ROUND + axis }
            22 => { Blocks::S_POLE + axis }
            23 => { if dir < 2 { Blocks::S_FRAME + 1 } else { Blocks::S_FRAME } }
            24 => { if dir < 2 { Blocks::S_LATTICE + 1 } else { Blocks::S_LATTICE } }
            25 => { if dir < 2 { Blocks::S_LOW + 1 } else { Blocks::S_LOW } }
            26 => { Blocks::S_POINT }
            27 => { Blocks::S_DOME }
            28 => { Blocks::S_BALL }
            _ => { 0 }
        }
    }
    /// The shape of a voxel as the player would call it, or null for a whole block.
    pub fn name(s: i32) -> Str {
        if s == 0 { return Str::NULL; }
        for k in 1..Shapes::st().NAMES.len() {
            for t in 0..2 {
                for d in 0..4 {
                    for a in 0..3 {
                        let yaw: f64 = arr![PI / 4. * 3., -PI / 4. * 3., -PI / 4., PI / 4.][d];
                        if Shapes::form(k, d, yaw, t == 1, &Arr::NULL, &Arr::NULL) == s || Shapes::form(k, d, yaw, t == 1, &Arr::NULL,
                            &Shapes::st().N[a * 2]) == s || Shapes::form(k, d, yaw, t == 1, &Arr::NULL, &Shapes::st().N[a * 2
                            + 1]) == s { return Shapes::st().NAMES[k].clone(); }
                    }
                }
            }
        }
        Str::NULL
    }
    /// The same shape a quarter turn further, (x, z) to (-z, x).
    pub fn turned(s: i32) -> i32 {
        if s < Blocks::S_SLOPE_TOP || s >= Blocks::S_END { return s; }
        if s < Blocks::S_OUTER {
            let f: i32 = s - Blocks::S_SLOPE_TOP & !3;
            let d: i32 = s - Blocks::S_SLOPE_TOP & 3;
            return Blocks::S_SLOPE_TOP + f + Shapes::st().RIGHT[d];
        }
        if s < Blocks::S_BOARD_FLOOR {
            let f: i32 = s - Blocks::S_OUTER & !3;
            let d: i32 = s - Blocks::S_OUTER & 3;
            return Blocks::S_OUTER + f + (d + 1 & 3);
        }
        if s == Blocks::S_POLE + 1 || s == Blocks::S_ROUND + 1 { return s + 1; }
        if s == Blocks::S_POLE + 2 || s == Blocks::S_ROUND + 2 { return s - 1; }
        if s >= Blocks::S_FRAME && s < Blocks::S_POINT { return (s - Blocks::S_FRAME ^ 1) + Blocks::S_FRAME; }
        s
    }
    /// A box at the side d looks to, from a to b along it, y from h to t.
    pub fn at(d: i32, a: f64, b: f64, h: f64, t: f64) -> Arr<f64> {
        if d == 0 { arr![a, h, 0., b, t, 1.] } else if d == 1 { arr![1. - b, h, 0., 1. - a, t, 1.] } else if d == 2 { arr![0., h, a, 1., t,
            b] } else { arr![0., h, 1. - b, 1., t, 1. - a] }
    }
    /// The quarter in a corner.
    pub fn in_(d: i32, h: f64, t: f64) -> Arr<f64> {
        let x: f64 = if d == 0 || d == 3 { 0.5 } else { 0. };
        let z: f64 = if d < 2 { 0.5 } else { 0. };
        arr![x, h, z, x + 0.5, t, z + 0.5]
    }
    pub fn join(a: &Arr<Arr<f64>>) -> Arr<f64> {
        let mut n: i32 = 0;
        for q in a.slice() { n += q.len(); }
        let o: Arr<f64> = Arr::<f64>::new(n);
        n = 0;
        for q in a.slice() {
            q.copy_to(0, &o, n, q.len());
            n += q.len();
        }
        o
    }
    pub fn flat(f: &Arr<Arr<f64>>, a: f64, b: f64, k: i32) -> Arr<f64> {
        let o: Arr<f64> = Arr::<f64>::new(f.len() * 6);
        for i in 0..f.len() {
            let q: Arr<f64> = f[i].clone();
            let r: Arr<f64> = if k == 0 { arr![q[0], q[1], a, q[2], q[3], b] } else { arr![a, q[1], q[0], b, q[3], q[2]] };
            r.copy_to(0, &o, i * 6, 6);
        }
        o
    }
}

/// One flat piece, its corners counterclockwise from outside. side: the wall of the cell it lies in (0 +x, 1 -x, 2 +y, 3 -y, 4 +z, 5 -z), or -1. lay: 0 top, 1
/// side, 2 bottom of the material.
#[derive(Default)]
#[repr(C)]
pub struct Face {
    pub p: Arr<Arr<f64>>,
    pub n: Arr<Arr<f64>>,
    pub t: Arr<Arr<f64>>,
    pub side: i32,
    pub lay: i32,
}
impl rt::Obj for Face {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 375, name: "hp.Shapes$Face", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.n, to);
        rt::cycles::see(&self.t, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.p, &o.p) && rt::Key::same(&self.n, &o.n) && rt::Key::same(&self.t, &o.t) && rt::Key::same(&self.side, &o.side)
            && rt::Key::same(&self.lay, &o.lay))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.p)), rt::Key::hash(&self.n)), rt::Key::hash(&self.t)),
            rt::Key::hash(&self.side)), rt::Key::hash(&self.lay)))
    }
}
#[allow(dead_code)]
impl Face {
    pub fn new(p: &Arr<Arr<f64>>, n: &Arr<Arr<f64>>, t: &Arr<Arr<f64>>, side: i32, lay: i32) -> Ref<Face> { Ref::new(Face { p: p.clone(), n: n.clone(),
        t: t.clone(), side, lay }) }
}

// ------------------------------------------------------------ making
#[derive(Default)]
#[repr(C)]
pub struct Maker {
    pub f: Fin<List<Ref<Face>>>,
    pub b: Fin<List<Arr<f32>>>,
    pub mid: Var<f64>,
}
impl rt::Obj for Maker {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 376, name: "hp.Shapes$Maker", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.f, to);
        rt::cycles::see(&self.b, to);
    }
}
#[allow(dead_code)]
impl Maker {
    pub fn new() -> Ref<Maker> {
        let it = Ref::<Maker>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.f, List::new());
        Fin::init(&self.b, List::new());
    }
    pub fn box_(&self, v: &Arr<f64>) -> Ref<Maker> {
        for i in (0..v.len()).step_by(6) {
            self.b.add(arr![v[i] as f32, v[i + 1] as f32, v[i + 2] as f32, v[i + 3] as f32, v[i + 4] as f32, v[i + 5] as f32]);
        }
        me(self)
    }
    pub fn face(&self, n: &Arr<f64>, p: &Arr<Arr<f64>>) {
        let ns: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(p.len());
        ns.fill(n.clone());
        self.face_4(&ns, &Arr::NULL, -2, p);
    }
    /// Corners in any direction; t and lay may be left out.
    pub fn face_4(&self, n: &Arr<Arr<f64>>, t: &Arr<Arr<f64>>, mut lay: i32, p: &Arr<Arr<f64>>) {
        let mut n = n.clone();
        let mut t = t.clone();
        let mut p = p.clone();
        let ux: f64 = p[1][0] - p[0][0];
        let uy: f64 = p[1][1] - p[0][1];
        let uz: f64 = p[1][2] - p[0][2];
        let wx: f64 = p[2][0] - p[0][0];
        let wy: f64 = p[2][1] - p[0][1];
        let wz: f64 = p[2][2] - p[0][2];
        let cx: f64 = uy * wz - uz * wy;
        let cy: f64 = uz * wx - ux * wz;
        let cz: f64 = ux * wy - uy * wx;
        let m: Arr<f64> = Arr::<f64>::new(3);
        for q in n.iter() {
            for i in 0..3 { m.add(i, q[i] / n.len() as f64); }
        }
        if cx * m[0] + cy * m[1] + cz * m[2] < 0. {
            p = p.copy();
            n = n.copy();
            p.reverse();
            n.reverse();
            if !t.is_null() {
                t = t.copy();
                t.reverse();
            }
        }
        let mut side: i32 = -1;
        for s in 0_i32..6 {
            if (m[s / 2] * (if s % 2 == 0 { 1 } else { -1 }) as f64) < 0.999 { continue; }
            let mut all: bool = true;
            for q in p.iter() { all &= (q[s / 2] - (if s % 2 == 0 { 1 } else { 0 }) as f64).abs() < 1e-6; }
            if all { side = s; }
        }
        let ax: f64 = m[0].abs();
        let ay: f64 = m[1].abs();
        let az: f64 = m[2].abs();
        if lay == -2 { lay = if ay > 0.55 { if m[1] > 0. { 0 } else { 2 } } else { 1 }; }
        if t.is_null() {
            t = Arr::<Arr<f64>>::new(p.len());
            for i in 0..p.len() {
                let q: Arr<f64> = p[i].clone();
                t.set(i, if ay >= ax - 1e-6 && ay >= az - 1e-6 { arr![q[0], if m[1] > 0. { q[2] } else { 1. - q[2] }] } else if ax >= az { arr![if m[0] > 0. { 1. - q[2] } else { q[2] }, 1. - q[1]] } else { arr![if m[2] > 0. { q[0] } else { 1. - q[0] }, 1. - q[1]] });
            }
        }
        self.f.add(Face::new(&p, &n, &t, side, lay));
    }
    /// The outside of all boxes together, in as few rectangles as possible.
    pub fn skin(&self, v: &Arr<f64>) -> Ref<Maker> {
        self.box_(v);
        let c: Arr<Set<f64>> = arr![Set::sorted(), Set::sorted(), Set::sorted()];
        for i in 0..v.len() { c[i % 3].add(v[i]); }
        let g: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(3);
        for k in 0..3 {
            g.set(k, Arr::<f64>::new(c[k].size()));
            let mut i: i32 = 0;
            for d in c[k].clone().iter() { g[k].clone().set(rt::num::inc(&mut i), d); }
        }
        let X: i32 = g[0].len() - 1;
        let Y: i32 = g[1].len() - 1;
        let Z: i32 = g[2].len() - 1;
        let in_: Arr<Arr<Arr<bool>>> = grid![bool; X + 2, Y + 2, Z + 2];
        for i in 0..X {
            for j in 0..Y {
                for k in 0..Z {
                    let x: f64 = (g[0][i] + g[0][i + 1]) / 2.;
                    let y: f64 = (g[1][j] + g[1][j + 1]) / 2.;
                    let z: f64 = (g[2][k] + g[2][k + 1]) / 2.;
                    for q in (0..v.len()).step_by(6) {
                        if x > v[q] && x < v[q + 3] && y > v[q + 1] && y < v[q + 4] && z > v[q + 2] && z < v[q + 5] { in_[i + 1][j + 1].set(k + 1, true); }
                    }
                }
            }
        }
        let S: Arr<i32> = arr![X, Y, Z];
        for s in 0..6 {
            let a: i32 = s / 2;
            let u: i32 = (a + 1) % 3;
            let w: i32 = (a + 2) % 3;
            let dir: i32 = if s % 2 == 0 { 1 } else { -1 };
            {
                let mut l: i32 = 1;
                while l <= S[a] {
                    let m: Arr<Arr<bool>> = grid![bool; S[u] + 2, S[w] + 2];
                    let q: Arr<i32> = Arr::<i32>::new(3);
                    {
                        let mut i: i32 = 1;
                        while i <= S[u] {
                            {
                                let mut j: i32 = 1;
                                while j <= S[w] {
                                    q.set(a, l);
                                    q.set(u, i);
                                    q.set(w, j);
                                    let here: bool = in_[q[0]][q[1]][q[2]];
                                    q.set(a, l + dir);
                                    m[i].set(j, here && !in_[q[0]][q[1]][q[2]]);
                                    j += 1;
                                }
                            }
                            i += 1;
                        }
                    }
                    {
                        let mut j: i32 = 1;
                        while j <= S[w] {
                            {
                                let mut i: i32 = 1;
                                while i <= S[u] {
                                    'c1: {
                                        if !m[i][j] { break 'c1; }
                                        let mut e: i32 = i;
                                        while e + 1 <= S[u] && m[e + 1][j] { e += 1; }
                                        let mut h: i32 = j;
                                        'l2: while h + 1 <= S[w] {
                                            for r in i..=e {
                                                if !m[r][h + 1] { break 'l2; }
                                            }
                                            h += 1;
                                        }
                                        for r in i..=e {
                                            for o in j..=h { m[r].set(o, false); }
                                        }
                                        let at: f64 = g[a][if dir > 0 { l } else { l - 1 }];
                                        let p: Arr<Arr<f64>> = grid![f64; 4, 3];
                                        for r in 0..4 {
                                            p[r].set(a, at);
                                            p[r].set(u, if r == 1 || r == 2 { g[u][e] } else { g[u][i - 1] });
                                            p[r].set(w, if r > 1 { g[w][h] } else { g[w][j - 1] });
                                        }
                                        self.face(&Shapes::st().N[s].clone(), &p);
                                    }
                                    i += 1;
                                }
                            }
                            j += 1;
                        }
                    }
                    l += 1;
                }
            }
        }
        me(self)
    }
    /// A flat outline drawn along the way d looks (first number, 0 to 1) and upwards, as wide as the block. Every row of tri is one convex piece of it.
    pub fn prism(&self, d: i32, o: &Arr<Arr<f64>>, tri: &Arr<Arr<i32>>, smooth: &Arr<Arr<f64>>) -> Ref<Maker> {
        for t in tri.slice() {
            for e in 0..2 {
                let p: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(t.len());
                for i in 0..t.len() { p.set(i, Maker::at(d, o[t[i]][0], o[t[i]][1], e as f64)); }
                let a: Arr<f64> = Maker::at(d, 0., 0., 0.);
                let b: Arr<f64> = Maker::at(d, 0., 0., 1.);
                let k: f64 = (if e == 0 { -1 } else { 1 }) as f64;
                self.face(&arr![(b[0] - a[0]) * k, 0., (b[2] - a[2]) * k], &p);
            }
        }
        let mut area: f64 = 0.;
        for i in 0..o.len() {
            let a: Arr<f64> = o[i].clone();
            let b: Arr<f64> = o[(i + 1) % o.len()].clone();
            area += a[0] * b[1] - b[0] * a[1];
        }
        for i in 0..o.len() {
            let a: Arr<f64> = o[i].clone();
            let b: Arr<f64> = o[(i + 1) % o.len()].clone();
            let na: f64 = (b[1] - a[1]) * signum(area);
            let nb: f64 = -(b[0] - a[0]) * signum(area);
            let l: f64 = hypot(na, nb);
            if l < 1e-9 { continue; }
            let z: Arr<f64> = Maker::at(d, 0., 0., 0.);
            let q: Arr<f64> = Maker::at(d, na / l, nb / l, 0.);
            let n: Arr<f64> = arr![q[0] - z[0], q[1] - z[1], q[2] - z[2]];
            let mut ns: Arr<Arr<f64>> = arr![n.clone(), n.clone(), n.clone(), n.clone()];
            if !smooth.is_null() && !smooth[i].is_null() && !smooth[(i + 1) % o.len()].is_null() {
                let s: Arr<f64> = smooth[i].clone();
                let r: Arr<f64> = smooth[(i + 1) % o.len()].clone();
                let S: Arr<f64> = Maker::at(d, s[0], s[1], 0.);
                let R: Arr<f64> = Maker::at(d, r[0], r[1], 0.);
                let n0: Arr<f64> = arr![S[0] - z[0], S[1] - z[1], S[2] - z[2]];
                let n1: Arr<f64> = arr![R[0] - z[0], R[1] - z[1], R[2] - z[2]];
                ns = arr![n0.clone(), n0.clone(), n1.clone(), n1.clone()];
            }
            self.face_4(&ns, &Arr::NULL, -2, &arr![Maker::at(d, a[0], a[1], 0.), Maker::at(d, a[0], a[1], 1.), Maker::at(d, b[0], b[1], 1.), Maker::at(d, b[0],
                b[1], 0.)]);
        }
        me(self)
    }
    pub fn at(d: i32, a: f64, y: f64, c: f64) -> Arr<f64> {
        if d == 0 { arr![a, y, c] } else if d == 1 { arr![1. - a, y, c] } else if d == 2 { arr![c, y, a] } else { arr![c, y, 1. - a] }
    }
    /// Round about the y axis: radius and height pairs from below, with soft shading where the outline is a curve.
    pub fn lathe(&self, n: i32, soft: bool, rh: &Arr<f64>) -> Ref<Maker> {
        {
            let mut k: i32 = 0;
            while k + 3 < rh.len() {
                'c3: {
                    let r0: f64 = rh[k];
                    let h0: f64 = rh[k + 1];
                    let r1: f64 = rh[k + 2];
                    let h1: f64 = rh[k + 3];
                    if (h1 - h0).abs() < 1e-9 && r0 == r1 { break 'c3; }
                    for i in 0_i32..n {
                        let a: f64 = (i as f64 + 0.5) * 2. * PI / n as f64;
                        let b: f64 = (i as f64 + 1.5) * 2. * PI / n as f64;
                        let mut p: Arr<Arr<f64>> = arr![Maker::ring(r0, h0, a), Maker::ring(r0, h0, b), Maker::ring(r1, h1, b), Maker::ring(r1, h1, a)];
                        let l: f64 = hypot(h1 - h0, r0 - r1);
                        let nr: f64 = (h1 - h0) / l;
                        let ny: f64 = (r0 - r1) / l;
                        let mut m: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(4);
                        for c in 0_i32..4 {
                            let g: f64 = if c == 0 || c == 3 { a } else { b };
                            if soft && nr.abs() > 1e-6 {
                                let q: f64 = if c < 2 { r0 } else { r1 };
                                let h: f64 = if c < 2 { h0 } else { h1 };
                                let s: f64 = if hypot(q, h - 0.5) < 1e-9 { 1. } else { hypot(q, h - self.mid.get()) };
                                m.set(c, arr![g.sin() * q / s, (h - self.mid.get()) / s, g.cos() * q / s]);
                            } else { m.set(c, arr![g.sin() * nr, ny, g.cos() * nr]); }
                        }
                        let u0: f64 = i as f64 / n as f64;
                        let u1: f64 = (i as f64 + 1.) / n as f64;
                        let mut t: Arr<Arr<f64>> = if ny.abs() > 0.8 && !soft { Arr::NULL } else { arr![arr![u0, 1. - h0], arr![u1, 1. - h0], arr![u1,
                            1. - h1], arr![u0, 1. - h1]] };
                        if r0 < 1e-6 {
                            p = arr![p[0].clone(), p[2].clone(), p[3].clone()];
                            m = arr![m[0].clone(), m[2].clone(), m[3].clone()];
                            if !t.is_null() { t = arr![t[0].clone(), t[2].clone(), t[3].clone()]; }
                        } else if r1 < 1e-6 {
                            p = arr![p[0].clone(), p[1].clone(), p[2].clone()];
                            m = arr![m[0].clone(), m[1].clone(), m[2].clone()];
                            if !t.is_null() { t = arr![t[0].clone(), t[1].clone(), t[2].clone()]; }
                        }
                        self.face_4(&m, &t, if soft { 1 } else { -2 }, &p);
                    }
                }
                k += 2;
            }
        }
        me(self)
    }
    pub fn ring(r: f64, h: f64, a: f64) -> Arr<f64> { arr![0.5 + a.sin() * r, h, 0.5 + a.cos() * r] }
    pub fn done(&self, s: i32) {
        Shapes::st().FACES.set(s, self.f.to_arr());
        Shapes::st().BOX.set(s, self.b.to_arr());
    }
    /// The same lying down: up becomes +x or +z.
    pub fn lying(&self, s: i32, x: bool) {
        let o: Arr<Ref<Face>> = Arr::<Ref<Face>>::new(self.f.size());
        for i in 0..o.len() {
            let c: Ref<Face> = self.f.get(i);
            let p: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(c.p.len());
            let n: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(c.p.len());
            for k in 0..p.len() {
                let a: Arr<f64> = c.p[k].clone();
                let b: Arr<f64> = c.n[k].clone();
                p.set(k, if x { arr![a[1], a[2], a[0]] } else { arr![a[2], a[0], a[1]] });
                n.set(k, if x { arr![b[1], b[2], b[0]] } else { arr![b[2], b[0], b[1]] });
            }
            o.set(i, Face::new(&p, &n, &c.t, if c.side < 0 { -1 } else if x { arr![4, 5, 0, 1, 2, 3][c.side] } else { arr![2, 3, 4, 5, 0, 1][c.side] }, c.lay));
        }
        Shapes::st().FACES.set(s, o.clone());
        let q: Arr<Arr<f32>> = Arr::<Arr<f32>>::new(self.b.size());
        for i in 0..q.len() {
            let a: Arr<f32> = self.b.get(i);
            q.set(i, if x { arr![a[1], a[2], a[0], a[4], a[5], a[3]] } else { arr![a[2], a[0], a[1], a[5], a[3], a[4]] });
        }
        Shapes::st().BOX.set(s, q.clone());
    }
}

