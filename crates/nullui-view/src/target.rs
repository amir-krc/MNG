use std::ops::RangeInclusive;

use nullui_core::Rect;

use crate::node::{Action, SetText, SetValue};

/// Stable identity of a node across frames.
pub(crate) type Id = u64;

/// What a press or a key on a target does.
pub(crate) enum Control<S> {
    Tap(Action<S>),
    Slide {
        value: f32,
        range: RangeInclusive<f32>,
        set: SetValue<S>,
    },
    Field {
        value: String,
        set: SetText<S>,
    },
    /// The dimmed area around a sheet; a tap dismisses it.
    Scrim(Action<S>),
    /// Swallows presses, so that they do not reach what is below.
    Block,
}

/// A control as last drawn.
pub(crate) struct Target<S> {
    pub id: Id,
    /// The part of the control that can be pressed.
    pub rect: Rect,
    /// The whole control, also where scrolled out of sight.
    pub frame: Rect,
    pub control: Control<S>,
}

impl<S> Target<S> {
    pub fn focusable(&self) -> bool {
        !matches!(self.control, Control::Scrim(_) | Control::Block)
    }
}
