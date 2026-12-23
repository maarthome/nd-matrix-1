import arm_program_synth_fields as a
import ns4_synth_fields as sf


def test_every_field_has_an_edit_value():
    table = a.edit_table()
    assert {f.name for f in a.ALL_FIELDS} == set(table)
    assert table["vibrato_rate"][0] == 0x105
    assert len({edit for edit, _, _ in table.values()}) == len(table)


def test_plan_stays_inside_the_range_and_the_width():
    table = a.edit_table()
    for variant in range(3):
        for (_, name), value in a.plan(table, variant).items():
            field = a.BY_FIELD[name]
            _, low, high = table[name]
            assert low <= a.expected(name, value) <= high, name
            if not field.signed:
                assert 0 <= value < 1 << field.width


def test_patch_writes_what_the_reader_reads():
    table = a.edit_table()
    values = a.plan(table, 1)
    blank = bytes(sf.NS4P_SYNTH_OFFSET + sf.SYNTH_PAYLOAD_LEN)
    payload = sf.synth_payload_from_ns4p(a.patch(blank, values))
    for layer in range(3):
        read = sf.read_layer_fields(payload, layer)
        for field in sf.FIELDS:
            if field.name not in a.SKIPPED:
                assert read[field.name] == values[layer, field.name], field.name
        assert read["legato"] * 2 + read["mono"] == values[layer, "voice_mode"]
        assert read["is_osc_mode"] == values[layer, "source"]


def test_no_two_fields_share_a_value_pattern():
    table = a.edit_table()
    plans = [a.plan(table, v) for v in range(3)]
    patterns = {
        f.name: tuple(p[layer, f.name] for p in plans for layer in range(3)) for f in a.ALL_FIELDS
    }
    assert all(len(set(v)) > 1 for v in patterns.values())
    assert len(set(patterns.values())) == len(patterns)
