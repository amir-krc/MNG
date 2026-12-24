use std::ops::RangeInclusive;
use std::rc::Rc;

use nullui_core::TextStyle;

use crate::theme::{BODY, TITLE};

/// Application state that can describe its own screen.
pub trait View: Sized + 'static {
    /// Returns the screen for the current state.
    fn body(&self) -> Node<Self>;
}

pub(crate) type Action<S> = Rc<dyn Fn(&mut S)>;
pub(crate) type SetValue<S> = Rc<dyn Fn(&mut S, f32)>;

pub(crate) enum Kind<S> {
    Text(String, TextStyle),
    Button(String, Action<S>),
    Column(Vec<Node<S>>),
    Row(Vec<Node<S>>),
    Spacer,
    Card(Vec<Node<S>>),
    Toggle(bool, Action<S>),
    Slider {
        value: f32,
        range: RangeInclusive<f32>,
        set: SetValue<S>,
    },
    Tabs {
        selected: usize,
        items: Vec<(String, Action<S>)>,
    },
}

/// One piece of a screen. Build it with the functions of this crate.
pub struct Node<S>(pub(crate) Kind<S>);

/// A large title.
pub fn title<S>(text: impl Into<String>) -> Node<S> {
    Node(Kind::Text(text.into(), TITLE))
}

/// Running text.
pub fn body<S>(text: impl Into<String>) -> Node<S> {
    Node(Kind::Text(text.into(), BODY))
}

/// A prominent button that changes the state when tapped.
pub fn button<S>(label: impl Into<String>, action: impl Fn(&mut S) + 'static) -> Node<S> {
    Node(Kind::Button(label.into(), Rc::new(action)))
}

/// Children from top to bottom, each as wide as the column.
pub fn column<S>(children: impl IntoIterator<Item = Node<S>>) -> Node<S> {
    Node(Kind::Column(children.into_iter().collect()))
}

/// Children from leading to trailing, each as wide as its content.
pub fn row<S>(children: impl IntoIterator<Item = Node<S>>) -> Node<S> {
    Node(Kind::Row(children.into_iter().collect()))
}

/// Takes the free space of the surrounding stack.
pub fn spacer<S>() -> Node<S> {
    Node(Kind::Spacer)
}

/// A grouped surface holding its children from top to bottom.
pub fn card<S>(children: impl IntoIterator<Item = Node<S>>) -> Node<S> {
    Node(Kind::Card(children.into_iter().collect()))
}

/// An on/off switch showing `on`; `set` receives the new state.
pub fn toggle<S>(on: bool, set: impl Fn(&mut S, bool) + 'static) -> Node<S> {
    Node(Kind::Toggle(on, Rc::new(move |state| set(state, !on))))
}

/// A slider showing `value` within `range`; `set` receives new values.
pub fn slider<S>(
    value: f32,
    range: RangeInclusive<f32>,
    set: impl Fn(&mut S, f32) + 'static,
) -> Node<S> {
    Node(Kind::Slider {
        value,
        range,
        set: Rc::new(set),
    })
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
    Node(Kind::Tabs { selected, items })
}
