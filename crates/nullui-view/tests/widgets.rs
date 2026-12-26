//! Scrolling, text entry, navigation and sheets, driven headless.

use std::time::Duration;

use nullui_core::{
    App, Environment, Event, Key, Point, PointerPhase, Scene, Size, TextMeasure, TextStyle,
};
use nullui_view::{
    Host, Node, View, button, column, link, nav_bar, scroll, sheet, text_field, toggle,
};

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
struct Demo {
    name: String,
    opened: Option<usize>,
    asking: bool,
    deleted: bool,
    banner: bool,
    on: bool,
}

impl View for Demo {
    fn body(&self) -> Node<Self> {
        if let Some(row) = self.opened {
            return column([
                nav_bar(format!("Row {row}"), |demo: &mut Self| demo.opened = None),
                button("Delete", |demo: &mut Self| demo.asking = true),
                sheet(
                    self.asking,
                    |demo: &mut Self| demo.asking = false,
                    [button("Delete row", |demo: &mut Self| demo.deleted = true)],
                ),
            ]);
        }
        let mut top = Vec::new();
        if self.banner {
            top.push(toggle(false, |_: &mut Self, _| {}).key("banner"));
        }
        top.push(toggle(self.on, |demo: &mut Self, on| demo.on = on).key("main"));
        top.push(text_field("Name", &self.name, |demo: &mut Self, name| {
            demo.name = name
        }));
        top.push(scroll((0..30).map(|row| {
            link(format!("Row {row}"), "", move |demo: &mut Self| {
                demo.opened = Some(row);
            })
        })));
        column(top)
    }

    fn can_go_back(&self) -> bool {
        self.opened.is_some()
    }

    fn go_back(&mut self) {
        self.opened = None;
    }
}

fn draw(app: &mut Host<Demo>) -> bool {
    let environment = Environment {
        size: Size {
            width: 360.0,
            height: 640.0,
        },
        ..Environment::default()
    };
    app.frame(
        &environment,
        &mut Mono,
        Duration::from_millis(16),
        &mut Scene::default(),
    )
}

fn pointer(app: &mut Host<Demo>, phase: PointerPhase, y: f32, millis: u64) {
    app.event(&Event::Pointer {
        id: 1,
        phase,
        position: Point { x: 30.0, y },
        time: Duration::from_millis(millis),
    });
}

fn tap(app: &mut Host<Demo>, y: f32) {
    draw(app);
    pointer(app, PointerPhase::Down, y, 0);
    pointer(app, PointerPhase::Up, y, 10);
    draw(app);
}

fn key(app: &mut Host<Demo>, key: Key) {
    draw(app);
    app.event(&Event::Key { key, shift: false });
}

// Toggle row 16..60, field 72..116, list from 128 with 52 point rows.

#[test]
fn typing_edits_the_focused_field() {
    let mut app = Host::new(Demo::default());
    tap(&mut app, 94.0);
    app.event(&Event::Text("سلامx".into()));
    key(&mut app, Key::Backspace);
    assert_eq!(app.state().name, "سلام");
    key(&mut app, Key::Space);
    assert!(!app.state().on, "space in a field activates nothing");
}

#[test]
fn dragging_scrolls_without_activating_and_flings() {
    let mut app = Host::new(Demo::default());
    draw(&mut app);
    pointer(&mut app, PointerPhase::Down, 500.0, 0);
    pointer(&mut app, PointerPhase::Move, 240.0, 16);
    pointer(&mut app, PointerPhase::Up, 240.0, 20);
    assert_eq!(app.state().opened, None);
    assert!(draw(&mut app), "still flinging");
    while draw(&mut app) {}
    tap(&mut app, 140.0);
    assert!(app.state().opened.is_some_and(|row| row >= 5));
}

#[test]
fn back_leaves_the_sheet_first_and_then_the_screen() {
    let mut app = Host::new(Demo::default());
    tap(&mut app, 140.0);
    assert_eq!(app.state().opened, Some(0));
    tap(&mut app, 97.0);
    assert!(app.state().asking && app.can_go_back());
    draw(&mut app);
    app.event(&Event::Back);
    assert!(!app.state().asking);
    assert_eq!(app.state().opened, Some(0));
    draw(&mut app);
    app.event(&Event::Back);
    assert_eq!(app.state().opened, None);
}

#[test]
fn a_sheet_blocks_what_is_behind_it() {
    let mut app = Host::new(Demo::default());
    tap(&mut app, 140.0);
    tap(&mut app, 97.0);
    while draw(&mut app) {}
    // Where the back button is: the scrim takes the tap.
    tap(&mut app, 38.0);
    assert!(!app.state().asking);
    assert_eq!(app.state().opened, Some(0));
}

#[test]
fn a_key_keeps_focus_when_siblings_appear() {
    let mut app = Host::new(Demo::default());
    key(&mut app, Key::Tab);
    app.state_mut().banner = true;
    key(&mut app, Key::Enter);
    assert!(app.state().on);
}

struct Nested;

impl View for Nested {
    fn body(&self) -> Node<Self> {
        column([column([scroll(
            (0..30).map(|row| link(format!("{row}"), "", |_| {})),
        )])])
    }
}

#[test]
fn a_scroll_inside_columns_still_gets_the_height() {
    let mut app = Host::new(Nested);
    let environment = Environment {
        size: Size {
            width: 360.0,
            height: 640.0,
        },
        ..Environment::default()
    };
    app.frame(
        &environment,
        &mut Mono,
        Duration::ZERO,
        &mut Scene::default(),
    );
    assert!(app.touch_targets().count() > 5);
}
