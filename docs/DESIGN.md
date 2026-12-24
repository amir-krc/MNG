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
| `nullui-view` | declarative views, state, identity, hit testing, focus | A |
| `nullui-layout` | parent proposes a size, child answers | A |
| `nullui-motion` | springs and transitions | A |
| `nullui-widgets` | components and theme | A |
| `nullui-render` | wgpu renderer for every `DrawCmd`, liquid glass | B |
| `nullui-text` | `TextMeasure` and glyph rasterization with cosmic-text | B |
| `nullui-platform` | winit event loop driving an `App`, Android then desktop | B |

The workspace takes every directory in `crates/`, so adding a crate needs no
edit to the root manifest except a shared dependency line.

Changing `nullui-core` needs the project owner to agree: write the proposal in
`docs/proposals/` and keep working.

## Target API (sketch for owner A)

```rust
#[derive(Default)]
struct Player { volume: f32, tab: usize }

impl View for Player {
    fn body(&self) -> impl View {
        screen("Now playing", card((
            slider(bind!(self.volume), 0.0..=100.0),
            button("Save", |p: &mut Player| p.volume = 50.0),
        )))
        .tabs(bind!(self.tab), ["Home", "Library"])
    }
}

fn main() { nullui::run(Player::default()) }
```

No entities, subscriptions or manual layout forwarding in application code.

## First milestone

1. B: a window on desktop and Android that draws `Fill`, `Text` and `Glass` from
   a hand-written `App`.
2. A: `column`, `row`, `text`, `button`, spring press, tested headless by
   comparing `Scene` output.
3. Together: the `Player` screen above running on an Android phone.

## Later

Navigation, sheet, list, text field, toggle, `nullui lint` (HIG checks),
`nullui preview` (screenshots), agent skill and templates.

## Working rules

- Units are logical points. Unsafe code is denied; a crate that truly needs it
  for surface creation says why next to the `allow`.
- Tests go in `tests/`. Keep files under 500 lines. Document public items.
- Before committing: `cargo fmt`, `cargo clippy --all-targets`, `cargo test`.
- Each owner edits only their crates. Branches: `a/<topic>`, `b/<topic>`.
