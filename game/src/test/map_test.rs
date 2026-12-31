#[allow(unused_imports)]
use crate::prelude::*;

/// Helps the test scenes to walk through caves: the next known floor that lies farthest from where one has been.
#[derive(Default)]
#[repr(C)]
pub struct MapTest {}
impl rt::Obj for MapTest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 457, name: "hp.MapTest", above: &[] };
}
#[allow(dead_code)]
impl MapTest {
    pub fn new() -> Ref<MapTest> {
        let it = Ref::<MapTest>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn size(g: &Ref<Game>) -> i32 { g.caverns.size() }
    pub fn next(g: &Ref<Game>, been: &List<Arr<f64>>) -> Arr<f64> {
        let a: Ref<Actor> = g.player.peek().a.clone();
        let mut best: Arr<f64> = Arr::NULL;
        let mut bd: f64 = 3.;
        for i in -30..=30 {
            for k in -30..=30 {
                let x: f64 = a.m.x().floor() + i as f64 + 0.5;
                let z: f64 = a.m.z().floor() + k as f64 + 0.5;
                let y: f64 = g.caverns.known(x, z, a.m.y());
                if y < 0. || g.space.peek().medium(x, y + 0.3, z) != 0 || g.world.peek().solid_at(x, y + 1.5, z) { continue; }
                let mut d: f64 = 1e9;
                for b in been.look() { d = min(d, hypot(b[0] - x, b[2] - z)); }
                if d > bd {
                    bd = d;
                    best = arr![x, y, z];
                }
            }
        }
        best
    }
    pub fn below(g: &Ref<Game>, on: bool) { g.menu.chart().layer(on); }
}

