use crate::world::World;
use glam::{Mat4, Vec3};
use std::sync::Arc;
use wgpu::{util::DeviceExt, *};
use winit::window::Window;

pub struct Gpu {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    terrain: RenderPipeline,
    hud: RenderPipeline,
    camera: Buffer,
    group: BindGroup,
    depth: TextureView,
    chunks: Vec<(Buffer, u32)>,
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
    pub async fn new(window: Arc<Window>, bench: bool, materials: &[u8]) -> Self {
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
        if bench && caps.usages.contains(TextureUsages::COPY_SRC) {
            config.usage |= TextureUsages::COPY_SRC;
        }
        surface.configure(&device, &config);
        let depth = depth(&device, &config);
        let shader = device.create_shader_module(include_wgsl!("terrain.wgsl"));
        let camera = device.create_buffer(&BufferDescriptor {
            label: None,
            size: 112,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let atlas = device
            .create_texture_with_data(
                &queue,
                &TextureDescriptor {
                    label: Some("HPM1"),
                    size: Extent3d {
                        width: 512,
                        height: 512,
                        depth_or_array_layers: 16,
                    },
                    mip_level_count: 10,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: TextureFormat::Rgba8UnormSrgb,
                    usage: TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                util::TextureDataOrder::LayerMajor,
                materials,
            )
            .create_view(&Default::default());
        let sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            ..Default::default()
        });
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
                    binding: 2,
                    resource: BindingResource::Sampler(&sampler),
                },
            ],
        });
        let pl = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let buffers = [VertexBufferLayout {
            array_stride: 8,
            step_mode: VertexStepMode::Instance,
            attributes: &vertex_attr_array![0=>Uint32x2],
        }];
        let pipeline = |hud: bool| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: None,
                layout: Some(&pl),
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some(if hud { "hud" } else { "vs" }),
                    buffers: if hud { &[] } else { &buffers },
                    compilation_options: Default::default(),
                },
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some(if hud { "crosshair" } else { "fs" }),
                    targets: &[Some(config.format.into())],
                    compilation_options: Default::default(),
                }),
                primitive: PrimitiveState {
                    cull_mode: Some(Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(DepthStencilState {
                    format: TextureFormat::Depth32Float,
                    depth_write_enabled: !hud,
                    depth_compare: if hud {
                        CompareFunction::Always
                    } else {
                        CompareFunction::Less
                    },
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };
        let terrain = pipeline(false);
        let hud = pipeline(true);
        Self {
            terrain,
            hud,
            group,
            camera,
            device,
            queue,
            config,
            depth,
            surface,
            chunks: Vec::new(),
        }
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        self.config.width = w.max(1);
        self.config.height = h.max(1);
        self.surface.configure(&self.device, &self.config);
        self.depth = depth(&self.device, &self.config);
    }
    pub fn upload(&mut self, i: usize, faces: &[[u32; 2]]) {
        let buffer = self.device.create_buffer_init(&util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(faces),
            usage: BufferUsages::VERTEX,
        });
        let chunk = (buffer, faces.len() as u32);
        if i == self.chunks.len() {
            self.chunks.push(chunk)
        } else {
            self.chunks[i] = chunk
        }
    }
    pub fn wait(&self) {
        let _ = self.device.poll(Maintain::Wait);
    }
    pub fn draw(&self, w: &World, eye: Vec3, dir: Vec3, capture: bool) -> Result<(), SurfaceError> {
        let frame = self.surface.get_current_texture()?;
        let view = frame.texture.create_view(&Default::default());
        let (width, height) = (self.config.width as f32, self.config.height as f32);
        let vp = Mat4::perspective_rh(68f32.to_radians(), width / height, 0.04, 180.)
            * Mat4::look_to_rh(eye, dir, Vec3::Y);
        let hit = w.pick(eye, dir).map_or(Vec3::NEG_ONE, |p| p.0.as_vec3());
        self.queue.write_buffer(
            &self.camera,
            0,
            bytemuck::cast_slice(&[
                vp.x_axis,
                vp.y_axis,
                vp.z_axis,
                vp.w_axis,
                eye.extend(1.),
                hit.extend(0.),
                glam::vec4(width, height, 0., 0.),
            ]),
        );
        let mut encoder = self.device.create_command_encoder(&Default::default());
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
            pass.set_pipeline(&self.terrain);
            for (buffer, count) in &self.chunks {
                if *count == 0 {
                    continue;
                }
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..6, 0..*count);
            }
            pass.set_pipeline(&self.hud);
            pass.draw(0..3, 0..1);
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
