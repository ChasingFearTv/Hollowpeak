use crate::prelude::*;

/// Moves the six Veil guardians: their arms, hands, heads, halos and robes. tools/guardians.py makes the models and their bones.
/// A body looks along +z, its left is +x. All turns are meant in the rest pose, where no bone is turned.
type V = [f64; 3];
/// x, y, z, w, as in Q.
type T = [f64; 4];

fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn times(a: V, k: f64) -> V { [a[0] * k, a[1] * k, a[2] * k] }
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn len(a: V) -> f64 { dot(a, a).sqrt() }
fn unit(a: V) -> V { times(a, 1. / len(a).max(1e-9)) }
fn mix(a: f64, b: f64, t: f64) -> f64 { a + (b - a) * t }
fn mix3(a: V, b: V, t: f64) -> V { std::array::from_fn(|i| mix(a[i], b[i], t)) }
fn ease(t: f64) -> f64 { let x = t.clamp(0., 1.); x * x * (3. - 2. * x) }
fn mul(a: T, b: T) -> T {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
fn rot(q: T, v: V) -> V {
    let u = [q[0], q[1], q[2]];
    let t = times(cross(u, v), 2.);
    add(add(v, times(t, q[3])), cross(u, t))
}
/// Around a line by its length in radians.
fn turn(r: V) -> T {
    let a = len(r);
    if a < 1e-9 { return [0., 0., 0., 1.]; }
    let s = (a / 2.).sin() / a;
    [r[0] * s, r[1] * s, r[2] * s, (a / 2.).cos()]
}
/// The smallest turn that takes the way of a into the way of b.
fn arc(a: V, b: V) -> T {
    let (a, b) = (unit(a), unit(b));
    let c = cross(a, b);
    let w = 1. + dot(a, b);
    if w < 1e-6 { return turn(times(unit(cross(a, if a[0].abs() < 0.8 { [1., 0., 0.] } else { [0., 1., 0.] })), std::f64::consts::PI)); }
    let l = (dot(c, c) + w * w).sqrt();
    [c[0] / l, c[1] / l, c[2] / l, w / l]
}
/// The turn that takes the way f and the side n of one thing into those of another.
fn aim(f0: V, n0: V, f: V, n: V) -> T {
    let q = arc(f0, f);
    let f = unit(f);
    let a = rot(q, unit(sub(n0, times(unit(f0), dot(n0, unit(f0))))));
    let b = unit(sub(n, times(f, dot(n, f))));
    mul(turn(times(f, dot(cross(a, b), f).atan2(dot(a, b)))), q)
}

/// Where a hand is: out to its own side, up and forward; where its fingers point and its palm looks, out, up and forward too; how far it is closed.
#[derive(Clone, Copy)]
struct Hand {
    at: V,
    f: V,
    n: V,
    curl: f64,
}
const fn hand(at: V, f: V, n: V, curl: f64) -> Hand { Hand { at, f, n, curl } }
/// A whole attitude. hands: left, right. lean: forward, twist: to the left, bow: the head, go: steps towards the foe, up: rises.
#[derive(Clone, Copy)]
struct Stance {
    hands: [Hand; 2],
    lean: f64,
    twist: f64,
    bow: f64,
    go: f64,
    up: f64,
}
const fn stance(l: Hand, r: Hand, lean: f64, twist: f64, bow: f64, go: f64, up: f64) -> Stance { Stance { hands: [l, r], lean, twist, bow, go, up } }
fn between(a: &Stance, b: &Stance, t: f64) -> Stance {
    let h = |i: usize| {
        let (a, b) = (&a.hands[i], &b.hands[i]);
        Hand { at: mix3(a.at, b.at, t), f: mix3(unit(a.f), unit(b.f), t), n: mix3(unit(a.n), unit(b.n), t), curl: mix(a.curl, b.curl, t) }
    };
    Stance { hands: [h(0), h(1)], lean: mix(a.lean, b.lean, t), twist: mix(a.twist, b.twist, t), bow: mix(a.bow, b.bow, t), go: mix(a.go, b.go, t), up: mix(a.up, b.up, t) }
}
const IN: V = [-1., 0., 0.];
const UP: V = [0., 1., 0.];
const DOWN: V = [0., -1., 0.];
const BACK: V = [0., 0., -1.];
const AHEAD: V = [0., 0., 1.];

/// How each of them waits: Varg with his fists ready, the Prior in prayer, the Queen offering a hand, the Jackal with crossed arms like a king in his tomb,
/// the Drowned King with open palms, the Oracle with a finger at her brow.
static REST: [Stance; 6] = [
    stance(hand([0.52, 0.84, 0.22], [0., -0.5, 0.8], IN, 0.8), hand([0.52, 0.84, 0.22], [0., -0.5, 0.8], IN, 0.8), 0.05, 0., 0.03, 0., 0.),
    stance(hand([0.024, 1.03, 0.34], [0., 0.9, 0.3], IN, 0.04), hand([0.024, 1.03, 0.34], [0., 0.9, 0.3], IN, 0.04), 0.08, 0., 0.20, 0., 0.),
    stance(hand([0.42, 0.82, 0.14], [0.35, -0.8, 0.35], [-0.7, 0., -0.5], 0.18), hand([0.22, 1.08, 0.38], [0.15, 0.25, 0.9], UP, 0.22), -0.03, 0.08, -0.05, 0., 0.),
    stance(hand([-0.13, 1.19, 0.25], [-0.75, 0.6, 0.], BACK, 0.35), hand([-0.13, 1.15, 0.30], [-0.75, 0.6, 0.], BACK, 0.35), -0.04, 0., 0., 0., 0.),
    stance(hand([0.50, 0.92, 0.28], [0.35, 0.05, 0.8], UP, 0.22), hand([0.50, 0.92, 0.28], [0.35, 0.05, 0.8], UP, 0.22), 0., 0., 0.06, 0., 0.),
    stance(hand([0.27, 1.06, 0.36], [0.1, 0.25, 0.9], UP, 0.15), hand([0.20, 1.44, 0.20], [-0.45, 0.85, -0.1], [-0.7, -0.2, -0.5], 0.30), 0.02, -0.06, 0.08, 0., 0.),
];
/// The blow lands this long after they begin it.
pub const WIND: f64 = 0.35;
pub const END: f64 = 1.15;
/// What they do when they strike: the time and the attitude.
static BLOWS: [[(f64, Stance); 4]; 6] = [
    [ // Varg brings both fists down on the ice
        (0.25, stance(hand([0.15, 1.80, -0.02], [0., 1., -0.3], IN, 1.), hand([0.15, 1.80, -0.02], [0., 1., -0.3], IN, 1.), -0.22, 0., -0.15, 0.15, 0.14)),
        (WIND + 0.03, stance(hand([0.13, 0.84, 0.50], [0., -0.5, 0.8], IN, 1.), hand([0.13, 0.84, 0.50], [0., -0.5, 0.8], IN, 1.), 0.50, 0., -0.10, 1., -0.10)),
        (0.60, stance(hand([0.15, 0.80, 0.46], [0., -0.6, 0.7], IN, 1.), hand([0.15, 0.80, 0.46], [0., -0.6, 0.7], IN, 1.), 0.42, 0., -0.12, 0.9, -0.08)),
        (0.80, stance(hand([0.40, 0.84, 0.32], [0., -0.5, 0.8], IN, 0.9), hand([0.40, 0.84, 0.32], [0., -0.5, 0.8], IN, 0.9), 0.18, 0., 0., 0.4, 0.)),
    ],
    [ // the Prior takes hold of a life and draws it in
        (0.24, stance(hand([0.03, 1.12, 0.25], [-0.6, 0.6, 0.], BACK, 0.3), hand([0.12, 1.36, 0.56], [0., 0.25, 1.], DOWN, 0.), 0.16, 0.25, 0., 0.5, 0.06)),
        (WIND, stance(hand([0.03, 1.12, 0.25], [-0.6, 0.6, 0.], BACK, 0.4), hand([0.10, 1.34, 0.58], [0., 0.15, 1.], DOWN, 0.95), 0.20, 0.32, 0., 0.5, 0.05)),
        (0.68, stance(hand([0.03, 1.12, 0.25], [-0.6, 0.6, 0.], BACK, 0.3), hand([0.03, 1.19, 0.30], [-0.5, 0.6, 0.2], BACK, 0.95), -0.14, -0.10, -0.22, 0., 0.10)),
        (0.90, stance(hand([0.03, 1.10, 0.27], [-0.3, 0.9, 0.2], BACK, 0.2), hand([0.04, 1.14, 0.32], [-0.3, 0.9, 0.2], BACK, 0.4), -0.06, 0., 0., 0., 0.04)),
    ],
    [ // the Queen calls her thorns out of the ground
        (0.24, stance(hand([0.34, 0.78, 0.38], [0.1, -0.5, 0.7], UP, 0.85), hand([0.34, 0.78, 0.38], [0.1, -0.5, 0.7], UP, 0.85), 0.26, 0., 0.10, 0.2, -0.08)),
        (WIND + 0.06, stance(hand([0.46, 1.66, 0.28], [0.25, 1., 0.1], AHEAD, 0.), hand([0.46, 1.66, 0.28], [0.25, 1., 0.1], AHEAD, 0.), -0.16, 0., -0.22, 0.3, 0.22)),
        (0.66, stance(hand([0.50, 1.62, 0.26], [0.35, 0.9, 0.1], AHEAD, 0.15), hand([0.50, 1.62, 0.26], [0.35, 0.9, 0.1], AHEAD, 0.15), -0.14, 0., -0.20, 0.2, 0.18)),
        (0.88, stance(hand([0.50, 1.15, 0.25], [0.5, 0.2, 0.5], AHEAD, 0.2), hand([0.40, 1.15, 0.32], [0.3, 0.3, 0.8], UP, 0.2), -0.05, 0., 0., 0., 0.05)),
    ],
    [ // the Jackal hurls a piece of the sun
        (0.24, stance(hand([0.10, 1.34, 0.54], [0., 0.2, 1.], DOWN, 0.1), hand([0.40, 1.62, -0.26], [0.1, 0.8, -0.5], AHEAD, 0.7), -0.16, -0.60, 0., 0.1, 0.10)),
        (WIND + 0.02, stance(hand([0.42, 1.02, -0.06], [0.1, -0.6, 0.3], IN, 0.6), hand([0.06, 1.30, 0.60], [0., 0., 1.], DOWN, 0.), 0.26, 0.60, 0., 0.7, 0.)),
        (0.58, stance(hand([0.44, 0.98, -0.02], [0.1, -0.6, 0.3], IN, 0.5), hand([0.02, 1.20, 0.58], [0., -0.1, 1.], DOWN, 0.05), 0.24, 0.55, 0., 0.6, 0.)),
        (0.82, stance(hand([0.20, 1.06, 0.26], [-0.5, 0.3, 0.3], BACK, 0.4), hand([0.10, 1.10, 0.40], [-0.5, 0.3, 0.4], BACK, 0.4), 0.06, 0.15, 0., 0.2, 0.)),
    ],
    [ // the King opens his arms and closes the sea over them
        (0.25, stance(hand([0.80, 1.40, 0.20], [0.9, 0.3, 0.3], AHEAD, 0.), hand([0.80, 1.40, 0.20], [0.9, 0.3, 0.3], AHEAD, 0.), -0.20, 0., -0.12, 0.1, 0.16)),
        (WIND + 0.04, stance(hand([0.10, 1.10, 0.48], [0., 0.2, 1.], IN, 0.75), hand([0.10, 1.10, 0.48], [0., 0.2, 1.], IN, 0.75), 0.34, 0., 0., 0.5, -0.02)),
        (0.68, stance(hand([0.07, 1.04, 0.38], [0., 0.4, 0.9], IN, 1.), hand([0.07, 1.04, 0.38], [0., 0.4, 0.9], IN, 1.), 0.22, 0., 0.10, 0.3, 0.)),
        (0.88, stance(hand([0.34, 1., 0.34], [0.2, 0.2, 0.9], UP, 0.4), hand([0.34, 1., 0.34], [0.2, 0.2, 0.9], UP, 0.4), 0.06, 0., 0., 0.1, 0.)),
    ],
    [ // the Oracle cuts the thread she sees
        (0.24, stance(hand([0.24, 1.20, 0.44], [0., 0.3, 1.], UP, 0.1), hand([0.26, 1.80, 0.02], [0.1, 1., -0.2], AHEAD, 0.25), -0.16, -0.40, -0.05, 0.2, 0.12)),
        (WIND + 0.03, stance(hand([0.42, 0.98, -0.02], [0.2, -0.6, 0.2], IN, 0.4), hand([-0.16, 0.98, 0.50], [-0.5, -0.4, 0.7], [-0.6, -0.6, -0.2], 0.), 0.30, 0.55, 0.05, 1., -0.05)),
        (0.58, stance(hand([0.44, 0.96, 0.02], [0.2, -0.6, 0.2], IN, 0.4), hand([-0.20, 0.90, 0.40], [-0.7, -0.4, 0.4], [-0.5, -0.7, -0.3], 0.05), 0.26, 0.60, 0.08, 0.8, -0.05)),
        (0.82, stance(hand([0.32, 1.04, 0.28], [0.1, 0.1, 0.9], UP, 0.2), hand([0.18, 1.20, 0.34], [-0.2, 0.7, 0.4], [-0.7, -0.2, -0.5], 0.3), 0.08, 0.1, 0.05, 0.3, 0.)),
    ],
];

struct Arm {
    upper: usize,
    fore: usize,
    hand: usize,
    fing: usize,
    tips: usize,
    thumb: usize,
}
/// A strip of cloth or hair: its two bones, how far the wind lifts it and its own beat.
struct Strip {
    a: usize,
    b: usize,
    loose: f64,
    beat: f64,
}
/// One guardian's bones and how it stands right now.
pub struct Wraith {
    kind: usize,
    /// Number in the model, the bone it hangs on and where it rests; parents come first.
    bones: Vec<(usize, usize, V)>,
    root: usize,
    chest: usize,
    head: usize,
    halo: usize,
    arms: [Arm; 2],
    strips: Vec<Strip>,
    q: Vec<T>,
    p: Vec<V>,
    last: V,
    yaw: f64,
    fast: V,
    slow: V,
    spin: f64,
    look: f64,
    age: f64,
    go: f64,
    out: Arr<f32>,
}
impl Wraith {
    /// The skin of a model on its own bones. Null if it brings none.
    pub fn mesh(name: &Str) -> Ref<bodies::Mesh> {
        let r: Ref<models::Raw> = Models::st().ALL.get(&Pictures::key(name));
        if r.is_null() || r.names.peek().is_null() { return Ref::NULL; }
        let none: Arr<i32> = Arr::<i32>::new(0);
        let like: Ref<bodies::Mesh> = bodies::Mesh::new(&none, &none, r.names.peek().len());
        let m: Ref<bodies::Mesh> = Models::build(&r, &Models::id(), &like, &Arr::<f32>::new(0), models::How::UPRIGHT);
        for i in 0..r.bone.peek().len() {
            m.v.peek().set(i * 9 + 5, r.bone.peek()[i]);
            m.v.peek().set(i * 9 + 6, r.pull.peek()[i]);
            // files give red first, the graphics card wants it last
            let c = r.col.peek()[i];
            m.v.peek().set(i * 9 + 4, (c >> 16 & 255) | (c & 0xff00) | (c & 255) << 16);
        }
        m
    }
    pub fn new(kind: usize, name: &Str) -> Option<Wraith> {
        let r: Ref<models::Raw> = Models::st().ALL.get(&Pictures::key(name));
        if r.is_null() || r.names.peek().is_null() { return None; }
        let names: Vec<String> = r.names.peek().iter().map(|s| s.to_string()).collect();
        let at = Models::joints(name);
        let mut order: Vec<(String, String)> = vec![];
        for o in Json::list(r.add.peek()).iter() {
            let l = Json::list(&o);
            order.push((l.get(0).take::<Str>().to_string(), l.get(1).take::<Str>().to_string()));
        }
        let find = |n: &str| order.iter().position(|o| o.0 == n);
        let mut bones = vec![];
        for (i, (n, up)) in order.iter().enumerate() {
            let a: Arr<f64> = at.get(&Str::from(n.as_str()));
            let up = if i == 0 { 0 } else { find(up).filter(|&u| u < i)? };
            if a.is_null() { return None; }
            bones.push((names.iter().position(|x| x == n)?, up, [a[0], a[1], a[2]]));
        }
        let arm = |c: &str| -> Option<Arm> {
            let f = |n: &str| find(&format!("{n}{c}"));
            Some(Arm { upper: f("arm")?, fore: f("fore")?, hand: f("hand")?, fing: f("fing")?, tips: f("tips")?, thumb: f("thumb")? })
        };
        let mut strips = vec![];
        for (i, (n, _)) in order.iter().enumerate() {
            let Some(s) = n.strip_suffix(['a', 'A']) else { continue };
            let Some(b) = find(&format!("{s}b")).or_else(|| find(&format!("{s}B"))) else { continue };
            let loose = if n.starts_with("wisp") { 1. } else if n.starts_with("cloak") { 0.85 } else { 0.5 };
            strips.push(Strip { a: i, b, loose, beat: i as f64 * 2.399 });
        }
        let n = bones.len();
        Some(Wraith {
            kind, root: find("root")?, chest: find("chest")?, head: find("head")?, halo: find("halo")?, arms: [arm("L")?, arm("R")?], strips,
            q: vec![[0., 0., 0., 1.]; n], p: bones.iter().map(|b| b.2).collect(), last: [f64::NAN; 3], yaw: 0., fast: [0.; 3], slow: [0.; 3], spin: 0.,
            look: 0., age: 0., go: 0., out: Arr::<f32>::new(names.len() as i32 * 12), bones,
        })
    }
    /// How far it has stepped towards its foe, 0 to 1.
    pub fn step(&self) -> f64 { self.go }
    /// The attitude in the middle of a blow, and how much of it shows.
    fn blow(&self, t: f64) -> (Stance, f64) {
        let l = &BLOWS[self.kind];
        let show = ease(t / 0.16) * ease((END - t) / 0.33);
        let k = l.iter().position(|x| x.0 > t).unwrap_or(l.len());
        if k == 0 { return (l[0].1, show); }
        if k == l.len() { return (l[k - 1].1, show); }
        let (a, b) = (&l[k - 1], &l[k]);
        let x = (t - a.0) / (b.0 - a.0);
        // the blow itself speeds up, everything after it settles
        (between(&a.1, &b.1, if k == 1 { x * x } else { ease(x) }), show)
    }
    /// at: its middle on the ground, in the world. swing: seconds since it began to strike, below 0 when it does not. foe: where the foe stands.
    pub fn pose(&mut self, at: V, yaw: f64, swing: f64, foe: Option<V>, dt: f64) {
        self.age += dt;
        let t = self.age;
        // ---- how it is carried along, seen from itself
        let wrap = |a: f64| (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        let mut v = [0.; 3];
        let mut w = 0.;
        if dt > 1e-4 {
            if self.last[0].is_finite() && len(sub(at, self.last)) < 3. {
                v = times(sub(at, self.last), 1. / dt);
                let l = len(v);
                if l > 7. { v = times(v, 7. / l); }
                w = (wrap(yaw - self.yaw) / dt).clamp(-7., 7.);
            }
            self.last = at;
            self.yaw = yaw;
            v = rot(turn([0., -yaw, 0.]), v);
            self.fast = mix3(self.fast, v, 1. - (-dt / 0.12).exp());
            self.slow = mix3(self.slow, v, 1. - (-dt / 0.34).exp());
            self.spin = mix(self.spin, w, 1. - (-dt / 0.20).exp());
        }
        let go = self.fast;
        // ---- what it wants to do
        let mut s = REST[self.kind];
        let breath = (t * 1.9).sin();
        for (i, h) in s.hands.iter_mut().enumerate() {
            let a = t * 1.1 + i as f64 * if self.kind == 1 || self.kind == 3 { 0. } else { 1.7 };
            h.at = add(h.at, [0.010 * (a * 0.8).sin() * if self.kind == 1 { 0. } else { 1. }, 0.016 * a.sin() + 0.006 * breath, 0.012 * (a * 0.7 + 1.).sin() - (go[2] * 0.030).clamp(-0.08, 0.16)]);
            h.curl += 0.06 * (t * 1.4 + i as f64 * 2.1).sin();
        }
        s.lean += 0.018 * breath + (go[2] * 0.055).clamp(-0.18, 0.34);
        s.twist += 0.03 * (t * 0.6).sin();
        if swing >= 0. {
            let (b, k) = self.blow(swing);
            s = between(&s, &b, k);
        }
        self.go = s.go;
        let want = match foe {
            Some(f) => wrap((f[0] - at[0]).atan2(f[2] - at[2]) - yaw).clamp(-0.9, 0.9),
            None => 0.28 * (t * 0.37).sin() * (t * 0.11 + 1.).sin().signum(),
        };
        self.look += (want - self.look) * (1. - (-dt * 7.).exp());
        // ---- body and head
        let rest = |i: usize| self.bones[i].2;
        let (root, chest, head) = (self.root, self.chest, self.head);
        let mut q = vec![[0., 0., 0., 1.]; self.bones.len()];
        let mut set = vec![false; self.bones.len()];
        let mut own = |i: usize, x: T| { q[i] = x; set[i] = true; };
        own(root, mul(turn([0., s.twist * 0.35, 0.]), turn([s.lean * 0.45, 0., (-go[0] * 0.045).clamp(-0.22, 0.22)])));
        own(chest, mul(turn([0., s.twist * 0.65, 0.]), turn([s.lean * 0.55, 0., 0.])));
        own(head, mul(turn([0., (self.look - s.twist).clamp(-1., 1.), 0.]), turn([s.bow - s.lean * 0.55 + 0.02 * (t * 0.9).sin(), 0., 0.035 * (t * 0.53).sin()])));
        own(self.halo, turn([0., 0., t * 0.35 + if swing >= 0. { 1.2 * ease(swing / END) } else { 0. }]));
        // ---- arms: the hand goes where it should, the elbow follows. Seen from the chest.
        for (a, side, h) in [(&self.arms[0], 1., s.hands[0]), (&self.arms[1], -1., s.hands[1])] {
            let m = |v: V| [v[0] * side, v[1], v[2]];
            let (S, E, W) = (rest(a.upper), rest(a.fore), rest(a.hand));
            let (l1, l2) = (len(sub(E, S)), len(sub(W, E)));
            let way = sub(m(h.at), S);
            let d = len(way).clamp(0.16, (l1 + l2) * 0.985);
            let way = unit(way);
            let along = (l1 * l1 - l2 * l2 + d * d) / (2. * d);
            let pole = m([0.75, -1., -0.45]);
            let off = unit(sub(pole, times(way, dot(pole, way))));
            let elbow = add(times(way, along), times(off, (l1 * l1 - along * along).max(0.).sqrt()));
            let up = arc(sub(E, S), elbow);
            let fore = mul(arc(rot(up, sub(W, E)), sub(times(way, d), elbow)), up);
            let (f0, n0) = (unit(sub(rest(a.fing), W)), [-side, 0., 0.]);
            let hand = aim(f0, n0, m(h.f), m(h.n));
            let inv = |x: T| [-x[0], -x[1], -x[2], x[3]];
            own(a.upper, up);
            own(a.fore, mul(inv(up), fore));
            own(a.hand, mul(inv(fore), hand));
            let close = unit(cross(f0, n0));
            let c = h.curl.clamp(-0.1, 1.);
            own(a.fing, turn(times(close, c * 1.35)));
            own(a.tips, turn(times(close, c * 1.60)));
            own(a.thumb, turn(times(close, c * 0.70)));
        }
        // ---- cloth and hair hang back, swing out in turns and never quite rest
        for c in &self.strips {
            let r = rest(c.a);
            let gust = |f: f64, o: f64| (t * f + c.beat + o).sin();
            let drag = |v: V| [-v[0] * 0.13 - self.spin * r[2] * 0.30 + r[0] * self.spin.abs() * 0.12, -v[2] * 0.13 + self.spin * r[0] * 0.30 + r[2] * self.spin.abs() * 0.12];
            for (b, v, k, o, most) in [(c.a, self.fast, 0.55, 0., 0.65), (c.b, self.slow, 0.95, -1.1, 0.95)] {
                let d = drag(v);
                let lift = v[1] * 0.05;
                let mut x = (d[0] + 0.045 * gust(1.7, o) + 0.02 * gust(3.1, o)) * k * c.loose;
                let mut z = (d[1] + 0.055 * gust(1.3, o + 0.7) - lift.abs() * 0.3) * k * c.loose;
                // nothing passes through the body it hangs from
                if r[2] < -0.02 && c.loose < 1. { z = z.min(0.05); }
                let l = (x * x + z * z).sqrt();
                if l > most { x *= most / l; z *= most / l; }
                own(b, turn([-z, 0., x]));
            }
        }
        // ---- from bone to bone
        for (i, b) in self.bones.iter().enumerate() {
            if i == root {
                self.q[i] = q[i];
                self.p[i] = add(b.2, [0., s.up, 0.]);
            } else {
                self.q[i] = if set[i] { mul(self.q[b.1], q[i]) } else { self.q[b.1] };
                self.p[i] = add(self.p[b.1], rot(self.q[b.1], sub(b.2, self.bones[b.1].2)));
            }
        }
    }
    /// A hand in the world, for the light that leaves it.
    pub fn palm(&self, right: bool, at: V, yaw: f64) -> V {
        let a = &self.arms[right as usize];
        add(at, rot(turn([0., yaw, 0.]), self.p[a.fing]))
    }
    /// The bones for the graphics card. at: from the eye.
    pub fn bones(&self, at: V, yaw: f64) -> &Arr<f32> {
        let y = turn([0., yaw, 0.]);
        for (i, b) in self.bones.iter().enumerate() {
            let q = mul(y, self.q[i]);
            let c = [rot(q, [1., 0., 0.]), rot(q, [0., 1., 0.]), rot(q, [0., 0., 1.])];
            let p = add(at, sub(rot(y, self.p[i]), rot(q, b.2)));
            for r in 0..3 {
                let o = (b.0 * 12 + r * 4) as i32;
                for k in 0..3 { self.out.set(o + k as i32, c[k][r] as f32); }
                self.out.set(o + 3, p[r] as f32);
            }
        }
        &self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: V, b: V) -> bool { len(sub(a, b)) < 1e-9 }
    #[test]
    fn turns() {
        assert!(close(rot(turn([0., std::f64::consts::FRAC_PI_2, 0.]), AHEAD), [1., 0., 0.]));
        let (f, n) = (unit([0.3, -0.8, 0.5]), [0.9, 0.1, 0.2]);
        let q = aim(AHEAD, IN, f, n);
        assert!(close(rot(q, AHEAD), f));
        assert!(close(rot(q, IN), unit(sub(n, times(f, dot(n, f))))));
        assert!(close(rot(arc(UP, DOWN), UP), DOWN));
    }
    #[test]
    fn blows() {
        for l in &BLOWS {
            assert!(l.windows(2).all(|p| p[0].0 < p[1].0) && l[0].0 < WIND && (l[1].0 - WIND).abs() < 0.07 && l[3].0 < END);
        }
    }
}
