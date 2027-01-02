use wgpu::*;
use crate::cloud_extent::{CloudExtent, MARCH_CAP, RESOLVE_CAP, SHADOW_SIZE, WEATHER_BYTES};
use std::{io::{self, Read}, path::Path};

pub(crate) fn check_weather_pack(path: &Path) -> io::Result<()> {
    if std::fs::metadata(path)?.len() != WEATHER_BYTES as u64 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Unexpected weather pack size; rerun preparation"));
    }
    Ok(())
}
fn read_weather_pack(path: &Path) -> io::Result<Vec<u8>> {
    check_weather_pack(path)?;
    let mut data = Vec::with_capacity(WEATHER_BYTES);
    std::fs::File::open(path)?.take(WEATHER_BYTES as u64 + 1).read_to_end(&mut data)?;
    if data.len() != WEATHER_BYTES {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Weather pack changed during load"));
    }
    Ok(data)
}
#[allow(dead_code)]
#[path = "noise.rs"]
mod noise;

fn n2(noise: &noise::Noise, x: f64, y: f64) -> f64 {
    noise.n2(x,y)
}
pub struct Clouds {
    pub frame: u32,
    pub prev: glam::Mat4,
    previous_eye: Option<glam::Vec3>,
    resolve: ComputePipeline,
    second: BindGroup,
    history: Texture,
    result: Texture,
    pub light: TextureView,
    pub sky: TextureView,
    pub paint: TextureView,
    pipe: ComputePipeline,
    group: BindGroup,
    noise: noise::Noise,
}
impl Clouds {
    pub fn new(d: &Device, q: &Queue, camera: &Buffer, sampler: &Sampler) -> Self {
        let data = read_weather_pack(&crate::paths::root().join("target/clouds.hp1"))
        .expect("Run hp.WeatherMaps");
        let (old_red, mut bytes) = data.split_at(crate::paint_pack::RED_BYTES);
        let paint = crate::paint_pack::load(&crate::paths::root().join("target/paint.hp1")).expect("Run hp.WaterPaint");
        assert!(crate::paint_pack::red_matches(&paint, old_red), "Paint and weather packs disagree; rerun native preparation");
        let mut paint_bytes = &paint[4..];
        let texture = |bytes: &mut &[u8], n: u32, depth: u32, levels: u32, format: TextureFormat, bpp: u32| {
            let size = Extent3d {
                width: n,
                height: n,
                depth_or_array_layers: depth,
            };
            let tex = d.create_texture(&TextureDescriptor {
                label: None,
                size,
                mip_level_count: levels,
                sample_count: 1,
                dimension: if depth > 1 {
                    TextureDimension::D3
                } else {
                    TextureDimension::D2
                },
                format,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
            });
            for i in 0..levels {
                let n = n >> i;
                let (src, rest) = (*bytes).split_at((n * n * depth * bpp) as usize);
                *bytes = rest;
                q.write_texture(
                    TexelCopyTextureInfo {
                        texture: &tex,
                        mip_level: i,
                        origin: Origin3d::ZERO,
                        aspect: TextureAspect::All,
                    },
                    src,
                    TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(n * bpp),
                        rows_per_image: Some(n),
                    },
                    Extent3d {
                        width: n,
                        height: n,
                        ..size
                    },
                );
            }
            tex.create_view(&Default::default())
        };
        let map = texture(&mut paint_bytes, 512, 1, 10, TextureFormat::Rgba8Unorm, 4);
        let volume = texture(&mut bytes, 64, 64, 1, TextureFormat::Rg8Unorm, 2);
        assert!(bytes.is_empty() && paint_bytes.is_empty());
        let out = |w, h| {
            d.create_texture(&TextureDescriptor {
                label: None,
                size: Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba16Float,
                usage: TextureUsages::TEXTURE_BINDING
                    | TextureUsages::STORAGE_BINDING
                    | TextureUsages::COPY_SRC
                    | TextureUsages::COPY_DST,
                view_formats: &[],
            })
        };
        let low = out(MARCH_CAP[0], MARCH_CAP[1]).create_view(&Default::default());
        let light = out(SHADOW_SIZE, SHADOW_SIZE).create_view(&Default::default());
        let history = out(RESOLVE_CAP[0], RESOLVE_CAP[1]);
        let previous = history.create_view(&Default::default());
        let result = out(RESOLVE_CAP[0], RESOLVE_CAP[1]);
        let sky = result.create_view(&Default::default());
        let module = d.create_shader_module(include_wgsl!("clouds.wgsl"));
        let pipe = d.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some("Hollowpeak clouds"),
            layout: None,
            module: &module,
            entry_point: Some("march"),
            compilation_options: Default::default(),
            cache: None,
        });
        let entries = [
            camera.as_entire_binding(),
            BindingResource::Sampler(sampler),
            BindingResource::TextureView(&map),
            BindingResource::TextureView(&volume),
            BindingResource::TextureView(&low),
            BindingResource::TextureView(&light),
        ];
        let entries: Vec<_> = entries
            .into_iter()
            .enumerate()
            .map(|(i, resource)| BindGroupEntry {
                binding: i as u32,
                resource,
            })
            .collect();
        let group = d.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipe.get_bind_group_layout(0),
            entries: &entries,
        });
        let resolve = d.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some("Cloud history"),
            layout: None,
            module: &module,
            entry_point: Some("resolve"),
            compilation_options: Default::default(),
            cache: None,
        });
        let second = d.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &resolve.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: camera.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(sampler),
                },
                BindGroupEntry {
                    binding: 6,
                    resource: BindingResource::TextureView(&low),
                },
                BindGroupEntry {
                    binding: 7,
                    resource: BindingResource::TextureView(&previous),
                },
                BindGroupEntry {
                    binding: 8,
                    resource: BindingResource::TextureView(&sky),
                },
            ],
        });
        Self {
            frame: 0,
            prev: glam::Mat4::ZERO,
            previous_eye: None,
            resolve,
            second,
            history,
            result,
            paint: map,
            sky,
            light,
            pipe,
            group,
            noise: noise::Noise::new(5),
        }
    }
    pub fn seed(&mut self, seed: i32) {
        self.noise = noise::Noise::new(seed);
        self.prev = glam::Mat4::ZERO;
        self.previous_eye = None;
        self.frame = 0
    }
    // Large camera cuts invalidate temporal history instead of smearing the
    // old sky into a new location. Small continuous motion still reprojects.
    pub fn previous_view(&self, eye: glam::Vec3) -> glam::Mat4 {
        if self.previous_eye.is_some_and(|p| p.distance_squared(eye) <= 64. * 64.) {
            self.prev
        } else {
            glam::Mat4::ZERO
        }
    }
    pub fn record_view(&mut self, eye: glam::Vec3, vp: glam::Mat4) {
        self.previous_eye = Some(eye);
        self.prev = vp;
        self.frame = self.frame.wrapping_add(1);
    }
    pub fn cover(&self, days: f64) -> f32 {
        (0.45 + n2(&self.noise, days * 2.3, 17.3) * 0.45).clamp(0.08, 0.88) as f32
    }
    pub fn render(&self, e: &mut CommandEncoder, width: u32, height: u32) {
        let extent = CloudExtent::new(width, height);
        let [mx, my] = extent.march_groups();
        let [rx, ry] = extent.resolve_groups();
        let mut pass = e.begin_compute_pass(&Default::default());
        pass.set_pipeline(&self.pipe);
        pass.set_bind_group(0, &self.group, &[]);
        pass.dispatch_workgroups(mx, my, 1);
        drop(pass);
        let [width, height] = extent.resolved;
        let mut pass = e.begin_compute_pass(&Default::default());
        pass.set_pipeline(&self.resolve);
        pass.set_bind_group(0, &self.second, &[]);
        pass.dispatch_workgroups(rx, ry, 1);
        drop(pass);
        e.copy_texture_to_texture(
            self.result.as_image_copy(),
            self.history.as_image_copy(),
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }
}
#[test]
fn weather_java() {
    for (seed, want) in [
        (5, 0.5748635184845768),
        (1337, -0.5363397111581202),
        (-37, -0.6331754114465967),
    ] {
        assert!((n2(&noise::Noise::new(seed), 0.32 * 2.3, 17.3) - want).abs() < 1e-14);
    }
}
