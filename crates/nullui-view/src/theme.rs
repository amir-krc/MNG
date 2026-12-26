use nullui_core::{Color, TextStyle};

/// Semantic colors in the style of Apple's guidelines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// Screen background.
    pub background: Color,
    /// Grouped content.
    pub surface: Color,
    /// Primary text.
    pub label: Color,
    /// Supporting text.
    pub secondary: Color,
    /// Filled controls, with white text on top.
    pub accent: Color,
    /// Accent colored text and glyphs.
    pub tint: Color,
    /// Empty tracks, quiet buttons and selection fills.
    pub track: Color,
    /// The "on" state of a switch.
    pub positive: Color,
}

impl Theme {
    /// Returns the light or dark colors.
    #[must_use]
    pub fn new(dark: bool) -> Self {
        let pick = |light: u32, night: u32| Color::hex(if dark { night } else { light });
        Self {
            background: pick(0xf2_f2f7, 0x00_0000),
            surface: pick(0xff_ffff, 0x1c_1c1e),
            label: pick(0x00_0000, 0xff_ffff),
            secondary: pick(0x5a_5a5f, 0xae_aeb2),
            accent: pick(0x00_66d6, 0x0a_70eb),
            tint: pick(0x00_58b9, 0x5e_b0ff),
            track: Color::hex(0x78_7880).alpha(if dark { 0.32 } else { 0.16 }),
            positive: pick(0x34_c759, 0x30_d158),
        }
    }
}

const fn style(size: f32, line_height: f32, weight: u16) -> TextStyle {
    TextStyle {
        size,
        line_height,
        weight,
    }
}

pub(crate) const TITLE: TextStyle = style(34.0, 41.0, 700);
pub(crate) const BODY: TextStyle = style(17.0, 22.0, 400);
pub(crate) const HEADLINE: TextStyle = style(17.0, 22.0, 600);
pub(crate) const CAPTION: TextStyle = style(13.0, 18.0, 400);
