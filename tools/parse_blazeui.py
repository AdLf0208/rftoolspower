#!/usr/bin/env python3
"""Parse the one line `/rftoolspower blazeui X Y Z <nonce>` prints into shell assignments.

    Blazing Generator GUI at 302,101,184: energy=100000 capacity=1000000 rates=60,10,0,0 \
        rs=ignored t=77 nonce=3

Sets BZUI_ENERGY and BZUI_CAPACITY (the energy bar's data scaled back to FE), BZUI_RATE0..3
(the four rate labels as they are drawn), BZUI_RS (the redstone widget's mode), BZUI_T and OK.
A line that does not match prints `ok=0` and exits 1.
"""

import re
import sys

LINE = re.compile(
    r"^Blazing Generator GUI at (-?\d+),(-?\d+),(-?\d+): energy=(-?\d+) capacity=(-?\d+)"
    r" rates=(-?\d+),(-?\d+),(-?\d+),(-?\d+) rs=(\w+) t=(-?\d+)(?: nonce=(\S+))?$"
)


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: parse_blazeui.py '<Blazing Generator GUI line>'", file=sys.stderr)
        return 2
    match = LINE.match(sys.argv[1].strip())
    if not match:
        print("ok=0")
        print("error='the blazeui line did not match'")
        return 1
    (
        _x,
        _y,
        _z,
        energy,
        capacity,
        rate0,
        rate1,
        rate2,
        rate3,
        rs,
        t,
        _nonce,
    ) = match.groups()
    print("ok=1")
    print(f"BZUI_ENERGY={int(energy)}")
    print(f"BZUI_CAPACITY={int(capacity)}")
    print(f"BZUI_RATE0={int(rate0)}")
    print(f"BZUI_RATE1={int(rate1)}")
    print(f"BZUI_RATE2={int(rate2)}")
    print(f"BZUI_RATE3={int(rate3)}")
    print(f"BZUI_RS={rs}")
    print(f"BZUI_T={int(t)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
