#!/usr/bin/env python3
"""Decay measures on a recording or render, without a note list (held notes and reverb tails).

``held FILE START`` prints the level every half second from ``START``, relative to the first
window: the shape of a held chord's decay. ``tail FILE FROM TO`` finds the release step (the
largest 0.2 s drop) between ``FROM`` and ``TO`` and fits the straight decay after it to a T60.
Audio is read through ffmpeg. Only numbers are printed (D20, D128). Research note:
``docs/research/web-recordings-piano-fx.md``.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from typing import Sequence

import numpy as np

RATE = 44_100
ENV_S = 0.05
FLOOR = 1e-20
#: EMPIRICAL: the fit stops 35 dB under its start, and after 2.5 s.
FIT_DROP_DB = 35.0
FIT_MAX_S = 2.5
#: EMPIRICAL: the release step is measured over four envelope windows (0.2 s).
STEP = 4


def load(path: str, rate: int = RATE) -> np.ndarray:
    """``path`` as ``(frames, 2)`` float samples at ``rate``."""
    cmd = ["ffmpeg", "-v", "error", "-i", path, "-ac", "2", "-ar", str(rate), "-f", "f32le", "-"]
    raw = subprocess.run(cmd, check=True, capture_output=True).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, 2).astype(np.float64)


def level_db(x: np.ndarray) -> float:
    """Mean power of all channels, in dB."""
    return float(10 * np.log10(np.mean(x * x) + FLOOR))


def envelope(x: np.ndarray, rate: int = RATE, window_s: float = ENV_S) -> np.ndarray:
    """Level of consecutive windows, in dB."""
    n = int(round(window_s * rate))
    return np.array([level_db(x[i : i + n]) for i in range(0, len(x) - n + 1, n)])


def held(x: np.ndarray, start_s: float, count: int, rate: int = RATE) -> list[float]:
    """``count`` half-second levels from ``start_s``, relative to the first; stops at the end."""
    n = rate // 2
    first = int(round(start_s * rate))
    levels = [level_db(x[a : a + n]) for a in range(first, first + count * n, n) if a + n <= len(x)]
    return [v - levels[0] for v in levels]


def tail(env: np.ndarray, from_s: float, to_s: float) -> dict[str, float]:
    """T60 of the straight decay after the release step found in ``[from_s, to_s]``.

    Returns ``start_s``, ``t60_s``, ``residual_db`` (RMS against the line) and ``step_db``.
    """
    lo, hi = int(from_s / ENV_S), min(int(to_s / ENV_S), len(env) - STEP)
    if hi <= lo:
        raise ValueError("empty search range")
    at = max(range(lo, hi), key=lambda k: env[k] - env[k + STEP])
    i = at + STEP + 1
    j = i
    end = min(len(env), i + int(FIT_MAX_S / ENV_S))
    while j < end and env[j] > env[i] - FIT_DROP_DB:
        j += 1
    if j - i < 3:
        raise ValueError("no decay after the step")
    t = np.arange(i, j) * ENV_S
    slope, offset = np.polyfit(t, env[i:j], 1)
    if slope >= 0:
        raise ValueError("level does not fall after the step")
    residual = float(np.std(env[i:j] - (slope * t + offset)))
    step = float(env[max(at - STEP, 0)] - env[i])
    return {"start_s": i * ENV_S, "t60_s": -60 / slope, "residual_db": residual, "step_db": step}


def main(argv: Sequence[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("held")
    p.add_argument("file")
    p.add_argument("start", type=float)
    p.add_argument("--count", type=int, default=18)
    p = sub.add_parser("tail")
    p.add_argument("file")
    p.add_argument("from_s", type=float)
    p.add_argument("to_s", type=float)
    ns = ap.parse_args(argv)
    x = load(ns.file)
    if ns.cmd == "held":
        print(" ".join(f"{v:.0f}" for v in held(x, ns.start, ns.count)))
    else:
        r = tail(envelope(x), ns.from_s, ns.to_s)
        print(" ".join(f"{k}={v:.2f}" for k, v in r.items()))
    return 0


if __name__ == "__main__":
    sys.exit(main())
