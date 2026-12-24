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
