//! Cursor movement, the keyboard request and custom colors.

use std::time::Duration;

use nullui_core::{
    App, Color, DrawCmd, Environment, Event, Key, Point, PointerPhase, Scene, Size, TextMeasure,
    TextStyle,
};
use nullui_view::{Host, Node, Theme, View, button, column, text_field};

/// Every character is ten points wide.
struct Mono;

impl TextMeasure for Mono {
    fn measure(&mut self, text: &str, style: TextStyle, _: f32) -> Size {
        Size {
            width: text.chars().count() as f32 * 10.0,
            height: style.line_height,
        }
    }
}

#[derive(Default)]
struct Form {
    name: String,
}

impl View for Form {
    fn body(&self) -> Node<Self> {
        column([
            text_field("Name", &self.name, |form: &mut Self, name| form.name = name),
            button("Save", |_| {}),
        ])
    }

    fn theme(&self, dark: bool) -> Theme {
        Theme {
            accent: Color::hex(0x8a_2be2),
            ..Theme::new(dark)
        }
    }
}

fn frame(host: &mut Host<Form>) -> Scene {
    let environment = Environment {
        size: Size {
            width: 360.0,
            height: 640.0,
        },
        scale: 1.0,
        ..Environment::default()
    };
    let mut scene = Scene::default();
    host.frame(&environment, &mut Mono, Duration::ZERO, &mut scene);
    scene
}

fn tap(host: &mut Host<Form>, x: f32, y: f32) {
    for phase in [PointerPhase::Down, PointerPhase::Up] {
        host.event(&Event::Pointer {
            id: 0,
            phase,
            position: Point { x, y },
            time: Duration::ZERO,
        });
        frame(host);
    }
}

fn press(host: &mut Host<Form>, key: Key) {
    host.event(&Event::Key { key, shift: false });
    frame(host);
}

fn write(host: &mut Host<Form>, text: &str) {
    host.event(&Event::Text(text.into()));
    frame(host);
}

/// A host with the middle of its field.
fn form(name: &str) -> (Host<Form>, Point) {
    let mut host = Host::new(Form { name: name.into() });
    frame(&mut host);
    let field = host.touch_targets().next().expect("a field");
    let middle = Point {
        x: field.origin.x,
        y: field.origin.y + field.size.height / 2.0,
    };
    (host, middle)
}

#[test]
fn a_tap_places_the_cursor_and_arrows_move_it() {
    let (mut host, field) = form("abcd");
    // Two characters after the 12 point padding.
    tap(&mut host, field.x + 12.0 + 21.0, field.y);
    write(&mut host, "X");
    assert_eq!(host.state().name, "abXcd");
    press(&mut host, Key::Left);
    press(&mut host, Key::Backspace);
    assert_eq!(host.state().name, "aXcd");
    press(&mut host, Key::Right);
    write(&mut host, "Y");
    assert_eq!(host.state().name, "aXYcd");
}

#[test]
fn right_to_left_text_moves_with_the_arrows_on_screen() {
    let (mut host, field) = form("سلم");
    tap(&mut host, field.x + 13.0, field.y);
    // The end of right-to-left text is on the left, so right goes back.
    press(&mut host, Key::Right);
    write(&mut host, "ا");
    assert_eq!(host.state().name, "سلام");
}

#[test]
fn the_keyboard_is_wanted_only_while_a_field_is_edited() {
    let (mut host, field) = form("");
    assert!(!host.wants_keyboard());
    tap(&mut host, field.x + 20.0, field.y);
    assert!(host.wants_keyboard());
    tap(&mut host, field.x + 20.0, 600.0);
    assert!(!host.wants_keyboard());
}

#[test]
fn an_app_can_choose_its_accent() {
    let (mut host, _) = form("");
    let accent = Color::hex(0x8a_2be2);
    assert!(
        frame(&mut host)
            .commands
            .iter()
            .any(|command| matches!(command, DrawCmd::Fill { color, .. } if *color == accent))
    );
}
