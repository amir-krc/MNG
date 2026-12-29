use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::time::Duration;

use nullui_core::{
    App, DrawCmd, Environment, Event, Key, Point, PointerPhase, Rect, Scene, TextMeasure,
};
use nullui_motion::Spring;

use crate::View;
use crate::edit;
use crate::node::Action;
use crate::paint::{MARGIN, MAX_WIDTH, Painter, THUMB};
use crate::scroll::{Press, Scroll};
use crate::target::{Control, Id, Target};

/// Finger travel that turns a press into a scroll.
const SLOP: f32 = 8.0;

/// Runs a [`View`] as an application.
pub struct Host<S> {
    state: S,
    targets: Vec<Target<S>>,
    press: Option<Press>,
    /// The control drawn pressed; it keeps the spring while releasing.
    pressed: Id,
    depth: Spring,
    focus: Option<Id>,
    /// The focused control is a text field.
    typing: bool,
    /// Where text goes, as a byte offset into the focused field.
    cursor: usize,
    /// A press on a field whose cursor is not placed yet.
    tap: Option<f32>,
    /// Focus was moved by keyboard and should be scrolled into view.
    reveal: bool,
    springs: HashMap<Id, Spring>,
    scrolls: HashMap<Id, Scroll>,
    /// Dismisses the open sheet.
    sheet: Option<Action<S>>,
}

impl<S: View> Host<S> {
    /// Wraps the initial `state`.
    pub fn new(state: S) -> Self {
        Self {
            state,
            targets: Vec::new(),
            press: None,
            pressed: 0,
            depth: Spring::new(0.0, 0.25, 0.7),
            focus: None,
            typing: false,
            cursor: usize::MAX,
            tap: None,
            reveal: false,
            springs: HashMap::new(),
            scrolls: HashMap::new(),
            sheet: None,
        }
    }

    /// Returns the application state.
    pub fn state(&self) -> &S {
        &self.state
    }

    /// Returns the application state for changes from outside an action.
    pub fn state_mut(&mut self) -> &mut S {
        &mut self.state
    }

    /// Returns the areas that could be pressed in the last frame.
    pub fn touch_targets(&self) -> impl Iterator<Item = Rect> {
        self.targets
            .iter()
            .filter(|target| target.focusable() && target.rect.size.height > 0.0)
            .map(|target| target.frame)
    }

    fn hit(&self, position: Point) -> Option<&Target<S>> {
        self.targets
            .iter()
            .rev()
            .find(|target| target.rect.contains(position))
    }

    fn scroll_at(&self, position: Point) -> Option<Id> {
        if self.sheet.is_some() {
            return None;
        }
        // The innermost, which is the smallest, wins.
        let area = |scroll: &Scroll| scroll.viewport.size.width * scroll.viewport.size.height;
        self.scrolls
            .iter()
            .filter(|(_, scroll)| scroll.viewport.contains(position))
            .min_by(|a, b| area(a.1).total_cmp(&area(b.1)))
            .map(|(id, _)| *id)
    }

    fn target(&mut self, id: Id) -> Option<&mut Target<S>> {
        self.targets.iter_mut().find(|target| target.id == id)
    }

    fn activate(&mut self, id: Id) {
        let action = match self.target(id).map(|target| &target.control) {
            Some(Control::Tap(action) | Control::Scrim(action)) => action.clone(),
            _ => return,
        };
        action(&mut self.state);
        // Positions are stale until the next frame.
        self.targets.clear();
    }

    /// Moves a slider to the value chosen from its frame, range and value.
    fn slide(&mut self, id: Id, pick: impl FnOnce(Rect, &RangeInclusive<f32>, f32) -> f32) -> bool {
        let Some(target) = self.targets.iter_mut().find(|target| target.id == id) else {
            return false;
        };
        let Control::Slide { value, range, set } = &mut target.control else {
            return false;
        };
        let new = pick(target.frame, range, *value).clamp(*range.start(), *range.end());
        if new != *value {
            *value = new;
            set(&mut self.state, new);
        }
        true
    }

    fn slide_to(&mut self, id: Id, position: Point) -> bool {
        self.slide(id, |frame, range, _| {
            let travel = (frame.size.width - THUMB).max(1.0);
            let fraction = (position.x - frame.origin.x - THUMB / 2.0) / travel;
            range.start() + fraction.clamp(0.0, 1.0) * (range.end() - range.start())
        })
    }

    /// Applies `change` to the focused text field and its cursor. Returns
    /// whether there is such a field.
    fn edit(&mut self, change: impl FnOnce(&mut String, &mut usize)) -> bool {
        let Some(id) = self.focus else {
            return false;
        };
        let Some(target) = self.targets.iter_mut().find(|target| target.id == id) else {
            return false;
        };
        let Control::Field { value, set } = &mut target.control else {
            return false;
        };
        self.cursor = edit::boundary(value, self.cursor);
        let before = value.clone();
        change(value, &mut self.cursor);
        if *value != before {
            set(&mut self.state, value.clone());
        }
        true
    }

    fn down(&mut self, pointer: u64, position: Point, time: Duration) -> bool {
        let target = self.hit(position).map(|target| {
            let field = matches!(target.control, Control::Field { .. });
            (target.id, field)
        });
        let scroll = self.scroll_at(position);
        self.scrolls.values_mut().for_each(|s| s.velocity = 0.0);
        self.focus = target.and_then(|(id, field)| field.then_some(id));
        self.typing = self.focus.is_some();
        self.tap = self.typing.then_some(position.x);
        if target.is_none() && scroll.is_none() {
            return true;
        }
        self.press = Some(Press {
            pointer,
            target: target.map(|(id, _)| id),
            scroll,
            start_y: position.y,
            last_y: position.y,
            last_time: time,
            scrolling: false,
        });
        if let Some((id, _)) = target {
            self.pressed = id;
            self.depth.set_target(1.0);
            self.slide_to(id, position);
        }
        true
    }

    fn moved(&mut self, position: Point, time: Duration) -> bool {
        let Some(mut press) = self.press.take() else {
            return false;
        };
        if let Some(id) = press.target
            && !press.scrolling
            && self.slide_to(id, position)
        {
            self.press = Some(press);
            return true;
        }
        if !press.scrolling && press.scroll.is_some() && (position.y - press.start_y).abs() > SLOP {
            press.scrolling = true;
            press.target = None;
            self.depth.set_target(0.0);
        }
        if press.scrolling {
            if let Some(scroll) = press.scroll.and_then(|id| self.scrolls.get_mut(&id)) {
                let delta = press.last_y - position.y;
                let dt = time.saturating_sub(press.last_time).as_secs_f32();
                scroll.by(delta);
                if dt > 0.0 {
                    scroll.velocity = (delta / dt).clamp(-4000.0, 4000.0);
                }
            }
        } else if press.target.is_some() {
            let inside = self.hit(position).map(|target| target.id) == press.target;
            self.depth.set_target(if inside { 1.0 } else { 0.0 });
        }
        press.last_y = position.y;
        press.last_time = time;
        self.press = Some(press);
        true
    }

    fn up(&mut self, position: Point, cancelled: bool, time: Duration) -> bool {
        let Some(press) = self.press.take() else {
            return false;
        };
        self.depth.set_target(0.0);
        // A finger that rested before lifting does not fling.
        let rested = time.saturating_sub(press.last_time) > Duration::from_millis(100);
        if let Some(scroll) = press.scroll.and_then(|id| self.scrolls.get_mut(&id))
            && (cancelled || rested || !press.scrolling)
        {
            scroll.velocity = 0.0;
        }
        if !cancelled
            && let Some(id) = press.target
            && self.hit(position).map(|target| target.id) == Some(id)
        {
            self.activate(id);
        }
        true
    }

    fn move_focus(&mut self, backwards: bool) -> bool {
        let order: Vec<Id> = self
            .targets
            .iter()
            .filter(|target| target.focusable())
            .map(|target| target.id)
            .collect();
        let count = order.len();
        if count == 0 {
            return false;
        }
        let current = self
            .focus
            .and_then(|id| order.iter().position(|other| *other == id));
        let next = match current {
            Some(index) if backwards => (index + count - 1) % count,
            Some(index) => (index + 1) % count,
            None if backwards => count - 1,
            None => 0,
        };
        self.focus = Some(order[next]);
        self.typing = self.targets.iter().any(|target| {
            target.id == order[next] && matches!(target.control, Control::Field { .. })
        });
        self.cursor = usize::MAX;
        self.reveal = true;
        true
    }

    fn back(&mut self) -> bool {
        if let Some(dismiss) = self.sheet.take() {
            dismiss(&mut self.state);
        } else if self.state.can_go_back() {
            self.state.go_back();
        } else {
            return false;
        }
        self.targets.clear();
        self.focus = None;
        self.typing = false;
        true
    }

    fn pressed_key(&mut self, key: Key, shift: bool) -> bool {
        match key {
            Key::Tab => self.move_focus(shift),
            Key::Escape => self.back(),
            Key::Backspace => self.edit(edit::delete),
            // Space is typed text in a field, not an activation.
            Key::Space if self.typing => false,
            Key::Left | Key::Right => {
                let left = key == Key::Left;
                if self.typing {
                    return self.edit(|value, cursor| edit::step(value, cursor, left));
                }
                self.focus.is_some_and(|id| {
                    self.slide(id, |_, range, value| {
                        let step = (range.end() - range.start()) / 20.0;
                        value + if left { -step } else { step }
                    })
                })
            }
            Key::Enter | Key::Space => {
                let Some(id) = self.focus else {
                    return false;
                };
                self.activate(id);
                true
            }
            Key::Up | Key::Down => false,
        }
    }
}

impl<S: View> App for Host<S> {
    fn event(&mut self, event: &Event) -> bool {
        match event {
            Event::Pointer {
                id,
                phase,
                position,
                time,
            } => {
                let held = self.press.as_ref().map(|press| press.pointer);
                match phase {
                    PointerPhase::Down if held.is_none() => self.down(*id, *position, *time),
                    PointerPhase::Move if held == Some(*id) => self.moved(*position, *time),
                    PointerPhase::Up | PointerPhase::Cancel if held == Some(*id) => {
                        self.up(*position, *phase == PointerPhase::Cancel, *time)
                    }
                    _ => false,
                }
            }
            Event::Scroll { position, delta } => {
                let Some(scroll) = self
                    .scroll_at(*position)
                    .and_then(|id| self.scrolls.get_mut(&id))
                else {
                    return false;
                };
                scroll.by(-delta.y);
                true
            }
            Event::Key { key, shift } => self.pressed_key(*key, *shift),
            Event::Text(typed) => self.edit(|value, cursor| edit::insert(value, cursor, typed)),
            Event::Back => self.back(),
        }
    }

    fn can_go_back(&self) -> bool {
        self.sheet.is_some() || self.state.can_go_back()
    }

    fn wants_keyboard(&self) -> bool {
        self.typing
    }

    fn frame(
        &mut self,
        environment: &Environment,
        text: &mut dyn TextMeasure,
        elapsed: Duration,
        scene: &mut Scene,
    ) -> bool {
        self.depth.advance(elapsed);
        if environment.reduced_motion {
            self.depth.finish();
        }
        let mut moving = false;
        for scroll in self.scrolls.values_mut() {
            if environment.reduced_motion {
                scroll.velocity = 0.0;
            }
            if self.press.is_none() {
                moving |= scroll.advance(elapsed);
            }
        }
        let theme = self.state.theme(environment.dark);
        let screen = Rect {
            origin: Point::default(),
            size: environment.size,
        };
        scene.commands.push(DrawCmd::Fill {
            rect: screen,
            radius: 0.0,
            color: theme.background,
        });
        if let Some(image) = self.state.background() {
            scene.commands.push(DrawCmd::Image {
                rect: screen,
                radius: 0.0,
                image,
            });
            // Keeps text readable over bright parts of the picture.
            scene.commands.push(DrawCmd::Fill {
                rect: screen,
                radius: 0.0,
                color: theme.background.alpha(0.22),
            });
        }
        let safe = screen.inset(environment.safe_area);
        let width = (safe.size.width - MARGIN * 2.0).clamp(0.0, MAX_WIDTH);
        let content = Rect::new(
            safe.origin.x + (safe.size.width - width) / 2.0,
            safe.origin.y + MARGIN,
            width,
            (safe.size.height - MARGIN * 2.0).max(0.0),
        );
        self.targets.clear();
        let root = self.state.body();
        let mut painter = Painter {
            theme,
            text,
            scene,
            targets: &mut self.targets,
            springs: &mut self.springs,
            scrolls: &mut self.scrolls,
            seen: Vec::new(),
            clip: screen,
            inert: false,
            moving,
            elapsed,
            reduced_motion: environment.reduced_motion,
            focus: self.focus,
            cursor: &mut self.cursor,
            tap: self.tap.take(),
            reveal: self.reveal,
            pressed: (self.pressed, self.depth.value()),
            overlays: Vec::new(),
        };
        painter.draw(root, 0, 0, content);
        let sheet = painter.overlays(screen, safe);
        let Painter {
            seen, mut moving, ..
        } = painter;
        self.sheet = sheet;
        // A field that left the screen takes the keyboard with it.
        self.typing &= self.targets.iter().any(|target| {
            Some(target.id) == self.focus && matches!(target.control, Control::Field { .. })
        });
        self.reveal = false;
        // Forget what left the tree.
        self.springs.retain(|id, _| seen.contains(id));
        self.scrolls.retain(|id, _| seen.contains(id));
        moving |= !self.depth.is_settled();
        moving
    }
}
