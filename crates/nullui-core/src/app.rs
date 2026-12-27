use std::time::Duration;

use crate::{Insets, Point, Scene, Size, TextMeasure};

/// Stage of a touch or mouse press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerPhase {
    /// Pressed.
    Down,
    /// Moved.
    Move,
    /// Released.
    Up,
    /// Taken away by the system.
    Cancel,
}

/// Keys the framework reacts to. Typed characters arrive as [`Event::Text`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Activate.
    Enter,
    /// Activate.
    Space,
    /// Move focus.
    Tab,
    /// Dismiss.
    Escape,
    /// Delete before the cursor.
    Backspace,
    /// Arrow.
    Left,
    /// Arrow.
    Right,
    /// Arrow.
    Up,
    /// Arrow.
    Down,
}

/// Input delivered by the platform.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A touch or mouse press.
    Pointer {
        /// Distinguishes simultaneous touches.
        id: u64,
        /// Stage.
        phase: PointerPhase,
        /// Where.
        position: Point,
        /// Time since the application started, for fling velocity.
        time: Duration,
    },
    /// Scrolling by wheel or trackpad.
    Scroll {
        /// Pointer position.
        position: Point,
        /// Distance to move the content.
        delta: Point,
    },
    /// A key went down.
    Key {
        /// Which key.
        key: Key,
        /// Whether shift is held.
        shift: bool,
    },
    /// Committed text from a keyboard or input method.
    Text(String),
    /// The system back gesture or button.
    Back,
}

/// What the screen currently looks like.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Environment {
    /// Window size.
    pub size: Size,
    /// Physical pixels per point.
    pub scale: f32,
    /// Areas covered by system bars, cutouts and the on-screen keyboard.
    pub safe_area: Insets,
    /// Dark appearance.
    pub dark: bool,
    /// The user asked for less motion.
    pub reduced_motion: bool,
}

/// An application as the platform sees it.
pub trait App {
    /// Handles input. Returns whether a new frame is needed.
    fn event(&mut self, event: &Event) -> bool;

    /// Returns whether a [`Event::Back`] would be consumed.
    fn can_go_back(&self) -> bool {
        false
    }

    /// Returns whether text is being edited, so that an on-screen keyboard
    /// should be shown.
    fn wants_keyboard(&self) -> bool {
        false
    }

    /// Draws into the empty `scene`, `elapsed` after the previous frame.
    /// Returns whether an animation needs another frame.
    fn frame(
        &mut self,
        environment: &Environment,
        text: &mut dyn TextMeasure,
        elapsed: Duration,
        scene: &mut Scene,
    ) -> bool;
}
