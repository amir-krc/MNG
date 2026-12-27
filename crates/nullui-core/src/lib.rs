//! The contract between the UI half and the platform half of NullUI.
//!
//! All lengths are logical points with the origin at the top left and y growing
//! downwards. Colors are straight-alpha sRGB.

mod app;
mod geometry;
mod paint;

pub use app::{App, Environment, Event, Key, PointerPhase};
pub use geometry::{Insets, Point, Rect, Size};
pub use paint::{Bitmap, Color, DrawCmd, Scene, TextMeasure, TextStyle};
