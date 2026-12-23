"""Tests of tools/arm_velocity_curves.py: the law comparison on synthetic tables."""

from __future__ import annotations

import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import arm_velocity_curves as vc  # noqa: E402


def image() -> bytes:
    """Synthetic `C_k[v] = k * v` and `T_j[r] = r % 100 + j` at the tool's offsets."""
    code = bytearray(vc.TABLES_AT + 7 * 1024)
    for k in range(9):
        for v in range(128):
            struct.pack_into("<h", code, vc.CURVES_AT + 256 * k + 2 * v, k * v)
    for j in range(7):
        for r in range(1024):
            code[vc.TABLES_AT + 1024 * j + r] = r % 100 + j
    return bytes(code)


def test_every_row_counts_the_velocities_that_follow_the_law():
    code = image()
    sweeps = {
        "aux": {"r8": [2 * v for v in vc.VELOCITIES], "extern": []},
        "global": {
            "r8": [6 * v for v in vc.VELOCITIES],
            "extern": [[6 * v % 100 + 2] for v in vc.VELOCITIES],
        },
    }
    assert vc.matches(code, "Medium", sweeps) == [
        ("aux r8", 127),
        ("global r8", 127),
        ("extern out", 127),
    ]
    sweeps["global"]["extern"][0] = []
    sweeps["aux"]["r8"][5] = None
    assert [n for _, n in vc.matches(code, "Medium", sweeps)] == [126, 127, 126]
