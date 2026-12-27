//! Headless behaviour of a hosted view.

use std::time::Duration;

use nullui_core::{
    App, DrawCmd, Environment, Event, Insets, Key, Point, PointerPhase, Rect, Scene, Size,
    TextMeasure, TextStyle,
};
use nullui_view::{Host, Node, View, button, column, spacer, title};

struct Mono;

impl TextMeasure for Mono {
    fn measure(&mut self, text: &str, style: TextStyle, max_width: f32) -> Size {
        Size {
            width: (text.chars().count() as f32 * style.size * 0.5).min(max_width),
            height: style.line_height,
        }
    }
}

#[derive(Default)]
struct Counter(u32);

impl View for Counter {
    fn body(&self) -> Node<Self> {
        column([
            title(format!("{}", self.0)),
            spacer(),
            button("Add", |counter: &mut Self| counter.0 += 1),
        ])
    }
}

fn draw(app: &mut Host<Counter>) -> (Scene, bool) {
    let environment = Environment {
        size: Size {
            width: 360.0,
            height: 640.0,
        },
        safe_area: Insets {
            top: 24.0,
            ..Insets::default()
        },
        ..Environment::default()
    };
    let mut scene = Scene::default();
    let more = app.frame(
        &environment,
        &mut Mono,
        Duration::from_millis(16),
        &mut scene,
    );
    (scene, more)
}

fn pointer(app: &mut Host<Counter>, phase: PointerPhase, x: f32, y: f32) {
    app.event(&Event::Pointer {
        id: 1,
        phase,
        position: Point { x, y },
        time: Duration::ZERO,
    });
}

#[test]
fn button_sits_at_the_bottom_inside_the_safe_area() {
    let (scene, _) = draw(&mut Host::new(Counter::default()));
    let button = Rect::new(16.0, 574.0, 328.0, 50.0);
    assert!(
        scene
            .commands
            .iter()
            .any(|cmd| matches!(cmd, DrawCmd::Glass { rect, .. } if *rect == button))
    );
}

#[test]
fn only_a_release_inside_activates() {
    let mut app = Host::new(Counter::default());
    draw(&mut app);
    pointer(&mut app, PointerPhase::Down, 100.0, 600.0);
    pointer(&mut app, PointerPhase::Up, 100.0, 100.0);
    assert_eq!(app.state().0, 0);
    draw(&mut app);
    pointer(&mut app, PointerPhase::Down, 100.0, 600.0);
    pointer(&mut app, PointerPhase::Up, 100.0, 600.0);
    assert_eq!(app.state().0, 1);
}

#[test]
fn press_animates_then_rests() {
    let mut app = Host::new(Counter::default());
    draw(&mut app);
    pointer(&mut app, PointerPhase::Down, 100.0, 600.0);
    assert!(draw(&mut app).1);
    pointer(&mut app, PointerPhase::Cancel, 100.0, 600.0);
    assert!((0..120).any(|_| !draw(&mut app).1));
}

#[test]
fn keyboard_reaches_and_activates_the_button() {
    let mut app = Host::new(Counter::default());
    draw(&mut app);
    for key in [Key::Tab, Key::Enter] {
        app.event(&Event::Key { key, shift: false });
    }
    assert_eq!(app.state().0, 1);
}
