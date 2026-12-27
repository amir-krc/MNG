//! NullUI: state is a struct, `body` describes the screen, actions change it.
//!
//! ```no_run
//! use nullui::{Node, View, button, column, title};
//!
//! #[derive(Default)]
//! struct Counter(u32);
//!
//! impl View for Counter {
//!     fn body(&self) -> Node<Self> {
//!         column([
//!             title(format!("{}", self.0)),
//!             button("Add", |counter: &mut Self| counter.0 += 1),
//!         ])
//!     }
//! }
//!
//! fn main() -> Result<(), nullui::Error> {
//!     nullui::run("Counter", Counter::default())
//! }
//! ```
//!
//! [`check`] and [`preview`] let tests and coding agents inspect a screen
//! without opening a window.

mod lint;
mod png;
mod preview;

pub use lint::{Issue, Rule, check, lint};
pub use nullui_core::{App, Bitmap, Color, Environment, Insets, Size};
pub use nullui_image::jpeg;
#[cfg(target_os = "android")]
pub use nullui_platform::AndroidApp;
pub use nullui_platform::{Error, redraw};
pub use nullui_view::*;
pub use preview::{preview, previews};

/// Opens a desktop window titled `title` and runs `state` until it closes.
///
/// # Errors
/// Returns an error if the event loop or the GPU cannot be set up.
#[cfg(not(target_os = "android"))]
pub fn run(title: &str, state: impl View) -> Result<(), Error> {
    nullui_platform::run(title, Host::new(state))
}

/// Runs `state` inside the Android activity handed to `android_main`.
///
/// # Errors
/// Returns an error if the event loop or the GPU cannot be set up.
#[cfg(target_os = "android")]
pub fn run_android(android: AndroidApp, state: impl View) -> Result<(), Error> {
    nullui_platform::run_android(android, Host::new(state))
}

/// A phone screen and a desktop window, each light and dark.
fn standard_screens() -> [(&'static str, Environment); 4] {
    let screen = |width, height, dark, top, bottom| Environment {
        size: Size { width, height },
        scale: 2.0,
        safe_area: Insets {
            top,
            bottom,
            ..Insets::default()
        },
        dark,
        reduced_motion: false,
    };
    [
        ("phone-light", screen(360.0, 780.0, false, 32.0, 24.0)),
        ("phone-dark", screen(360.0, 780.0, true, 32.0, 24.0)),
        ("desktop-light", screen(1024.0, 720.0, false, 0.0, 0.0)),
        ("desktop-dark", screen(1024.0, 720.0, true, 0.0, 0.0)),
    ]
}

/// Draws frames until the screen rests and returns the last one.
fn settle<S: View>(
    host: &mut Host<S>,
    environment: &Environment,
    text: &mut nullui_text::TextEngine,
) -> nullui_core::Scene {
    let mut scene = nullui_core::Scene::default();
    for _ in 0..100 {
        scene = nullui_core::Scene::default();
        let step = std::time::Duration::from_millis(100);
        if !host.frame(environment, text, step, &mut scene) {
            break;
        }
    }
    scene
}
