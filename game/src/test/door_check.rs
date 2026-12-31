#[allow(unused_imports)]
use crate::prelude::*;

/// Exercise actual hinged doors and Mover collision in the loaded test world.
pub struct DoorCheck;
#[allow(dead_code)]
impl DoorCheck {
    pub fn run(g: &Ref<Game>) {
        let m: Ref<Mover> = g.player.peek().a.m.clone();
        let x: i32 = m.x().floor() as i32;
        let y: i32 = m.y().floor() as i32 + 4;
        let z: i32 = m.z().floor() as i32;
        let ox: f64 = m.x();
        let oy: f64 = m.y();
        let oz: f64 = m.z();
        let height: f64 = m.h();
        let width: f64 = m.w();
        {
            let end = attempt(|| -> Flow<()> {
                m.set_h(1.96);
                for side in 0_i32..4 {
                    let dx: i32 = if side < 2 { side * 2 - 1 } else { 0 };
                    let dz: i32 = if side >= 2 { side * 2 - 5 } else { 0 };
                    let v: i32 = Blocks::DOOR | Blocks::PLACED | side << 8;
                    g.world.get().begin();
                    for i in -2..=2 {
                        for j in -2..=2 {
                            for h in -1..=2 {
                                let wall: bool = if dx != 0 { j != 0 } else { i != 0 };
                                g.world.get().set(x + i, y + h, z + j, if wall || h == -1 || h == 2 { Blocks::COBBLE | Blocks::PLACED } else { Blocks::AIR },
                                    0);
                            }
                        }
                    }
                    g.world.get().set(x, y, z, v, 0);
                    g.world.get().set(x, y + 1, z, v | 2048, 0);
                    g.world.get().end();
                    for half in 0_i32..2 {
                        // At the hinge-side jamb, still clear of the closed panel.
                        m.set_x(x as f64 + 0.5 + dz as f64 * 0.18);
                        m.set_z(z as f64 + 0.5 + dx as f64 * 0.18);
                        m.set_y(y as f64 + 0.0001);
                        DoorCheck::check(m.free_3(m.x(), m.y(), m.z()), side, &s!("starting position"));
                        g.harvest.door(x, y + half, z);
                        DoorCheck::check(g.world.peek().get(x, y, z) == v | 1024 && g.world.peek().get(x, y + 1, z) == v | 3072, side, &s!("both halves open"));
                        DoorCheck::check(m.free_3(m.x(), m.y(), m.z()), side, &s!("opening leaves room"));
                        for step in 0..24 {
                            m.set_vx((dx * 3) as f64);
                            m.set_vz((dz * 3) as f64);
                            m.move_(1_f64 / 60., 24., 45.);
                        }
                        DoorCheck::check((m.x() - x as f64 - 0.5) * dx as f64 + (m.z() - z as f64 - 0.5) * dz as f64 > 1. && (m.y() - y as f64).abs() < 0.01,
                            side, &s!("walk through"));
                        m.set_x(x as f64 + 0.5 + dx as f64 * 0.18);
                        m.set_z(z as f64 + 0.5 + dz as f64 * 0.18);
                        g.harvest.door(x, y + 1 - half, z);
                        DoorCheck::check(m.free_3(m.x(), m.y(), m.z()) && g.world.peek().get(x, y, z) == v && g.world.peek().get(x, y + 1, z) == v | 2048,
                            side, &s!("close safely"));
                        DoorCheck::check(!m.free_3(x as f64 + 0.5 + dx as f64 * 0.4, m.y(), z as f64 + 0.5 + dz as f64 * 0.4), side,
                            &s!("closed door blocks passage"));
                    }
                    m.set_x(x as f64 + 0.5);
                    m.set_z(z as f64 + 0.5);
                    g.harvest.door(x, y, z);
                    DoorCheck::check(m.x() == x as f64 + 0.5 && m.z() == z as f64 + 0.5, side, &s!("centered actor stays put"));
                    g.harvest.door(x, y, z);
                    // A wider body can stand behind this door but cannot share the opening.
                    m.set_w(0.44);
                    m.set_x(x as f64 + 0.5 - dx as f64 * 0.13);
                    m.set_z(z as f64 + 0.5 - dz as f64 * 0.13);
                    DoorCheck::check(m.free_3(m.x(), m.y(), m.z()), side, &s!("wide actor fits before opening"));
                    g.harvest.door(x, y, z);
                    DoorCheck::check(g.world.peek().get(x, y, z) == v && g.world.peek().get(x, y + 1, z) == v | 2048 && m.free_3(m.x(), m.y(), m.z()), side,
                        &s!("blocked swing stays shut"));
                    m.set_w(width);
                }
                #[allow(unreachable_code)] Flow::On
            });
            m.set_h(height);
            m.set_w(width);
            m.set_x(ox);
            m.set_y(oy);
            m.set_z(oz);
            m.set_vx(m.set_vy(m.set_vz(0.)));
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
    }
    pub fn check(ok: bool, side: i32, step: &Str) {
        if !ok { Ex::text(ExKind::Error, &cat!(cat!("Door side ", side, " failed at ", step))).throw(); }
    }
}

