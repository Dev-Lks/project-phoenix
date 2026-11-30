//! PHOENIX PATCH (blur): `backdrop-filter: blur(sigma)` for the wgpu renderer.
//!
//! For each `BackdropBlur` the main pass is ended, the frame region under the blur is
//! copied out, blurred by two separable gaussian passes at a resolution where the
//! deviation is 2 to 4 texels (mirrored edges, like Chromium), and the main pass resumes
//! with a composite clipped to the rounded rectangle. Nothing is created until the first
//! blur, so scenes without one draw exactly as before.

use bytemuck::{Pod, Zeroable};
use gpui::{BackdropBlur, DevicePixels, Size};
use std::num::NonZeroU64;

const SLOT: u64 = 256;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
struct BlurParams {
    step: [f32; 2],
    spread: [f32; 2],
    sigma: f32,
    radius: f32,
    viewport: [f32; 2],
    bounds: [f32; 4],
    clip: [f32; 4],
    radii: [f32; 4],
    region: [f32; 4],
    opacity: f32,
    pad: [f32; 3],
}

struct Targets {
    size: (u32, u32, u32, u32),
    source: wgpu::Texture,
    source_view: wgpu::TextureView,
    first_view: wgpu::TextureView,
    second_view: wgpu::TextureView,
    _first: wgpu::Texture,
    _second: wgpu::Texture,
}

/// The region of a blur, in whole device pixels, and its downscale factor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Plan {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub factor: u32,
    pub deviation: f32,
}

impl Plan {
    pub(crate) fn new(blur: &BackdropBlur, viewport: Size<DevicePixels>) -> Option<Self> {
        let bounds = blur.bounds.intersect(&blur.content_mask.bounds);
        let x0 = bounds.origin.x.0.floor().max(0.0);
        let y0 = bounds.origin.y.0.floor().max(0.0);
        let x1 = (bounds.origin.x.0 + bounds.size.width.0).ceil().min(viewport.width.0 as f32);
        let y1 = (bounds.origin.y.0 + bounds.size.height.0).ceil().min(viewport.height.0 as f32);
        if x1 - x0 < 1.0 || y1 - y0 < 1.0 || blur.sigma <= 0.0 {
            return None;
        }
        let (factor, deviation) = gpui::image_blur::working_scale(blur.sigma);
        Some(Self {
            x: x0 as u32,
            y: y0 as u32,
            width: (x1 - x0) as u32,
            height: (y1 - y0) as u32,
            factor,
            deviation,
        })
    }

    pub(crate) fn reduced(&self) -> (u32, u32) {
        (
            self.width.div_ceil(self.factor).max(1),
            self.height.div_ceil(self.factor).max(1),
        )
    }
}

pub(crate) struct Blurrer {
    layout: wgpu::BindGroupLayout,
    blur: wgpu::RenderPipeline,
    composite: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    params: wgpu::Buffer,
    params_slots: u64,
    targets: Vec<Targets>,
    format: wgpu::TextureFormat,
}

impl Blurrer {
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("backdrop_blur"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders_blur.wgsl").into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("backdrop_blur_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: NonZeroU64::new(std::mem::size_of::<BlurParams>() as u64),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("backdrop_blur_pipeline_layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |name: &str, vs: &str, fs: &str, blend: Option<wgpu::BlendState>, topology| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(name),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(vs),
                    buffers: &[],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fs),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let blur = pipeline(
            "backdrop_blur_pass",
            "vs_full",
            "fs_blur",
            None,
            wgpu::PrimitiveTopology::TriangleList,
        );
        let composite = pipeline(
            "backdrop_blur_composite",
            "vs_composite",
            "fs_composite",
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            wgpu::PrimitiveTopology::TriangleStrip,
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("backdrop_blur_sampler"),
            address_mode_u: wgpu::AddressMode::MirrorRepeat,
            address_mode_v: wgpu::AddressMode::MirrorRepeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let params_slots = 12;
        let params = Self::params_buffer(device, params_slots);
        Self {
            layout,
            blur,
            composite,
            sampler,
            params,
            params_slots,
            targets: Vec::new(),
            format,
        }
    }

    fn params_buffer(device: &wgpu::Device, slots: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("backdrop_blur_params"),
            size: slots * SLOT,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    pub(crate) fn begin_frame(&mut self, device: &wgpu::Device, blurs: usize) {
        let needed = (blurs as u64 * 3).max(3);
        if needed > self.params_slots {
            self.params_slots = needed.next_power_of_two();
            self.params = Self::params_buffer(device, self.params_slots);
        }
        self.targets.truncate(blurs.max(1));
    }

    fn targets(&mut self, device: &wgpu::Device, index: usize, plan: &Plan) -> &Targets {
        let (w, h) = plan.reduced();
        let size = (plan.width, plan.height, w, h);
        let fresh = self.targets.get(index).is_none_or(|t| t.size != size);
        if fresh {
            let texture = |label, width, height, usage| {
                device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.format,
                    usage,
                    view_formats: &[],
                })
            };
            let source = texture(
                "backdrop_blur_source",
                plan.width,
                plan.height,
                wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            );
            let pass = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
            let first = texture("backdrop_blur_first", w, h, pass);
            let second = texture("backdrop_blur_second", w, h, pass);
            let view = |t: &wgpu::Texture| t.create_view(&wgpu::TextureViewDescriptor::default());
            let targets = Targets {
                size,
                source_view: view(&source),
                first_view: view(&first),
                second_view: view(&second),
                source,
                _first: first,
                _second: second,
            };
            if index < self.targets.len() {
                self.targets[index] = targets;
            } else {
                self.targets.push(targets);
            }
        }
        &self.targets[index.min(self.targets.len() - 1)]
    }

    fn bind(&self, device: &wgpu::Device, slot: u64, view: &wgpu::TextureView) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("backdrop_blur_bind_group"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &self.params,
                        offset: slot * SLOT,
                        size: NonZeroU64::new(std::mem::size_of::<BlurParams>() as u64),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        })
    }

    /// Copies and blurs the region under `blur` (the main pass must be ended), and returns
    /// the bind group the composite draws with.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn blur(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        frame: &wgpu::Texture,
        viewport: Size<DevicePixels>,
        index: usize,
        blur: &BackdropBlur,
    ) -> Option<wgpu::BindGroup> {
        let plan = Plan::new(blur, viewport)?;
        if (index as u64 + 1) * 3 > self.params_slots {
            return None;
        }
        let (_, h) = plan.reduced();
        let targets = self.targets(device, index, &plan);
        let source = targets.source.clone();
        let (source_view, first_view, second_view) = (
            targets.source_view.clone(),
            targets.first_view.clone(),
            targets.second_view.clone(),
        );
        encoder.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo {
                texture: frame,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: plan.x,
                    y: plan.y,
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyTextureInfo {
                texture: &source,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d {
                width: plan.width,
                height: plan.height,
                depth_or_array_layers: 1,
            },
        );
        let radius = (plan.deviation * 3.0).ceil();
        let factor = plan.factor as f32;
        let spread = if plan.factor > 1 { 0.25 * factor / plan.height as f32 } else { 0.0 };
        let horizontal = BlurParams {
            step: [factor / plan.width as f32, 0.0],
            spread: [0.0, spread],
            sigma: plan.deviation,
            radius,
            ..Default::default()
        };
        let vertical = BlurParams {
            step: [0.0, 1.0 / h as f32],
            spread: [0.0, 0.0],
            sigma: plan.deviation,
            radius,
            ..Default::default()
        };
        let b = blur.bounds;
        let c = blur.content_mask.bounds;
        let r = blur.corner_radii;
        let composite = BlurParams {
            viewport: [viewport.width.0 as f32, viewport.height.0 as f32],
            bounds: [b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0],
            clip: [c.origin.x.0, c.origin.y.0, c.size.width.0, c.size.height.0],
            radii: [r.top_left.0, r.top_right.0, r.bottom_right.0, r.bottom_left.0],
            region: [
                plan.x as f32,
                plan.y as f32,
                1.0 / plan.width as f32,
                1.0 / plan.height as f32,
            ],
            opacity: blur.opacity,
            ..Default::default()
        };
        let base = index as u64 * 3;
        for (i, params) in [horizontal, vertical, composite].iter().enumerate() {
            queue.write_buffer(&self.params, (base + i as u64) * SLOT, bytemuck::bytes_of(params));
        }
        for (slot, input, output) in [(base, &source_view, &first_view), (base + 1, &first_view, &second_view)] {
            let group = self.bind(device, slot, input);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("backdrop_blur_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: output,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });
            pass.set_pipeline(&self.blur);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        Some(self.bind(device, base + 2, &second_view))
    }

    pub(crate) fn composite(&self, pass: &mut wgpu::RenderPass<'_>, group: &wgpu::BindGroup) {
        pass.set_pipeline(&self.composite);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..4, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Bounds, ContentMask, ScaledPixels, point, size};

    fn blur(x: f32, y: f32, w: f32, h: f32, sigma: f32) -> BackdropBlur {
        let bounds = Bounds {
            origin: point(ScaledPixels(x), ScaledPixels(y)),
            size: size(ScaledPixels(w), ScaledPixels(h)),
        };
        BackdropBlur {
            sigma,
            bounds,
            content_mask: ContentMask { bounds },
            opacity: 1.0,
            ..Default::default()
        }
    }

    #[test]
    fn plan_rounds_out_and_clamps_to_the_viewport() {
        let viewport = size(DevicePixels(100), DevicePixels(50));
        let plan = Plan::new(&blur(10.5, -4.0, 200.0, 20.2, 12.0), viewport).unwrap();
        assert_eq!((plan.x, plan.y, plan.width, plan.height), (10, 0, 90, 17));
        assert_eq!((plan.factor, plan.deviation), (4, 3.0));
        assert_eq!(plan.reduced(), (23, 5));
        assert!(Plan::new(&blur(0.0, 0.0, 10.0, 10.0, 0.0), viewport).is_none());
        assert!(Plan::new(&blur(120.0, 0.0, 10.0, 10.0, 4.0), viewport).is_none());
    }
}
