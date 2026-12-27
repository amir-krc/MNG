//! Pictures kept on the GPU while they stay on screen.

use std::collections::HashMap;
use std::sync::Arc;

use nullui_core::Bitmap;

use crate::gpu::texture;
use crate::{Plan, Renderer, Step};

/// Keyed by address; holding the bitmap keeps the address its own.
pub(crate) type Images = HashMap<usize, (Arc<Bitmap>, wgpu::BindGroup, bool)>;

impl Renderer {
    /// Uploads new pictures and returns what each quad samples.
    pub(crate) fn prepare_images(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        plan: &Plan,
    ) -> HashMap<u32, wgpu::BindGroup> {
        let mut groups = HashMap::new();
        let limit = device.limits().max_texture_dimension_2d;
        for step in &plan.steps {
            let Step::Image { instance, image } = step else {
                continue;
            };
            let fits = (1..=limit).contains(&image.width)
                && (1..=limit).contains(&image.height)
                && image.pixels.len() == image.width as usize * image.height as usize * 4;
            if !fits {
                continue;
            }
            let key = Arc::as_ptr(image) as usize;
            if !self.images.contains_key(&key) {
                let target = texture(device, image.width, image.height);
                queue.write_texture(
                    target.as_image_copy(),
                    &image.pixels,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(image.width * 4),
                        rows_per_image: None,
                    },
                    target.size(),
                );
                let view = target.create_view(&Default::default());
                let group = self.sampled(device, &view, &self.linear);
                self.images.insert(key, (image.clone(), group, false));
            }
            if let Some((_, group, used)) = self.images.get_mut(&key) {
                *used = true;
                groups.insert(*instance, group.clone());
            }
        }
        self.images.retain(|_, (_, _, used)| std::mem::take(used));
        groups
    }
}
