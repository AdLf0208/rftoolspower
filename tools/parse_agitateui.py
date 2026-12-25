#!/usr/bin/env python3
"""Parse the one line `/rftoolspower agitateui X Y Z <nonce>` prints into shell assignments.

    Blazing Agitator GUI at 302,101,198: energy=33312 capacity=49984 locks=100010000 \
        rs=off t=77 nonce=3

Sets AGUI_ENERGY and AGUI_CAPACITY (the energy bar's data scaled back to FE), AGUI_LOCKS
(the nine lock bits, slot order), AGUI_RS (the redstone mode word), AGUI_T and OK. A line
that does not match prints `ok=0` and exits 1.
"""

import re
import sys

LINE = re.compile(
    r"^Blazing Agitator GUI at (-?\d+),(-?\d+),(-?\d+): energy=(-?\d+) capacity=(-?\d+)"
    r" locks=([01]{9}) rs=(ignored|off|on) t=(-?\d+)(?: nonce=(\S+))?$"
)


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: parse_agitateui.py '<Blazing Agitator GUI line>'", file=sys.stderr)
        return 2
    match = LINE.match(sys.argv[1].strip())
    if not match:
        print("ok=0")
        print("error='the agitateui line did not match'")
        return 1
    (
        _x,
        _y,
        _z,
        energy,
        capacity,
        locks,
        redstone,
        t,
        _nonce,
    ) = match.groups()
    print("ok=1")
    print(f"AGUI_ENERGY={int(energy)}")
    print(f"AGUI_CAPACITY={int(capacity)}")
    print(f"AGUI_LOCKS={locks}")
    print(f"AGUI_RS={redstone}")
    print(f"AGUI_T={int(t)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
