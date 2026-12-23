//! What every `Canvas` draws with, made once: the shader, the sprites and the
//! letters.

use std::sync::Mutex;

use wgpu::util::{DeviceExt, TextureDataOrder};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingResource, BindingType, BlendState, ColorTargetState, ColorWrites,
    Extent3d, FragmentState, MultisampleState, PipelineLayoutDescriptor, PrimitiveState,
    RenderPipeline, RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor,
    ShaderStages, Texture, TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType,
    TextureUsages, TextureViewDimension, VertexState, include_wgsl,
};

use crate::canvas::VERTEX;
use crate::gpu::Gpu;
use crate::letters::Letters;
use crate::pixels::Pixels;

/// The format of sprites and the game's canvas. It isn't an sRGB one, so
/// colours are blended as the numbers they are stored as.
pub const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

/// What can be drawn onto. A window takes the first of these that it offers.
pub(crate) const TARGET_FORMATS: [TextureFormat; 2] = [TextureFormat::Bgra8Unorm, FORMAT];

/// A texture that a `Canvas` can draw.
#[derive(Debug, Clone)]
pub struct Sprite {
    pub texture: Texture,
    pub(crate) bind_group: BindGroup,
}

impl Sprite {
    pub fn width(&self) -> f32 {
        self.texture.width() as f32
    }
    pub fn height(&self) -> f32 {
        self.texture.height() as f32
    }
}

#[derive(Debug)]
pub struct Painter {
    pub(crate) gpu: Gpu,
    layout: BindGroupLayout,
    sampler: Sampler,
    /// One for each of `TARGET_FORMATS`.
    pipelines: [RenderPipeline; 2],
    /// One white pixel, for rectangles and lines.
    pub(crate) white: Sprite,
    /// Behind a lock because a `Canvas` only borrows the `Painter`, and may
    /// need a new letter at any point.
    pub(crate) letters: Mutex<Letters>,
}

impl Painter {
    pub fn new(gpu: &Gpu) -> Self {
        let device = &gpu.device;
        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("sprite"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: false },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::NonFiltering),
                    count: None,
                },
            ],
        });
        // The defaults are nearest filtering, and the edge pixel past an edge.
        let sampler = device.create_sampler(&SamplerDescriptor::default());
        let shader = device.create_shader_module(include_wgsl!("canvas.wgsl"));
        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("canvas"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipelines = TARGET_FORMATS.map(|format| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some("canvas"),
                layout: Some(&pipeline_layout),
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some("vertex"),
                    compilation_options: Default::default(),
                    buffers: &[Some(VERTEX)],
                },
                // Triangles, and both of their sides are drawn.
                primitive: PrimitiveState::default(),
                depth_stencil: None,
                multisample: MultisampleState::default(),
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some("fragment"),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState {
                        format,
                        // Something half transparent over an opaque canvas
                        // leaves the canvas opaque.
                        blend: Some(BlendState::ALPHA_BLENDING),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        });
        let white = new_sprite(gpu, &layout, &sampler, &Pixels::new(1, 1, vec![255; 4]));
        Self {
            gpu: gpu.clone(),
            layout,
            sampler,
            pipelines,
            white,
            letters: Mutex::default(),
        }
    }

    pub fn sprite(&self, pixels: &Pixels) -> Sprite {
        new_sprite(&self.gpu, &self.layout, &self.sampler, pixels)
    }

    /// A texture to draw onto, which can then be drawn as a sprite and read
    /// back. It holds nothing useful until a `Canvas` has finished on it.
    pub fn target(&self, width: u32, height: u32) -> Sprite {
        let texture = self.gpu.device.create_texture(&TextureDescriptor {
            usage: TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_SRC,
            ..texture_descriptor(width, height)
        });
        with_bind_group(&self.gpu, &self.layout, &self.sampler, texture)
    }

    pub(crate) fn pipeline(&self, format: TextureFormat) -> &RenderPipeline {
        let index = TARGET_FORMATS
            .iter()
            .position(|f| *f == format)
            .unwrap_or_else(|| panic!("Graphics Error: Can't draw onto a {format:?} texture."));
        &self.pipelines[index]
    }
}

fn new_sprite(gpu: &Gpu, layout: &BindGroupLayout, sampler: &Sampler, pixels: &Pixels) -> Sprite {
    let texture = gpu.device.create_texture_with_data(
        &gpu.queue,
        &texture_descriptor(pixels.width, pixels.height),
        TextureDataOrder::default(),
        &pixels.bytes,
    );
    with_bind_group(gpu, layout, sampler, texture)
}

fn texture_descriptor(width: u32, height: u32) -> TextureDescriptor<'static> {
    TextureDescriptor {
        label: Some("sprite"),
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: FORMAT,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    }
}

fn with_bind_group(
    gpu: &Gpu,
    layout: &BindGroupLayout,
    sampler: &Sampler,
    texture: Texture,
) -> Sprite {
    let view = texture.create_view(&Default::default());
    let bind_group = gpu.device.create_bind_group(&BindGroupDescriptor {
        label: Some("sprite"),
        layout,
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: BindingResource::TextureView(&view),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::Sampler(sampler),
            },
        ],
    });
    Sprite {
        texture,
        bind_group,
    }
}
