use nullui_core::{Size, TextMeasure};

use crate::node::{Kind, Node, TextRole};
use crate::theme::{BODY, CAPTION, HEADLINE, TITLE};

pub(crate) const GAP: f32 = 12.0;
pub(crate) const BUTTON_HEIGHT: f32 = 50.0;
pub(crate) const CARD_PADDING: f32 = 16.0;
pub(crate) const CONTROL_HEIGHT: f32 = 44.0;
pub(crate) const ROW_HEIGHT: f32 = 52.0;
pub(crate) const TAB_HEIGHT: f32 = 62.0;
pub(crate) const THUMBNAIL: Size = Size {
    width: 70.0,
    height: 108.0,
};
pub(crate) const TOGGLE: Size = Size {
    width: 51.0,
    height: 31.0,
};

pub(crate) fn text_style(role: TextRole) -> nullui_core::TextStyle {
    match role {
        TextRole::Title => TITLE,
        TextRole::Body => BODY,
        TextRole::Caption => CAPTION,
    }
}

/// Returns the natural size of `node`, or `None` if it takes the free space.
/// Sheets have no size and must be removed from stacks beforehand.
pub(crate) fn measure<S>(node: &Node<S>, width: f32, text: &mut dyn TextMeasure) -> Option<Size> {
    let size = |width, height| Some(Size { width, height });
    match &node.kind {
        Kind::Text(content, role) => Some(text.measure(content, text_style(*role), width)),
        Kind::Button { label, .. } => {
            let label = text.measure(label, HEADLINE, width);
            size((label.width + 40.0).min(width), BUTTON_HEIGHT)
        }
        Kind::Column(children) => Some(stack(children, true, width, text)),
        Kind::Row(children) => Some(stack(children, false, width, text)),
        Kind::Card(children) | Kind::Glass(children) => {
            let padding = CARD_PADDING * 2.0;
            let inner = stack(children, true, (width - padding).max(0.0), text);
            size(width, inner.height + padding)
        }
        Kind::Link { .. } => size(width, ROW_HEIGHT),
        Kind::Thumbnail { .. } => size(THUMBNAIL.width, THUMBNAIL.height),
        Kind::Toggle(..) => size(TOGGLE.width, CONTROL_HEIGHT),
        Kind::Slider { .. } | Kind::TextField { .. } | Kind::NavBar(..) => {
            size(width, CONTROL_HEIGHT)
        }
        Kind::Tabs { .. } => size(width, TAB_HEIGHT),
        Kind::Sheet { .. } => size(0.0, 0.0),
        Kind::Spacer | Kind::Scroll(_) => None,
    }
}

/// Returns whether `node` takes the free height of a column: a spacer, a
/// scroll, or a column holding one.
pub(crate) fn stretches<S>(node: &Node<S>) -> bool {
    match &node.kind {
        Kind::Spacer | Kind::Scroll(_) => true,
        Kind::Column(children) => children.iter().any(stretches),
        _ => false,
    }
}

/// Returns the size of children laid out in a column or a row.
pub(crate) fn stack<S>(
    children: &[Node<S>],
    vertical: bool,
    width: f32,
    text: &mut dyn TextMeasure,
) -> Size {
    let mut total = Size::default();
    let mut count = 0_usize;
    for child in children {
        if matches!(child.kind, Kind::Sheet { .. }) {
            continue;
        }
        count += 1;
        let Some(size) = measure(child, width, text) else {
            continue;
        };
        if vertical {
            total.width = total.width.max(size.width);
            total.height += size.height;
        } else {
            total.width += size.width;
            total.height = total.height.max(size.height);
        }
    }
    let gaps = GAP * count.saturating_sub(1) as f32;
    if vertical {
        total.height += gaps;
    } else {
        total.width += gaps;
    }
    total
}
