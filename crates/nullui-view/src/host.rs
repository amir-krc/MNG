use std::time::Duration;

use nullui_core::{
    App, Color, DrawCmd, Environment, Event, Key, Point, PointerPhase, Rect, Scene, Size,
    TextMeasure, TextStyle,
};
use nullui_layout::distribute;
use nullui_motion::Spring;

use crate::View;
use crate::node::{Action, Kind, Node};
use crate::theme::{HEADLINE, Theme};

const GAP: f32 = 12.0;
const MARGIN: f32 = 16.0;
const BUTTON_HEIGHT: f32 = 50.0;
const BUTTON_PADDING: f32 = 20.0;

/// A button as last drawn. Its index in paint order identifies it.
struct Target<S> {
    rect: Rect,
    action: Action<S>,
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
        if let Some(target) = self.targets.get(index) {
            (target.action.clone())(&mut self.state);
            // Positions are stale until the next frame.
            self.targets.clear();
        }
    }

    fn draw(
        &mut self,
        node: Node<S>,
        rect: Rect,
        theme: Theme,
        text: &mut dyn TextMeasure,
        scene: &mut Scene,
    ) {
        match node.0 {
            Kind::Text(content, style) => {
                scene
                    .commands
                    .push(label(rect, content, style, theme.label));
            }
            Kind::Button(content, action) => {
                let index = self.targets.len();
                self.targets.push(Target { rect, action });
                let depth = if self.pressed == index {
                    self.press.value()
                } else {
                    0.0
                };
                let shape = shrink(rect, depth * 0.04);
                if self.focus == Some(index) {
                    scene.commands.push(DrawCmd::Fill {
                        rect: shrink_by(shape, -3.0),
                        radius: 17.0,
                        color: theme.accent.alpha(0.4),
                    });
                }
                scene.commands.push(DrawCmd::Fill {
                    rect: shape,
                    radius: 14.0,
                    color: theme.accent,
                });
                let size = text.measure(&content, HEADLINE, rect.size.width);
                let centered = Rect::new(
                    rect.origin.x + (rect.size.width - size.width) / 2.0,
                    rect.origin.y + (rect.size.height - size.height) / 2.0,
                    size.width,
                    size.height,
                );
                scene
                    .commands
                    .push(label(centered, content, HEADLINE, Color::hex(0xff_ffff)));
            }
            Kind::Column(children) => {
                let lengths: Vec<_> = children
                    .iter()
                    .map(|child| measure(child, rect.size.width, text).map(|size| size.height))
                    .collect();
                let placed = distribute(rect.size.height, GAP, &lengths);
                for (child, (offset, height)) in children.into_iter().zip(placed) {
                    let area = Rect::new(
                        rect.origin.x,
                        rect.origin.y + offset,
                        rect.size.width,
                        height,
                    );
                    self.draw(child, area, theme, text, scene);
                }
            }
            Kind::Row(children) => {
                let lengths: Vec<_> = children
                    .iter()
                    .map(|child| measure(child, rect.size.width, text).map(|size| size.width))
                    .collect();
                let placed = distribute(rect.size.width, GAP, &lengths);
                for (child, (offset, width)) in children.into_iter().zip(placed) {
                    let area = Rect::new(
                        rect.origin.x + offset,
                        rect.origin.y,
                        width,
                        rect.size.height,
                    );
                    self.draw(child, area, theme, text, scene);
                }
            }
            Kind::Spacer => {}
        }
    }
}

/// Returns the natural size of `node`, or `None` for a spacer.
fn measure<S>(node: &Node<S>, width: f32, text: &mut dyn TextMeasure) -> Option<Size> {
    match &node.0 {
        Kind::Text(content, style) => Some(text.measure(content, *style, width)),
        Kind::Button(content, _) => {
            let label = text.measure(content, HEADLINE, width);
            Some(Size {
                width: (label.width + BUTTON_PADDING * 2.0).min(width),
                height: BUTTON_HEIGHT,
            })
        }
        Kind::Column(children) | Kind::Row(children) => {
            let vertical = matches!(node.0, Kind::Column(_));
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
            Some(total)
        }
        Kind::Spacer => None,
    }
}

fn label(rect: Rect, text: String, style: TextStyle, color: Color) -> DrawCmd {
    DrawCmd::Text {
        rect,
        text,
        style,
        color,
    }
}

fn shrink_by(rect: Rect, amount: f32) -> Rect {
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
                    true
                }
                PointerPhase::Move if self.held.is_some_and(|held| held.0 == id) => {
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
        let mut content = screen.inset(environment.safe_area);
        content = shrink_by(content, MARGIN);
        self.targets.clear();
        let root = self.state.body();
        self.draw(root, content, theme, text, scene);
        !self.press.is_settled()
    }
}
