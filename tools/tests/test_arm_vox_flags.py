import arm_vox_flags as vf

LEVELS = [1 << j for j in range(20)]


def test_one_key_sets_one_flag_per_slot_and_unity_gain_keeps_the_level():
    state = vf.predict([60], LEVELS)
    assert len(state.flags) == 20 and set(state.flags.values()) == {1}
    assert sum(state.counts.values()) == 20
    assert state.weights[vf.row_of(60, 2)] >= LEVELS[2]


def test_two_keys_folding_onto_a_row_and_slot_count_twice_but_weigh_once():
    row = vf.row_of(72, 19)
    assert row == vf.row_of(84, 19) == 84
    levels = [0] * 19 + [1000]
    state = vf.predict([72, 84], levels)
    assert state.flags[row, 19] == 2
    assert state.weights[row] == 1000


def test_weight_uses_the_mean_key_gain_and_clamps():
    assert vf.row_weight([800], [0], 2, vf.ONE + vf.ONE // 2) == 600
    assert vf.row_weight([vf.ONE], [0], 1, vf.ONE) == vf.WEIGHT_MAX


def test_observed_reads_back_what_predict_describes_and_diff_names_the_parts():
    want = vf.predict([60], LEVELS)
    flags = bytearray(vf.ROWS * vf.FLAG_STRIDE)
    words = {}
    for (row, slot), n in want.flags.items():
        flags[row * vf.FLAG_STRIDE + slot] = n
    for row, n in want.counts.items():
        words[vf.COUNT_OFFSET + 8 * row] = n
        words[vf.SUM_OFFSET + 8 * row] = want.sums[row]
        words[vf.WEIGHT_CACHE_OFFSET + 4 * row] = want.weights[row]
    got = vf.observed(lambda _a, _n: bytes(flags), lambda a: words.get(a, 0), 0)
    assert vf.diff(got, want) == []
    assert vf.diff(vf.predict([], LEVELS), want) == ["flags", "counts", "sums", "weights"]
