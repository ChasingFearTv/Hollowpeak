#[allow(unused_imports)]
use crate::prelude::*;

/// A skeleton in its rest pose. Every bone points from its joint to its tip and starts unrotated, so a pose is just one rotation per bone.
#[derive(Default)]
#[repr(C)]
pub struct Rig {
    /// What the solver keeps of this skeleton, see Solver.of.
    pub core: Var<Any>,
    pub core_of: Var<Ref<Solver>>,
    pub core_size: Var<i32>,
    /// The bones ids are of, in the order of the solver.
    pub core_ids: Var<Arr<i32>>,
    pub bones: Fin<List<Ref<Bone>>>,
    pub names: Fin<Map<Str, i32>>,
    pub cuts: Fin<List<Ref<Cut>>>,
    /// Bones that move together as a stiff trunk when the body goes limp.
    pub trunk: Fin<List<i32>>,
    /// Size of the hands, 1 for a person 1.72 m tall, and whether they have fingers.
    pub hand: Var<f64>,
    pub digits: Var<bool>,
}
impl rt::Obj for Rig {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 45, name: "engine.anim.Rig", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.core, to);
        rt::cycles::see(&self.core_of, to);
        rt::cycles::see(&self.core_ids, to);
        rt::cycles::see(&self.bones, to);
        rt::cycles::see(&self.names, to);
        rt::cycles::see(&self.cuts, to);
        rt::cycles::see(&self.trunk, to);
    }
}
#[allow(dead_code)]
impl Rig {
    pub fn new() -> Ref<Rig> {
        let it = Ref::<Rig>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.bones, List::new());
        Fin::init(&self.names, Map::new());
        Fin::init(&self.cuts, List::new());
        Fin::init(&self.trunk, List::new());
        self.hand.set(1.);
    }
    pub fn bone(&self, name: &Str, parent: &Str, v: &Arr<f64>) -> Ref<Rig> {
        let p: i32 = if parent.is_null() { -1 } else { self.id(parent) };
        let i: i32 = self.bones.size();
        let b: Ref<Bone> = Bone::new(name, i, p, v);
        if p >= 0 { b.part.set(self.bones.at(p).part.get()); }
        self.bones.add(b.clone());
        self.names.put_quiet(name.clone(), i);
        me(self)
    }
    pub fn digit(&self, f: i32, k: i32) -> Ref<Rig> {
        let b: Ref<Bone> = self.bones.get(self.bones.size() - 1);
        b.digit.set(f);
        b.knuckle.set(k);
        me(self)
    }
    /// Makes the last bone, which starts where its parent does, carry the skin along the parent and share the turning of the hand: a wrist turns along the
    /// whole forearm, not in one place.
    pub fn twist(&self, share: f64) -> Ref<Rig> {
        self.bones.get(self.bones.size() - 1).twist.set(share);
        me(self)
    }
    /// Joints between the joints: at every knee, elbow, neck and tail a small bone that turns half as far as the joint itself carries the skin around the
    /// bend, so that it bows instead of folding in one line.
    /// Returns for every bone the one at its joint, or -1. Call it after all other bones.
    pub fn halves(&self) -> Arr<i32> {
        let n: i32 = self.bones.size();
        let at: Arr<i32> = Arr::<i32>::new(n);
        for i in 0..n {
            let b: Ref<Bone> = self.bones.get(i);
            at.set(i, -1);
            if b.parent.get() < 0 || b.rides() || b.hang.get() > 0. || b.name.equals(&s!("jaw")) || b.name.starts_with(&s!("jaw"))
                || b.name.equals(&s!("lid")) { continue; }
            at.set(i, self.bones.size());
            self.bone(&cat!("half:", b.name), &self.bones.at(b.parent.get()).name, &arr![b.x.get(), b.y.get(), b.z.get(), b.x.get(), b.y.get() + 0.01,
                b.z.get(), 0.01]);
            let h: Ref<Bone> = self.bones.get(at[i]);
            h.mid.set(i);
            h.part.set(self.bones.at(b.parent.get()).part.get());
        }
        at
    }
    /// Swings on its parent like a tail.
    pub fn soft(&self) -> Ref<Rig> {
        self.bones.get(self.bones.size() - 1).soft.set(true);
        me(self)
    }
    /// Hangs from its parent by its weight, like hair (hang below 1) or a cape (1, stays behind the back); drag: how much the air slows it. See Strand.
    pub fn hangs(&self, hang: f64, drag: f64) -> Ref<Rig> {
        let b: Ref<Bone> = self.bones.get(self.bones.size() - 1);
        b.soft.set(true);
        b.hang.set(hang);
        b.drag.set(drag);
        me(self)
    }
    pub fn trunk(&self, n: &Arr<Str>) -> Ref<Rig> {
        for s in n.slice() { self.trunk.add(self.id(s)); }
        me(self)
    }
    /// Makes the last bone a piece of flesh: muscle, belly or anything else that has a size of its own and swings a little (see Flesh). It turns with its
    /// parent and
    /// takes over the skin and the clothes within reach. Add flesh after all other bones.
    pub fn flesh(&self, reach: f64, pitch: f64, most: f64) -> Ref<Rig> {
        let b: Ref<Bone> = self.bones.get(self.bones.size() - 1);
        b.flesh.set(true);
        b.reach.set(reach);
        b.pitch.set(pitch);
        b.most.set(most);
        me(self)
    }
    /// The last piece of flesh swells while this joint is bent.
    pub fn flexes(&self, joint: &Str, much: f64) -> Ref<Rig> {
        let b: Ref<Bone> = self.bones.get(self.bones.size() - 1);
        b.flex.set(self.id(joint));
        b.tense.set(much);
        me(self)
    }
    /// Makes the last bone, and everything later attached to it, a part that can be severed. r is the thickness at the joint.
    pub fn cut(&self, r: f64) -> Ref<Rig> {
        let b: Ref<Bone> = self.bones.get(self.bones.size() - 1);
        let part: i32 = self.cuts.size() + 1;
        self.cuts.add(Cut::new(part, b.id.get(), self.bones.at(b.parent.get()).part.get(), r));
        b.part.set(part);
        me(self)
    }
    /// Moves joints and tips to where a model has them (six numbers for each bone named). Before the rig is used.
    pub fn place(&self, at: &Map<Str, Arr<f64>>) -> Ref<Rig> {
        self.core.set(Any::NULL);
        for e in at.entries().iter() {
            let i: i32 = self.find(&e.get_key());
            if i < 0 { continue; }
            let b: Ref<Bone> = self.bones.get(i);
            let v: Arr<f64> = e.get_value();
            b.x.set(v[0]);
            b.y.set(v[1]);
            b.z.set(v[2]);
            b.tx.set(v[3]);
            b.ty.set(v[4]);
            b.tz.set(v[5]);
        }
        me(self)
    }
    pub fn id(&self, n: &Str) -> i32 {
        let i: Option<i32> = self.names.get(n);
        if i.is_none() { Ex::text(ExKind::IllegalArgument, &cat!("no bone ", n)).throw(); }
        i.unwrap_or_else(|| rt::shared::null())
    }
    pub fn find(&self, n: &Str) -> i32 { self.names.get_or_default(n, -1) }
    pub fn size(&self) -> i32 { self.bones.size() }
    pub fn get(&self, i: i32) -> Ref<Bone> { self.bones.get(i) }
    pub fn cut_1(&self, part: i32) -> Ref<Cut> { if part <= 0 || part > self.cuts.size() { Ref::NULL } else { self.cuts.get(part - 1) } }
    /// Bit mask of a part and all parts hanging from it.
    pub fn subtree(&self, part: i32) -> i32 {
        let mut m: i32 = 1_i32 << part;
        for c in self.cuts.look() {
            if m >> c.parent_part.get() & 1 != 0 { m |= 1_i32 << c.part.get(); }
        }
        m
    }
    pub fn all_parts(&self) -> i32 { (1_i32 << self.cuts.size() + 1) - 1 }
}

#[derive(Default)]
#[repr(C)]
pub struct Bone {
    pub name: Fin<Str>,
    pub id: Fin<i32>,
    pub parent: Fin<i32>,
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub tx: Var<f64>,
    pub ty: Var<f64>,
    pub tz: Var<f64>,
    pub part: Var<i32>,
    /// Radius used when the bone collides as a ragdoll.
    pub r: Var<f64>,
    pub soft: Var<bool>,
    /// The bone at whose joint this one turns half as far, see halves(), or 0.
    pub mid: Var<i32>,
    /// See hangs().
    pub hang: Var<f64>,
    pub drag: Var<f64>,
    /// A soft part of the body around the line from its joint to its tip, see flesh().
    pub flesh: Var<bool>,
    /// How far its pull reaches, how fast it swings (times a second), how far it may swing, the joint that tenses it (-1 none) and how much it swells then.
    pub reach: Var<f64>,
    pub pitch: Var<f64>,
    pub most: Var<f64>,
    pub tense: Var<f64>,
    pub flex: Var<i32>,
    /// A bone of a finger (see Fingers): 1 to 4 from the index on, 5 the thumb, and which joint of it, from 0.
    pub digit: Var<i32>,
    pub knuckle: Var<i32>,
    /// Turns with the bone behind its parent, this share of it, around the parent's length: see twist().
    pub twist: Var<f64>,
}
impl rt::Obj for Bone {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 46, name: "engine.anim.Rig$Bone", above: &[] };
}
#[allow(dead_code)]
impl Bone {
    pub fn new(n: &Str, i: i32, p: i32, v: &Arr<f64>) -> Ref<Bone> {
        let it = Ref::<Bone>::alloc(); it.construct(n, i, p, v); it
    }
    pub fn construct(&self, n: &Str, i: i32, p: i32, v: &Arr<f64>) {
        self.flex.set(-1);
        Fin::init(&self.name, n.clone());
        Fin::init(&self.id, i);
        Fin::init(&self.parent, p);
        self.x.set(v[0]);
        self.y.set(v[1]);
        self.z.set(v[2]);
        self.tx.set(v[3]);
        self.ty.set(v[4]);
        self.tz.set(v[5]);
        self.r.set(if v.len() > 6 { v[6] } else { 0.06 });
    }
    /// Neither felt by blows nor by a falling body, it only follows its parent.
    pub fn rides(&self) -> bool { self.mid.get() > 0 || self.flesh.get() || self.digit.get() > 0 || self.twist.get() > 0. }
}

/// Body parts that can come off: part number, the bone whose joint is the cut, and the parent part. Part 0 is the core.
#[derive(Default)]
#[repr(C)]
pub struct Cut {
    pub part: Fin<i32>,
    pub bone: Fin<i32>,
    pub parent_part: Fin<i32>,
    pub r: Fin<f64>,
}
impl rt::Obj for Cut {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 47, name: "engine.anim.Rig$Cut", above: &[] };
}
#[allow(dead_code)]
impl Cut {
    pub fn new(p: i32, b: i32, pp: i32, r: f64) -> Ref<Cut> {
        let it = Ref::<Cut>::alloc(); it.construct(p, b, pp, r); it
    }
    pub fn construct(&self, p: i32, b: i32, pp: i32, r: f64) {
        Fin::init(&self.part, p);
        Fin::init(&self.bone, b);
        Fin::init(&self.parent_part, pp);
        Fin::init(&self.r, r);
    }
}

