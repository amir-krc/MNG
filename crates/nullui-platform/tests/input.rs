//! Input and time translation.

use std::time::Duration;

use nullui_core::Key;
use nullui_platform::{elapsed, key, typed};
use winit::keyboard::{Key as Logical, NamedKey};

#[test]
fn a_rest_does_not_jump_animations() {
    assert_eq!(elapsed(None), Duration::ZERO);
    assert_eq!(elapsed(Some(Duration::from_millis(16))).as_millis(), 16);
    assert_eq!(elapsed(Some(Duration::from_secs(5))).as_millis(), 64);
}

#[test]
fn only_known_keys_and_printable_text_pass() {
    assert_eq!(key(&Logical::Named(NamedKey::ArrowLeft)), Some(Key::Left));
    assert_eq!(key(&Logical::Named(NamedKey::F1)), None);
    assert_eq!(typed("\u{8}"), None);
    assert_eq!(typed("س "), Some("س ".to_owned()));
}
