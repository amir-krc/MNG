---
name: nullui
description: Read before building an app with the NullUI Rust UI framework.
---

# Building apps with NullUI

NullUI is Rust only. There is no HTML, CSS or JSX. Apps depend on one crate:

```toml
[dependencies]
nullui = { git = "https://github.com/amir-krc/MNG" }
```

## Model

- State is your struct. `View::body` returns the screen for it.
- Controls take the current value and a setter. There are no hooks, entities or
  subscriptions.
- `nullui::run("Title", state)` opens the window.

## Nodes

| Need | Use |
|---|---|
| Text | `title`, `body`, `caption` |
| Actions | `button` (one per screen), `secondary_button`, `link` (list row) |
| Layout | `column`, `row`, `card`, `scroll`, `spacer` |
| Input | `toggle`, `slider`, `text_field` |
| Glass and pictures | `glass`, `thumbnail`, `View::background` |
| Navigation | `tab_bar`, `nav_bar` with `View::can_go_back` and `go_back` |
| Modal | `sheet(open, dismiss, children)` |

Do not invent other functions or styling methods. If something is missing, say
so to your user.

## Patterns

- Screen: `column([title(..), content, spacer(), action])`.
- Tabs: `column([page, tab_bar(..)])`, where `page` holds a `scroll` or
  `spacer` so that it takes the free height.
- Lists: `scroll([card(rows)])`, with `.key(..)` on each row from your data.
- Keep a `sheet` in the tree while closed, so that it can animate out.
- A toggle goes at the end of a row: `row([body("Wi-Fi"), spacer(), toggle(..)])`.
- Confirm destructive actions in a sheet, naming the action on the button.

## Verify

```rust
let mut host = nullui::Host::new(state);
for issue in nullui::check(&mut host) {
    println!("{issue}");
}
nullui::previews(&mut host, "target/previews")?;
```

`check` finds small targets, low contrast, content off screen, collapsed
scrolls, competing buttons, placeholder copy and emoji. It does not judge
layout taste: open the images, in light and dark, phone and desktop. Set your
state to each screen (and each sheet) and check them all.

## Design

- One clear purpose per screen; content before decoration.
- Short real copy. No emoji, no filler slogans.
- Name buttons with verbs ("Delete photo", not "OK").
- Design empty states: say what goes here and how to add it.

## Colors

Override `View::theme` to set an accent:
`Theme { accent: Color::hex(0x8a_2be2), ..Theme::new(dark) }`.
Set `tint` too, and run `check` for contrast.

## Pictures and sound

`nullui::jpeg(bytes)` decodes a baseline (not progressive) JPEG. Decode once and
keep the `Arc<Bitmap>`. When something changes without input, such as audio
position, call `nullui::redraw()`. There is no audio API; see `nullui-demo` for
playback through Android's `MediaPlayer`.

## Android

Use `dev.nullui.NullUiActivity` (or a subclass) as the activity, as `android/`
does, or typing only works for Latin keys.

## Limits

Text cannot be selected, rows do not mirror for right-to-left languages, and
there are no icons.
