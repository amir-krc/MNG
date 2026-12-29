use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Duration;

use nullui_core::{Color, DrawCmd, Point, Rect, Scene, TextMeasure, TextStyle};
use nullui_layout::distribute;
use nullui_motion::Spring;

use crate::measure::{CARD_PADDING, GAP, TOGGLE, measure, stack, stretches, text_style};
use crate::node::{Action, Kind, Node, TextRole};
use crate::scroll::Scroll;
use crate::target::{Control, Id, Target};
use crate::theme::{BODY, HEADLINE, Theme};

pub(crate) const MARGIN: f32 = 16.0;
/// Content stays this narrow on wide windows.
pub(crate) const MAX_WIDTH: f32 = 600.0;
pub(crate) const THUMB: f32 = 28.0;
const WHITE: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 1.0,
};

/// Turns one frame's node tree into draw commands and targets.
pub(crate) struct Painter<'a, S> {
    pub theme: Theme,
    pub text: &'a mut dyn TextMeasure,
    pub scene: &'a mut Scene,
    pub targets: &'a mut Vec<Target<S>>,
    pub springs: &'a mut HashMap<Id, Spring>,
    pub scrolls: &'a mut HashMap<Id, Scroll>,
    /// Identities whose retained state is still in use.
    pub seen: Vec<Id>,
    pub clip: Rect,
    /// Draw without registering targets, for what is animating away.
    pub inert: bool,
    pub moving: bool,
    pub elapsed: Duration,
    pub reduced_motion: bool,
    pub focus: Option<Id>,
    /// Where text goes in the focused field.
    pub cursor: &'a mut usize,
    /// A press whose cursor position is still to be found.
    pub tap: Option<f32>,
    pub reveal: bool,
    /// The pressed control and how deep.
    pub pressed: (Id, f32),
    /// Sheets, painted after everything else.
    pub overlays: Vec<(Id, Node<S>)>,
}

/// Identifies a child by its key, or else by its position and kind.
fn identify<S>(parent: Id, index: usize, node: &Node<S>) -> Id {
    let mut hasher = DefaultHasher::new();
    parent.hash(&mut hasher);
    std::mem::discriminant(&node.kind).hash(&mut hasher);
    match &node.key {
        Some(key) => key.hash(&mut hasher),
        None => index.hash(&mut hasher),
    }
    hasher.finish()
}

impl<S> Painter<'_, S> {
    pub fn fill(&mut self, rect: Rect, radius: f32, color: Color) {
        self.scene.commands.push(DrawCmd::Fill {
            rect,
            radius,
            color,
        });
    }

    pub(crate) fn label(&mut self, rect: Rect, text: String, style: TextStyle, color: Color) {
        self.scene.commands.push(DrawCmd::Text {
            rect,
            text,
            style,
            color,
        });
    }

    /// Draws one line centered in `area`.
    fn centered(&mut self, area: Rect, text: String, style: TextStyle, color: Color) {
        let size = self.text.measure(&text, style, area.size.width);
        let rect = Rect::new(
            area.origin.x + (area.size.width - size.width) / 2.0,
            area.origin.y + (area.size.height - size.height) / 2.0,
            size.width,
            size.height,
        );
        self.label(rect, text, style, color);
    }

    fn glass(&mut self, rect: Rect, radius: f32) {
        // Large panes are frosted so that text stays readable; small ones are
        // nearly clear.
        let opacity = if rect.size.height > 90.0 { 0.54 } else { 0.46 };
        let tint = self.theme.surface.alpha(opacity);
        self.pane(rect, radius, tint);
    }

    /// A floating pane of glass with its shadow.
    fn pane(&mut self, rect: Rect, radius: f32, tint: Color) {
        self.scene.commands.push(DrawCmd::Shadow {
            rect,
            radius,
            blur: 30.0,
            offset: Point { x: 0.0, y: 8.0 },
            color: Color::hex(0).alpha(0.16),
        });
        let blur = if rect.size.height > 90.0 { 22.0 } else { 14.0 };
        self.lens(rect, radius, blur, tint);
    }

    fn lens(&mut self, rect: Rect, radius: f32, blur: f32, tint: Color) {
        self.scene.commands.push(DrawCmd::Glass {
            rect,
            radius,
            blur,
            refraction: 1.0,
            tint,
        });
    }

    /// The thumb of a slider or switch. Held, it swells into a drop of glass.
    fn knob(&mut self, id: Id, rect: Rect) {
        let radius = rect.size.height / 2.0;
        let held = if self.pressed.0 == id {
            self.pressed.1.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let shape = grow(rect, held * rect.size.height * 0.2);
        let radius_now = shape.size.height / 2.0;
        self.scene.commands.push(DrawCmd::Shadow {
            rect: shape,
            radius: radius_now,
            blur: 8.0,
            offset: Point { x: 0.0, y: 2.0 },
            color: Color::hex(0).alpha(0.2),
        });
        if held > 0.01 {
            self.lens(shape, radius_now, 1.0, WHITE.alpha(1.0 - held * 0.92));
        } else {
            self.fill(rect, radius, WHITE);
        }
    }

    /// Registers a control and draws its focus ring.
    pub fn target(&mut self, id: Id, frame: Rect, radius: f32, control: Control<S>) {
        if self.inert {
            return;
        }
        let visible = intersect(frame, self.clip);
        self.targets.push(Target {
            id,
            rect: visible,
            frame,
            control,
        });
        if self.focus == Some(id) {
            let color = self.theme.tint.alpha(0.4);
            self.fill(grow(frame, 3.0), radius + 3.0, color);
        }
    }

    /// Advances the spring of `id` towards `target`, starting at `from`.
    pub fn animate(&mut self, id: Id, from: f32, target: f32) -> f32 {
        self.seen.push(id);
        let spring = self
            .springs
            .entry(id)
            .or_insert_with(|| Spring::new(from, 0.35, 0.8));
        spring.set_target(target);
        if self.reduced_motion {
            spring.finish();
        } else {
            spring.advance(self.elapsed);
        }
        self.moving |= !spring.is_settled();
        spring.value()
    }

    /// Returns `rect` swollen a little while `id` is pressed.
    fn squeezed(&self, id: Id, rect: Rect) -> Rect {
        if self.pressed.0 != id {
            return rect;
        }
        let amount = -self.pressed.1 * 0.025;
        let (x, y) = (rect.size.width * amount, rect.size.height * amount);
        Rect::new(
            rect.origin.x + x,
            rect.origin.y + y,
            rect.size.width - x * 2.0,
            rect.size.height - y * 2.0,
        )
    }

    pub fn draw(&mut self, node: Node<S>, parent: Id, index: usize, rect: Rect) {
        let id = identify(parent, index, &node);
        match node.kind {
            Kind::Text(content, role) => {
                let color = match role {
                    TextRole::Caption => self.theme.secondary,
                    TextRole::Title | TextRole::Body => self.theme.label,
                };
                self.label(rect, content, text_style(role), color);
            }
            Kind::Button {
                label,
                prominent,
                action,
            } => self.button(id, label, prominent, action, rect),
            Kind::Link {
                label,
                detail,
                action,
            } => self.link(id, label, detail, action, rect),
            Kind::Column(children) => self.column(children, id, rect),
            Kind::Row(children) => self.row(children, id, rect),
            Kind::Card(children) => {
                let color = self.theme.surface;
                self.fill(rect, 16.0, color);
                self.column(children, id, grow(rect, -CARD_PADDING));
            }
            Kind::Glass(children) => {
                self.glass(rect, 24.0);
                self.column(children, id, grow(rect, -CARD_PADDING));
            }
            Kind::Thumbnail {
                image,
                selected,
                action,
            } => {
                self.target(id, rect, 12.0, Control::Tap(action));
                let shape = self.squeezed(id, rect);
                if selected {
                    let tint = self.theme.tint;
                    self.fill(grow(shape, 3.0), 15.0, tint);
                }
                self.scene.commands.push(DrawCmd::Image {
                    rect: shape,
                    radius: 12.0,
                    image,
                });
            }
            Kind::Scroll(children) => self.scroll(children, id, rect),
            Kind::Spacer => {}
            Kind::Toggle(on, action) => self.toggle(id, on, action, rect),
            Kind::Slider { value, range, set } => {
                let span = range.end() - range.start();
                let fraction = if span > 0.0 {
                    ((value - range.start()) / span).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                self.target(id, rect, THUMB / 2.0, Control::Slide { value, range, set });
                let middle = rect.origin.y + rect.size.height / 2.0;
                let center = THUMB / 2.0 + (rect.size.width - THUMB) * fraction;
                let track = Rect::new(rect.origin.x, middle - 3.0, rect.size.width, 6.0);
                let color = self.theme.track;
                self.fill(track, 3.0, color);
                let filled = Rect::new(track.origin.x, track.origin.y, center, 6.0);
                let accent = self.theme.accent;
                self.fill(filled, 3.0, accent);
                self.knob(
                    id,
                    Rect::new(
                        rect.origin.x + center - THUMB / 2.0,
                        middle - THUMB / 2.0,
                        THUMB,
                        THUMB,
                    ),
                );
            }
            Kind::TextField {
                placeholder,
                value,
                set,
            } => {
                self.target(
                    id,
                    rect,
                    10.0,
                    Control::Field {
                        value: value.clone(),
                        set,
                    },
                );
                self.field(id, placeholder, value, rect);
            }
            Kind::NavBar(title, back) => {
                let button = Rect::new(rect.origin.x, rect.origin.y, 44.0, 44.0);
                self.target(id, button, 22.0, Control::Tap(back));
                let shape = self.squeezed(id, button);
                self.glass(shape, shape.size.height / 2.0);
                let tint = self.theme.tint;
                self.centered(button, "‹".into(), HEADLINE, tint);
                let label = self.theme.label;
                self.centered(rect, title, HEADLINE, label);
            }
            Kind::Tabs { selected, items } => self.tabs(id, selected, items, rect),
            sheet @ Kind::Sheet { .. } => self.overlays.push((
                id,
                Node {
                    key: node.key,
                    kind: sheet,
                },
            )),
        }
    }

    fn button(&mut self, id: Id, label: String, prominent: bool, action: Action<S>, rect: Rect) {
        let radius = rect.size.height / 2.0;
        self.target(id, rect, radius, Control::Tap(action));
        let (tint, text) = if prominent {
            (self.theme.accent.alpha(0.92), WHITE)
        } else {
            (self.theme.track, self.theme.tint)
        };
        let shape = self.squeezed(id, rect);
        self.pane(shape, shape.size.height / 2.0, tint);
        self.centered(rect, label, HEADLINE, text);
    }

    fn link(&mut self, id: Id, label: String, detail: String, action: Action<S>, rect: Rect) {
        self.target(id, rect, 10.0, Control::Tap(action));
        if self.pressed.0 == id && self.pressed.1 > 0.01 {
            let color = self.theme.track.alpha(self.theme.track.a * self.pressed.1);
            self.fill(rect, 10.0, color);
        }
        let line = |width: f32, x: f32| Rect::new(x, rect.origin.y + 15.0, width, 22.0);
        let end = rect.origin.x + rect.size.width;
        let secondary = self.theme.secondary;
        self.label(line(8.0, end - 8.0), "›".into(), BODY, secondary);
        let detail_width = self
            .text
            .measure(&detail, BODY, rect.size.width / 2.0)
            .width;
        let detail_x = end - 20.0 - detail_width;
        self.label(line(detail_width, detail_x), detail, BODY, secondary);
        let room = (detail_x - rect.origin.x - GAP).max(0.0);
        // Only as wide as the words, so that right-to-left text stays leading.
        let label_width = self.text.measure(&label, BODY, room).width;
        let color = self.theme.label;
        self.label(line(label_width, rect.origin.x), label, BODY, color);
        let separator = Rect::new(
            rect.origin.x,
            rect.origin.y + rect.size.height - 1.0,
            rect.size.width,
            1.0,
        );
        let track = self.theme.track;
        self.fill(separator, 0.0, track);
    }

    fn toggle(&mut self, id: Id, on: bool, action: Action<S>, rect: Rect) {
        let track = Rect::new(
            rect.origin.x,
            rect.origin.y + (rect.size.height - TOGGLE.height) / 2.0,
            TOGGLE.width,
            TOGGLE.height,
        );
        // The touch area keeps the full height of the row.
        let touch = Rect::new(
            track.origin.x,
            rect.origin.y,
            TOGGLE.width,
            rect.size.height,
        );
        self.target(id, touch, 16.0, Control::Tap(action));
        let goal = if on { 1.0 } else { 0.0 };
        let position = self.animate(id, goal, goal);
        let color = if on {
            self.theme.positive
        } else {
            self.theme.track
        };
        self.fill(track, TOGGLE.height / 2.0, color);
        let knob = TOGGLE.height - 4.0;
        let travel = TOGGLE.width - knob - 4.0;
        self.knob(
            id,
            Rect::new(
                track.origin.x + 2.0 + travel * position,
                track.origin.y + 2.0,
                knob,
                knob,
            ),
        );
    }

    fn tabs(&mut self, id: Id, selected: usize, items: Vec<(String, Action<S>)>, rect: Rect) {
        if items.is_empty() {
            return;
        }
        self.glass(rect, rect.size.height / 2.0);
        let inner = grow(rect, -4.0);
        let width = inner.size.width / items.len() as f32;
        let goal = selected.min(items.len() - 1) as f32;
        let position = self.animate(id, goal, goal);
        let cell = |at: f32| {
            Rect::new(
                inner.origin.x + width * at,
                inner.origin.y,
                width,
                inner.size.height,
            )
        };
        // The selection is a drop of glass. At rest it lies under its label;
        // travelling, it swells over the bar and magnifies what it passes.
        let travel = (goal - position).abs().min(1.0);
        let moving = travel > 0.02;
        let drop = cell(position);
        let drop = Rect::new(
            drop.origin.x - width * travel * 0.18,
            drop.origin.y - travel * 9.0,
            drop.size.width * (1.0 + travel * 0.36),
            drop.size.height + travel * 18.0,
        );
        let tint = self.theme.label.alpha(if moving { 0.04 } else { 0.14 });
        // At rest a plain fill: glass lying on glass turns to mud.
        if !moving {
            self.fill(drop, drop.size.height / 2.0, tint);
        }
        for (index, (name, action)) in items.into_iter().enumerate() {
            let area = cell(index as f32);
            let item = identify_item(id, index);
            self.target(item, area, inner.size.height / 2.0, Control::Tap(action));
            let color = if index == selected {
                self.theme.tint
            } else {
                self.theme.label
            };
            self.centered(area, name, HEADLINE, color);
        }
        if moving {
            self.lens(drop, drop.size.height / 2.0, 0.0, tint);
        }
    }

    pub fn column(&mut self, mut children: Vec<Node<S>>, id: Id, rect: Rect) {
        self.sheets_aside(&mut children, id);
        let lengths: Vec<_> = children
            .iter()
            .map(|child| {
                let natural = measure(child, rect.size.width, self.text);
                natural
                    .filter(|_| !stretches(child))
                    .map(|size| size.height)
            })
            .collect();
        let placed = distribute(rect.size.height, GAP, &lengths);
        for (index, (child, (offset, height))) in children.into_iter().zip(placed).enumerate() {
            let area = Rect::new(
                rect.origin.x,
                rect.origin.y + offset,
                rect.size.width,
                height,
            );
            self.draw(child, id, index, area);
        }
    }

    fn row(&mut self, mut children: Vec<Node<S>>, id: Id, rect: Rect) {
        self.sheets_aside(&mut children, id);
        let lengths: Vec<_> = children
            .iter()
            .map(|child| measure(child, rect.size.width, self.text).map(|size| size.width))
            .collect();
        let placed = distribute(rect.size.width, GAP, &lengths);
        for (index, (child, (offset, width))) in children.into_iter().zip(placed).enumerate() {
            let mut area = Rect::new(
                rect.origin.x + offset,
                rect.origin.y,
                width,
                rect.size.height,
            );
            // Text sits in the middle of its row, level with the controls.
            if matches!(child.kind, Kind::Text(..))
                && let Some(size) = measure(&child, width, self.text)
            {
                area.origin.y += (rect.size.height - size.height).max(0.0) / 2.0;
                area.size.height = size.height;
            }
            self.draw(child, id, index, area);
        }
    }

    /// Takes sheets out of a stack, so that they occupy no room or gap.
    fn sheets_aside(&mut self, children: &mut Vec<Node<S>>, parent: Id) {
        let mut index = 0;
        while index < children.len() {
            if matches!(children[index].kind, Kind::Sheet { .. }) {
                let sheet = children.remove(index);
                self.overlays.push((identify(parent, index, &sheet), sheet));
            } else {
                index += 1;
            }
        }
    }

    fn scroll(&mut self, children: Vec<Node<S>>, id: Id, rect: Rect) {
        self.seen.push(id);
        let content = stack(&children, true, rect.size.width, self.text).height;
        let focused_before = self.targets.len();
        let state = self.scrolls.entry(id).or_default();
        state.viewport = rect;
        state.max = (content - rect.size.height).max(0.0);
        state.by(0.0);
        let offset = state.offset;
        let outer = self.clip;
        self.clip = intersect(rect, outer);
        self.scene
            .commands
            .push(DrawCmd::PushClip { rect, radius: 0.0 });
        let area = Rect::new(
            rect.origin.x,
            rect.origin.y - offset,
            rect.size.width,
            content.max(rect.size.height),
        );
        self.column(children, id, area);
        self.scene.commands.push(DrawCmd::PopClip);
        self.clip = outer;
        // Bring a control focused by keyboard into view.
        let focused = self.targets[focused_before.min(self.targets.len())..]
            .iter()
            .find(|target| Some(target.id) == self.focus)
            .map(|target| target.frame);
        if let (true, Some(frame), Some(state)) = (self.reveal, focused, self.scrolls.get_mut(&id))
        {
            let above = frame.origin.y - rect.origin.y;
            let below = frame.origin.y + frame.size.height - rect.origin.y - rect.size.height;
            let shift = if above < 0.0 { above } else { below.max(0.0) };
            state.by(shift);
            self.moving |= shift != 0.0;
        }
    }
}

fn identify_item(parent: Id, index: usize) -> Id {
    let mut hasher = DefaultHasher::new();
    (parent, "item", index).hash(&mut hasher);
    hasher.finish()
}

pub(crate) fn grow(rect: Rect, amount: f32) -> Rect {
    Rect::new(
        rect.origin.x - amount,
        rect.origin.y - amount,
        rect.size.width + amount * 2.0,
        rect.size.height + amount * 2.0,
    )
}

fn intersect(a: Rect, b: Rect) -> Rect {
    let x = a.origin.x.max(b.origin.x);
    let y = a.origin.y.max(b.origin.y);
    let right = (a.origin.x + a.size.width).min(b.origin.x + b.size.width);
    let bottom = (a.origin.y + a.size.height).min(b.origin.y + b.size.height);
    Rect::new(x, y, (right - x).max(0.0), (bottom - y).max(0.0))
}
