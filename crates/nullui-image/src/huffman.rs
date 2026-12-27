//! Entropy decoding.

/// A canonical Huffman table: codes of each length are consecutive.
#[derive(Clone, Default)]
pub(crate) struct Table {
    counts: [u8; 16],
    symbols: Vec<u8>,
}

impl Table {
    pub(crate) fn new(counts: [u8; 16], symbols: Vec<u8>) -> Self {
        Self { counts, symbols }
    }
}

/// Reads bits of an entropy coded segment, where `FF 00` stands for `FF`.
pub(crate) struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    held: u32,
    count: u32,
}

impl<'a> Bits<'a> {
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            at: 0,
            held: 0,
            count: 0,
        }
    }

    /// Returns the next bit; zeros once a marker or the end is reached.
    fn bit(&mut self) -> u32 {
        if self.count == 0 {
            let byte = match self.data.get(self.at..) {
                Some([0xff, 0, ..]) => {
                    self.at += 2;
                    0xff
                }
                Some([0xff, ..] | []) | None => 0,
                Some([byte, ..]) => {
                    self.at += 1;
                    *byte
                }
            };
            self.held = u32::from(byte);
            self.count = 8;
        }
        self.count -= 1;
        (self.held >> self.count) & 1
    }

    pub(crate) fn symbol(&mut self, table: &Table) -> Option<u8> {
        let (mut code, mut first, mut index) = (0u32, 0u32, 0usize);
        for count in table.counts {
            code |= self.bit();
            let count = u32::from(count);
            if code < first + count {
                return table.symbols.get(index + (code - first) as usize).copied();
            }
            index += count as usize;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }

    /// Reads a signed value of `size` bits.
    pub(crate) fn value(&mut self, size: u8) -> i32 {
        let size = u32::from(size.min(16));
        let raw = (0..size).fold(0u32, |raw, _| (raw << 1) | self.bit());
        if size > 0 && raw < 1 << (size - 1) {
            raw as i32 - (1 << size) + 1
        } else {
            raw as i32
        }
    }

    /// Skips the restart marker that follows the current byte.
    pub(crate) fn restart(&mut self) {
        self.count = 0;
        while let Some(rest) = self.data.get(self.at..)
            && rest.len() >= 2
        {
            self.at += 1;
            if rest[0] == 0xff && (0xd0..=0xd7).contains(&rest[1]) {
                self.at += 1;
                return;
            }
        }
    }
}
