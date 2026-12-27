//! The wgpu renderer for NullUI draw commands.
//!
//! A frame is composed on an internal canvas, because glass has to read what is
//! already drawn, and is then copied to the target.

mod blur;
mod gpu;
mod images;
mod plan;
mod renderer;

pub use blur::blur_plan;
pub use plan::{Instance, MAX_CLIPS, Plan, Step, plan};
pub use renderer::Renderer;

/// Starts a render pass with one color target.
pub(crate) fn begin<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPass<'a> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}
