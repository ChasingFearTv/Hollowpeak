#[allow(unused_imports)]
use crate::prelude::*;

/// Plays worlds of the realms generator with the real keys, in a hidden window: RealmPlay vault (-Dtypes=12,13.., walks a whole deep place of each family,
/// saves and loads in the middle of its puzzle). -Dseed, -Dstyle, -Dhome. Pictures go to shots/realm_*.png.
#[derive(Default)]
#[repr(C)]
pub struct RealmPlay {}
impl rt::Obj for RealmPlay {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 481, name: "RealmPlay", above: &[] };
}
/// What all of `RealmPlay` share.
#[derive(Default)]
pub struct RealmPlayStatics {
    pub g: Var<Ref<Game>>,
    pub w: Var<Ref<Window>>,
    pub bad: Var<i32>,
}
static REALM_PLAY_STATICS: rt::shared::Statics<RealmPlayStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl RealmPlay {
    pub const NAME: Str = s!("realm");
    #[inline]
    pub fn st() -> &'static RealmPlayStatics { REALM_PLAY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static RealmPlayStatics) {}
    pub fn new() -> Ref<RealmPlay> {
        let it = Ref::<RealmPlay>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn ok(s: &Str, v: bool) {
        if !v { RealmPlay::st().bad.add(1); }
        println!("{}", &cat!(if v { s!("  ok    ") } else { s!("  FAIL  ") }, s));
        ();
    }
    pub fn step(n: i32) { crate::test::play::Play::step(n); }
    pub fn shot(s: &Str) {
        let b: bool = RealmPlay::st().g.peek().blind.get();
        RealmPlay::st().g.peek().blind.set(false);
        RealmPlay::st().g.peek().hud(false);
        RealmPlay::step(24);
        RealmPlay::still(&cat!("realm_", s));
        RealmPlay::st().g.peek().hud(true);
        RealmPlay::st().g.peek().blind.set(b);
    }
    /// A picture in full quality: the tests themselves draw a rough one to be quick.
    pub fn still(s: &Str) {
        let k: bool = RealmPlay::st().g.peek().R.sketch.get();
        RealmPlay::st().g.peek().R.sketch.set(false);
        for i in 0..40 {
            RealmPlay::st().g.get().frame(1e-5);
            RealmPlay::st().w.peek().swap();
            RealmPlay::st().w.peek().poll();
        }
        RealmPlay::st().g.peek().R.screenshot(&Path::of_parts([&s!("shots"), &cat!(s, ".png")]));
        RealmPlay::st().g.peek().R.sketch.set(k);
    }
    pub fn main(a: &Arr<Str>) {
        rt::text::set_setting(&s!("hp.script"), &s!("true"));
        let home: Path = Path::of(&rt::text::setting_or(&s!("home"), &cat!("test-home/realm", std::process::id() as i32)));
        Files::create_directories(&Path::of(&s!("shots")));
        RealmPlay::st().w.set(crate::test::play::Play::st().w.put(Window::new(&s!("realm"), rt::text::setting_int(&s!("w"), 960),
            rt::text::setting_int(&s!("h"), 540), false, true, false)));
        RealmPlay::st().w.peek().vsync(false);
        let q: Ref<Quality> = Quality::new();
        q.preset(rt::text::setting_int(&s!("preset"), 2));
        q.rt(1);
        q.dynamic.set(false);
        RealmPlay::st().g.set(crate::test::play::Play::st().g.put(Game::new(&RealmPlay::st().w.get(), &q, &home, false)));
        RealmPlay::open();
        for s in a.iter() {
            match s.as_str() {
                "vault" => {
                    for t in rt::text::setting_or(&s!("types"), &s!("12,13,14,15,16,17")).split(&s!(",")).iter() {
                        {
                            let end = attempt(|| -> Flow<()> {
                                RealmPlay::vault(parse_int(&t));
                                #[allow(unreachable_code)] Flow::On
                            });
                            match end {
                                Ok(Flow::On) => {}
                                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                                Err(e) if e.is(Catch::Runtime) => {
                                    RealmPlay::st().bad.add(1);
                                    println!("{}", e.trace());
                                }
                                Err(e) => e.throw(),
                            }
                        }
                    }
                }
                "journey" => { RealmPlay::journey(); }
                "visit" => { RealmPlay::visit(); }
                "keep" => { RealmPlay::keep(); }
                "ruins" => {
                    for t in rt::text::setting_or(&s!("events"), &s!("0,1,2")).split(&s!(",")).iter() {
                        {
                            let end = attempt(|| -> Flow<()> {
                                RealmPlay::ruin(parse_int(&t));
                                #[allow(unreachable_code)] Flow::On
                            });
                            match end {
                                Ok(Flow::On) => {}
                                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                                Err(e) if e.is(Catch::Runtime) => {
                                    RealmPlay::st().bad.add(1);
                                    println!("{}", e.trace());
                                }
                                Err(e) => e.throw(),
                            }
                        }
                    }
                }
                _ => { Ex::text(ExKind::IllegalArgument, &s).throw(); }
            }
        }
        println!("{}", &cat!(RealmPlay::st().bad.get(), " problems, errors logged ", Log::st().errors.get()));
        RealmPlay::st().g.get().close();
        RealmPlay::st().w.peek().destroy();
        std::process::exit(if RealmPlay::st().bad.get() + Log::st().errors.get() > 0 { 1 } else { 0 });
    }
    pub fn open() {
        RealmPlay::st().g.get().open_5(&RealmPlay::NAME, rt::text::setting_int(&s!("seed"), 1), Lands::of(rt::text::setting_int(&s!("style"), 0)), false,
            false);
        RealmPlay::st().g.peek().blind.set(true);
        let t: i64 = nano_time();
        let mut n: i32 = 0;
        while RealmPlay::st().g.peek().state.get() != Game::PLAY && ((nano_time() - t) as f64) < 60e9 {
            if rt::num::inc(&mut n) == 1200 { RealmPlay::st().g.peek().blind.set(false); }
            RealmPlay::step(1);
        }
        RealmPlay::st().g.peek().blind.set(false);
        RealmPlay::step(20);
        RealmPlay::st().g.peek().R.sketch.set(true);
        RealmPlay::st().g.peek().opt.level_ups.set(false);
        RealmPlay::st().g.peek().opt.difficulty.set(0);
        RealmPlay::st().g.peek().road.quiet.set(true);
        RealmPlay::ok(&say!(&s!("the world is open after %.1f s"), (nano_time() - t) as f64 / 1e9), RealmPlay::st().g.peek().state.get() == Game::PLAY);
    }
    pub fn stand(x: f64, y: f64, z: f64) {
        let a: Ref<Actor> = RealmPlay::st().g.peek().player.peek().a.clone();
        a.m.set_x(x);
        a.m.set_y(y);
        a.m.set_z(z);
        a.m.set_vx(a.m.set_vy(a.m.set_vz(0.)));
        a.m.set_fell(0.);
    }
    /// To a place whose land is not there yet.
    pub fn arrive(x: f64, y: f64, z: f64) {
        RealmPlay::st().g.peek().blind.set(true);
        let t: i64 = nano_time();
        let mut late: i32 = 0;
        while ((nano_time() - t) as f64) < 60e9 {
            RealmPlay::stand(x, y, z);
            RealmPlay::step(1);
            let mut all: bool = true;
            for i in -7..=7 {
                for j in -7..=7 { all &= RealmPlay::st().g.peek().world.peek().ready(x + (i * 16) as f64, z + (j * 16) as f64); }
            }
            if all && (RealmPlay::st().g.peek().world.peek().settled() || rt::num::inc(&mut late) > 150) { break; }
        }
        RealmPlay::st().g.peek().blind.set(false);
        let f: f64 = RealmPlay::st().g.peek().world.peek().floor(x, y + 2., z);
        RealmPlay::stand(x, (if f > 0. { f } else { y }) + 0.05, z);
        RealmPlay::step(10);
    }
    /// Walks with the keys along a way as villagers find it.
    pub fn walk(to: &Arr<i32>) -> bool { RealmPlay::walk_1(&arr![to[0] as f64 + 0.5, to[1] as f64, to[2] as f64 + 0.5]) }
    pub fn walk_1(to: &Arr<f64>) -> bool {
        let a: Ref<Actor> = RealmPlay::st().g.peek().player.peek().a.clone();
        RealmPlay::st().g.peek().blind.set(true);
        a.set_hp(a.max());
        RealmPlay::st().g.peek().menu.close();
        {
            let end = attempt(|| -> Flow<bool> {
                for go in 0_i32..6 {
                    let l: List<Arr<f64>> = crate::test::realm_test::RealmTest::way(RealmPlay::st().g.peek(), a.m.x(), a.m.y(), a.m.z(), to);
                    if l.is_null() { return Flow::Return(false); }
                    let mut i: i32 = 0;
                    let mut stuck: i32 = 0;
                    let mut best: f64 = 1e9;
                    while i < l.size() && stuck < 150 {
                        let q: Arr<f64> = l.get(i);
                        let mut qx: f64 = q[0];
                        let mut qz: f64 = q[2];
                        if qx == qx.floor() {
                            qx += 0.5;
                            qz += 0.5;
                        }
                        let dx: f64 = qx - a.m.x();
                        let dz: f64 = qz - a.m.z();
                        let d: f64 = hypot(dx, dz);
                        if d < 0.3 && (q[1] - a.m.y()).abs() < 1.3 {
                            i += 1;
                            stuck = 0;
                            best = 1e9;
                            continue;
                        }
                        let dx0: i32 = qx.floor() as i32;
                        let dy0: i32 = (q[1] + 0.3).floor() as i32;
                        let dz0: i32 = qz.floor() as i32;
                        let v: i32 = RealmPlay::st().g.peek().world.peek().get(dx0, dy0, dz0);
                        if v & 255 == Blocks::DOOR && v >> 8 & 4 == 0 && d < 1.8 { crate::test::realm_test::RealmTest::door(&RealmPlay::st().g.get(), dx0, dy0,
                            dz0); }
                        RealmPlay::st().g.peek().player.peek().yaw.set(dx.atan2(-dz));
                        RealmPlay::st().g.peek().player.peek().pitch.set(-0.1);
                        RealmPlay::st().w.peek().fake(keyc::GLFW_KEY_W, true);
                        if q[1] - a.m.y() > 0.62 && d < 1.3 { RealmPlay::st().w.peek().fake(keyc::GLFW_KEY_SPACE, true); }
                        RealmPlay::step(1);
                        RealmPlay::st().w.peek().fake(keyc::GLFW_KEY_SPACE, false);
                        if d < best - 0.02 {
                            best = d;
                            stuck = 0;
                        } else { stuck += 1; }
                    }
                    RealmPlay::st().w.peek().fake(keyc::GLFW_KEY_W, false);
                    RealmPlay::step(8);
                    if hypot(a.m.x() - to[0], a.m.z() - to[2]) < 1.2 && (a.m.y() - to[1]).abs() < 1.6 { return Flow::Return(true); }
                }
                print!("{}", say!(&s!("        stuck at %.1f %.1f %.1f on the way to %.1f %.1f %.1f%n"), a.m.x(), a.m.y(), a.m.z(), to[0], to[1], to[2]));
                return Flow::Return(false);
                #[allow(unreachable_code)] Flow::On
            });
            RealmPlay::st().w.peek().fake(keyc::GLFW_KEY_W, false);
            RealmPlay::st().g.peek().blind.set(false);
            match end {
                Ok(Flow::On) => unreachable!(),
                Ok(Flow::Return(v)) => { return v; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) => e.throw(),
            }
        }
    }
    /// The finder: says nothing in a normal game, else goes to the nearest place of each kind and shows it.
    pub fn visit() {
        let kinds: Arr<Str> = rt::text::setting_or(&s!("kinds"), &s!("hamlet,village,town,large_town,ruin,dungeon,bunker")).split(&s!(","));
        let a: Ref<Actor> = RealmPlay::st().g.peek().player.peek().a.clone();
        let x0: f64 = a.m.x();
        let z0: f64 = a.m.z();
        RealmPlay::st().g.peek().time.set(0.42);
        if !rt::text::setting_is(&s!("hp.finder")) {
            RealmPlay::st().w.peek().fake(keyc::GLFW_KEY_F8, true);
            RealmPlay::step(1);
            RealmPlay::st().w.peek().fake(keyc::GLFW_KEY_F8, false);
            RealmPlay::step(60);
            RealmPlay::ok(&s!("the finder is off in a normal game"), hypot(a.m.x() - x0, a.m.z() - z0) < 3.);
            return;
        }
        for k in kinds.iter() {
            let s: Ref<crate::test::realm_test::Found> = crate::test::realm_test::RealmTest::nearest(&RealmPlay::st().g.get(), &k);
            if s.is_null() {
                RealmPlay::ok(&cat!("a ", k), false);
                continue;
            }
            println!("{}", &cat!(k, ": ", s));
            RealmPlay::arrive(s.x, s.y, s.z);
            RealmPlay::step(60);
            RealmPlay::ok(&cat!("arrived safely at ", s.name), !a.dead() && a.hp() > a.max() * 0.9 && hypot(a.m.x() - s.x, a.m.z() - s.z) < 4.
                && !RealmPlay::st().g.peek().world.peek().solid_at(a.m.x(), a.m.y() + 1.2, a.m.z()));
            RealmPlay::st().g.peek().player.peek().first.set(RealmPlay::st().g.peek().opt.first.put(true));
            crate::test::play::Play::look(a.m.x() + 20., a.m.y() + 3., a.m.z() + 12.);
            RealmPlay::shot(&cat!("visit_", k));
        }
    }
    /// What somebody changes in a village stays: after a long way there and back, and after a restart.
    pub fn keep() {
        let s: Ref<crate::test::realm_test::Found> = crate::test::realm_test::RealmTest::nearest(&RealmPlay::st().g.get(), &rt::text::setting_or(&s!("kind"),
            &s!("village")));
        if s.is_null() {
            RealmPlay::ok(&s!("a village"), false);
            return;
        }
        RealmPlay::st().g.peek().time.set(0.42);
        RealmPlay::arrive(s.x, s.y, s.z);
        RealmPlay::step(240);
        let mut a: Ref<Actor> = RealmPlay::st().g.peek().player.peek().a.clone();
        let x: f64 = a.m.x();
        let y: f64 = a.m.y();
        let z: f64 = a.m.z();
        let px: i32 = x.floor() as i32;
        let py: i32 = y.floor() as i32;
        let pz: i32 = z.floor() as i32;
        let mut door: Arr<i32> = Arr::NULL;
        let mut chest: Arr<i32> = Arr::NULL;
        let mut wall: Arr<i32> = Arr::NULL;
        let mut dd: f64 = 1e9;
        let mut dc: f64 = 1e9;
        for i in -70_i32..=70 {
            for k in -70_i32..=70 {
                for j in -14_i32..=20 {
                    let v: i32 = RealmPlay::st().g.peek().world.peek().get(px + i, py + j, pz + k);
                    let d: f64 = hypot(i as f64, k as f64) + j.abs() as f64;
                    if v & 255 == Blocks::DOOR && RealmPlay::st().g.peek().world.peek().get(px + i, py + j - 1, pz + k) & 255 != Blocks::DOOR && d < dd {
                        dd = d;
                        door = arr![px + i, py + j, pz + k];
                    }
                    if v & 255 == Blocks::CHEST && d < dc {
                        dc = d;
                        chest = arr![px + i, py + j, pz + k];
                    }
                }
            }
        }
        RealmPlay::ok(&cat!("a door and a chest at ", s.name, ": ", cat!(&door), " ", cat!(&chest)), !door.is_null() && !chest.is_null());
        if door.is_null() || chest.is_null() { return; }
        wall = arr![px + 2, py + 3, pz + 2];
        let before: Map<i64, Str> = crate::test::realm_test::RealmTest::people(RealmPlay::st().g.peek(), 90.);
        let shut: i32 = RealmPlay::st().g.peek().world.peek().get(door[0], door[1], door[2]);
        crate::test::realm_test::RealmTest::door(&RealmPlay::st().g.get(), door[0], door[1], door[2]);
        RealmPlay::step(4);
        let turned: i32 = RealmPlay::st().g.peek().world.peek().get(door[0], door[1], door[2]);
        RealmPlay::ok(&s!("the door turns"), turned != shut);
        crate::test::realm_test::RealmTest::put(&RealmPlay::st().g.get(), &wall, Blocks::M_DIAMOND);
        let hole: Arr<i32> = arr![door[0], door[1] + 3, door[2]];
        while RealmPlay::st().g.peek().world.peek().get(hole[0], hole[1], hole[2]) == 0 && hole[1] < door[1] + 9 { hole.add(1, 1); }
        let gone: i32 = RealmPlay::st().g.peek().world.peek().get(hole[0], hole[1], hole[2]);
        crate::test::realm_test::RealmTest::put(&RealmPlay::st().g.get(), &hole, 0);
        let mut b: Ref<Bag> = crate::test::realm_test::RealmTest::chest(&RealmPlay::st().g.get(), &chest);
        b.s.fill(Ref::NULL);
        b.s.set(5, items::Stack::new_2(Blocks::M_DIAMOND, 7));
        RealmPlay::st().g.peek().player.peek().bag.s.set(31, items::Stack::new_2(Blocks::M_DIAMOND, 3));
        for go in 0..2 {
            let how: Str = if go == 0 { s!("after a long way there and back") } else { s!("after a restart") };
            if go == 0 {
                RealmPlay::arrive(x + 1600., y, z - 1200.);
                RealmPlay::step(200);
                RealmPlay::ok(&s!("the village was put away meanwhile"), !RealmPlay::st().g.peek().world.peek().ready(x, z));
            } else {
                RealmPlay::stand(x, y, z);
                RealmPlay::st().g.peek().save();
                RealmPlay::st().g.get().close();
                RealmPlay::open();
                a = RealmPlay::st().g.peek().player.peek().a.clone();
                RealmPlay::st().g.peek().time.set(0.42);
            }
            RealmPlay::arrive(x, y, z);
            let now: i32 = RealmPlay::st().g.peek().world.peek().get(door[0], door[1], door[2]);
            RealmPlay::step(240);
            let after: Map<i64, Str> = crate::test::realm_test::RealmTest::people(RealmPlay::st().g.peek(), 90.);
            let mut same: i32 = 0;
            let mut other: i32 = 0;
            for e in after.entries().iter() {
                if before.contains_key(&e.get_key()) {
                    if before.get(&e.get_key()).equals(&e.get_value()) { same += 1; } else {
                        other += 1;
                        println!("{}", &cat!("        ", before.get(&e.get_key()), " is now ", e.get_value()));
                    }
                }
            }
            b = crate::test::realm_test::RealmTest::chest(&RealmPlay::st().g.get(), &chest);
            let mut n: i32 = 0;
            for q in b.s.slice() {
                if !q.is_null() { n += 1; }
            }
            RealmPlay::ok(&cat!(how, ": the door"), now == turned);
            RealmPlay::ok(&cat!(how, ": the block that was placed and the one that was taken (", gone & 255, ")"),
                RealmPlay::st().g.peek().world.peek().get(wall[0], wall[1], wall[2]) == Blocks::M_DIAMOND && RealmPlay::st().g.peek().world.peek().get(hole[0],
                hole[1], hole[2]) == 0);
            RealmPlay::ok(&cat!(how, ": the chest and the bag"), n == 1 && !b.s[5].is_null() && b.s[5].n.get() == 7
                && !RealmPlay::st().g.peek().player.peek().bag.s[31].is_null() && RealmPlay::st().g.peek().player.peek().bag.s[31].n.get() == 3);
            RealmPlay::ok(&cat!(how, ": ", same, " of ", before.size(), " people are who they were, ", other, " are not, ", after.size(), " around"),
                other == 0 && same > before.size() / 2);
        }
        for q in before.values().limit(4).iter() { println!("{}", &cat!("        ", q)); }
    }
    /// Looks at a block and presses the button for use.
    pub fn use_(p: &Arr<i32>) {
        RealmPlay::st().g.peek().player.peek().first.set(RealmPlay::st().g.peek().opt.first.put(true));
        RealmPlay::step(12);
        crate::test::play::Play::look(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
        RealmPlay::step(2);
        crate::test::play::Play::click(1);
        RealmPlay::step(6);
    }
    /// By the landings of the first stairs when the way in one piece is too long for a search.
    pub fn by(d: &Ref<Dungeon>, to: &Arr<i32>, down: bool) -> bool {
        if RealmPlay::walk(to) { return true; }
        let s: List<Arr<i32>> = List::copy_all(&crate::test::realm_test::RealmTest::stairs(d));
        if !down { s.reverse(); }
        for q in s.iter() { RealmPlay::walk(&q); }
        RealmPlay::walk(to)
    }
    /// From the start to the next great town on foot, only by what the signposts say.
    pub fn journey() {
        let a: Ref<Actor> = RealmPlay::st().g.peek().player.peek().a.clone();
        let q: Ref<Gen> = RealmPlay::st().g.peek().world.peek().gen_();
        RealmPlay::st().g.peek().time.set(0.3);
        let x0: f64 = a.m.x();
        let z0: f64 = a.m.z();
        let t0: f64 = crate::test::realm_test::RealmTest::clock(RealmPlay::st().g.peek());
        RealmPlay::st().g.peek().player.peek().first.set(RealmPlay::st().g.peek().opt.first.put(true));
        RealmPlay::arrive(x0, a.m.y(), z0);
        RealmPlay::shot(&s!("journey_start"));
        let mut p: Ref<trail::Post> = Ref::NULL;
        for o in q.posts_near(x0, z0, 200.).iter() {
            if p.is_null() || hypot(o.x as f64 - x0, o.z as f64 - z0) < hypot(p.x as f64 - x0, p.z as f64 - z0) { p = o.clone(); }
        }
        if p.is_null() {
            RealmPlay::ok(&s!("a signpost near the start"), false);
            return;
        }
        print!("{}", say!(&s!("start %.0f %.0f %.0f, the first signpost stands %.0f blocks away%n"), x0, a.m.y(), z0, hypot(p.x as f64 - x0, p.z as f64 - z0)));
        let mut goal: Ref<trail::Arrow> = Ref::NULL;
        for w in p.arrows.look() {
            if w.kind == 3 && (goal.is_null() || w.far < goal.far) { goal = w.clone(); }
        }
        if goal.is_null() {
            RealmPlay::ok(&s!("the first signpost knows a great town"), false);
            println!("{}", &cat!(Any::of(p.arrows.clone())));
            return;
        }
        let mut walked: f64 = 0.;
        let been: Set<Ref<trail::Post>> = Set::new();
        let mut towns: i32 = 0;
        for leg in 0..40 {
            let mut bx: f64 = a.m.x();
            let mut bz: f64 = a.m.z();
            if !RealmPlay::towards(p.x as f64, p.y as f64, p.z as f64, 3.2) {
                RealmPlay::ok(&cat!("the way to the signpost at ", p.x, " ", p.y, " ", p.z), false);
                return;
            }
            walked += hypot(a.m.x() - bx, a.m.z() - bz);
            been.add(p.clone());
            RealmPlay::use_(&arr![p.x, p.y + 1, p.z]);
            let read: bool = crate::test::realm_test::RealmTest::reading(RealmPlay::st().g.peek());
            if leg == 0 { RealmPlay::shot(&s!("journey_sign")); }
            RealmPlay::st().g.peek().menu.close();
            RealmPlay::step(2);
            if !read { RealmPlay::ok(&s!("the signpost can be read"), false); }
            if leg == 0 {
                for k in 0..4 {
                    let an: f64 = k as f64 * 1.57 + 0.5;
                    let sx: f64 = p.x as f64 + 0.5 + an.cos() * 5.;
                    let sz: f64 = p.z as f64 + 0.5 + an.sin() * 5.;
                    let sy: f64 = RealmPlay::st().g.peek().world.peek().floor(sx, (p.y + 4) as f64, sz);
                    if sy < 0. { continue; }
                    let was: Arr<f64> = arr![a.m.x(), a.m.y(), a.m.z()];
                    RealmPlay::stand(sx, sy + 0.05, sz);
                    RealmPlay::step(4);
                    crate::test::play::Play::look(p.x as f64 + 0.5, p.y as f64 + 1.8, p.z as f64 + 0.5);
                    RealmPlay::shot(&cat!("journey_post", k));
                    RealmPlay::stand(was[0], was[1], was[2]);
                    RealmPlay::step(4);
                }
            }
            if leg + 1 >= rt::text::setting_int(&s!("legs"), 99) { return; }
            let mut far: Ref<trail::Arrow> = Ref::NULL;
            let mut next: Ref<trail::Arrow> = Ref::NULL;
            for w in p.arrows.look() {
                if w.x == goal.x && w.z == goal.z && (far.is_null() || w.far < far.far) { far = w.clone(); }
            }
            if far.is_null() {
                RealmPlay::ok(&cat!("the signpost still knows ", goal.name), false);
                return;
            }
            for w in p.arrows.look() {
                if w.way == far.way && w.kind != 4 {
                    next = w.clone();
                    break;
                }
            }
            print!("{}", say!(&s!("  %5.0f s, %4.0f blocks: signpost at %d %d %d says %s to %s, %d blocks, and %s further on, %d blocks%n"),
                crate::test::realm_test::RealmTest::clock(RealmPlay::st().g.peek()) - t0, walked, p.x, p.y, p.z, Trail::WAY(far.way), next.name, next.far,
                goal.name, far.far));
            let mut on: Ref<trail::Post> = Ref::NULL;
            let mut rest: i32 = next.far;
            for o in q.posts_near(a.m.x(), a.m.z(), 420.).iter() {
                if !been.contains(&o) {
                    for w in o.arrows.look() {
                        if w.kind == next.kind && w.x == next.x && w.z == next.z && w.far < next.far - 8 && next.far - w.far < 330
                            && hypot(o.x as f64 - a.m.x(), o.z as f64 - a.m.z()) <= (next.far - w.far + 14) as f64 && (on.is_null() || w.far > rest) {
                            on = o.clone();
                            rest = w.far;
                        }
                    }
                }
            }
            if !on.is_null() {
                p = on.clone();
                continue;
            }
            // the last one before the gate: into the town, and out again on the other side
            bx = a.m.x();
            bz = a.m.z();
            let t: Ref<Town> = q.town_at(next.x as f64, next.z as f64, 5.);
            let heart: Arr<f64> = crate::test::realm_test::RealmTest::heart(&t);
            if !RealmPlay::towards(heart[0], heart[1], heart[2], 9.) {
                RealmPlay::ok(&cat!("the way into ", next.name), false);
                return;
            }
            walked += hypot(a.m.x() - bx, a.m.z() - bz);
            towns += 1;
            crate::test::play::Play::look((next.x + 40) as f64, a.m.y() + 6., (next.z + 40) as f64);
            RealmPlay::shot(&cat!("journey_town", towns));
            print!("{}", say!(&s!("  %5.0f s, %4.0f blocks: in %s, %s, at %.0f %.0f %.0f%n"),
                crate::test::realm_test::RealmTest::clock(RealmPlay::st().g.peek()) - t0, walked, next.name, Trail::KIND(next.kind), a.m.x(), a.m.y(),
                a.m.z()));
            if next.x == goal.x && next.z == goal.z {
                RealmPlay::ok(&cat!("on foot to ", goal.name, " by the signposts alone, through ", towns, " settlements"), true);
                return;
            }
            let mut out: Ref<trail::Post> = Ref::NULL;
            let mut least: i32 = 1_i32 << 30;
            for o in q.posts_near(next.x as f64, next.z as f64, 330.).iter() {
                if !been.contains(&o) {
                    for w in o.arrows.look() {
                        if w.x == goal.x && w.z == goal.z && w.far < far.far && RealmPlay::back(&o, &next, w) {
                            let d: i32 = hypot((o.x - next.x) as f64, (o.z - next.z) as f64) as i32;
                            if d < least {
                                least = d;
                                out = o.clone();
                            }
                        }
                    }
                }
            }
            if out.is_null() {
                RealmPlay::ok(&cat!("a signpost behind ", next.name), false);
                return;
            }
            p = out.clone();
        }
    }
    /// Does this post stand behind the place, seen on the way along the arrow?
    pub fn back(o: &Ref<trail::Post>, place: &Ref<trail::Arrow>, on: &Ref<trail::Arrow>) -> bool {
        for w in o.arrows.look() {
            if w.x == place.x && w.z == place.z { return w.way != on.way && w.far < 40; }
        }
        false
    }
    /// The road in sight as a list of points, from here to where it passes closest to a place; null when there is none.
    pub fn road(x: f64, z: f64) -> List<Arr<f64>> {
        let a: Ref<Actor> = RealmPlay::st().g.peek().player.peek().a.clone();
        let bx: i32 = a.m.x().floor() as i32;
        let bz: i32 = a.m.z().floor() as i32;
        let seen: Map<i64, Arr<i64>> = Map::new();
        let q: Deque<Arr<i32>> = Deque::new();
        {
            let mut r: i32 = 0;
            while r < 14 && q.is_empty() {
                for i in -r..=r {
                    for j in -r..=r {
                        if max(i.abs(), j.abs()) != r { continue; }
                        let y: i32 = RealmPlay::paved(bx + i, a.m.y() as i32, bz + j, 5);
                        if y > 0 && q.is_empty() {
                            q.add(arr![bx + i, y, bz + j]);
                            seen.put_quiet(RealmPlay::key(bx + i, bz + j), arr![i64::MIN, y as i64]);
                        }
                    }
                }
                r += 1;
            }
        }
        let mut best: Arr<i32> = Arr::NULL;
        let mut least: f64 = 1e9;
        while !q.is_empty() && seen.size() < 60000 {
            let c: Arr<i32> = q.poll();
            let d: f64 = hypot(c[0] as f64 - x, c[2] as f64 - z);
            if d < least {
                least = d;
                best = c.clone();
            }
            for i in -2..=2 {
                for j in -2..=2 {
                    let k: i64 = RealmPlay::key(c[0] + i, c[2] + j);
                    if seen.contains_key(&k) { continue; }
                    let y: i32 = RealmPlay::paved(c[0] + i, c[1], c[2] + j, 2);
                    if y > 0 {
                        seen.put_quiet(k, arr![RealmPlay::key(c[0], c[2]), y as i64]);
                        q.add(arr![c[0] + i, y, c[2] + j]);
                    }
                }
            }
        }
        if best.is_null() { return List::NULL; }
        let l: List<Arr<f64>> = List::new();
        let mut k: i64 = RealmPlay::key(best[0], best[2]);
        while k != i64::MIN {
            let s: Arr<i64> = seen.get(&k);
            l.add(arr![(k >> 32) as i32 as f64 + 0.5, (s[1] + 1) as f64, k as i32 as f64 + 0.5]);
            k = s[0];
        }
        l.reverse();
        l
    }
    pub fn key(x: i32, z: i32) -> i64 { (x as i64) << 32 | z as i64 & 0xffffffff }
    /// Height of road or planks near y with room above, or -1.
    pub fn paved(x: i32, y: i32, z: i32, up: i32) -> i32 {
        for h in 0..=up {
            for s in (-1..=1).step_by(2) {
                let b: i32 = RealmPlay::st().g.peek().world.peek().get(x, y + h * s, z) & 255;
                if (b == Blocks::PATH || b == Blocks::P_OAK) && !RealmPlay::st().g.peek().world.peek().solid_at(x as f64 + 0.5, (y + h * s) as f64 + 1.6,
                    z as f64 + 0.5) { return y + h * s; }
            }
        }
        -1
    }
    /// Walks somewhere far away, in pieces that the search for a way can manage, and stops within so many blocks.
    pub fn towards(x: f64, y: f64, z: f64, near: f64) -> bool {
        let a: Ref<Actor> = RealmPlay::st().g.peek().player.peek().a.clone();
        for go in 0..14 {
            let d: f64 = hypot(x - a.m.x(), z - a.m.z());
            if d < near { return true; }
            let mut went: bool = false;
            for part in arr![1., 0.75, 0.5, 0.3, 0.18].iter() {
                let l: f64 = min(d, 90.) * part;
                for turn in arr![0., 0.35, -0.35, 0.8, -0.8, 1.3, -1.3].iter() {
                    let b: f64 = (z - a.m.z()).atan2(x - a.m.x()) + turn;
                    let tx: f64 = if l >= d { x - b.cos() * near * 0.6 } else { a.m.x() + b.cos() * l };
                    let tz: f64 = if l >= d { z - b.sin() * near * 0.6 } else { a.m.z() + b.sin() * l };
                    let f: f64 = RealmPlay::st().g.peek().world.peek().floor(tx, a.m.y() + 14., tz);
                    if f < 0. || crate::test::realm_test::RealmTest::way(RealmPlay::st().g.peek(), a.m.x(), a.m.y(), a.m.z(), &arr![tx, f,
                        tz]).is_null() { continue; }
                    let was: f64 = d;
                    if RealmPlay::walk_1(&arr![tx, f, tz]) && hypot(x - a.m.x(), z - a.m.z()) < was - 3. {
                        went = true;
                        break;
                    }
                }
                if went { break; }
            }
            if went || hypot(x - a.m.x(), z - a.m.z()) < near { continue; }
            let l: List<Arr<f64>> = RealmPlay::road(x, z);
            print!("{}", say!(&s!("        along the road from %.0f %.0f %.0f: %s%n"), a.m.x(), a.m.y(), a.m.z(),
                if l.is_null() { s!("none in sight") } else { cat!(l.size(), " steps to ", cat!(&l.get(l.size() - 1))) }));
            if l.is_null() || l.size() < 6 { return false; }
            let sx: f64 = a.m.x();
            let sz: f64 = a.m.z();
            let mut i: i32 = 0;
            while i < l.size() - 1 {
                i = min(l.size() - 1, i + 22);
                if !RealmPlay::walk_1(&l.get(i)) {
                    i = min(l.size() - 1, i + 5);
                    if !RealmPlay::walk_1(&l.get(i)) { return false; }
                }
                if hypot(x - a.m.x(), z - a.m.z()) < near { return true; }
            }
            if hypot(a.m.x() - sx, a.m.z() - sz) < 3. { return false; }
        }
        false
    }
    /// A ruined town of each kind: found on foot, its pages read, its chest opened, kept through saving and loading.
    pub fn ruin(event: i32) {
        let mut a: Ref<Actor> = RealmPlay::st().g.peek().player.peek().a.clone();
        let mut u: Ref<Ruin> = Ref::NULL;
        let mut best: f64 = 1e9;
        for o in RealmPlay::st().g.peek().world.peek().gen_().ruins_near(a.m.x(), a.m.z(), rt::text::setting_int(&s!("far"), 1500) as f64).iter() {
            if o.event.get() == event && hypot(o.x.get() as f64 - a.m.x(), o.z.get() as f64 - a.m.z()) < best {
                u = o.clone();
                best = hypot(o.x.get() as f64 - a.m.x(), o.z.get() as f64 - a.m.z());
            }
        }
        if u.is_null() {
            RealmPlay::ok(&cat!("a ruin of kind ", event), false);
            return;
        }
        let n: Str = Ruin::st().EVENTS[event].to_lower_case().replace_char(' ' as u16, '_' as u16);
        println!("{}", &cat!(u.name, ", ", Ruin::st().EVENTS[event].clone(), ", seed ", RealmPlay::st().g.peek().seed.get(), " at ", u.x.get(), " ", u.y.get(),
            " ", u.z.get(), ", ", u.buildings.get(), " buildings, ", u.rooms.get(), " rooms"));
        RealmPlay::st().g.peek().time.set(0.42);
        RealmPlay::st().g.peek().mobs.clear();
        let side: Arr<f64> = arr![0., 1., 1., 0., 0., -1., -1., 0.];
        let start: Arr<f64> = Arr::NULL;
        RealmPlay::arrive(u.book[0] as f64 + 0.5, u.book[1] as f64 + 0.2, u.book[2] as f64 + 1.5);
        {
            let mut t: i32 = 0;
            while t < 90 && RealmPlay::st().g.peek().places.ruin.peek().is_null() {
                RealmPlay::step(4);
                t += 1;
            }
        }
        RealmPlay::ok(&cat!("the game says where one is: ", crate::test::realm_test::RealmTest::place(RealmPlay::st().g.peek())),
            !RealmPlay::st().g.peek().places.ruin.peek().is_null() && RealmPlay::st().g.peek().places.ruin.peek().x.get() == u.x.get());
        for k in 0..4 {
            let x: f64 = u.x.get() as f64 + side[k * 2] * 62.;
            let z: f64 = u.z.get() as f64 + side[k * 2 + 1] * 62.;
            let y: f64 = RealmPlay::st().g.peek().world.peek().floor(x, 320., z);
            if y < 0. { continue; }
            RealmPlay::stand(x, y + 9., z);
            RealmPlay::st().g.peek().player.peek().first.set(RealmPlay::st().g.peek().opt.first.put(true));
            a.m.set_vy(0.);
            RealmPlay::st().g.peek().blind.set(true);
            for i in 0..40 {
                RealmPlay::stand(x, y + 9., z);
                RealmPlay::step(1);
            }
            RealmPlay::st().g.peek().blind.set(false);
            RealmPlay::stand(x, y + 9., z);
            crate::test::play::Play::look(u.x.get() as f64, (u.y.get() + 3) as f64, u.z.get() as f64);
            RealmPlay::st().g.peek().hud(false);
            RealmPlay::step(2);
            RealmPlay::still(&cat!("realm_", n, "_", k));
            RealmPlay::st().g.peek().hud(true);
        }
        let mut read: bool = false;
        {
            let mut r: i32 = 0;
            while r < 4 && !read {
                'c1: {
                    let x: f64 = u.book[0] as f64 + 0.5 + side[r * 2] * 1.4;
                    let z: f64 = u.book[2] as f64 + 0.5 + side[r * 2 + 1] * 1.4;
                    if RealmPlay::st().g.peek().world.peek().solid_at(x, u.book[1] as f64 + 0.6, z) { break 'c1; }
                    RealmPlay::stand(x, u.book[1] as f64 + 0.1, z);
                    RealmPlay::step(10);
                    RealmPlay::use_(&u.book);
                    read = crate::test::realm_test::RealmTest::reading(RealmPlay::st().g.peek());
                    RealmPlay::st().g.peek().menu.close();
                    RealmPlay::step(3);
                }
                r += 1;
            }
        }
        RealmPlay::ok(&s!("the pages can be read"), read);
        let mut near: bool = false;
        let c: Arr<i32> = u.prize.clone();
        {
            let mut k: i32 = 0;
            while k < 4 && !near {
                let x: i32 = c[0] + side[k * 2] as i32;
                let z: i32 = c[2] + side[k * 2 + 1] as i32;
                if !RealmPlay::st().g.peek().world.peek().solid_at(x as f64 + 0.5, c[1] as f64 + 0.5, z as f64 + 0.5)
                    && !RealmPlay::st().g.peek().world.peek().solid_at(x as f64 + 0.5, c[1] as f64 + 1.5, z as f64 + 0.5) { near = RealmPlay::walk(&arr![x,
                    c[1], z]); }
                k += 1;
            }
        }
        RealmPlay::ok(&s!("the prize can be reached on foot"), near);
        if !near { return; }
        RealmPlay::shot(&cat!(n, "_prize"));
        let mut b: Ref<Bag> = crate::test::realm_test::RealmTest::chest(&RealmPlay::st().g.get(), &c);
        let mut k: i32 = 0;
        for s in b.s.slice() {
            if !s.is_null() { k += 1; }
        }
        RealmPlay::ok(&cat!("the chest holds ", k, " things"), k > 1);
        let mut people: i32 = 0;
        for m in RealmPlay::st().g.peek().mobs.look() {
            if m.kind.get() == actor::Kind::FOLK {
                let d: f64 = hypot(m.m.x() - u.x.get() as f64, m.m.z() - u.z.get() as f64);
                if d < u.radius.get() as f64 { people += 1; }
                if people < 4 {
                    println!("{}", &cat!("        ", m.name.get(), " ", crate::test::realm_test::RealmTest::home(m), ", ", round(d),
                        " blocks from the middle"));
                }
            }
        }
        RealmPlay::ok(&s!("nobody lives here"), people == 0);
        let mut left: i32 = 0;
        {
            let mut i: i32 = 0;
            while i < b.s.len() {
                if !b.s[i].is_null() && ({ left += 1; left }) > 2 {
                    b.s.set(i, Ref::NULL);
                    left = 2;
                }
                i += 1;
            }
        }
        let x: f64 = a.m.x();
        let y: f64 = a.m.y();
        let z: f64 = a.m.z();
        RealmPlay::st().g.peek().save();
        RealmPlay::st().g.get().close();
        RealmPlay::open();
        a = RealmPlay::st().g.peek().player.peek().a.clone();
        RealmPlay::arrive(x, y, z);
        RealmPlay::step(20);
        b = crate::test::realm_test::RealmTest::chest(&RealmPlay::st().g.get(), &c);
        k = 0;
        for s in b.s.slice() {
            if !s.is_null() { k += 1; }
        }
        RealmPlay::ok(&cat!("what was taken stays taken: ", k, " things left of ", left), k == left && RealmPlay::st().g.peek().world.peek().get(c[0], c[1],
            c[2]) & 255 == Blocks::CHEST);
        RealmPlay::ok(&s!("the map knows it"), crate::test::realm_test::RealmTest::charted(RealmPlay::st().g.peek(), &u));
    }
    pub fn vault(type_: i32) {
        let mut a: Ref<Actor> = RealmPlay::st().g.peek().player.peek().a.clone();
        let mut d: Ref<Dungeon> = crate::test::realm_test::RealmTest::find(&RealmPlay::st().g.get(), type_, a.m.x(), a.m.z());
        if d.is_null() {
            RealmPlay::ok(&cat!("a place of type ", type_), false);
            return;
        }
        let n: Str = d.site.type_.get().name().to_lower_case();
        let e: Arr<i32> = d.door.get();
        println!("{}", &cat!(d.site.name.get(), ", ", d.site.about(), ", seed ", RealmPlay::st().g.peek().seed.get(), " at ", e[0], " ", e[1], " ", e[2], ", ",
            d.halls.size(), " rooms, ", d.acts.size(), " things to use"));
        RealmPlay::st().g.peek().time.set(0.42);
        RealmPlay::st().g.peek().mobs.clear();
        RealmPlay::arrive(e[0] as f64 + 0.5, e[1] as f64 + 0.2, e[2] as f64 + 0.5);
        let gates: i32 = crate::test::realm_test::RealmTest::gates(RealmPlay::st().g.peek(), &d);
        let ox: f64 = (e[0] - d.site.x.get()) as f64;
        let oz: f64 = (e[2] - d.site.z.get()) as f64;
        let l: f64 = hypot(ox, oz) + 0.01;
        RealmPlay::st().g.peek().player.peek().first.set(RealmPlay::st().g.peek().opt.first.put(true));
        let sx: f64 = e[0] as f64 + ox / l * 12. + oz / l * 6.;
        let sz: f64 = e[2] as f64 + oz / l * 12. - ox / l * 6.;
        RealmPlay::stand(sx, RealmPlay::st().g.peek().world.peek().floor(sx, 320., sz) + 0.1, sz);
        RealmPlay::step(10);
        crate::test::play::Play::look(d.site.x.get() as f64, (e[1] + 3) as f64, d.site.z.get() as f64);
        RealmPlay::shot(&cat!(n, "_outside"));
        RealmPlay::stand(e[0] as f64 + 0.5, e[1] as f64 + 0.2, e[2] as f64 + 0.5);
        RealmPlay::step(10);
        let way: Arr<i32> = crate::test::realm_test::RealmTest::answer(&d);
        if rt::text::setting_is(&s!("answers")) {
            for i in way.iter() { println!("{}", &cat!("        answer: ", d.acts.get(i).word, " at ", cat!(&d.acts.get(i).at))); }
        }
        let mut down: bool = true;
        let mut done: i32 = 0;
        let t0: i64 = nano_time();
        for k in 0..way.len() {
            let q: Ref<dungeon::Act> = d.acts.get(way[k]);
            let there: bool = RealmPlay::by(&d, &q.stand, down);
            down = false;
            if !there {
                RealmPlay::ok(&cat!("reaches ", q.word), false);
                return;
            }
            let was: Arr<i8> = crate::test::realm_test::RealmTest::state(RealmPlay::st().g.peek(), &d);
            let first: bool = k < 3 || k == way.len() - 1;
            RealmPlay::use_(&q.at);
            let is: Arr<i8> = crate::test::realm_test::RealmTest::state(RealmPlay::st().g.peek(), &d);
            if first { RealmPlay::shot(&cat!(n, "_act", k)); }
            if !Arr::same_all(&was, &is) || is.len() > 0 && was.len() == 0 { done += 1; } else {
                RealmPlay::ok(&cat!("[", q.word, "] does something, looking at ",
                    if RealmPlay::st().g.peek().player.peek().look.peek().is_null() { s!("nothing") } else {
                    cat!(RealmPlay::st().g.peek().player.peek().look.peek().x.get(), " ", RealmPlay::st().g.peek().player.peek().look.peek().y.get(), " ",
                        RealmPlay::st().g.peek().player.peek().look.peek().z.get())
                }, ", it is at ", cat!(&q.at)), false);
            }
            if k == way.len() / 2 {
                let x: f64 = a.m.x();
                let y: f64 = a.m.y();
                let z: f64 = a.m.z();
                let bars: i32 = crate::test::realm_test::RealmTest::gates(RealmPlay::st().g.peek(), &d);
                RealmPlay::st().g.peek().save();
                RealmPlay::st().g.get().close();
                RealmPlay::open();
                a = RealmPlay::st().g.peek().player.peek().a.clone();
                let o: Ref<Dungeon> = crate::test::realm_test::RealmTest::find(&RealmPlay::st().g.get(), type_, x, z);
                RealmPlay::arrive(x, y, z);
                RealmPlay::step(60);
                RealmPlay::ok(&cat!("after saving and loading the puzzle stands as it was ", cat!(&is)), Arr::same_all(&is,
                    &crate::test::realm_test::RealmTest::state(RealmPlay::st().g.peek(), &o)) && o.site.x.get() == d.site.x.get()
                    && o.site.z.get() == d.site.z.get() && crate::test::realm_test::RealmTest::gates(RealmPlay::st().g.peek(), &o) == bars);
                d = o.clone();
                RealmPlay::st().g.peek().time.set(0.42);
            }
        }
        RealmPlay::step(60);
        RealmPlay::ok(&cat!(done, " of ", way.len(), " uses worked, the puzzle is solved, bars ", gates, " before and ",
            crate::test::realm_test::RealmTest::gates(RealmPlay::st().g.peek(), &d), " now"), done == way.len()
            && crate::test::realm_test::RealmTest::solved(RealmPlay::st().g.peek(), &d) && crate::test::realm_test::RealmTest::gates(RealmPlay::st().g.peek(),
            &d) < gates);
        let c: Arr<i32> = d.vault.get();
        let mut near: bool = false;
        {
            let mut r: i32 = 1;
            while r < 3 && !near {
                {
                    let mut i: i32 = -r;
                    while i <= r && !near {
                        {
                            let mut j: i32 = -r;
                            while j <= r && !near {
                                if i.abs() + j.abs() == r && !RealmPlay::st().g.peek().world.peek().solid_at((c[0] + i) as f64 + 0.5, c[1] as f64 + 0.5, (c[2]
                                    + j) as f64 + 0.5) && !RealmPlay::st().g.peek().world.peek().solid_at((c[0] + i) as f64 + 0.5, c[1] as f64 + 1.5, (c[2]
                                    + j) as f64 + 0.5) { near = RealmPlay::walk(&arr![c[0] + i, c[1], c[2] + j]); }
                                j += 1;
                            }
                        }
                        i += 1;
                    }
                }
                r += 1;
            }
        }
        RealmPlay::ok(&s!("the reward can be reached"), near);
        if near {
            RealmPlay::shot(&cat!(n, "_vault"));
            let b: Ref<Bag> = crate::test::realm_test::RealmTest::chest(&RealmPlay::st().g.get(), &c);
            let mut k: i32 = 0;
            for s in b.s.slice() {
                if !s.is_null() { k += 1; }
            }
            RealmPlay::ok(&cat!("the chest holds ", k, " things"), k > 0);
            RealmPlay::use_(&c);
            RealmPlay::st().g.peek().menu.close();
            RealmPlay::step(3);
        }
        RealmPlay::st().g.peek().opt.difficulty.set(1);
        RealmPlay::st().g.peek().peaceful.set(false);
        // some only rise after dark
        RealmPlay::st().g.peek().time.set(0.);
        RealmPlay::step(4);
        for h in d.halls.iter() {
            if hypot(h.x as f64 - a.m.x(), h.z as f64 - a.m.z()) < 40. { RealmPlay::step(1); }
        }
        RealmPlay::step(60);
        RealmPlay::ok(&cat!(crate::test::realm_test::RealmTest::dwellers(RealmPlay::st().g.peek(), &d), " of ", d.dwellers.size(),
            " dwellers wake near the reward"), crate::test::realm_test::RealmTest::dwellers(RealmPlay::st().g.peek(), &d) > 0);
        RealmPlay::st().g.peek().opt.difficulty.set(0);
        RealmPlay::st().g.peek().time.set(0.42);
        RealmPlay::st().g.peek().mobs.clear();
        let mut out: bool = !d.exit.peek().is_null() && RealmPlay::by(&d, &d.exit.get(), false);
        if !out { out = RealmPlay::by(&d, &d.door.get(), false); }
        RealmPlay::ok(&cat!("the way out is open", if !d.exit.peek().is_null() { s!(", by the other hatch") } else { s!("") }), out);
        if out { RealmPlay::shot(&cat!(n, "_exit")); }
        print!("{}", say!(&s!("        played in %.0f s%n"), (nano_time() - t0) as f64 / 1e9));
        // rooms, for the eyes
        let mut k: i32 = 0;
        for h in d.halls.iter() {
            if rt::num::inc(&mut k) % 4 != 1 { continue; }
            let mut x: f64 = h.x as f64 + (h.hx as f64 - 1.4);
            let mut z: f64 = h.z as f64 + (h.hz as f64 - 1.4);
            if RealmPlay::st().g.peek().world.peek().solid_at(x, h.y as f64 + 0.5, z) || RealmPlay::st().g.peek().world.peek().solid_at(x, h.y as f64 + 1.6,
                z) {
                x = h.x as f64 + 0.5;
                z = h.z as f64 + 0.5;
            }
            RealmPlay::stand(x, h.y as f64 + 0.1, z);
            RealmPlay::st().g.peek().blind.set(true);
            RealmPlay::step(30);
            RealmPlay::st().g.peek().blind.set(false);
            crate::test::play::Play::look(h.x as f64 - h.hx as f64 * 0.6, (h.y + 1) as f64, h.z as f64 - h.hz as f64 * 0.6);
            RealmPlay::shot(&cat!(n, "_room_", h.name.replace_char(' ' as u16, '_' as u16)));
        }
    }
}

