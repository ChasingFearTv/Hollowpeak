#[allow(unused_imports)]
use crate::prelude::*;

/// Cosmetic cues only. Never tick the fluid simulation or advance its random stream.
#[derive(Default)]
#[repr(C)]
pub struct FluidEffects {
    pub rng: Fin<Random>,
    pub elapsed: Var<f64>,
    pub cursor: Var<i32>,
}
impl rt::Obj for FluidEffects {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 222, name: "hp.FluidEffects", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.rng, to); }
}
#[allow(dead_code)]
impl FluidEffects {
    pub fn new() -> Ref<FluidEffects> {
        let it = Ref::<FluidEffects>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { Fin::init(&self.rng, Random::new(173)); }
    // Return the liquid above one or two uninterrupted solid ceiling blocks.
    pub fn seep(world: &Ref<World>, x: i32, roof: i32, z: i32) -> i32 {
        if roof < 0 || roof >= Blocks::H - 1 || !Blocks::st().SOLID[world.id(x, roof, z)] { return Blocks::AIR; }
        let mut id: i32 = world.id(x, roof + 1, z);
        if Blocks::st().SOLID[id] && roof + 2 < Blocks::H { id = world.id(x, roof + 2, z); }
        if id == Blocks::LAVA || id == Blocks::WATER { id } else { Blocks::AIR }
    }
    pub fn update(&self, g: &Ref<Game>, dt: f64) {
        self.elapsed.add(dt);
        if self.elapsed.get() < 0.06 { return; }
        self.elapsed.set(self.elapsed.get() % 0.06);
        let feet: Ref<Mover> = g.player.peek().a.m.clone();
        let cx: i32 = feet.x().floor() as i32;
        let cy: i32 = feet.y().floor() as i32;
        let cz: i32 = feet.z().floor() as i32;
        // Visit every nearby column once per second. Stagger visits even on a large lake.
        for k in 0_i32..17 {
            self.cursor.set((self.cursor.get() + 79) % 289);
            let dx: i32 = self.cursor.get() % 17 - 8;
            let dz: i32 = self.cursor.get() / 17 - 8;
            let x: i32 = cx + dx;
            let z: i32 = cz + dz;
            {
                let mut y: i32 = max(0, cy - 5);
                while y <= min(Blocks::H - 2, cy + 4) {
                    if g.world.peek().id(x, y, z) == Blocks::LAVA && g.world.peek().id(x, y + 1, z) == Blocks::AIR && self.rng.next_double() < 1. / (1.
                        + 0.08 * (dx * dx + dz * dz) as f64) {
                        self.bubble(&g.fx, x as f64 + 0.2 + self.rng.next_double() * 0.6, y as f64 + 0.83, z as f64 + 0.2 + self.rng.next_double() * 0.6);
                        break;
                    }
                    y += 1;
                }
            }
            if dx.abs() > 4 || dz.abs() > 4 { continue; }
            {
                let mut y: i32 = max(1, cy + 1);
                'l2: while y <= min(Blocks::H - 2, cy + 6) {
                    'c1: {
                        if g.world.peek().id(x, y, z) == Blocks::AIR { break 'c1; }
                        let id: i32 = FluidEffects::seep(g.world.peek(), x, y, z);
                        if id != Blocks::AIR && g.world.peek().id(x, y - 1, z) == Blocks::AIR && (dx * dx + dz * dz <= 10 || self.rng.next_double() < 0.45) {
                            let hot: bool = id == Blocks::LAVA;
                            let px: f64 = x as f64 + 0.2 + self.rng.next_double() * 0.6;
                            let pz: f64 = z as f64 + 0.2 + self.rng.next_double() * 0.6;
                            let tint: i32 = if hot { 0xffff7122_u32 as i32 } else { 0xff4ccfff_u32 as i32 };
                            let drop: i32 = Fx::DROP;
                            g.fx.add(drop, px, y as f64 - 0.09, pz, 0., -0.07, 0., 0.23, 1.14, tint, if hot { 3.4 } else { 1.55 },
                                (if hot { 7 } else { 12 }) as f64, 0.);
                            g.fx.add(drop, px, y as f64 - 0.06, pz, 0., 0., 0., 0.13, 0.6, tint, if hot { 2.6 } else { 1.3 }, 0.9, 0.);
                        }
                        break 'l2;
                    }
                    y += 1;
                }
            }
        }
    }
    pub fn bubble(&self, fx: &Ref<Fx>, x: f64, y: f64, z: f64) {
        fx.floor(&s!("Rain Ring"), x, y + 0.017, z, 0.49, 0., 0.44, 0xffffa23e_u32 as i32, 1.8);
        let count: i32 = 2 + self.rng.next_int_below(4);
        for j in 0..count {
            let angle: f64 = self.rng.next_double() * 6.283;
            let vel: f64 = 0.18 + self.rng.next_double() * 0.85;
            let up: f64 = 1.2 + self.rng.next_double() * 2.35;
            fx.add(Fx::SPARK, x, y, z, vel * angle.cos(), up, vel * angle.sin(), 0.075 + 0.09 * self.rng.next_double(), up * 0.2,
                if j == 0 { 0xffffe594_u32 as i32 } else { 0xffff7320_u32 as i32 }, 2.7, 9.8, 0.15);
        }
        fx.add(Fx::PUFF, x, y + 0.12, z, 0.05, 0.48, 0., 0.19, 1.24, 0x66483936, 0.08, 0., 0.25);
    }
}

