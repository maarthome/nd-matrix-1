"""The SHARC execution tier the LLE oracle tools pass to `lle_engine_run` and `lle_golden`.

The default is `uop`, which gives the same digest, WAVs, message dumps and golden pins as the
interpreter and is faster (`docs/research/lle-oracle-speed.md`). The ARM tier is left at
`baseline`: `sb` and `sb-native` showed no gain there. Set `NS4_ORACLE_SHARC_TIER=interp` to
render on the reference interpreter, for example to cross-check a result.

The binaries keep `interp` as their own default, and `lle_sensitivity.py` does not use this: it
mutates source, and a mutation in the interpreter must reach the run.
"""

from __future__ import annotations

import os
from collections.abc import Mapping

ENV = "NS4_ORACLE_SHARC_TIER"
#: VERIFIED: `uop` output is identical to `interp` (`docs/research/lle-oracle-speed.md`).
DEFAULT = "uop"


def flags(env: Mapping[str, str] | None = None) -> list[str]:
    """`--sharc-tier NAME` for one oracle command; the binary rejects an unknown name."""
    return ["--sharc-tier", (os.environ if env is None else env).get(ENV) or DEFAULT]
