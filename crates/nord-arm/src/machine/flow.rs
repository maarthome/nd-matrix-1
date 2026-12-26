//! Opt-in census of the DSP link flow control routine (bean `ns4-llab` criterion 1). The routine
//! stays stubbed to 1; this only records which comm object the firmware passed and from where.

use super::sysbus::{COMM_COUNT, FAKE_BASE};
use std::collections::BTreeMap;

/// `(comm, r1, return address)` to number of calls. `r1` is the second argument of the call
/// (EMPIRICAL: the number of calls with `r1 = 1` equals the number of path 1 messages,
/// `docs/research/lle-image-checks.md` s5).
pub type FlowCensus = BTreeMap<(u8, u32, u32), u64>;

/// Comm index reported for an `r0` that is not one of the fake flow states.
pub const UNKNOWN_COMM: u8 = 0xFF;

/// Comm index of the fake flow control state at `state`: `r0` of the routine is the word the
/// sender reads from `[obj + 0x20]` (`Machine::install_dsp_ports`).
pub fn comm_of(state: u32) -> u8 {
    (0..COMM_COUNT)
        .find(|c| state == FAKE_BASE + 0x2000 + 0x40 * c)
        .map_or(UNKNOWN_COMM, |c| c as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::{Hook, Machine};

    #[test]
    fn a_comm_object_maps_back_to_its_index() {
        assert_eq!(comm_of(FAKE_BASE + 0x2100), 4);
        assert_eq!(comm_of(FAKE_BASE + 0x2000), 0);
        assert_eq!(comm_of(0x1234), UNKNOWN_COMM);
    }

    #[test]
    fn the_census_counts_flow_calls_only_when_enabled() {
        let mut m = Machine::new();
        let flow = m.layout.flow_control;
        m.add_hook(flow, Hook::Return(1));
        let call = |m: &mut Machine| {
            m.cpu.r[0] = FAKE_BASE + 0x2100;
            m.cpu.r[1] = 1;
            m.cpu.r[14] = 0xC000_0200;
            assert!(m.run_hook(flow));
            assert_eq!(m.cpu.r[0], 1);
        };
        call(&mut m);
        assert_eq!(m.flow_census, None);
        m.flow_census = Some(FlowCensus::new());
        call(&mut m);
        call(&mut m);
        let want: FlowCensus = [((4, 1, 0xC000_0200), 2)].into();
        assert_eq!(m.flow_census, Some(want));
    }
}
