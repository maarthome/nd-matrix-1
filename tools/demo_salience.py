#!/usr/bin/env python3
"""Rough note estimate of a demo recording, and a check that a render plays the same notes.

    python3 tools/demo_salience.py AUDIO START_S END_S OUT.json

Writes an `ns4 render-patch --events` file (times from `START_S`, one fixed velocity). It is a
salience estimator for windows where no transcriber is available, not a transcription: compare
`similarity` of render and recording with the same value against a shifted recording before using
any number that depends on the notes (docs/research/collection-demos.md).

Every constant here is ASSUMED: chosen by hand, never checked against labelled audio.
"""

from __future__ import annotations

import json
import subprocess
import sys

import numpy as np

RATE, FRAME, HOP = 48_000, 8192, 480
MIDI_LO, MIDI_HI, MAX_NOTES, VELOCITY = 33, 96, 5, 80


def stft(x: np.ndarray, n: int = FRAME, hop: int = HOP) -> np.ndarray:
    """Magnitude frames of mono `x`, centred on multiples of `hop`."""
    x = np.pad(x, (n // 2, n))
    w = np.hanning(n)
    return np.array([np.abs(np.fft.rfft(x[i : i + n] * w)) for i in range(0, len(x) - n, hop)])


def onsets(x: np.ndarray) -> list[int]:
    """Frame indices of spectral flux peaks, with frame 0 first and the frame count last."""
    s = np.log1p(30 * stft(x, 2048))
    flux = np.maximum(np.diff(s, axis=0, prepend=s[:1]), 0).sum(axis=1)
    out = [0]
    for i in range(3, len(flux) - 3):
        near = flux[max(0, i - 20) : i + 20]
        if (
            flux[i] == flux[i - 3 : i + 4].max()
            and flux[i] > np.median(near) + 1.5 * near.std()
            and i - out[-1] >= 10
        ):
            out.append(i)
    return [*out, len(flux)]


def pitches(mag: np.ndarray) -> list[int]:
    """MIDI notes of one magnitude spectrum, strongest first (iterative harmonic removal)."""
    i = np.where((mag[1:-1] > mag[:-2]) & (mag[1:-1] >= mag[2:]))[0] + 1
    i = i[mag[i] > mag.max() * 0.01]
    if len(i) == 0:
        return []
    a, b, c = (np.log(mag[i + k] + 1e-12) for k in (-1, 0, 1))
    freq = (i + 0.5 * (a - c) / (a - 2 * b + c - 1e-12)) * RATE / FRAME
    amp = mag[i].copy()
    out: list[int] = []
    first = 0.0
    for _ in range(MAX_NOTES):
        best, note, used = 0.0, None, []
        for midi in range(MIDI_LO, MIDI_HI + 1):
            f0 = 440 * 2 ** ((midi - 69) / 12)
            score, hits = 0.0, []
            for h in range(1, 9):
                near = np.where(np.abs(1200 * np.log2(freq / (h * f0))) < 35)[0]
                if len(near):
                    k = near[amp[near].argmax()]
                    score += amp[k] / h**0.7
                    hits.append(k)
                elif h == 1:
                    score = -1.0
                    break
            if score > best:
                best, note, used = score, midi, hits
        if note is None or best < 0.3 * first:
            break
        first = first or best
        out.append(note)
        amp[used] *= 0.1
    return out


def estimate(x: np.ndarray) -> list[dict]:
    """Note events of mono `x`: a held pitch is extended until it is struck again."""
    frames = stft(x)
    marks = onsets(x)
    loud = frames.sum(axis=1)
    floor = np.percentile(loud, 95) * 0.03
    notes: list[dict] = []
    live: dict[int, dict] = {}
    for a, b in zip(marks, marks[1:], strict=False):
        b = min(b, len(frames))
        if b <= a:
            continue
        segment = frames[min(a + 3, b - 1) : b][:60]
        found = pitches(segment.mean(axis=0)) if loud[a:b].mean() > floor else []
        now = {}
        for midi in found:
            k = int(round(440 * 2 ** ((midi - 69) / 12) * FRAME / RATE))
            after = frames[min(a + 6, len(frames) - 1), k - 1 : k + 2].max()
            struck = a > 0 and after > 1.6 * frames[max(a - 4, 0), k - 1 : k + 2].max()
            end = round(min(b * HOP, len(x)) / RATE, 3)
            if midi in live and not struck:
                now[midi] = live[midi]
                now[midi]["offset_s"] = end
            else:
                now[midi] = {
                    "midi": midi,
                    "onset_s": round(a * HOP / RATE, 3),
                    "offset_s": end,
                    "velocity": VELOCITY,
                }
                notes.append(now[midi])
        live = now
    return notes


def semitones(x: np.ndarray) -> np.ndarray:
    """Root magnitude per semitone (MIDI 36 to 99) every 50 ms."""
    frames = stft(x, hop=RATE // 20)
    f = np.fft.rfftfreq(FRAME, 1.0 / RATE)
    midi = np.clip(np.round(12 * np.log2(np.maximum(f, 1.0) / 440) + 69), 0, 127).astype(int)
    return np.sqrt(np.array([np.bincount(midi, s, 128)[36:100] for s in frames]))


def similarity(a: np.ndarray, b: np.ndarray, shift: float = 0.0) -> float:
    """Median frame correlation of the semitone spectra of mono `a` and `b`. `shift` rotates `b`
    by that fraction of its length, which gives the chance level of the same two clips."""
    p, q = semitones(a), semitones(b)
    n = min(len(p), len(q))
    p, q = p[:n], np.roll(q[:n], int(n * shift), axis=0)
    p = p - p.mean(axis=1, keepdims=True)
    q = q - q.mean(axis=1, keepdims=True)
    norm = np.linalg.norm(p, axis=1) * np.linalg.norm(q, axis=1) + 1e-12
    return float(np.median((p * q).sum(axis=1) / norm))


def decode(path: str) -> np.ndarray:
    """Any audio file as mono float frames at `RATE` (ffmpeg)."""
    cmd = ["ffmpeg", "-v", "error", "-nostdin", "-i", path, "-ac", "1", "-ar", str(RATE)]
    raw = subprocess.run([*cmd, "-f", "f32le", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, dtype="<f4").astype(np.float64)


def main(argv: list[str]) -> None:
    audio, start, end, out = argv
    x = decode(audio)[round(float(start) * RATE) : round(float(end) * RATE)]
    notes = estimate(x)
    with open(out, "w", encoding="utf-8") as f:
        json.dump({"events": notes}, f)
    print(f"{len(notes)} notes")


if __name__ == "__main__":
    main(sys.argv[1:])
