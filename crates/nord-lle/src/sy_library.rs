//! The SY chip's external-port chain reading the sample flash the ARM reads: the user's library
//! served by [`crate::library_flash`], so the strokes come from the blocks the firmware's own
//! sample manager named, with no file bound by the harness (bean `ns4-lle4`,
//! `docs/research/sy-library-flash.md`).

use crate::engine::ChipNode;
use crate::library_flash::{self, LibraryFlash};
use nord_arm::machine::flash_backing::FlashBacking;
use nord_sharc::core::periph::epchain::ExtBacking;
use std::path::Path;
use std::sync::Arc;

/// External word address of flash word 0 in the chain's read window. VERIFIED: the chain reads
/// bank 3 (`sy_chain_stream.rs`, `the_chain_reads_the_stream_in_order_and_fills_the_staging_buffer`
/// pins the address of a read).
const READ_WINDOW: u32 = 0x0C00_0000;

/// The SY flash as the chain addresses it: one 32 bit word is two flash halfwords, high first.
#[derive(Debug)]
pub struct ChainView<B>(pub B);

impl<B: FlashBacking + std::fmt::Debug> ExtBacking for ChainView<B> {
    fn word(&self, addr: u32) -> Option<u32> {
        let at = addr.checked_sub(READ_WINDOW)?.checked_mul(2)?;
        let (high, low) = (self.0.word(at), self.0.word(at + 1));
        // nothing there at all leaves the destination; a half written word reads erased bits
        (high.is_some() || low.is_some())
            .then(|| (high.unwrap_or(0xFFFF) << 16) | (low.unwrap_or(0xFFFF) & 0xFFFF))
    }
}

/// Puts `flash` behind the chain of every chip named `sy`; `false` when there is none.
pub fn attach(chips: &mut [ChipNode], flash: LibraryFlash) -> bool {
    let view: Arc<dyn ExtBacking> = Arc::new(ChainView(flash));
    let mut attached = false;
    for chip in chips.iter_mut().filter(|c| c.name == "sy") {
        let Some(core) = chip.node.core_mut() else {
            continue;
        };
        core.enable_epchain();
        if let Some(chain) = core.epchain() {
            chain.backing = Some(view.clone());
            attached = true;
        }
    }
    attached
}

/// [`attach`] with the library of the `.ns4b` at `path`, laid out as the ARM's flash has it.
pub fn attach_archive(chips: &mut [ChipNode], path: &Path) -> Result<bool, String> {
    Ok(attach(chips, library_flash::from_archive(path)?.sy))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flash words `0x8040..0x8043`.
    #[derive(Debug)]
    struct Three;

    impl FlashBacking for Three {
        fn word(&self, fa: u32) -> Option<u32> {
            [(0x8040, 0x1122), (0x8041, 0x3344), (0x8042, 0x5566)]
                .into_iter()
                .find_map(|(a, w)| (a == fa).then_some(w))
        }
    }

    #[test]
    fn a_missing_archive_is_an_error_and_no_sy_chip_takes_nothing() {
        let mut none: Vec<ChipNode> = Vec::new();
        assert!(attach_archive(&mut none, Path::new("/nonexistent.ns4b")).is_err());
    }

    #[test]
    fn a_chain_word_is_two_flash_halfwords_of_the_same_place() {
        let v = ChainView(Three);
        // block 1 data word 0: halfword 0x8000 + 0x40, chain word 0x4000 + 0x20
        assert_eq!(v.word(READ_WINDOW + 0x4020), Some(0x1122_3344));
        assert_eq!(v.word(READ_WINDOW + 0x4021), Some(0x5566_FFFF));
        assert_eq!(v.word(READ_WINDOW + 0x4022), None);
        assert_eq!(v.word(0x0800_0000), None);
    }
}
