#!/usr/bin/env python3
"""Parse the `/data get entity @s SelectedItem` reply for a broken dimensional cell.

The engine answers vanilla's line:

    <player> has the following entity data: {count:1,id:"rftoolspower:dimensionalcell_simple",
    components:{"minecraft:block_entity_data":{id:"rftoolspower:dimensionalcell_block_entity",
    energy:100000,network:7}}}

Prints the shell assignments the e2e evaluates, and exits 1 when the reply is not what was
asked for:

    ok=1 component=present energy=100000 network=7

`expect=none` is the differential for a fresh, unlinked cell, whose drop carries no payload.
Usage: parse_dimdrop.py "<reply line>" none|<energy> [<network>] [type_id]
"""

from __future__ import annotations

import re
import sys

COMPONENT = "minecraft:block_entity_data"
TYPE = "rftoolspower:dimensionalcell_block_entity"


def main(argv: list[str]) -> int:
    if len(argv) not in (3, 4, 5):
        print(
            "usage: parse_dimdrop.py '<data get reply>' none|<energy> [<network>] [type_id]",
            file=sys.stderr,
        )
        return 2
    line, expect = argv[1], argv[2].strip()
    type_id = argv[-1] if len(argv) == 5 else TYPE
    want_network = argv[3].strip() if len(argv) >= 4 else None
    present = COMPONENT in line
    energy = None
    network = None
    if present:
        after = line.split(COMPONENT, 1)[1]
        found = re.search(r"energy:\s*(-?\d+)", after)
        energy = int(found.group(1)) if found else None
        found = re.search(r"network:\s*(-?\d+)", after)
        network = int(found.group(1)) if found else None
    if expect == "none":
        ok = not present
    else:
        try:
            wanted = int(expect)
        except ValueError:
            print(f"bad expectation {expect!r}", file=sys.stderr)
            return 2
        ok = (
            present
            and energy == wanted
            and type_id in line
            and (want_network is None or network == int(want_network))
        )
    print(f"ok={1 if ok else 0}")
    print(f"component={'present' if present else 'absent'}")
    print(f"energy={energy if energy is not None else 'none'}")
    print(f"network={network if network is not None else 'none'}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
