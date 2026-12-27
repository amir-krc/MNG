//! Turning a [`Scene`] into instances, clips and an ordered list of draws.
//! Pure data, so it is testable without a GPU.

use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use nullui_core::{Bitmap, Color, DrawCmd, Rect, Scene, TextStyle};

/// Most clips one frame can use; later ones reuse their parent.
pub const MAX_CLIPS: usize = 64;

/// One quad as the shaders read it, in physical pixels.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Instance {
    /// x, y, width, height.
    pub rect: [f32; 4],
    /// Corner radius, blur, refraction, kind.
    pub params: [f32; 4],
    /// Straight-alpha sRGB.
    pub color: [f32; 4],
    /// Clip index, shadow offset x and y, unused.
    pub extra: [f32; 4],
}

/// One step of drawing a frame.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// Fills and shadows: a run of instances.
    Shapes(std::ops::Range<u32>),
    /// One pane of glass; everything before it must already be drawn.
    Glass(u32),
    /// A picture.
    Image {
        /// Its quad.
        instance: u32,
        /// The pixels.
        image: Arc<Bitmap>,
    },
    /// A run of text, still in points, to rasterize.
    Text {
        /// Where its quad goes once the bitmap is known.
        instance: u32,
        /// Content.
        text: String,
        /// Typography.
        style: TextStyle,
        /// Bounds in points.
        rect: Rect,
        /// Glyph color.
        color: Color,
    },
}

/// A frame ready for the GPU.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// Quads, indexed by the steps.
    pub instances: Vec<Instance>,
    /// Draw order.
    pub steps: Vec<Step>,
    /// Pairs of vectors: rectangle, then radius and parent. Entry 0 is unused.
    pub clips: Vec<[f32; 4]>,
}

/// Converts `scene` to physical pixels at `scale`.
#[must_use]
pub fn plan(scene: &Scene, scale: f32) -> Plan {
    let mut plan = Plan {
        instances: Vec::new(),
        steps: Vec::new(),
        clips: vec![[0.0; 4]; 2],
    };
    let mut open: Vec<usize> = Vec::new();
    let px = |rect: Rect| {
        [
            rect.origin.x * scale,
            rect.origin.y * scale,
            rect.size.width * scale,
            rect.size.height * scale,
        ]
    };
    let rgba = |color: Color| [color.r, color.g, color.b, color.a];
    for command in &scene.commands {
        let clip = open.last().copied().unwrap_or(0);
        let extra = [clip as f32, 0.0, 0.0, 0.0];
        let index = plan.instances.len() as u32;
        match command {
            DrawCmd::Fill {
                rect,
                radius,
                color,
            } => plan.shape(Instance {
                rect: px(*rect),
                params: [radius * scale, 0.0, 0.0, 0.0],
                color: rgba(*color),
                extra,
            }),
            DrawCmd::Shadow {
                rect,
                radius,
                blur,
                offset,
                color,
            } => plan.shape(Instance {
                rect: px(*rect),
                params: [radius * scale, blur * scale, 0.0, 1.0],
                color: rgba(*color),
                extra: [clip as f32, offset.x * scale, offset.y * scale, 0.0],
            }),
            DrawCmd::Image {
                rect,
                radius,
                image,
            } => {
                plan.instances.push(Instance {
                    rect: px(*rect),
                    params: [radius * scale, 0.0, 0.0, 3.0],
                    color: [1.0; 4],
                    extra,
                });
                plan.steps.push(Step::Image {
                    instance: index,
                    image: image.clone(),
                });
            }
            DrawCmd::Glass {
                rect,
                radius,
                blur,
                refraction,
                tint,
            } => {
                plan.instances.push(Instance {
                    rect: px(*rect),
                    params: [radius * scale, blur * scale, *refraction, 2.0],
                    color: rgba(*tint),
                    extra,
                });
                plan.steps.push(Step::Glass(index));
            }
            DrawCmd::Text {
                rect,
                text,
                style,
                color,
            } => {
                plan.instances.push(Instance {
                    extra,
                    ..Instance::default()
                });
                plan.steps.push(Step::Text {
                    instance: index,
                    text: text.clone(),
                    style: *style,
                    rect: *rect,
                    color: *color,
                });
            }
            DrawCmd::PushClip { rect, radius } => {
                let next = plan.clips.len() / 2;
                if next < MAX_CLIPS {
                    plan.clips.push(px(*rect));
                    plan.clips.push([radius * scale, clip as f32, 0.0, 0.0]);
                    open.push(next);
                } else {
                    open.push(clip);
                }
            }
            DrawCmd::PopClip => {
                open.pop();
            }
        }
    }
    plan
}

impl Plan {
    /// Adds a fill or shadow, merging it into the run before it.
    fn shape(&mut self, instance: Instance) {
        let index = self.instances.len() as u32;
        self.instances.push(instance);
        match self.steps.last_mut() {
            Some(Step::Shapes(run)) if run.end == index => run.end += 1,
            _ => self.steps.push(Step::Shapes(index..index + 1)),
        }
    }
}
