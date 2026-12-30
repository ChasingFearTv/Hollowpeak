use crate::{graphics::{Graphics, MAX_CHUNKS}, presentation::FrameView};
use glam::{Mat4, Vec3};
use std::{
    io::{Read, Seek, SeekFrom},
    sync::Arc,
};
// Conservative bounds for packed positions, animated cards and wind.
fn frustum(vp: Mat4) -> [glam::Vec4; 6] {
    let [x, y, z, w] = vp.transpose().to_cols_array_2d().map(glam::Vec4::from);
    [w+x, w-x, w+y, w-y, z, w-z]
}
fn intersects(planes: &[glam::Vec4; 6], k: Key, heights: (f32, f32)) -> bool {
    let center = Vec3::new(
        (k.x * 32 + 16) as f32,
        (heights.0 + heights.1) * 0.5,
        (k.y * 32 + 16) as f32,
    );
    let extent = Vec3::new(25., (heights.1 - heights.0) * 0.5 + 5., 25.);
    planes.iter()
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
    shadow_indices: u32,
    end: u32,
    grass: u32,
    leaves: u32,
}
type VisibleBatch<'a> = Option<(&'a Batch, f32, i32, i32)>;
pub struct Gpu {
    pub clouds: crate::clouds::Clouds,
    graphics: Graphics,
    fauna: crate::fauna::FaunaRenderer,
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
    water: RenderPipeline,
    hud: RenderPipeline,
    slots: RenderPipeline,
    icons: Buffer,
    uploaded_icons: Vec<[f32; 4]>,
    camera: Buffer,
    group: BindGroup,
    depth: TextureView,
    depth_texture: Texture,
    water_scene: crate::water_scene::WaterScene,
    water_layout: BindGroupLayout,
    water_snapshots: u64,
    chunks: std::collections::HashMap<Key, Batch>,
    origins: BindGroupLayout,
    neutral_origin: BindGroup,
    mesh_revision: u64,
    furniture_prepared: Option<(Vec3,u64)>,
    grass: RenderPipeline,
    leaves: RenderPipeline,
}
fn reuse_capacity(capacity: u64, needed: u64) -> bool {
    // Retain useful capacity, but return excessive allocations after a large
    // mesh shrinks. No allocation-size rounding or extra VRAM for new chunks.
    capacity >= needed && (capacity <= 1024 * 1024 || capacity <= needed.saturating_mul(4))
}
fn update_mesh_buffer(device: &Device, queue: &Queue, buffer: &mut Buffer, data: &[u32], usage: BufferUsages) {
    let data = if data.is_empty() { &[0][..] } else { data };
    let bytes = bytemuck::cast_slice(data);
    if reuse_capacity(buffer.size(), bytes.len() as u64) {
        queue.write_buffer(buffer, 0, bytes);
    } else {
        *buffer = device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Chunk remesh"), contents: bytes,
            usage: usage | BufferUsages::COPY_DST,
        });
    }
}
#[test]
fn remesh_capacity_policy() {
    assert!(reuse_capacity(4096, 2048));
    assert!(reuse_capacity(4, 4));
    assert!(!reuse_capacity(4, 8));
    assert!(reuse_capacity(4*1024*1024, 1024*1024));
    assert!(!reuse_capacity(4*1024*1024, 1024));
}
fn depth(d: &Device, c: &SurfaceConfiguration, copy: bool) -> Texture {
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
        usage: TextureUsages::RENDER_ATTACHMENT | if copy { TextureUsages::COPY_SRC } else { TextureUsages::empty() },
        view_formats: &[],
    })
}

impl Gpu {
    pub async fn new(
        window: Arc<Window>,
        bench: bool,
        smoke: bool,
        mut materials: std::fs::File,
        banks: crate::ui_pack::MaterialBanks,
        pixels: &[u8],
        graphics: Graphics,
    ) -> (Self, crate::fauna::Fauna) {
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
        config.present_mode = if !bench && !smoke && std::env::args().any(|s| s == "--vsync") {
            PresentMode::Fifo
        } else if caps.present_modes.contains(&PresentMode::Immediate) {
            PresentMode::Immediate
        } else {
            PresentMode::AutoNoVsync
        };
        config.desired_maximum_frame_latency = 2;
        println!("{}x{} {:?}", size.width, size.height, config.present_mode);
        if bench {
            assert_eq!((size.width, size.height), (2560, 1440))
        }
        let depth_usages = adapter.get_texture_format_features(TextureFormat::Depth32Float).allowed_usages;
        let color_usages = adapter.get_texture_format_features(config.format).allowed_usages;
        let refraction = graphics.water_refraction && caps.usages.contains(TextureUsages::COPY_SRC)
            && depth_usages.contains(TextureUsages::COPY_SRC | TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING)
            && color_usages.contains(TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING);
        if graphics.water_refraction && !refraction { eprintln!("Water refraction unavailable: required texture copy usage unavailable; using column-depth water"); }
        if (bench || smoke || refraction) && caps.usages.contains(TextureUsages::COPY_SRC) {
            config.usage |= TextureUsages::COPY_SRC;
        }
        surface.configure(&device, &config);
        let depth_texture = depth(&device, &config, refraction);
        let depth = depth_texture.create_view(&Default::default());
        let water_layout = crate::water_scene::WaterScene::layout(&device);
        let water_scene = crate::water_scene::WaterScene::new(&device, &water_layout, &config, refraction);
        println!("Depth-aware water refraction: {refraction}");
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Hollowpeak scene shaders"),
            source: ShaderSource::Wgsl(concat!(include_str!("terrain.wgsl"), "\n", include_str!("atmosphere.wgsl"), "\n", include_str!("water.wgsl")).into()),
        });
        let camera = device.create_buffer(&BufferDescriptor {
            label: None,
            size: 336,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // Material handle was validated and positioned before world startup.
        let crate::ui_pack::MaterialBanks { low, high } = banks;
        // Bound staging allocations to a few layers, independent of the size of the art library.
        let mut scratch = vec![0u8; ((1024u32 >> graphics.texture_skip).pow(2) * 4) as usize];
        let mut bank = |source_size: u32, count: u32| {
            let plan = crate::texture_plan::MipPlan::new(source_size, graphics.texture_skip).expect("Valid HPM3 mip plan");
            let size = plan.edge;
            let mips = plan.levels;
            assert!(size <= device.limits().max_texture_dimension_2d && count <= device.limits().max_texture_array_layers, "Terrain material bank exceeds GPU limits");
            println!("Terrain bank: {count} layers at {size}, {} bytes of RGBA8 mip payload", plan.resident_bytes * u64::from(count));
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
                if plan.skipped_bytes != 0 {
                    materials.seek(SeekFrom::Current(plan.skipped_bytes as i64)).expect("Seek terrain mip chain");
                }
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
        let atlas = bank(512, low);
        let authored = bank(1024, high);
        assert_eq!(materials.stream_position().expect("Terrain pack position"), materials.metadata().expect("Terrain pack length").len(), "Terrain mip upload did not consume exact pack");
        let sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            ..Default::default()
        });
        // Separate terrain sampling from UI, weather and the legacy furniture atlas.
        let anisotropy = if adapter.get_downlevel_capabilities().flags.contains(DownlevelFlags::ANISOTROPIC_FILTERING) { graphics.anisotropy } else { 1 };
        println!("Terrain anisotropy: requested {}, effective {anisotropy}", graphics.anisotropy);
        let terrain_sampler = device.create_sampler(&SamplerDescriptor {
            label: Some("Terrain material sampler"),
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            anisotropy_clamp: anisotropy,
            ..Default::default()
        });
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
                        width: crate::ui_pack::ICON_WIDTH,
                        height: crate::ui_pack::ICON_HEIGHT,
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
        let (fauna, simulation) = crate::fauna::FaunaRenderer::load(&device);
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
                BindGroupLayoutEntry { visibility:ShaderStages::VERTEX_FRAGMENT, ..sky_tex(10) },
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
                    binding: 11,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility: ShaderStages::VERTEX_FRAGMENT,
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
                    binding: 10,
                    resource: BindingResource::TextureView(&clouds.paint),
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
                    binding: 11,
                    resource: BindingResource::Sampler(&terrain_sampler),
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
        let neutral_buffer = device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("World-space draw origin"),
            contents: bytemuck::cast_slice(&[0u32;4]),
            usage: BufferUsages::UNIFORM,
        });
        let neutral_origin = device.create_bind_group(&BindGroupDescriptor {
            label: Some("World-space draw origin"),
            layout: &origins,
            entries: &[BindGroupEntry { binding: 0, resource: neutral_buffer.as_entire_binding() }],
        });
        let shadow_map = device
            .create_texture(&TextureDescriptor {
                label: Some("Sun depth"),
                size: Extent3d {
                    width: graphics.shadow_size.min(device.limits().max_texture_dimension_2d),
                    height: graphics.shadow_size.min(device.limits().max_texture_dimension_2d),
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
        let water_pl = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Water pipeline"),
            bind_group_layouts: &[&layout, &origins, &shadow_layout, &water_layout],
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
                layout: Some(if shadow { &shadow_pl } else if entry == "water" { &water_pl } else { &pl }),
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
        (Self {
            graphics,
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
            hud,
            slots,
            icons,
            uploaded_icons: Vec::new(),
            group,
            camera,
            device,
            queue,
            config,
            depth,
            depth_texture,
            water_scene,
            water_layout,
            water_snapshots: 0,
            surface,
            chunks: Default::default(),
            origins,
            neutral_origin,
            mesh_revision: 0,
            furniture_prepared: None,
            grass,
            leaves,
        }, simulation)
    }
    pub fn set_graphics(&mut self, graphics: Graphics) {
        if self.graphics != graphics { self.clouds.prev = Mat4::ZERO; }
        self.graphics = graphics;
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        self.clouds.prev = Mat4::ZERO;
        self.config.width = w.max(1);
        self.config.height = h.max(1);
        self.surface.configure(&self.device, &self.config);
        self.depth_texture = depth(&self.device, &self.config, self.water_scene.enabled);
        self.depth = self.depth_texture.create_view(&Default::default());
        self.water_scene = crate::water_scene::WaterScene::new(&self.device, &self.water_layout, &self.config, self.water_scene.enabled);
    }
    pub fn chunk_count(&self) -> usize { self.chunks.len() }
    /// Allocated terrain vertex/index/vegetation buffers only; not total VRAM.
    pub fn chunk_mesh_capacity(&self) -> u64 {
        self.chunks.values().map(|b| b.v.size()+b.i.size()+b.g.size()+b.l.size()).sum()
    }
    pub fn actor_draw_counts(&self) -> (usize, usize) {
        self.fauna.counts()
    }
    pub fn water_refraction_enabled(&self) -> bool { self.water_scene.enabled }
    pub fn water_snapshot_count(&self) -> u64 { self.water_snapshots }
    pub fn has_water(&self) -> bool {
        self.chunks.values().any(|b| b.end > b.indices)
    }
    pub fn furniture_count(&self) -> usize {
        self.chunks.values().map(|b| b.furniture.len() / 6).sum()
    }
    pub fn retain(&mut self, near: impl Fn(Key) -> bool) {
        let before = self.chunks.len();
        self.chunks.retain(|&k, _| near(k));
        if before != self.chunks.len() { self.mesh_revision = self.mesh_revision.wrapping_add(1); }
    }
    pub fn upload(&mut self, k: Key, m: &Mesh) {
        self.mesh_revision = self.mesh_revision.wrapping_add(1);
        if let Some(batch) = self.chunks.get_mut(&k) {
            // WGPU orders queue writes after earlier submissions. Reuse GPU buffers
            // for remeshes within capacity instead of recreating them on every edit.
            update_mesh_buffer(&self.device, &self.queue, &mut batch.v, &m.v, BufferUsages::VERTEX);
            update_mesh_buffer(&self.device, &self.queue, &mut batch.i, &m.i, BufferUsages::INDEX);
            update_mesh_buffer(&self.device, &self.queue, &mut batch.g, &m.grass, BufferUsages::VERTEX);
            update_mesh_buffer(&self.device, &self.queue, &mut batch.l, &m.leaves, BufferUsages::VERTEX);
            batch.furniture.clone_from(&m.furniture);
            batch.heights = m.heights;
            batch.indices = m.i.len() as u32 - m.water;
            batch.shadow_indices = m.shadow_indices;
            batch.end = m.i.len() as u32;
            batch.grass = m.grass.len() as u32 / 4;
            batch.leaves = m.leaves.len() as u32 / 5;
            return;
        }
        let make = |data: &[u32], usage| {
            self.device.create_buffer_init(&util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(if data.is_empty() { &[0] } else { data }),
                usage: usage | BufferUsages::COPY_DST,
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
                shadow_indices: m.shadow_indices,
                end: m.i.len() as u32,
                grass: m.grass.len() as u32 / 4,
                leaves: m.leaves.len() as u32 / 5,
            },
        );
    }
    pub fn wait(&self) {
        let _ = self.device.poll(Maintain::Wait);
    }
    pub fn viewport(&self) -> glam::Vec2 {
        glam::vec2(self.config.width as f32, self.config.height as f32)
    }
    fn draw_water_and_ui(&self, pass: &mut RenderPass<'_>, visible: &[VisibleBatch<'_>], crosshair: bool, icon_count: u32) {
        if visible.iter().flatten().any(|(b, _, _, _)| b.end > b.indices) {
            pass.set_pipeline(&self.water);
            pass.set_bind_group(3, &self.water_scene.group, &[]);
            for &(b, _, _, _) in visible.iter().rev().flatten() {
                if b.end == b.indices {
                    continue;
                }
                pass.set_bind_group(1, &b.origin, &[]);
                pass.set_vertex_buffer(0, b.v.slice(..));
                pass.set_index_buffer(b.i.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(b.indices..b.end, 0, 0..1);
            }
        }
        if crosshair {
            pass.set_pipeline(&self.hud);
            pass.draw(0..3, 0..1);
        }
        if icon_count != 0 {
            pass.set_pipeline(&self.slots);
            pass.set_vertex_buffer(0, self.icons.slice(..));
            pass.draw(0..6, 0..icon_count);
        }
    }
    pub fn draw(&mut self, fauna: &crate::fauna::Fauna, scene: FrameView<'_>) -> Result<(), SurfaceError> {
        let FrameView { authoritative_eye, sight, actor, target, seconds, sky_time, cloud_time, crosshair, underwater, icons, capture } = scene;
        let eye = actor.eye;
        let frame = self.surface.get_current_texture()?;
        let view = frame.texture.create_view(&Default::default());
        let (width, height) = (self.config.width as f32, self.config.height as f32);
        let vp = Mat4::perspective_rh(self.graphics.fov_radians(), width / height, 0.04, self.graphics.far())
            * Mat4::look_to_rh(eye, sight, Vec3::Y);
        let hit = target.unwrap_or(Vec3::NEG_ONE);
        self.sky.set(sky_time);
        let sky = &self.sky;
        let center = (eye / 4.).round() * 4.;
        let sun_vp = Mat4::orthographic_rh(-58., 58., -58., 58., 0.1, 440.)
            * Mat4::look_to_rh(center + sky.sun * 220., -sky.sun, Vec3::Y);
        let previous_cloud_view = self.clouds.previous_view(eye);
        self.queue.write_buffer(
            &self.camera,
            0,
            bytemuck::cast_slice(&[
                vp.x_axis,
                vp.y_axis,
                vp.z_axis,
                vp.w_axis,
                eye.extend(u32::from(underwater) as f32),
                hit.extend(if target.is_none() { -1. } else { 1. }),
                glam::vec4(width, height, seconds as f32, sky.day),
                sun_vp.x_axis,
                sun_vp.y_axis,
                sun_vp.z_axis,
                sun_vp.w_axis,
                sky.sun.extend((self.clouds.frame & 255) as f32),
                sky.color.extend(0.),
                sky.ambient.extend(3.2e-5),
                sky.ground.extend(self.clouds.cover(cloud_time)),
                previous_cloud_view.x_axis,
                previous_cloud_view.y_axis,
                previous_cloud_view.z_axis,
                previous_cloud_view.w_axis,
                (actor.player-Vec3::Y*1.7).extend(self.graphics.grass.max(1) as f32 + 6.),
                glam::vec4(self.graphics.fog_scale(), u32::from(self.graphics.shadows) as f32, u32::from(self.graphics.clouds) as f32, if self.water_scene.enabled {2.} else if self.graphics.water_detail {1.} else {0.}),
            ]),
        );
        if self.graphics.clouds { self.clouds.record_view(eye, vp); }
        self.fauna.prepare(&self.queue, fauna, actor);
        // LOD selection depends on eye position and mesh membership, not time.
        if self.furniture_prepared != Some((authoritative_eye, self.mesh_revision)) {
            self.furniture.prepare(
                &self.device,
                &self.queue,
                authoritative_eye,
                self.chunks.values().map(|b| b.furniture.as_slice()),
            );
            self.furniture_prepared = Some((authoritative_eye, self.mesh_revision));
        }
        if self.uploaded_icons.as_slice() != icons {
            let needed = icons.len() as u64 * 16;
            if needed > self.icons.size() {
                let capacity = needed.next_power_of_two().min(self.device.limits().max_buffer_size);
                assert!(capacity >= needed, "HUD instance buffer exceeds device limit");
                self.icons = self.device.create_buffer(&BufferDescriptor {
                    label: Some("HUD instances"), size: capacity,
                    usage: BufferUsages::COPY_DST | BufferUsages::VERTEX, mapped_at_creation: false,
                });
            }
            if !icons.is_empty() { self.queue.write_buffer(&self.icons, 0, bytemuck::cast_slice(icons)); }
            self.uploaded_icons.clear();
            self.uploaded_icons.extend_from_slice(icons);
        }
        let view_planes = frustum(vp);
        let shadow_planes = frustum(sun_vp);
        // One bounded stack list per view, reused by every terrain draw pass.
        // No per-pass HashMap traversal, allocation or repeated frustum test.
        let mut visible = [None; MAX_CHUNKS];
        let mut casters = [None; MAX_CHUNKS];
        let (mut visible_count, mut caster_count) = (0, 0);
        for (k,b) in &self.chunks {
            let dx = (k.x * 32 + 16) as f32 - eye.x;
            let dz = (k.y * 32 + 16) as f32 - eye.z;
            let distance = dx * dx + dz * dz;
            if intersects(&view_planes, *k, b.heights) {
                visible[visible_count] = Some((b,distance,k.x,k.y)); visible_count += 1;
            }
            if self.graphics.shadows && distance <= 105. * 105. && intersects(&shadow_planes,*k,b.heights) {
                casters[caster_count] = Some(b); caster_count += 1;
            }
        }
        let visible = &mut visible[..visible_count];
        // Stable front-to-back opaque order reduces avoidable overdraw and
        // makes alpha-blended water independent of HashMap iteration order.
        visible.sort_unstable_by(|a,b| {
            let (_,da,ax,az) = a.expect("populated visibility list");
            let (_,db,bx,bz) = b.expect("populated visibility list");
            crate::draw_order::compare((da,ax,az),(db,bx,bz))
        });
        let casters = &casters[..caster_count];
        let snapshot = self.water_scene.enabled && visible.iter().flatten().any(|(b, _, _, _)| b.end > b.indices);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        if self.graphics.clouds { self.clouds.render(&mut encoder, self.config.width, self.config.height); }
        if self.graphics.shadows {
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
            pass.set_bind_group(1, &self.neutral_origin, &[]);
            pass.set_pipeline(&self.animal_shadows);
            self.fauna.draw(&mut pass);
            pass.set_pipeline(&self.model_shadows);
            self.furniture.draw(&mut pass);
            for (mode, pipeline) in self.shadows.iter().enumerate() {
                pass.set_pipeline(pipeline);
                for b in casters.iter().flatten() {
                    if (mode == 0 && b.shadow_indices == 0) || (mode == 1 && b.leaves == 0) { continue; }
                    pass.set_bind_group(1, &b.origin, &[]);
                    if mode == 0 && b.shadow_indices > 0 {
                        pass.set_vertex_buffer(0, b.v.slice(..));
                        pass.set_index_buffer(b.i.slice(..), IndexFormat::Uint32);
                        pass.draw_indexed(0..b.shadow_indices, 0, 0..1);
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
                        store: if snapshot { StoreOp::Store } else { StoreOp::Discard },
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_bind_group(2, &self.shadow_group, &[]);
            pass.set_bind_group(1, &self.neutral_origin, &[]);
            pass.set_pipeline(&self.sky_pipeline);
            pass.draw(0..3, 0..1);
            for mode in 0..3 {
                if mode == 2 && self.graphics.grass == 0 { continue; }
                pass.set_pipeline(match mode {
                    0 => &self.terrain,
                    1 => &self.leaves,
                    _ => &self.grass,
                });
                for &(b, distance, _, _) in visible.iter().flatten() {
                    if mode == 2 && distance > (self.graphics.grass as f32).powi(2) {
                        continue;
                    }
                    // Skip empty batches before encoding bind-group changes.
                    if (mode == 0 && b.indices == 0) || (mode == 1 && b.leaves == 0) || (mode == 2 && b.grass == 0) { continue; }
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
            if !snapshot { self.draw_water_and_ui(&mut pass, visible, crosshair, icons.len() as u32); }
        }
        if snapshot {
            self.water_scene.copy(&mut encoder, &frame.texture, &self.depth_texture);
            self.water_snapshots = self.water_snapshots.saturating_add(1);
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Water and interface"),
                color_attachments: &[Some(RenderPassColorAttachment { view: &view, resolve_target: None,
                    ops: Operations { load: LoadOp::Load, store: StoreOp::Store } })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment { view: &self.depth,
                    depth_ops: Some(Operations { load: LoadOp::Load, store: StoreOp::Discard }), stencil_ops: None }),
                occlusion_query_set: None, timestamp_writes: None,
            });
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_bind_group(1, &self.neutral_origin, &[]);
            pass.set_bind_group(2, &self.shadow_group, &[]);
            self.draw_water_and_ui(&mut pass, visible, crosshair, icons.len() as u32);
        }
        // Capture the actual drawable extent, including row padding. Never
        // allocate a fixed 1440p buffer for a differently sized surface.
        let readback = if capture && self.config.usage.contains(TextureUsages::COPY_SRC) {
            let size = frame.texture.size();
            let layout = crate::capture::Layout::new(size.width, size.height).expect("Capture layout");
            assert!(layout.bytes <= self.device.limits().max_buffer_size, "Capture exceeds device buffer limit");
            let buf = self.device.create_buffer(&BufferDescriptor {
                label: Some("Screenshot readback"), size: layout.bytes,
                usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                frame.texture.as_image_copy(),
                TexelCopyBufferInfo {
                    buffer: &buf,
                    layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(layout.pitch), rows_per_image: None },
                }, size,
            );
            Some((buf, layout))
        } else { None };
        self.queue.submit(Some(encoder.finish()));
        if let Some((buf, layout)) = readback {
            let slice = buf.slice(..);
            let (tx, rx) = std::sync::mpsc::sync_channel(1);
            slice.map_async(MapMode::Read, move |r| { let _ = tx.send(r); });
            self.wait();
            rx.try_recv().expect("Capture map callback missing").expect("Capture mapping failed");
            let pixels = slice.get_mapped_range();
            let bgra = match self.config.format {
                TextureFormat::Bgra8UnormSrgb => true,
                TextureFormat::Rgba8UnormSrgb => false,
                format => panic!("Unsupported capture surface format {format:?}"),
            };
            let file = std::fs::File::create(crate::paths::root().join("target/forest.ppm")).expect("Create screenshot");
            layout.ppm(&pixels, bgra, std::io::BufWriter::new(file)).expect("Write screenshot");
            drop(pixels);
            buf.unmap();
        }
        frame.present();
        Ok(())
    }
}

// Keep the streaming scheduler independent of wgpu and presentation. The
// implementation is statically dispatched; no boxed callbacks or extra copies.
impl crate::stream::MeshSink for Gpu {
    fn retain_chunks(&mut self, center: Key, radius: i32) {
        self.retain(|k| crate::stream::in_radius(k,center,radius));
    }
    fn publish_mesh(&mut self, key: Key, mesh: &Mesh) {
        self.upload(key,mesh);
    }
}
