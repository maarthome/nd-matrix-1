import arm_arp_late_key as late


def test_a_setup_replaces_the_base_fields_it_names():
    assert late.patches("up") == late.BASE
    down = late.patches("down")
    assert "A.direction=1" in down and "A.direction=0" not in down
    assert "A.pattern_on=1" in late.patches("pattern")


def test_the_summary_splits_the_delays_by_outcome():
    rows = [
        {"setup": "up", "delay_ms": 9.5, "late": True},
        {"setup": "up", "delay_ms": 10.5, "late": False},
    ]
    assert late.summarize(rows) == "up: plays at once [9.5], waits [10.5]"
