use std::ops::RangeInclusive;
use std::rc::Rc;

use std::sync::Arc;

use nullui_core::Bitmap;

use crate::Theme;

/// Application state that can describe its own screen.
pub trait View: Sized + 'static {
    /// Returns the screen for the current state.
    fn body(&self) -> Node<Self>;

    /// Returns whether there is a screen to go back to.
    fn can_go_back(&self) -> bool {
        false
    }

    /// Leaves the current screen, for the system back gesture and Escape.
    fn go_back(&mut self) {}

    /// Returns a picture to show behind the screen.
    fn background(&self) -> Option<Arc<Bitmap>> {
        None
    }

    /// Returns the colors, for an app with its own accent.
    fn theme(&self, dark: bool) -> Theme {
        Theme::new(dark)
    }
}

pub(crate) type Action<S> = Rc<dyn Fn(&mut S)>;
pub(crate) type SetValue<S> = Rc<dyn Fn(&mut S, f32)>;
pub(crate) type SetText<S> = Rc<dyn Fn(&mut S, String)>;

#[derive(Clone, Copy)]
pub(crate) enum TextRole {
    Title,
    Body,
    Caption,
}

pub(crate) enum Kind<S> {
    Text(String, TextRole),
    Button {
        label: String,
        prominent: bool,
        action: Action<S>,
    },
    Link {
        label: String,
        detail: String,
        action: Action<S>,
    },
    Column(Vec<Node<S>>),
    Row(Vec<Node<S>>),
    Card(Vec<Node<S>>),
    Glass(Vec<Node<S>>),
    Thumbnail {
        image: Arc<Bitmap>,
        selected: bool,
        action: Action<S>,
    },
    Scroll(Vec<Node<S>>),
    Spacer,
    Toggle(bool, Action<S>),
    Slider {
        value: f32,
        range: RangeInclusive<f32>,
        set: SetValue<S>,
    },
    TextField {
        placeholder: String,
        value: String,
        set: SetText<S>,
    },
    NavBar(String, Action<S>),
    Tabs {
        selected: usize,
        items: Vec<(String, Action<S>)>,
    },
    Sheet {
        open: bool,
        dismiss: Action<S>,
        children: Vec<Node<S>>,
    },
}

/// One piece of a screen. Build it with the functions of this crate.
pub struct Node<S> {
    pub(crate) key: Option<String>,
    pub(crate) kind: Kind<S>,
}

impl<S> Node<S> {
    fn new(kind: Kind<S>) -> Self {
        Self { key: None, kind }
    }

    /// Names this node among its siblings, so that its animation, scroll
    /// position and focus follow it when siblings appear or move.
    #[must_use]
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }
}

/// A large title.
pub fn title<S>(text: impl Into<String>) -> Node<S> {
    Node::new(Kind::Text(text.into(), TextRole::Title))
}

/// Running text.
pub fn body<S>(text: impl Into<String>) -> Node<S> {
    Node::new(Kind::Text(text.into(), TextRole::Body))
}

/// Smaller, quieter supporting text.
pub fn caption<S>(text: impl Into<String>) -> Node<S> {
    Node::new(Kind::Text(text.into(), TextRole::Caption))
}

/// The one prominent action of a screen.
pub fn button<S>(label: impl Into<String>, action: impl Fn(&mut S) + 'static) -> Node<S> {
    Node::new(Kind::Button {
        label: label.into(),
        prominent: true,
        action: Rc::new(action),
    })
}

/// A quieter button for every other action.
pub fn secondary_button<S>(label: impl Into<String>, action: impl Fn(&mut S) + 'static) -> Node<S> {
    Node::new(Kind::Button {
        label: label.into(),
        prominent: false,
        action: Rc::new(action),
    })
}

/// A list row that opens something, with a quiet `detail` at its end.
pub fn link<S>(
    label: impl Into<String>,
    detail: impl Into<String>,
    action: impl Fn(&mut S) + 'static,
) -> Node<S> {
    Node::new(Kind::Link {
        label: label.into(),
        detail: detail.into(),
        action: Rc::new(action),
    })
}

/// Children from top to bottom, each as wide as the column.
pub fn column<S>(children: impl IntoIterator<Item = Node<S>>) -> Node<S> {
    Node::new(Kind::Column(children.into_iter().collect()))
}

/// Children from leading to trailing, each as wide as its content.
pub fn row<S>(children: impl IntoIterator<Item = Node<S>>) -> Node<S> {
    Node::new(Kind::Row(children.into_iter().collect()))
}

/// A grouped surface holding its children from top to bottom.
pub fn card<S>(children: impl IntoIterator<Item = Node<S>>) -> Node<S> {
    Node::new(Kind::Card(children.into_iter().collect()))
}

/// A pane of liquid glass holding its children from top to bottom.
pub fn glass<S>(children: impl IntoIterator<Item = Node<S>>) -> Node<S> {
    Node::new(Kind::Glass(children.into_iter().collect()))
}

/// A small picture to choose from, ringed when `selected`.
pub fn thumbnail<S>(
    image: Arc<Bitmap>,
    selected: bool,
    action: impl Fn(&mut S) + 'static,
) -> Node<S> {
    Node::new(Kind::Thumbnail {
        image,
        selected,
        action: Rc::new(action),
    })
}

/// A vertically scrolling column that takes the free space around it.
pub fn scroll<S>(children: impl IntoIterator<Item = Node<S>>) -> Node<S> {
    Node::new(Kind::Scroll(children.into_iter().collect()))
}

/// Takes the free space of the surrounding stack.
pub fn spacer<S>() -> Node<S> {
    Node::new(Kind::Spacer)
}

/// An on/off switch showing `on`; `set` receives the new state.
pub fn toggle<S>(on: bool, set: impl Fn(&mut S, bool) + 'static) -> Node<S> {
    Node::new(Kind::Toggle(on, Rc::new(move |state| set(state, !on))))
}

/// A slider showing `value` within `range`; `set` receives new values.
pub fn slider<S>(
    value: f32,
    range: RangeInclusive<f32>,
    set: impl Fn(&mut S, f32) + 'static,
) -> Node<S> {
    Node::new(Kind::Slider {
        value,
        range,
        set: Rc::new(set),
    })
}

/// A single line of editable text showing `value`.
pub fn text_field<S>(
    placeholder: impl Into<String>,
    value: impl Into<String>,
    set: impl Fn(&mut S, String) + 'static,
) -> Node<S> {
    Node::new(Kind::TextField {
        placeholder: placeholder.into(),
        value: value.into(),
        set: Rc::new(set),
    })
}

/// A title with a back button. Pair it with [`View::can_go_back`].
pub fn nav_bar<S>(title: impl Into<String>, back: impl Fn(&mut S) + 'static) -> Node<S> {
    Node::new(Kind::NavBar(title.into(), Rc::new(back)))
}

/// A floating glass bar of destinations; `set` receives the tapped index.
pub fn tab_bar<S>(
    selected: usize,
    labels: impl IntoIterator<Item = impl Into<String>>,
    set: impl Fn(&mut S, usize) + 'static,
) -> Node<S> {
    let set = Rc::new(set);
    let items = labels
        .into_iter()
        .enumerate()
        .map(|(index, label)| {
            let set = Rc::clone(&set);
            let action: Action<S> = Rc::new(move |state| set(state, index));
            (label.into(), action)
        })
        .collect();
    Node::new(Kind::Tabs { selected, items })
}

/// A modal panel that rises from the bottom while `open`. Keep it in the tree
/// when closed so that it can animate. `dismiss` should set `open` to false.
pub fn sheet<S>(
    open: bool,
    dismiss: impl Fn(&mut S) + 'static,
    children: impl IntoIterator<Item = Node<S>>,
) -> Node<S> {
    Node::new(Kind::Sheet {
        open,
        dismiss: Rc::new(dismiss),
        children: children.into_iter().collect(),
    })
}
