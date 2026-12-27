# `App::wants_keyboard`

Status: accepted by the project owner.

The platform needs to know when to show the soft keyboard. `App` gains
`wants_keyboard() -> bool`, `false` by default, so existing apps are unchanged.
