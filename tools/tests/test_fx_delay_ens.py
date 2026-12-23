"""`tools/fx_delay_ens.py`: the amount law, the record lookup and the table comparison."""

import struct

import fx_delay_ens as fe
import pytest


def test_the_amount_falls_with_feedback_to_the_low_value():
    assert [fe.amount(2, fb) for fb in (0, 1, 64, 127)] == [32, 31, 20, 10]
    assert [fe.amount(3, fb) for fb in (0, 1, 64, 127)] == [60, 59, 44, 30]


def test_the_state_is_read_from_the_ensemble_record():
    words = {0xB63F6: fe.ROUTINE, 0xB63F8: 0xC226E}
    assert fe.state_of(words) == 0xC226E
    assert fe.state_of({0xB63F6: fe.MOD2_ROUTINE, 0xB63F8: 5}) == 5
    with pytest.raises(RuntimeError):
        fe.state_of({0xB63F6: 0x123798, 0xB63F8: 5})


def test_the_tables_are_compared_at_their_two_addresses():
    size = 4 * (fe.TABLE + 1025)
    core1, core2 = bytearray(size), bytearray(size)
    struct.pack_into("<I", core1, 4 * (fe.TABLE + 9), 7)
    struct.pack_into("<I", core2, 4 * (fe.MOD2_TABLE + 9), 7)
    assert fe.same_table(bytes(core1), bytes(core2))
    struct.pack_into("<I", core2, 4 * (fe.MOD2_TABLE + 1024), 1)
    assert not fe.same_table(bytes(core1), bytes(core2))


def test_the_code_is_compared_parcel_by_parcel():
    size = 2 * (fe.ROUTINE + fe.LENGTH)
    core1, core2 = bytearray(size), bytearray(size)
    assert fe.code_differences(bytes(core1), bytes(core2)) == []
    core1[2 * fe.TABLE_PARCEL] = 1
    core2[2 * (fe.MOD2_ROUTINE + fe.LENGTH - 1) + 1] = 1
    assert fe.code_differences(bytes(core1), bytes(core2)) == [
        fe.TABLE_PARCEL,
        fe.ROUTINE + fe.LENGTH - 1,
    ]


def test_wiring_needs_an_audible_stage_behind_the_delay() -> None:
    assert fe.wiring_ok(peak=0.09, muted=0.0, changed=0.05)
    # A bypassed ensemble record still passes the dry note and still mutes with it.
    assert not fe.wiring_ok(peak=0.09, muted=0.0, changed=0.0)
    assert not fe.wiring_ok(peak=0.0, muted=0.0, changed=0.0)
    assert not fe.wiring_ok(peak=0.09, muted=0.09, changed=0.05)
