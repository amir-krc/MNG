//! Springs that animate a single number.

use std::time::Duration;

/// A damped spring moving `value` towards `target`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    value: f32,
    velocity: f32,
    target: f32,
    stiffness: f32,
    damping: f32,
}

impl Spring {
    /// Creates a resting spring. `response` is the period in seconds and
    /// `damping_ratio` is 1 for no overshoot, lower for bounce.
    #[must_use]
    pub fn new(value: f32, response: f32, damping_ratio: f32) -> Self {
        let omega = std::f32::consts::TAU / response;
        Self {
            value,
            velocity: 0.0,
            target: value,
            stiffness: omega * omega,
            damping: 2.0 * damping_ratio * omega,
        }
    }

    /// Returns the current value.
    #[must_use]
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Returns whether the spring has stopped at its target.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.value == self.target && self.velocity == 0.0
    }

    /// Changes where the spring is heading, keeping its velocity.
    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Jumps to the target, for reduced motion.
    pub fn finish(&mut self) {
        self.value = self.target;
        self.velocity = 0.0;
    }

    /// Advances by `elapsed`, capped so a stalled frame cannot blow it up.
    pub fn advance(&mut self, elapsed: Duration) {
        const STEP: f32 = 1.0 / 240.0;
        let mut left = elapsed.as_secs_f32().min(0.1);
        while left > 0.0 && !self.is_settled() {
            let dt = left.min(STEP);
            let force = self.stiffness * (self.target - self.value) - self.damping * self.velocity;
            self.velocity += force * dt;
            self.value += self.velocity * dt;
            left -= dt;
            if (self.target - self.value).abs() < 0.001 && self.velocity.abs() < 0.01 {
                self.finish();
            }
        }
    }
}
