#!/usr/bin/env python3
"""Parse the one line `/rftoolspower monitorui X Y Z <nonce>` prints into shell assignments.

    eval "$(python3 tools/parse_monitorui.py "$line")"

Sets UI_LEVEL, UI_MIN and UI_MAX (the monitor menu's data slots: the level, then the
band the GUI's two sliders show), T and OK. A line that does not match prints `ok=0`
and exits 1.
"""

import re
import sys

LINE = re.compile(
    r"^Power Monitor GUI at (-?\d+),(-?\d+),(-?\d+): level=(\d+) min=(-?\d+) max=(-?\d+)"
    r" t=(-?\d+)(?: nonce=(\S+))?$"
)


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: parse_monitorui.py '<Power Monitor GUI line>'", file=sys.stderr)
        return 2
    match = LINE.match(sys.argv[1].strip())
    if not match:
        print("ok=0")
        print("error='the monitorui line did not match'")
        return 1
    _x, _y, _z, level, minimum, maximum, t, _nonce = match.groups()
    print("ok=1")
    print(f"UI_LEVEL={int(level)}")
    print(f"UI_MIN={int(minimum)}")
    print(f"UI_MAX={int(maximum)}")
    print(f"UI_T={int(t)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
