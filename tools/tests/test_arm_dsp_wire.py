from pathlib import Path

import arm_dsp_wire as w


def test_spi_format_word_of_the_dsp_device() -> None:
    fmt = w.decode_spifmt(0x0016_0710)
    assert (fmt.char_bits, fmt.prescale, fmt.polarity, fmt.phase) == (16, 7, 1, 0)
    assert fmt.lsb_first and fmt.wait_delay == 0
    assert fmt.clock_hz() == 28_500_000
    assert abs(w.frame_seconds(3, fmt.clock_hz()) - 96 / 28.5e6) < 1e-15


def test_the_window_holds_256_messages_without_an_acknowledge() -> None:
    ring = w.FlowRing(0x40)
    full = [ring.send(ack_ready=False) for _ in range(257)]
    assert full.index(True) == 256
    assert w.full_without_ack(372) == 116 and w.full_without_ack(200) == 0


def test_a_prompt_acknowledge_keeps_the_64_block_window_open_but_not_the_16_block_one() -> None:
    assert w.full_with_prompt_ack([372] * 4, 0x40) == 0
    assert w.full_with_prompt_ack([372], 0x10) > 0
    ring = w.FlowRing(0x10)
    for _ in range(1000):
        ring.send(ack_ready=True)
    assert ring.in_flight <= w.IN_FLIGHT_MAX


def test_report_counts_path_1_bursts_only(tmp_path: Path) -> None:
    (tmp_path / "smp.msgs").write_text(
        "".join("--msg 46:0x1=0x2\n" for _ in range(300)) + "--msg 9:0x1=0x2\n", encoding="utf-8"
    )
    (tmp_path / "pno1.msgs").write_text("--msg 1:0x1=0x2\n", encoding="utf-8")
    assert w.bursts_of((tmp_path / "smp.msgs").read_text()) == [1, 300]
    (line,) = w.flow_report(tmp_path)
    assert line.startswith("smp: calls 301, largest tick burst 300, bursts over 256: 1, ")
    assert "window full without an acknowledge 44, " in line
