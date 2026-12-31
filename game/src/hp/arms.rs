#[allow(unused_imports)]
use crate::prelude::*;

/// Weapons and tools made from pictures (res/gear, built by tools/art): which picture belongs to which material and kind, and in what colours.
pub struct Arms;
/// What all of `Arms` share.
#[derive(Default)]
pub struct ArmsStatics {
    /// The eight painted sets.
    pub SETS: Fin<Arr<Str>>,
    /// Set of each head material (Items.HEADS). Those that are not a set themselves take the set's shape in their own colour.
    pub SET: Fin<Arr<i32>>,
    pub OWN: Fin<Arr<bool>>,
    /// The same for armor and shields (Materials.GUARDS).
    pub SUIT: Fin<Arr<i32>>,
    pub TRUE: Fin<Arr<bool>>,
}
static ARMS_STATICS: rt::shared::Statics<ArmsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Arms {
    #[inline]
    pub fn st() -> &'static ArmsStatics { ARMS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static ArmsStatics) {
        Fin::init(&st.SETS, arr![s!("wood"), s!("stone"), s!("iron"), s!("gold"), s!("diamond"), s!("dark"), s!("ice"), s!("fire")]);
        Fin::init(&st.SET, arr![0, 1, 2, 2, 3, 4, 1, 0, 4, 2, 2, 3, 4, 5, 1, 1, 1, 5, 6, 7]);
        Fin::init(&st.OWN, arr![true, true, false, true, true, true, false, false, false, false, false, false, false, false, false, false, false, true, true,
            true]);
        Fin::init(&st.SUIT, arr![0, 0, 0, 1, 2, 2, 3, 0, 4, 2, 2, 3, 4, 4, 5, 0, 4, 1, 0, 2, 5, 1, 1, 0, 1, 5, 6, 7]);
        Fin::init(&st.TRUE, Arr::<bool>::new(28));
        {
            for i in arr![5, 6, 13, Tree::G_WOOD, Tree::G_STONE, Tree::G_SHADE, Tree::G_WINTER, Tree::G_CINDER].iter() { Arms::st().TRUE.set(i, true); }
        }
    }
    pub fn own(made: i32) -> bool { Arms::st().TRUE[made] }
    /// Very rare plate of a metal without a set of its own: the sun shield and the beaked helmet.
    pub fn proud(w: &Ref<Wear>) -> bool { !Arms::st().TRUE[w.made.get()] && w.guard().mat == 11 && w.rarity.get().ordinal() >= 3 }
    pub fn shield(w: &Ref<Wear>) -> Ref<gear::Look> {
        let p: Ref<relief::Piece> = Relief::get(&cat!(Arms::st().SETS[Arms::st().SUIT[w.made.get()]].clone(), "_shield_0"));
        let l: Ref<gear::Look> = Arms::look_3(&p, &Ref::NULL, &Default::default());
        if !Arms::st().TRUE[w.made.get()] {
            l.a.set(Arms::tint(w.guard().color, p.head.get() as f64));
            l.b.set(Arms::tint(Gear::st().TRIM[w.rarity.get().ordinal()], p.haft.get() as f64));
        }
        l
    }
    /// A loose part of a weapon, such as the ball of a flail.
    pub fn part(t: &Ref<items::Tool>, what: &Str, w: &Fun<dyn Fn(&Arr<f64>)>) -> Ref<gear::Look> {
        let p: Ref<relief::Piece> = Relief::get(&cat!(Arms::set(t.head.get()), "_", what, "_0"));
        if p.is_null() { return Ref::NULL; }
        let l: Ref<gear::Look> = Arms::look_3(&p, &Ref::NULL, w);
        Arms::colour(&l, &p, t);
        l
    }
    /// Materials with weapons painted only for them: dark magic, ice and fire.
    pub fn special(head: i32) -> bool { Arms::st().SET[head] >= 5 && Arms::st().OWN[head] }
    /// The colour for the metal of a model that was made of plain steel.
    pub fn metal(head: i32) -> i32 {
        if Items::st().HEADS[head].clone().name.equals(&s!("Iron")) { 0xffffff } else { Arms::tint(Items::st().HEADS[head].clone().color, 0.50) }
    }
    pub fn set(head: i32) -> Str { Arms::st().SETS[Arms::st().SET[head]].clone() }
    /// The colour a draw has to pass so that a part whose mean brightness is m comes out as c.
    pub fn tint(c: i32, m: f64) -> i32 {
        let mut k: f64 = 0.5 / max(0.12, m);
        let mut r: f64 = (c >> 16 & 255) as f64 * k;
        let mut g: f64 = (c >> 8 & 255) as f64 * k;
        let mut b: f64 = (c & 255) as f64 * k;
        let top: f64 = max(r, max(g, b));
        if top > 250. {
            k = 250. / top;
            r *= k;
            g *= k;
            b *= k;
        }
        (r as i32) << 16 | (g as i32) << 8 | b as i32
    }
    /// The piece for a kind of weapon in a set, the first of the variants if there is no such one; null if nobody has painted it.
    pub fn piece(set: &Str, t: items::Type, variant: i32) -> Ref<relief::Piece> {
        let n: Str = cat!(set, "_", t.name().to_lower_case(), "_");
        let mut p: Ref<relief::Piece> = Relief::get(&cat!(n, variant));
        if !p.is_null() { return p; }
        let l: List<Ref<relief::Piece>> = List::new();
        for i in 0..8 {
            if !({ p = Relief::get(&cat!(n, i)); p.clone() }).is_null() { l.add(p.clone()); }
        }
        if l.is_empty() { Ref::NULL } else { l.get(variant % l.size()) }
    }
    /// Two weapons of the same make always look the same.
    pub fn variant(t: &Ref<items::Tool>) -> i32 { floor_mod(t.handle.get() * 7 + t.gem.get() * 3 + t.rarity.get().ordinal(), 12) }
    pub fn look(t: &Ref<items::Tool>, w: &Fun<dyn Fn(&Arr<f64>)>) -> Ref<gear::Look> {
        let mut w = w.clone();
        if t.type_.get() == items::Type::FLAIL { return Arms::flail(t, &w); }
        let p: Ref<relief::Piece> = Arms::piece(&Arms::set(t.head.get()), t.type_.get(), Arms::variant(t));
        if p.is_null() { return Ref::NULL; }
        let mut s: Ref<Shape> = Ref::NULL;
        if t.gem.get() > 0 {
            s = Shape::new();
            let r: f64 = match t.type_.get() {
                items::Type::SWORD | items::Type::SPEAR => { 0.019 }
                items::Type::RAPIER | items::Type::DAGGERS => { 0.013 }
                items::Type::GREATSWORD => { 0.026 }
                items::Type::HAMMER | items::Type::GREATAXE => { 0.034 }
                _ => { 0.021 }
            };
            for e in (-1..=1).step_by(2) {
                Gear::gem(&s, &Items::st().GEMS[t.gem.get()].clone(), e as f64 * (p.gem_x.get() as f64 + 0.001), 0., p.gem_z.get() as f64, r);
            }
            if !w.is_null() {
                s.warp(&{
                    let w = w.clone();
                    fun!(move |a0: &Arr<f64>| { (w)(a0); })
                });
            }
        }
        // the picture of a pistol was laid down with the lock in the hand, but it is held by its wooden grip
        if t.type_.get() == items::Type::PISTOL {
            let h: Fun<dyn Fn(&Arr<f64>)> = w.clone();
            w = {
                let h = h.clone();
                fun!(move |q: &Arr<f64>| {
                    if !h.is_null() { (h)(q); }
                    q.add(1, 0.055);
                    q.add(2, 0.075);
                })
            };
        }
        let l: Ref<gear::Look> = Arms::look_3(&p, &s, &w);
        Arms::colour(&l, &p, t);
        if t.type_.get().gun() { Arms::barrel(&l, &p, &w); }
        l
    }
    /// Shots leave a gun at the end of its barrel.
    pub fn barrel(l: &Ref<gear::Look>, p: &Ref<relief::Piece>, w: &Fun<dyn Fn(&Arr<f64>)>) {
        let top: f64 = l.cz.get() as f64 + l.dz.get() / 2.;
        let mut lo: f64 = 9.;
        let mut hi: f64 = -9.;
        let q: Arr<f64> = Arr::<f64>::new(6);
        {
            let mut i: i32 = 0;
            while i < p.corners.get() {
                'c1: {
                    for k in 0..3 { q.set(k, p.v.peek()[i * 8 + k] as f64); }
                    if !w.is_null() { (w)(&q); }
                    if q[2] < top - 0.02 { break 'c1; }
                    lo = min(lo, q[1]);
                    hi = max(hi, q[1]);
                }
                i += 1;
            }
        }
        l.muzzle_y.set(((lo + hi) as f32 / 2.) as f64);
        l.muzzle_z.set(top as f32 as f64);
    }
    pub fn colour(l: &Ref<gear::Look>, p: &Ref<relief::Piece>, t: &Ref<items::Tool>) {
        if !Arms::st().OWN[t.head.get()] { l.a.set(Arms::tint(Items::st().HEADS[t.head.get()].clone().color, p.head.get() as f64)); }
        if t.handle.get() > 0 { l.b.set(Arms::tint(Items::st().HANDLES[t.handle.get()].clone().color, p.haft.get() as f64)); }
    }
    /// In the hand only the grip, see Flail; for pictures and on the ground with chain and ball.
    pub fn flail(t: &Ref<items::Tool>, w: &Fun<dyn Fn(&Arr<f64>)>) -> Ref<gear::Look> {
        let g: Ref<relief::Piece> = Relief::get(&cat!(Arms::set(t.head.get()), "_flailgrip_0"));
        let b: Ref<relief::Piece> = Relief::get(&cat!(Arms::set(t.head.get()), "_flailball_0"));
        if g.is_null() || b.is_null() { return Ref::NULL; }
        if w.is_null() {
            let l: Ref<gear::Look> = Arms::look_3(&g, &Ref::NULL, &Default::default());
            Arms::colour(&l, &g, t);
            l.ring_z.set(g.max[2] as f64);
            return l;
        }
        let e: f64 = 0.02;
        let top: f64 = g.max[2] as f64;
        let s: Ref<Shape> = Shape::new();
        let way: Arr<Arr<f64>> = arr![arr![0., 0., top], arr![0., -0.07, top + 0.07], arr![0., -0.16, top + 0.08], arr![0., -0.24, top + 0.02], arr![0., -0.29,
            top - 0.06]];
        for i in 0..9 {
            let u: f64 = (i as f64 + 0.5) / 9. * 4.;
            let k: i32 = min(3, u as i32);
            let f: f64 = u - k as f64;
            let y: f64 = way[k][1] + (way[k + 1][1] - way[k][1]) * f;
            let z: f64 = way[k][2] + (way[k + 1][2] - way[k][2]) * f;
            let mut dy: f64 = way[k + 1][1] - way[k][1];
            let mut dz: f64 = way[k + 1][2] - way[k][2];
            let n: f64 = hypot(dy, dz);
            dy /= n;
            dz /= n;
            let r: Arr<f64> = Arr::<f64>::new(9 * 4);
            for j in 0..9 {
                let a: f64 = j as f64 * PI / 4.;
                let c: f64 = a.cos() * 0.017;
                let d: f64 = a.sin() * 0.030;
                r.set(j * 4, if i % 2 == 0 { c } else { 0. });
                r.set(j * 4 + 1, y + dy * d + (if i % 2 == 0 { 0. } else { -dz * c }));
                r.set(j * 4 + 2, z + dz * d + (if i % 2 == 0 { 0. } else { dy * c }));
                r.set(j * 4 + 3, 0.008);
            }
            s.paint(Sculpt::METAL, 0x8c8f98).bar(5, &r);
        }
        let ey: f64 = way[4][1];
        let ez: f64 = way[4][2] - Flail::BALL * 1.15;
        let hang: Fun<dyn Fn(&Arr<f64>)> = fun!(move |p: &Arr<f64>| {
            p.mul(0, 1.15);
            p.set(1, p[1] * 1.15 + ey);
            p.set(2, p[2] * 1.15 + ez);
        });
        let l: Ref<gear::Look> = Arms::look_3(&g, &s, &Default::default());
        let o: Ref<gear::Look> = Arms::look_3(&b, &Ref::NULL, &hang);
        l.mesh.set(Relief::join(&l.mesh.get(), &o.mesh.get()));
        let lo: Arr<f64> = arr![min(l.cx.get() as f64 - l.dx.get() / 2., o.cx.get() as f64 - o.dx.get() / 2.), min(l.cy.get() as f64 - l.dy.get() / 2.,
            o.cy.get() as f64 - o.dy.get() / 2.), min(l.cz.get() as f64 - l.dz.get() / 2., o.cz.get() as f64 - o.dz.get() / 2.)];
        let hi: Arr<f64> = arr![max(l.cx.get() as f64 + l.dx.get() / 2., o.cx.get() as f64 + o.dx.get() / 2.), max(l.cy.get() as f64 + l.dy.get() / 2.,
            o.cy.get() as f64 + o.dy.get() / 2.), max(l.cz.get() as f64 + l.dz.get() / 2., o.cz.get() as f64 + o.dz.get() / 2.)];
        l.cx.set((lo[0] + hi[0]) as f32 / 2.);
        l.cy.set((lo[1] + hi[1]) as f32 / 2.);
        l.cz.set((lo[2] + hi[2]) as f32 / 2.);
        l.dx.set(hi[0] - lo[0]);
        l.dy.set(hi[1] - lo[1]);
        l.dz.set(hi[2] - lo[2]);
        l.size.set(max(l.dx.get(), max(l.dy.get(), l.dz.get())) as f32);
        Arms::colour(&l, &b, t);
        l
    }
    pub fn look_3(p: &Ref<relief::Piece>, s: &Ref<Shape>, w: &Fun<dyn Fn(&Arr<f64>)>) -> Ref<gear::Look> {
        let l: Ref<gear::Look> = gear::Look::new();
        l.mesh.set(Relief::mesh(p, s, w));
        let a: Arr<f64> = arr![9., 9., 9., -9., -9., -9.];
        let q: Arr<f64> = Arr::<f64>::new(6);
        {
            let mut i: i32 = 0;
            while i < p.corners.get() {
                for k in 0..3 { q.set(k, p.v.peek()[i * 8 + k] as f64); }
                if !w.is_null() { (w)(&q); }
                for k in 0..3 {
                    a.set(k, min(a[k], q[k]));
                    a.set(k + 3, max(a[k + 3], q[k]));
                }
                i += 1;
            }
        }
        l.cx.set((a[0] + a[3]) as f32 / 2.);
        l.cy.set((a[1] + a[4]) as f32 / 2.);
        l.cz.set((a[2] + a[5]) as f32 / 2.);
        l.dx.set(a[3] - a[0]);
        l.dy.set(a[4] - a[1]);
        l.dz.set(a[5] - a[2]);
        l.size.set(max(l.dx.get(), max(l.dy.get(), l.dz.get())) as f32);
        l
    }
}

