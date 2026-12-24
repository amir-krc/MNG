//! A complete screen with every control, driven headless.

use std::time::Duration;

use nullui_core::{
    App, DrawCmd, Environment, Event, Key, Point, PointerPhase, Scene, Size, TextMeasure, TextStyle,
};
use nullui_view::{Host, Node, View, card, column, slider, spacer, tab_bar, title, toggle};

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
struct Player {
    muted: bool,
    volume: f32,
    tab: usize,
}

impl View for Player {
    fn body(&self) -> Node<Self> {
        column([
            title("Now playing"),
            card([
                toggle(self.muted, |player: &mut Self, on| player.muted = on),
                slider(self.volume, 0.0..=100.0, |player: &mut Self, value| {
                    player.volume = value;
                }),
            ]),
            spacer(),
            tab_bar(self.tab, ["Home", "Library"], |player: &mut Self, tab| {
                player.tab = tab;
            }),
        ])
    }
}

fn draw(app: &mut Host<Player>) -> (Scene, bool) {
    let environment = Environment {
        size: Size {
            width: 360.0,
            height: 640.0,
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

fn pointer(app: &mut Host<Player>, phase: PointerPhase, x: f32, y: f32) {
    app.event(&Event::Pointer {
        id: 1,
        phase,
        position: Point { x, y },
        time: Duration::ZERO,
    });
}

fn tap(app: &mut Host<Player>, x: f32, y: f32) {
    draw(app);
    pointer(app, PointerPhase::Down, x, y);
    pointer(app, PointerPhase::Up, x, y);
}

// Title 16..57, card 69..201: toggle row 85..129, slider row 141..185.
// Tab bar 562..624, two cells split at x = 180.

#[test]
fn toggle_and_tabs_change_state_and_animate() {
    let mut app = Host::new(Player::default());
    draw(&mut app);
    tap(&mut app, 50.0, 107.0);
    assert!(app.state().muted);
    assert!(draw(&mut app).1, "the knob is travelling");
    tap(&mut app, 270.0, 593.0);
    assert_eq!(app.state().tab, 1);
}

#[test]
fn slider_follows_a_drag_beyond_its_bounds() {
    let mut app = Host::new(Player::default());
    draw(&mut app);
    pointer(&mut app, PointerPhase::Down, 180.0, 163.0);
    assert!((app.state().volume - 50.0).abs() < 0.01);
    draw(&mut app);
    pointer(&mut app, PointerPhase::Move, 900.0, 400.0);
    assert_eq!(app.state().volume, 100.0);
    pointer(&mut app, PointerPhase::Up, 900.0, 400.0);
}

#[test]
fn arrows_step_the_focused_slider() {
    let mut app = Host::new(Player::default());
    draw(&mut app);
    for key in [Key::Tab, Key::Tab, Key::Right] {
        app.event(&Event::Key { key, shift: false });
    }
    assert_eq!(app.state().volume, 5.0);
}

#[test]
fn tab_bar_is_glass() {
    let (scene, _) = draw(&mut Host::new(Player::default()));
    assert!(
        scene
            .commands
            .iter()
            .any(|cmd| matches!(cmd, DrawCmd::Glass { .. }))
    );
}
