//! The GPU surface of the current window.

use std::sync::Arc;

use nullui_core::Scene;
use nullui_render::Renderer;
use nullui_text::TextEngine;
use winit::event_loop::OwnedDisplayHandle;
use winit::window::Window;

use crate::Error;

struct Target {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
}

pub(crate) struct Gpu {
    instance: wgpu::Instance,
    target: Option<Target>,
}

impl Gpu {
    pub(crate) fn new(display: OwnedDisplayHandle) -> Self {
        let descriptor = wgpu::InstanceDescriptor::new_with_display_handle(Box::new(display));
        Self {
            instance: wgpu::Instance::new(descriptor),
            target: None,
        }
    }

    pub(crate) fn detach(&mut self) {
        self.target = None;
    }

    pub(crate) fn attach(&mut self, window: Arc<Window>) -> Result<(), Error> {
        if self.target.is_some() {
            return Ok(());
        }
        let size = window.inner_size();
        let surface = self.instance.create_surface(window)?;
        let adapter =
            pollster::block_on(self.instance.request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            }))?;
        let limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                required_limits: limits,
                ..Default::default()
            }))?;
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("the adapter cannot present to this window")?;
        // Colors are already sRGB, so prefer a format that stores them as is.
        let formats = surface.get_capabilities(&adapter).formats;
        if let Some(plain) = formats.iter().find(|f| f.remove_srgb_suffix() == **f) {
            config.format = *plain;
        }
        surface.configure(&device, &config);
        let renderer = Renderer::new(&device, config.format);
        self.target = Some(Target {
            surface,
            config,
            device,
            queue,
            renderer,
        });
        Ok(())
    }

    /// Draws and presents. Returns false when there was nothing to draw on.
    pub(crate) fn draw(
        &mut self,
        window: &Window,
        text: &mut TextEngine,
        scene: &Scene,
        scale: f32,
    ) -> bool {
        let Some(target) = &mut self.target else {
            return false;
        };
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 {
            return false;
        }
        if (size.width, size.height) != (target.config.width, target.config.height) {
            target.config.width = size.width;
            target.config.height = size.height;
            target.surface.configure(&target.device, &target.config);
        }
        use wgpu::CurrentSurfaceTexture as Current;
        let frame = match target.surface.get_current_texture() {
            Current::Success(frame) | Current::Suboptimal(frame) => frame,
            Current::Outdated | Current::Lost => {
                target.surface.configure(&target.device, &target.config);
                window.request_redraw();
                return false;
            }
            _ => return false,
        };
        let view = frame.texture.create_view(&Default::default());
        target.renderer.render(
            &target.device,
            &target.queue,
            text,
            scene,
            scale,
            (size.width, size.height),
            &view,
        );
        window.pre_present_notify();
        target.queue.present(frame);
        true
    }
}
