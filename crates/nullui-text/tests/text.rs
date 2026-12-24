//! Measuring and rasterizing behaviour. Needs at least one system font, and
//! one that covers Persian.

use nullui_core::{Color, TextMeasure, TextStyle};
use nullui_text::{Raster, TextEngine};

const STYLE: TextStyle = TextStyle {
    size: 17.0,
    line_height: 22.0,
    weight: 400,
};

/// Returns how many pixels carry any ink.
fn ink(raster: &Raster) -> usize {
    raster.pixels.chunks(4).filter(|pixel| pixel[3] > 0).count()
}

#[test]
fn wrapping_adds_lines() {
    let mut engine = TextEngine::new();
    let text = "one two three four five six seven eight";
    let wide = engine.measure(text, STYLE, f32::INFINITY);
    let narrow = engine.measure(text, STYLE, 80.0);
    assert_eq!(wide.height, 22.0);
    assert!(narrow.height > wide.height);
    assert!(narrow.width <= 81.0);
}

#[test]
fn a_measured_width_does_not_wrap_again() {
    let mut engine = TextEngine::new();
    for text in ["Now playing", "در حال پخش است", "Volume صدا 50%"] {
        let size = engine.measure(text, STYLE, f32::INFINITY);
        assert_eq!(
            engine.measure(text, STYLE, size.width).height,
            22.0,
            "{text}"
        );
    }
}

#[test]
fn persian_has_ink_and_right_aligns() {
    let mut engine = TextEngine::new();
    let raster = engine.rasterize("سلام دنیا", STYLE, 300.0, 1.0, Color::hex(0));
    assert!(ink(&raster) > 50);
    assert!(raster.x > 150, "starts at {}", raster.x);
}

#[test]
fn persian_letters_are_joined() {
    let mut engine = TextEngine::new();
    let joined = engine.measure("سلام", STYLE, f32::INFINITY);
    // A zero-width non-joiner after every letter forces the isolated forms.
    let apart = engine.measure("س\u{200c}ل\u{200c}ا\u{200c}م", STYLE, f32::INFINITY);
    assert!(joined.width < apart.width);
}

#[test]
fn scale_and_alpha_apply() {
    let mut engine = TextEngine::new();
    let one = engine.rasterize("Aa", STYLE, 100.0, 1.0, Color::hex(0));
    let three = engine.rasterize("Aa", STYLE, 100.0, 3.0, Color::hex(0).alpha(0.5));
    assert!(three.height > one.height * 2);
    assert!(three.pixels.chunks(4).all(|pixel| pixel[3] <= 128));
}

#[test]
fn empty_text_keeps_one_line() {
    let mut engine = TextEngine::new();
    assert_eq!(engine.measure("", STYLE, 100.0).height, 22.0);
    assert_eq!(
        engine.rasterize("", STYLE, 100.0, 1.0, Color::hex(0)),
        Raster::default()
    );
}
