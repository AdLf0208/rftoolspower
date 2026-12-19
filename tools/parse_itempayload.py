#!/usr/bin/env python3
"""Parse the `/data get entity @s SelectedItem` reply for a broken generator's slots.

The engine answers vanilla's line (one flat SNBT compound, keys alphabetical,
whitespace after colons):

    <player> has the following entity data: {components: {"minecraft:block_entity_data":
    {burn: 0, carrier_item: {components: {"rftoolspower:infusable_data": {infused: 128}},
    count: 1, id: "rftoolspower:power_core1"}, id: "rftoolspower:coalgenerator_block_entity",
    charge_item: {components: {"minecraft:block_entity_data": {id:
    "rftoolspower:cell1_block_entity", energy: 500000}}, count: 1, id: "rftoolspower:cell1"},
    energy: 199000}}, count: 1, id: "rftoolspower:coalgenerator"}

Prints the shell assignments the e2e evaluates:

    ok=1
    charge_present=yes|no
    charge_id=<id>|none
    charge_count=<n>|none
    charge_energy=<n>|none
    carrier_present=yes|no
    carrier_id=<id>|none
    carrier_count=<n>|none
    carrier_infused=<n>|none

`ok=1` only when at least one of the two keys was found and every found key
decoded its id and count. `charge_energy` is the `energy` of the charge stack's
own `minecraft:block_entity_data` payload; `carrier_infused` the `infused` of
the carrier's `rftoolspower:infusable_data` component.

The fields are read from the compound's TOP level only (a depth-aware split), so
the nested `id` inside a stack's components is never mistaken for the stack's id.

Usage: parse_itempayload.py "<reply line>"
"""

from __future__ import annotations

import re
import sys

KEY_CHARGE = "charge_item"
KEY_CARRIER = "carrier_item"
FIELD = re.compile(r'^\s*(?:"([^"]+)"|([^:{}\[\],]+))\s*:\s*(.*)$', re.S)


def compound_body(text: str) -> str | None:
    """The inside of the first brace-balanced `{...}` of `text`, or None."""
    start = text.find("{")
    if start < 0:
        return None
    depth = 0
    for i in range(start, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return text[start + 1 : i]
    return None


def fields(body: str) -> dict[str, str]:
    """The compound body's top-level `key: value` entries (values raw)."""
    out: dict[str, str] = {}
    depth = 0
    start = 0
    segments = []
    for i, ch in enumerate(body):
        if ch in "{[":
            depth += 1
        elif ch in "}]":
            depth -= 1
        elif ch == "," and depth == 0:
            segments.append(body[start:i])
            start = i + 1
    segments.append(body[start:])
    for segment in segments:
        match = FIELD.match(segment)
        if match:
            key = match.group(1) or match.group(2)
            out[key.strip()] = match.group(3).strip()
    return out


def quoted(value: str | None) -> str | None:
    if value is None:
        return None
    match = re.match(r'^"([^"]*)"$', value.strip())
    return match.group(1) if match else None


def integer(value: str | None) -> int | None:
    if value is None:
        return None
    match = re.match(r"^(-?\d+)", value.strip())
    return int(match.group(1)) if match else None


def nested(entry: dict[str, str], key: str) -> str | None:
    """The compound body under `key` of an entry map, or None."""
    value = entry.get(key)
    return compound_body(value) if value is not None else None


def slot(line: str, key: str, tag: str) -> dict[str, str]:
    body = None
    match = re.search(re.escape(key) + r":\s*\{", line)
    if match:
        body = compound_body(line[match.end() - 1 :])
    if body is None:
        return {
            f"{tag}_present": "no",
            f"{tag}_id": "none",
            f"{tag}_count": "none",
        }
    top = fields(body)
    ident = quoted(top.get("id"))
    count = integer(top.get("count"))
    return {
        f"{tag}_present": "yes",
        f"{tag}_id": ident if ident is not None else "none",
        f"{tag}_count": str(count) if count is not None else "none",
    }


def component_int(line: str, key: str, component: str, field: str) -> int | None:
    """The int `field` inside `key`'s `<component>` payload, or None."""
    match = re.search(re.escape(key) + r":\s*\{", line)
    if not match:
        return None
    top = fields(compound_body(line[match.end() - 1 :]) or "")
    components = nested(top, "components")
    if components is None:
        return None
    payload = fields(components).get(component)
    if payload is None:
        return None
    body = compound_body(payload)
    return integer(fields(body).get(field)) if body is not None else None


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print("usage: parse_itempayload.py '<data get reply>'", file=sys.stderr)
        return 2
    line = argv[1]
    result: dict[str, str] = {}
    result.update(slot(line, KEY_CHARGE, "charge"))
    result.update(slot(line, KEY_CARRIER, "carrier"))
    energy = component_int(line, KEY_CHARGE, "minecraft:block_entity_data", "energy")
    infused = component_int(line, KEY_CARRIER, "rftoolspower:infusable_data", "infused")
    result["charge_energy"] = str(energy) if energy is not None else "none"
    result["carrier_infused"] = str(infused) if infused is not None else "none"
    present = result["charge_present"] == "yes" or result["carrier_present"] == "yes"
    decoded = all(
        result[f"{tag}_{field}"] != "none"
        for tag in ("charge", "carrier")
        if result[f"{tag}_present"] == "yes"
        for field in ("id", "count")
    )
    ok = present and decoded
    print(f"ok={1 if ok else 0}")
    for key, value in result.items():
        print(f"{key}={value}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
