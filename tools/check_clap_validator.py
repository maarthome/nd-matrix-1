#!/usr/bin/env python3
"""Fail on any `clap-validator` failure that is not a known one.

Usage: clap-validator validate --json <bundle> > report.json
       python tools/check_clap_validator.py report.json

`KNOWN` must match the run exactly: a new failure fails the check, and so does a listed test
that now passes, so the list can only shrink.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

# Upstream nih-plug state handling failures, recorded in docs/HOST_COMPATIBILITY.md 7.4.
KNOWN = frozenset(
    {
        "state-invalid-random",
        "state-reproducibility-basic",
        "state-reproducibility-binary",
        "state-reproducibility-buffered",
    }
)


def failures(report: dict) -> set[str]:
    """Names of the tests that failed or crashed."""
    out = set()
    for result in report["results"]:
        if result["status"]["code"] in ("failed", "crashed"):
            # {"plugin-instance": {"test": name, ...}} or the same under "plugin-library".
            (scope,) = result["test"].values()
            out.add(scope["test"])
    return out


def check(report: dict, known: frozenset[str] = KNOWN) -> list[str]:
    """Problems with `report`; empty when it fails exactly the known tests."""
    if not report.get("results"):
        return ["the report holds no test results"]
    failed = failures(report)
    errors = [f"new failure: {name}" for name in sorted(failed - known)]
    errors += [f"no longer fails, remove it from KNOWN: {name}" for name in sorted(known - failed)]
    return errors


def main(argv: list[str]) -> int:
    report = json.loads(Path(argv[1]).read_text(encoding="utf-8"))
    errors = check(report)
    for error in errors:
        print(error)
    if not errors:
        print(f"ok: {len(report['results'])} tests, {len(KNOWN)} known failures")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
