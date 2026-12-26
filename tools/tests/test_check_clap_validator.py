from __future__ import annotations

import json

import check_clap_validator as cv


def report(**codes: str) -> dict:
    return {
        "results": [
            {"test": {"plugin-instance": {"test": name}}, "status": {"code": code}}
            for name, code in codes.items()
        ]
    }


def test_known_failures_only_pass():
    r = report(a="success", b="skipped", c="failed", d="crashed")
    assert cv.check(r, frozenset({"c", "d"})) == []


def test_a_new_failure_and_a_fixed_known_one_are_reported():
    r = report(a="failed", b="success")
    assert cv.check(r, frozenset({"b"})) == [
        "new failure: a",
        "no longer fails, remove it from KNOWN: b",
    ]


def test_an_empty_report_is_not_a_pass():
    assert cv.check({"results": []}, frozenset()) != []


def test_main_reads_a_file(tmp_path, capsys):
    path = tmp_path / "report.json"
    path.write_text(json.dumps(report(**dict.fromkeys(cv.KNOWN, "failed"))))
    assert cv.main(["x", str(path)]) == 0
    assert "ok:" in capsys.readouterr().out
