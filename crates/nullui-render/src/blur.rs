//! The blurred copy of the canvas that a pane of glass looks through.

use crate::gpu::{PipelineSpec, pipeline, sampled_entries, texture, uniform_entry};

/// Most halvings before the Gaussian.
const LEVELS: usize = 6;

/// Picks how many halvings to take and the Gaussian width left to do there.
#[must_use]
pub fn blur_plan(sigma: f32) -> (usize, f32) {
    let mut level = 0;
    let mut rest = sigma.max(0.0);
    while rest > 4.0 && level + 1 < LEVELS {
        rest /= 2.0;
        level += 1;
    }
    (level, rest)
}

/// A region of the canvas in physical pixels: x, y, right, bottom.
pub(crate) type Region = [f32; 4];

struct Level {
    width: u32,
    height: u32,
    image: wgpu::Texture,
    scratch: wgpu::Texture,
}

/// Pipelines and textures for blurring the canvas.
pub(crate) struct Blur {
    layout: wgpu::BindGroupLayout,
    halve: wgpu::RenderPipeline,
    gaussian: wgpu::RenderPipeline,
    levels: Vec<Level>,
}

impl Blur {
    pub(crate) fn new(device: &wgpu::Device, shader: &wgpu::ShaderModule) -> Self {
        let layout = filter_layout(device);
        let layouts = [Some(&layout)];
        let build = |fragment| {
            pipeline(
                device,
                &PipelineSpec {
                    shader,
                    fragment,
                    layouts: &layouts,
                    format: crate::gpu::FORMAT,
                    quads: false,
                },
            )
        };
        let (halve, gaussian) = (build("halve"), build("gaussian"));
        Self {
            layout,
            halve,
            gaussian,
            levels: Vec::new(),
        }
    }

    pub(crate) fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        self.levels = (0..LEVELS)
            .map(|level| {
                let width = width.div_ceil(1 << level).max(1);
                let height = height.div_ceil(1 << level).max(1);
                Level {
                    width,
                    height,
                    image: texture(device, width, height),
                    scratch: texture(device, width, height),
                }
            })
            .collect();
    }

    /// Blurs `region` of `canvas` by `sigma` pixels and returns the result.
    pub(crate) fn run(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        sampler: &wgpu::Sampler,
        canvas: &wgpu::Texture,
        region: Region,
        sigma: f32,
    ) -> wgpu::TextureView {
        let (last, rest) = blur_plan(sigma);
        encoder.copy_texture_to_texture(
            canvas.as_image_copy(),
            self.levels[0].image.as_image_copy(),
            canvas.size(),
        );
        for level in 1..=last {
            let source = &self.levels[level - 1];
            let step = [0.5 / source.width as f32, 0.5 / source.height as f32];
            self.pass(
                device,
                encoder,
                sampler,
                &self.halve,
                (&source.image, &self.levels[level].image),
                [step[0], step[1], 0.0, 0.0],
                scissor(region, level, &self.levels[level]),
            );
        }
        let level = &self.levels[last];
        if rest >= 0.3 {
            let across = [1.0 / level.width as f32, 0.0, rest, 0.0];
            let down = [0.0, 1.0 / level.height as f32, rest, 0.0];
            let area = scissor(region, last, level);
            for (from, to, settings) in [
                (&level.image, &level.scratch, across),
                (&level.scratch, &level.image, down),
            ] {
                self.pass(
                    device,
                    encoder,
                    sampler,
                    &self.gaussian,
                    (from, to),
                    settings,
                    area,
                );
            }
        }
        level.image.create_view(&Default::default())
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "one private call site per pass kind"
    )]
    fn pass(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        sampler: &wgpu::Sampler,
        pipeline: &wgpu::RenderPipeline,
        (from, to): (&wgpu::Texture, &wgpu::Texture),
        settings: [f32; 4],
        [x, y, width, height]: [u32; 4],
    ) {
        let group = filter_group(device, &self.layout, from, sampler, settings);
        let view = to.create_view(&Default::default());
        let mut pass = crate::begin(encoder, &view, wgpu::LoadOp::Load);
        pass.set_scissor_rect(x, y, width, height);
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// The part of a level that covers `region`, with a texel of slack.
fn scissor(region: Region, level: usize, size: &Level) -> [u32; 4] {
    let factor = (1 << level) as f32;
    let low = |value: f32, limit: u32| {
        ((value / factor).floor() - 2.0).clamp(0.0, limit as f32 - 1.0) as u32
    };
    let high =
        |value: f32, limit: u32| ((value / factor).ceil() + 2.0).clamp(1.0, limit as f32) as u32;
    let (x, y) = (low(region[0], size.width), low(region[1], size.height));
    [
        x,
        y,
        high(region[2], size.width).saturating_sub(x).max(1),
        high(region[3], size.height).saturating_sub(y).max(1),
    ]
}

/// Layout of the full-screen passes: settings, source and sampler.
pub(crate) fn filter_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let [image, sampler] = sampled_entries(1);
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[uniform_entry(0), image, sampler],
    })
}

/// Binds one source for a full-screen pass.
pub(crate) fn filter_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    source: &wgpu::Texture,
    sampler: &wgpu::Sampler,
    settings: [f32; 4],
) -> wgpu::BindGroup {
    use wgpu::util::DeviceExt;
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::bytes_of(&settings),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(
                    &source.create_view(&Default::default()),
                ),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}
