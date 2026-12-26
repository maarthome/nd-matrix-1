#!/usr/bin/env python3
"""Timing facts of the ARM to DSP link (bean `ns4-lla6`, `docs/research/arm-dsp-wire.md`).

`regs` boots the ARM image and prints the SPI1 format register of the DSP device and every store to
the EMIFA control block (needs the local firmware and `unicorn`). `flow` counts, from a message
dump of `lle_engine_run --dump-msgs`, the path 1 sends that find the ARM's flow-control window full.

    uv run --with unicorn --with capstone python tools/arm_dsp_wire.py regs CODE.bin SRAM.bin
    python tools/arm_dsp_wire.py flow DUMP_DIR
"""

from __future__ import annotations

import argparse
import collections
import re
import sys
from dataclasses import dataclass
from pathlib import Path

if __package__ in (None, ""):
    sys.path.insert(0, str(Path(__file__).resolve().parent))

# VERIFIED (firmware constant, `docs/research/arm-tick-budget.md`): the module clock the SPI format
# routine divides (v1.66 `0xC0011508`). That the board runs it at this rate is ASSUMED (OQ47).
SPI_MODULE_HZ = 228_000_000
# VERIFIED (run, `regs`): SPI1 `SPIFMT2`, the format of the DSP device.
SPIFMT2 = 0x01E1_2058
# VERIFIED (address only, data sheet): EMIFA control registers (`CE2CFG` +0x10, `CE3CFG` +0x14).
EMIFA_CONTROL = (0x6800_0000, 0x6800_0FFF)
# VERIFIED (disassembly of v1.66 `0xC006CA48`): messages sent since the last acknowledge before the
# routine looks for one, and messages in flight above which it waits.
ACK_EVERY = 0x40
IN_FLIGHT_MAX = 0x100
# VERIFIED (`tools/arm_bulk_tables.py`, run): comm objects at `+4 (c + 1)`, five DSP devices.
COMM_OBJECTS = 0xC053_F8A4
COMM_COUNT = 5
# VERIFIED (run, `regs`, comm object `+0x24`): messages one acknowledge releases, per path 1 node
# (comm 3 and 4).
ACK_BLOCK = {"sy": 0x40, "smp": 0x10}
# Nodes the ARM addresses on path 1 (flow controlled). Path 2 writers do not call the routine.


@dataclass(frozen=True)
class SpiFormat:
    """Fields of an AM17x `SPIFMTn` word. Field positions other than the prescale and the length
    are ASSUMED from the AM1705 register layout."""

    char_bits: int
    prescale: int
    lsb_first: bool
    polarity: int
    phase: int
    wait_delay: int

    def clock_hz(self, module_hz: int = SPI_MODULE_HZ) -> float:
        return module_hz / (self.prescale + 1)


def decode_spifmt(value: int) -> SpiFormat:
    return SpiFormat(
        char_bits=value & 0x1F,
        prescale=(value >> 8) & 0xFF,
        lsb_first=bool(value >> 20 & 1),
        polarity=value >> 17 & 1,
        phase=value >> 16 & 1,
        wait_delay=value >> 24 & 0x3F,
    )


def frame_seconds(words: int, clock_hz: float, word_bits: int = 32) -> float:
    """Shift time of `words` words, without chip-select or delay gaps."""
    return words * word_bits / clock_hz


class FlowRing:
    """The bookkeeping of the flow-control routine for one comm object, in messages."""

    def __init__(self, block: int) -> None:
        self.block = block
        self.since = 0  # `+0x10`
        self.in_flight = 0  # `+8`
        self.held = 0  # `+4`

    def acknowledge(self) -> None:
        self.in_flight -= min(self.held, self.block)
        self.since = 0
        self.held = self.in_flight

    def send(self, ack_ready: bool, count: int = 1) -> bool:
        """One call plus the sender's bookkeeping; True when the call finds the window full.
        `ack_ready` says the DSP has already toggled its line when the call starts."""
        if self.since + count > ACK_EVERY and ack_ready:
            self.acknowledge()
        blocked = self.in_flight + count > IN_FLIGHT_MAX
        while self.in_flight + count > IN_FLIGHT_MAX:
            # the routine spins until acknowledges free room (or prints `DSP Comm Error`)
            self.acknowledge()
        self.since += count
        self.in_flight += count
        return blocked


def full_without_ack(burst: int) -> int:
    """Sends of one burst into an empty window that find it full if no acknowledge arrives."""
    return max(0, burst - IN_FLIGHT_MAX)


def full_with_prompt_ack(bursts: list[int], block: int) -> int:
    """Calls that find the window full when the DSP has always toggled by the time the ARM looks."""
    ring = FlowRing(block)
    return sum(ring.send(ack_ready=True) for size in bursts for _ in range(size))


def bursts_of(text: str) -> list[int]:
    """Messages per delivery pass, in pass order, of one `<node>.msgs` dump."""
    seen = collections.Counter(int(m[1]) for m in re.finditer(r"^--msg (\d+):", text, re.M))
    return [seen[p] for p in sorted(seen)]


def flow_report(directory: Path) -> list[str]:
    lines = []
    for node, block in ACK_BLOCK.items():
        path = directory / f"{node}.msgs"
        if not path.exists():
            continue
        bursts = bursts_of(path.read_text(encoding="utf-8"))
        over = [b for b in bursts if b > IN_FLIGHT_MAX]
        lines.append(
            f"{node}: calls {sum(bursts)}, largest tick burst {max(bursts, default=0)}, "
            f"bursts over {IN_FLIGHT_MAX}: {len(over)}, window full without an acknowledge "
            f"{sum(map(full_without_ack, bursts))}, with a prompt one "
            f"{full_with_prompt_ack(bursts, block)}"
        )
    return lines


def capture_regs(code: Path, sram: Path) -> list[str]:  # pragma: no cover - needs the firmware
    import arm_boot_full as bf
    import arm_steady as ast

    emu = bf.prepare(code, sram)
    seen: dict[tuple[int, int], int] = {}

    def hook(_uc, _access, address, _size, value, _user) -> None:  # noqa: ANN001
        seen[(address, emu.reg(15))] = value & 0xFFFFFFFF

    for lo, hi in ((SPIFMT2, SPIFMT2 + 3), EMIFA_CONTROL):
        emu.uc.hook_add(emu._u.UC_HOOK_MEM_WRITE, hook, begin=lo, end=hi)
    ast.boot_to_main_loop(emu)
    blocks = {
        c: emu.read32(emu.read32(emu.read32(COMM_OBJECTS + 4 * (c + 1)) + 0x20) + 0x24)
        for c in range(COMM_COUNT)
    }
    out = [f"{a:#010x} pc {pc:#010x} value {v:#010x}" for (a, pc), v in sorted(seen.items())]
    last = [v for (a, _), v in sorted(seen.items(), key=lambda kv: kv[0][1]) if a == SPIFMT2]
    if last:
        fmt = decode_spifmt(last[-1])
        hz = fmt.clock_hz()
        out.append(f"{fmt} clock {hz / 1e6:.3f} MHz, 3 words {frame_seconds(3, hz) * 1e6:.3f} us")
    out.append("acknowledge block per comm: " + ", ".join(f"{c}={v:#x}" for c, v in blocks.items()))
    return out


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    regs = sub.add_parser("regs")
    regs.add_argument("code", type=Path)
    regs.add_argument("sram", type=Path)
    flow = sub.add_parser("flow")
    flow.add_argument("dump", type=Path)
    ns = ap.parse_args(argv)
    lines = capture_regs(ns.code, ns.sram) if ns.cmd == "regs" else flow_report(ns.dump)
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
