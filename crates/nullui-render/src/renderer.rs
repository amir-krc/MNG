//! Executing a [`Plan`] on the GPU.

use std::collections::HashMap;

use nullui_core::Scene;
use nullui_text::{Raster, TextEngine};
use wgpu::util::DeviceExt;

use crate::blur::{Blur, filter_group, filter_layout};
use crate::gpu::{FORMAT, PipelineSpec, pipeline, sampled_entries, texture, uniform_entry};
use crate::{MAX_CLIPS, Plan, Step, begin, plan};

/// Identifies one rasterized run: text, then style, width, scale and color bits.
type TextKey = (String, [u32; 9]);

/// A rasterized run kept on the GPU while it stays on screen.
struct Glyphs {
    offset: [f32; 2],
    size: [f32; 2],
    /// Absent when there is nothing to draw.
    group: Option<wgpu::BindGroup>,
    used: bool,
}

/// Draws scenes. One renderer serves one device and one target format.
pub struct Renderer {
    shapes: wgpu::RenderPipeline,
    text: wgpu::RenderPipeline,
    glass: wgpu::RenderPipeline,
    present: wgpu::RenderPipeline,
    present_layout: wgpu::BindGroupLayout,
    globals_layout: wgpu::BindGroupLayout,
    sampled_layout: wgpu::BindGroupLayout,
    pub(crate) linear: wgpu::Sampler,
    nearest: wgpu::Sampler,
    blur: Blur,
    canvas: Option<wgpu::Texture>,
    cache: HashMap<TextKey, Glyphs>,
    pub(crate) images: crate::images::Images,
    image: wgpu::RenderPipeline,
    srgb: bool,
}

impl Renderer {
    /// Builds the pipelines for targets of `format`.
    #[must_use]
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let module = |name, source: String| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(name),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            })
        };
        let common = include_str!("common.wgsl");
        let shape = module("shape", [common, include_str!("shape.wgsl")].concat());
        let text = module("text", [common, include_str!("text.wgsl")].concat());
        let glass = module("glass", [common, include_str!("glass.wgsl")].concat());
        let image = module("image", [common, include_str!("image.wgsl")].concat());
        let filter = module("filter", include_str!("filter.wgsl").into());
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[uniform_entry(0), uniform_entry(1)],
        });
        let sampled_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &sampled_entries(0),
        });
        let plain = [Some(&globals_layout)];
        let sampled = [Some(&globals_layout), Some(&sampled_layout)];
        let quads = |shader, fragment, layouts| {
            pipeline(
                device,
                &PipelineSpec {
                    shader,
                    fragment,
                    layouts,
                    format: FORMAT,
                    quads: true,
                },
            )
        };
        let present_layout = filter_layout(device);
        let present = pipeline(
            device,
            &PipelineSpec {
                shader: &filter,
                fragment: "present",
                layouts: &[Some(&present_layout)],
                format,
                quads: false,
            },
        );
        let sampler = |filter| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                mag_filter: filter,
                min_filter: filter,
                ..Default::default()
            })
        };
        Self {
            shapes: quads(&shape, "shape", &plain),
            text: quads(&text, "text", &sampled),
            glass: quads(&glass, "glass", &sampled),
            image: quads(&image, "image", &sampled),
            present,
            present_layout,
            globals_layout,
            sampled_layout,
            linear: sampler(wgpu::FilterMode::Linear),
            nearest: sampler(wgpu::FilterMode::Nearest),
            blur: Blur::new(device, &filter),
            canvas: None,
            cache: HashMap::new(),
            images: Default::default(),
            srgb: format.remove_srgb_suffix() != format,
        }
    }

    /// Draws `scene` into `target`, which is `size` physical pixels, with
    /// `scale` pixels per point. The background is black where nothing is drawn.
    #[expect(clippy::too_many_arguments, reason = "the frame's inputs")]
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        text: &mut TextEngine,
        scene: &Scene,
        scale: f32,
        size: (u32, u32),
        target: &wgpu::TextureView,
    ) {
        let (width, height) = (size.0.max(1), size.1.max(1));
        let canvas = match &self.canvas {
            Some(canvas) if (canvas.width(), canvas.height()) == (width, height) => canvas.clone(),
            _ => {
                let canvas = texture(device, width, height);
                self.blur.resize(device, width, height);
                self.canvas = Some(canvas.clone());
                canvas
            }
        };
        let mut plan = plan(scene, scale);
        let texts = self.prepare_text(device, queue, text, &mut plan, scale);
        let pictures = self.prepare_images(device, queue, &plan);
        let globals = self.globals(device, &plan, [width as f32, height as f32], scale);
        let instances = (!plan.instances.is_empty()).then(|| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&plan.instances),
                usage: wgpu::BufferUsages::VERTEX,
            })
        });
        let view = canvas.create_view(&Default::default());
        let mut encoder = device.create_command_encoder(&Default::default());
        drop(begin(
            &mut encoder,
            &view,
            wgpu::LoadOp::Clear(wgpu::Color::BLACK),
        ));

        let mut steps = plan.steps.iter().peekable();
        while let Some(instances) = &instances {
            if steps.peek().is_none() {
                break;
            }
            // Glass reads the canvas, so it is blurred before the pass opens.
            let backdrop = match steps.peek() {
                Some(&&Step::Glass(index)) => {
                    let quad = &plan.instances[index as usize];
                    let sigma = quad.params[1] * 0.5;
                    let reach = sigma * 3.0 + 48.0 * scale;
                    let [x, y, w, h] = quad.rect;
                    let region = [x - reach, y - reach, x + w + reach, y + h + reach];
                    let image =
                        self.blur
                            .run(device, &mut encoder, &self.linear, &canvas, region, sigma);
                    Some(self.sampled(device, &image, &self.linear))
                }
                _ => None,
            };
            let mut pass = begin(&mut encoder, &view, wgpu::LoadOp::Load);
            pass.set_bind_group(0, &globals, &[]);
            pass.set_vertex_buffer(0, instances.slice(..));
            if let (Some(group), Some(&Step::Glass(index))) = (&backdrop, steps.peek().copied()) {
                pass.set_pipeline(&self.glass);
                pass.set_bind_group(1, group, &[]);
                pass.draw(0..4, index..index + 1);
                steps.next();
            }
            while let Some(step) = steps.next_if(|step| !matches!(step, Step::Glass(_))) {
                match step {
                    Step::Shapes(run) => {
                        pass.set_pipeline(&self.shapes);
                        pass.draw(0..4, run.clone());
                    }
                    Step::Text { instance, .. } => {
                        if let Some(group) = texts.get(instance) {
                            pass.set_pipeline(&self.text);
                            pass.set_bind_group(1, group, &[]);
                            pass.draw(0..4, *instance..*instance + 1);
                        }
                    }
                    Step::Image { instance, .. } => {
                        if let Some(group) = pictures.get(instance) {
                            pass.set_pipeline(&self.image);
                            pass.set_bind_group(1, group, &[]);
                            pass.draw(0..4, *instance..*instance + 1);
                        }
                    }
                    Step::Glass(_) => {}
                }
            }
        }

        let settings = [0.0, 0.0, 0.0, f32::from(u8::from(self.srgb))];
        let group = filter_group(
            device,
            &self.present_layout,
            &canvas,
            &self.nearest,
            settings,
        );
        {
            let mut pass = begin(
                &mut encoder,
                target,
                wgpu::LoadOp::Clear(wgpu::Color::BLACK),
            );
            pass.set_pipeline(&self.present);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit([encoder.finish()]);
    }

    /// Rasterizes new runs, places every text quad and drops unused bitmaps.
    fn prepare_text(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        engine: &mut TextEngine,
        plan: &mut Plan,
        scale: f32,
    ) -> HashMap<u32, wgpu::BindGroup> {
        let mut groups = HashMap::new();
        for step in &plan.steps {
            let Step::Text {
                instance,
                text,
                style,
                rect,
                color,
            } = step
            else {
                continue;
            };
            let bits = [
                style.size,
                style.line_height,
                f32::from(style.weight),
                rect.size.width,
                scale,
                color.r,
                color.g,
                color.b,
                color.a,
            ]
            .map(f32::to_bits);
            let key = (text.clone(), bits);
            if !self.cache.contains_key(&key) {
                let raster = engine.rasterize(text, *style, rect.size.width, scale, *color);
                let glyphs = self.upload(device, queue, &raster);
                self.cache.insert(key.clone(), glyphs);
            }
            let Some(glyphs) = self.cache.get_mut(&key) else {
                continue;
            };
            glyphs.used = true;
            // Whole pixels keep the glyphs sharp.
            let x = (rect.origin.x * scale).round() + glyphs.offset[0];
            let y = (rect.origin.y * scale).round() + glyphs.offset[1];
            plan.instances[*instance as usize].rect = [x, y, glyphs.size[0], glyphs.size[1]];
            if let Some(group) = &glyphs.group {
                groups.insert(*instance, group.clone());
            }
        }
        self.cache
            .retain(|_, glyphs| std::mem::take(&mut glyphs.used));
        groups
    }

    fn upload(&self, device: &wgpu::Device, queue: &wgpu::Queue, raster: &Raster) -> Glyphs {
        let limit = device.limits().max_texture_dimension_2d;
        let fits = (1..=limit).contains(&raster.width) && (1..=limit).contains(&raster.height);
        let group = fits.then(|| {
            let image = texture(device, raster.width, raster.height);
            queue.write_texture(
                image.as_image_copy(),
                &raster.pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(raster.width * 4),
                    rows_per_image: None,
                },
                image.size(),
            );
            self.sampled(
                device,
                &image.create_view(&Default::default()),
                &self.nearest,
            )
        });
        Glyphs {
            offset: [raster.x as f32, raster.y as f32],
            size: [raster.width as f32, raster.height as f32],
            group,
            used: false,
        }
    }

    pub(crate) fn sampled(
        &self,
        device: &wgpu::Device,
        view: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.sampled_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    fn globals(
        &self,
        device: &wgpu::Device,
        plan: &Plan,
        viewport: [f32; 2],
        scale: f32,
    ) -> wgpu::BindGroup {
        let uniform = |contents: &[u8]| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents,
                usage: wgpu::BufferUsages::UNIFORM,
            })
        };
        let frame = uniform(bytemuck::cast_slice(&[
            viewport[0],
            viewport[1],
            0.0,
            scale,
        ]));
        let mut clips = plan.clips.clone();
        clips.resize(MAX_CLIPS * 2, [0.0; 4]);
        let clips = uniform(bytemuck::cast_slice(&clips));
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.globals_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: frame.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: clips.as_entire_binding(),
                },
            ],
        })
    }
}
