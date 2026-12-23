#!/usr/bin/env python3
"""LLE check of where a sample voice starts (`--piano-stream-edges`, piano-stream-edges.md s4).

The emulated ARM loads one Piano sound and plays one note (note-on, then key-up). The writes it
sends to the sample chip (SMP) are replayed, one address and value pair per pass, into `sharc-live`
running the SMP image, with a stale value preloaded in the counter, phase accumulator and history
offset of the voices. The check:

* the ARM writes none of those three words;
* the SMP clears them before the voice runs (note voice and key-up voice);
* the voice bus equals the 6-tap kernel over `history + decoded page` with a first counter of 0
  (engine position -4), and not with a first counter of 4 (engine position 0).

    uv run --with unicorn --with capstone python tools/arm_smp_start.py \\
        .reference/factory.ns4b target/fw_unpacked/bank0_CODE.bin \\
        target/fw_unpacked/bank0_SRAM.bin target/smp.bin target/release/sharc-live

`smp.bin` comes from `tools/ns4_dsp_images.py` and `tools/ns4_dsp_raw.py --sram` (see
docs/research/piano-stream-edges.md s4). Exit status 1 when a check fails. Addresses are OS v1.66
literals. Only counters and frame counts are printed, never firmware or sample data.
"""

from __future__ import annotations

import argparse
import struct
import sys
from pathlib import Path

import arm_dsp_link as dl
import arm_smp_flash as sf
import smp_voice_replay as vr

#: Voice record offsets from `I3`: residual counter, phase accumulator, history offset, active.
COUNTER, ACCUMULATOR, HIST_OFF, ACTIVE = -30, -29, -24, 8
CLEARED = (COUNTER, ACCUMULATOR, HIST_OFF)
STEP_INT, STEP_FRAC, GAIN, DESCRIPTOR = -32, -31, 0, -11
#: 6 taps by 256 phases of the interpolation kernel in SMP data memory.
KERNEL_AT, TAPS, PHASES = 0xE3400, 6, 256
#: DM word pair of the piano bus the note voices of this capture write to.
BUS_AT = 0x9404E
#: Note voices of the captured note, and the voice of its key-up sample.
NOTE_VOICES, KEY_UP_VOICE = (0, 1), 17
#: The audible voice of a note-on list (the others are muted, `smp-slew.md` s6).
MAIN_VOICE = 1
STALE = 0x1234
FRAMES_PER_PASS = 2
FRAMES_CHECKED = 200
#: Largest model error accepted, as a fraction of the peak: the slew moves the gain inside a pass.
TOLERANCE = 1e-4


def signed(word: int) -> int:
    """32-bit word as a signed integer."""
    return word - (1 << 32) if word >> 31 else word


def arm_writes(messages: list[tuple[int, int]], voices: tuple[int, ...]) -> list[int]:
    """Addresses the ARM wrote among the three start words of `voices`."""
    words = {vr.voice_addresses(v)[0] + f for v in voices for f in CLEARED}
    return sorted({a for a, _ in messages if a in words})


def interpolate(samples: dict[int, int], kernel: list[int], counter: int, row: int) -> int:
    """The voice's MAC at residual `counter`: `y(counter-6 .. counter-1)`, `samples` by engine
    position (`y(-4..-1)` is the record history, anything older is zero)."""
    mac = sum(samples.get(counter - TAPS + t, 0) * kernel[PHASES * t + row] for t in range(TAPS))
    return (mac + (1 << 30)) >> 31


def model(
    samples: dict[int, int],
    kernel: list[int],
    step: int,
    gains: list[int],
    start: int,
    first_counter: int,
    frames: int = FRAMES_CHECKED,
) -> list[tuple[int, int]]:
    """Bus words of `frames` frames from bus frame `start`: one value per candidate gain (the one
    read after the frame's pass and the one before it). `step` is Q32."""
    out, position = [], first_counter << 32
    for k in range(frames):
        value = interpolate(samples, kernel, position >> 32, (position >> 24) & 0xFF)
        p = (start + k) // FRAMES_PER_PASS
        out.append(tuple((((value << 17) * gains[q]) >> 31) for q in (max(p - 1, 0), p)))
        position += step
    return out


def compare(got: list[int], want: list[tuple[int, int]]) -> tuple[int, int]:
    """`(exact frames, largest error)` of `got` against the closer candidate of each frame."""
    errors = [min(abs(g - w) for w in pair) for g, pair in zip(got, want, strict=True)]
    return sum(e == 0 for e in errors), max(errors, default=0)


def best_start(
    bus: list[int],
    samples: dict[int, int],
    kernel: list[int],
    step: int,
    gains: list[int],
    first_counter: int,
) -> tuple[int, int, int]:
    """`(largest error, exact frames, start frame)` at the best start within 8 frames before the
    first audible one: the same search for every `first_counter`."""
    audible = next(i for i, v in enumerate(bus) if v)
    results = []
    for start in range(max(audible - 8, 0), audible + 1):
        got = bus[start : start + FRAMES_CHECKED]
        want = model(samples, kernel, step, gains, start, first_counter)
        exact, worst = compare(got, want)
        results.append((worst, -exact, start))
    worst, exact, start = min(results)
    return worst, -exact, start


def voice_state(link, record: int) -> tuple[int, ...]:  # noqa: ANN001
    """`(active, counter, accumulator, history offset)` read back from the voice record."""
    return tuple(link.dump(record + f, 1)[0] for f in (ACTIVE, *CLEARED))


def cleared_before_start(states: list[tuple[int, int, int, int]]) -> bool:
    """`states` = `(active, counter, accumulator, hist_off)` per pass of one voice: stale at first,
    all zero in the last pass before the voice runs."""
    first = next((i for i, s in enumerate(states) if s[0]), None)
    return bool(first) and states[0][1:] == (STALE,) * 3 and states[first - 1][1:] == (0, 0, 0)


def verdict(
    written: list[int],
    cleared: dict[int, bool],
    peak: int,
    lead: tuple[int, int, int],
    control: tuple[int, int, int],
) -> tuple[list[str], bool]:
    """Report lines and overall result; `lead` / `control` are `best_start` at counter 0 / 4."""
    ok = not written and all(cleared.values())
    ok = ok and lead[0] <= TOLERANCE * peak < control[0]
    lines = [f"ARM writes to counter/accumulator/history offset: {len(written)}"]
    lines += [
        f"voice {v}: cleared by the SMP before its first call: {c}" for v, c in cleared.items()
    ]
    for name, (worst, exact, start) in (("0", lead), ("4", control)):
        lines.append(
            f"first counter {name}: {exact}/{FRAMES_CHECKED} frames exact, "
            f"largest error {worst / peak:.1e} of peak, start frame {start}"
        )
    return lines, ok


def capture(args: argparse.Namespace) -> tuple[list, list]:  # pragma: no cover - needs firmware
    """SMP writes `(address, value)` of one note-on and of its key-up, from the emulated ARM."""
    import arm_keydown as kd
    import arm_piano_keyup as ku
    import arm_piano_load as pl
    import arm_smp_slew_init as si

    header = pl.read_npno(args.ns4b, args.member)
    rig = kd.build_rig(args.code, args.sram, args.out / "keydown.snap")
    pl.LibraryStub({1: pl.device_image(header, "Library.npno")}, pl.KIND_FULL).install(rig.emu)
    pl.load_sound(rig.emu, pl.managers(rig.emu)[0], 1)
    pl.select_sound(rig.emu, 1)
    pl.install_dsp_ready(rig.emu)
    rig.tick(2)

    def play(event: str, velocity: int, ticks: int) -> list[tuple[int, int]]:
        rig.send(ku.midi_bytes(event, velocity, args.note))
        return [
            (w.field if w.record < 0 else si.addr(w.record, w.field), w.word)
            for w in ku.decode_writes(rig.tick(ticks))
        ]

    return play("on", args.velocity, 400), play("off", 0, 200)


def replay(args, npno: bytes, messages: list, voices: tuple, passes: int):  # noqa: ANN001  # pragma: no cover
    """Feeds `messages` one per pass into the SMP image; returns per pass voice states and gains of
    the main voice, plus the bus, kernel, step, decoded samples."""
    link = dl.Link.spawn(str(args.sharc_live), str(args.smp), "--smp")
    tap = args.out / "bus.f32"
    feed = sf.attach(link, npno, args.out / "flash.npno", bus=BUS_AT, bus_tap=tap)
    kernel = [signed(w) for w in link.dump(KERNEL_AT, TAPS * PHASES)]
    records = {v: vr.voice_addresses(v)[0] for v in voices}
    for rec in records.values():
        for f in CLEARED:
            link.send(rec + f, STALE)
    main_gain = vr.voice_addresses(MAIN_VOICE)[0] + GAIN
    gains, queue = [], list(messages)
    # one preloaded word lands per pass, so the read-back waits for all of them
    for _ in range(len(records) * len(CLEARED)):
        link.run(1)
        gains.append(signed(link.dump(main_gain, 1)[0]))
    states = {v: [voice_state(link, rec)] for v, rec in records.items()}
    for _ in range(passes):
        if queue:
            link.send(*queue.pop(0))
        link.run(1)
        for v, rec in records.items():
            states[v].append(voice_state(link, rec))
        gains.append(signed(link.dump(main_gain, 1)[0]))
    rec, hist = vr.voice_addresses(MAIN_VOICE)
    step = (link.dump(rec + STEP_INT, 1)[0] << 32) | link.dump(rec + STEP_FRAC, 1)[0]
    found = next(d for d in feed.detections if d.address == rec + DESCRIPTOR)
    link.close()
    raw = tap.read_bytes()
    bus = [round(x * 2**29) for x in struct.unpack(f"<{len(raw) // 4}f", raw)[0::2]]
    stroke = feed.strokes[found.stroke]
    init = vr.init_history({0: messages}, base=hist)
    page = npno[stroke.offset : stroke.offset + 1022 * stroke.channels]
    samples = {i - 4: y for i, y in enumerate(init)}
    samples.update(enumerate(vr.decode_page(page, init, 512)))
    return states, gains, bus, kernel, step, samples


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs the local firmware
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    for name in ("ns4b", "code", "sram", "smp", "sharc_live"):
        ap.add_argument(name, type=Path)
    ap.add_argument("--member", default="Piano/Grand/Velvet Grand Med 6.1.npno")
    ap.add_argument("--note", type=int, default=60)
    ap.add_argument("--velocity", type=int, default=100)
    ap.add_argument("--out", type=Path, default=Path("target/smp-start"))
    args = ap.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    on, off = capture(args)
    import arm_piano_load as pl

    npno = pl.read_npno(args.ns4b, args.member, limit=-1)
    states, gains, bus, kernel, step, samples = replay(args, npno, on, NOTE_VOICES, 300)
    cleared = {v: cleared_before_start(s) for v, s in states.items()}
    lead = best_start(bus, samples, kernel, step, gains, 0)
    control = best_start(bus, samples, kernel, step, gains, 4)
    states = replay(args, npno, on + off, (KEY_UP_VOICE,), 300)[0]
    cleared[KEY_UP_VOICE] = cleared_before_start(states[KEY_UP_VOICE])
    written = arm_writes(on + off, (*NOTE_VOICES, KEY_UP_VOICE))
    lines, ok = verdict(written, cleared, max(map(abs, bus)), lead, control)
    print("\n".join(lines))
    return 0 if ok else 1


if __name__ == "__main__":  # pragma: no cover
    sys.exit(main())
