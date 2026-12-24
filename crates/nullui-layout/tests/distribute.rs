//! Stack distribution.

use nullui_layout::distribute;

#[test]
fn flexible_items_share_the_rest() {
    let placed = distribute(100.0, 10.0, &[Some(20.0), None, None]);
    assert_eq!(placed, [(0.0, 20.0), (30.0, 30.0), (70.0, 30.0)]);
}
