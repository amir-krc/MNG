//! Decoding pictures. Only baseline JPEG, the kind cameras and editors write
//! by default, written from the public ITU T.81 specification.

mod huffman;
mod idct;
mod jpeg;

pub use jpeg::{Error, jpeg};
