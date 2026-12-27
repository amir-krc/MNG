//! Compared with pixels decoded by an independent program.

use nullui_image::{Error, jpeg};

/// Mean difference per channel from the reference pixels.
fn difference(name: &[u8], reference: &[u8]) -> f32 {
    let picture = jpeg(name).expect("decodes");
    assert_eq!((picture.width, picture.height), (37, 29));
    let rgb = picture.pixels.chunks_exact(4).flat_map(|p| &p[..3]);
    let total: u32 = rgb
        .zip(reference)
        .map(|(a, b)| u32::from(a.abs_diff(*b)))
        .sum();
    total as f32 / reference.len() as f32
}

macro_rules! case {
    ($name:ident, $limit:expr) => {
        #[test]
        fn $name() {
            let found = difference(
                include_bytes!(concat!("data/", stringify!($name), ".jpg")),
                include_bytes!(concat!("data/", stringify!($name), ".rgb")),
            );
            assert!(found < $limit, "mean difference {found}");
        }
    };
}

case!(full_color, 1.5);
case!(half_color, 4.0);
case!(gray, 1.5);
case!(restarts, 4.0);

#[test]
fn rejects_what_it_cannot_read() {
    assert_eq!(jpeg(b"not a picture"), Err(Error::Invalid));
    assert_eq!(
        jpeg(include_bytes!("data/progressive.jpg")),
        Err(Error::Unsupported)
    );
    // A cut file must not panic.
    let whole = include_bytes!("data/half_color.jpg");
    for length in 0..whole.len() {
        let _ = jpeg(&whole[..length]);
    }
}
