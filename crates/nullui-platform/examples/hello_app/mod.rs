//! A hand-written [`App`]: fills, Persian and English text, a shadow and two
//! panes of glass. Drag the round lens; tap the button to change the theme.

use std::time::Duration;

use nullui_core::{
    App, Color, DrawCmd, Environment, Event, Point, PointerPhase, Rect, Scene, TextMeasure,
    TextStyle,
};

const TITLE: TextStyle = TextStyle {
    size: 34.0,
    line_height: 42.0,
    weight: 700,
};
const BODY: TextStyle = TextStyle {
    size: 17.0,
    line_height: 26.0,
    weight: 400,
};
const LENS: f32 = 120.0;

/// State of the demo.
#[derive(Default)]
pub struct Hello {
    /// Top-left of the lens once it has been placed.
    lens: Option<Point>,
    /// The pointer dragging it and where it holds it.
    drag: Option<(u64, Point)>,
    button: Rect,
    toggled: bool,
}

/// Adds a filled rounded rectangle.
fn fill(scene: &mut Scene, rect: Rect, radius: f32, color: Color) {
    scene.commands.push(DrawCmd::Fill {
        rect,
        radius,
        color,
    });
}

/// Adds wrapped text at `x`, `y` and returns its height. `right` hangs it from
/// the right edge of the given width instead.
fn write(
    scene: &mut Scene,
    measure: &mut dyn TextMeasure,
    text: &str,
    style: TextStyle,
    color: Color,
    area: Rect,
    right: bool,
) -> f32 {
    let size = measure.measure(text, style, area.size.width);
    let x = if right {
        area.origin.x + area.size.width - size.width
    } else {
        area.origin.x
    };
    scene.commands.push(DrawCmd::Text {
        rect: Rect::new(x, area.origin.y, size.width, size.height),
        text: text.to_owned(),
        style,
        color,
    });
    size.height
}

impl App for Hello {
    fn event(&mut self, event: &Event) -> bool {
        let Event::Pointer {
            id,
            phase,
            position,
            ..
        } = *event
        else {
            return false;
        };
        match (phase, self.drag, self.lens) {
            (PointerPhase::Down, None, Some(lens))
                if Rect::new(lens.x, lens.y, LENS, LENS).contains(position) =>
            {
                let grip = Point {
                    x: position.x - lens.x,
                    y: position.y - lens.y,
                };
                self.drag = Some((id, grip));
                false
            }
            (PointerPhase::Down, None, _) if self.button.contains(position) => {
                self.toggled = !self.toggled;
                true
            }
            (PointerPhase::Move, Some((held, grip)), _) if held == id => {
                self.lens = Some(Point {
                    x: position.x - grip.x,
                    y: position.y - grip.y,
                });
                true
            }
            (PointerPhase::Up | PointerPhase::Cancel, Some((held, _)), _) if held == id => {
                self.drag = None;
                false
            }
            _ => false,
        }
    }

    fn frame(
        &mut self,
        environment: &Environment,
        text: &mut dyn TextMeasure,
        _: Duration,
        scene: &mut Scene,
    ) -> bool {
        let dark = environment.dark != self.toggled;
        let (width, height) = (environment.size.width, environment.size.height);
        let ink = if dark {
            Color::hex(0xff_ffff)
        } else {
            Color::hex(0x1c_1c1e)
        };
        let paper = if dark { 0x00_0000 } else { 0xf2_f2f7 };
        fill(
            scene,
            Rect::new(0.0, 0.0, width, height),
            0.0,
            Color::hex(paper),
        );

        // Bright shapes for the glass to bend.
        let colors = [0xff_9500, 0xff_2d55, 0xaf_52de, 0x00_7aff, 0x34_c759];
        for (index, hex) in colors.into_iter().enumerate() {
            let step = width / colors.len() as f32;
            let rect = Rect::new(
                index as f32 * step + 6.0,
                170.0 + (index % 2) as f32 * 60.0,
                step - 12.0,
                260.0,
            );
            fill(scene, rect, 28.0, Color::hex(hex));
        }

        let safe = Rect::new(0.0, 0.0, width, height).inset(environment.safe_area);
        let column = (safe.size.width - 40.0).clamp(0.0, 420.0);
        let left = safe.origin.x + (safe.size.width - column) / 2.0;
        let top = safe.origin.y + 24.0;
        let line = |y: f32| Rect::new(left, y, column, 0.0);
        let used = write(scene, text, "NullUI", TITLE, ink, line(top), false);
        write(
            scene,
            text,
            "سلام! شیشه‌ی مایع از صفر",
            BODY,
            ink,
            line(top + used + 4.0),
            true,
        );

        let card = Rect::new(left, top + 210.0, column, 190.0);
        scene.commands.push(DrawCmd::Shadow {
            rect: card,
            radius: 32.0,
            blur: 30.0,
            offset: Point { x: 0.0, y: 12.0 },
            color: Color::hex(0).alpha(0.28),
        });
        let tint = if dark {
            Color::hex(0x1c_1c1e).alpha(0.45)
        } else {
            Color::hex(0xff_ffff).alpha(0.38)
        };
        scene.commands.push(DrawCmd::Glass {
            rect: card,
            radius: 32.0,
            blur: 18.0,
            refraction: 0.7,
            tint,
        });
        let inside = |y: f32| Rect::new(left + 20.0, card.origin.y + y, column - 40.0, 0.0);
        write(
            scene,
            text,
            "متن فارسی راست‌چین می‌شود و با English و عدد ۱۴۰۵ قاطی می‌شود.",
            BODY,
            ink,
            inside(18.0),
            true,
        );
        self.button = Rect::new(left + 20.0, card.origin.y + 118.0, column - 40.0, 50.0);
        fill(scene, self.button, 25.0, Color::hex(0x00_7aff));
        let label = "تغییر پوسته";
        let size = text.measure(label, BODY, column);
        scene.commands.push(DrawCmd::Text {
            rect: Rect::new(
                self.button.origin.x + (self.button.size.width - size.width) / 2.0,
                self.button.origin.y + (self.button.size.height - size.height) / 2.0,
                size.width,
                size.height,
            ),
            text: label.to_owned(),
            style: BODY,
            color: Color::hex(0xff_ffff),
        });

        let lens = *self.lens.get_or_insert(Point {
            x: left + column - LENS - 16.0,
            y: top + 100.0,
        });
        scene.commands.push(DrawCmd::Glass {
            rect: Rect::new(lens.x, lens.y, LENS, LENS),
            radius: LENS / 2.0,
            blur: 0.0,
            refraction: 1.0,
            tint: Color::hex(0xff_ffff).alpha(0.04),
        });
        false
    }
}
