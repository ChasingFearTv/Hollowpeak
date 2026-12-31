#[allow(unused_imports)]
use crate::prelude::*;

/// Looks into parts of the game that are not open to the outside. A line starts with + when it holds.
pub struct Tested;
/// What all of `Tested` share.
#[derive(Default)]
pub struct TestedStatics {
    /// How badly the skin of a creature is pulled in its present pose: the share of its surface edges that are more than twice as long as at rest, in parts
    /// per thousand, the bone where most of them are, and how far its bones turned since last time (degrees).
    pub LAST: Fin<Map<Ref<Mob>, Arr<Arr<f64>>>>,
    pub kept: Fin<Arr<i32>>,
}
static TESTED_STATICS: rt::shared::Statics<TestedStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Tested {
    #[inline]
    pub fn st() -> &'static TestedStatics { TESTED_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static TestedStatics) {
        Fin::init(&st.LAST, Map::new());
        Fin::init(&st.kept, Arr::<i32>::new(16));
    }
    /// Why a blow of this one may not reach the hero.
    pub fn reach(m: &Ref<Mob>, a: &Ref<Actor>) -> Str {
        cat!(m.kind.get(), " can attack ", m.can_attack_hero(), ", reaches ", a.reachable_from(m.up_to::<Actor>()), ", ", m.name.get(), " dead ", m.dead(),
            " left ", m.left(), " vis ", m.vis(), " mask ", m.mask(), " emerging ", m.emerging(), " listed ", m.g.mobs.contains(m), " at ", m.m.x() - a.m.x(),
            " ", m.m.y() - a.m.y(), " ", m.m.z() - a.m.z(), ", hero hp ", a.hp(), " shelter ", m.g.shelter.get(), " safe ", a.f.peek().safe.get())
    }
    /// The Rust core is there and fits.
    pub fn rust() -> bool { Core::st().THERE.get() }
    /// Where the hands and elbows are meant to be and what the bones make of it, for finding out why arms stand out.
    pub fn chan(a: &Ref<Actor>) -> Str {
        let c: Arr<f64> = a.last_chan.get();
        let t: Ref<motion::Travel> = a.f.peek().travel.clone();
        let r: Ref<Rig> = a.model.peek().rig.get();
        let p: Ref<Pose> = Pose::new(&r);
        Motion::solve(&p, &c, 0., &Arr::NULL, &Arr::NULL);
        p.solve(0., 0., 0., &Q::id(), 1.);
        let b: Text = Text::of(&say!(&s!("r %.2f %.2f %.2f b %.2f %.2f %.2f er %.2f nyaw %.2f cyaw %.2f hyaw %.2f"), c[11], c[12], c[13], c[14], c[15], c[16],
            c[29], c[9], c[6], c[3]));
        for n in arr![s!("armR"), s!("foreR"), s!("handR"), s!("armL"), s!("foreL"), s!("handL")].iter() {
            let i: i32 = r.id(&n);
            let h: Arr<f64> = a.pose.peek().wp[r.id(&s!("hips"))].clone();
            let w: Arr<f64> = a.pose.peek().wp[i].clone();
            let x: f64 = w[0] - h[0];
            let z: f64 = w[2] - h[2];
            let fx: f64 = a.yaw().sin();
            let fz: f64 = a.yaw().cos();
            b.append(&say!(&s!(" %s fresh %.2f %.2f %.2f drawn %.2f %.2f %.2f;"), n, p.wp[i][0], p.wp[i][1], p.wp[i][2], x * fz - z * fx, w[1] - a.m.y(),
                x * fx + z * fz));
        }
        b.to_str()
    }
    /// Of the right and left arm: how far the upper arm is lifted sideways and how far the elbow is bent, in degrees, and how high the hand is above the hips.
    pub fn arms(a: &Ref<Actor>) -> Arr<f64> {
        let r: Ref<Rig> = a.model.peek().rig.get();
        let o: Arr<f64> = Arr::<f64>::new(6);
        let fx: f64 = a.yaw().sin();
        let fz: f64 = a.yaw().cos();
        let hips: Arr<f64> = a.pose.peek().wp[r.id(&s!("hips"))].clone();
        for k in 0..2 {
            let s: Str = if k == 0 { s!("R") } else { s!("L") };
            let side: f64 = (if k == 0 { -1 } else { 1 }) as f64;
            let u: Arr<f64> = a.pose.peek().wp[r.id(&cat!("arm", s))].clone();
            let e: Arr<f64> = a.pose.peek().wp[r.id(&cat!("fore", s))].clone();
            let h: Arr<f64> = a.pose.peek().wp[r.id(&cat!("hand", s))].clone();
            let x: f64 = e[0] - u[0];
            let y: f64 = e[1] - u[1];
            let z: f64 = e[2] - u[2];
            let X: f64 = h[0] - e[0];
            let Y: f64 = h[1] - e[1];
            let Z: f64 = h[2] - e[2];
            o.set(k, (((x * fz - z * fx) * side).atan2(-y) * 57.29577951308232));
            o.set(k + 2, (min(1., (x * X + y * Y + z * Z) / ((x * x + y * y + z * z) * (X * X + Y * Y + Z * Z)).sqrt()).acos() * 57.29577951308232));
            o.set(k + 4, h[1] - hips[1]);
        }
        o
    }
    pub fn material(file: &Str) -> i32 { Library::of(file) }
    /// Faces of a solid block of glass this wide, of two single blocks of different glass side by side, and of three by three panes.
    pub fn glass_faces(g: &Ref<Game>, n: i32) -> Arr<i32> {
        let out: Arr<i32> = Arr::<i32>::new(3);
        for t in 0..3 {
            let ck: Arr<Ref<Chunk>> = Arr::<Ref<Chunk>>::new(9);
            for k in 0..9 { ck.set(k, Chunk::new(k % 3 - 1, k / 3 - 1)); }
            let T: Arr<i16> = ck[4].t();
            let a: i32 = Blocks::form(Library::of(&s!("clear_glass")), 0);
            let b: i32 = Blocks::form(Library::of(&s!("rose_glass")), 0);
            let q: i32 = Blocks::form(Library::of(&s!("clear_glass")), Blocks::S_PANEL_X);
            if t == 0 {
                for x in 0..n {
                    for y in 0..n {
                        for z in 0..n { T.set(Chunk::idx(8 + x, 100 + y, 8 + z), a as i16); }
                    }
                }
            } else if t == 1 {
                T.set(Chunk::idx(8, 100, 8), a as i16);
                T.set(Chunk::idx(9, 100, 8), b as i16);
            } else {
                for x in 0..3 {
                    for y in 0..3 { T.set(Chunk::idx(8 + x, 100 + y, 8), q as i16); }
                }
            }
            out.set(t, Mesher::new(&Gen::new(&g.world.peek().shared)).mesh(&ck).glass.get());
        }
        out
    }
    pub fn textures(g: &Ref<Game>) { Textures::resize(&g.R); }
    pub fn pixels() -> i32 { Textures::st().size.get() }
    pub fn deep(p: &Ref<Place>, part: i32, g: &Ref<Game>) {
        print!("{}", say!(&s!("        den models %d of %d, %d people near%n"), Den::count(), Den::values().len(),
            (g.mobs.clone().filter(|m: &Ref<Mob>| m.lizard() >= 0).size() as i64)));
    }
    pub fn pull(m: &Ref<Mob>, where_: &Arr<Str>) -> Arr<f64> {
        let z: Ref<bodies::Mesh> = m.model.peek().near.get();
        let sc: f64 = m.model.peek().scale.get() * m.scale();
        let t: Arr<f32> = m.pose.peek().matrices(m.m.x(), m.m.y(), m.m.z(), sc);
        let n: i32 = z.v.peek().len() / 9;
        let p: Arr<f32> = Arr::<f32>::new(n * 3);
        for i in 0..n {
            let a: f32 = f32::from_bits(z.v.peek()[i * 9] as u32);
            let b: f32 = f32::from_bits(z.v.peek()[i * 9 + 1] as u32);
            let c: f32 = f32::from_bits(z.v.peek()[i * 9 + 2] as u32);
            let id: i32 = z.v.peek()[i * 9 + 5];
            let w: i32 = z.v.peek()[i * 9 + 6];
            for k in 0..4 {
                let q: f32 = (w >> k * 8 & 255) as f32 / 255.;
                if q == 0. { continue; }
                let o: i32 = (id >> k * 8 & 255) * 12;
                for e in 0..3 {
                    p.add(i * 3 + e, q * (t[o + e * 4] * a + t[o + e * 4 + 1] * b + t[o + e * 4 + 2] * c + t[o + e * 4 + 3]));
                }
            }
        }
        let high: f32 = m.model.peek().bounds()[4] - m.model.peek().bounds()[1];
        let mut bad: i32 = 0;
        let mut all: i32 = 0;
        let by: Map<Str, i32> = Map::new();
        {
            let mut i: i32 = 0;
            while i + 2 < z.i.peek().len() {
                for e in 0..3 {
                    let a: i32 = z.i.peek()[i + e];
                    let b: i32 = z.i.peek()[i + (e + 1) % 3];
                    let mut r: f64 = 0.;
                    let mut l: f64 = 0.;
                    for k in 0..3 {
                        let u: f64 = (f32::from_bits(z.v.peek()[a * 9 + k] as u32) - f32::from_bits(z.v.peek()[b * 9 + k] as u32)) as f64;
                        let v: f64 = (p[a * 3 + k] - p[b * 3 + k]) as f64;
                        r += u * u;
                        l += v * v;
                    }
                    r = r.sqrt();
                    l = l.sqrt() / sc;
                    all += 1;
                    if l > 2. * r && l - r > 0.02 * high as f64 {
                        bad += 1;
                        let nm: Str = m.model.peek().rig.peek().bones.at(z.v.peek()[a * 9 + 5] & 255).name.clone();
                        by.merge(nm.clone(), 1, |&a0: &i32, &a1: &i32| (a0 + a1));
                    }
                }
                i += 3;
            }
        }
        rt::list::present(by.entries().to_list().most_by(|a0, a1| (rt::map::by_value)(a0, a1)), |e: &Entry<Str, i32>| { where_.set(0, e.get_key()); });
        let mut turn: f64 = 0.;
        let now: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(m.pose.peek().wq.len());
        let was: Arr<Arr<f64>> = Tested::st().LAST.get(m);
        for i in 0_i32..now.len() {
            let up: i32 = m.model.peek().rig.peek().bones.at(i).parent.get();
            now.set(i, if up < 0 { arr![0., 0., 0., 1.] } else { Q::mul(&Q::inv(&m.pose.peek().wq[up]), &m.pose.peek().wq[i]) });
            if !was.is_null() {
                let mut d: f64 = 0.;
                for k in 0..4 { d += now[i][k] * was[i][k]; }
                let g: f64 = ((2. * min(1., d.abs()).acos()) * 57.29577951308232);
                if g > turn {
                    turn = g;
                    if g > 25. { where_.set(1, m.model.peek().rig.peek().bones.at(i).name.clone()); }
                }
            }
        }
        Tested::st().LAST.put_quiet(m.clone(), now.clone());
        arr![bad as f64 * 1000. / all as f64, turn, m.model.peek().rig.peek().size() as f64]
    }
    pub fn said(g: &Ref<Game>) -> Str { if g.menu.epitaph.peek().is_null() { s!("") } else { g.menu.epitaph.get().title.clone() } }
    pub fn jokes() -> bool {
        let mut all: bool = true;
        for k in actor::Kind::values().iter() {
            if !Epitaph::knows(k) {
                println!("{}", &cat!("no jokes about ", k));
                all = false;
            }
        }
        all
    }
    pub fn wears(g: &Ref<Game>, w: &Arr<Ref<Wear>>) { g.menu.maker.clothes.set(w.clone()); }
    pub fn full(g: &Ref<Game>) { g.menu.near(false); }
    pub fn plain(p: &Ref<Person>) { p.head_from(0); }
    pub fn spin(g: &Ref<Game>, a: f64) { g.menu.doll_yaw.set(a as f32); }
    /// Where the hero stands in the menu: x, y, width, height.
    pub fn doll(g: &Ref<Game>) -> Arr<f32> { g.menu.doll_at.copy() }
    pub fn leave(g: &Ref<Game>) { g.menu.maker.keep(false); }
    pub fn struck(m: &Ref<Mob>, by: &Ref<Actor>) { m.set_last(by); }
    pub fn woke(g: &Ref<Game>) { g.marks.woke(); }
    // Starts a blow on four legs (its number) or two (its name) without anybody to hit.
    /// One creature alone moves on.
    pub fn tick(m: &Ref<Mob>, dt: f64) {
        m.update(dt);
        m.animate(dt);
    }
    pub fn show(m: &Ref<Mob>, n: &Str) {
        if !m.q.peek().is_null() && (n.char_at(0) >= 48 && n.char_at(0) <= 57) {
            m.q.peek().kind.set(n.char_at(0) as i32 - 48);
            m.q.peek().attack.set(0.);
            m.spent();
        } else if !m.f.peek().is_null() { m.f.peek().play(n, &Wild::way(n), &Motion::st().ALL, 1.); }
        m.cry.set(0.);
    }
    pub fn cry(m: &Ref<Mob>, t: f64) {
        m.cry.set(t);
        m.yawn.set(0.);
    }
    pub fn jaw(m: &Ref<Mob>) -> f64 { m.jaw.get() }
    pub fn power(m: &Ref<Mob>, o: &Ref<Actor>) -> bool {
        let x: f64 = o.m.x() - m.m.x();
        let z: f64 = o.m.z() - m.m.z();
        let d: f64 = hypot(x, z);
        m.set_power(m.set_feat(0.));
        let mut q: Ref<Fiend> = Default::default();
        if m.bind_to(&mut q) {
            q.aloft.set(false);
            q.sky_cool.set(9.);
        }
        let gap: f64 = d - m.m.w() - o.m.w();
        if !m.q.peek().is_null() { Wild::power(m, o, gap, x / d, z / d) } else { Wild::feat(m, o, gap, x / d, z / d) }
    }
    pub fn chest(g: &Ref<Game>, x: i32, y: i32, z: i32) -> Ref<Bag> { g.chest(x, y, z) }
    pub fn shown(g: &Ref<Game>) -> f32 { g.ease.shown.get() }
    /// Rises against somebody, weapon in hand.
    pub fn rise(m: &Ref<Mob>, by: &Ref<Actor>) {
        m.rise_actor(by);
        m.set_stun(0.);
    }
    pub fn deed(m: &Ref<Mob>) -> Str {
        if !m.f.peek().attack.peek().is_null() { s!("blow") } else if m.f.peek().playing(&s!("whip")) { s!("whip") } else if m.f.peek().playing(&s!("lunge")) { s!("bite") } else { s!("") }
    }
    pub fn time(m: &Ref<Mob>) -> f64 { m.f.peek().play_time() }
    pub fn home(id: i32) -> bool { Home::is(id) }
    pub fn price(t: &Ref<items::Tool>, to: i32) -> Arr<Arr<i32>> { Tree::price(t, to) }
    pub fn price_2(w: &Ref<Wear>, to: i32) -> Arr<Arr<i32>> { Tree::price_2(w, to) }
    /// No card can be bought and sold again with a gain, whoever trades.
    pub fn fair(g: &Ref<Game>, m: &Ref<Mob>) -> bool {
        for c in Perk::st().ALL.iter() {
            if g.menu.deck.gives(m, c) >= g.menu.deck.asks(m, c) { return false; }
        }
        true
    }
    pub fn state(g: &Ref<Game>, m: &Ref<Mob>) -> Arr<i32> { g.shops.get(&m.npc_key()) }
    pub fn restore(s: &Ref<Shop>, r: &Arr<i32>) { s.restore(r); }
    pub fn say(l: &List<Str>, s: &Str, good: bool) { l.add(cat!(if good { s!("+ ") } else { s!("- ") }, s)); }
    pub fn tree() -> List<Str> {
        let l: List<Str> = List::new();
        let mut stuck: Str = s!("");
        let mut worse: Str = s!("");
        let mut odd: Str = s!("");
        let mut steps: i32 = 0;
        let mut longest: i32 = 0;
        for i in 0..Items::st().HEADS.len() {
            if Tree::last(i) { continue; }
            let w: List<i32> = Tree::way(false, i);
            if w.is_null() { stuck = cat!(stuck, cat!(" ", Items::st().HEADS[i].clone().name)); } else { longest = max(longest, w.size()); }
            for n in Tree::next_head(i).iter() {
                steps += 1;
                let a: Ref<materials::Head> = Items::st().HEADS[i].clone();
                let b: Ref<materials::Head> = Items::st().HEADS[n].clone();
                if b.damage < a.damage && b.uses < a.uses || b.damage * (b.uses as f64).sqrt() <= a.damage * (a.uses as f64).sqrt() { worse = cat!(worse,
                    cat!(" ", a.name, ">", b.name)); }
            }
        }
        for i in 0..Materials::st().GUARDS.len() {
            if Tree::last_guard(i) { continue; }
            if Tree::way(true, i).is_null() { stuck = cat!(stuck, cat!(" ", Materials::st().GUARDS[i].clone().name)); }
            for n in Tree::next_guard(i).iter() {
                steps += 1;
                if Materials::st().GUARDS[n].armor <= Materials::st().GUARDS[i].armor {
                    worse = cat!(worse, cat!(" ", Materials::st().GUARDS[i].clone().name, ">", Materials::st().GUARDS[n].clone().name));
                }
            }
        }
        for t in items::Type::values().iter() {
            for i in 0..Items::st().HEADS.len() {
                for n in Tree::next_head(i).iter() {
                    for c in Tree::price(&items::Tool::new(t, i, 0, 0), n).iter() {
                        let id: i32 = Items::show(c[0]);
                        if id <= 0 || id >= Items::COUNT || Items::st().DEF[id].is_null() || Items::st().DEF[id].name.is_empty() || c[1] < 1 { odd = cat!(odd,
                            cat!(" ", t, i, ">", n, ":", c[0])); }
                    }
                }
            }
        }
        for s in wear::Slot::values().iter() {
            for i in 0..Materials::st().GUARDS.len() {
                for n in Tree::next_guard(i).iter() {
                    for c in Tree::price_2(&Wear::new(s, i, Rarity::COMMON, wear::Boon::NONE), n).iter() {
                        let id: i32 = Items::show(c[0]);
                        if id <= 0 || id >= Items::COUNT || Items::st().DEF[id].is_null() || c[1] < 1 { odd = cat!(odd, cat!(" ", s, i, ">", n, ":", c[0])); }
                    }
                }
            }
        }
        Tested::say(&l, &cat!("every material leads to a last tier (", steps, " steps, at most ", longest, " in a row)", stuck), stuck.is_empty());
        Tested::say(&l, &cat!("every step makes things better", worse), worse.is_empty());
        Tested::say(&l, &cat!("every price can be paid", odd), odd.is_empty());
        let mut none: Str = s!("");
        for t in items::Type::values().iter() {
            for h in arr![0, 1, 3, 4, 5, 17, 18, 19].iter() {
                if Arms::look(&items::Tool::new(t, h, 0, 0), &Default::default()).is_null() { none = cat!(none, cat!(" ", t, h)); }
            }
        }
        for i in 0..Materials::st().GUARDS.len() {
            if Materials::st().GUARDS[i].mat != Sculpt::CLOTH && Arms::shield(&Wear::new(wear::Slot::SHIELD, i, Rarity::COMMON,
                wear::Boon::NONE)).is_null() { none = cat!(none, cat!(" shield", i)); }
        }
        Tested::say(&l, &cat!("every weapon, tool and shield has its model", none), none.is_empty());
        l
    }
    pub fn placing(g: &Ref<Game>) -> bool { g.decor.on.get() }
    pub fn decor(g: &Ref<Game>) -> i32 { g.decor.all.size() }
    pub fn things(g: &Ref<Game>) -> Str {
        let s: Text = Text::new();
        for t in g.decor.all.look() {
            s.append(&t.s.peek().name()).append(&(' ' as u16)).append(&t.x.get()).append(&(' ' as u16)).append(&t.y.get()).append(&(' ' as u16)).append(&t.z.get()).append(&(' ' as u16)).append(&t.yaw.get()).append(&(' ' as u16)).append(&t.pose.get()).append(&(' ' as u16)).append(&t.size.get()).append(&('\n' as u16));
        }
        s.to_str()
    }
    pub fn askable(m: &Ref<Mob>) -> bool { Tame::askable(m) }
    pub fn refuse(m: &Ref<Mob>) -> Str { Tame::refuse(m) }
    pub fn again(g: &Ref<Game>, d: &Path) {
        g.decor.save(d);
        g.decor.load(d);
    }
    pub fn shape(v: i32) -> Str { Shapes::name(v >> 8 & 127) }
    /// Every shape is closed (no holes, no face inside out), has boxes inside the cell, and comes back after four quarter turns.
    pub fn shapes() -> List<Str> {
        let o: List<Str> = List::new();
        let mut bad: i32 = 0;
        let mut open: i32 = 0;
        let mut off: i32 = 0;
        let mut boxes: i32 = 0;
        let mut named: i32 = 0;
        let worst: f64 = 0.;
        for s in Blocks::S_SLOPE_TOP..Blocks::S_END {
            let f: Arr<Ref<shapes::Face>> = Shapes::st().FACES[s].clone();
            if f.is_null() || Shapes::st().BOX[s].is_null() || Shapes::st().BOX[s].len() == 0 {
                bad += 1;
                continue;
            }
            let mut vol: f64 = 0.;
            let mut ax: f64 = 0.;
            let mut ay: f64 = 0.;
            let mut az: f64 = 0.;
            for a in f.slice() {
                {
                    let mut k: i32 = 1;
                    while k + 1 < a.p.len() {
                        let p: Arr<f64> = a.p[0].clone();
                        let q: Arr<f64> = a.p[k].clone();
                        let r: Arr<f64> = a.p[k + 1].clone();
                        let ux: f64 = q[0] - p[0];
                        let uy: f64 = q[1] - p[1];
                        let uz: f64 = q[2] - p[2];
                        let wx: f64 = r[0] - p[0];
                        let wy: f64 = r[1] - p[1];
                        let wz: f64 = r[2] - p[2];
                        let cx: f64 = uy * wz - uz * wy;
                        let cy: f64 = uz * wx - ux * wz;
                        let cz: f64 = ux * wy - uy * wx;
                        ax += cx;
                        ay += cy;
                        az += cz;
                        vol += (p[0] * cx + p[1] * cy + p[2] * cz) / 6.;
                        k += 1;
                    }
                }
            }
            if ax.abs() + ay.abs() + az.abs() > 1e-6 {
                open += 1;
                println!("{}", &cat!("        open: ", s, " ", Shapes::name(s)));
            }
            let mut in_: f64 = 0.;
            let N: i32 = 40;
            for i in 0..N * N * N {
                let x: f64 = ((i % N) as f64 + 0.5) / N as f64;
                let y: f64 = ((i / N % N) as f64 + 0.5) / N as f64;
                let z: f64 = ((i / N / N) as f64 + 0.5) / N as f64;
                for b in Shapes::st().BOX[s].slice() {
                    if x > b[0] as f64 && x < b[3] as f64 && y > b[1] as f64 && y < b[4] as f64 && z > b[2] as f64 && z < b[5] as f64 {
                        in_ += 1.;
                        break;
                    }
                }
            }
            in_ /= (N * N * N) as f64;
            if vol <= 0. {
                bad += 1;
                println!("{}", &cat!("        inside out: ", s));
            }
            if (in_ - vol).abs() > 0.16 && (s < Blocks::S_LATTICE || s >= Blocks::S_LOW) {
                boxes += 1;
                print!("{}", say!(&s!("        %s: %.2f of the cell is solid, but boxes fill %.2f%n"), Shapes::name(s), vol, in_));
            }
            let mut t: i32 = s;
            for k in 0..4 { t = Shapes::turned(t); }
            if t != s { off += 1; }
            if Shapes::name(s).is_null() {
                named += 1;
                println!("{}", &cat!("        no choice leads to ", s));
            }
        }
        o.add(cat!(if bad == 0 { s!("+ ") } else { s!("- ") }, "every shape has faces and boxes"));
        o.add(cat!(if open == 0 { s!("+ ") } else { s!("- ") }, "every shape is closed"));
        o.add(cat!(if boxes == 0 { s!("+ ") } else { s!("- ") }, "boxes and looks agree"));
        o.add(cat!(if off == 0 { s!("+ ") } else { s!("- ") }, "four quarter turns lead back"));
        o.add(cat!(if named == 0 { s!("+ ") } else { s!("- ") }, "every shape can be chosen"));
        o
    }
    // The names of all sounds that appear in the code.
    // Lets the next piece of music begin at once.
    // How much of the portrait beside a menu is painted, from 0 to 1.
    /// Writes the distance to the hero's skull and ears, 2.5 mm apart, for tools/hair.py. Run: ./run-test.sh hp.Tested
    pub fn main(a: &Arr<Str>) {
        let k: Ref<Sculpt> = Sculpt::new(&Cast::st().HERO.rig());
        Dress::skull(&k, 1.10, -0.162);
        let g: Ref<sculpt::Group> = k.current();
        {
            let end = attempt(|| -> Flow<()> {
                let o: Output = Output::create(&Path::of(&s!("sources/models/skull.bin")));
                let end = attempt(|| -> Flow<()> {
                    for i in 0..105 {
                        for j in 0..137 {
                            for l in 0..121 {
                                o.write_float(Sculpt::field(&g, -0.13 + i as f64 * 0.0025, 1.42 + j as f64 * 0.0025, -0.15 + l as f64 * 0.0025) as f32);
                            }
                        }
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                o.close();
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        println!("{}", &s!("skull written"));
    }
    /// The chimney nearest to the hero in this village, or null.
    pub fn chimney(g: &Ref<Game>) -> Arr<f64> {
        let mut b: Arr<f64> = Arr::NULL;
        let mut w: f64 = 1e9;
        if !g.town.peek().is_null() {
            for c in g.town.peek().smoke.look() {
                let d: f64 = hypot(c[0] - g.player.peek().a.m.x(), c[2] - g.player.peek().a.m.z());
                if d < w {
                    w = d;
                    b = c.clone();
                }
            }
        }
        b
    }
    pub fn figure(g: &Ref<Game>) -> f64 { Tested::painted(g.R.ui.portrait.get()) }
    pub fn painted(t: i32) -> f64 {
        let w: i32 = Gl::gl_get_texture_level_parameteri(t, 0, glc::GL_TEXTURE_WIDTH);
        let h: i32 = Gl::gl_get_texture_level_parameteri(t, 0, glc::GL_TEXTURE_HEIGHT);
        if t == 0 { return 0.; }
        let b: Buf = Buf::new_big(w * h * 4);
        Gl::gl_get_texture_image(t, 0, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &b);
        let mut n: i32 = 0;
        for i in 0..w * h {
            if b.get_at(i * 4 + 3) as i32 != 0 { n += 1; }
        }
        n as f64 / (w * h) as f64
    }
    /// Frames of nothing but waiting, as Main paces them: how many a second, and the longest in ms.
    pub fn paced(most: i32, n: i32) -> Arr<f64> {
        let t: i64 = nano_time();
        let mut last: i64 = t;
        let mut worst: i64 = 0;
        for i in 0..n {
            Main::pace(last, most);
            let now: i64 = nano_time();
            worst = max(worst, now - last);
            last = now;
        }
        arr![n as f64 * 1e9 / (last - t) as f64, worst as f64 / 1e6]
    }
    pub fn folk(m: &Ref<Mob>, j: Job, seed: i32) { m.folk(j, seed); }
    pub fn why(m: &Ref<Mob>) -> Str {
        let s: Text = Text::of(&cat!(m.model.peek().set.get(), " scale ", m.scale(), " face ", m.face_y(), " wear ", cat!(&m.wear.get())));
        let mut bad: i32 = 0;
        for q in m.pose.peek().wp.slice() {
            for v in q.iter() {
                if !v.is_finite() { bad += 1; }
            }
        }
        cat!(s, " broken joints ", bad)
    }
    /// Lets the graphics card itself copy the portrait, so that nothing waits for it.
    pub fn keep(g: &Ref<Game>, i: i32) {
        let t: i32 = g.R.ui.portrait.get();
        let w: i32 = Gl::gl_get_texture_level_parameteri(t, 0, glc::GL_TEXTURE_WIDTH);
        let h: i32 = Gl::gl_get_texture_level_parameteri(t, 0, glc::GL_TEXTURE_HEIGHT);
        if Tested::st().kept[i] == 0 {
            Tested::st().kept.set(i, Gl::gl_create_textures(glc::GL_TEXTURE_2D));
            Gl::gl_texture_storage2_d(Tested::st().kept[i], 1, glc::GL_RGBA8, w, h);
        }
        Gl::gl_copy_image_sub_data(t, glc::GL_TEXTURE_2D, 0, 0, 0, 0, Tested::st().kept[i], glc::GL_TEXTURE_2D, 0, 0, 0, 0, w, h, 1);
    }
    pub fn kept(i: i32) -> f64 { Tested::painted(Tested::st().kept[i]) }
    pub fn toil(t: &Ref<items::Tool>, id: i32) -> f64 { Player::time(t, id) }
    pub fn who(m: &Ref<Mob>) -> Str { cat!(m.name.get(), ", ", m.job()) }
    pub fn encore(g: &Ref<Game>) { Tested::quiet(g, 0.); }
    /// No new piece of music for a while.
    pub fn hush(g: &Ref<Game>) { Tested::quiet(g, 99.); }
    pub fn quiet(g: &Ref<Game>, s: f64) {
        {
            let end = attempt(|| -> Flow<()> {
                g.tunes.quiet.set(s);
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Only(ExKind::Runtime)) => { Ex::caused(ExKind::IllegalState, &e).throw(); }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn field(o: &Any, n: &Str) -> Any {
        let f: () = todo!("port") /* o.getClass().getDeclaredField(n) */;
        todo!("port") /* f.setAccessible(true) */;
        todo!("port") /* f.get(o) */
    }
    /// Listens for so many seconds of game time in a moment: a line per piece, then {share of time with music, longest piece, shortest and longest quiet, the
    /// same piece twice in a row}.
    pub fn listen(g: &Ref<Game>, seconds: f64) -> Arr<f64> {
        {
            let end = attempt(|| -> Flow<Arr<f64>> {
                                let mut on: f64 = 0.;
                let mut run: f64 = 0.;
                let mut still: f64 = 0.;
                let mut longest: f64 = 0.;
                let mut least: f64 = 1e9;
                let mut most: f64 = 0.;
                let mut twice: f64 = 0.;
                let mut n: i32 = 0;
                let mut last: Str = Str::NULL;
                let mut now: Str = Str::NULL;
                {
                    let mut s: f64 = 0.;
                    while s < seconds {
                        g.tunes.update(0.25, 0., false, 0., 0.);
                        g.sound.update(0.25);
                        if (s * 4.) as i32 % 8 == 0 { sleep(1); }
                        let p: Str = g.sound.playing(&s!("music"));
                        if !p.is_null() {
                            if now.is_null() {
                                if n > 0 {
                                    least = min(least, still);
                                    most = max(most, still);
                                    print!("{}", say!(&s!("        ... %.0f s of quiet%n"), still));
                                }
                                n += 1;
                                still = 0.;
                                if p.equals(&last) { twice += 1.; }
                                last = p.clone();
                            }
                            now = p.clone();
                            on += 0.25;
                            run += 0.25;
                        } else {
                            if !now.is_null() {
                                longest = max(longest, run);
                                print!("{}", say!(&s!("        %s, %.0f s%n"), now, run));
                                run = 0.;
                            }
                            now = Str::NULL;
                            still += 0.25;
                        }
                        s += 0.25;
                    }
                }
                return Flow::Return(arr![on / seconds, longest, least, most, twice, n as f64]);
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => unreachable!(),
                Ok(Flow::Return(v)) => { return v; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Only(ExKind::Runtime)) || e.is(Catch::Only(ExKind::Interrupted)) => { Ex::caused(ExKind::IllegalState, &e).throw(); }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn asked(g: &Ref<Game>) -> Set<Str> {
        let o: Set<Str> = Set::sorted();
        let p: Pattern = Pattern::compile(&s!("(?:sound\\.(?:at|ui)|[^a-zA-Z]sound|cry|loop)\\(([^;]{0,220})"));
        let q: Pattern = Pattern::compile(&s!("\"([a-z][a-z_]+)\"( \\+ (?:a\\.|m\\.)?sex\\(\\))?"));
        {
            let end = attempt(|| -> Flow<()> {
                let f: List<Path> = Files::list(&Path::of(&s!("src/hp")));
                let end = attempt(|| -> Flow<()> {
                    for x in f.clone().iter() {
                        let n: Str = x.get_file_name().to_str();
                        if n.equals(&s!("Sounds.java")) { continue; }
                        let m: Matcher = p.matcher(&Files::read_string(&x));
                        while m.find() {
                            let mut s: Str = m.group(1);
                            let mut d: i32 = 0;
                            let mut e: i32 = 0;
                            {
                                while e < s.len() {
                                    let c: u16 = s.char_at(e);
                                    if c as i32 == '(' as u16 as i32 { d += 1; }
                                    if c as i32 == ')' as u16 as i32 && rt::num::dec(&mut d) == 0 { break; }
                                    e += 1;
                                }
                            }
                            s = s.substring_to(0, e);
                            let k: Matcher = q.matcher(&s);
                            let people: bool = m.group(0).starts_with(&s!("cry"));
                            while k.find() {
                                let w: Str = k.group(1);
                                if w.equals(&s!("life")) || w.equals(&s!("water")) || w.equals(&s!("music")) || w.equals(&s!("falls")) && false { continue; }
                                if people || !k.group(2).is_null() {
                                    o.add(cat!(w, "_f"));
                                    o.add(cat!(w, "_m"));
                                } else { o.add(w.clone()); }
                            }
                        }
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Exception) => { Ex::caused(ExKind::Runtime, &e).throw(); }
                Err(e) => e.throw(),
            }
        }
        for k in actor::Kind::values().iter() {
            for i in 0..2 { o.add(Actor::new(g, k, 0., 0., 0.).voice(i == 0)); }
        }
        for id in 1..128 {
            if Items::st().DEF[id].is_null() { continue; }
            o.add(Harvest::dig_sound(id));
            o.add(Harvest::gone(id));
            o.add(Harvest::laid(id));
        }
        for t in s!("title day night town inn cave dungeon battle boss").split(&s!(" ")).iter() { o.add(cat!("tune_", t)); }
        o.add_all(&List::of([s!("howl"), s!("owl"), s!("frog"), s!("raven"), s!("rooster"), s!("elk")]));
        o.remove_if(|n: &Str| !n.contains(&s!("_")) && Files::exists(&Gpu::st().res.peek().resolve(&cat!("sounds/", n, "_f.0.qoa"))));
        o.add_all(&List::of([s!("heart"), s!("lost"), s!("step_sand"), s!("step_snow"), s!("folkhurt_f"), s!("oof_f")]));
        // see Mob.greet: only women greet by the hour
        o.remove_all(&List::of([s!("day_m"), s!("evening_m"), s!("morning_m")]));
        o
    }
    pub fn unasked(asked: &Set<Str>) -> List<Str> {
        let o: Set<Str> = Set::sorted();
        let l: Arr<Str> = Files::names(&Gpu::st().res.peek().resolve(&s!("sounds")));
        for s in l.slice() {
            if s.ends_with(&s!(".qoa")) { o.add(s.substring_to(0, s.index_of('.' as u16 as i32))); }
        }
        o.remove_all(&asked.to_list());
        List::copy_all(&o)
    }
    pub fn voice(g: &Ref<Game>, m: &Ref<Mob>) -> Str { g.voices.of(m) }
    pub fn spoken(g: &Ref<Game>) -> i32 { g.voices.count.get() }
    pub fn words(g: &Ref<Game>) -> Str { g.voices.last.get() }
    pub fn exact() -> Arr<i32> { List::range(1, 256).filter(|&i: &i32| Furniture::st().TRUE[i]).to_arr() }
    /// Whether a piece of furniture has a model of its own.
    pub fn own(id: i32) -> bool { Furniture::st().OWN[id] }
    pub fn tune(s: &Str) -> bool { Music::has(s) }
    pub fn moment(f: &Str) -> Str { Music::moment(f) }
    /// Unpacks a piece of music the way the game does: seconds and loudest point.
    pub fn heard(p: &Path) -> Arr<f64> {
        let q: Ref<Qoa> = Qoa::open(&Files::read_all_bytes(&Music::packed(p)));
        let mut m: i32 = 0;
        for s in q.all().iter() { m = max(m, (s as i32).abs()); }
        arr![q.samples.get() as f64 / q.rate.get() as f64, m as f64 / 32768., q.channels.get() as f64, q.rate.get() as f64]
    }
}

