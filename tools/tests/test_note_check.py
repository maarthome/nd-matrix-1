import audio_notes as an
import note_check
import ns4_inspect


def ev(midi: int, onset: float) -> an.NoteEvent:
    return an.NoteEvent(midi, onset, onset + 0.5, 1.0)


def test_score_events_counts_hits_misses_and_octave_errors():
    ref = [
        {"midi": 60, "onset_s": 0.1, "offset_s": 0.7},
        {"midi": 64, "onset_s": 1.1, "offset_s": 1.7},
    ]
    score = an.score_events(ref, [ev(60, 0.12), ev(48, 0.12), ev(64, 2.0)])
    assert score["hits"] == 1
    assert score["missed_midi"] == [64]
    assert score["recall"] == 0.5
    assert score["precision"] == 0.333
    assert score["octave_errors"] == 1
    assert an.score_events([], [])["precision"] == 0.0


def test_blank_program_parses_as_ns4p():
    summary = ns4_inspect.parse_cbin_bytes(note_check.blank_program())
    assert summary.tag == "ns4p"
    assert summary.total_size == ns4_inspect.EXPECTED_SIZES["ns4p"]


def test_reference_events_do_not_overlap_between_chords():
    ref = note_check.reference_events()
    onsets = sorted({e["onset_s"] for e in ref})
    assert len(onsets) == len(note_check.SEQUENCE)
    assert all(b - a > note_check.NOTE_S for a, b in zip(onsets, onsets[1:]))


def test_organ_only_disables_everything_else():
    program = {
        "global": {},
        "organ": {"fx": {"delay_enabled": True, "delay_mix": 0.5}},
        "piano": {"layer_a": {"enabled": True}},
        "synth": {"layer_a": {"enabled": True}, "enable_ii_mask": 2},
    }
    out = note_check.organ_only(program, note_check.REGISTRATIONS["flute8"])
    assert out["organ"]["fx"] == {"delay_enabled": False, "delay_mix": 0.5}
    assert not out["piano"]["layer_a"]["enabled"]
    assert not out["synth"]["layer_a"]["enabled"]
    assert out["organ"]["drawbars_a"] == [0, 0, 8, 0, 0, 0, 0, 0, 0]
    assert out["global"]["split_enabled"] is False
