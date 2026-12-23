#!/usr/bin/env python3
"""The PUMP Master Clock word in an LLE run, with and without `NS4_LLE_BOOT_POOLS=1` (OQ36, D312).

The ARM installs the FX stages itself when the DSP pool counts are served. This runs `lle_golden`
twice, without and with them, and traces the PNO accumulator `DM(0xB0164)`, its increment
`DM(0xB016E)` and the FX core 1 words `DM(0xC0230)` / `DM(0xC0C70)` after every tick.

`--dir` holds `arm/bank0_*.bin`, `FX/` and `PNO/` images; `--eeprom` and `--boot-log` are one
program's ARM capture (`arm_bulk_tables.py capture --eeprom`). The FX words need the opt-in
stand-ins `NS4_LLE_CORE_ALIAS` and `NS4_LLE_STRIP_TX`.

    python tools/lle_pump_clock.py run --dir target/lle --eeprom P.eeprom \\
        --boot-log boot_log.jsonl --bin target/release/lle_golden --out WORK [--bpm 90] [--keys ...]

`pointer` lists every tick at which the pointer `DM(0xB0162)` to the live word changed. `census`
counts the factory programs by stored `Edt_Com_kMasterClockKbdSync` and synced Mod 1 type:

    cargo build --release -p nord-core --bin ns4
    python tools/lle_pump_clock.py census "<backup>.ns4b" --ns4 target/release/ns4

Method and results: `docs/research/pump-clock-boot-pools.md`. Numbers and addresses only.
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import zipfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import arm_program_routing as apr  # noqa: E402
from arm_program_amp_mid import decode  # noqa: E402
from fx_delay_census import fx_blocks, layers_on  # noqa: E402

#: the four position words of the ARM's table `0xC0549DE8` (`pump-clock-writer.md` s1)
PNO_WORDS = tuple(("pno1", base) for base in (0xB0164, 0xB0166, 0xB0168, 0xB016A))
PNO_STEP = ("pno1", 0xB016E)
#: the pointer the PNO routine accumulates and sends through: the live word
PNO_POINTER = ("pno1", 0xB0162)
FX_WORDS = (("fx1", 0xC0230), ("fx1", 0xC0C70))
TRACE = ",".join(
    f"{chip}:{base:X}:1" for chip, base in (*PNO_WORDS, PNO_STEP, PNO_POINTER, *FX_WORDS)
)
#: the two stand-ins that carry PNO core 1's word to the FX core (`lle-engine.md`)
STANDINS = {
    "NS4_LLE_CORE_ALIAS": "pno1:pno2",
    "NS4_LLE_STRIP_TX": "pno2:c0000:fx1:2",
}

Trace = dict[tuple[str, int], list[int]]


def parse_trace(text: str) -> Trace:
    """`TICK dm CHIP 0xBASE: word` lines of `NS4_LLE_DM_TRACE_FILE`, first word per tick."""
    out: Trace = {}
    for line in text.splitlines():
        part = line.split()
        if len(part) >= 5 and part[1] == "dm":
            key = (part[2], int(part[3].rstrip(":"), 16))
            out.setdefault(key, []).append(int(part[4], 16))
    return out


def live_word(trace: Trace) -> list[int]:
    """Per tick, the position word the pointer `DM(0xB0162)` names."""
    return [trace[("pno1", address)][tick] for tick, address in enumerate(trace[PNO_POINTER])]


def summary(trace: Trace) -> dict:
    """Step law of the live word, its restarts, and how far behind it each FX word runs.

    A tick holds zero or one pass, so away from a restart every difference of the word must be 0
    or `R1 >> 8`. A restart is a tick at which the live word goes down. Lags are in passes and
    stop at the first restart; a lag is `None` when that word never left 0.
    """
    word = live_word(trace)
    r1 = trace[PNO_STEP][-1]
    step = r1 >> 8
    restarts = [tick for tick in range(1, len(word)) if word[tick] < word[tick - 1]]
    deltas = {word[t] - word[t - 1] for t in range(1, len(word)) if t not in restarts}
    end = restarts[0] if restarts else len(word)
    result = {
        "ticks": len(word),
        "r1": r1,
        "step": step,
        "restarts": restarts,
        "step_law": bool(step) and deltas <= {0, step},
        "lags": {},
    }
    for key in FX_WORDS:
        lags = {
            (pno - fx) / step
            for pno, fx in zip(word[:end], trace[key][:end], strict=True)
            if fx and step
        }
        result["lags"][key[1]] = sorted(lags) if lags else None
    return result


def pointer_changes(trace: Trace) -> list[tuple[int, int]]:
    """`(tick, word address)` for tick 0 and every tick at which the live word pointer moved."""
    out: list[tuple[int, int]] = []
    for tick, value in enumerate(trace[PNO_POINTER]):
        if not out or value != out[-1][1]:
            out.append((tick, value))
    return out


def kbd_sync(program: bytes) -> int:
    """`MasterClockKbdSync`: bits 43..45 of the global block, the first block of a `.ns4p` body."""
    return program[apr.HEADER + 5] >> 3 & 3


def synced_mod1_types(program: dict, views: dict) -> set[int]:
    """`kFx1Type` of every Mod 1 that is on, follows the Master Clock and sounds in Scene I."""
    return {
        block["mod1_type_raw"]
        for name in ("organ", "piano", "synth")
        for block in fx_blocks(program.get(name, {}), layers_on(views[name]))
        if block.get("mod1_enabled") and block.get("mod1_clock_sync")
    }


def census(programs: list[tuple[int, set[int]]]) -> dict[str, Counter]:
    """Programs per `MasterClockKbdSync` value: all, with a synced PUMP, with any synced Mod 1."""
    return {
        "all": Counter(v for v, _ in programs),
        "synced PUMP": Counter(v for v, types in programs if types & {10, 11}),
        "synced Mod 1": Counter(v for v, types in programs if types),
    }


def command(binary: Path, world: Path, ticks: int, pins: Path, keys: str | None) -> list[str]:
    """One `lle_golden` run. It refuses `--write` with a key script, so that run uses `--check`."""
    mode = "--check" if keys else "--write"
    cmd = [str(binary), "--dir", str(world), "--scenario", "pno-key", "--ticks", str(ticks)]
    return [*cmd, mode, "--pins", str(pins)]


def check_run(code: int, trace: Trace, ticks: int, keys: str | None) -> None:
    """A key script run ends with 1 (no pin to check against), so its trace must be complete."""
    if code not in ((0, 1) if keys else (0,)):
        raise RuntimeError(f"lle_golden exit {code}")
    if len(trace.get(PNO_POINTER, [])) != ticks:
        raise RuntimeError("lle_golden: the trace does not cover the run")


def environment(
    base: dict[str, str], trace: Path, pools: bool, bpm: float | None, keys: str | None = None
) -> dict:
    """`base` without any `NS4_LLE_*` of the caller, plus this run's switches."""
    env = {k: v for k, v in base.items() if not k.startswith("NS4_LLE_")}
    env.update(STANDINS)
    env["NS4_LLE_DM_TRACE"] = TRACE
    env["NS4_LLE_DM_TRACE_FILE"] = str(trace)
    if pools:
        env["NS4_LLE_BOOT_POOLS"] = "1"
    if bpm is not None:
        env["NS4_LLE_TEMPO_BPM"] = str(bpm)
    if keys:
        env["NS4_LLE_KEYS"] = keys
    return env


def work_dir(source: Path, eeprom: Path, boot_log: Path, out: Path) -> Path:
    """A `lle_golden --dir` with the program's EEPROM and boot capture."""
    world = out / "world"
    (world / "arm").mkdir(parents=True, exist_ok=True)
    for chip in ("FX", "PNO"):
        shutil.copytree(source / chip, world / chip, dirs_exist_ok=True)
    for name in ("bank0_CODE.bin", "bank0_SRAM.bin"):
        shutil.copy(source / "arm" / name, world / "arm" / name)
    shutil.copy(eeprom, world / "arm" / "eeprom-organ.bin")
    shutil.copy(boot_log, world / "boot_log.jsonl")
    return world


def run_census(args: argparse.Namespace) -> int:  # pragma: no cover - needs the local backup
    with zipfile.ZipFile(args.ns4b) as archive:
        blobs = [archive.read(n) for n in archive.namelist() if n.endswith(".ns4p")]
    with ThreadPoolExecutor(4) as pool:
        decoded = list(pool.map(lambda b: decode(args.ns4, b), blobs))
    views = [apr.scene_views(b[apr.HEADER : apr.HEADER + 820])[0] for b in blobs]
    rows = [
        (kbd_sync(b), synced_mod1_types(p, v))
        for b, p, v in zip(blobs, decoded, views, strict=True)
    ]
    print(f"{len(rows)} programs, by MasterClockKbdSync value")
    for name, counts in census(rows).items():
        print(f"{name}: {dict(sorted(counts.items()))}")
    return 0


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs the local firmware
    top = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawTextHelpFormatter
    )
    sub = top.add_subparsers(dest="command", required=True)
    count = sub.add_parser("census")
    count.add_argument("ns4b", type=Path)
    count.add_argument("--ns4", type=Path, default=Path("target/release/ns4"))
    ap = sub.add_parser("run")
    ap.add_argument("--dir", type=Path, required=True)
    ap.add_argument("--eeprom", type=Path, required=True)
    ap.add_argument("--boot-log", type=Path, required=True)
    ap.add_argument("--bin", type=Path, required=True, help="lle_golden")
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--bpm", type=float)
    ap.add_argument("--keys", help="NS4_LLE_KEYS script NOTE:VEL:ON:OFF,... (default: one note)")
    ap.add_argument("--ticks", type=int, default=1500)
    args = top.parse_args(argv)
    if args.command == "census":
        return run_census(args)
    world = work_dir(args.dir, args.eeprom, args.boot_log, args.out)
    traces, ok = [], True
    for label, pools in (("off", False), ("on", True)):
        trace = args.out / f"{label}.trace"
        cmd = command(args.bin, world, args.ticks, args.out / f"pins_{label}", args.keys)
        env = environment(dict(os.environ), trace, pools, args.bpm, args.keys)
        trace.unlink(missing_ok=True)
        done = subprocess.run(cmd, env=env, check=False, capture_output=True)
        traces.append(trace.read_text())
        check_run(done.returncode, parse_trace(traces[-1]), args.ticks, args.keys)
        got = summary(parse_trace(traces[-1]))
        ok &= got["step_law"]
        lags = ", ".join(f"{k:#x}: {v}" for k, v in got["lags"].items())
        print(
            f"pools {label}: ticks {got['ticks']} R1 {got['r1']:#x} step {got['step']} "
            f"step_law {got['step_law']} restarts at {got['restarts']} fx lag (passes) {lags}"
        )
        moves = [(t, hex(a)) for t, a in pointer_changes(parse_trace(traces[-1]))]
        print(f"  live word (tick, address): {moves}")
    print("traces identical" if traces[0] == traces[1] else "traces DIFFER")
    return 0 if ok and traces[0] == traces[1] else 1


if __name__ == "__main__":
    sys.exit(main())
