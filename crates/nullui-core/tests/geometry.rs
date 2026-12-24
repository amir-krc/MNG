//! Geometry and color behaviour.

use nullui_core::{Color, Insets, Point, Rect};

#[test]
fn right_and_bottom_edges_are_outside() {
    let rect = Rect::new(0.0, 0.0, 10.0, 10.0);
    assert!(rect.contains(Point { x: 0.0, y: 0.0 }));
    assert!(!rect.contains(Point { x: 10.0, y: 5.0 }));
}

#[test]
fn inset_never_goes_negative() {
    let insets = Insets {
        top: 8.0,
        right: 8.0,
        bottom: 8.0,
        left: 8.0,
    };
    assert_eq!(
        Rect::new(0.0, 0.0, 10.0, 10.0).inset(insets).size.width,
        0.0
    );
}

#[test]
fn hex_reads_channels() {
    let color = Color::hex(0xff_00_33);
    assert_eq!((color.r, color.g, color.b, color.a), (1.0, 0.0, 0.2, 1.0));
}
