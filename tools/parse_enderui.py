#!/usr/bin/env python3
"""Parse the one line `/rftoolspower endergenicui X Y Z <nonce>` prints into shell assignments.

    Endergenic GUI at 302,101,303: energy=0 capacity=5000000 rfpt=4 lost=1 launched=0 \
        chances=1 t=77 nonce=3

Sets EUI_ENERGY and EUI_CAPACITY (the energy bar's data scaled back to FE), EUI_RFPT, EUI_LOST,
EUI_LAUNCHED and EUI_CHANCES (the four 5-second statistics), EUI_T and OK. A line that does not
match prints `ok=0` and exits 1.
"""

import argparse
import re
import sys

LINE = re.compile(
    r"^Endergenic GUI at (-?\d+),(-?\d+),(-?\d+): energy=(-?\d+) capacity=(-?\d+)"
    r" rfpt=(-?\d+) lost=(-?\d+) launched=(-?\d+) chances=(-?\d+)"
    r" t=(-?\d+)(?: nonce=(\S+))?$"
)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("line")
    parser.add_argument("--nonce", default=None, help="refuse a reply with another nonce")
    args = parser.parse_args()
    match = LINE.match(args.line.strip())
    if not match:
        print("ok=0")
        print("error='the endergenicui line did not match'")
        return 1
    groups = match.groups()
    nonce = groups[10]
    if args.nonce is not None and nonce != args.nonce:
        print("ok=0")
        print(
            f"# nonce {nonce!r} is not the one asked for ({args.nonce!r})",
            file=sys.stderr,
        )
        return 1
    _x, _y, _z, energy, capacity, rfpt, lost, launched, chances, t = groups[:10]
    print("ok=1")
    print(f"EUI_ENERGY={int(energy)}")
    print(f"EUI_CAPACITY={int(capacity)}")
    print(f"EUI_RFPT={int(rfpt)}")
    print(f"EUI_LOST={int(lost)}")
    print(f"EUI_LAUNCHED={int(launched)}")
    print(f"EUI_CHANCES={int(chances)}")
    print(f"EUI_T={int(t)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
