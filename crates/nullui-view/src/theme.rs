use nullui_core::{Color, TextStyle};

/// Semantic colors in the style of Apple's guidelines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// Screen background.
    pub background: Color,
    /// Primary text.
    pub label: Color,
    /// Filled controls, with white text on top.
    pub accent: Color,
    /// Grouped content.
    pub surface: Color,
    /// Empty tracks and selection fills.
    pub track: Color,
    /// The "on" state of a switch.
    pub positive: Color,
}

impl Theme {
    /// Returns the light or dark colors.
    #[must_use]
    pub fn new(dark: bool) -> Self {
        let (background, label, accent) = if dark {
            (0x00_0000, 0xff_ffff, 0x0a_70eb)
        } else {
            (0xf2_f2f7, 0x00_0000, 0x00_66d6)
        };
        Self {
            background: Color::hex(background),
            label: Color::hex(label),
            accent: Color::hex(accent),
            surface: Color::hex(if dark { 0x1c_1c1e } else { 0xff_ffff }),
            track: Color::hex(0x78_7880).alpha(0.2),
            positive: Color::hex(if dark { 0x30_d158 } else { 0x34_c759 }),
        }
    }
}

pub(crate) const TITLE: TextStyle = TextStyle {
    size: 34.0,
    line_height: 41.0,
    weight: 700,
};
pub(crate) const BODY: TextStyle = TextStyle {
    size: 17.0,
    line_height: 22.0,
    weight: 400,
};
pub(crate) const HEADLINE: TextStyle = TextStyle {
    weight: 600,
    ..BODY
};
