use crate::{Point, Rect, Size};
use std::sync::Arc;

/// A straight-alpha sRGB color with channels from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color {
    /// Red.
    pub r: f32,
    /// Green.
    pub g: f32,
    /// Blue.
    pub b: f32,
    /// Opacity.
    pub a: f32,
}

impl Color {
    /// Creates an opaque color from `0xRRGGBB`.
    #[must_use]
    pub fn hex(value: u32) -> Self {
        let channel = |shift: u32| f32::from(((value >> shift) & 0xff) as u8) / 255.0;
        Self {
            r: channel(16),
            g: channel(8),
            b: channel(0),
            a: 1.0,
        }
    }

    /// Returns the same color with opacity `a`.
    #[must_use]
    pub const fn alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }
}

/// How a run of text is set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    /// Font size.
    pub size: f32,
    /// Distance between baselines.
    pub line_height: f32,
    /// Weight from 100 to 900.
    pub weight: u16,
}

/// Measures text. The platform half implements it with its text engine.
pub trait TextMeasure {
    /// Returns the box of `text` wrapped to `max_width`.
    fn measure(&mut self, text: &str, style: TextStyle, max_width: f32) -> Size;
}

/// Decoded pixels of a picture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bitmap {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Straight-alpha sRGB, four bytes per pixel, row by row.
    pub pixels: Vec<u8>,
}

/// One thing to draw. Later commands draw over earlier ones.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCmd {
    /// A filled rounded rectangle.
    Fill {
        /// Bounds.
        rect: Rect,
        /// Corner radius.
        radius: f32,
        /// Fill color.
        color: Color,
    },
    /// A soft shadow cast by a rounded rectangle, drawn outside it.
    Shadow {
        /// Bounds of the casting shape.
        rect: Rect,
        /// Corner radius of the casting shape.
        radius: f32,
        /// Blur radius.
        blur: f32,
        /// Displacement of the shadow.
        offset: Point,
        /// Shadow color.
        color: Color,
    },
    /// A picture filling a rounded rectangle, cropped to keep its shape.
    Image {
        /// Bounds.
        rect: Rect,
        /// Corner radius.
        radius: f32,
        /// The pixels, shared between frames.
        image: Arc<Bitmap>,
    },
    /// Liquid glass showing everything drawn before it.
    Glass {
        /// Bounds.
        rect: Rect,
        /// Corner radius.
        radius: f32,
        /// Backdrop blur radius.
        blur: f32,
        /// Edge bending strength from 0 (flat) to 1.
        refraction: f32,
        /// Color laid over the backdrop.
        tint: Color,
    },
    /// Text laid out in `rect`, as sized by [`TextMeasure`].
    Text {
        /// Bounds.
        rect: Rect,
        /// Content.
        text: String,
        /// Typography.
        style: TextStyle,
        /// Glyph color.
        color: Color,
    },
    /// Clips what follows to a rounded rectangle, until the matching pop.
    PushClip {
        /// Bounds.
        rect: Rect,
        /// Corner radius.
        radius: f32,
    },
    /// Ends the latest clip.
    PopClip,
}

/// The drawing of one frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    /// Commands in paint order.
    pub commands: Vec<DrawCmd>,
}
