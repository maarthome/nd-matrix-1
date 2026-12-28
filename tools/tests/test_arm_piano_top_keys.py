import arm_piano_top_keys as tk

OWN = 0x92000 + 100 * 0x36
OTHER = 0x92000 + 113 * 0x36


def test_records_of_the_note_and_of_the_release():
    note_on = [(OWN, 1, 0), (OWN + 3, 1, 0), (0x100, 1, 0)]
    assert tk.note_records(note_on) == {100}
    note_off = [(OTHER, 0, 0), (0x100, 0, 0)]
    assert tk.written_records(note_off) == {113}
    assert not tk.damps(note_on, note_off)
    assert tk.damps(note_on, note_off + [(OWN + 2, 0, 0)])
