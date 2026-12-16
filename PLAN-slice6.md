# Slice 6 plan — the power level display (`PowerLevelTileEntity`), package 0.1.5

Gap line: **gap 11** in `notes.md` — *"the **power level** display (`PowerLevelTileEntity`,
the monitor's sibling — same tick, but a 0..9 ratio written straight to the redstone output and
no level state)"*. Tier: **machines** (one block entity with a server tick, a block-state mirror
and a redstone output; no GUI, no renderer, no item carrier).

## The rule, as read from the artefact

`PowerLevelTileEntity.tickServer` (RFToolsPower `1.21_neo`, `e44463ca…`, 1.21-7.0.6):

```
counter--; if (counter > 0) return; counter = 10;     // first read at tick 20, then every 10
inputSide = LogicSupport.getFacing(state).getInputSide();
if (!EnergyTools.isEnergyTE(tile, null)) { support.setRedstoneState(this, 0); return; }
EnergyLevel energy = EnergyTools.getEnergyLevelMulti(tile, null);
long maxEnergy = energy.maxEnergy(); int ratio = 0;
if (maxEnergy > 0) {
    ratio = (int) (stored * 10 / maxEnergy);          // integer arithmetic
    if (ratio < 0) ratio = 0; else if (ratio > 9) ratio = 9;
}
if (support.getPowerOutput() != ratio) { support.setRedstoneState(this, ratio); markDirtyClient(); }
```

So at **250,000 / 500,000 FE the ratio is 5** (`2,500,000 / 500,000`), **not the 4 the brief
assumed**; 0 FE → 0, full → 10 clamped to 9, no energy block → 0, capacity 0 → 0.

`LogicSupport.setRedstoneState` notifies `getInputSide().getOpposite()` — the display side —
while `getRedstoneOutput` answers only on `getInputSide()`. The port answers on the **display**
face, the same defect fix slice 2 recorded for the power monitor.

The pin's `BlockPart::block_signal` gets only `state` + `pos` + `face` and the docs say *answer
from your own state*, so the ratio must be mirrored into a block-state property (`power`, 0..9)
to be a redstone output; that is the port's one deviation (`notes.md` records it). The mirror is
also the read-side carrier, as the monitor's `lit` is.

## Content

`power_level` is a 4/16 plate (the jar's `power_level_0` model, display on `up`) with the jar's
`power_level.png`, a `facing` (display side, four horizontals — the monitor/ender-monitor
simplification) and a `power` enum 0..9; loot, the `" P "/"rAr"/" R "` recipe (glass panes +
`rftoolsbase:machine_base`, both absent here → crafts nothing), advancement, lang, tab, tags.
The ten `powerlevel_0..9` textures are the renderer's (gap: no renderer in a machines slice).

## Steps

1. `runtime.rs`: `PowerLevel` (`ratio`, `tick`, `observe`, `restored`) — tests first, `todo!()`,
   red log, then the bodies, green.
2. `support.rs`: type + Part, capability read through the monitor's `read_target`/`energy_at`,
   tick, `power` mirror + `update_neighbors`, `block_signal`/`is_signal_source`,
   `state_for_placement`, `/rftoolspower powerlevel <pos> [nonce]` readout.
3. `assemble_content.py`: the `power_level` files, `--check` green.
4. Ladder in a slot: test / clippy / fmt; bump 0.1.5 (manifest + Cargo.toml); two `rm -f
   Cargo.lock` builds `cmp`-identical; `check`; `fits --build 0a875da` and `--build 0b14f8a`;
   `verify-sdk-package.py` 1/1.
5. In game: `launcher-game.sh build` (`Compiling rftoolspower (1 of 1)`), `build-e2e-game.sh`,
   the leg in a slot. New phases: 250,000/500,000 → dust `power=5`; 0 FE → 0; full → 9;
   `SELFTEST_POWERLEVEL=1` inverts the 5 (asserts the 4); a dust on the wrong face stays 0;
   refusals parse; the recipe crafts nothing.
6. `notes.md` (slice section, coverage rows, `Skills:`), `VALIDATION.md`, `CONTENT.md`, evidence.
