import ns4_settings as st


def payload(**values):
    table = st.params()
    word, at = 0x42 << (76 * 8 - 8), 8
    for name in st.FIELDS:
        low, high, default, width = table[name]
        raw = values.get(name, default) & ((1 << width) - 1)
        word |= raw << (76 * 8 - at - width)
        at += width
    return word.to_bytes(76, "big")


def test_the_layout_covers_bits_8_to_249():
    values = st.decode(payload(), st.params())
    assert values[0].bit == 8
    assert values[-1].bit + values[-1].width == 249
    assert all(v.value == v.default for v in values)


def test_negative_values_and_wide_ranges_decode(tmp_path, capsys):
    f = tmp_path / "s.ns4t"
    f.write_bytes(bytes(st.HEADER) + payload(TransposeGlobal=-6, FineTune=-50, VibATGain=90))
    got = {v.name: v.value for v in st.decode(st.read_file(f), st.params())}
    assert (got["TransposeGlobal"], got["FineTune"], got["VibATGain"]) == (-6, -50, 90)
    assert st.main([str(f), "--check"]) == 0
    assert "FineTune: -50, default 0" in capsys.readouterr().out
    assert st.main([str(f)]) == 0
