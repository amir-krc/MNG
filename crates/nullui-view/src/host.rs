use std::ops::RangeInclusive;
use std::time::Duration;

use nullui_core::{
    App, DrawCmd, Environment, Event, Key, Point, PointerPhase, Rect, Scene, TextMeasure,
};
use nullui_motion::Spring;

use crate::View;
use crate::draw::{MARGIN, Painter, THUMB, shrink_by};
use crate::node::{Action, SetValue};
use crate::theme::Theme;

/// What a press on a target does.
pub(crate) enum Control<S> {
    Tap(Action<S>),
    Slide {
        value: f32,
        range: RangeInclusive<f32>,
        set: SetValue<S>,
    },
}

/// A control as last drawn. Its index in paint order identifies it.
pub(crate) struct Target<S> {
    pub(crate) rect: Rect,
    pub(crate) control: Control<S>,
}

/// Runs a [`View`] as an application.
pub struct Host<S> {
    state: S,
    targets: Vec<Target<S>>,
    /// The pointer holding a button, and the button.
    held: Option<(u64, usize)>,
    /// The button drawn pressed; it keeps its spring while releasing.
    pressed: usize,
    focus: Option<usize>,
    press: Spring,
    /// Knob and tab indicator springs, in paint order.
    motion: Vec<Spring>,
}

impl<S: View> Host<S> {
    /// Wraps the initial `state`.
    pub fn new(state: S) -> Self {
        Self {
            state,
            targets: Vec::new(),
            held: None,
            pressed: 0,
            focus: None,
            press: Spring::new(0.0, 0.25, 0.7),
            motion: Vec::new(),
        }
    }

    /// Returns the application state.
    pub fn state(&self) -> &S {
        &self.state
    }

    fn hit(&self, position: Point) -> Option<usize> {
        self.targets
            .iter()
            .rposition(|target| target.rect.contains(position))
    }

    fn activate(&mut self, index: usize) {
        if let Some(Target {
            control: Control::Tap(action),
            ..
        }) = self.targets.get(index)
        {
            action.clone()(&mut self.state);
            // Positions are stale until the next frame.
            self.targets.clear();
        }
    }

    /// Moves the slider at `index`, if it is one, to the value chosen by `pick`
    /// from its rectangle, range and current value.
    fn slide(
        &mut self,
        index: usize,
        pick: impl FnOnce(Rect, &RangeInclusive<f32>, f32) -> f32,
    ) -> bool {
        let Some(Target {
            rect,
            control: Control::Slide { value, range, set },
        }) = self.targets.get_mut(index)
        else {
            return false;
        };
        let new = pick(*rect, range, *value).clamp(*range.start(), *range.end());
        if new != *value {
            *value = new;
            set(&mut self.state, new);
        }
        true
    }

    fn slide_to(&mut self, index: usize, position: Point) -> bool {
        self.slide(index, |rect, range, _| {
            let travel = (rect.size.width - THUMB).max(1.0);
            let fraction = (position.x - rect.origin.x - THUMB / 2.0) / travel;
            range.start() + fraction.clamp(0.0, 1.0) * (range.end() - range.start())
        })
    }
}

impl<S: View> App for Host<S> {
    fn event(&mut self, event: &Event) -> bool {
        match *event {
            Event::Pointer {
                id,
                phase,
                position,
                ..
            } => match phase {
                PointerPhase::Down if self.held.is_none() => {
                    let Some(index) = self.hit(position) else {
                        return false;
                    };
                    self.held = Some((id, index));
                    self.pressed = index;
                    self.focus = None;
                    self.press.set_target(1.0);
                    self.slide_to(index, position);
                    true
                }
                PointerPhase::Move if self.held.is_some_and(|held| held.0 == id) => {
                    if self.slide_to(self.pressed, position) {
                        return true;
                    }
                    let inside = self.hit(position) == Some(self.pressed);
                    self.press.set_target(if inside { 1.0 } else { 0.0 });
                    true
                }
                PointerPhase::Up | PointerPhase::Cancel
                    if self.held.is_some_and(|held| held.0 == id) =>
                {
                    self.held = None;
                    self.press.set_target(0.0);
                    if phase == PointerPhase::Up && self.hit(position) == Some(self.pressed) {
                        self.activate(self.pressed);
                    }
                    true
                }
                _ => false,
            },
            Event::Key {
                key: Key::Tab,
                shift,
            } if !self.targets.is_empty() => {
                let count = self.targets.len();
                self.focus = Some(match self.focus {
                    Some(index) if shift => (index + count - 1) % count,
                    Some(index) => (index + 1) % count,
                    None if shift => count - 1,
                    None => 0,
                });
                true
            }
            Event::Key {
                key: key @ (Key::Left | Key::Right),
                ..
            } => match self.focus {
                Some(index) => self.slide(index, |_, range, value| {
                    let step = (range.end() - range.start()) / 20.0;
                    value + if key == Key::Left { -step } else { step }
                }),
                None => false,
            },
            Event::Key {
                key: Key::Enter | Key::Space,
                ..
            } => match self.focus {
                Some(index) => {
                    self.activate(index);
                    true
                }
                None => false,
            },
            _ => false,
        }
    }

    fn frame(
        &mut self,
        environment: &Environment,
        text: &mut dyn TextMeasure,
        elapsed: Duration,
        scene: &mut Scene,
    ) -> bool {
        self.press.advance(elapsed);
        if environment.reduced_motion {
            self.press.finish();
        }
        let theme = Theme::new(environment.dark);
        let screen = Rect {
            origin: Point::default(),
            size: environment.size,
        };
        scene.commands.push(DrawCmd::Fill {
            rect: screen,
            radius: 0.0,
            color: theme.background,
        });
        let content = shrink_by(screen.inset(environment.safe_area), MARGIN);
        self.targets.clear();
        let root = self.state.body();
        let mut painter = Painter {
            theme,
            text,
            scene,
            targets: &mut self.targets,
            motion: &mut self.motion,
            slot: 0,
            moving: false,
            elapsed,
            reduced_motion: environment.reduced_motion,
            focus: self.focus,
            pressed: (self.pressed, self.press.value()),
        };
        painter.draw(root, content);
        let moving = painter.moving;
        moving || !self.press.is_settled()
    }
}
