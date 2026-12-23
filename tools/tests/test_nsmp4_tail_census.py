import struct

import nsmp4_tail_census as tc


def nsmp4(selectors, marker=0):
    data = bytearray(0x3C)
    hdr = bytes([marker]) * 4
    data += b"\x00hdr" + struct.pack(">II", 1, len(hdr)) + hdr
    for s in selectors:
        stk = bytearray(0x44)
        stk[tc.TAIL_OFFSET] = s
        data += tc.STK + struct.pack(">II", 1, len(stk)) + stk
    return bytes(data)


def test_scan_counts_strokes_and_mixed_instruments():
    got = tc.scan([nsmp4([2, 2]), nsmp4([0, 1])])
    assert got == {"instruments": 2, "strokes": {0: 1, 1: 1, 2: 2}, "mixed": 1}


def test_sent_pair_takes_the_first_word_of_each_address():
    msgs = "--msg 1358:0x92420=0x3f128f5c\n--msg 1358:0x92421=0xbedae148\n--msg 9:0x92420=0x0\n"
    assert tc.sent_pair(msgs) == tc.PAIRS[2]
    assert tc.sent_pair("--msg 1:0x92420=0x0\n") is None


def test_predicting_bytes_finds_the_selector_and_not_a_constant():
    rows = [(nsmp4([s]), tc.PAIRS[s]) for s in (0, 1, 2)]
    assert tc.predicting_bytes(rows) == [("stk", tc.TAIL_OFFSET)]
    assert tc.predicting_bytes([]) == []


def test_check_needs_a_program():
    ns = tc.parser().parse_args(["scan", "--backup", "b.ns4b"])
    assert ns.func is tc.cmd_scan
