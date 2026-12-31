#[allow(unused_imports)]
use crate::prelude::*;

/// Recreate shared borders in opposite orders and on separate workers, including after cache eviction.
pub struct EcologyCheck;
#[allow(dead_code)]
impl EcologyCheck {
    pub fn make(g: &Ref<Gen>, x: i32, z: i32) -> Ref<Snapshot> {
        let c: Ref<Chunk> = Chunk::new(x, z);
        g.generate(&c);
        let trees: List<Str> = List::new();
        for i in x * 2..=x * 2 + 1 {
            for j in z * 2..=z * 2 + 1 {
                for t in g.trees_for(i, j).iter() {
                    if t.reach.get() > 16 || t.x.get() >> 4 != i || t.z.get() >> 4 != j { Ex::text(ExKind::Error, &cat!(s!("Tree halo"))).throw(); }
                    for a in i - 1..=i + 1 {
                        for b in j - 1..=j + 1 {
                            for q in g.trees_for(a, b).iter() {
                                if Grove::beats(&q, &t) { Ex::text(ExKind::Error, &cat!(cat!("Spacing at ", t.x.get(), ",", t.z.get()))).throw(); }
                            }
                        }
                    }
                    if Frontier::reserved(g, t.x.get(), t.z.get(), t.reach.get()) { Ex::text(ExKind::Error, &cat!(s!("Blocked trail"))).throw(); }
                    trees.add(cat!(t.x.get(), ",", t.y.get(), ",", t.z.get(), ",", t.t.get(), ",", t.seed.get(), ",", t.height.get(), ",", t.snowy.get(), ",",
                        t.crown.get(), ",", t.lean.get()));
                }
            }
        }
        Snapshot::new(crate::test::legacy_terrain_check::LegacyTerrainCheck::checksum(&c), c.npcs.get().hash_code(), c.falls.get().hash_code(), &trees)
    }
    pub fn verify(seed: i32, style: Lands) {
        let sh: Ref<gen_::Shared> = gen_::Shared::new_2(seed, style);
        let g: Ref<Gen> = Gen::new(&sh);
        let points: List<Arr<i32>> = List::new();
        for center in arr![arr![0, 0], arr![-58, 68], arr![-46, -89], arr![-40, 45]].iter() {
            for x in -1..=0 {
                for z in -1..=0 { points.add(arr![center[0] + x, center[1] + z]); }
            }
        }
        for i in -1..=1 {
            let s: Ref<town::Site> = g.site(i, 0);
            if !s.is_null() { points.add(arr![s.x.get() >> 5, s.z.get() >> 5]); }
        }
        let expected: Map<i64, Ref<Snapshot>> = Map::new();
        for p in points.iter() { expected.put_quiet(Chunk::key(p[0], p[1]), EcologyCheck::make(&g, p[0], p[1])); }
        points.reverse();
        sh.trees.clear();
        sh.candidates.clear();
        for p in points.iter() {
            if !EcologyCheck::make(&g, p[0], p[1]).equals(&expected.get(&Chunk::key(p[0], p[1]))) { Ex::text(ExKind::Error,
                &cat!(cat!("Eviction/order at ", cat!(&p)))).throw(); }
        }
        let fresh: Ref<gen_::Shared> = gen_::Shared::new_2(seed, style);
        points.shuffle(&Random::new(seed as i64));
        {
            let end = attempt(|| -> Flow<()> {
                let pool: Pool = Pool::new(4);
                let end = attempt(|| -> Flow<()> {
                    let parallel: List<Task<Ref<Snapshot>>> = List::new();
                    for p in points.iter() {
                        let task = Task::of({ let fresh = fresh.clone(); fun!(move || EcologyCheck::make(&Gen::new(&fresh), p[0], p[1])) });
                        pool.execute(&{ let task = task.clone(); fun!(move || task.run()) });
                        parallel.add(task);
                    }
                    {
                        let mut i: i32 = 0;
                        while i < points.size() {
                            let p: Arr<i32> = points.get(i);
                            if !parallel.at(i).get().equals(&expected.get(&Chunk::key(p[0], p[1]))) { Ex::text(ExKind::Error,
                                &cat!(cat!("Parallel generation at ", cat!(&p)))).throw(); }
                            i += 1;
                        }
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                // everything it was given has been waited for
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        println!("{}", &cat!(seed, " ", style, " cubic=", Blocks::st().CUBIC.get(), " matched ", points.size(), " chunks in 3 orders"));
    }
    pub fn joints() {
        let noise: Ref<Noise> = Noise::new(1337);
        for species in List::of([s!("oak"), s!("cherry"), s!("giant"), s!("pine"), s!("birch"), s!("joak"), s!("jungle"), s!("willow"), s!("palm"),
            s!("acacia"), s!("autumn")]).iter() {
            for seed in 1_i32..=60 {
                let t: Ref<gen_::Tree> = gen_::Tree::new();
                t.seed.set(seed);
                t.x.set(-seed);
                t.y.set(140);
                t.t.set(species.clone());
                Grove::size(&t, seed % 31, seed as f64 / 60., &noise, 1, seed % 2 == 0);
                let wood: Set<i32> = Set::new();
                Gen::grow_tree(&t, &{
                    let t = t.clone();
                    let species = species.clone();
                    let wood = wood.clone();
                    fun!(move |x: i32, y: i32, z: i32, v: i32| {
                        if max((x - t.x.get()).abs(), (z - t.z.get()).abs()) > t.reach.get() { Ex::text(ExKind::Error, &cat!(cat!("reach ",
                            species))).throw(); }
                        if Blocks::st().KIND[v] as i32 == Blocks::K_TRUNK as i32 { wood.add(x * 65536 + z * 256 + y); }
                    })
                });
                let todo: Deque<i32> = Deque::new();
                todo.add(t.x.get() * 65536 + t.y.get() + 1);
                while !todo.is_empty() {
                    let a: i32 = todo.pop();
                    if wood.remove(&a) {
                        for d in arr![1, -1, 256, -256, 65536, -65536].iter() { todo.add(a + d); }
                    }
                }
                if !wood.is_empty() { Ex::text(ExKind::Error, &cat!(cat!("Disconnected ", species))).throw(); }
            }
        }
    }
    pub fn main(args: &Arr<Str>) {
        for i in 0..Gen::st().BIOMES.len() {
            if Ecology::of(i).is_null() { Ex::text(ExKind::Error, &cat!(cat!("Missing ", i))).throw(); }
        }
        EcologyCheck::joints();
        Blocks::look(false);
        EcologyCheck::verify(1337, Lands::WILD);
        Blocks::look(true);
        EcologyCheck::verify(-62819, Lands::NORTH);
        Blocks::look(false);
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Snapshot {
    pub terrain: i64,
    pub people: i32,
    pub falls: i32,
    pub trees: List<Str>,
}
impl rt::Obj for Snapshot {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 484, name: "hp.EcologyCheck$Snapshot", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.trees, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.terrain, &o.terrain) && rt::Key::same(&self.people, &o.people) && rt::Key::same(&self.falls, &o.falls)
            && rt::Key::same(&self.trees, &o.trees))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.terrain)), rt::Key::hash(&self.people)), rt::Key::hash(&self.falls)),
            rt::Key::hash(&self.trees)))
    }
}
#[allow(dead_code)]
impl Snapshot {
    pub fn new(terrain: i64, people: i32, falls: i32, trees: &List<Str>) -> Ref<Snapshot> { Ref::new(Snapshot { terrain, people, falls,
        trees: trees.clone() }) }
}

