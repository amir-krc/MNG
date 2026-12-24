//! Placement of items along one axis.

/// Returns `(offset, length)` for each item of a stack that is `total` long.
///
/// `Some` items keep their length; `None` items share what is left equally.
#[must_use]
pub fn distribute(total: f32, gap: f32, items: &[Option<f32>]) -> Vec<(f32, f32)> {
    let gaps = gap * items.len().saturating_sub(1) as f32;
    let fixed: f32 = items.iter().flatten().sum();
    let flexible = items.iter().filter(|item| item.is_none()).count();
    let share = (total - fixed - gaps).max(0.0) / flexible.max(1) as f32;
    let mut offset = 0.0;
    items
        .iter()
        .map(|item| {
            let length = item.unwrap_or(share);
            let placed = (offset, length);
            offset += length + gap;
            placed
        })
        .collect()
}
