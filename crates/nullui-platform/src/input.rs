//! Translating input and time, free of any window.

use std::time::Duration;

use nullui_core::Key;
use winit::keyboard::{Key as Logical, NamedKey};

/// The longest step an animation is asked to take at once.
const LONGEST: Duration = Duration::from_millis(64);

/// Time to report for a frame, given how long ago the previous one that asked
/// for a successor began. The first frame after a rest reports zero.
#[must_use]
pub fn elapsed(since: Option<Duration>) -> Duration {
    since.unwrap_or_default().min(LONGEST)
}

/// Returns the framework's name for a logical key, if it reacts to it.
#[must_use]
pub fn key(logical: &Logical) -> Option<Key> {
    let Logical::Named(named) = logical else {
        return None;
    };
    Some(match named {
        NamedKey::Enter => Key::Enter,
        NamedKey::Space => Key::Space,
        NamedKey::Tab => Key::Tab,
        NamedKey::Escape => Key::Escape,
        NamedKey::Backspace => Key::Backspace,
        NamedKey::ArrowLeft => Key::Left,
        NamedKey::ArrowRight => Key::Right,
        NamedKey::ArrowUp => Key::Up,
        NamedKey::ArrowDown => Key::Down,
        _ => return None,
    })
}

/// Keeps the characters of a key press that are text rather than controls.
#[must_use]
pub fn typed(text: &str) -> Option<String> {
    let kept: String = text.chars().filter(|c| !c.is_control()).collect();
    (!kept.is_empty()).then_some(kept)
}
