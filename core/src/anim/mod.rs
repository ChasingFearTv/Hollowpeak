//! Skeletons: how bodies, animals, insects and hands bend, and where that puts every bone. The same as engine/anim in Java, which stays beside it: change both.
//! Lengths are metres of the rest pose, turns are [x, y, z, w]. Pictures need no more than that, so sines come from the machine and may differ from Java's in the last digit.
pub mod api;
mod body;
mod channels;
mod crawler;
mod fighter;
mod flesh;
mod hands;
mod hits;
mod limb;
mod place;
mod quad;
mod soft;
mod turn;
mod walk;
use turn::{V, sub};

/// One bone in its rest pose, see Rig.Bone.
struct Bone {
    at: V,
    tip: V,
    parent: usize,
    /// The bone at whose joint this one turns half as far, or 0.
    mid: usize,
    twist: f64,
    digit: bool,
    /// Follows by itself, so nothing has to be smoothed.
    loose: bool,
    flesh: bool,
    arm: bool,
    leg: bool,
    hind: bool,
    /// How far an arm leans from upright, see Pose.lean.
    lean: Option<[f64; 2]>,
    /// Which part of the body it belongs to, and how thick it is.
    part: i32,
    r: f64,
    /// Swings like a tail; hangs like hair, and how much the air slows it.
    soft: bool,
    hang: f64,
    drag: f64,
    /// Flesh: how fast it swings, how far it may, the joint that tenses it and how much it swells then.
    pitch: f64,
    most: f64,
    tense: f64,
    flex: usize,
}
/// No bone, for the root and for what a skeleton lacks.
const NONE: usize = usize::MAX;
pub struct Rig {
    bones: Vec<Bone>,
    /// The bones a kind of body is moved by, in the order of Rig.ids.
    ids: Vec<usize>,
    hand: f64,
}
/// Numbers per bone in the table from Java.
const WIDE: usize = 22;
impl Rig {
    fn new(t: &[f64], ids: &[i32], hand: f64) -> Option<Rig> {
        let one = |b: &[f64]| {
            let kind = b[11] as i32;
            Bone {
                at: [b[0], b[1], b[2]],
                tip: [b[3], b[4], b[5]],
                parent: if b[6] < 0. { NONE } else { b[6] as usize },
                mid: b[7] as usize,
                twist: b[8],
                digit: b[9] > 0.,
                loose: b[10] as i32 & 1 != 0,
                flesh: b[10] as i32 & 2 != 0,
                arm: kind == 1,
                leg: kind == 2,
                hind: kind == 3,
                lean: (b[12] != 0. || b[13] != 0.).then_some([b[12], b[13]]),
                part: b[14] as i32,
                r: b[15],
                soft: b[10] as i32 & 4 != 0,
                hang: b[16],
                drag: b[17],
                pitch: b[18],
                most: b[19],
                tense: b[20],
                flex: if b[21] < 0. { NONE } else { b[21] as usize },
            }
        };
        let bones: Vec<Bone> = t.chunks_exact(WIDE).map(one).collect();
        let n = bones.len();
        let fine = bones.iter().enumerate().all(|(i, b)| (b.parent < i || b.parent == NONE) && b.mid < n && (b.twist <= 0. || b.parent + 1 < n) && (b.flex == NONE || b.flex < n && bones[b.flex].parent != NONE) && (0..31).contains(&b.part));
        let ids: Vec<usize> = ids.iter().map(|&i| if i < 0 { NONE } else { i as usize }).collect();
        (fine && ids.iter().all(|&i| i < n || i == NONE)).then_some(Rig { bones, ids, hand })
    }
    /// How far apart two joints are at rest.
    fn len(&self, a: usize, b: usize) -> f64 {
        turn::size(sub(self.bones[a].at, self.bones[b].at))
    }
    /// Where the joint of a bone is when its parent is at p and turned by w.
    fn joint(&self, p: V, w: turn::Q, parent: usize, child: usize) -> V {
        turn::add(p, turn::rot(w, sub(self.bones[child].at, self.bones[parent].at)))
    }
}
/// From 0 at a to 1 at b, soft at both ends.
fn ss(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// The value at a time from times and values in turn, soft in between.
fn key(t: f64, k: &[f64]) -> f64 {
    if t <= k[0] {
        return k[1];
    }
    for w in k.windows(4).step_by(2) {
        if t <= w[2] {
            let u = (t - w[0]) / (w[2] - w[0]);
            return w[1] + (w[3] - w[1]) * u * u * (3. - 2. * u);
        }
    }
    k[k.len() - 1]
}
