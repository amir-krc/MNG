//! Design checks on a drawn screen, following Apple's guidelines.

use std::fmt;

use nullui_core::{Color, DrawCmd, Environment, Point, Rect, Scene};
use nullui_text::TextEngine;
use nullui_view::{Host, Theme, View};

use crate::{settle, standard_screens};

/// The guideline an [`Issue`] breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// A control smaller than 44 by 44 points.
    SmallTarget,
    /// Text that is hard to read on what is behind it.
    LowContrast,
    /// A scroll that was left no room, so its content is invisible.
    Collapsed,
    /// Content past the edge of the screen; put it in a `scroll`.
    OffScreen,
    /// More than one prominent button; use `secondary_button`.
    CompetingButtons,
    /// Lorem ipsum, TODO or an empty label.
    PlaceholderCopy,
    /// Emoji used as interface decoration.
    Emoji,
}

/// One thing to fix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    /// What is broken.
    pub rule: Rule,
    /// Where, in words.
    pub detail: String,
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.rule, self.detail)
    }
}

/// Checks the current screen of `host` as it looks in `environment`.
pub fn lint<S: View>(host: &mut Host<S>, environment: &Environment) -> Vec<Issue> {
    let scene = settle(host, environment, &mut TextEngine::new());
    let mut issues = Vec::new();
    let mut report = |rule, detail: String| issues.push(Issue { rule, detail });
    for target in host.touch_targets() {
        let (width, height) = (target.size.width, target.size.height);
        if width < 44.0 || height < 44.0 {
            report(Rule::SmallTarget, format!("{width:.0}x{height:.0} control"));
        }
    }
    inspect(&scene, environment, &mut report);
    issues
}

/// Checks the current screen on a phone and a desktop, light and dark, and
/// returns each issue with the screen it appeared on.
pub fn check<S: View>(host: &mut Host<S>) -> Vec<String> {
    standard_screens()
        .iter()
        .flat_map(|(name, environment)| {
            lint(host, environment)
                .into_iter()
                .map(move |issue| format!("{name}: {issue}"))
        })
        .collect()
}

fn inspect(scene: &Scene, environment: &Environment, report: &mut impl FnMut(Rule, String)) {
    let accent = Theme::new(environment.dark).accent;
    let screen = Rect {
        origin: Point::default(),
        size: environment.size,
    };
    let mut clips: Vec<Rect> = Vec::new();
    let mut prominent = 0;
    for (index, command) in scene.commands.iter().enumerate() {
        match command {
            DrawCmd::PushClip { rect, .. } => {
                if rect.size.height < 1.0 {
                    report(Rule::Collapsed, "a scroll has no height".into());
                }
                clips.push(*rect);
            }
            DrawCmd::PopClip => {
                clips.pop();
            }
            DrawCmd::Fill { rect, color, .. } => {
                if *color == accent && rect.size.height > 40.0 {
                    prominent += 1;
                }
            }
            DrawCmd::Text {
                rect,
                text,
                style,
                color,
            } => {
                let trimmed = text.trim();
                let lower = trimmed.to_lowercase();
                if trimmed.is_empty() || lower.contains("lorem ipsum") || trimmed.contains("TODO") {
                    report(Rule::PlaceholderCopy, format!("{trimmed:?}"));
                }
                if trimmed
                    .chars()
                    .any(|c| matches!(c, '\u{1f300}'..='\u{1faff}' | '\u{2600}'..='\u{27bf}'))
                {
                    report(Rule::Emoji, format!("{trimmed:?}"));
                }
                let center = Point {
                    x: rect.origin.x + rect.size.width / 2.0,
                    y: rect.origin.y + rect.size.height / 2.0,
                };
                // Scrolled or clipped away text is not visible.
                if clips.iter().any(|clip| !clip.contains(center)) {
                    continue;
                }
                let bottom = rect.origin.y + rect.size.height;
                let right = rect.origin.x + rect.size.width;
                if clips.is_empty()
                    && (bottom > screen.size.height + 0.5 || right > screen.size.width + 0.5)
                {
                    report(Rule::OffScreen, format!("{trimmed:?}"));
                    continue;
                }
                let behind = backdrop(&scene.commands[..index], center);
                let ratio = contrast(over(*color, behind), behind);
                let large = style.size >= 24.0 || (style.size >= 19.0 && style.weight >= 700);
                let needed = if large { 3.0 } else { 4.5 };
                if ratio < needed {
                    report(
                        Rule::LowContrast,
                        format!("{trimmed:?} is {ratio:.1}:1, needs {needed}:1"),
                    );
                }
            }
            // A prominent button is glass tinted with the accent.
            DrawCmd::Glass { rect, tint, .. } => {
                if (tint.r, tint.g, tint.b) == (accent.r, accent.g, accent.b)
                    && rect.size.height > 40.0
                {
                    prominent += 1;
                }
            }
            DrawCmd::Shadow { .. } | DrawCmd::Image { .. } => {}
        }
    }
    if prominent > 1 {
        report(Rule::CompetingButtons, format!("{prominent} on one screen"));
    }
}

/// Returns the color under `point` after `commands`.
fn backdrop(commands: &[DrawCmd], point: Point) -> Color {
    commands
        .iter()
        .fold(Color::hex(0xff_ffff), |below, command| match command {
            DrawCmd::Fill { rect, color, .. } if rect.contains(point) => over(*color, below),
            DrawCmd::Glass { rect, tint, .. } if rect.contains(point) => over(*tint, below),
            _ => below,
        })
}

fn over(top: Color, below: Color) -> Color {
    let mix = |a: f32, b: f32| a * top.a + b * (1.0 - top.a);
    Color {
        r: mix(top.r, below.r),
        g: mix(top.g, below.g),
        b: mix(top.b, below.b),
        a: 1.0,
    }
}

/// The WCAG contrast ratio of two opaque colors.
fn contrast(a: Color, b: Color) -> f32 {
    let linear = |c: f32| {
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let light = |c: Color| 0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b);
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
