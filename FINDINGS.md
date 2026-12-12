# RFTools Power — upstream behaviour extracted (slices 1–7)

Analysis only. Repository `https://github.com/McJtyMods/RFToolsPower`, branch `1.21_neo`, commit
**`e44463cacddb85155839373b42d39bc705d618c0`** (2026-06-16, `version=1.21-7.0.6`) — the exact
version of the ATM10 jar `rftoolspower-1.21-7.0.6.jar`. McJtyLib (the library the machine's base
class and redstone mode live in): branch `1.21_neo`, commit
**`ef393e608eebc188a6e1decbf110506a55cc0725`**. Both shallow clones were deleted after this file
was written. No Java was copied or translated; no jar was decompiled.

## Files read

| File | What it gave |
|---|---|
| `modules/generator/blocks/CoalGeneratorTileEntity.java` | the tick order, the fuels, the burn, the buffer, the slot layout, the `LIT` state, the loot components |
| `modules/generator/CoalGeneratorConfig.java` | 60 FE/t, 600 ticks/coal, 500,000 FE, 2,000 FE/t out, 1,000 FE/t into a charge item |
| `modules/generator/CoalGeneratorModule.java` | the recipe (`"cTc"/"cFc"/"cTc"`), the advancement, the block item properties |
| `modules/generator/data/CoalGeneratorData.java` | the saved state is one int (`burning`) |
| `modules/powercell/blocks/PowerCellTileEntity.java`, `PowerCellBlock.java`, `PowerCellConfig.java`, `data/{Tier,SideType,PowerCellNetwork}.java` | the next family: 500,000 / 4,000,000 / 20,000,000 FE by tier, 250 / 1,000 / 4,000 FE a tick a side, `rfPerTickScale` 0.25, six side modes defaulting to `NONE`, the wrench toggle, the same-tier adjacency network |
| `modules/monitor/…`, `modules/dimensionalcell/…`, `modules/endergenic/…`, `modules/blazing/…` | the remaining families, checked only to rank them |
| `mcjtylib/tileentity/GenericTileEntity.java`, `TickingTileEntity.java`, `varia/RedstoneMode.java`, `setup/Registration.java` | `isMachineEnabled()`, the `REDSTONE_IGNORED` default, `needsRedstoneMode()` |

## Behaviour, in the order the tick runs it

1. `markDirtyQuick()`; charge the item in slot 1; push energy to neighbours (`handleSendingEnergy`);
   return early when `!isMachineEnabled()`.
2. `handlePowerGeneration()`:
   - `burning > 0` → `burning--`, `energyStorage.produceEnergy(rfPerTick)`;
   - else, fuel in slot 0 → take one item, `burning = TICKSPERCOAL` (`×9` for a coal block), then
     `+= burning * infusedFactor / 2`.
   - `LIT` = `isWorking()` = `burning > 0 && isMachineEnabled()`.
3. `rfPerTick` = `RFPERTICK * (1 + infusedFactor)`; the store clamps at `MAXENERGY` (`produceEnergy`
   is a `GenericEnergyStorage` with `maxReceive = 0`).

Facts this slice reuses verbatim: the fuels are the three **items** (`Items.COAL`,
`Items.CHARCOAL`, `Items.COAL_BLOCK`), not the `minecraft:coals` tag; fuel is taken only when
nothing is burning, and the buffer's fullness is not consulted (a full generator still eats coal);
the store survives a break through the loot table's `copy_components` (`mcjtylib:item_energy`,
`mcjtylib:item_inventory`, `mcjtylib:infusable`), which this port expresses as the vanilla
`minecraft:block_entity_data` component.

## Slice 2: the power monitor and `handleSendingEnergy` (read for the same commits)

| File | What it gave |
|---|---|
| `modules/monitor/blocks/PowerMonitorTileEntity.java` | the 20-tick counter; the `LEVEL` property (0–5); `getFacing(...).getInputSide()`; the energy read through `EnergyTools`; `ratio = 1 + stored * 5 / maxEnergy` clamped 1..5; `percentage = stored * 100 / maxEnergy` and the alarm inside `[minimum, maximum]`; `setInvalid()` (level 0, redstone 0); `support.setRedstoneState(this, 15/0)`; the item component `ITEM_POWER_MONITOR_DATA` |
| `modules/monitor/data/PowerMonitorData.java` | the saved trio `rflevel`, `minimum`, `maximum` (minimum/maximum are bytes; the module's default is `0, 0`) |
| `modules/monitor/MonitorModule.java` | the recipe (`" P "`, `"rAr"`, `" R "` with McJtyLib's default `r` = redstone, `R` = redstone block) and the six level textures |
| `mcjtylib/.../LogicSupport.java` | `getRedstoneOutput` answers only on `getInputSide()`, while `setRedstoneState` notifies `getInputSide().getOpposite()` — the disagreement the port resolves towards the display face (see `notes.md`, "Upstream defect fixed") |
| `mcjtylib/.../LogicSlabBlock.java`, `varia/LogicFacing.java` | the logic slab's 24-way placement and the input side; the port uses a full cube with a four-way display front (a recorded simplification) |
| `modules/generator/blocks/CoalGeneratorTileEntity.java` (`tickServer`, `handleSendingEnergy`) + `mcjtylib/.../EnergyTools.java` | the push: for each of six directions, `min(SENDPERTICK, stored)` into the neighbour's energy handler on the face toward the generator, the store consumed by what was received; per neighbour, not shared; before generation |
| `modules/monitor/blocks/PowerLevelTileEntity.java` | the sibling display (ratio 0..9 straight to redstone); **not** ported, left in gap 10 |

## Family inventory (the rest of the mod)

From `unzip -l` of the jar plus the module classes: coal generator; powercell `cell1/2/3` with the
side-mode network and the powercell card; power monitor and power level; dimensional cell
(simple/normal/advanced/creative) with card-linked networks; endergenic generator, pearl injector and
ender monitor; blazing generator, agitator and infuser with blazing rods.

## Slice 3: the powercell (read for the same commits)

Files read (`1.21_neo`, `e44463c`):

| File | What it gave |
|---|---|
| `modules/powercell/blocks/PowerCellTileEntity.java` | the tier's capacity/per-side numbers, the six `modes` (fresh all `NONE`), `toggleMode`'s NONE→INPUT→OUTPUT cycle, `saveClientDataToNBT`'s six-digit `mode` string, `receiveEnergyFacing`'s mode test and `Math.min(maxReceive, getRfPerTickReal())` cap, `receiveEnergyLocal`, `sendOutEnergy`/`extractEnergyFromNetwork` (local first, skip other powercells), `SidedHandler` (extract 0), `NullHandler` (no side, takes nothing), the network walk `buildNetwork`, `redistributeNetwork` (per tier *within* one network) and `isValid`'s `networkMax` |
| `modules/powercell/blocks/PowerCellBlock.java` | `wrenchUse → toggleMode(side)`; `getStateForPlacement`/`updateShape`'s `UPPER`/`LOWER` (model connection); `getComponentsToPreserve` = `ITEM_ENERGY`; `setPlacedBy` restores the item's energy and forces a network rebuild |
| `modules/powercell/PowerCellConfig.java` | 500,000 / 4,000,000 / 20,000,000 FE; 250 / 1,000 / 4,000 a side a tick; `rfPerTickScale` 0.25; `networkMax` 729 |
| `modules/powercell/data/{Tier,SideType,PowerCellNetwork}.java` | the tier order and block ids; `SideType` ordinals (NONE 0, OUTPUT 1, INPUT 2); the network's cached energy/capacity and its positions set |
| `modules/powercell/PowerCellModule.java` | cell1/2/3 registration; the cell1 recipe (`"rKr"/"KFK"/"rKr"` with a machine frame and `power_core1`); cell2/3's `copy_components` recipes; the three power-core recipes; `ironPickaxeTags()` |

**The load-bearing finding, against the brief:** the network is **not** same-tier.
`buildNetwork` recurses into every adjacent `PowerCellTileEntity` with no tier test, and
`redistributeNetwork` iterates all three tiers inside one network — so a cell1 and a cell2 side by
side share one store and one summed capacity (4,500,000), and only the *rates* are per cell. The
port implements the artefact; the leg proves adjacency, not tier, decides membership.

The other finding: **the per-side cap is the receive limit**. A 2,000-a-tick neighbour fills a lone
tier-1 cell at 250 a tick, not 2,000; a tier-2 cell at 1,000. The port's leg asserts exactly
`ΔE == 250 × Δt` and the matching loss on the generator.

Recorded simplification: upstream's `PowerCellBlock` declares `upper`/`lower` states for connected
models, but its own `blockstates/cell1.json` has only the `""` variant (a state/model mismatch); the
port draws one plain cube and declares no extra states.

## Slice 4: the endergenic generator and the pearl injector (read for the same commits)

Files read (`1.21_neo`, `e44463c`), plus McJtyLib `1.21_neo` `ef393e6`:

| File | What it gave |
|---|---|
| `modules/endergenic/blocks/EndergenicTileEntity.java` | the tick order (`handlePearls` → `handleSendingEnergy` → the loss chance → the pulse → idle/holding/charging); the charging modes (1…15, idle at 16); the `CHARGE_IDLE`/`CHARGE_HOLDING` sentinels; the `rfPerHit` table; `receivePearl`'s three branches and the age bonus; `firePearl`/`firePearlFromInjector`; `discardPearl` and its four reasons; the 500-a-tick hold with the infusable factor; `handleSendingEnergy` over `energy - ENDERGENIC_KEEPRF`; `calculateDistance`; the saved fields (`charging`, `age`, `dest`, `distance`, `prevIn`, `pearls`, `energy`); the loot's `item_energy` copy; the wrench's link and the "maximum 4" refusal |
| `modules/endergenic/blocks/PearlInjectorTileEntity.java` | the 9×2 pearl buffer (`BUFFER_SIZE`), `itemValid(match(ENDER_PEARL))`, the rising-edge `injectPearl` (take the pearl, then fire unless the generator is holding), `findEndergenicTileEntity` (behind the front, else UP) |
| `modules/endergenic/data/EndergenicPearl.java` | the flight: `ticksLeft--`, arrive at `<= 0`, deliver to the destination's `receivePearl(age)` |
| `modules/endergenic/EndergenicConfiguration.java` | 5,000,000 FE; `chanceLost` 5; 500 a tick to hold; `endergenicKeepRf` 2,000; 20,000 a tick out; `powergenFactor` 2.0 |
| `modules/endergenic/EndergenicModule.java` | the two recipes (`"dod"/"ZFZ"/"dod"` and `" C "/"rFr"/" H "`), the block properties, the ender monitor and its `EnderMonitorData`/`EnderMonitorMode` (phase 2) |
| `mcjtylib/.../GenericTileEntity.java`, `blocks/BaseBlock.java` | `checkRedstone` = `world.getBestNeighborSignal(pos)` on a neighbour change and on placement; `powerLevel` saved as a byte; `RotationType.ROTATION`'s `getStateForPlacement` uses `OrientationTools.getFacingFromEntity` |
| `modules/endergenic/blocks/EnderMonitorTileEntity.java`, `data/EnderMonitorMode.java` | the phase-2 family: three modes (`MODE_LOSTPEARL`, `MODE_PEARLFIRED`, `MODE_PEARLARRIVED`); `fireFromEndergenic` sets `needpulse` only when the mode it watches matches; the tick puts **15** on the redstone output for that one tick (`support.setRedstoneState`); rank 2; saved `rs`/`needPulse`; the mode rides on the item's own component |
| `modules/endergenic/client/GuiEndergenic.java`, `EndergenicRenderer.java` | what the GUI and the renderer show (a gap: no GUI, no renderer in this slice) |

**The load-bearing finding:** the *power* of a pearl is not a constant — it is the arrival **mode**
looked up in a 16-entry table, so the mechanic is the timing window. A pearl that arrives at mode 1
pays 200 FE and one at mode 10 pays 25,600; the window closes at mode 16, and an arrival while idle
loses the pearl. The port therefore asserts `gained == rfPerHit[arrived] × 2` against the mode the
readout reports, instead of a fixed amount.

Second finding: the endergenic's buffer **answers** the energy capability but refuses insert and
extract — it gives FE out only through its own tick's push, `energy - 2,000` a tick, capped at
20,000. The 2,000 reserve is what a held pearl lives on, and the leg proves exactly it (100,000 in,
2,000 left, 98,000 in the receiver).

## Slice 7: the blazing generator and its rod (read for the same commits)

Files read (`1.21_neo`, `e44463c`):

| File | What it gave |
|---|---|
| `modules/blazing/blocks/BlazingGeneratorTileEntity.java` | four rod slots (`BUFFER_SIZE = 4`, `slotLimit(1)`, `match(BLAZING_ROD)`); `updateSlot`'s ceiling `(int)(quality/1000 × (1 + infusedFactor×0.1))` and burn `(int)duration`; `handlePowerGeneration`'s ramp (`rft += (max−rft)/150 + 0.01` up, `(max−rft)/30` down, both clamped), `total += (int)rft`, `produceEnergy(total)`, the `WORKING` mirror of `total > 0`, and the burn (`ticks--` while enabled; at 0 the slot is emptied and the ceiling zeroed; else `setPowerDuration(stack, ticks)`); `handleSendingEnergy` with `GENERATOR_SENDPERTICK`; the saved keys `rftMax{i}`, `rft{i}`, `ticks{i}` |
| `modules/blazing/BlazingConfiguration.java` | 1,000,000 FE (`blazingGeneratorMaxPower`), 20,000 FE a tick a neighbour (`blazingGeneratorSendPerTick`); the agitator's and infuser's numbers (not carried this slice) |
| `modules/blazing/items/BlazingRod.java` | `MAXTIME = 20 × 30` (600), `START_QUALITY = 60000`, `START_DURATION = 20`, `MAX_INFUSION_STEPS = 64`; `getRfPerTick = (int)(quality/1000)`; `getTotalTicks = (int)duration`; every accessor is `getOrDefault(ITEM_BLAZING_ROD_DATA, DEFAULT)` |
| `modules/blazing/items/BlazingRodStack.java` | the rod behind the `IBlazingRod` interface the agitator algorithm mutates |
| `modules/blazing/data/BlazingRodData.java` | the record `(steps: int, time: float, quality: float, duration: float)`, its codec and its `DEFAULT` |
| `modules/blazing/BlazingModule.java` | the registrations, the two component types (`blazing_rod_data`, `agitator_data`), the block LootConfig (`standardLoot(ITEM_INFUSABLE)`), and the three recipes (`"XXX"/"GFG"/"iii"`, `"XYX"/"RFR"/"XYX"`, `"iXi"/"sFs"/"iXi"`) |
| `modules/blazing/blocks/BlazingAgitatorTileEntity.java`, `logic/BlazingAgitatorAlgorithm.java`, `data/AgitatorData.java`, `logic/TestAgitator.java` | **ported in slice 8**: the 3×3 rod box (nine inputs, nine outputs, `slotLimit(1)`), `isValidBlazingRod` (a blaze rod, or a blazing rod with `steps >= 64`), the blaze-rod conversion, `calculateQualityFactor`/`calculateQualityFactorDiff`/`calculateAdjacencyFactor` (the −0.03 empty/out-of-box penalty, the ¼, the unreachable 0.01 floor), `tickBlazingRod`'s three writes, `moveToOutput` and the `AgitatorData` locks; `TestAgitator` is upstream's own oracle for the algorithm (it dumps quality/duration per phase, and it is why the port's numbers can be cross-checked by hand) |
| `modules/blazing/blocks/BlazingInfuserTileEntity.java` | **ported in slice 9**: three slots (input/output/catalyst, one item each), `getCatalystImprovement` (redstone 40/0, glowstone dust 10/30, quartz 0/40, dimensional shard 60/60, nether star 120/120, ghast tear 80/80, as percentages of a whole stack: `× f/(100 × 64)`), one catalyst a run, `INFUSER_USE_PER_TICK` 10 FE per **run** and its `counter` (10 at first, reset after going below 0, so the first run is on the 11th tick and then every 11); the finished rod's move to the output slot (at `steps <= 0`, also without a catalyst or energy) |
| `mcjtylib/setup/DefaultModSetup.java` | `defaultProperties()` is `new Item.Properties()` — the rod stacks to 64 and is not fuel |
| `mcjtylib/tileentity/GenericEnergyStorage.java` | `extractEnergy` always answers 0: no buffer of the mod's is pullable, the machine pushes on its own tick |

Two facts this slice measured against the artefact rather than the brief:

- **The 400-tick rod never reaches its ceiling.** The climb is a 1/150th of the gap plus 0.01 a
  tick; from rest it needs **556 ticks** to clamp at 60 (computed from the rule and confirmed in
  game: `rft=60.000000` first read at t+556). A 400-tick rod is spent at `rft ≈ 57.8`, so
  `Δenergy == 60 × Δt` is a property of a generator whose rod outlives the ramp, not of the
  400-tick rod. The leg proves the ramp on the 400-tick rod and the 60-a-tick steady state on a
  5,000-tick one.
- **`working` outlives the rod.** A spent slot's ceiling drops to 0 but its rate decays
  `(0 − rft)/30` a tick, and `total` keeps adding `(int)rft`, so `working` stays true for ~120
  ticks after the 400th; the store stops rising only then. The leg asserts the empty slot at the
  400th tick and the fall of `working` after the decay, not an instant one.

## Slice 10: the third tier, read from the jar's own config class

No source clone was needed for this slice: the numbers were read directly from the installed jar
(`rftoolspower-1.21-7.0.6.jar`) with `javap -c -p` on
`mcjty/rftoolspower/modules/powercell/PowerCellConfig.class`:

- `ldc2_w #51 // long 20000000l` immediately before `putstatic … TIER3_MAXRF` at the comment
  `Maximum RF a single tier3 cell can hold` → **tier3MaxRF = 20,000,000 FE**;
- `sipush 4000` immediately before `putstatic … TIER3_RFPERTICK` at the comment
  `Maximum RF/tick per side for a tier3 cell` → **tier3MaxRFPerTick = 4,000 FE a side a tick**.

The constant-pool longs for the other two capacities (`500000`, `4000000`) are present in the same
class, so the three tiers are read on one footing. The recipe shapes came from the jar's JSON:
`data/rftoolspower/recipe/cell3.json` is a `mcjtylib:copy_components` wrapper with an inner
`"rKr"/"KPK"/"rKr"` pattern (`K` = `power_core3`, `P` = `cell2`), and `power_core3.json` is a plain
`crafting_shaped` `"sds"/"rRr"/"ses"` where `s` = `rftoolsbase:dimensionalshard`. The wrapper is not
carried (it could never craft here); the plain core recipe is, with the leg proving it crafts
nothing without the parent. The tier-3 runtime itself needed no new logic — `Tier::Three` and the
generic capacity/per-side/network functions were already written in slice 3; what was missing was
the carried block/item, the third `declare_cell` registration and the per-tier drop type id.

## Slice 12: the infusable upgrade factor (read at the same commits)

Files read in the upstream `1.21_neo` checkout @ `e44463ca` and McJtyLib @ `ef393e6`:

| File | What it gave |
|---|---|
| `modules/generator/blocks/CoalGeneratorTileEntity.java` (`handlePowerGeneration`, `getRfPerTick`, `applyImplicitComponents`) | the two rules: `burning += (int)(burning * factor / 2.0f)` on the fuel-load branch (after the coal-block `×9`), and `long rf = 60; rf += (long)(rf * factor); return rf;`; the `DefaultInfusable` capability and its component save/load under the NBT key `"infusable"` |
| McJtyLib `api/infusable/IInfusable.java` | `getInfusedFactor() = (float) infused / GeneralConfig.maxInfuse`, `infused` an int 0…256 by the interface's own javadoc |
| McJtyLib `api/infusable/DefaultInfusable.java` | `infused` is an int field, saved under the given block-NBT tag and applied to the machine from an `ItemInfusable` component |
| McJtyLib `base/GeneralConfig.java` | `maxInfuse` defaults to **256** (`defineInRange("maxInfuse", 256, 1, Integer.MAX_VALUE)`) |

**The load-bearing finding:** the factor is a **float 0…1**, not a whole-number multiplier, and both
rules cast a single-precision product to an integer. At `infused = 128` the factor is 0.5, the rate
is 90 and a coal's burn is 750; at `infused = 1` the factor is 1/256, so `60 × factor = 0.234375`
truncates to 0 extra FE while `600 × factor / 2 = 1.17` truncates to 1 extra tick. The directive's
`60 × (1 + factor) × Δburn` is the same rule for the doctored 0.5, and the port implements the
artefact's float arithmetic (including the truncations) rather than a rounded whole-number factor.

**The API gap:** the pinned SDK has **no** infusable component or capability (`grep -ri infus` over
`ports/_shared/sdk/0a875da/` is empty), and the `ITEM_INFUSABLE` upgrade-item family is not carried.
Per the directive the port registers its own int component `rftoolspower:infusable_data` with the
component's field named `infused` (McJtyLib's `ItemInfusable`) and an existing carried item as the
carrier in a third generator slot. Upstream applies the component when the machine is placed; here
it is read from the slot every tick, so a broken machine loses its infusion — a documented deviation.

## Slice 14: the dimensional cell (read at the same commits)

`modules/dimensionalcell/` at `1.21_neo` @ `e44463cacddb85155839373b42d39bc705d618c0`:

- `DimensionalCellConfiguration.java:24-36` — `rfPerTick=5000`, `rfPerNormalCell=1,000,000`,
  `advancedFactor=4`, `simpleFactor=4`, `powercellChargePerTick=30000`;
- `DimensionalCellTileEntity.java:406-411` — `getPowerFactor` is 1 simple / 4 normal / 16 advanced,
  so capacity (`rfPerNormalCell × factor / simpleFactor`, `:480`/`:558`) is 250k/1M/4M and
  `getRfPerTickPerSide` (`:364`, minus the infusion term) is 1,250/5,000/20,000;
- `:139-167` — the six `Mode`s `none`/`input`/`output` cycle NONE → INPUT → OUTPUT → NONE;
  `:443-460` takes FE only through an INPUT face; `:319-344` pushes out of OUTPUT faces;
- `:381-399` — slot 0 takes a `PowerCellCardItem`; an unlinked card (`id=-1`) allocates a channel
  and is written back, and the cell's `DimensionalCellData.networkId` is set to it;
  `items/PowerCellCardItem.java` stores the id under `ITEM_POWERCARD_DATA`, a record `{id}` whose
  empty id is -1 (`data/PowerCardData.java`);
- `DimensionalCellNetwork.java:117-125` — one saved `energy` int per channel, capacity summed over
  members (normal 1×, advanced 4×, simple ¼), with distance-based extraction cost factors that this
  port does not carry (no RFTools dimensions at this pin).

The port follows these numbers exactly. Its pool is the sum of the member cells' saved stores
instead of the world-data int, because the pin has no world-data attachment or block-entity
enumeration; the channel index is rebuilt from the cells' saved ids on their tick. Documented in
`notes.md` and proven in game in phases DA–DE.

## Slice 13: the endergenic's two float rules (read at the same commits)

Files read in the upstream `1.21_neo` checkout @ `e44463ca`:

| File | What it gave |
|---|---|
| `modules/endergenic/blocks/EndergenicTileEntity.java` | `:353` `rf = (long)(rf * (3.0f - factor) / 3.0f)` with `rf = rfToHoldPearl` (500); `:578` `rf = (long)(rfPerHit[mode] * powergenFactor.get())`; `:579` `rf = (long)(rf * (infusable.getInfusedFactor() + 2.0f) / 2.0f)`; the age bonus `rf += rf * a / 100` is applied **after** both truncations. The endergenic's container is `empty(CONTAINER_ENDERGENIC, be)` — no slots — and its factor is a `DefaultInfusable` implicit component (`@Cap(type = INFUSABLE)`, `applyImplicitComponents(input.get(Registration.ITEM_INFUSABLE))`, saved under `"infusable"`). |
| `modules/endergenic/EndergenicConfiguration.java` | `rfToHoldPearl` default 500; `powergenFactor` default **2.0** (`defineInRange("powergenFactor", 2.0, …)`). |
| the same `rfPerHit` table read in slice 4 | index 1 = 100, index 10 = 12,800; the base is multiplied by 2 once before the infusion step. |

**The load-bearing finding, against the dispatch:** at factor 1 the hold is `(long)(500 × 2/3) =
333` and a mode-1 pearl pays `(long)(100 × 2) = 200` then `(long)(200 × 3/2) = **300**`. The dispatch
prose's `gained == 600` applies powergenFactor twice; the jar and the formula the dispatch itself
quotes both give 300. The port implements the artefact's two separate truncations, not a rounded
rewrite, and the in-game leg additionally observed 450 at mode 2 (3 × 150) at two modes.

**The shape at this pin:** upstream's factor rides on the machine item and is applied at placement;
there is no upgrade slot. This port reuses slice 12's `rftoolspower:infusable_data` int on an existing
item in the endergenic's own single slot, read every tick for both rules and from the destination's
live slot on arrival. The click is owned by the global `right_click_block` (API 21), as the blazing
generator's is, because the endergenic's plain `iron_block` template has no `useItemOn` for a Part to
replace — otherwise a stone in the hand is placed against the machine.

## Slice 15: the dimensional cell's loot / data-copy path (read at the same commits)

Files read in the upstream `1.21_neo` checkout @ `e44463ca`:

| File | What it gave |
|---|---|
| `modules/dimensionalcell/data/DimensionalCellData.java:9-32` | the component record `{energy: int, totalInserted: long, totalExtracted: long, networkId: int}` and its codec field names (`energy`, `totalInserted`, `totalExtracted`, `networkId`); `withEnergy`/`withNetworkId` keep the other fields; `-1` is the unlinked id |
| `modules/dimensionalcell/DimensionalCellModule.java:73,114-141` | `ITEM_DIMENSIONAL_CELL_DATA` registered as `rftoolspower:dimensional_cell_data`; each tier's loot config calls `.standardLoot(ITEM_INFUSABLE, ITEM_DIMENSIONAL_CELL_DATA)`; the jar's loot table copies `mcjtylib:item_energy`, `item_inventory`, `infusable` and `rftoolspower:dimensional_cell_data` from the block entity |
| `modules/dimensionalcell/blocks/DimensionalCellBlock.java:106-107,142-189,193-211` | `getComponentsToPreserve` names the same component; `getEnergy`/`setEnergy` write `energy` into it; `setPlacedBy` restores the channel's store on placement (a fresh cell with no component is skipped); `getDrops` writes `network.getEnergySingleBlock(type)` into the drop |
| `modules/dimensionalcell/blocks/DimensionalCellTileEntity.java:223-236,482-487` | `applyImplicitComponents` reads the component off the placed item; `receiveEnergyLocal` clamps an insert to `min(capacity − energy, maxReceive)` — the artefact's placement clamp |
| `modules/dimensionalcell/DimensionalCellNetwork.java:307-313` | `receiveEnergy` caps the channel's one int at `Integer.MAX_VALUE - energy`; the port's equivalent is the per-tier `energy.clamp(0, tier.capacity())` in `DimCellItemPart` |

**The load-bearing finding:** the two lifetime counters are statistics; only `energy` and
`networkId` change observable behaviour, so the port carries those two on the vanilla
`minecraft:block_entity_data` carrier (saved keys `energy` and `network`) and drops the rest. The
artefact itself sets the drop's store from the *network's* per-block share; this port's pool is the
sum of the member cells' own stores (slice 14's documented deviation), so its per-cell store is the
equivalent.

**A platform defect, not an artefact one:** at pin `0a875da` a broken dimensional cell's loot-table
drop is not applied (measured: a fresh cell breaks with only its card's container drop, while
`/loot spawn rftoolspower:blocks/dimensionalcell_simple` produces the item). The port's single
`block_drops` branch restores the missing cell item with the patched payload, the same way it
already tags the other machines' drops.
