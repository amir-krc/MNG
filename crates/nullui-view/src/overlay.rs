use nullui_core::{Color, Rect};

use crate::measure::stack;
use crate::node::{Action, Kind};
use crate::paint::{MARGIN, MAX_WIDTH, Painter};
use crate::target::Control;

impl<S> Painter<'_, S> {
    /// Paints the sheets and returns how to dismiss the open one.
    pub fn overlays(&mut self, screen: Rect, safe: Rect) -> Option<Action<S>> {
        let mut open_sheet = None;
        for (id, node) in std::mem::take(&mut self.overlays) {
            let Kind::Sheet {
                open,
                dismiss,
                children,
            } = node.kind
            else {
                continue;
            };
            let shown = self.animate(id, 0.0, if open { 1.0 } else { 0.0 });
            if !open && shown < 0.01 {
                continue;
            }
            let width = screen.size.width.min(MAX_WIDTH + MARGIN * 2.0);
            let inner = (width - MARGIN * 2.0).max(0.0);
            let content = stack(&children, true, inner, self.text).height;
            let below = screen.size.height - safe.origin.y - safe.size.height;
            let height = (content + MARGIN * 2.0 + 8.0 + below).min(safe.size.height);
            let panel = Rect::new(
                (screen.size.width - width) / 2.0,
                screen.size.height - height * shown,
                width,
                // Cover the gap a bouncing spring would leave.
                height + 40.0,
            );
            self.inert = !open;
            if open {
                // Nothing behind a sheet can be reached.
                self.targets.clear();
                open_sheet = Some(dismiss.clone());
            }
            let dim = Color::hex(0).alpha(0.35 * shown.clamp(0.0, 1.0));
            self.fill(screen, 0.0, dim);
            self.target(id, screen, 0.0, Control::Scrim(dismiss));
            self.target(id ^ 1, panel, 24.0, Control::Block);
            let surface = self.theme.surface;
            self.fill(panel, 24.0, surface);
            let grabber = Rect::new(
                panel.origin.x + (width - 36.0) / 2.0,
                panel.origin.y + 6.0,
                36.0,
                5.0,
            );
            let track = self.theme.track;
            self.fill(grabber, 2.5, track);
            let area = Rect::new(
                panel.origin.x + MARGIN,
                panel.origin.y + MARGIN + 8.0,
                inner,
                content,
            );
            self.column(children, id, area);
            self.inert = false;
        }
        open_sheet
    }
}
