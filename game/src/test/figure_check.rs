#[allow(unused_imports)]
use crate::prelude::*;

#[derive(Default)]
#[repr(C)]
pub struct FigureCheck {}
impl rt::Obj for FigureCheck {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 451, name: "hp.FigureCheck", above: &[] };
}
#[allow(dead_code)]
impl FigureCheck {
    pub fn new() -> Ref<FigureCheck> {
        let it = Ref::<FigureCheck>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn spot(g: &Ref<Gen>, winter: bool) -> Arr<f64> {
        let o: Ref<gen_::Col> = gen_::Col::new();
        for n in 0_i32..160000 {
            let x: i32 = (n % 400 - 200) * 43;
            let z: i32 = (n / 400 - 200) * 43;
            g.land(x as f64, z as f64, &o);
            if o.h.get() < (Blocks::SEA + 14) as f64 || o.mm.get() > 0.18 { continue; }
            if winter {
                if o.bio.get() != 7 && o.bio.get() != 29 { continue; }
                for t in g.trees_for(x >> 4, z >> 4).iter() {
                    if t.snowy.get() && t.t.peek().equals(&s!("pine")) { return arr![t.x.get() as f64, t.y.get() as f64, t.z.get() as f64]; }
                }
            } else if (o.surface_bio.get() == 4) != (o.bio.get() == 4) {
                let mut sand: i32 = 0;
                for i in (-36..36).step_by(4) {
                    for j in (-36..36).step_by(4) {
                        if g.land((x + i) as f64, (z + j) as f64, &o).surface_bio.get() == 4 { sand += 1; }
                    }
                }
                if sand > 90 && sand < 230 {
                    let y: f64 = g.column(x as f64, z as f64, &o).h.get();
                    if o.edge.get() < 40. || y < (Blocks::SEA + 12) as f64 { continue; }
                    let mut flat: bool = true;
                    for a in arr![-35, 0, 35].iter() {
                        let a: i32 = a;
                        for b in arr![-35, 0, 35].iter() {
                            let b: i32 = b;
                            if (g.column((x + a) as f64, (z + b) as f64, &o).h.get() - y).abs() > 12. { flat = false; }
                        }
                    }
                    if flat { return arr![x as f64, y, z as f64]; }
                }
            }
        }
        Arr::NULL
    }
    pub fn zoom(g: &Ref<Game>, h: f64, mid: f64) { g.menu.aim(h, mid); }
    pub fn yaw(g: &Ref<Game>, a: f64) { g.menu.doll_yaw.set(a as f32); }
    pub fn unequip(g: &Ref<Game>, slot: wear::Slot) { g.menu.maker.clothes.get().set(slot.ordinal(), Ref::NULL); }
    pub fn equip(g: &Ref<Game>, slot: wear::Slot, material: i32, rarity: Rarity) {
        g.menu.maker.clothes.get().set(slot.ordinal(), Wear::new(slot, material, rarity, wear::Boon::NONE));
    }
}

