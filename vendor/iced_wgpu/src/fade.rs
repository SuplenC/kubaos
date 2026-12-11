//! KubaOS: fades. A run of layers drawn apart into a texture the frame's size, then laid over what
//! is under it at the strength a gradient gives each row or each column, or within a shape with rounded
//! corners: a group of widgets at one opacity, a view whose edges fade to nothing, or one cut to
//! its surface's corners.
use crate::Buffer;
use crate::core::{Rectangle, Size, Transformation};

use std::sync::{Arc, OnceLock};

/// Which way a fade's stops lie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Down,
    Across,
}

/// How strong a fade is at each place on the frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Strength {
    /// Along an axis: where each stop is, and its strength, in the order they come.
    Stops(Axis, [(f32, f32); 4]),
    /// Whole within a rectangle whose corners have this radius, and nothing past it.
    Rounded(Rectangle, f32),
}

impl Strength {
    fn moved(self, transformation: Transformation) -> Self {
        let translation = transformation.translation();
        let scale = transformation.scale_factor();

        match self {
            Self::Stops(axis, stops) => {
                let offset = match axis {
                    Axis::Down => translation.y,
                    Axis::Across => translation.x,
                };

                Self::Stops(
                    axis,
                    stops.map(|(at, alpha)| (at * scale + offset, alpha)),
                )
            }
            Self::Rounded(bounds, radius) => {
                Self::Rounded(bounds * transformation, radius * scale)
            }
        }
    }
}

/// What a layer that opens a fade carries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    pub strength: Strength,
    /// The first layer past the fade.
    pub end: usize,
}

impl Fade {
    pub fn new(
        strength: Strength,
        transformation: Transformation,
        end: usize,
    ) -> Self {
        Self {
            strength: strength.moved(transformation),
            end,
        }
    }

    fn instance(&self, scale_factor: f32) -> Instance {
        match self.strength {
            Strength::Stops(axis, stops) => Instance {
                at: stops.map(|(at, _)| at * scale_factor),
                alpha: stops.map(|(_, alpha)| alpha),
                kind: match axis {
                    Axis::Down => DOWN,
                    Axis::Across => ACROSS,
                },
            },
            Strength::Rounded(bounds, radius) => Instance {
                at: [bounds.x, bounds.y, bounds.width, bounds.height]
                    .map(|edge| edge * scale_factor),
                alpha: [radius * scale_factor, 0.0, 0.0, 0.0],
                kind: ROUNDED,
            },
        }
    }
}

// The kinds of strength, as `shader/fade.wgsl` tells them apart.
const DOWN: u32 = 0;
const ACROSS: u32 = 1;
const ROUNDED: u32 = 2;

/// A fade as its shader reads it: four stops, or a rectangle in `at` and its corners' radius first
/// in `alpha`.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Zeroable, bytemuck::Pod)]
struct Instance {
    at: [f32; 4],
    alpha: [f32; 4],
    kind: u32,
}

/// The pipeline, made the first time something fades, so an app that never does starts without it.
#[derive(Debug, Clone, Default)]
pub struct Pipeline {
    raw: Arc<OnceLock<Raw>>,
}

#[derive(Debug)]
struct Raw {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}

impl Pipeline {
    fn raw(&self, device: &wgpu::Device, format: wgpu::TextureFormat) -> &Raw {
        self.raw.get_or_init(|| Raw::new(device, format))
    }
}

impl Raw {
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("iced_wgpu::fade layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float {
                            filterable: false,
                        },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                }],
            });

        let pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("iced_wgpu::fade pipeline layout"),
                push_constant_ranges: &[],
                bind_group_layouts: &[&layout],
            });

        let shader =
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("iced_wgpu::fade shader"),
                source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(
                    include_str!("shader/fade.wgsl"),
                )),
            });

        let pipeline =
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("iced_wgpu::fade pipeline"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Instance>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array!(
                            0 => Float32x4,
                            1 => Float32x4,
                            2 => Uint32,
                        ),
                    }],
                    compilation_options:
                        wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        // What is drawn over a clear texture is premultiplied, whatever it was
                        // drawn with.
                        blend: Some(
                            wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
                        ),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options:
                        wgpu::PipelineCompilationOptions::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            });

        Self { pipeline, layout }
    }
}

/// A texture a fade is drawn into.
#[derive(Debug, Clone)]
struct Target {
    view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
    size: Size<u32>,
}

/// A window's fades: a texture for each that is inside another, and where their stops are.
#[derive(Debug, Default)]
pub struct State {
    targets: Vec<Target>,
    instances: Option<Buffer<Instance>>,
}

impl State {
    /// Makes what `fades`, in the order they are laid down, and `depth` of them one inside
    /// another, are drawn with. Textures no fade of this frame needs are let go: each is as large
    /// as the window, and a fade is seldom on.
    pub fn prepare(
        &mut self,
        pipeline: &Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        size: Size<u32>,
        scale_factor: f32,
        fades: &[Fade],
        depth: usize,
    ) {
        self.targets.truncate(depth);

        if fades.is_empty() {
            return;
        }

        let raw = pipeline.raw(device, format);

        self.targets.retain(|target| target.size == size);
        while self.targets.len() < depth {
            self.targets.push(Target::new(raw, device, format, size));
        }

        let instances: Vec<_> = fades
            .iter()
            .map(|fade| fade.instance(scale_factor))
            .collect();

        let buffer = self.instances.get_or_insert_with(|| {
            Buffer::new(
                device,
                "iced_wgpu::fade instances",
                instances.len(),
                wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            )
        });
        let _ = buffer.resize(device, instances.len());

        queue.write_buffer(&buffer.raw, 0, bytemuck::cast_slice(&instances));
    }

    /// The texture the fade `depth` deep in others is drawn into.
    pub fn view(&self, depth: usize) -> &wgpu::TextureView {
        &self.targets[depth].view
    }

    /// Lays the fade drawn at `depth`, the `index`th of the frame, over what `render_pass` draws
    /// to, within `bounds`.
    pub fn render(
        &self,
        pipeline: &Pipeline,
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        depth: usize,
        index: usize,
        bounds: Rectangle<u32>,
        render_pass: &mut wgpu::RenderPass<'_>,
    ) {
        let Some(instances) = &self.instances else {
            return;
        };

        render_pass.set_pipeline(&pipeline.raw(device, format).pipeline);
        render_pass.set_bind_group(0, &self.targets[depth].bind_group, &[]);
        render_pass.set_vertex_buffer(0, instances.slice(..));
        render_pass.set_scissor_rect(
            bounds.x,
            bounds.y,
            bounds.width,
            bounds.height,
        );
        render_pass.draw(0..3, index as u32..index as u32 + 1);
    }
}

impl Target {
    fn new(
        raw: &Raw,
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        size: Size<u32>,
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("iced_wgpu::fade target"),
            size: wgpu::Extent3d {
                width: size.width,
                height: size.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("iced_wgpu::fade bind group"),
            layout: &raw.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });

        Self {
            view,
            bind_group,
            size,
        }
    }
}
