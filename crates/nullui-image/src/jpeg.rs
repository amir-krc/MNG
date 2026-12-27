//! Reading the segments of a baseline JPEG and assembling its pixels.

use std::fmt;

use nullui_core::Bitmap;

use crate::huffman::{Bits, Table};
use crate::idct::{basis, inverse};

/// Largest width or height accepted.
const LIMIT: usize = 8192;

/// Where each coefficient of the zigzag order goes in the block.
const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

/// Why a picture could not be decoded.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The data is not a JPEG, or is damaged.
    Invalid,
    /// A JPEG of a kind that is not read, such as progressive.
    Unsupported,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Invalid => "not a valid JPEG",
            Self::Unsupported => "only baseline JPEG is supported",
        })
    }
}

impl std::error::Error for Error {}

#[derive(Default)]
struct Component {
    id: u8,
    /// Blocks per unit, across and down.
    wide: usize,
    high: usize,
    quant: usize,
    dc: usize,
    ac: usize,
    stride: usize,
    plane: Vec<u8>,
}

#[derive(Default)]
struct Decoder {
    width: usize,
    height: usize,
    components: Vec<Component>,
    quants: Vec<[u16; 64]>,
    dc: [Table; 4],
    ac: [Table; 4],
    restart: usize,
}

/// Decodes a baseline JPEG, gray or color.
///
/// # Errors
/// Returns an error for damaged data and for progressive or CMYK pictures.
pub fn jpeg(data: &[u8]) -> Result<Bitmap, Error> {
    if !data.starts_with(&[0xff, 0xd8]) {
        return Err(Error::Invalid);
    }
    let mut decoder = Decoder {
        quants: vec![[0; 64]; 4],
        ..Decoder::default()
    };
    let mut rest = &data[2..];
    loop {
        let [0xff, marker, tail @ ..] = rest else {
            return Err(Error::Invalid);
        };
        // Extra FF bytes may pad a marker.
        if *marker == 0xff {
            rest = &rest[1..];
            continue;
        }
        let [high, low, ..] = tail else {
            return Err(Error::Invalid);
        };
        let length = usize::from(u16::from_be_bytes([*high, *low]));
        let body = tail.get(2..length).ok_or(Error::Invalid)?;
        rest = &tail[length..];
        match marker {
            0xc0 | 0xc1 => decoder.frame(body)?,
            0xc4 => decoder.tables(body)?,
            0xdb => decoder.quantization(body)?,
            0xdd => match body {
                [high, low] => decoder.restart = usize::from(u16::from_be_bytes([*high, *low])),
                _ => return Err(Error::Invalid),
            },
            0xda => {
                decoder.scan(body, rest)?;
                return Ok(decoder.bitmap());
            }
            0xc2 | 0xc3 | 0xc5..=0xc7 | 0xc9..=0xcf => return Err(Error::Unsupported),
            _ => {}
        }
    }
}

impl Decoder {
    fn frame(&mut self, body: &[u8]) -> Result<(), Error> {
        let [8, h0, h1, w0, w1, count, parts @ ..] = body else {
            return Err(Error::Unsupported);
        };
        self.height = usize::from(u16::from_be_bytes([*h0, *h1]));
        self.width = usize::from(u16::from_be_bytes([*w0, *w1]));
        if !(1..=LIMIT).contains(&self.width) || !(1..=LIMIT).contains(&self.height) {
            return Err(Error::Unsupported);
        }
        if !matches!(count, 1 | 3) || parts.len() != usize::from(*count) * 3 {
            return Err(Error::Unsupported);
        }
        self.components = parts
            .chunks_exact(3)
            .map(|part| {
                let (mut wide, mut high) = (usize::from(part[1] >> 4), usize::from(part[1] & 15));
                if !(1..=2).contains(&wide) || !(1..=2).contains(&high) || part[2] > 3 {
                    return Err(Error::Unsupported);
                }
                // A single component is stored block by block.
                if *count == 1 {
                    (wide, high) = (1, 1);
                }
                Ok(Component {
                    id: part[0],
                    wide,
                    high,
                    quant: usize::from(part[2]),
                    ..Component::default()
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(())
    }

    fn quantization(&mut self, mut body: &[u8]) -> Result<(), Error> {
        while let [head, tail @ ..] = body {
            let (long, index) = (head >> 4 == 1, usize::from(head & 15));
            let size = if long { 128 } else { 64 };
            let values = tail.get(..size).ok_or(Error::Invalid)?;
            let table = self.quants.get_mut(index).ok_or(Error::Invalid)?;
            for (at, value) in table.iter_mut().enumerate() {
                *value = if long {
                    u16::from_be_bytes([values[at * 2], values[at * 2 + 1]])
                } else {
                    u16::from(values[at])
                };
            }
            body = &tail[size..];
        }
        Ok(())
    }

    fn tables(&mut self, mut body: &[u8]) -> Result<(), Error> {
        while let [head, tail @ ..] = body {
            let counts: [u8; 16] = tail
                .get(..16)
                .and_then(|counts| counts.try_into().ok())
                .ok_or(Error::Invalid)?;
            let total: usize = counts.iter().map(|count| usize::from(*count)).sum();
            let symbols = tail.get(16..16 + total).ok_or(Error::Invalid)?;
            let set = if head >> 4 == 0 {
                &mut self.dc
            } else {
                &mut self.ac
            };
            let slot = set.get_mut(usize::from(head & 15)).ok_or(Error::Invalid)?;
            *slot = Table::new(counts, symbols.to_vec());
            body = &tail[16 + total..];
        }
        Ok(())
    }

    /// Decodes the only scan of a baseline picture into the component planes.
    fn scan(&mut self, header: &[u8], data: &[u8]) -> Result<(), Error> {
        let [count, parts @ ..] = header else {
            return Err(Error::Invalid);
        };
        if self.components.is_empty() || usize::from(*count) != self.components.len() {
            return Err(Error::Unsupported);
        }
        for part in parts.chunks_exact(2).take(usize::from(*count)) {
            let component = self
                .components
                .iter_mut()
                .find(|component| component.id == part[0])
                .ok_or(Error::Invalid)?;
            component.dc = usize::from(part[1] >> 4).min(3);
            component.ac = usize::from(part[1] & 15).min(3);
        }
        let wide = self.components.iter().map(|c| c.wide).max().unwrap_or(1);
        let high = self.components.iter().map(|c| c.high).max().unwrap_or(1);
        let across = self.width.div_ceil(8 * wide);
        let down = self.height.div_ceil(8 * high);
        for component in &mut self.components {
            component.stride = across * component.wide * 8;
            component.plane = vec![0; component.stride * down * component.high * 8];
        }
        let basis = basis();
        let mut bits = Bits::new(data);
        let mut predicted = [0i32; 3];
        for unit in 0..across * down {
            if self.restart > 0 && unit > 0 && unit % self.restart == 0 {
                bits.restart();
                predicted = [0; 3];
            }
            for (component, predicted) in self.components.iter_mut().zip(&mut predicted) {
                let quant = &self.quants[component.quant];
                for index in 0..component.wide * component.high {
                    let mut block = [0.0_f32; 64];
                    let size = bits.symbol(&self.dc[component.dc]).ok_or(Error::Invalid)?;
                    *predicted = predicted.wrapping_add(bits.value(size));
                    block[0] = *predicted as f32 * f32::from(quant[0]);
                    let mut at = 1;
                    while at < 64 {
                        let symbol = bits.symbol(&self.ac[component.ac]).ok_or(Error::Invalid)?;
                        let (run, size) = (usize::from(symbol >> 4), symbol & 15);
                        if size == 0 {
                            if run != 15 {
                                break;
                            }
                            at += 16;
                            continue;
                        }
                        at += run;
                        if at >= 64 {
                            return Err(Error::Invalid);
                        }
                        block[ZIGZAG[at]] = bits.value(size) as f32 * f32::from(quant[at]);
                        at += 1;
                    }
                    let x = (unit % across) * component.wide + index % component.wide;
                    let y = (unit / across) * component.high + index / component.wide;
                    let start = y * 8 * component.stride + x * 8;
                    inverse(
                        &basis,
                        &block,
                        &mut component.plane,
                        start,
                        component.stride,
                    );
                }
            }
        }
        Ok(())
    }

    fn bitmap(&self) -> Bitmap {
        let wide = self.components.iter().map(|c| c.wide).max().unwrap_or(1);
        let high = self.components.iter().map(|c| c.high).max().unwrap_or(1);
        let mut pixels = Vec::with_capacity(self.width * self.height * 4);
        for y in 0..self.height {
            for x in 0..self.width {
                let sample = |c: &Component| {
                    f32::from(c.plane[(y * c.high / high) * c.stride + x * c.wide / wide])
                };
                match self.components.as_slice() {
                    [luma, blue, red] => {
                        let l = sample(luma);
                        let (b, r) = (sample(blue) - 128.0, sample(red) - 128.0);
                        let byte = |v: f32| (v + 0.5).clamp(0.0, 255.0) as u8;
                        pixels.extend([
                            byte(l + 1.402 * r),
                            byte(l - 0.344_136 * b - 0.714_136 * r),
                            byte(l + 1.772 * b),
                            255,
                        ]);
                    }
                    gray => {
                        let l = gray.first().map_or(0.0, sample) as u8;
                        pixels.extend([l, l, l, 255]);
                    }
                }
            }
        }
        Bitmap {
            width: self.width as u32,
            height: self.height as u32,
            pixels,
        }
    }
}
