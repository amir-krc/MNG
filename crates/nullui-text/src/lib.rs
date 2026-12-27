//! Text for NullUI: measuring and rasterizing with cosmic-text.
//!
//! Shaping is always the full kind, so Persian joins and mixed-direction runs
//! come out right. A paragraph that starts right-to-left aligns to the right of
//! the width it is laid out in.

use cosmic_text::{
    Attrs, Buffer, Family, FontSystem, Metrics, Shaping, SwashCache, SwashContent, Weight,
};
use nullui_core::{Color, Size, TextMeasure, TextStyle};

/// The family used for text in Arabic script, so that Persian looks the same
/// everywhere instead of falling back to whatever the system has.
const PERSIAN: &str = "Vazirmatn";

const PERSIAN_FACES: [&[u8]; 3] = [
    include_bytes!("../fonts/Vazirmatn-Regular.ttf"),
    include_bytes!("../fonts/Vazirmatn-SemiBold.ttf"),
    include_bytes!("../fonts/Vazirmatn-Bold.ttf"),
];

/// Extra width given when drawing, so rounding cannot wrap a measured line.
const SLACK: f32 = 0.5;

/// The pixels of one rasterized run of text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Raster {
    /// Offset of the bitmap from the text rectangle's origin, in physical pixels.
    pub x: i32,
    /// Vertical offset, in physical pixels.
    pub y: i32,
    /// Bitmap width.
    pub width: u32,
    /// Bitmap height.
    pub height: u32,
    /// Straight-alpha sRGB, four bytes per pixel, row by row.
    pub pixels: Vec<u8>,
}

/// Fonts and glyph caches.
pub struct TextEngine {
    fonts: FontSystem,
    glyphs: SwashCache,
}

impl Default for TextEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TextEngine {
    /// Loads the fonts installed on the system.
    #[must_use]
    pub fn new() -> Self {
        let mut fonts = FontSystem::new();
        #[cfg(target_os = "android")]
        {
            fonts.db_mut().load_fonts_dir("/system/fonts");
            fonts.db_mut().set_sans_serif_family("Roboto");
        }
        for face in PERSIAN_FACES {
            fonts.db_mut().load_font_data(face.to_vec());
        }
        // Calligraphic faces are unreadable as interface text.
        let calligraphic: Vec<_> = fonts
            .db()
            .faces()
            .filter(|face| {
                face.families
                    .iter()
                    .any(|(name, _)| name.contains("Nastaliq"))
            })
            .map(|face| face.id)
            .collect();
        for id in calligraphic {
            fonts.db_mut().remove_face(id);
        }
        Self {
            fonts,
            glyphs: SwashCache::new(),
        }
    }

    /// Adds a font file that ships with the application.
    pub fn add_font(&mut self, data: Vec<u8>) {
        self.fonts.db_mut().load_font_data(data);
    }

    /// Shapes and wraps `text`; a `max_width` that is not finite never wraps.
    fn layout(&mut self, text: &str, style: TextStyle, max_width: f32) -> Buffer {
        let metrics = Metrics::new(style.size.max(1.0), style.line_height.max(1.0));
        let mut buffer = Buffer::new(&mut self.fonts, metrics);
        let width = max_width.is_finite().then(|| max_width.max(0.0) + SLACK);
        buffer.set_size(width, None);
        let attrs = Attrs::new()
            .family(
                if text.chars().any(|c| matches!(c, '\u{0600}'..='\u{06ff}')) {
                    Family::Name(PERSIAN)
                } else {
                    Family::SansSerif
                },
            )
            .weight(Weight(style.weight));
        buffer.set_text(text, &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(&mut self.fonts, false);
        buffer
    }

    /// Draws `text` laid out in `width` points at `scale` pixels per point.
    pub fn rasterize(
        &mut self,
        text: &str,
        style: TextStyle,
        width: f32,
        scale: f32,
        color: Color,
    ) -> Raster {
        let buffer = self.layout(text, style, width);
        let mut images = Vec::new();
        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                let physical = glyph.physical((0.0, run.line_y * scale), scale);
                let Some(image) = self.glyphs.get_image(&mut self.fonts, physical.cache_key) else {
                    continue;
                };
                if image.placement.width == 0 || image.placement.height == 0 {
                    continue;
                }
                let x = physical.x + image.placement.left;
                let y = physical.y - image.placement.top;
                images.push((x, y, image.clone()));
            }
        }
        compose(&images, color)
    }
}

/// Merges placed glyph images into one bitmap tinted with `color`.
fn compose(images: &[(i32, i32, cosmic_text::SwashImage)], color: Color) -> Raster {
    let left = images.iter().map(|(x, ..)| *x).min();
    let top = images.iter().map(|(_, y, _)| *y).min();
    let right = images
        .iter()
        .map(|(x, _, image)| x + image.placement.width as i32)
        .max();
    let bottom = images
        .iter()
        .map(|(_, y, image)| y + image.placement.height as i32)
        .max();
    let (Some(left), Some(top), Some(right), Some(bottom)) = (left, top, right, bottom) else {
        return Raster::default();
    };
    let (width, height) = ((right - left) as u32, (bottom - top) as u32);
    let mut pixels = vec![0_u8; width as usize * height as usize * 4];
    let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    let ink = [byte(color.r), byte(color.g), byte(color.b)];
    for (x, y, image) in images {
        let columns = image.placement.width as usize;
        for index in 0..columns * image.placement.height as usize {
            let source = match image.content {
                SwashContent::Mask => {
                    let Some(&coverage) = image.data.get(index) else {
                        break;
                    };
                    [ink[0], ink[1], ink[2], coverage]
                }
                SwashContent::Color => {
                    let Some(&[r, g, b, a]) = image.data.get(index * 4..index * 4 + 4) else {
                        break;
                    };
                    [r, g, b, a]
                }
                SwashContent::SubpixelMask => break,
            };
            let alpha = f32::from(source[3]) / 255.0 * color.a.clamp(0.0, 1.0);
            if alpha <= 0.0 {
                continue;
            }
            let column = (x - left) as usize + index % columns;
            let row = (y - top) as usize + index / columns;
            let at = (row * width as usize + column) * 4;
            let below = f32::from(pixels[at + 3]) / 255.0;
            // Keep the stronger coverage: joined letters overlap.
            if alpha > below {
                pixels[at..at + 3].copy_from_slice(&source[..3]);
                pixels[at + 3] = byte(alpha);
            }
        }
    }
    Raster {
        x: left,
        y: top,
        width,
        height,
        pixels,
    }
}

impl TextMeasure for TextEngine {
    fn measure(&mut self, text: &str, style: TextStyle, max_width: f32) -> Size {
        let buffer = self.layout(text, style, max_width);
        let mut size = Size::default();
        for run in buffer.layout_runs() {
            size.width = size.width.max(run.line_w);
            size.height = size.height.max(run.line_top + run.line_height);
        }
        size.height = size.height.max(style.line_height);
        Size {
            width: size.width.ceil(),
            height: size.height.ceil(),
        }
    }
}
