#!/usr/bin/env python3
"""Held-window levels of an SMP bus tap file (`smp_bus.f32`, bean ns4-7d2q).

`tools/arm_dsp_live.py --bus-tap ADDR --bus-side --log DIR` writes the DM bus pair `ADDR`,
`ADDR + 1` of every audio interrupt (f32 little endian `L R`, integer words x 2^-29, unity with the
post stage ring: `piano-bus-convention.md` s2b). Layer A is the bus `0x9404E`, layer B `0x9405A`
(D230, D235). This module turns such a file into the level numbers of the census convention
(`tools/compare_core_lle.py`): mono mix `(L + R) / 2`, onset = first frame within 30 dB of the
file peak in a 2 ms RMS frame, RMS and peak over the held window 0.0875 to 0.2375 s after the
onset, in dB (the bus is the ring scale; the census reads ring dBFS as DAC dBFS, ASSUMED).

Provenance: EMPIRICAL (measurement code). The frame rate is VERIFIED (D211: 43,402.34 Hz).

The command line runs the layer A bus census on its own: one bus tap run and one native render per
factory program with a sounding piano layer A, then `gap_stats` over the two held windows
(`docs/research/host-scale-taps.md` section 5).

    uv run --with unicorn --with capstone python tools/smp_bus_levels.py \
        --programs PROGRAMS --expect expect.jsonl --ns4 target/release/ns4 --backup B.ns4b \
        --fw-dir target/fw_unpacked --eeprom eeprom.bin --live target/release/sharc-live \
        --smp smp.bin --out target/bus --workers 4
"""

from __future__ import annotations

import argparse
import json
import math
import statistics
import struct
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

#: SMP audio interrupt rate, Hz. VERIFIED: D211, `docs/research/smp-interrupt-rate.md`.
FRAME_RATE = 43_402.34
#: Layer bus pair addresses. VERIFIED: D230 (layer B `0x9405A`), D235 (layer A `0x9404E`).
LAYER_BUS = {"A": 0x9404E, "B": 0x9405A}
#: Held window after the onset, seconds (convention of `compare_core_lle.py`).
HELD_FROM_S, HELD_TO_S = 0.0875, 0.2375
#: Onset: first 2 ms RMS frame within this many dB of the loudest frame.
ONSET_DB, ONSET_HOP_S = 30.0, 0.002
FLOOR = 1e-12
#: Bus ring scale to DAC dBFS. ASSUMED (the DAC convention of `host-scale-taps.md` section 2b).
DAC_DB = 6.02


def db(x: float) -> float:
    """Amplitude in dB, floored at -240."""
    return 20.0 * math.log10(max(abs(x), FLOOR))


def mono(data: bytes) -> list[float]:
    """Mono mix of an `L R` f32 file (non finite words count as 0)."""
    n = len(data) // 8
    w = struct.unpack(f"<{2 * n}f", data[: 8 * n]) if n else ()
    return [
        ((a if math.isfinite(a) else 0.0) + (b if math.isfinite(b) else 0.0)) / 2
        for a, b in zip(w[0::2], w[1::2], strict=True)
    ]


def onset_frame(x: list[float], rate: float = FRAME_RATE) -> int | None:
    """Start of the first `ONSET_HOP_S` frame within `ONSET_DB` of the loudest one."""
    hop = max(1, round(ONSET_HOP_S * rate))
    rms = [
        math.sqrt(sum(v * v for v in x[i : i + hop]) / len(x[i : i + hop]))
        for i in range(0, len(x), hop)
    ]
    top = max(rms, default=0.0)
    if top <= 0.0:
        return None
    lim = top * 10 ** (-ONSET_DB / 20)
    return next(i * hop for i, r in enumerate(rms) if r >= lim)


def bus_levels(data: bytes, rate: float = FRAME_RATE) -> dict:
    """Peak, onset and held-window levels of a bus file (`None` fields when silent)."""
    x = mono(data)
    peak = max((abs(v) for v in x), default=0.0)
    on = onset_frame(x, rate)
    out = {"frames": len(x), "peak_db": db(peak) if peak > 0 else None}
    if on is None:
        return {**out, "onset_s": None, "held_rms_db": None, "held_peak_db": None}
    end = int(on + HELD_TO_S * rate)
    seg = x[int(on + HELD_FROM_S * rate) : end]
    if len(x) < end or not seg:  # the capture ends before the window does: no held level
        return {**out, "onset_s": on / rate, "held_rms_db": None, "held_peak_db": None}
    return {
        **out,
        "onset_s": on / rate,
        "held_rms_db": db(math.sqrt(sum(v * v for v in seg) / len(seg))),
        "held_peak_db": db(max(abs(v) for v in seg)),
    }


def wav_bus_bytes(path: Path) -> tuple[bytes, int]:
    """A stereo WAV (16 bit integer or 32 bit float) as the `L R` f32 words of `mono`, and its
    sample rate. `wave` of the standard library does not read the float form `ns4` writes."""
    data = path.read_bytes()
    if data[:4] != b"RIFF" or data[8:12] != b"WAVE":
        raise ValueError(f"{path.name}: not a WAV file")
    at, fmt = 12, None
    while at + 8 <= len(data):
        tag, size = data[at : at + 4], struct.unpack_from("<I", data, at + 4)[0]
        body = data[at + 8 : at + 8 + size]
        if tag == b"fmt ":
            code, channels, rate = struct.unpack_from("<HHI", body)
            fmt = (code, channels, rate, struct.unpack_from("<H", body, 14)[0])
        elif tag == b"data" and fmt is not None:
            code, channels, rate, bits = fmt
            if channels == 2 and (code, bits) == (3, 32):
                return body[: len(body) // 8 * 8], rate
            if channels == 2 and (code, bits) == (1, 16):
                ints = struct.unpack(f"<{len(body) // 4 * 2}h", body[: len(body) // 4 * 4])
                return struct.pack(f"<{len(ints)}f", *(v / 32768 for v in ints)), rate
            break
        at += 8 + size + (size & 1)
    raise ValueError(f"{path.name}: want stereo 16 bit integer or 32 bit float")


def layer_a_programs(expect: list[dict]) -> list[str]:
    """Entries whose bound piano layer is a sounding layer A (`program_rank_chain.piano_layers`)."""
    from program_rank_chain import piano_layers

    return [r["entry"] for r in expect if piano_layers(r) == ["A"]]


def piano_only(expect: dict) -> bool:
    """True when every sounding layer of the program is a piano layer."""
    return all(k.startswith("piano_") for k in expect.get("layers", {}))


def gap_stats(records: list[dict]) -> dict:
    """Native minus bus (in DAC terms) over the held RMS of records that have both.

    `n`, median and standard deviation of the gap in dB, and the correlation of the two levels
    (`None` when fewer than 3 records or a level does not vary).
    """
    pairs = [
        (r["bus"]["held_rms_db"] + DAC_DB, r["native"]["held_rms_db"])
        for r in records
        if (r.get("bus") or {}).get("held_rms_db") is not None
        and (r.get("native") or {}).get("held_rms_db") is not None
    ]
    if len(pairs) < 3:
        return {"n": len(pairs), "median_db": None, "sd_db": None, "corr": None}
    gaps = [n - b for b, n in pairs]
    bus, native = zip(*pairs, strict=True)
    varies = statistics.pstdev(bus) > 0 and statistics.pstdev(native) > 0
    return {
        "n": len(pairs),
        "median_db": statistics.median(gaps),
        "sd_db": statistics.stdev(gaps),
        "corr": statistics.correlation(bus, native) if varies else None,
    }


def native_levels(ns: argparse.Namespace, entry: str) -> dict | None:  # pragma: no cover
    """Held-window levels of the native render of a backup entry (key 60, velocity 100)."""
    with tempfile.TemporaryDirectory() as tmp:
        out = Path(tmp) / "native.wav"
        cmd = [
            str(ns.ns4), "render-patch", entry, "--backup", str(ns.backup), "--note", "60",
            "--velocity", "100", "--frames", "24000", "--hold", "12000", "--wav", str(out),
        ]  # fmt: skip
        r = subprocess.run(cmd, capture_output=True, check=False)  # noqa: S603
        if r.returncode != 0 or not out.exists():
            return None
        data, rate = wav_bus_bytes(out)
        return bus_levels(data, rate)


def measure(ns: argparse.Namespace, entry: str) -> dict:  # pragma: no cover
    """Bus and native levels of one entry."""
    import program_rank_chain as chain

    program = ns.programs / Path(entry).relative_to("Program")
    return {
        "entry": entry,
        "bus": chain.run_bus(ns, program, ["SMP0"], "A"),
        "native": native_levels(ns, entry),
    }


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs the local firmware
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    for name in ("programs", "expect", "ns4", "backup", "fw-dir", "eeprom", "live", "smp", "out"):
        ap.add_argument(f"--{name}", type=Path, required=True)
    ap.add_argument("--workers", type=int, default=4)
    ns = ap.parse_args(argv)
    ns.pno1 = ns.pno2 = ns.sy = None  # only the SMP chip runs
    ns.out.mkdir(parents=True, exist_ok=True)
    expect = {r["entry"]: r for r in map(json.loads, ns.expect.read_text("utf-8").splitlines())}
    target = ns.out / "bus.jsonl"
    old = target.read_text("utf-8").splitlines() if target.exists() else []
    records = [r for r in map(json.loads, old) if r["bus"] and r["native"]]
    done = {r["entry"] for r in records}
    todo = [e for e in layer_a_programs(list(expect.values())) if e not in done]
    with ThreadPoolExecutor(ns.workers) as pool, target.open("a", encoding="utf-8") as fh:
        for job in as_completed([pool.submit(measure, ns, e) for e in todo]):
            rec = job.result()
            records.append(rec)
            fh.write(json.dumps(rec, sort_keys=True) + "\n")
            fh.flush()
            print(len(records), rec["entry"], "ok" if rec["bus"] and rec["native"] else "FAILED")
    for label, keep in (
        ("all", records),
        ("piano only", [r for r in records if piano_only(expect[r["entry"]])]),
    ):
        print(label, gap_stats(keep))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
