#!/usr/bin/env python3
"""Package licence-content check for rftoolspower (PR #1831 item 3).

Asserts, for the tree files and (given a .hmod path) the packed entries:

- LICENSE contains the upstream McJtyMods/RFToolsPower MIT text verbatim
  (``Copyright (c) 2018 `` with the blank holder line, as fetched from
  https://raw.githubusercontent.com/McJtyMods/RFToolsPower/e44463cacddb85155839373b42d39bc705d618c0/LICENSE,
  1057 bytes, sha256 83e4dd21429a91fb7cea67a476032a9641425e5355df2e0f589a738b6ec9fd2c);
- LICENSE contains the upstream McJtyMods/RFToolsBase MIT text verbatim
  (``Copyright (c) 2019 McJtyMods`` — the licence of the three carried
  base textures), as its own contiguous block;
- LICENSE carries the Horizon port authors' 2026 line;
- LICENSE-NOTICE.md cites the Power URL+commit and the Base provenance,
  and does not attribute the 2019 line to RFToolsPower.

Exit 0 with a PASS line, or 1 listing every failed assertion.
"""
from __future__ import annotations

import hashlib
import sys
import zipfile
from pathlib import Path

PORT = Path(__file__).resolve().parent.parent

MIT_BODY = [
    "",
    "Permission is hereby granted, free of charge, to any person obtaining a copy",
    'of this software and associated documentation files (the "Software"), to deal',
    "in the Software without restriction, including without limitation the rights",
    "to use, copy, modify, merge, publish, distribute, sublicense, and/or sell",
    "copies of the Software, and to permit persons to whom the Software is",
    "furnished to do so, subject to the following conditions:",
    "",
    "The above copyright notice and this permission notice shall be included in all",
    "copies or substantial portions of the Software.",
    "",
    'THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR',
    "IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,",
    "FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE",
    "AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER",
    "LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,",
    "OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE",
    "SOFTWARE.",
]


def mit_block(copyright_line: str) -> str:
    lines = ["MIT License", "", copyright_line, *MIT_BODY]
    return "\n".join(lines) + "\n"


# The blank holder is upstream's own: "Copyright (c) 2018 " + trailing space.
POWER_BLOCK = mit_block("Copyright (c) 2018" + " ")
BASE_BLOCK = mit_block("Copyright (c) 2019 McJtyMods")
PORT_LINE = "Copyright (c) 2026 the Horizon port authors"

POWER_SHA256 = "83e4dd21429a91fb7cea67a476032a9641425e5355df2e0f589a738b6ec9fd2c"
BASE_SHA256 = "83f99731fc6b609f7ce3cbd0ecddc771e3dfce39485bd2af525ab15232f3eab5"


def check(label: str, license_text: str, notice_text: str, failures: list[str]) -> None:
    def need(cond: bool, what: str) -> None:
        print(f"{'ok      ' if cond else 'MISSING '} {label}: {what}")
        if not cond:
            failures.append(f"{label}: {what}")

    digest = hashlib.sha256(POWER_BLOCK.encode()).hexdigest()
    need(digest == POWER_SHA256, f"expected Power block sha256 {POWER_SHA256[:12]} (script self-check)")
    digest = hashlib.sha256(BASE_BLOCK.encode()).hexdigest()
    need(digest == BASE_SHA256, f"expected Base block sha256 {BASE_SHA256[:12]} (script self-check)")
    need(POWER_BLOCK in license_text, "upstream RFToolsPower 2018 MIT block verbatim in LICENSE")
    need(BASE_BLOCK in license_text, "upstream RFToolsBase 2019 MIT block verbatim in LICENSE")
    need(PORT_LINE in license_text, "port authors 2026 line in LICENSE")
    need(
        "https://raw.githubusercontent.com/McJtyMods/RFToolsPower/"
        "e44463cacddb85155839373b42d39bc705d618c0/LICENSE" in notice_text,
        "NOTICE cites Power raw URL at jar commit e44463ca",
    )
    need(
        "e44463cacddb85155839373b42d39bc705d618c0" in notice_text,
        "NOTICE cites Power commit e44463ca",
    )
    need(
        "McJtyMods/RFToolsBase" in notice_text and "Copyright (c) 2019 McJtyMods" in notice_text,
        "NOTICE attributes the 2019 line to RFToolsBase",
    )
    need(
        "Copyright (c) 2018" in notice_text,
        "NOTICE names the Power 2018 copyright line",
    )
    need(
        "The text at that path (`Copyright (c) 2019 McJtyMods`)" not in notice_text,
        "NOTICE does not attribute the 2019 line to RFToolsPower (the defect)",
    )


def main() -> int:
    failures: list[str] = []
    license_text = (PORT / "LICENSE").read_text()
    notice_text = (PORT / "LICENSE-NOTICE.md").read_text()
    check("tree", license_text, notice_text, failures)
    if len(sys.argv) > 1:
        hmod = Path(sys.argv[1])
        with zipfile.ZipFile(hmod) as z:
            names = z.namelist()
            for entry in ("LICENSE", "LICENSE-NOTICE.md"):
                print(f"{'ok      ' if entry in names else 'MISSING '} package: {entry} entry present")
                if entry not in names:
                    failures.append(f"package: {entry} entry absent")
            if "LICENSE" in names and "LICENSE-NOTICE.md" in names:
                check(
                    "package",
                    z.read("LICENSE").decode(),
                    z.read("LICENSE-NOTICE.md").decode(),
                    failures,
                )
    if failures:
        print(f"FAIL: licence check: {len(failures)} assertion(s) failed")
        for f in failures:
            print(f"  - {f}")
        print("EXIT:1")
        return 1
    print("PASS: licence check: Power 2018 verbatim + Base 2019 verbatim + port 2026 line, NOTICE provenance correct")
    print("EXIT:0")
    return 0


if __name__ == "__main__":
    sys.exit(main())
