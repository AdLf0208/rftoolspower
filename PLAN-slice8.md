# Slice 8 — the blazing agitator (package 0.1.7)

Pin `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` + mixins `e59da909…`. Gap line:
`## Gaps` item 11 — *"the **blazing agitator** (3×3 rod box, the adjacency algorithm, 9 output
slots, the `AgitatorData` locks, 50,000 FE / 100 in / 10 used a tick)"*. Tier **machines**:
a block entity with a server tick, an 18-slot container, an energy buffer and saved locks. No
GUI, no renderer, no item Part beyond the store/locks clamp.

## What the artefact says (read from `1.21_neo` @ `e44463ca`, the jar's own commit)

`BlazingAgitatorAlgorithm.tickBlazingRod`:

```
adjacency = max(1 + Σ d(left,right,top,bottom), 0.01) / 4
  d(out of the 3×3, or empty slot) = -0.03
  d(otherwise)                     = max(-0.03, qualityFactor(neighbour) - qualityFactor(this))
qualityFactor(rod) = min((duration*20/10000 + quality*60000/150000000)/2, 40), 0 without a rod
time     -= adjacency / 5
quality  += adjacency² × 10 × (1 + infuse/10)
duration += adjacency² × (1 + infuse/10)
```

Numbers (single precision, computed from that rule): a lone rod `0.22`; three in a row
`0.2275 / 0.235 / 0.2275`; a full box `0.235 / 0.2425 / 0.25`. The brief's "a rod alone, factor 1"
is wrong — the factor is always ≤ 0.25, and the -0.03 empty-slot penalty is what the brief omits.

`BlazingAgitatorTileEntity`: 9 input + 9 output slots, `slotLimit(1)`, a blaze rod is converted
to a fresh blazing rod, `time > 0` agitates, `time <= 0` moves to the first free output unless the
slot is locked. `tickServer`: enabled + `energy >= 10` → spend 10, agitate. `50,000 / 100 in / 10`.
`isValidBlazingRod`: `minecraft:blaze_rod` or a blazing rod with `steps >= 64`.
Infuser catalysts (read, not ported): redstone 40/0, glowstone dust 10/30, quartz 0/40,
dimensional shard 60/60, nether star 120/120, ghast tear 80/80.

## Tasks

1. `src/runtime.rs`: `RodSlot`, `Agitator { energy, locks }`, `quality_factor`,
   `adjacency_factor`, `move_to_output`, `tick`, `clamp_agitator` + tests. Red first (`todo!()`).
2. `src/support.rs`: declare (type, 18-slot container, 50,000 buffer, item Part, Part), the saved
   state, the tick, the click (global `right_click_block`, one owner), `/rftoolspower agitator`
   and `/rftoolspower agitatelock`, the readout + tests.
3. `tools/assemble_content.py`: blockstate, the jar's slab model (re-pointed at the carried base
   textures), item model/definition, horizon block decl (slab shapes), loot, recipe, advancement,
   tab, tags, lang.
4. `tools/parse_agitator.py` + the adjacency fold (`--fold`), for the e2e's oracle.
5. Ladder, package 0.1.7 twice, `check`, both `fits`, `verify-sdk-package.py`.
6. e2e phases BF–BN; `SELFTEST_AGITATOR=1`; control; `--strict`.
7. `notes.md` (slice section, coverage, `Skills:`), `VALIDATION.md`.

## Assertion (the brief's, corrected)

Three rods in a row, energised from a doctored 5,000 FE store: over Δt game ticks each slot's
quality rises by the fold of `adjacency²×10` (0.5176 / 0.5523 / 0.5176 a tick — **not** the
brief's 10), `time` falls by `adjacency/5`, `duration` rises by `adjacency²`, and the store falls
by exactly `10 × Δt`. The lone-rod phase's `SELFTEST_AGITATOR=1` asserts the brief's 10/tick and
must fail with the observed value named.
