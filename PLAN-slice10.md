# Slice 10 — `cell3` (package 0.1.9) implementation plan

Goal: carry `rftoolspower:cell3` (the last implementable item of gap 9) and prove its tier numbers,
network sum and 4,000 FE-a-side output in game. Class **content**, tier **machines**, MIT.
Pin `0a875da…` / mixins `e59da909…`. Update to an existing upstream entry (ours), version 0.1.9.

## Numbers, read from the artefact (not from cell1/cell2)

`javap -c -p` of `mcjty/rftoolspower/modules/powercell/PowerCellConfig.class` in
`ports/_shared/licence-cache/rftoolspower-1.21-7.0.6.jar`:
`ldc2_w #51 // long 20000000l` → `tier3MaxRF` = **20,000,000 FE**;
`sipush 4000` at `tier3MaxRFPerTick` → **4,000 FE a side a tick**.
`data/rftoolspower/recipe/cell3.json` is `mcjtylib:copy_components` (needs `power_core3` and
`cell2`); `power_core3.json` is a plain `crafting_shaped` needing
`rftoolsbase:dimensionalshard`. Per the cell2 precedent the wrapper recipe is **not** carried; the
plain `power_core3` recipe is, and the leg proves it crafts nothing here.

## Tasks

1. **RED** — add `cell_type_id(Tier)` stub (`todo!`) in `src/support.rs`, used by `on_block_drops`;
   add a test asserting all three tiers' saved block-entity ids. Run `cargo test` in a slot: the
   cell3 assertion must fail with the verbatim `not yet implemented` line; save `red-cell3.log`.
2. **GREEN** — implement `cell_type_id` with a `match` (Three → `rftoolspower:cell3_block_entity`);
   add `CELL3`/`CELL3_TYPE` constants and a third `declare_cell(...)`; add runtime tests pinning
   `rf_per_tick(Three, 1) == 4000` and `rf_per_tick(Three, 2) == 5000` (the 25 % growth).
3. **Content** — extend `tools/assemble_content.py`: tier-3 block/item/models/textures/loot/tags/
   creative tab/lang; carry the jar's plain `power_core3` recipe, advancement, item model,
   texture and `horizon/item` declaration. Regenerate; `assemble_content.py --check` green.
4. **Version + packed docs** — 0.1.9 in `horizon-mod.toml` and `Cargo.toml`; update the packed
   `README.md` and the manifest description **before** the build.
5. **Ladder** (all through `build-slot.sh run --job G11-rftoolspower --port ports/rftoolspower`,
   no `BUILD_LOCAL`): `test`, `clippy`, `fmt`; two `build`s with `rm -f Cargo.lock` + `cmp`;
   `check`; `fits --build 0a875da` (made for) and `fits --build 0b14f8a` (fits);
   `verify-sdk-package.py` 1/1; R9 clean; no local `Block`/`Item` type or variant.
6. **E2E** — remove every stale `native-*` tag carrying this mod from the launcher versions dir;
   `launcher-game.sh build` and `tools/build-e2e-game.sh` (`Compiling rftoolspower (1 of 1)`,
   `native-mods.json` names 0.1.9); add phases BT–BX to `tools/e2e.sh`:
   - BT: place cell3 from its item carrying 5,000 → `tier=3 local=5000/20000000 network=…/20000000 cells=1`;
   - BU: cell1 beside it → `network=5000/20500000 cells=2`; a cell3 one block of air away reads only
     `0/20000000 cells=1` (tier-sum differential);
   - BV: east OUTPUT beside the harness receiver → from the two replies' own `t=`,
     `ΔE_cell == 4000 × Δt` and at rest the receiver gained exactly the cell's loss;
   - BW: the carried `power_core3` recipe with a stone where `dimensionalshard` belongs crafts
     nothing; a `cell3` item is refused as an unknown id when absent;
   - `SELFTEST=cell3` flips BT's capacity (asserts 4,000,000) and exits 1.
   All 26 existing legs stay green; `check-e2e-logs.py rftoolspower-e2e --strict`.
7. **Record** — update `notes.md` (slice, red, transcript, coverage rows, `Skills:` line),
   `VALIDATION.md`, `FINDINGS.md`, `CONTENT.md`; report with both `fits` lines and the delivered sha.

## Write ownership

`ports/rftoolspower/**`, `ports/_shared/evidence/rftoolspower/**`,
`ports/_shared/evidence/rftoolspower-e2e/**`. Everything else read-only.
