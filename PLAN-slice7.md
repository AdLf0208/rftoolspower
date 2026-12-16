# Slice 7 — the blazing generator with blazing rods (package 0.1.6)

Gap line (`notes.md` §Gaps, gap 11): *"**The rest of the mod:** the dimensional cell (with its
card-linked networks), and the blazing generator/agitator/infuser with blazing rods, and the power
level's **renderer** …"*. This slice takes **the blazing generator and the blazing rod**; the
agitator and the infuser mutate the rod rather than consume it and are left for the next slice
(stated in the report).

Tier: **machines** — a block entity with a server tick, a four-slot container, an energy buffer and
a block-state mirror. No GUI, no renderer, no item Part.

## Gate (before any code)

The rod's whole mechanic is a **custom item component** (`rftoolspower:blazing_rod_data`
= `{steps, time, quality, duration}`), so the pin must register and read one. Confirmed in
`ports/_shared/sdk/0a875da/`:

- `Hooks::component_types(&self, cx, event: &mut ComponentTypesEvent<'_>)` — `event.types:
  &mut Vec<String>` (`surface.json` `hook:component_types`, `type:ComponentTypesEvent`).
- `ItemStack::components() -> Option<&item::item_stack::Components>` and
  `Components::as_nbt() -> &Compound`; `ItemStack::set_components(Compound)`.
- The typed route this port uses: `mod_api::Component` (`type Value; id; decode; encode`) with
  `ItemStack::get(&C)` / `set(&C, value)` / `remove(&C)` — the shape `ports/ironjetpacks` ships.
- `horizon_client::game::mods::register_components` feeds the registered names to
  `horizon_protocol::item::custom::install`, and `ports/mekanismcovers` proves in game that a
  `/give` carrying a mod component lands in the stack's patch (`ctl inventory` shows it).

Verdict: **supported**; the leg's phase AX proves register + read in game (a given rod carrying
the component is read back, and the generator consumes the same value).

## What is ported (upstream `BlazingGeneratorTileEntity`, `BlazingRod`, `BlazingRodData`)

| rule | upstream | port |
|---|---|---|
| four rod slots, one item each, rods only | `BUFFER_SIZE = 4`, `slotLimit(1)`, `match(BLAZING_ROD)` | 4-slot `ModContainer`, click fills the first empty slot |
| rod data | `BlazingRodData(steps, time, quality, duration)`; default `(64, 1200, 60000, 20)` | same, read/written as the mod component `rftoolspower:blazing_rod_data` |
| a slot's ceiling | `rfPerTickMax = (int)(quality/1000 * (1 + infusedFactor*0.1))`, factor 0 here | `(quality / 1000) as i32` |
| the ramp | `rft += (max - rft)/150 + 0.01` up; `(max - rft)/30` down; clamp | same, in `f32` |
| FE a tick | `total += (int) rft` per slot; `produceEnergy(total)` | same |
| the burn | `ticks--` while enabled; at 0: `ticks=0, max=0`, slot cleared | same; the rod's `duration` is written back each tick |
| `working` | `totalRfGenerated > 0`, mirrored into the block state | same |
| buffer | 1,000,000 FE, `GenericEnergyStorage(false, max, 0)`: no insert, `extractEnergy` 0 | capability read-only (like the endergenic) |
| the push | `handleSendingEnergy`, 20,000 FE a tick a neighbour, no reserve | same |
| the block | `facing` (6-way `FACING`) + `working`, idle/busy front models | same, 12 variants |

Brief corrections to measure, not assume: a 400-tick rod never reaches the 60 FE/t steady state
(the ramp needs ~556 ticks from 0), so (b) is proven on a long rod; and after the rod is spent
`working` stays true while `rft` decays `/30` a tick, so (d)'s `working=false` lands ~120 ticks
after the slot empties.

## Steps

1. `runtime.rs`: `Rod`, `BlazingSlot`, `Blazing` + tests (red first, `todo!()`).
2. `support.rs`: the component, the container, the buffer, saved state, the tick, the click, the
   readout line, `/rftoolspower blazing <pos> [nonce]`, the Part, `declare`, `component_types`.
3. Content: block + item json, blockstate (12 variants), the two block models, the rod model, the
   textures (jar), lang, loot, recipe, advancement, mineable/needs-iron tags, creative tab.
4. `tools/parse_blazing.py`; e2e phases AX..BE + `SELFTEST_BLAZING=1`.
5. Version 0.1.6, two `rm -f Cargo.lock` builds (`cmp`-identical), `check`, two `fits`,
   `verify-sdk-package.py`, three legs, `check-e2e-logs.py --strict`.
6. `notes.md` (slice, gaps, coverage, `Skills:`), `VALIDATION.md`, `README.md`.
