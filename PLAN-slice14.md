# Slice 14 — the dimensional cell (plan)

Gap line (`notes.md` §Gaps 11): *"The rest of the mod: the dimensional cell (with its
card-linked networks)"*. Class **content**, tier **machines** (ledger row 405). Shape: block
entities with a buffer, six face modes, and a card linking cells at a distance. No GUI, no
renderer, no new hook — only existing block-entity/energy/component/command APIs.

## Artefact numbers (`1.21_neo` @ `e44463ca`, read first)

`DimensionalCellConfiguration.java`: `rfPerTick=5000`, `rfPerNormalCell=1,000,000`,
`simpleFactor=4`, `advancedFactor=4`, `powercellChargePerTick=30000`.
`DimensionalCellTileEntity.getPowerFactor`: simple 1, normal 4, advanced/creative 16.
Capacity = `rfPerNormalCell × factor / simpleFactor` (`:480`, `:558`);
per-side rate = `(int)(rfPerTick × factor / simpleFactor × (infusedFactor*0.5+1))` (`:364`).

| tier | capacity | per side |
|---|---:|---:|
| simple | 250,000 | 1,250 |
| normal | 1,000,000 | 5,000 |
| advanced / creative | 4,000,000 | 20,000 |

Upstream keeps one `DimensionalCellNetwork.energy` int per channel and sums capacities
(`calculateMaximumEnergy`). This port has no world-data attachment, so the pool is the **sum of
the member cells' own saved `energy` ints** and inserts fill the asked cell first, then the rest —
the same shape the powercell already uses. Recorded as a documented deviation.

## The carrier gate (before the full family)

A new typed item component `rftoolspower:powercard_data` = int network id (`PowerCardData.java`),
declared through `Hooks::component_types`, riding the artefact's own existing item
`rftoolspower:powercell_card` (carried as content). Probe: `/give` the card with
`{id:7}`, read it back with `/rftoolspower card`, click it into a cell, read the cell's `net=7`
from `/rftoolspower dimcell <pos>`. If the component cannot round-trip or bind, stop with
`blocked(dimensional-cell-carrier)` and the probe log. No chat command ever sets the link.

Content: four blocks (`dimensionalcell`, `_simple`, `_advanced`, `_creative`) on the
`iron_block` template with plain-cube models from the jar's `block/dimcell/` textures; the card
item on the `stick` template with its jar texture. Recipes: the card's plain shaped recipe
(vanilla only — craftable and proven); the three cell recipes carry but need the absent
`rftoolsbase:machine_frame` / `infused_diamond` → `blocked(parent-absent)`.

## In-game assertion (fail-capable)

Two **simple** cells more than a block apart, linked by cards with the same id: both readouts
show `stored/capacity` of one pool (`n=2`, capacity 500,000). A coal generator seeded with FE
pushes into cell A's `INPUT` face; the cell's per-side cap is 1,250 < the generator's 2,000, so
two replies' own `t=` values close `Δstored == 1250 × Δt` read at cell B. An unlinked simple
cell reads its own capacity 250,000 (differential). `SELFTEST=dimensionalcell` asserts the
unlinked capacity/rate on the linked pair and ends `EXIT:1`; a `CONTROL=1` leg cannot place the
cell at all (`EXIT:1`). All 38 prior e2e logs stay green under `--strict`.

## Steps

1. Red unit tests for the tier capacities/rates, the card link and the shared pool.
2. `runtime.rs` rules; `support.rs` glue (types, Part, energy capability, container, component,
   click, command readouts, in-memory channel registry rebuilt from saved ids on tick).
3. Content via `assemble_content.py --check` after regeneration.
4. Version 0.1.13; ladder; two `cmp`-identical builds; both `fits`; `verify-sdk-package`.
5. Launcher game with the two-mod set; new e2e phases; PASS/control/selftest; `--strict`.
6. `sdk-test.log` regenerated after the final build; docs and notes updated.
