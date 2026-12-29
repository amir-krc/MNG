# NullUI design

NullUI is a Rust UI framework written from scratch. Priorities: Android first,
desktop second. It must be pleasant for AI coding agents: a small predictable
API, good-looking defaults in an Apple HIG style, and tools that check output.

## Independence rules

- Write everything from this document and public platform documentation.
- Never open, copy or port code, shaders, tests or docs from any UI framework,
  including earlier NullUI repositories.
- One exception, asked for by the owner: the glass shader follows liquid-rust's
  optics, with its MIT notice in `THIRD_PARTY.md`. Keep that notice.
- Allowed dependencies (infrastructure only): `wgpu`, `winit`, `cosmic-text`,
  `bytemuck`, `pollster`, and Android glue required by `winit`. Ask before adding
  any other. Their license notices ship with applications.

## Crates and owners

| Crate | Content | Owner |
|---|---|---|
| `nullui-core` | the contract: geometry, `DrawCmd`, `Event`, `App` | shared, frozen |
| `nullui-image` | our own baseline JPEG decoder | A |
| `nullui-view` | declarative views, state, built-in controls, theme, hit testing, focus | A |
| `nullui-layout` | parent proposes a size, child answers | A |
| `nullui-motion` | springs and transitions | A |
| `nullui-render` | wgpu renderer for every `DrawCmd`, liquid glass | B |
| `nullui-text` | `TextMeasure` and glyph rasterization with cosmic-text | B |
| `nullui-platform` | winit event loop driving an `App`, Android then desktop | B |
| `nullui` | what applications depend on: `run`, `preview`, `check` | A |
| `nullui-demo` | a glass music player; `android/` packages it | A |

The workspace takes every directory in `crates/`, so adding a crate needs no
edit to the root manifest except a shared dependency line.

Changing `nullui-core` needs the project owner to agree: write the proposal in
`docs/proposals/` and keep working.

All text uses Dastkhat (https://github.com/dastyar-io/dastkhat-font), the
project owner's choice. It is bundled in `nullui-text` under the SIL Open Font
License (`crates/nullui-text/fonts/OFL.txt`). Do not replace it.

## API

State is a struct, `body` describes it, setters change it. See
`crates/nullui/examples/starter.rs` for a complete application.

A node is identified between frames by its position and kind, or by `.key()`.
Animation, scroll position and focus follow that identity.

Android apps use the activity in `android/app/src/main/java/dev/nullui/`, or a
subclass of it. It is the one piece that is not Rust, because Android delivers
typed text only to a Java view.

## Status

Done: text, buttons, links, cards, columns, rows, scrolling, toggle, slider,
text field with a cursor, navigation bar, tab bar, sheet, light and dark themes,
custom colors with `View::theme`, keyboard focus, offscreen preview and design
checks, pictures (baseline JPEG), glass panes, wallpapers, `redraw` from other
threads, an Android demo APK (built by CI) and Android text input in any
language through `NullUiActivity`.

Missing: testing Android text input on more keyboards, an audio API (the demo
uses its own Java media player), progressive JPEG and PNG, keeping
a field above the soft keyboard, text selection and clipboard, accessibility
tree, icons, right-to-left layout of rows, reduced motion from the system, publishing to crates.io.

## Working rules

- Units are logical points. Unsafe code is denied; a crate that truly needs it
  for surface creation says why next to the `allow`.
- Tests go in `tests/`. Keep files under 500 lines. Document public items.
- Before committing: `cargo fmt`, `cargo clippy --all-targets`, `cargo test`.
- Each owner edits only their crates. Branches: `a/<topic>`, `b/<topic>`.
