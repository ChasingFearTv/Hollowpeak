//! Static subset of Bodies.Mesh with shared GPU geometry and near/far instance lists.
use glam::Vec3;
use std::{collections::BTreeMap, io::Read};
use wgpu::{util::DeviceExt, *};

struct Model {
    vertices: Buffer,
    indices: Buffer,
    count: u32,
    instances: Vec<[u32; 5]>,
    buffer: Buffer,
}
pub struct Furniture {
    models: BTreeMap<(u32, bool), Model>,
    pub color: TextureView,
    pub surface: TextureView,
}
fn word(r: &mut &[u8]) -> u32 {
    let mut bytes = [0; 4];
    r.read_exact(&mut bytes).unwrap();
    u32::from_be_bytes(bytes)
}
fn allocate(d: &Device, n: usize) -> Buffer {
    d.create_buffer(&BufferDescriptor {
        label: None,
        size: n as u64 * 20,
        mapped_at_creation: false,
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
    })
}
impl Furniture {
    pub fn load(device: &Device, queue: &Queue) -> Self {
        let data = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/furniture.hp1"),
        )
        .expect("Run hp.Furnish");
        let mut r = &data[..];
        assert_eq!(word(&mut r), u32::from_be_bytes(*b"HPO1"));
        let count = word(&mut r);
        let layers = word(&mut r);
        let mut models = BTreeMap::new();
        for _ in 0..count {
            let id = word(&mut r);
            for near in [true, false] {
                let nv = word(&mut r);
                let ni = word(&mut r);
                let mut read = |n, usage| {
                    let data: Vec<_> = (0..n).map(|_| word(&mut r)).collect();
                    device.create_buffer_init(&util::BufferInitDescriptor {
                        label: None,
                        contents: bytemuck::cast_slice(&data),
                        usage,
                    })
                };
                let vertices = read(nv * 6, BufferUsages::VERTEX);
                let indices = read(ni, BufferUsages::INDEX);
                models.insert(
                    (id, near),
                    Model {
                        vertices,
                        indices,
                        count: ni,
                        instances: Vec::new(),
                        buffer: allocate(device, 16),
                    },
                );
            }
        }
        let sheet = |size, format| {
            device.create_texture(&TextureDescriptor {
                label: Some("Models"),
                size: Extent3d {
                    width: size,
                    height: size,
                    depth_or_array_layers: layers,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
            })
        };
        let color = sheet(4096, TextureFormat::Rgba8UnormSrgb);
        let surface = sheet(2048, TextureFormat::Rgba8Unorm);
        for layer in 0..layers {
            for tex in [&color, &surface] {
                let n = tex.width();
                let (bytes, rest) = r.split_at((n * n * 4) as usize);
                r = rest;
                queue.write_texture(
                    TexelCopyTextureInfo {
                        texture: tex,
                        mip_level: 0,
                        origin: Origin3d {
                            x: 0,
                            y: 0,
                            z: layer,
                        },
                        aspect: TextureAspect::All,
                    },
                    bytes,
                    TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(n * 4),
                        rows_per_image: None,
                    },
                    Extent3d {
                        width: n,
                        height: n,
                        depth_or_array_layers: 1,
                    },
                );
            }
            queue.submit([]);
            let _ = device.poll(Maintain::Wait);
        }
        assert!(r.is_empty());
        let view = TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2Array),
            ..Default::default()
        };
        Self {
            models,
            color: color.create_view(&view),
            surface: surface.create_view(&view),
        }
    }
    pub fn prepare<'a>(
        &mut self,
        device: &Device,
        queue: &Queue,
        eye: Vec3,
        chunks: impl Iterator<Item = &'a [u32]>,
    ) {
        for m in self.models.values_mut() {
            m.instances.clear()
        }
        for chunk in chunks {
            for &[id, x, y, z, turn, light] in chunk.as_chunks::<6>().0 {
                let p = Vec3::from([x, y, z].map(f32::from_bits));
                let near = eye.distance_squared(p) < 225.;
                self.models
                    .get_mut(&(id, near))
                    .expect("Rebake furniture")
                    .instances
                    .push([x, y, z, turn, light]);
            }
        }
        for m in self.models.values_mut().filter(|m| !m.instances.is_empty()) {
            if m.buffer.size() < m.instances.len() as u64 * 20 {
                m.buffer = allocate(device, m.instances.len().next_power_of_two())
            }
            queue.write_buffer(&m.buffer, 0, bytemuck::cast_slice(&m.instances));
        }
    }
    pub fn draw(&self, pass: &mut RenderPass<'_>) {
        for m in self.models.values().filter(|m| !m.instances.is_empty()) {
            pass.set_vertex_buffer(0, m.vertices.slice(..));
            pass.set_vertex_buffer(1, m.buffer.slice(..));
            pass.set_index_buffer(m.indices.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(0..m.count, 0, 0..m.instances.len() as u32);
        }
    }
}
