//! Digest of a removed ARM capture (D128): the laws are pinned by the hash of the words they
//! reproduce, so the repository holds no captured words.

use crate::firmware_setting::fnv1a64;

/// FNV-1a 64 of the words as little-endian bytes.
pub(super) fn digest(words: impl IntoIterator<Item = u32>) -> u64 {
    let bytes: Vec<u8> = words.into_iter().flat_map(u32::to_le_bytes).collect();
    fnv1a64(&bytes)
}

#[test]
fn the_digest_is_order_sensitive_and_little_endian() {
    assert_eq!(digest([0x0403_0201]), fnv1a64(&[1, 2, 3, 4]));
    assert_ne!(digest([1, 2]), digest([2, 1]));
}
