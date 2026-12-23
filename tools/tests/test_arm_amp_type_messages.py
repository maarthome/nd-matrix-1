import arm_amp_type_messages as am


def test_only_changed_routine_words_are_reported():
    type7 = [("FX", 1, 0x10, 0x125142), ("FX", 1, 0x11, 3), ("FX", 2, 0x20, 0x124696)]
    type0 = [("FX", 1, 0x10, 0x12500A), ("FX", 1, 0x11, 4), ("FX", 2, 0x20, 0x124696)]
    assert am.routine_changes(type7, type0) == [("FX", 1, 0x10, 0x125142, 0x12500A)]


def test_a_routine_word_present_under_one_type_only_is_reported():
    assert am.routine_changes([("FX", 2, 5, 0x12478F)], []) == [("FX", 2, 5, 0x12478F, 0)]


def test_leslie_words_are_counted_per_chip():
    rows = [("PNO", 1, 1, 0x1237F8), ("FX", 1, 2, 0x1256AD), ("FX", 1, 3, 0x125142)]
    assert am.leslie_words(rows) == {"PNO": 1, "FX": 1}
