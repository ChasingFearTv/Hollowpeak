use wgpu::*;
#[allow(dead_code)]
#[path = "noise.rs"]
mod noise;

fn n2(noise: &noise::Noise, x: f64, y: f64) -> f64 {
    let f = (3f64.sqrt() - 1.) * 0.5;
    let g = (3. - 3f64.sqrt()) / 6.;
    let s = (x + y) * f;
    let i = (x + s).floor() as i32;
    let j = (y + s).floor() as i32;
    let t = (i + j) as f64 * g;
    let x = x - i as f64 + t;
    let y = y - j as f64 + t;
    let a = usize::from(x > y);
    let b = 1 - a;
    let mut n = 0.;
    for (dx, dy, shift) in [(0, 0, 0.), (a, b, g), (1, 1, 2. * g)] {
        let u = x - dx as f64 + shift;
        let v = y - dy as f64 + shift;
        let q = 0.5 - u * u - v * v;
        if q > 0. {
            let h = noise.0[(i & 255) as usize + dx + noise.0[(j & 255) as usize + dy]];
            let (sy, cx) = (h as f64 / 256. * std::f64::consts::TAU).sin_cos();
            let q = q * q;
            n += q * q * (cx * u + sy * v);
        }
    }
    n * 99.2
}
pub struct Clouds {
    pub frame: u32,
    pub prev: glam::Mat4,
    resolve: ComputePipeline,
    second: BindGroup,
    history: Texture,
    result: Texture,
    pub light: TextureView,
    pub sky: TextureView,
    pipe: ComputePipeline,
    group: BindGroup,
    noise: noise::Noise,
}
impl Clouds {
    pub fn new(d: &Device, q: &Queue, camera: &Buffer, sampler: &Sampler) -> Self {
        let data = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/clouds.hp1"),
        )
        .expect("Run hp.WeatherMaps");
        let mut bytes = data.as_slice();
        let mut texture = |n: u32, depth: u32, levels: u32, format: TextureFormat, bpp: u32| {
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
                let (src, rest) = bytes.split_at((n * n * depth * bpp) as usize);
                bytes = rest;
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
        let map = texture(512, 1, 10, TextureFormat::R8Unorm, 1);
        let volume = texture(64, 64, 1, TextureFormat::Rg8Unorm, 2);
        assert!(bytes.is_empty());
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
        let low = out(960, 540).create_view(&Default::default());
        let light = out(256, 256).create_view(&Default::default());
        let history = out(1920, 1080);
        let previous = history.create_view(&Default::default());
        let result = out(1920, 1080);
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
            resolve,
            second,
            history,
            result,
            sky,
            light,
            pipe,
            group,
            noise: noise::Noise::new(5),
        }
    }
    pub fn seed(&mut self, seed: i32) {
        self.noise = noise::Noise::new(seed)
    }
    pub fn cover(&self, days: f64) -> f32 {
        (0.45 + n2(&self.noise, days * 2.3, 17.3) * 0.45).clamp(0.08, 0.88) as f32
    }
    pub fn render(&self, e: &mut CommandEncoder, width: u32, height: u32) {
        let mut pass = e.begin_compute_pass(&Default::default());
        pass.set_pipeline(&self.pipe);
        pass.set_bind_group(0, &self.group, &[]);
        pass.dispatch_workgroups(
            width.div_ceil(32).clamp(32, 120),
            height.div_ceil(32).clamp(32, 68),
            1,
        );
        drop(pass);
        let width = width.div_ceil(2).min(1920);
        let height = height.div_ceil(2).min(1080);
        let mut pass = e.begin_compute_pass(&Default::default());
        pass.set_pipeline(&self.resolve);
        pass.set_bind_group(0, &self.second, &[]);
        pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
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
