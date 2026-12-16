# Slice 2 plan — the Power Monitor and the generator's output path

Gap lines this slice comes from (`notes.md`, "Gaps"):

- gap 1 — *"The FE push into a neighbour (`handleSendingEnergy`, 2,000 FE a tick into adjacent
  energy handlers) … the generator itself does not push yet"*;
- gap 10 — *"the power monitor and power level"* (the monitor taken; the power level stays).

Tier: **machines** (`ports/ledger.csv` row 405) — a block entity with a server tick, a block
state, a redstone output and a capability read. Nothing beyond it: no renderer, no GUI, no side
modes, no linking item.

## The monitor (upstream `PowerMonitorTileEntity`, 1.21-7.0.6)

1. Every **20 ticks** (`counter = 20`) read the block on the monitor's **`facing` side** through
   the energy capability. The read side is set at placement from the placer's yaw, so the block
   literally faces the block it reads.
2. `ratio = 1 + stored * 5 / capacity`, integer arithmetic, clamped to 1..=5; **0** when the
   block has no energy capability or a capacity of 0 (upstream's `if (maxEnergy > 0)` guard).
3. Mirror the ratio into the block state's `level` property (declared 0..5 on the
   `minecraft:furnace` template, whose `facing` and `lit` are reused).
4. `percentage = stored * 100 / capacity`; the alarm is inside `[minimum, maximum]`. The band is
   the monitor's saved state (upstream's `PowerMonitorData`); with no GUI in this slice it is read
   and set through `/rftoolspower monitor` / `/rftoolspower band`.
5. Redstone: `15` on the face **opposite the read side** (the display side), `0` otherwise,
   mirrored into `lit`; `update_neighbors` when it changes. Upstream's `getRedstoneOutput`
   answers on the input side while `setRedstoneState` notifies the opposite side — the port
   follows the notify side (the free face) and records the defect.

## The generator's output path (upstream `handleSendingEnergy`)

Each tick, before generation: for every one of the six neighbours, if it answers the energy
capability, insert up to `min(2,000, stored)` into it and take what it accepted out of the
generator's buffer. Upstream's `SENDPERTICK` is per neighbour, not shared.

The monitor cannot receive energy (upstream's monitor has no buffer), so the leg proves the push
against a **harness-only** energy block built beside the package in the e2e (never shipped in the
`.hmod`), and the monitor observes the generator it faces.

## Test plan

- Red first: `runtime.rs` rules (ratio, percentage, unset band, band alarm, the 20-tick counter,
  a doctored restore, the send clamp), then the glue, then the in-game assertion.
- In game: level 3 for a 250,000/500,000 generator; level 1 + no redstone for an empty one;
  level 0 facing stone; band 40..60 lights a lamp at 50%; band 90..100 puts it out; the
  generator's store falls exactly by what the receiver gained; `SELFTEST=1` inverts the
  empty-vs-charged level assertion and exits 1.
