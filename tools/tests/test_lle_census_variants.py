import lle_census_variants as v


def row(switch, base, new):
    out = {"switch": switch, "slug": "p"}
    for side, values in (("base", base), ("new", new)):
        out |= {f"{side}_{m}": str(x) for m, x in zip(v.METRICS, values)}
    return out


def test_excess_counts_only_what_is_over_a_limit():
    r = row("s", (6.0, 2.0, 0.0, -20.0), (0.0, 0.0, 0.0, 0.0))
    assert v.excess(r, "base") == 1.0 + 1.0
    assert v.excess(r, "new") == 0.0


def test_summary_ranks_switches_by_the_excess_they_remove():
    rows = [
        row("small", (4.5, 0, 0, 0), (3.0, 0, 0, 0)),
        row("big", (0, 12.0, 0, 0), (0, 4.0, 0, 0)),
        row("big", (0, 0, 0, 0), (6.0, 0, 0, 0)),
    ]
    out = v.summarise(rows)
    assert [o[0] for o in out] == ["big", "small"]
    assert out[0][1:4] == (2, 1, 1)


def test_a_small_move_is_not_a_change():
    base = dict.fromkeys(v.METRICS, 1.0)
    assert not v.moved(base, base | {"level": 1.2})
    assert v.moved(base, base | {"colour": 1.4})


def test_every_switch_is_a_flag_list():
    assert all(isinstance(f, list) for f in v.SWITCHES.values())
    assert v.SWITCHES["wave-tables"] == []


def test_the_organ_switches_get_the_os_update_file():
    assert v.needs_wave_tables("b3-processor")
    assert v.needs_wave_tables("wave-tables")
    assert not v.needs_wave_tables("synth-filter-drive")


def test_a_switch_only_renders_the_programs_of_its_engine():
    base = {
        "o": {"row": {"engines": ["organ"]}},
        "s": {"row": {"engines": ["piano", "synth"]}},
    }
    assert list(v.programs_of("b3-tail", base)) == ["o"]
    assert list(v.programs_of("synth-stage3", base)) == ["s"]
    assert list(v.programs_of("firmware-all", base)) == ["o", "s"]
