//! Big-endian bit-level reader and writer for Clavia Binary bitstreams.

use super::container::CbinError;
use std::cell::RefCell;

/// `(bit, width)` of each field of a block.
pub(super) type Fields = Vec<(usize, usize)>;

/// One write: the byte address of the writer's buffer, the bit position in it and the width. The
/// address stays in bytes, as eight times a 32-bit address overflows `usize`.
type Write = (usize, usize, usize);

thread_local! {
    /// Every write while [`record_fields`] runs.
    static FIELDS: RefCell<Option<Vec<Write>>> = const { RefCell::new(None) };
}

/// Runs an encoder and returns its bytes with the `(bit, width)` of each field it wrote into them.
pub(super) fn record_fields(
    pack: impl FnOnce() -> Result<Vec<u8>, CbinError>,
) -> Result<(Vec<u8>, Fields), CbinError> {
    FIELDS.with_borrow_mut(|f| *f = Some(Vec::new()));
    let bytes = pack();
    let written = FIELDS.with_borrow_mut(Option::take).unwrap_or_default();
    let bytes = bytes?;
    let (start, len) = (bytes.as_ptr() as usize, bytes.len());
    let fields = written
        .into_iter()
        .filter_map(|write| field_in(start, len, write))
        .collect();
    Ok((bytes, fields))
}

/// The `(bit, width)` of a write inside the `len` bytes at `start`, or `None` if it went elsewhere.
fn field_in(start: usize, len: usize, (addr, bit, width): Write) -> Option<(usize, usize)> {
    let byte = addr.checked_sub(start).filter(|&byte| byte < len)?;
    let at = byte * 8 + bit;
    (at + width <= len * 8).then_some((at, width))
}

/// Writes the edit `base -> new` onto `out` (the template payload). A field that changed is taken
/// whole from `new`: the template may hold a raw value the decoder collapses, and a mix of its bits
/// with the new ones would decode as neither. Bits outside changed fields stay. Returns whether
/// anything changed.
pub(super) fn merge_fields(
    out: &mut [u8],
    base: &[u8],
    new: &[u8],
    fields: &[(usize, usize)],
) -> bool {
    let mut mask: Vec<u8> = base.iter().zip(new).map(|(b, n)| b ^ n).collect();
    let changed = mask.iter().any(|&m| m != 0);
    for &(at, width) in fields {
        let bits = at..at + width;
        if bits
            .clone()
            .any(|i| (base[i / 8] ^ new[i / 8]) & (0x80 >> (i % 8)) != 0)
        {
            for i in bits {
                mask[i / 8] |= 0x80 >> (i % 8);
            }
        }
    }
    for ((o, n), m) in out.iter_mut().zip(new).zip(&mask) {
        *o = (*o & !m) | (n & m);
    }
    changed
}

/// A sequential bit-level reader over a big-endian packed byte slice.
pub struct BitReader<'a> {
    data: &'a [u8],
    bit_pos: usize,
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, bit_pos: 0 }
    }

    pub fn bit_pos(&self) -> usize {
        self.bit_pos
    }

    /// Sets the bit reader cursor position, validating against total payload bit count.
    pub fn set_bit_pos(&mut self, pos: usize) -> Result<(), CbinError> {
        let total_bits = self.data.len().checked_mul(8).ok_or_else(|| {
            CbinError::BitstreamError("bitstream data length overflow".to_string())
        })?;
        if pos > total_bits {
            return Err(CbinError::BitstreamError(format!(
                "cursor seek {pos} out of bounds (total bits {total_bits})"
            )));
        }
        self.bit_pos = pos;
        Ok(())
    }

    pub fn read_bits(&mut self, count: usize) -> Result<u32, CbinError> {
        if count > 32 {
            return Err(CbinError::BitstreamError(format!(
                "cannot read {count} bits into u32 (maximum 32)"
            )));
        }
        let total_bits = self.data.len().checked_mul(8).ok_or_else(|| {
            CbinError::BitstreamError("bitstream data length overflow".to_string())
        })?;
        let end_pos = self.bit_pos.checked_add(count).ok_or_else(|| {
            CbinError::BitstreamError("bitstream read cursor position overflow".to_string())
        })?;
        if end_pos > total_bits {
            return Err(CbinError::BitstreamError(format!(
                "bitstream overrun: pos {} + count {} > total bits {}",
                self.bit_pos, count, total_bits
            )));
        }
        let mut val = 0u32;
        for _ in 0..count {
            let byte_idx = self.bit_pos / 8;
            let bit_idx = 7 - (self.bit_pos % 8);
            let bit = (self.data[byte_idx] >> bit_idx) & 1;
            val = (val << 1) | u32::from(bit);
            self.bit_pos += 1;
        }
        Ok(val)
    }

    pub fn read_bool(&mut self) -> Result<bool, CbinError> {
        self.read_bits(1).map(|v| v != 0)
    }
}

/// A sequential bit-level writer into a pre-allocated big-endian packed byte buffer.
pub struct BitWriter<'a> {
    data: &'a mut [u8],
    bit_pos: usize,
}

impl<'a> BitWriter<'a> {
    pub fn new(data: &'a mut [u8]) -> Self {
        Self { data, bit_pos: 0 }
    }

    pub fn bit_pos(&self) -> usize {
        self.bit_pos
    }

    /// Sets the bit writer cursor position, validating against total buffer bit count.
    pub fn set_bit_pos(&mut self, pos: usize) -> Result<(), CbinError> {
        let total_bits = self.data.len().checked_mul(8).ok_or_else(|| {
            CbinError::BitstreamError("bitstream data length overflow".to_string())
        })?;
        if pos > total_bits {
            return Err(CbinError::BitstreamError(format!(
                "writer seek {pos} out of bounds (total bits {total_bits})"
            )));
        }
        self.bit_pos = pos;
        Ok(())
    }

    pub fn write_bits(&mut self, value: u32, count: usize) -> Result<(), CbinError> {
        if count > 32 {
            return Err(CbinError::BitstreamError(format!(
                "cannot write {count} bits from u32"
            )));
        }
        let total_bits = self.data.len().checked_mul(8).ok_or_else(|| {
            CbinError::BitstreamError("bitstream data length overflow".to_string())
        })?;
        let end_pos = self.bit_pos.checked_add(count).ok_or_else(|| {
            CbinError::BitstreamError("bitstream write cursor position overflow".to_string())
        })?;
        if end_pos > total_bits {
            return Err(CbinError::BitstreamError(format!(
                "bitstream write overrun: pos {} + count {} > total bits {}",
                self.bit_pos, count, total_bits
            )));
        }
        FIELDS.with_borrow_mut(|f| {
            if let Some(f) = f {
                f.push((self.data.as_ptr() as usize, self.bit_pos, count));
            }
        });
        for i in 0..count {
            let shift = count - 1 - i;
            let bit = ((value >> shift) & 1) as u8;
            let byte_idx = self.bit_pos / 8;
            let bit_idx = 7 - (self.bit_pos % 8);
            if bit != 0 {
                self.data[byte_idx] |= 1 << bit_idx;
            } else {
                self.data[byte_idx] &= !(1 << bit_idx);
            }
            self.bit_pos += 1;
        }
        Ok(())
    }

    pub fn write_bool(&mut self, val: bool) -> Result<(), CbinError> {
        self.write_bits(if val { 1 } else { 0 }, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bit_reader_and_writer_roundtrip() {
        let mut buf = [0u8; 8];
        let mut w = BitWriter::new(&mut buf);
        w.write_bits(0b101, 3).unwrap();
        w.write_bool(true).unwrap();
        w.write_bits(0xAB, 8).unwrap();
        w.write_bits(0x1234, 16).unwrap();

        let mut r = BitReader::new(&buf);
        assert_eq!(r.read_bits(3).unwrap(), 0b101);
        assert!(r.read_bool().unwrap());
        assert_eq!(r.read_bits(8).unwrap(), 0xAB);
        assert_eq!(r.read_bits(16).unwrap(), 0x1234);
    }

    #[test]
    fn test_bit_reader_and_writer_bounds() {
        let mut buf = [0u8; 2];
        let mut w = BitWriter::new(&mut buf);
        assert!(w.write_bits(0xFFFF, 16).is_ok());
        assert!(w.write_bool(false).is_err()); // overrun

        let mut r = BitReader::new(&buf);
        assert!(r.read_bits(16).is_ok());
        assert!(r.read_bits(1).is_err()); // overrun
        assert!(r.read_bits(33).is_err()); // count > 32
    }

    #[test]
    fn test_bit_cursor_seek_bounds_and_overflow() {
        let mut buf = [0u8; 4];
        let mut r = BitReader::new(&buf);
        assert!(r.set_bit_pos(32).is_ok());
        assert!(r.set_bit_pos(33).is_err());
        assert!(r.set_bit_pos(usize::MAX).is_err());

        let mut w = BitWriter::new(&mut buf);
        assert!(w.set_bit_pos(32).is_ok());
        assert!(w.set_bit_pos(33).is_err());
        assert!(w.set_bit_pos(usize::MAX).is_err());
    }

    #[test]
    fn a_changed_field_is_merged_whole_and_the_rest_of_the_template_stays() {
        let pack = |v: u32| {
            record_fields(move || {
                let mut out = vec![0u8; 2];
                let mut w = BitWriter::new(&mut out);
                w.write_bits(v, 2)?;
                w.write_bits(0, 6)?;
                Ok(out)
            })
        };
        let (base, fields) = pack(2).unwrap();
        let (new, _) = pack(0).unwrap();
        assert_eq!(fields, [(0, 2), (2, 6)]);
        let mut out = vec![0b1100_0101, 0xAA];
        assert!(merge_fields(&mut out, &base, &new, &fields));
        assert_eq!(out, [0b0000_0101, 0xAA]);
        assert!(!merge_fields(&mut out, &new, &new, &fields));
    }

    #[test]
    fn a_field_is_located_without_scaling_the_buffer_address() {
        let top = usize::MAX - 8;
        assert_eq!(field_in(top, 4, (top + 1, 2, 3)), Some((10, 3)));
        assert_eq!(field_in(top, 4, (top - 1, 0, 1)), None);
        assert_eq!(field_in(top, 4, (top + 4, 0, 1)), None);
        assert_eq!(field_in(top, 4, (top + 3, 6, 3)), None);
    }
}
