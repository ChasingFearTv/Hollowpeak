use crate::world::World;
use glam::{Mat4, Vec3};
use std::{
    io::{Read, Seek},
    sync::Arc,
};
// Conservative bounds for packed positions, animated cards and wind.
fn intersects(vp: Mat4, k: Key, heights: (f32, f32)) -> bool {
    let [x, y, z, w] = vp.transpose().to_cols_array_2d().map(glam::Vec4::from);
    let center = Vec3::new(
        (k.x * 32 + 16) as f32,
        (heights.0 + heights.1) * 0.5,
        (k.y * 32 + 16) as f32,
    );
    let extent = Vec3::new(25., (heights.1 - heights.0) * 0.5 + 5., 25.);
    [w + x, w - x, w + y, w - y, z, w - z]
        .iter()
        .all(|p| p.dot(center.extend(1.)) + p.truncate().abs().dot(extent) >= 0.)
}

use wgpu::{util::DeviceExt, *};
use winit::window::Window;

use crate::{stream::Mesh, world::Key};
struct Batch {
    furniture: Vec<u32>,
    origin: BindGroup,
    v: Buffer,
    i: Buffer,
    g: Buffer,
    l: Buffer,
    heights: (f32, f32),
    indices: u32,
    end: u32,
    grass: u32,
    leaves: u32,
}
pub struct Gpu {
    pub clouds: crate::clouds::Clouds,
    pub fauna: crate::fauna::Fauna,
    animals: RenderPipeline,
    animal_shadows: RenderPipeline,
    furniture: crate::furniture::Furniture,
    models: RenderPipeline,
    model_shadows: RenderPipeline,
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    terrain: RenderPipeline,
    shadows: [RenderPipeline; 2],
    shadow_map: TextureView,
    shadow_group: BindGroup,
    pub sky: crate::sky::Sky,
    sky_pipeline: RenderPipeline,
    bench: bool,
    water: RenderPipeline,
    hud: RenderPipeline,
    pub creative: crate::creative::Creative,
    slots: RenderPipeline,
    icons: Buffer,
    camera: Buffer,
    group: BindGroup,
    depth: TextureView,
    chunks: std::collections::HashMap<Key, Batch>,
    origins: BindGroupLayout,
    grass: RenderPipeline,
    leaves: RenderPipeline,
    clock: std::time::Instant,
}
fn depth(d: &Device, c: &SurfaceConfiguration) -> TextureView {
    d.create_texture(&TextureDescriptor {
        label: Some("depth"),
        size: Extent3d {
            width: c.width,
            height: c.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Depth32Float,
        usage: TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

impl Gpu {
    pub async fn new(
        window: Arc<Window>,
        bench: bool,
        smoke: bool,
        mut materials: std::fs::File,
    ) -> Self {
        let size = window.inner_size();
        let instance = Instance::new(&InstanceDescriptor {
            backends: Backends::VULKAN,
            ..Default::default()
        });
        let surface = instance.create_surface(window).unwrap();
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: Some(&surface),
                power_preference: PowerPreference::HighPerformance,
                force_fallback_adapter: false,
            })
            .await
            .expect("No Vulkan presentation adapter");
        println!("{:?}", adapter.get_info());
        let (device, queue) = adapter
            .request_device(&DeviceDescriptor::default(), None)
            .await
            .unwrap();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .unwrap();
        let caps = surface.get_capabilities(&adapter);
        config.format = caps
            .formats
            .into_iter()
            .find(TextureFormat::is_srgb)
            .expect("sRGB surface required");
        config.present_mode = if caps.present_modes.contains(&PresentMode::Immediate) {
            PresentMode::Immediate
        } else {
            PresentMode::AutoNoVsync
        };
        config.desired_maximum_frame_latency = 2;
        println!("{}x{} {:?}", size.width, size.height, config.present_mode);
        if bench {
            assert_eq!((size.width, size.height), (2560, 1440))
        }
        if (bench || smoke) && caps.usages.contains(TextureUsages::COPY_SRC) {
            config.usage |= TextureUsages::COPY_SRC;
        }
        surface.configure(&device, &config);
        let depth = depth(&device, &config);
        let shader = device.create_shader_module(include_wgsl!("terrain.wgsl"));
        let camera = device.create_buffer(&BufferDescriptor {
            label: None,
            size: 304,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut header = [0; 12];
        materials.read_exact(&mut header).unwrap();
        assert_eq!(&header[..4], b"HPM3");
        let low = u32::from_be_bytes(header[4..8].try_into().unwrap());
        let high = u32::from_be_bytes(header[8..12].try_into().unwrap());
        assert!((1..=128).contains(&low) && (1..=128).contains(&high));
        assert_eq!(
            materials.metadata().unwrap().len(),
            4380 + low as u64 * 1398100 + high as u64 * 5592404
        );
        materials.seek(std::io::SeekFrom::Start(4380)).unwrap();
        // Bound staging allocations to a few layers, independent of the size of the art library.
        let mut scratch = vec![0u8; 1024 * 1024 * 4];
        let mut bank = |size: u32, count: u32, mips: u32| {
            let texture = device.create_texture(&TextureDescriptor {
                label: Some("HPM3"),
                size: Extent3d {
                    width: size,
                    height: size,
                    depth_or_array_layers: count,
                },
                mip_level_count: mips,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba8UnormSrgb,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
            });
            for layer in 0..count {
                for level in 0..mips {
                    let n = size >> level;
                    let bytes = &mut scratch[..(n * n * 4) as usize];
                    materials.read_exact(bytes).unwrap();
                    queue.write_texture(
                        TexelCopyTextureInfo {
                            texture: &texture,
                            mip_level: level,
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
                if layer % 8 == 7 || layer + 1 == count {
                    let index = queue.submit([]);
                    let _ = device.poll(Maintain::WaitForSubmissionIndex(index));
                }
            }
            texture.create_view(&Default::default())
        };
        let atlas = bank(512, low, 10);
        let authored = bank(1024, high, 11);
        println!("Material banks {low} x 512, {high} x 1024");
        let sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            ..Default::default()
        });
        let data = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/icons.hp2"),
        )
        .expect("Run hp.Icons");
        let (creative, pixels) = crate::creative::Creative::load(&data);
        let icons = device.create_buffer(&BufferDescriptor {
            label: Some("Creative slots"),
            size: 4096 * 16,
            usage: BufferUsages::COPY_DST | BufferUsages::VERTEX,
            mapped_at_creation: false,
        });
        let ui = device
            .create_texture_with_data(
                &queue,
                &TextureDescriptor {
                    label: Some("HPI1"),
                    size: Extent3d {
                        width: 16 * 96,
                        height: 34 * 96,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: TextureFormat::Rgba8UnormSrgb,
                    usage: TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                util::TextureDataOrder::LayerMajor,
                pixels,
            )
            .create_view(&Default::default());
        let fauna = crate::fauna::Fauna::load(&device);
        let furniture = crate::furniture::Furniture::load(&device, &queue);
        let sheet = |binding| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2Array,
                multisampled: false,
            },
            count: None,
        };
        let clouds = crate::clouds::Clouds::new(&device, &queue, &camera, &sampler);
        let sky_tex = |binding| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX_FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                sheet(5),
                sheet(6),
                sky_tex(8),
                sky_tex(9),
                BindGroupLayoutEntry {
                    binding: 7,
                    visibility: ShaderStages::VERTEX,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 4,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 3,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: camera.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&atlas),
                },
                BindGroupEntry {
                    binding: 5,
                    resource: BindingResource::TextureView(&furniture.color),
                },
                BindGroupEntry {
                    binding: 7,
                    resource: fauna.palette.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 8,
                    resource: BindingResource::TextureView(&clouds.sky),
                },
                BindGroupEntry {
                    binding: 9,
                    resource: BindingResource::TextureView(&clouds.light),
                },
                BindGroupEntry {
                    binding: 6,
                    resource: BindingResource::TextureView(&furniture.surface),
                },
                BindGroupEntry {
                    binding: 4,
                    resource: BindingResource::TextureView(&ui),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: BindingResource::TextureView(&authored),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::Sampler(&sampler),
                },
            ],
        });
        let origins = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let shadow_map = device
            .create_texture(&TextureDescriptor {
                label: Some("Sun depth"),
                size: Extent3d {
                    width: 2048,
                    height: 2048,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Depth32Float,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let comparison = device.create_sampler(&SamplerDescriptor {
            compare: Some(CompareFunction::LessEqual),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let shadow_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Depth,
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });
        let shadow_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &shadow_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&shadow_map),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&comparison),
                },
            ],
        });
        let shadow_pl = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&layout, &origins],
            push_constant_ranges: &[],
        });
        let pl = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&layout, &origins, &shadow_layout],
            push_constant_ranges: &[],
        });
        let pipeline = |entry: &str, stride: u64, attributes: &[VertexAttribute]| {
            let hud = entry == "hud" || entry == "sky";
            let shadow = entry.starts_with("caster");
            let slots = entry == "slot";
            let targets = [Some(ColorTargetState {
                format: config.format,
                blend: (slots || entry == "water").then_some(BlendState::ALPHA_BLENDING),
                write_mask: ColorWrites::ALL,
            })];
            let animal_buffers = [VertexBufferLayout {
                array_stride: 28,
                step_mode: VertexStepMode::Vertex,
                attributes: &vertex_attr_array![0=>Float32x3,1=>Uint32x4],
            }];
            let model_buffers = [
                VertexBufferLayout {
                    array_stride: 24,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &vertex_attr_array![0=>Float32x3,1=>Uint32x3],
                },
                VertexBufferLayout {
                    array_stride: 20,
                    step_mode: VertexStepMode::Instance,
                    attributes: &vertex_attr_array![2=>Float32x3,3=>Uint32x2],
                },
            ];
            let buffers = [VertexBufferLayout {
                array_stride: stride,
                step_mode: if entry == "water" || entry == "vs" || entry == "caster" {
                    VertexStepMode::Vertex
                } else {
                    VertexStepMode::Instance
                },
                attributes,
            }];
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: None,
                layout: Some(if shadow { &shadow_pl } else { &pl }),
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some(entry),
                    buffers: if entry.ends_with("animal") {
                        &animal_buffers
                    } else if entry.ends_with("model") {
                        &model_buffers
                    } else if hud {
                        &[]
                    } else {
                        &buffers
                    },
                    compilation_options: Default::default(),
                },
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some(match entry {
                        "hud" => "crosshair",
                        "slot" => "icon",
                        "sky" => "atmosphere",
                        "caster" | "caster_leaf" | "caster_model" | "caster_animal" => "shadow",
                        "animal" => "fur",
                        "model" => "model_color",
                        "water" => "liquid",
                        _ => "fs",
                    }),
                    targets: if shadow { &[] } else { &targets },
                    compilation_options: Default::default(),
                }),
                primitive: PrimitiveState {
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(DepthStencilState {
                    format: TextureFormat::Depth32Float,
                    depth_write_enabled: !hud && !slots,
                    depth_compare: if hud || slots {
                        CompareFunction::Always
                    } else {
                        CompareFunction::Less
                    },
                    stencil: Default::default(),
                    bias: if shadow {
                        DepthBiasState {
                            constant: 2,
                            slope_scale: 1.6,
                            clamp: 0.,
                        }
                    } else {
                        Default::default()
                    },
                }),
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };
        let water = pipeline("water", 28, &vertex_attr_array![0=>Uint32x4,1=>Uint32x3]);
        let terrain = pipeline("vs", 28, &vertex_attr_array![0=>Uint32x4,1=>Uint32x3]);
        let grass = pipeline("grass", 16, &vertex_attr_array![0=>Uint32x4]);
        let leaves = pipeline("leaves", 20, &vertex_attr_array![0=>Uint32x4,1=>Uint32]);
        let animals = pipeline("animal", 0, &[]);
        let animal_shadows = pipeline("caster_animal", 0, &[]);
        let models = pipeline("model", 0, &[]);
        let model_shadows = pipeline("caster_model", 0, &[]);
        let hud = pipeline("hud", 0, &[]);
        let slots = pipeline("slot", 16, &vertex_attr_array![0=>Float32x4]);
        let sky_pipeline = pipeline("sky", 0, &[]);
        let shadows = [
            pipeline("caster", 28, &vertex_attr_array![0=>Uint32x4,1=>Uint32x3]),
            pipeline(
                "caster_leaf",
                20,
                &vertex_attr_array![0=>Uint32x4,1=>Uint32],
            ),
        ];
        Self {
            water,
            terrain,
            furniture,
            models,
            model_shadows,
            fauna,
            animals,
            animal_shadows,
            shadows,
            shadow_map,
            shadow_group,
            clouds,
            sky: Default::default(),
            sky_pipeline,
            bench,
            hud,
            slots,
            icons,
            creative,
            group,
            camera,
            device,
            queue,
            config,
            depth,
            surface,
            chunks: Default::default(),
            origins,
            grass,
            leaves,
            clock: std::time::Instant::now(),
        }
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        self.clouds.prev = Mat4::ZERO;
        self.config.width = w.max(1);
        self.config.height = h.max(1);
        self.surface.configure(&self.device, &self.config);
        self.depth = depth(&self.device, &self.config);
    }
    pub fn has_water(&self) -> bool {
        self.chunks.values().any(|b| b.end > b.indices)
    }
    pub fn furniture_count(&self) -> usize {
        self.chunks.values().map(|b| b.furniture.len() / 6).sum()
    }
    pub fn retain(&mut self, near: impl Fn(Key) -> bool) {
        self.chunks.retain(|&k, _| near(k))
    }
    pub fn upload(&mut self, k: Key, m: &Mesh) {
        let make = |data: &[u32], usage| {
            self.device.create_buffer_init(&util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(if data.is_empty() { &[0] } else { data }),
                usage,
            })
        };
        let pos = make(
            &[
                ((k.x * 32) as f32).to_bits(),
                ((k.y * 32) as f32).to_bits(),
                0,
                0,
            ],
            BufferUsages::UNIFORM,
        );
        let origin = self.device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &self.origins,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: pos.as_entire_binding(),
            }],
        });
        let vertex = BufferUsages::VERTEX;
        self.chunks.insert(
            k,
            Batch {
                furniture: m.furniture.clone(),
                origin,
                v: make(&m.v, vertex),
                i: make(&m.i, BufferUsages::INDEX),
                g: make(&m.grass, vertex),
                l: make(&m.leaves, vertex),
                heights: m.heights,
                indices: m.i.len() as u32 - m.water,
                end: m.i.len() as u32,
                grass: m.grass.len() as u32 / 4,
                leaves: m.leaves.len() as u32 / 5,
            },
        );
    }
    pub fn wait(&self) {
        let _ = self.device.poll(Maintain::Wait);
    }
    pub fn draw(
        &mut self,
        w: &World,
        eye: Vec3,
        dir: Vec3,
        capture: bool,
    ) -> Result<(), SurfaceError> {
        let frame = self.surface.get_current_texture()?;
        let view = frame.texture.create_view(&Default::default());
        let (width, height) = (self.config.width as f32, self.config.height as f32);
        let player = eye;
        let mut look = [0; 4];
        let mut eye = eye;
        let mut sight = dir;
        if let Some(s) = &self.creative.survival {
            look = s.travel.look;
            let preview = s.screen == 3;
            let distance = if preview {
                2.6
            } else {
                [0., 5.5, 2.3][s.travel.camera as usize]
            };
            if distance > 0. {
                let axis = if preview {
                    dir.with_y(0.).normalize_or_zero()
                } else {
                    -dir
                };
                let side = dir.cross(Vec3::Y).normalize_or_zero();
                let delta = axis * distance
                    + side * if preview { 0.94 } else { 0.4 }
                    + Vec3::Y * if preview { -0.64 } else { 0.2 };
                for i in 1..=64 {
                    let p = player + delta * (i as f32 / 64.);
                    if [p, p + side * 0.13, p - side * 0.13, p - Vec3::Y * 0.12]
                        .iter()
                        .any(|v| w.solid(v.floor().as_ivec3()))
                    {
                        break;
                    }
                    eye = p;
                }
                sight = if preview {
                    -axis
                } else {
                    (player + dir * 3. - eye).normalize()
                };
            }
        }
        let vp = Mat4::perspective_rh(68f32.to_radians(), width / height, 0.04, 180.)
            * Mat4::look_to_rh(eye, sight, Vec3::Y);
        let hit = w.pick(player, dir).map_or(Vec3::NEG_ONE, |p| p.0.as_vec3());
        let seconds = self.clock.elapsed().as_secs_f64();
        self.sky.set(if self.bench {
            0.42
        } else {
            self.creative
                .survival
                .as_ref()
                .map_or(0.32 + seconds / 1200., |s| s.travel.time)
        });
        let sky = &self.sky;
        let center = (eye / 4.).round() * 4.;
        let sun_vp = Mat4::orthographic_rh(-58., 58., -58., 58., 0.1, 440.)
            * Mat4::look_to_rh(center + sky.sun * 220., -sky.sun, Vec3::Y);
        self.queue.write_buffer(
            &self.camera,
            0,
            bytemuck::cast_slice(&[
                vp.x_axis,
                vp.y_axis,
                vp.z_axis,
                vp.w_axis,
                eye.extend(1.),
                hit.extend(if hit == Vec3::NEG_ONE { -1. } else { 1. }),
                glam::vec4(width, height, seconds as f32, sky.day),
                sun_vp.x_axis,
                sun_vp.y_axis,
                sun_vp.z_axis,
                sun_vp.w_axis,
                sky.sun.extend((self.clouds.frame & 255) as f32),
                sky.color.extend(0.),
                sky.ambient.extend(3.2e-5),
                sky.ground
                    .extend(self.clouds.cover(self.creative.survival.as_ref().map_or(
                        if self.bench {
                            0.42
                        } else {
                            0.32 + seconds / 1200.
                        },
                        |s| s.travel.day as f64 + s.travel.time,
                    ))),
                self.clouds.prev.x_axis,
                self.clouds.prev.y_axis,
                self.clouds.prev.z_axis,
                self.clouds.prev.w_axis,
            ]),
        );
        self.clouds.prev = vp;
        self.clouds.frame = self.clouds.frame.wrapping_add(1);
        self.fauna.prepare(
            &self.queue,
            eye,
            player,
            dir,
            look,
            self.creative
                .survival
                .as_ref()
                .map_or(([0; 6], 0), |s| s.outfit()),
        );
        self.furniture.prepare(
            &self.device,
            &self.queue,
            eye,
            self.chunks.values().map(|b| b.furniture.as_slice()),
        );
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.clouds
            .render(&mut encoder, self.config.width, self.config.height);
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Sun shadows"),
                color_attachments: &[],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.shadow_map,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_bind_group(1, &self.chunks.values().next().unwrap().origin, &[]);
            pass.set_pipeline(&self.animal_shadows);
            self.fauna.draw(&mut pass);
            pass.set_pipeline(&self.model_shadows);
            self.furniture.draw(&mut pass);
            for (mode, pipeline) in self.shadows.iter().enumerate() {
                pass.set_pipeline(pipeline);
                for (k, b) in &self.chunks {
                    if !intersects(sun_vp, *k, b.heights) {
                        continue;
                    }
                    if (k.as_vec2() * 32. + 16. - glam::vec2(eye.x, eye.z)).length_squared()
                        > 105. * 105.
                    {
                        continue;
                    }
                    pass.set_bind_group(1, &b.origin, &[]);
                    if mode == 0 && b.indices > 0 {
                        pass.set_vertex_buffer(0, b.v.slice(..));
                        pass.set_index_buffer(b.i.slice(..), IndexFormat::Uint32);
                        pass.draw_indexed(0..b.indices, 0, 0..1);
                    } else if mode == 1 && b.leaves > 0 {
                        pass.set_vertex_buffer(0, b.l.slice(..));
                        pass.draw(0..6, 0..b.leaves);
                    }
                }
            }
        }
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.48,
                            g: 0.72,
                            b: 0.93,
                            a: 1.,
                        }),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_bind_group(2, &self.shadow_group, &[]);
            pass.set_bind_group(1, &self.chunks.values().next().unwrap().origin, &[]);
            pass.set_pipeline(&self.sky_pipeline);
            pass.draw(0..3, 0..1);
            for mode in 0..3 {
                pass.set_pipeline(match mode {
                    0 => &self.terrain,
                    1 => &self.leaves,
                    _ => &self.grass,
                });
                for (k, b) in &self.chunks {
                    if !intersects(vp, *k, b.heights) {
                        continue;
                    }
                    let dx = (k.x * 32 + 16) as f32 - eye.x;
                    let dz = (k.y * 32 + 16) as f32 - eye.z;
                    let distance = dx * dx + dz * dz;
                    if mode == 2 && distance > 72. * 72. {
                        continue;
                    }
                    pass.set_bind_group(1, &b.origin, &[]);
                    match mode {
                        0 if b.indices > 0 => {
                            pass.set_vertex_buffer(0, b.v.slice(..));
                            pass.set_index_buffer(b.i.slice(..), IndexFormat::Uint32);
                            pass.draw_indexed(0..b.indices, 0, 0..1);
                        }
                        1 if b.leaves > 0 => {
                            pass.set_vertex_buffer(0, b.l.slice(..));
                            pass.draw(0..6, 0..b.leaves);
                        }
                        2 if b.grass > 0 => {
                            pass.set_vertex_buffer(0, b.g.slice(..));
                            pass.draw(0..if distance < 38. * 38. { 45 } else { 15 }, 0..b.grass);
                        }
                        _ => (),
                    }
                }
            }
            pass.set_pipeline(&self.animals);
            self.fauna.draw(&mut pass);
            pass.set_pipeline(&self.models);
            self.furniture.draw(&mut pass);
            pass.set_pipeline(&self.water);
            for (k, b) in &self.chunks {
                if b.end == b.indices || !intersects(vp, *k, b.heights) {
                    continue;
                }
                pass.set_bind_group(1, &b.origin, &[]);
                pass.set_vertex_buffer(0, b.v.slice(..));
                pass.set_index_buffer(b.i.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(b.indices..b.end, 0, 0..1);
            }
            if !self.creative.open {
                pass.set_pipeline(&self.hud);
                pass.draw(0..3, 0..1);
            }
            if !self.bench || self.creative.open {
                self.creative.layout(glam::vec2(width, height));
                self.queue.write_buffer(
                    &self.icons,
                    0,
                    bytemuck::cast_slice(&self.creative.instances),
                );
                pass.set_pipeline(&self.slots);
                pass.set_vertex_buffer(0, self.icons.slice(..));
                pass.draw(0..6, 0..self.creative.instances.len() as u32);
            }
        }
        // The fixed 1440p benchmark has a 256-byte aligned row stride.
        let readback = if capture && self.config.usage.contains(TextureUsages::COPY_SRC) {
            let buf = self.device.create_buffer(&BufferDescriptor {
                label: None,
                size: 2560 * 1440 * 4,
                usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                frame.texture.as_image_copy(),
                TexelCopyBufferInfo {
                    buffer: &buf,
                    layout: TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(2560 * 4),
                        rows_per_image: None,
                    },
                },
                frame.texture.size(),
            );
            Some(buf)
        } else {
            None
        };
        self.queue.submit(Some(encoder.finish()));
        if let Some(buf) = readback {
            let slice = buf.slice(..);
            slice.map_async(MapMode::Read, |r| r.unwrap());
            self.wait();
            let pixels = slice.get_mapped_range();
            let mut rgb = b"P6\n2560 1440\n255\n".to_vec();
            for px in pixels.as_chunks::<4>().0 {
                if self.config.format == TextureFormat::Bgra8UnormSrgb {
                    rgb.extend([px[2], px[1], px[0]])
                } else {
                    rgb.extend(&px[..3])
                }
            }
            std::fs::write(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/forest.ppm"),
                rgb,
            )
            .unwrap();
        }
        frame.present();
        Ok(())
    }
}
