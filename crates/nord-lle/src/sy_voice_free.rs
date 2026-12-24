//! Opt-in: tell the ARM which SY voices the DSP freed by itself
//! (`LleEngine::set_sy_voice_free`).
//!
//! The ARM asks the SY which of its voices are idle (`DM(0x92196..7)`). The engine answers from a
//! model driven by the ARM's own state messages (`nord_arm::machine::dsp_return`), so a voice that
//! the DSP ends itself (a sample that runs out) stays busy for the ARM forever. With this switch,
//! the live mask of the SY node is read after each tick and every bit that went from 0 to 1 marks
//! that voice idle in the model. Only the edges are used: a voice the ARM has just prepared still
//! reads 1 until the DSP processes the message, and a level copy would free it again.
//!
//! Limits: one tick (41.67 us) of extra latency; a voice that is prepared and freed between two
//! reads shows no edge and stays busy. The release mask is not read (the ARM polls it inside the
//! tick that sends PREPARE, before the DSP runs). Default off; no digest changes while off.

use crate::arm::ArmHost;
use crate::engine::{LleEngine, SY_COMM};
use nord_arm::machine::dsp_return::IDLE_MASK;

/// Node name of the SY chip (`load::SLOTS`).
const SY_NODE: &str = "sy";

/// The last live mask and the number of voices freed so far.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SyVoiceFree {
    node: usize,
    last: Option<u64>,
    freed: u64,
}

/// One read of the live mask: the bits that went from busy to idle since `last`, which it
/// updates. An all zero mask before the first non zero one is the SY not having built it yet, so
/// it is no baseline and the first build frees nothing.
fn freed(last: &mut Option<u64>, now: u64) -> u64 {
    if last.is_none() && now == 0 {
        return 0;
    }
    last.replace(now).map_or(0, |was| now & !was)
}

impl<A: ArmHost> LleEngine<A> {
    /// Turns the switch on. Fails without a `sy` core node or without an SY route.
    pub fn set_sy_voice_free(&mut self) -> Result<(), String> {
        let node = self
            .node_names()
            .iter()
            .position(|n| n == SY_NODE)
            .ok_or_else(|| format!("SY voice free: no chip {SY_NODE:?} (comm {SY_COMM})"))?;
        if self.bus.nodes_mut()[node].core_mut().is_none() {
            return Err(format!("SY voice free: {SY_NODE:?} is not a core node"));
        }
        self.sy_voice_free = Some(SyVoiceFree {
            node,
            ..SyVoiceFree::default()
        });
        Ok(())
    }

    /// Voices the DSP has freed since the switch was turned on (0 while it is off).
    pub fn sy_voices_freed(&self) -> u64 {
        self.sy_voice_free.map_or(0, |s| s.freed)
    }

    /// Reads the live mask and passes the new idle voices to the ARM (after each tick's passes).
    pub(crate) fn forward_sy_voice_free(&mut self) {
        let Some(mut s) = self.sy_voice_free else {
            return;
        };
        let Some(c) = self.bus.nodes_mut()[s.node].core_mut() else {
            return;
        };
        let word = |dm| u64::from(c.dm_peek(dm).unwrap_or(0));
        let now = word(IDLE_MASK) | word(IDLE_MASK + 1) << 32;
        let bits = freed(&mut s.last, now);
        if bits != 0 {
            s.freed += u64::from(bits.count_ones());
            self.arm.free_sy_voices(bits);
        }
        self.sy_voice_free = Some(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core_alias::tests::two_chips;

    #[test]
    fn only_a_bit_that_rises_after_the_first_built_mask_frees_a_voice() {
        let mut last = None;
        assert_eq!(freed(&mut last, 0), 0);
        assert_eq!(freed(&mut last, 0b1111), 0, "the first build");
        assert_eq!(
            freed(&mut last, 0b1111),
            0,
            "a stale idle bit frees nothing"
        );
        assert_eq!(freed(&mut last, 0b1101), 0);
        assert_eq!(freed(&mut last, 0b1111), 0b0010);
        assert_eq!(freed(&mut last, 0), 0);
        assert_eq!(freed(&mut last, 0b1), 0b1, "all busy is a real state");
    }

    #[test]
    fn the_switch_needs_an_sy_node_and_off_reads_nothing() {
        let mut e = two_chips();
        assert!(e.set_sy_voice_free().is_err());
        e.forward_sy_voice_free();
        assert_eq!(e.sy_voices_freed(), 0);
    }
}
