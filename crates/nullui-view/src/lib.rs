//! Declarative views: state is a struct, `body` describes it, actions change it.
//!
//! ```
//! use nullui_view::{Host, Node, View, button, column, title};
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
//! let app = Host::new(Counter::default());
//! # let _ = app;
//! ```

mod draw;
mod host;
mod node;
mod theme;

pub use host::Host;
pub use node::{
    Node, View, body, button, card, column, row, slider, spacer, tab_bar, title, toggle,
};
pub use theme::Theme;
