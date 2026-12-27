//! Drawing a text field and placing its cursor.

use nullui_core::{DrawCmd, Rect};

use crate::edit::{boundary, is_rtl};
use crate::paint::Painter;
use crate::target::Id;
use crate::theme::BODY;

impl<S> Painter<'_, S> {
    pub(crate) fn field(&mut self, id: Id, placeholder: String, value: String, rect: Rect) {
        let track = self.theme.track;
        self.fill(rect, 10.0, track);
        let inner = Rect::new(
            rect.origin.x + 12.0,
            rect.origin.y + 11.0,
            (rect.size.width - 24.0).max(0.0),
            22.0,
        );
        let rtl = is_rtl(if value.is_empty() {
            &placeholder
        } else {
            &value
        });
        let focused = self.focus == Some(id);
        let width = self.advance(&value);
        // Where the text starts, seen from its leading edge.
        let start = if rtl {
            inner.origin.x + inner.size.width
        } else {
            inner.origin.x
        };
        let direction = if rtl { -1.0 } else { 1.0 };
        let mut cursor = boundary(&value, if focused { *self.cursor } else { value.len() });
        let mut before = self.advance(&value[..cursor]);
        // Keep the cursor in sight in a long value.
        let shift = (before - inner.size.width + 2.0).max(0.0);
        if focused && let Some(x) = self.tap {
            let wanted = (x - start) * direction + shift;
            let ends = value.char_indices().map(|(index, _)| index);
            (cursor, before) = ends
                .chain([value.len()])
                .map(|index| (index, self.advance(&value[..index])))
                .min_by(|a, b| (a.1 - wanted).abs().total_cmp(&(b.1 - wanted).abs()))
                .unwrap_or((0, 0.0));
        }
        self.scene.commands.push(DrawCmd::PushClip {
            rect: inner,
            radius: 0.0,
        });
        if value.is_empty() {
            let color = self.theme.secondary;
            self.label(inner, placeholder, BODY, color);
        } else {
            let wide = width.max(inner.size.width);
            let x = if rtl {
                inner.origin.x + inner.size.width - wide + shift
            } else {
                inner.origin.x - shift
            };
            let color = self.theme.label;
            self.label(Rect::new(x, inner.origin.y, wide, 22.0), value, BODY, color);
        }
        if focused {
            *self.cursor = cursor;
            // Exact for text of one direction, approximate for mixed text.
            let x = start + direction * (before - shift) - if rtl { 2.0 } else { 0.0 };
            let x = x.clamp(inner.origin.x, inner.origin.x + inner.size.width - 2.0);
            let tint = self.theme.tint;
            self.fill(Rect::new(x, inner.origin.y + 1.0, 2.0, 20.0), 1.0, tint);
        }
        self.scene.commands.push(DrawCmd::PopClip);
    }

    fn advance(&mut self, text: &str) -> f32 {
        self.text.measure(text, BODY, f32::INFINITY).width
    }
}
