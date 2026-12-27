//! The inverse discrete cosine transform of one 8 by 8 block.

use std::f32::consts::PI;

/// `basis[x][u]` is what frequency `u` adds to sample `x`.
pub(crate) fn basis() -> [[f32; 8]; 8] {
    std::array::from_fn(|x| {
        std::array::from_fn(|u| {
            let scale = if u == 0 { 0.5_f32.sqrt() } else { 1.0 };
            0.5 * scale * ((2 * x + 1) as f32 * u as f32 * PI / 16.0).cos()
        })
    })
}

/// Writes the samples of `block`, given row by row, into `plane` at `start`.
pub(crate) fn inverse(
    basis: &[[f32; 8]; 8],
    block: &[f32; 64],
    plane: &mut [u8],
    start: usize,
    stride: usize,
) {
    let mut half = [0.0_f32; 64];
    for row in 0..8 {
        let input = &block[row * 8..row * 8 + 8];
        for x in 0..8 {
            half[row * 8 + x] = basis[x].iter().zip(input).map(|(b, v)| b * v).sum();
        }
    }
    for y in 0..8 {
        for x in 0..8 {
            let sum: f32 = (0..8).map(|v| basis[y][v] * half[v * 8 + x]).sum();
            plane[start + y * stride + x] = (sum + 128.5).clamp(0.0, 255.0) as u8;
        }
    }
}
