//! Spring behaviour.

use std::time::Duration;

use nullui_motion::Spring;

#[test]
fn settles_exactly_on_the_target() {
    let mut spring = Spring::new(1.0, 0.3, 0.7);
    spring.set_target(0.0);
    for _ in 0..200 {
        spring.advance(Duration::from_millis(16));
    }
    assert!(spring.is_settled());
    assert_eq!(spring.value(), 0.0);
}
