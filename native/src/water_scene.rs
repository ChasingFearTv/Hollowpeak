//! Opaque scene snapshot for optional depth-aware water. The source and
//! destination are distinct textures; never sample an active attachment.
//! No persistent gameplay/material ownership and no CPU readback.
use wgpu::*;

pub(crate) struct WaterScene {
    color: Texture,
    depth: Texture,
    pub group: BindGroup,
    pub enabled: bool,
}
impl WaterScene {
    pub fn layout(device: &Device) -> BindGroupLayout {
        let entry = |binding, sample_type| BindGroupLayoutEntry {
            binding, visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture { sample_type, view_dimension: TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("Opaque water inputs"),
            entries: &[entry(0, TextureSampleType::Float { filterable: true }), entry(1, TextureSampleType::Depth)],
        })
    }
    pub fn new(device: &Device, layout: &BindGroupLayout, config: &SurfaceConfiguration, enabled: bool) -> Self {
        // A disabled path binds small valid placeholders, never samples them.
        let size = Extent3d { width: if enabled { config.width } else { 1 }, height: if enabled { config.height } else { 1 }, depth_or_array_layers: 1 };
        let texture = |label, format| device.create_texture(&TextureDescriptor {
            label: Some(label), size, mip_level_count: 1, sample_count: 1,
            dimension: TextureDimension::D2, format,
            usage: TextureUsages::TEXTURE_BINDING | if enabled { TextureUsages::COPY_DST } else { TextureUsages::empty() },
            view_formats: &[],
        });
        let color = texture("Opaque scene color", config.format);
        let depth = texture("Opaque scene depth", TextureFormat::Depth32Float);
        let color_view = color.create_view(&Default::default());
        let depth_view = depth.create_view(&Default::default());
        let group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Water scene snapshot"), layout,
            entries: &[BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&color_view) },
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&depth_view) }],
        });
        Self { color, depth, group, enabled }
    }
    pub fn copy(&self, encoder: &mut CommandEncoder, color: &Texture, depth: &Texture) {
        debug_assert!(self.enabled);
        let size = self.color.size();
        encoder.copy_texture_to_texture(color.as_image_copy(), self.color.as_image_copy(), size);
        let src = TexelCopyTextureInfo { texture: depth, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::DepthOnly };
        let dst = TexelCopyTextureInfo { texture: &self.depth, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::DepthOnly };
        encoder.copy_texture_to_texture(src, dst, size);
    }
}
