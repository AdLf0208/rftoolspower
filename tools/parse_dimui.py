#!/usr/bin/env python3
"""Parse the one line `/rftoolspower dimui X Y Z <nonce>` prints into shell assignments.

    Dimensional Cell GUI at 302,101,600: bar=500/1000 inserted=5k extracted=9k \
        sides=input,input,input,input,input,input t=77 nonce=3

Sets UI_BAR (the energy bar's per-mille fill), UI_INS and UI_EXT (the lifetime counters in
kFE), UI_SIDES (the six faces in Direction order), UI_T and OK. A line that does not match
prints `ok=0` and exits 1.
"""

import re
import sys

LINE = re.compile(
    r"^Dimensional Cell GUI at (-?\d+),(-?\d+),(-?\d+): bar=(-?\d+)/(\d+) inserted=(-?\d+)k"
    r" extracted=(-?\d+)k sides=([a-z]+(?:,[a-z]+){5}) t=(-?\d+)(?: nonce=(\S+))?$"
)


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: parse_dimui.py '<Dimensional Cell GUI line>'", file=sys.stderr)
        return 2
    match = LINE.match(sys.argv[1].strip())
    if not match:
        print("ok=0")
        print("error='the dimui line did not match'")
        return 1
    _x, _y, _z, bar, _max, inserted, extracted, sides, t, _nonce = match.groups()
    print("ok=1")
    print(f"UI_BAR={int(bar)}")
    print(f"UI_INS={int(inserted)}")
    print(f"UI_EXT={int(extracted)}")
    print(f"UI_SIDES='{sides}'")
    print(f"UI_T={int(t)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
