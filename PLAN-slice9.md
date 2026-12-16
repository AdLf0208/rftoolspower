# Slice 9 — the blazing infuser (0.1.7 → 0.1.8)

Gap line: `notes.md` §Gaps item 11 — *"Still open in this family: … the **blazing infuser** (3 slots,
the six catalysts, the 10-tick counter, 50,000 FE / 100 in / 10 used a tick)"*.

Tier: **machines** (ledger row 405) — one block entity, a three-slot container, a buffer and a saved
`steps`-consumer; it reuses the rod component, `slotLimit(1)`, `clamp_placed_energy`, the
`right_click_block` owner and the readout pattern of 0.1.7.

## Read from the artefact (MIT source, `1.21_neo` @ `e44463c`, `BlazingInfuserTileEntity.java`)

- `counter = 10`; every tick `counter--`; the operation happens when `counter < 0`, then
  `counter = 10` → **first operation on the 11th tick, then every 11**. "10" is the field, not the
  period.
- The run: `steps--`, write steps back, `extractItem(catalyst, 1)`, then
  `quality += quality * f / (100 * 64)` and `duration += duration * f / (100 * 64)`.
  Nether star `f = 120` on a 60,000-quality rod is **+1,125** (not the brief's +112.5 — factor 10).
- `INFUSER_USE_PER_TICK` = 10 is spent **per run**, not per tick; capacity 50,000, insert cap 100.
- A rod with `steps <= 0` in the input slot is moved to the output at a counter tick without a
  catalyst or energy; the same after the last infusion. A busy output keeps it in place.
- Catalyst table: redstone (40,0), glowstone dust (10,30), quartz (0,40),
  `rftoolsbase:dimensionalshard` (60,60), nether star (120,120), ghast tear (80,80).
- Block: `strength(2.0).sound(METAL)`, `orientedBlock` + `frontBasedModel` → six-way `facing`;
  recipe `"iXi"/"sFs"/"iXi"` (`#c:rods/blaze`, `rftoolsbase:machine_frame`,
  `rftoolsbase:dimensionalshard` — a parent item, so the recipe is blocked exactly like the
  agitator's); loot = plain `copy_name` (the store travels through `block_entity_data`).

## Tasks

1. `runtime.rs` — `Catalyst`, `Infuser`, `Infusion`, the six constants, `clamp_infuser`; twelve unit
   tests written first and watched red (`red-infuser.log`).
2. `support.rs` — declaration (type, 3-slot container, 50,000/100/0 buffer), saved state
   (`energy`, `counter`), tick, readout line, click (global `right_click_block` owner), command
   `infuser`, `ItemPart` clamp, drop payload; support unit tests.
3. Content — `assemble_content.py` gains the infuser (blockstate/model/texture/item/loot/recipe/
   advancement/lang/tab/tags); `--check` green.
4. Version 0.1.8 in `horizon-mod.toml` + `Cargo.toml`; README.
5. `tools/parse_infuser.py`; e2e phases BO–BS; `SELFTEST_INFUSER=1` asserts the old "10 ticks a
   run" and fails with the observed count.
6. Ladder: test, clippy, fmt, two `cmp`-identical builds, check, both `fits`, `verify-sdk-package.py`
   1/1. Then launcher build + two-mod e2e build + the leg, the selftest, the control leg,
   `check-e2e-logs.py --strict`.
7. `notes.md` (slice section, coverage rows, skills line, artifact) and `VALIDATION.md`.

## In-game assertions

- BO: fresh infuser, 5,000 FE, rod clicked in, **no catalyst** → over ≥22 ticks nothing moves
  (steps 64, quality 60,000, duration 20) — the differential.
- BP: one **nether star** clicked in → over a window, exactly **one** run: steps 63,
  quality +1,125, duration +0.375, store −10, catalyst slot empty; the two reply `counter`s and
  `t`s satisfy `11 × runs == Δt + (c0 − c1)` (the 11-tick period, phase-solved).
- BQ: **redstone** → quality +375, duration **unchanged** (the per-catalyst differential).
- BR: a hopper over the catalyst slot → several runs; `steps` falls by exactly the number of runs,
  the store by 10 each, the hopper's stars by the same count.
- BS: refusals parse (`No RFTools Power blazing infuser there.`, `... is not a blazing rod or a
  catalyst`), a stone is refused and no block is placed, the carried recipe crafts nothing without
  the parent.
- SELFTEST_INFUSER=1: asserts 10 ticks a run (`runs == Δt / 10`) and fails naming the observed
  period.
