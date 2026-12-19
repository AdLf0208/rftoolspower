#!/usr/bin/env python3
"""Parse the one line `/rftoolspower infuserui X Y Z <nonce>` prints into shell assignments.

    Blazing Infuser GUI at 302,101,190: energy=39616 capacity=49984 t=77 nonce=3

Sets INUI_ENERGY and INUI_CAPACITY (the energy bar's data scaled back to FE), INUI_T and OK. A
line that does not match prints `ok=0` and exits 1.
"""

import re
import sys

LINE = re.compile(
    r"^Blazing Infuser GUI at (-?\d+),(-?\d+),(-?\d+): energy=(-?\d+) capacity=(-?\d+)"
    r" t=(-?\d+)(?: nonce=(\S+))?$"
)


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: parse_infuserui.py '<Blazing Infuser GUI line>'", file=sys.stderr)
        return 2
    match = LINE.match(sys.argv[1].strip())
    if not match:
        print("ok=0")
        print("error='the infuserui line did not match'")
        return 1
    _x, _y, _z, energy, capacity, t, _nonce = match.groups()
    print("ok=1")
    print(f"INUI_ENERGY={int(energy)}")
    print(f"INUI_CAPACITY={int(capacity)}")
    print(f"INUI_T={int(t)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
