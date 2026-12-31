#[allow(unused_imports)]
use crate::prelude::*;

/// Prints how big each kind of garment is, to check icon sizes (needs no window).
#[derive(Default)]
#[repr(C)]
pub struct Bounds {}
impl rt::Obj for Bounds {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 473, name: "hp.Bounds", above: &[] };
}
#[allow(dead_code)]
impl Bounds {
    pub fn new() -> Ref<Bounds> {
        let it = Ref::<Bounds>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn main(a: &Arr<Str>) {
        List::range(0, 15).parallel().for_each(|&k: &i32| {
            let s: wear::Slot = wear::Slot::values()[k / 3];
            let m: Ref<cast::Model> = Dress::wear(&Dress::st().HERO, s, wear::Line::values()[k % 3], 1, 2, true);
            m.finish(&s!("test"));
            let b: Arr<f32> = m.bounds();
            print!("{}", say!(&s!("%s %s x %.2f..%.2f y %.2f..%.2f z %.2f..%.2f  %d vertices%n"), s, wear::Line::values()[k % 3], b[0], b[3], b[1], b[4], b[2],
                b[5], m.near.peek().v.peek().len() / 9));
        });
        std::process::exit(0);
    }
}

