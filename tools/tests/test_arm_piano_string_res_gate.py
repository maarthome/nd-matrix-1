"""Unit tests for tools/arm_piano_string_res_gate.py (no firmware, no unicorn)."""

from __future__ import annotations

import arm_piano_string_res_gate as sg


def test_the_job_runs_only_with_string_res_on_and_a_non_zero_byte() -> None:
    assert sg.expected_call(1, None, True)
    assert not sg.expected_call(0, None, True)
    assert sg.expected_call(0, 1, True)
    assert not sg.expected_call(1, 0, True)
    assert not sg.expected_call(1, None, False)


def test_patching_changes_the_gate_byte_only() -> None:
    raw = bytes(sg.GATE_BYTE + 2)
    assert sg.patch_gate(raw, None) == raw
    out = sg.patch_gate(raw, 7)
    assert out[sg.GATE_BYTE] == 7
    assert sum(a != b for a, b in zip(raw, out)) == 1


def test_string_res_off_is_run_with_a_byte_that_would_let_the_job_run() -> None:
    assert (1, False) in sg.CASES
