use std::rc::Rc;

use nullui_core::TextStyle;

use crate::theme::{BODY, TITLE};

/// Application state that can describe its own screen.
pub trait View: Sized + 'static {
    /// Returns the screen for the current state.
    fn body(&self) -> Node<Self>;
}

pub(crate) type Action<S> = Rc<dyn Fn(&mut S)>;

pub(crate) enum Kind<S> {
    Text(String, TextStyle),
    Button(String, Action<S>),
    Column(Vec<Node<S>>),
    Row(Vec<Node<S>>),
    Spacer,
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
