#[allow(unused_imports)]
use crate::prelude::*;

/// Dresses buildings in the material library. What is built stays as it was planned; only the material of its blocks, slabs and stairs is
/// exchanged, and only where nearly every piece of that material can follow, so no wall is left in two minds. Worlds of the WILDS generator only.
pub struct Dressing;
/// What all of `Dressing` share.
#[derive(Default)]
pub struct DressingStatics {
    /// Per kind of building: old block = what may stand in its place, one of them for the whole building ("-" keeps the old one), then after ":" what is
    /// worked in here and there.
    pub RULES: Fin<Map<Str, Str>>,
    pub READ: Fin<Map<Str, Map<i32, Ref<Swap>>>>,
}
static DRESSING_STATICS: rt::shared::Statics<DressingStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Dressing {
    #[inline]
    pub fn st() -> &'static DressingStatics { DRESSING_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static DressingStatics) {
        Fin::init(&st.RULES, Map::of([(s!("town"), s!("COBBLE=-,fieldstone,fieldstone BR_STONE=-,hewn_limestone,gothic_ashlar BR_SLATE=-,gothic_ashlar,polished_granite PLASTER=-,lime_plaster MARBLE=-,pearl_marble,polished_limestone P_OAK=-,weathered_oak P_BIRCH=-,carved_silverwood P_CHERRY=-,ornate_walnut P_PALM=-,driftwood LOG_OAK=-,smoked_oak_beams BR_SAND=-,carved_sandstone,banded_sandstone,adobe_brick BR_CLAY=-,adobe_brick THATCH=-,reed_thatch ROOF_RED=terracotta_pantiles ROOF_BLUE=blue_slate ROOF_TEAL=blue_glazed_roof")), (s!("gothic"), s!("COBBLE=fieldstone,gothic_ashlar BR_STONE=gothic_ashlar:trefoil_frieze BR_SLATE=gothic_ashlar:gargoyle_relief PLASTER=lime_plaster,cathedral_tracery MARBLE=midnight_marble,cathedral_tracery P_OAK=darkwood_panels LOG_OAK=smoked_oak_beams BR_SAND=hewn_limestone BR_CLAY=lane_cobblestone ROOF_RED=scalloped_black_slate ROOF_BLUE=scalloped_black_slate ROOF_TEAL=scalloped_black_slate")), (s!("bright"), s!("COBBLE=polished_limestone,fieldstone BR_STONE=polished_limestone,pearl_marble:enchanted_masonry BR_SLATE=polished_granite PLASTER=-,lime_plaster MARBLE=pearl_marble:gold_inlaid_stone P_OAK=carved_silverwood P_BIRCH=carved_silverwood P_CHERRY=ornate_walnut BR_SAND=polished_limestone,ivory_fan_mosaic BR_CLAY=jade_ceramic,rose_marble ROOF_RED=blue_glazed_roof ROOF_BLUE=blue_glazed_roof ROOF_TEAL=blue_glazed_roof")), (s!("ruin"), s!("COBBLE=-,fieldstone BR_STONE=crumbling_masonry:mossbound_ruins BR_MOSSY=mossbound_ruins BR_SLATE=-,cracked_flagstone P_OAK=weathered_oak LOG_OAK=-,decaying_heartwood BR_SAND=sunworn_inscriptions,carved_sandstone MARBLE=-,cathedral_tracery")), (s!("CASTLE"), s!("COBBLE=-,fieldstone BR_STONE=-,gothic_ashlar,hewn_limestone:gargoyle_relief BR_SLATE=-,gothic_ashlar P_OAK=darkwood_panels,weathered_oak MARBLE=-,midnight_marble")), (s!("INN"), s!("COBBLE=fieldstone P_OAK=-,weathered_oak PLASTER=lime_plaster LOG_OAK=smoked_oak_beams")), (s!("FARM"), s!("COBBLE=fieldstone P_OAK=weathered_oak PLASTER=lime_plaster")), (s!("LIGHT"), s!("COBBLE=coastal_limestone BR_STONE=coastal_limestone,polished_limestone P_OAK=driftwood P_PALM=driftwood")), (s!("WATCH"), s!("COBBLE=-,fieldstone BR_STONE=-,hewn_limestone,crumbling_masonry P_OAK=weathered_oak")), (s!("VILLA"), s!("MARBLE=pearl_marble,rose_marble,emerald_marble P_CHERRY=-,ornate_walnut P_BIRCH=-,carved_silverwood")), (s!("SHRINE"), s!("MARBLE=-,pearl_marble BR_STONE=-,trefoil_frieze")), (s!("TOMB"), s!("BR_STONE=gothic_ashlar:crypt_relief BR_SLATE=gothic_ashlar:crypt_relief MARBLE=midnight_marble")), (s!("CHAPEL"), s!("BR_STONE=gothic_ashlar:cathedral_tracery BR_SLATE=gothic_ashlar MARBLE=cathedral_tracery P_OAK=darkwood_panels")), (s!("CRYPT"), s!("BR_MOSSY=damp_dungeon_wall COBBLE=cracked_flagstone MARBLE=crypt_relief")), (s!("FORT"), s!("BR_STONE=crumbling_masonry BR_MOSSY=mossbound_ruins COBBLE=cracked_flagstone")), (s!("TEMPLE"), s!("BR_SAND=carved_sandstone:sunworn_inscriptions MARBLE=broken_mosaic,oasis_mosaic")), (s!("FORGE"), s!("BR_SLATE=black_tuff:emberstone COBBLE=blacksmith_hearth,columnar_basalt M_COPPER=oxidized_copper")), (s!("TOWER"), s!("MARBLE=pearl_marble P_BIRCH=carved_silverwood BR_SLATE=gothic_ashlar:runic_tiles")), (s!("BUNKER"), s!("BR_SLATE=reinforced_concrete:service_panel BR_STONE=diamond_tread M_IRON=riveted_steel:signal_lights,ventilation_slats,hazard_plating"))]));
        Fin::init(&st.READ, Map::new());
        {
            for e in Dressing::st().RULES.entries().iter() {
                let m: Map<i32, Ref<Swap>> = Map::new();
                for s in e.get_value().split(&s!(" ")).iter() {
                    let q: i32 = s.index_of('=' as u16 as i32);
                    let p: Arr<Str> = s.substring(q + 1).split(&s!(":"));
                    m.put_quiet(Library::number(&s.substring_to(0, q)), Swap::new(&Dressing::items(&p[0]),
                        &(if p.len() > 1 { Dressing::items(&p[1]) } else { Arr::<i32>::new(0) })));
                }
                Dressing::st().READ.put_quiet(e.get_key(), m.clone());
            }
        }
    }
    pub fn items(s: &Str) -> Arr<i32> {
        List::of_arr(&s.split(&s!(","))).map(|n: &Str| if n.equals(&s!("-")) { 0 } else { Library::of(n) }).to_arr()
    }
    /// Can this voxel keep its form in another material?
    pub fn fits(v: i32) -> bool {
        let s: i32 = Blocks::shape(v);
        s == Blocks::S_CUBE || s == Blocks::S_SLAB || s >= Blocks::S_STAIR && s < Blocks::S_STAIR + 4
    }
    pub fn pick(l: &Arr<i32>, h: f64) -> i32 { l[min(l.len() - 1, (h * l.len() as f64) as i32)] }
    pub fn kind(f: &Ref<gen_::Feature>) -> Str {
        if !f.town.peek().is_null() {
            let s: Ref<town::Site> = f.town.peek().site.clone();
            if s.size.get() < Town::LARGE { return s!("town"); }
            return match floor_mod(s.seed.get(), 3) { 0 => { s!("town") } 1 => { s!("gothic") } _ => { s!("bright") } };
        }
        if !f.dungeon.peek().is_null() { return f.dungeon.peek().site.type_.get().name(); }
        if f.place.peek().is_null() { return s!("town"); }
        let t: place::Type = f.place.peek().site.type_.get();
        if Dressing::st().READ.contains_key(&t.name()) { t.name() } else { s!("ruin") }
    }
    /// The materials chosen for a building: old block to library item. Houses of one town mostly agree.
    pub fn choose(n: &Ref<Noise>, rules: &Map<i32, Ref<Swap>>, all: &Arr<i32>, odd: &Arr<i32>, x: i32, z: i32, tx: i32, tz: i32) -> Map<i32, i32> {
        let to: Map<i32, i32> = Map::new();
        for e in rules.entries().iter() {
            let id: i32 = e.get_key();
            if all[id] == 0 || odd[id] * 7 > all[id] { continue; }
            let own: bool = n.hash(x, z, 811 + id) < 0.35;
            let m: i32 = Dressing::pick(&e.get_value().whole, if own { n.hash(x, z, 821 + id) } else { n.hash(tx, tz, 831 + id) });
            if m > 0 { to.put_quiet(id, m); }
        }
        to
    }
    /// Dresses a building that will stand at x, z.
    pub fn dress_5(g: &Ref<Gen>, f: &Ref<gen_::Feature>, b: &Ref<Blueprint>, x: i32, z: i32) {
        let rules: Map<i32, Ref<Swap>> = Dressing::st().READ.get(&Dressing::kind(f));
        if rules.is_null() { return; }
        let all: Arr<i32> = Arr::<i32>::new(256);
        let odd: Arr<i32> = Arr::<i32>::new(256);
        for c in b.cells.look() {
            let id: i32 = c[3] & 255;
            all.add(id, 1);
            if !Dressing::fits(c[3]) { odd.add(id, 1); }
        }
        let to: Map<i32, i32> = Dressing::choose(&g.N, &rules, &all, &odd, x, z, f.x.get(), f.z.get());
        if to.is_empty() { return; }
        for c in b.cells.look() {
            let m: Option<i32> = to.get(&(c[3] & 255));
            if m.is_none() || !Dressing::fits(c[3]) { continue; }
            let here: Arr<i32> = rules.get(&(c[3] & 255)).here.clone();
            let h: f64 = if here.len() == 0 { 1. } else { g.N.hash(x + c[0] + c[1] * 31, z + c[2], 841) };
            c.set(3, Blocks::form(if h < 0.045 && Blocks::shape(c[3]) == Blocks::S_CUBE { Dressing::pick(&here,
                h / 0.045) } else { m.unwrap_or_else(|| rt::shared::null()) }, Blocks::shape(c[3])));
        }
    }
    /// The same for the rooms of a dungeon, once they are finished.
    pub fn dress(g: &Ref<Gen>, d: &Ref<Dungeon>, v: &Ref<dungeon::Vol>) {
        let rules: Map<i32, Ref<Swap>> = Dressing::st().READ.get(&d.site.type_.get().name());
        if rules.is_null() { return; }
        let all: Arr<i32> = Arr::<i32>::new(256);
        let odd: Arr<i32> = Arr::<i32>::new(256);
        for q in v.v.iter() {
            if q as i32 != Dungeon::NONE as i16 as i32 {
                let id: i32 = q as i32 & 255;
                all.add(id, 1);
                if !Dressing::fits(q as i32 & 0xffff) { odd.add(id, 1); }
            }
        }
        let to: Map<i32, i32> = Dressing::choose(&g.N, &rules, &all, &odd, d.site.x.get(), d.site.z.get(), d.site.x.get(), d.site.z.get());
        {
            let mut i: i32 = 0;
            while i < v.v.len() {
                'c1: {
                    let q: i32 = v.v[i] as i32 & 0xffff;
                    if v.v[i] as i32 == Dungeon::NONE as i16 as i32 || v.r[i] as i32 != 0 { break 'c1; }
                    let mut id: i32 = q & 255;
                    if id == d.site.type_.get().floor.get() && i + 1 < v.v.len() && Blocks::st().KIND[v.v[i
                        + 1] as i32 & 255] as i32 == Blocks::K_CUBE as i32 { id = d.site.type_.get().wall.get(); }
                    // floor stones that mend a wall look like the wall
                    let m: Option<i32> = to.get(&id);
                    if m.is_none() || !Dressing::fits(q) { break 'c1; }
                    let here: Arr<i32> = rules.get(&id).here.clone();
                    let h: f64 = if here.len() == 0 { 1. } else { g.N.hash(i, d.site.x.get(), 851) };
                    v.v.set(i, Blocks::form(if h < 0.045 && Blocks::shape(q) == Blocks::S_CUBE { Dressing::pick(&here,
                        h / 0.045) } else { m.unwrap_or_else(|| rt::shared::null()) }, Blocks::shape(q)) as i16);
                }
                i += 1;
            }
        }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Swap {
    pub whole: Arr<i32>,
    pub here: Arr<i32>,
}
impl rt::Obj for Swap {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 193, name: "hp.Dressing$Swap", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.whole, to);
        rt::cycles::see(&self.here, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> { Some(rt::Key::same(&self.whole, &o.whole) && rt::Key::same(&self.here, &o.here)) }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.whole)), rt::Key::hash(&self.here)))
    }
}
#[allow(dead_code)]
impl Swap {
    pub fn new(whole: &Arr<i32>, here: &Arr<i32>) -> Ref<Swap> { Ref::new(Swap { whole: whole.clone(), here: here.clone() }) }
}

