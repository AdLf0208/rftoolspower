# rftoolspower — slice 1 plan (the coal generator)

**Spec:** `var/wave-1121/brief-rftoolspower.md`. The "gap list in `notes.md`" the brief assumes does
not exist: `ports/rftoolspower/` was absent and the ledger row said `pending` (no port at all), so
there is no *next* slice — this is the **first** slice, and it is chosen from the jar's own inventory
(`rftoolspower-1.21-7.0.6.jar`) and the upstream repository, exactly as `refinedtypes` (§0ak) and
`rftoolsbuilder` (wave 5) were dispatched. Recorded as a finding in the report and in `notes.md`.

**Class / tier:** `content` / `machines` (ledger row 405, `atm10-sources.csv` 405). Approach from
`horizon/docs/modpacks.md` §Tiers + §6 ("a fixture world with the machine, its inputs and power: the
output, energy and progress per tick over N ticks; NBT after save and load").

**Families in the jar** (from `unzip -l` + the upstream sources): the coal generator; the powercell
network (`cell1/2/3`, side modes, wrench); the power monitor and power level; the dimensional cell;
the endergenic generator with the pearl injector and the ender monitor; the blazing generator,
agitator and infuser with blazing rods. Slice 1 takes **one**: the coal generator.

**Why the coal generator, and not the powercell or the endergenic generator**

- It is the mod's entry point (the first machine a player crafts) and the only family whose whole
  loop closes inside one block: fuel in → burn ticks → FE in the buffer → `lit` state → the item
  carries the store. No second block, no GUI, no renderer.
- The powercell needs the **smartwrench** (`PowerCellBlock.wrenchUse` → `PowerCellTileEntity.toggleMode`)
  and its default side mode is `NONE`, so a fresh cell accepts nothing; `rftoolsbase:smartwrench` is
  not carried by the `rftoolsbase` port (`notes.md` gap 12), so the cell's own mechanics are
  `blocked(smartwrench-not-carried)`. The endergenic generator needs the pearl injector, the ender
  monitor and a timing loop; the blazing family needs three machines and a player item. Both are
  later slices.
- The boiler's every number is in the jar's config class: 60 FE/t, 600 ticks a coal, 500,000 FE,
  2,000 FE/t out, 1,000 FE/t into a charge item.

**Files**

| File | Responsibility |
|---|---|
| `src/runtime.rs` | the pure rules (fuel, burn, energy, clamps, restore) + their tests — no `mod_api` types |
| `src/support.rs` | the glue: `Registrar` declarations, the tick, the block-state mirror, the click, the drop, the command |
| `src/lib.rs` | the one `impl Hooks` and the two Parts |
| `tools/assemble_content.py` | builds `assets/` + `data/` from the two jars, `--check` re-derives |
| `tools/e2e.sh` | the in-game leg (phases A–M), `SELFTEST`/`CONTROL` legs |
| `tools/parse_info.py` | parses `/rftoolspower info` for the e2e |

**Tasks (TDD order)**

1. Red: `runtime.rs`'s six rules stubbed `todo!()` behind their tests; capture the failure lines.
2. Green: implement; `cargo test` green; clippy and fmt clean.
3. Content: the assembler emits the blockstate (12 variants, verbatim), the cube models (base
   textures re-pointed into this namespace, as `rftoolsutility` did), the item definition, the
   26.3-form recipe, the loot table (the mcjtylib `copy_components` function dropped), the
   advancement, the tags, the creative tab and the lang.
4. Glue: a `BlockEntityPart` on `coalgenerator` (tick, `lit` mirror), an insert-only fuel slot
   every face reaches, the buffer declared through `Registrar::block_energy`, the click that inserts
   one fuel item, `block_drops` carrying the store as `minecraft:block_entity_data`, the item Part
   that clamps a doctored store, and `/rftoolspower info`.
5. Ladder: `cargo test`, clippy, fmt, two `cmp`-identical builds (`rm -f Cargo.lock` before each),
   `check`, `fits --build 0a875da` and `fits --build 0b14f8a`, `verify-sdk-package.py`.
6. In game: `PASS` + `EXIT:0`, a `SELFTEST=1` leg at `EXIT:1`, a control leg (unmodded Nightly) at
   `EXIT:1`, `check-e2e-logs.py --strict`.
7. Record: `notes.md` (slice, red→green, transcript, coverage rows, `Skills:` line), `VALIDATION.md`,
   `FINDINGS.md`, `CONTENT.md`.

**Out of scope (recorded in `notes.md`'s gap list, not invented):** the FE push into a neighbour
(`handleSendingEnergy`), the charge-item slot, the infusable upgrade factor, the GUI and its redstone
mode, the comparator output, the lit variant's glow layer, and the powercell/monitor/dimensional
cell/endergenic/blazing families.
