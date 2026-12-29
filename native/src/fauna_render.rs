//! Read-only view of authoritative actor state and Vulkan rendering resources.
use crate::actor_pack::batches;
use super::{Fauna, HeroMotion, Kind, MAX, ROWS, blend_angle, blend_cycle};
use glam::Vec3;
use wgpu::{util::DeviceExt, *};
struct Mesh {
    v: Buffer,
    i: Buffer,
    count: u32,
}
struct RenderKind {
    mesh: [Mesh; 2],
    bones: usize,
    clips: [(f32, Vec<f32>); 10],
}
/// Camera and appearance inputs for one render submission. Simulation is
/// supplied separately as an immutable reference.
pub struct ActorView {
    pub eye: Vec3,
    pub player: Vec3,
    pub direction: Vec3,
    pub look: [u8; 4],
    pub alpha: f32,
    pub wear: [u16; 6],
    pub hide_mask: u16,
}
pub struct FaunaRenderer {
    hero: Hero,
    kinds: Vec<RenderKind>,
    pub palette: Buffer,
    rows: Vec<[f32; 4]>,
    // Sorted by mesh identity; contiguous palette slots can be instanced.
    visible: Vec<(usize, usize, usize)>,
}
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::fs::File;
fn integer(f: &mut BufReader<File>) -> u32 {
    let mut bytes = [0; 4];
    f.read_exact(&mut bytes).expect("Actor pack changed after validation");
    u32::from_be_bytes(bytes)
}
fn scalar(f: &mut BufReader<File>) -> f32 { f32::from_bits(integer(f)) }
fn read_mesh(d: &Device, f: &mut BufReader<File>) -> Mesh {
    let vertices = integer(f);
    let count = integer(f);
    let mut buffer = |len: u32, usage| {
        // Stream exactly one GPU buffer into CPU memory; convert in place.
        let mut words = vec![0u32; len as usize];
        f.read_exact(bytemuck::cast_slice_mut(&mut words)).expect("Actor pack changed after validation");
        for word in &mut words { *word = u32::from_be(*word); }
        d.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Cast"), contents: bytemuck::cast_slice(&words), usage,
        })
    };
    Mesh { v: buffer(vertices * 7, BufferUsages::VERTEX), i: buffer(count, BufferUsages::INDEX), count }
}
fn read_clips<const N: usize>(f: &mut BufReader<File>, bones: usize) -> [(f32, Vec<f32>); N] {
    std::array::from_fn(|_| {
        let cycle = scalar(f);
        let mut values = vec![0f32; bones * 12 * 32];
        f.read_exact(bytemuck::cast_slice_mut(&mut values)).expect("Actor pack changed after validation");
        for value in &mut values { *value = f32::from_bits(u32::from_be(value.to_bits())); }
        (cycle, values)
    })
}
impl FaunaRenderer {
    pub fn load(d: &Device) -> (Self, Fauna) {
        let path = crate::paths::root().join("target/animals.hp1");
        let hero_path = crate::paths::root().join("target/hero.hp1");
        let (mut r, hero_file) = crate::actor_pack::validate_files(&path, &hero_path, d.limits().max_buffer_size)
            .unwrap_or_else(|e| panic!("Invalid prepared actor assets: {e}; rebuild with native/prepare.ps1"));
        assert_eq!(integer(&mut r), u32::from_be_bytes(*b"HPA2"));
        let (kinds, render_kinds): (Vec<_>, Vec<_>) = (0..integer(&mut r))
            .map(|_| {
                let _ordinal = integer(&mut r);
                let len = integer(&mut r) as usize;
                let mut name = vec![0; len];
                r.read_exact(&mut name).unwrap();
                let name = String::from_utf8(name).unwrap();
                let [hp, walk, run, damage, w, h] = std::array::from_fn(|_| scalar(&mut r));
                let drops = (0..integer(&mut r) / 4)
                    .map(|_| std::array::from_fn(|_| integer(&mut r)))
                    .collect();
                let herd = std::array::from_fn(|_| integer(&mut r));
                let mesh = std::array::from_fn(|_| read_mesh(d, &mut r));
                let bones = integer(&mut r) as usize;
                let blow = std::array::from_fn(|_| scalar(&mut r));
                let clips = read_clips::<10>(&mut r, bones);
                let cycles = std::array::from_fn(|i| clips[i].0);
                (Kind { name, hp, walk, run, damage, w, h, drops, herd, blow, cycles }, RenderKind { mesh, bones, clips })
            })
            .unzip();
        let table = (0..768)
            .map(|_| (0..integer(&mut r)).map(|_| integer(&mut r) as usize).collect())
            .collect();
        let palette = d.create_buffer(&BufferDescriptor {
            label: Some("Quad palettes"),
            size: ((MAX + 1) * ROWS * 16) as u64,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let hero = Hero::load(d, hero_file);
        let cycles = std::array::from_fn(|body| std::array::from_fn(|clip| hero.outfits[body].clips[clip].0));
        let simulation = Fauna {
            hero: HeroMotion::new(cycles), kinds, table, actors: Vec::with_capacity(MAX),
            rng: 0, spawn: 0., swing: 0., pending: None,
        };
        (Self {
            hero, kinds: render_kinds, palette,
            rows: vec![[0.; 4]; (MAX + 1) * ROWS],
            visible: Vec::with_capacity(MAX),
        }, simulation)
    }
    pub fn prepare(&mut self, q: &Queue, simulation: &Fauna, view: ActorView) {
        let ActorView { eye, player, direction: dir, look, alpha, wear, hide_mask } = view;
        self.hero.show = eye.distance_squared(player) > 0.64;
        if self.hero.show {
            let o = MAX * ROWS;
            self.hero.prepare(&mut self.rows[o..], look, player, dir, alpha, &simulation.hero);
            let appearance = (self.hero.body, wear);
            self.rows[o + ROWS - 1][0] = hide_mask as f32;
            if self.hero.appearance != Some(appearance) {
                self.hero.worn = wear;
                let offsets = &self.hero.outfits[self.hero.body].offsets;
                for id in wear {
                    if let Some(&pos) = offsets.get(&id) {
                        let key = id + self.hero.body as u16 * 512;
                        let file = &mut self.hero.file;
                        let device = &self.hero.device;
                        self.hero.gear.entry(key).or_insert_with(|| {
                            file.seek(SeekFrom::Start(pos)).unwrap();
                            read_mesh(device, file)
                        });
                    }
                }
                // Old body keys can be lower than the new body's offset. Use
                // checked subtraction rather than underflow on a rig change.
                let offset = self.hero.body as u16 * 512;
                self.hero.gear.retain(|key, _| key.checked_sub(offset).is_some_and(|id| wear.contains(&id)));
                self.hero.appearance = Some(appearance);
            }
            q.write_buffer(
                &self.palette,
                (o * 16) as u64,
                bytemuck::cast_slice(&self.rows[o..]),
            );
        }
        self.visible.clear();
        for (index, a) in simulation.actors.iter().enumerate() {
            let position = a.previous.lerp(a.p, alpha);
            let d = eye.distance_squared(position);
            if d <= 96. * 96. {
                self.visible.push((a.kind, usize::from(d > 225.), index));
            }
        }
        self.visible.sort_unstable();
        for (slot, &(kind, _, index)) in self.visible.iter().enumerate() {
            let a = &simulation.actors[index];
            let position = a.previous.lerp(a.p, alpha);
            let k = &self.kinds[kind];
            let o = slot * ROWS;
            self.rows[o] = position.extend(a.hurt * 4.).to_array();
            let yaw = blend_angle(a.previous_yaw, a.yaw, alpha);
            self.rows[o + 1] = [yaw.sin(), yaw.cos(), 0., 0.];
            let attack = a.age < 1.;
            let phase = if attack {
                let age = if a.previous_action == a.action && a.previous_age <= a.age && a.previous_age < 1. {
                    a.previous_age + (a.age - a.previous_age) * alpha
                } else { a.age };
                age * 31.
            } else if a.previous_gait == a.gait {
                blend_cycle(a.previous_phase, a.phase, alpha) * 32.
            } else { a.phase * 32. };
            let t = phase.fract();
            let i = phase as usize % 32;
            let v = &k.clips[if attack { 4 + a.action } else { a.gait }].1;
            let n = k.bones * 12;
            for j in 0..n {
                let x = v[i * n + j];
                self.rows[o + 2 + j / 4][j % 4] = x + (v[((i + 1) % 32) * n + j] - x) * t;
            }
        }
        if !self.visible.is_empty() {
            q.write_buffer(
                &self.palette,
                0,
                bytemuck::cast_slice(&self.rows[..self.visible.len() * ROWS]),
            );
        }
    }
    pub fn counts(&self) -> (usize, usize) {
        (self.visible.len(), batches(&self.visible).count())
    }
    pub fn draw(&self, pass: &mut RenderPass<'_>) {
        if self.hero.show {
            let parts = &self.hero.outfits[self.hero.body].parts;
            let gear = self.hero.worn[..5]
                .iter()
                .enumerate()
                .filter_map(|(i, &id)| {
                    if id == 0 {
                        None
                    } else if id.checked_sub(40000).is_some_and(|n| n % 64 == 63) {
                        i.checked_sub(1).and_then(|i| parts.get(i))
                    } else {
                        self.hero.gear.get(&(id + self.hero.body as u16 * 512))
                    }
                });
            for m in parts[4..6]
                .iter()
                .chain(std::iter::once(&parts[6 + self.hero.hair]))
                .chain(gear)
            {
                if m.count == 0 {
                    continue;
                }
                pass.set_vertex_buffer(0, m.v.slice(..));
                pass.set_index_buffer(m.i.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(0..m.count, 0, MAX as u32..MAX as u32 + 1);
            }
        }
        for (kind, lod, range) in batches(&self.visible) {
            let m = &self.kinds[kind].mesh[lod];
            if m.count == 0 { continue; }
            pass.set_vertex_buffer(0, m.v.slice(..));
            pass.set_index_buffer(m.i.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(0..m.count, 0, range);
        }
    }
}

struct Outfit {
    offsets: std::collections::HashMap<u16, u64>,
    parts: Vec<Mesh>,
    clips: [(f32, Vec<f32>); 5],
    bones: usize,
}
struct Hero {
    file: std::io::BufReader<std::fs::File>,
    device: Device,
    worn: [u16; 6],
    gear: std::collections::HashMap<u16, Mesh>,
    outfits: [Outfit; 2],
    colors: [Vec<u32>; 2],
    appearance: Option<(usize, [u16; 6])>,
    show: bool,
    body: usize,
    hair: usize,
}
impl Hero {
    fn load(d: &Device, mut file: BufReader<File>) -> Self {
        assert_eq!(integer(&mut file), u32::from_be_bytes(*b"HPH2"));
        let colors = std::array::from_fn(|_| {
            (0..integer(&mut file))
                .map(|_| integer(&mut file))
                .collect()
        });
        let outfits = std::array::from_fn(|_| {
            let parts = (0..21).map(|_| read_mesh(d, &mut file)).collect();
            let mut offsets = std::collections::HashMap::new();
            loop {
                let id = integer(&mut file);
                if id == 0 {
                    break;
                }
                offsets.insert(id as u16, file.stream_position().unwrap());
                let vertices = integer(&mut file);
                let indices = integer(&mut file);
                file.seek_relative(i64::from(vertices) * 28 + i64::from(indices) * 4).unwrap();
            }
            let bones = integer(&mut file) as usize;
            let clips = read_clips::<5>(&mut file, bones);
            Outfit {
                offsets,
                parts,
                clips,
                bones,
            }
        });
        Self {
            file,
            device: d.clone(),
            worn: [0; 6],
            gear: Default::default(),
            outfits,
            colors,
            appearance: None,
            show: false,
            body: 0,
            hair: 0,
        }
    }
    fn prepare(&mut self, rows: &mut [[f32; 4]], look: [u8; 4], eye: Vec3, dir: Vec3, alpha: f32, motion: &HeroMotion) {
        self.body = look[0] as usize % 2;
        self.hair = look[1] as usize % 15;
        let body = &self.outfits[self.body];
        let yaw = dir.x.atan2(dir.z);
        rows[0] = (eye - Vec3::Y * 1.7).extend(0.).to_array();
        rows[1] = [yaw.sin(), yaw.cos(), 0., 0.];
        for i in 0..2 {
            let c = &self.colors[i];
            rows[1][2 + i] = c[look[2 + i] as usize % c.len()] as f32;
        }
        let attack = motion.attack < body.clips[4].0;
        let f = if attack {
            let age = if motion.previous_attack <= motion.attack { motion.previous_attack + (motion.attack - motion.previous_attack) * alpha } else { motion.attack };
            31. * age / body.clips[4].0
        } else if motion.previous_gait == motion.gait {
            32. * blend_cycle(motion.previous_phase, motion.phase, alpha)
        } else {
            32. * motion.phase
        };
        let clip = &body.clips[if attack { 4 } else { motion.gait }].1;
        let n = body.bones * 12;
        for j in 0..n {
            let a = f as usize % 32;
            let x = clip[n * a + j];
            rows[2 + j / 4][j % 4] = x + (clip[n * ((a + 1) % 32) + j] - x) * f.fract();
        }
    }
}
