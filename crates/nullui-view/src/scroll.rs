use std::time::Duration;

use nullui_core::Rect;

use crate::target::Id;

/// Scroll position that outlives frames.
#[derive(Default)]
pub(crate) struct Scroll {
    pub offset: f32,
    /// Points per second after a fling.
    pub velocity: f32,
    pub max: f32,
    pub viewport: Rect,
}

impl Scroll {
    pub fn by(&mut self, delta: f32) {
        self.offset = (self.offset + delta).clamp(0.0, self.max);
    }

    /// Continues a fling. Returns whether it is still moving.
    pub fn advance(&mut self, elapsed: Duration) -> bool {
        let dt = elapsed.as_secs_f32().min(0.1);
        self.by(self.velocity * dt);
        self.velocity *= (-4.0 * dt).exp();
        if self.velocity.abs() < 10.0 || self.offset <= 0.0 || self.offset >= self.max {
            self.velocity = 0.0;
        }
        self.velocity != 0.0
    }
}

/// The press in progress.
pub(crate) struct Press {
    pub pointer: u64,
    pub target: Option<Id>,
    pub scroll: Option<Id>,
    pub start_y: f32,
    pub last_y: f32,
    pub last_time: Duration,
    pub scrolling: bool,
}
