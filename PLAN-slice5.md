# Slice 5 — the ender monitor (phase 2 of the endergenic family), package 0.1.4

**Gap line:** `notes.md` gap 10 — *"Still open in this family: the **ender monitor**
(`EnderMonitorTileEntity`: three modes — `MODE_LOSTPEARL`/`MODE_PEARLFIRED`/`MODE_PEARLARRIVED` —
where `fireFromEndergenic` sets `needpulse` when the mode it watches just happened and the tick puts
**15** on its redstone output for that one tick, plus the `fireMonitors` notice the generator owes
its neighbours)"*. Tier stays **machines**: one block entity with a server tick, saved state, a block
state mirror and a redstone output. No GUI, no renderer, no item carrier.

**Upstream read** (`McJtyMods/RFToolsPower` `1.21_neo` @ `e44463c`, McJtyLib `1.21_neo` @
`c40223b`): `blocks/EnderMonitorTileEntity.java`, `data/EnderMonitorMode.java`,
`data/EnderMonitorData.java`, `EndergenicModule.java` (default mode, recipe, loot),
`EndergenicTileEntity.fireMonitors/discardPearl/firePearl/firePearlFromInjector/receivePearl`,
`LogicSupport.setRedstoneState/getRedstoneOutput`.

## Design decisions

1. **Block.** `rftoolspower:ender_monitor`, `minecraft:iron_block` template + `facing`
   (north/south/east/west) + `lit` (boolean), default `facing=north, lit=false`; a thin plate
   (`shapes`/`collision_shapes` 4/16 on the side away from the display); the jar's own
   `ender_monitor_0` model with the jar blockstate's rotation for the display direction, and the
   jar's texture. `facing` is the **display** side (upstream's `logic_facing` first component); the
   generator it watches is behind it (upstream's `getInputSide()`).
2. **Mode** (upstream's `EnderMonitorData` + `EnderMonitorMode`): saved as upstream's own
   serialised name (`MODE_LOSTPEARL`/`MODE_PEARLFIRED`/`MODE_PEARLARRIVED`), default
   `MODE_LOSTPEARL` (`AttachmentType.builder(() -> new EnderMonitorData(MODE_LOSTPEARL))`). The
   GUI's mode picker is the harness stand-in `/rftoolspower endermonitor <pos> <lost|fired|arrived>`.
3. **`needpulse`** (upstream's saved boolean): `fireFromEndergenic(mode)` sets it only when the mode
   it watches matches. The tick spends it: **15** on the display face for that one tick, 0 after,
   `needpulse=false`. Upstream answers `getRedstoneOutput` on the input side while
   `setRedstoneState` notifies the opposite side; the port follows slice 2's ruling (answer and
   notify on the **display** face) — the same upstream defect, the same fix, recorded in notes.
4. **`lit`** is the port's mirror of that one-tick output (upstream has no such state; slice 2's
   monitor mirrors its alarm the same way). It is the state the e2e samples per tick.
5. **`fireMonitors`**: after each event the generator walks its six neighbours and calls the monitor
   whose display faces away from it (`facing == direction_to_monitor`, upstream's
   `inputSide == dir.getOpposite()`): `discardPearl` → lost, `firePearl`/`firePearlFromInjector`
   (a real launch) → fired, `receivePearl` → arrived (and a miss also fires lost, upstream's order).
6. **Readout counters** `pulses`/`last` are the port's readout of events the block already
   experiences (the generator's `launched`/`dropped` precedent), needed because a one-tick output
   is not a stable thing to read.
7. **Not carried:** the mode on the broken monitor's item (upstream's loot copies only
   `item_energy`/`item_inventory`), the GUI, TOP/Jade.

## Tasks

1. Runtime red: `MonitorMode` (+ parse/name), `EnderMonitor` (`notice`, `tick`, `restored`), tests
   for the default mode, the mode gate, the one-tick output, and the doctored save.
2. Support: saved-state read/write, `fire_monitors`, the generator's five call sites, the monitor
   tick + `lit` mirror, `block_signal`/`is_signal_source`, placement, the readout line, the
   `endermonitor` command.
3. Content: `tools/assemble_content.py` writes the blockstate/models/texture/item/declaration/
   loot/recipe/advancement/lang/tab/tag rows; `--check` clean.
4. Ladder: test → clippy → fmt → build ×2 (cmp) → check → both `fits` → `verify-sdk-package`.
5. In game (phases AN–AS): place the monitor from its item against the destination, set its mode by
   command, fire one pearl, sample `lit` per tick (exactly one true, then false) plus the output
   proof; the `lost`-mode differential; the `fired` and lost-event monitors; the refusals; the mode
   and counters across save + relaunch; the recipe blocked on `rftoolsbase:machine_base`.
   `SELFTEST_ENDERMON=1` inverts the one-tick leg.
6. Record: `notes.md` (slice section, red→green, transcript, coverage rows, `Skills:`),
   `VALIDATION.md`, artifact table.

## Global constraints

- Pin `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` / mixins `e59da909…`; `api = "0.2"`; version
  **0.1.4** in `horizon-mod.toml` *and* `Cargo.toml`.
- Every build/test through `ports/tools/build-slot.sh` (blocking), `CARGO_INCREMENTAL=0`, no
  `--target-dir`, no private slot dir.
- `sdk-test.log` regenerated for 0.1.4 (the gate reads it).
- One write owner: `ports/rftoolspower/**` + its two evidence dirs.
