# NullUI design

NullUI is a Rust UI framework written from scratch. Priorities: Android first,
desktop second. It must be pleasant for AI coding agents: a small predictable
API, good-looking defaults in an Apple HIG style, and tools that check output.

## Independence rules

- Write everything from this document and public platform documentation.
- Never open, copy or port code, shaders, tests or docs from any UI framework,
  including earlier NullUI repositories.
- Allowed dependencies (infrastructure only): `wgpu`, `winit`, `cosmic-text`,
  `bytemuck`, `pollster`, and Android glue required by `winit`. Ask before adding
  any other. Their license notices ship with applications.

## Crates and owners

| Crate | Content | Owner |
|---|---|---|
| `nullui-core` | the contract: geometry, `DrawCmd`, `Event`, `App` | shared, frozen |
| `nullui-view` | declarative views, state, built-in controls, theme, hit testing, focus | A |
| `nullui-layout` | parent proposes a size, child answers | A |
| `nullui-motion` | springs and transitions | A |
| `nullui-render` | wgpu renderer for every `DrawCmd`, liquid glass | B |
| `nullui-text` | `TextMeasure` and glyph rasterization with cosmic-text | B |
| `nullui-platform` | winit event loop driving an `App`, Android then desktop | B |
| `nullui` | what applications depend on: `run`, `preview`, `check` | A |

The workspace takes every directory in `crates/`, so adding a crate needs no
edit to the root manifest except a shared dependency line.

Changing `nullui-core` needs the project owner to agree: write the proposal in
`docs/proposals/` and keep working.

## API

State is a struct, `body` describes it, setters change it. See
`crates/nullui/examples/starter.rs` for a complete application.

A node is identified between frames by its position and kind, or by `.key()`.
Animation, scroll position and focus follow that identity.

## Status

Done: text, buttons, links, cards, columns, rows, scrolling, toggle, slider,
text field, navigation bar, tab bar, sheet, light and dark themes, keyboard
focus, offscreen preview and design checks.

Missing: Android packaging and device testing, soft keyboard and IME on
Android, text cursor movement and selection, accessibility tree, images and
icons, custom themes, reduced motion from the system, publishing to crates.io.

## Working rules

- Units are logical points. Unsafe code is denied; a crate that truly needs it
  for surface creation says why next to the `allow`.
- Tests go in `tests/`. Keep files under 500 lines. Document public items.
- Before committing: `cargo fmt`, `cargo clippy --all-targets`, `cargo test`.
- Each owner edits only their crates. Branches: `a/<topic>`, `b/<topic>`.
