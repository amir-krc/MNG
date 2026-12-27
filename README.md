# NullUI

A declarative UI framework written in Rust from scratch, with Apple HIG style
defaults, liquid glass, and tools that let AI coding agents check their work.

```rust
use nullui::{Node, View, button, column, title};

#[derive(Default)]
struct Counter(u32);

impl View for Counter {
    fn body(&self) -> Node<Self> {
        column([
            title(format!("{}", self.0)),
            button("Add", |counter: &mut Self| counter.0 += 1),
        ])
    }
}

fn main() -> Result<(), nullui::Error> {
    nullui::run("Counter", Counter::default())
}
```

```sh
cargo run -p nullui --example starter             # open the window
cargo run -p nullui --example starter -- preview  # design checks and screenshots
```

Early development: desktop works. CI builds a glass music player APK for Android (the
`nullui-demo-apk` artifact), not yet verified on a device.
See [docs/DESIGN.md](docs/DESIGN.md) for what is done and missing, and
[AGENTS.md](AGENTS.md) for coding agents.
