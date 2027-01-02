//! Static subset of Bodies.Mesh with shared GPU geometry and near/far instance lists.
use glam::Vec3;
use std::{collections::BTreeMap, io::{self, BufReader, Read}};
use wgpu::{util::DeviceExt, *};

struct Model {
    vertices: Buffer,
    indices: Buffer,
    count: u32,
    instances: Vec<[u32; 5]>,
    staged: Vec<[u32; 5]>,
    buffer: Buffer,
}
pub struct Furniture {
    models: BTreeMap<(u32, bool), Model>,
    pub color: TextureView,
    pub surface: TextureView,
}
fn word(r: &mut impl Read) -> u32 {
    let mut bytes = [0; 4];
    r.read_exact(&mut bytes).unwrap();
    u32::from_be_bytes(bytes)
}
// HPO1 stores mesh words big-endian. Bulk read avoids one IO call per word.
fn read_words(r: &mut impl Read, n: usize) -> io::Result<Vec<u32>> {
    let mut words = vec![0u32; n];
    r.read_exact(bytemuck::cast_slice_mut(&mut words))?;
    for word in &mut words { *word = u32::from_be(*word); }
    Ok(words)
}
fn mesh_words(nv: u32, ni: u32, remaining: u64, max_buffer: u64) -> io::Result<(usize,usize,u64)> {
    let vertices = u64::from(nv)*6;
    let indices = u64::from(ni);
    let bytes = (vertices+indices)*4;
    if bytes > remaining || vertices*4 > max_buffer || indices*4 > max_buffer
        || !ni.is_multiple_of(3) || (nv == 0 && ni != 0) {
        return Err(io::Error::new(io::ErrorKind::InvalidData,"invalid furniture mesh size"));
    }
    let vertex_words = usize::try_from(vertices).map_err(|_| io::ErrorKind::InvalidData)?;
    let index_words = usize::try_from(indices).map_err(|_| io::ErrorKind::InvalidData)?;
    Ok((vertex_words,index_words,bytes))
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
        let file = std::fs::File::open(
            crate::paths::root().join("target/furniture.hp1"),
        ).expect("Run hp.Furnish");
        let length = file.metadata().expect("Furniture file metadata").len();
        let mut r = BufReader::new(file);
        assert_eq!(word(&mut r), u32::from_be_bytes(*b"HPO1"));
        let count = word(&mut r);
        let layers = word(&mut r);
        assert!((1..=256).contains(&count) && layers > 0 && layers <= device.limits().max_texture_array_layers, "Invalid furniture pack header");
        let atlas_bytes = u64::from(layers) * (4096u64*4096 + 2048u64*2048)*4;
        let mut mesh_remaining = length.checked_sub(12 + atlas_bytes).expect("Truncated furniture textures");
        let mut models = BTreeMap::new();
        for _ in 0..count {
            mesh_remaining = mesh_remaining.checked_sub(4).expect("Missing furniture model ID");
            let id = word(&mut r);
            assert!((1..=255).contains(&id) && !models.contains_key(&(id,true)), "Invalid or duplicate furniture ID");
            for near in [true, false] {
                mesh_remaining = mesh_remaining.checked_sub(8).expect("Truncated furniture mesh header");
                let nv = word(&mut r);
                let ni = word(&mut r);
                let (vertex_words,index_words,bytes) = mesh_words(nv, ni, mesh_remaining, device.limits().max_buffer_size)
                    .expect("Invalid furniture mesh size");
                mesh_remaining -= bytes;
                let vertices = read_words(&mut r, vertex_words).expect("Truncated furniture vertices");
                let indices = read_words(&mut r, index_words).expect("Truncated furniture indices");
                assert!(vertices.as_chunks::<6>().0.iter().all(|v| v[..3].iter().all(|&p| f32::from_bits(p).is_finite()) && v[5] < layers), "Invalid furniture vertex or texture layer");
                assert!(indices.iter().all(|&i| i < nv), "Invalid furniture index");
                let make = |data: &[u32], usage| device.create_buffer_init(&util::BufferInitDescriptor {
                    label: None,
                    contents: bytemuck::cast_slice(if data.is_empty() { &[0] } else { data }),
                    usage,
                });
                let vertices = make(&vertices, BufferUsages::VERTEX);
                let indices = make(&indices, BufferUsages::INDEX);
                models.insert(
                    (id, near),
                    Model {
                        vertices,
                        indices,
                        count: ni,
                        instances: Vec::new(),
                        staged: Vec::new(),
                        buffer: allocate(device, 16),
                    },
                );
            }
        }
        assert_eq!(mesh_remaining,0,"Furniture geometry length does not match texture boundary");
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
        // Read one atlas image at a time. Peak source staging is 64 MiB
        // rather than all color/surface layers combined.
        let mut scratch = vec![0u8;4096*4096*4];
        for layer in 0..layers {
            for tex in [&color, &surface] {
                let n = tex.width();
                let bytes = &mut scratch[..(n*n*4) as usize];
                r.read_exact(bytes).expect("Truncated furniture texture");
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
        assert_eq!(r.read(&mut [0u8;1]).expect("Furniture trailing data check"), 0);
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
            m.staged.clear()
        }
        for chunk in chunks {
            for &[id, x, y, z, turn, light] in chunk.as_chunks::<6>().0 {
                let p = Vec3::from([x, y, z].map(f32::from_bits));
                let near = eye.distance_squared(p) < 225.;
                self.models
                    .get_mut(&(id, near))
                    .expect("Rebake furniture")
                    .staged
                    .push([x, y, z, turn, light]);
            }
        }
        for m in self.models.values_mut() {
            // The exact eye-dependent LOD decision still runs, but unchanged
            // instance lists do not trigger a GPU transfer. Retain both CPU
            // allocations for reuse; empty lists must also replace old state.
            if m.staged == m.instances { continue; }
            if !m.staged.is_empty() {
                if m.buffer.size() < m.staged.len() as u64 * 20 {
                    m.buffer = allocate(device, m.staged.len().next_power_of_two());
                }
                queue.write_buffer(&m.buffer, 0, bytemuck::cast_slice(&m.staged));
            }
            std::mem::swap(&mut m.instances, &mut m.staged);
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

#[test]
fn furniture_mesh_word_order() {
    let bytes = [0x01,0x02,0x03,0x04,0xff,0,0,0x80];
    assert_eq!(read_words(&mut &bytes[..], 2).unwrap(), vec![0x01020304,0xff000080]);
    assert!(read_words(&mut &bytes[..7], 2).is_err());
}

#[test]
fn furniture_mesh_byte_budget_is_cumulative() {
    assert_eq!(mesh_words(3,3,84,100).unwrap(),(18,3,84));
    assert!(mesh_words(3,3,83,100).is_err());
    assert!(mesh_words(3,3,84,71).is_err());
    assert!(mesh_words(0,3,12,100).is_err());
    assert!(mesh_words(3,2,80,100).is_err());
    assert!(mesh_words(u32::MAX,u32::MAX,84,100).is_err());
}
