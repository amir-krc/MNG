use std::time::Duration;

use nullui_core::{Color, DrawCmd, Point, Rect, Scene, Size, TextMeasure, TextStyle};
use nullui_layout::distribute;
use nullui_motion::Spring;

use crate::host::{Control, Target};
use crate::node::{Action, Kind, Node};
use crate::theme::{HEADLINE, Theme};

pub(crate) const MARGIN: f32 = 16.0;
pub(crate) const THUMB: f32 = 28.0;
const GAP: f32 = 12.0;
const BUTTON_HEIGHT: f32 = 50.0;
const BUTTON_PADDING: f32 = 20.0;
const CARD_PADDING: f32 = 16.0;
const TOGGLE: Size = Size {
    width: 51.0,
    height: 31.0,
};
const CONTROL_HEIGHT: f32 = 44.0;
const TAB_HEIGHT: f32 = 62.0;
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
    pub motion: &'a mut Vec<Spring>,
    pub slot: usize,
    pub moving: bool,
    pub elapsed: Duration,
    pub reduced_motion: bool,
    pub focus: Option<usize>,
    /// The pressed target and how deep.
    pub pressed: (usize, f32),
}

impl<S> Painter<'_, S> {
    fn fill(&mut self, rect: Rect, radius: f32, color: Color) {
        self.scene.commands.push(DrawCmd::Fill {
            rect,
            radius,
            color,
        });
    }

    fn label(&mut self, rect: Rect, text: String, style: TextStyle, color: Color) {
        self.scene.commands.push(DrawCmd::Text {
            rect,
            text,
            style,
            color,
        });
    }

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

    /// Registers a target and draws its focus ring. Returns its index.
    fn target(&mut self, rect: Rect, radius: f32, control: Control<S>) -> usize {
        let index = self.targets.len();
        self.targets.push(Target { rect, control });
        if self.focus == Some(index) {
            let color = self.theme.accent.alpha(0.4);
            self.fill(shrink_by(rect, -3.0), radius + 3.0, color);
        }
        index
    }

    /// Returns the next spring's value on its way to `target`.
    /// Springs are matched by paint order.
    fn animate(&mut self, target: f32) -> f32 {
        if self.slot == self.motion.len() {
            self.motion.push(Spring::new(target, 0.35, 0.75));
        }
        let spring = &mut self.motion[self.slot];
        self.slot += 1;
        spring.set_target(target);
        if self.reduced_motion {
            spring.finish();
        } else {
            spring.advance(self.elapsed);
        }
        self.moving |= !spring.is_settled();
        spring.value()
    }

    pub fn draw(&mut self, node: Node<S>, rect: Rect) {
        match node.0 {
            Kind::Text(content, style) => {
                let color = self.theme.label;
                self.label(rect, content, style, color);
            }
            Kind::Button(content, action) => self.button(content, action, rect),
            Kind::Column(children) => self.column(children, rect),
            Kind::Row(children) => self.row(children, rect),
            Kind::Card(children) => {
                let color = self.theme.surface;
                self.fill(rect, 16.0, color);
                self.column(children, shrink_by(rect, CARD_PADDING));
            }
            Kind::Toggle(on, action) => self.toggle(on, action, rect),
            Kind::Slider { value, range, set } => {
                let span = range.end() - range.start();
                let fraction = if span > 0.0 {
                    ((value - range.start()) / span).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let control = Control::Slide { value, range, set };
                self.target(rect, THUMB / 2.0, control);
                let middle = rect.origin.y + rect.size.height / 2.0;
                let center = THUMB / 2.0 + (rect.size.width - THUMB) * fraction;
                let track = Rect::new(rect.origin.x, middle - 3.0, rect.size.width, 6.0);
                let color = self.theme.track;
                self.fill(track, 3.0, color);
                let filled = Rect::new(track.origin.x, track.origin.y, center, 6.0);
                let accent = self.theme.accent;
                self.fill(filled, 3.0, accent);
                let thumb = Rect::new(
                    rect.origin.x + center - THUMB / 2.0,
                    middle - THUMB / 2.0,
                    THUMB,
                    THUMB,
                );
                self.knob(thumb);
            }
            Kind::Tabs { selected, items } => self.tabs(selected, items, rect),
            Kind::Spacer => {}
        }
    }

    fn knob(&mut self, rect: Rect) {
        let radius = rect.size.height / 2.0;
        self.scene.commands.push(DrawCmd::Shadow {
            rect,
            radius,
            blur: 8.0,
            offset: Point { x: 0.0, y: 2.0 },
            color: Color::hex(0).alpha(0.2),
        });
        self.fill(rect, radius, WHITE);
    }

    fn button(&mut self, content: String, action: Action<S>, rect: Rect) {
        let index = self.target(rect, 14.0, Control::Tap(action));
        let depth = if self.pressed.0 == index {
            self.pressed.1
        } else {
            0.0
        };
        let shape = shrink(rect, depth * 0.04);
        let accent = self.theme.accent;
        self.fill(shape, 14.0, accent);
        self.centered(rect, content, HEADLINE, WHITE);
    }

    fn toggle(&mut self, on: bool, action: Action<S>, rect: Rect) {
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
        self.target(touch, 16.0, Control::Tap(action));
        let position = self.animate(if on { 1.0 } else { 0.0 });
        let color = if on {
            self.theme.positive
        } else {
            self.theme.track
        };
        self.fill(track, TOGGLE.height / 2.0, color);
        let knob = TOGGLE.height - 4.0;
        let travel = TOGGLE.width - knob - 4.0;
        self.knob(Rect::new(
            track.origin.x + 2.0 + travel * position,
            track.origin.y + 2.0,
            knob,
            knob,
        ));
    }

    fn tabs(&mut self, selected: usize, items: Vec<(String, Action<S>)>, rect: Rect) {
        if items.is_empty() {
            return;
        }
        self.scene.commands.push(DrawCmd::Glass {
            rect,
            radius: rect.size.height / 2.0,
            blur: 20.0,
            refraction: 0.5,
            tint: self.theme.surface.alpha(0.55),
        });
        let inner = shrink_by(rect, 4.0);
        let width = inner.size.width / items.len() as f32;
        let position = self.animate(selected.min(items.len() - 1) as f32);
        let pill = Rect::new(
            inner.origin.x + width * position,
            inner.origin.y,
            width,
            inner.size.height,
        );
        let track = self.theme.track;
        self.fill(pill, inner.size.height / 2.0, track);
        for (index, (name, action)) in items.into_iter().enumerate() {
            let cell = Rect::new(
                inner.origin.x + width * index as f32,
                inner.origin.y,
                width,
                inner.size.height,
            );
            self.target(cell, inner.size.height / 2.0, Control::Tap(action));
            let color = if index == selected {
                self.theme.accent
            } else {
                self.theme.label
            };
            self.centered(cell, name, HEADLINE, color);
        }
    }

    fn column(&mut self, children: Vec<Node<S>>, rect: Rect) {
        let lengths: Vec<_> = children
            .iter()
            .map(|child| measure(child, rect.size.width, self.text).map(|size| size.height))
            .collect();
        let placed = distribute(rect.size.height, GAP, &lengths);
        for (child, (offset, height)) in children.into_iter().zip(placed) {
            let area = Rect::new(
                rect.origin.x,
                rect.origin.y + offset,
                rect.size.width,
                height,
            );
            self.draw(child, area);
        }
    }

    fn row(&mut self, children: Vec<Node<S>>, rect: Rect) {
        let lengths: Vec<_> = children
            .iter()
            .map(|child| measure(child, rect.size.width, self.text).map(|size| size.width))
            .collect();
        let placed = distribute(rect.size.width, GAP, &lengths);
        for (child, (offset, width)) in children.into_iter().zip(placed) {
            let area = Rect::new(
                rect.origin.x + offset,
                rect.origin.y,
                width,
                rect.size.height,
            );
            self.draw(child, area);
        }
    }
}

/// Returns the natural size of `node`, or `None` for a spacer.
fn measure<S>(node: &Node<S>, width: f32, text: &mut dyn TextMeasure) -> Option<Size> {
    let size = |width, height| Some(Size { width, height });
    match &node.0 {
        Kind::Text(content, style) => Some(text.measure(content, *style, width)),
        Kind::Button(content, _) => {
            let label = text.measure(content, HEADLINE, width);
            size(
                (label.width + BUTTON_PADDING * 2.0).min(width),
                BUTTON_HEIGHT,
            )
        }
        Kind::Column(children) => Some(stack(children, true, width, text)),
        Kind::Row(children) => Some(stack(children, false, width, text)),
        Kind::Card(children) => {
            let padding = CARD_PADDING * 2.0;
            let inner = stack(children, true, (width - padding).max(0.0), text);
            size(width, inner.height + padding)
        }
        Kind::Toggle(..) => size(TOGGLE.width, CONTROL_HEIGHT),
        Kind::Slider { .. } => size(width, CONTROL_HEIGHT),
        Kind::Tabs { .. } => size(width, TAB_HEIGHT),
        Kind::Spacer => None,
    }
}

fn stack<S>(children: &[Node<S>], vertical: bool, width: f32, text: &mut dyn TextMeasure) -> Size {
    let gaps = GAP * children.len().saturating_sub(1) as f32;
    let mut total = Size::default();
    for size in children
        .iter()
        .filter_map(|child| measure(child, width, text))
    {
        if vertical {
            total.width = total.width.max(size.width);
            total.height += size.height;
        } else {
            total.width += size.width;
            total.height = total.height.max(size.height);
        }
    }
    if vertical {
        total.height += gaps;
    } else {
        total.width += gaps;
    }
    total
}

pub(crate) fn shrink_by(rect: Rect, amount: f32) -> Rect {
    Rect::new(
        rect.origin.x + amount,
        rect.origin.y + amount,
        rect.size.width - amount * 2.0,
        rect.size.height - amount * 2.0,
    )
}

fn shrink(rect: Rect, fraction: f32) -> Rect {
    let (x, y) = (
        rect.size.width * fraction / 2.0,
        rect.size.height * fraction / 2.0,
    );
    Rect::new(
        rect.origin.x + x,
        rect.origin.y + y,
        rect.size.width - x * 2.0,
        rect.size.height - y * 2.0,
    )
}
