# RFTools Power — port notes (slice 1: the coal generator; slice 2: the power monitor; slice 3: the
# powercell; slice 4: the endergenic generator and the pearl injector; slice 5: the ender monitor;
# slice 6: the power level; slice 7: the blazing generator and rod; slice 8: the blazing agitator;
# slice 9: the blazing infuser; slice 10: `cell3`; slice 11: the charge-item slot; slice 12: the
# infusable upgrade factor; slice 13: the endergenic generator's infusable factors; slice 14: the
# dimensional cell; slice 16: the dimensional cell's charge-item slot; slice 17: the dimensional
# cell's card-copy slot; slice 18: the dimensional cells' recipes in a two-package game;
# slice 19: the coal generator's recipe in a two-package game; slice 20: the power monitor's
# recipe in a two-package game; slice 21: the ender monitor's recipe in a
# two-package game; slice 22: the advanced dimensional-cell recipe in a
# two-package game; slice 23: the cell1 recipe in a two-package game; slice 24: the
# endergenic recipe in a two-package game; slice 25: the power level recipe in a
# two-package game, recut to 7ec3f5b; slice 26: injector + blazing recipes re-gate
# (audit close, no recipe lands); slice 27: the power core 2 item + recipe;
# slice 28: the cell2 copy_components recipe; slice 29: the cell3 recipe
# (generalised kind); slice 30: pearl injector + blazing recipes re-gate
# (audit close, no recipe lands); slice 31: the fuel slot rides on the
# broken generator's item)

> **Current state (2026-12-15): fuel-slot payload on the broken generator, package 0.1.29 at pin
> `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` / mixins `e59da909…`** — slice 31 closes Gaps
> item 8: the tick mirrors the fuel slot's item id+count into the saved compound beside
> the store, a broken generator's item carries them, and placing it back restores the
> slot (first tick) and the store; charge/infusion slots remain not carried. The
> paragraph below is the 0.1.28 slice-30 audit-close state it supersedes:
> slice 30 re-gate audit close, package unchanged 0.1.28 at pin
> `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` / mixins `e59da909…`** — the pearl injector and
> the three blazing recipes were re-censused per part on the current parent (0.2.21
> `b1622931…`): `#c:chests` and `#c:rods/blaze` remain absent from the parent package,
> its tree and both prepared 26.3 roots, so all four stay `blocked(<tag>-absent)` and
> no version landed. The paragraph below is the 0.1.28 cell3 state it supersedes:
> cell3 copy_components recipe two-package, package 0.1.28 at pin
> `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` / mixins `e59da909…`** — slice 29 generalises
> the registered `copy_components` kind by decoded tier and proves `cell3` crafts from a
> seeded centre `cell2` with the stored energy copied onto the result (readback exact
> under `cell3_block_entity`); an unseeded centre crafts a plain cell3. The paragraph
> below is the 0.1.27 cell2 state it supersedes:
> cell2 copy_components recipe two-package, package 0.1.27 at pin
> `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` / mixins `e59da909…`** — slice 28 registers the
> pin's crafting-kind surface under this port's own id (`rftoolspower:copy_components`)
> and proves `cell2` crafts from a seeded centre `cell1` with the stored energy copied
> onto the result (component readback exact under `cell2_block_entity`); an unseeded
> centre crafts a plain cell2. The paragraph below is the 0.1.26 power-core-2 state
> it supersedes:
> power core 2 item + recipe two-package, package 0.1.26 at pin
> `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` / mixins `e59da909…`** — slice 27 carries the
> `power_core2` item (own `horizon/item` declaration mirroring `power_core1`, jar
> model/texture/lang) and proves its recipe crafts with rftoolsbase's content loaded
> beside this package (4 parent `dimensionalshard` corners, 1 emerald, 3 redstone,
> 1 redstone block centre); `cell2`'s `copy_components` recipe stays not carried.
> The paragraph below is the 0.1.25 slice-26 audit-close state it supersedes:
> slice 26 re-gate audit close, package unchanged 0.1.25 at pin
> `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` / mixins `e59da909…`** — the pearl injector
> and the three blazing recipes were re-censused per part on the current parent
> (0.2.15 `ad2b31e6…`): `#c:chests` and `#c:rods/blaze` are absent from the parent
> package, its tree and both prepared 26.3 roots, so all four stay
> `blocked(<tag>-absent)` and no version landed. The paragraph below is the 0.1.25
> power-level recipe state it supersedes:
> power-level recipe two-package + recut, package 0.1.25 at pin
> `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` / mixins `e59da909…`** — slice 25 recuts this
> port from `11cd443` to `7ec3f5b` (runtime green at the new pin with no source
> adaptations) and proves the power level's carried recipe crafts with rftoolsbase's
> content loaded beside this package (1 `#c:glass_panes`, 2 redstone, centre
> `rftoolsbase:machine_base`, 1 redstone block); the pearl injector's recipe stays
> `blocked(#c:chests-absent)`. The paragraph below is the 0.1.24
> endergenic recipe state it supersedes:
> endergenic recipe two-package, package 0.1.24 at pin
> `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins `e59da909…`** — slice 24 proves the
> endergenic's own carried recipe crafts with rftoolsbase's content loaded beside this package
> (4 diamonds, 2 `#c:ender_pearls`, 2 parent `rftoolsbase:infused_enderpearl`, centre
> `rftoolsbase:machine_frame`); the pearl injector's recipe stays
> `blocked(#c:chests-absent)` per part. The paragraph below is the 0.1.23
> cell1 recipe state it supersedes:
> cell1 recipe two-package, package 0.1.23 at pin
> `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins `e59da909…`** — slice 23 proves the
> cell1's own carried recipe crafts with rftoolsbase's content loaded beside this package
> (4 own `power_core1` edge-mid cells, centre `rftoolsbase:machine_frame`, corners redstone).
> The paragraph below is the 0.1.22
> advanced dimensional-cell recipe state it supersedes:
> advanced dimensional-cell recipe two-package, package 0.1.22 at pin
> `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins `e59da909…`** — slice 22 proves the
> advanced cell's own carried recipe crafts with rftoolsbase's content loaded beside this package
> (4 `rftoolsbase:infused_diamond` edge-mid cells, centre this port's normal `dimensionalcell`,
> corners redstone blocks). The paragraph below is the 0.1.21
> ender-monitor recipe state it supersedes:
> ender-monitor recipe two-package, package 0.1.21 at pin
> `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins `e59da909…`** — slice 21 proves the
> ender monitor's own carried recipe crafts with rftoolsbase's content loaded beside this package
> (centre `rftoolsbase:machine_base`, `#c:ender_pearls` top cell, rest vanilla). The paragraph below is the 0.1.20
> power-monitor recipe state it supersedes:
> power-monitor recipe two-package, package 0.1.20 at pin
> `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins `e59da909…`** — slice 20 proves the
> monitor's own carried recipe crafts with rftoolsbase's content loaded beside this package
> (centre `rftoolsbase:machine_base`, rest vanilla). The paragraph below is the 0.1.19
> coal-generator-recipe state it supersedes:
> coal-generator recipe two-package, package 0.1.19 at pin
> `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins `e59da909…`** — slice 19 proves the
> generator's own carried recipe crafts with rftoolsbase's content loaded beside this package
> (centre `rftoolsbase:machine_frame`, rest vanilla). The paragraph below is the 0.1.18
> dimensional-cell-recipes state it supersedes:
> dimensional-cell recipes two-package, package 0.1.18 at pin
> `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins `e59da909…`** — slice 18 proves the simple
> and normal cell recipes craft with rftoolsbase's content loaded beside this package (the
> advanced recipe stays `blocked(rftoolsbase:infused_diamond-absent)`). The paragraph below is
> the 0.1.17 card-copy state it supersedes:
> dimensional-cell card-copy slot, package 0.1.17 at pin
> `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins `e59da909…`** — slice 17 adds the cell's
> card-copy slot (slot 1): a blank powercell card clicked in has the cell's current channel
> written onto its own typed component, exactly upstream's `onUpdateSlot(1, stack)`. The
> paragraph below is the 0.1.16 charge-slot state it supersedes:
> dimensional-cell charge-item slot, package 0.1.16 at pin
> `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins `e59da909…` — slice 16 adds the cell's
> charge slot (slot 2): a powercell item there is charged at 30,000 FE a tick out of the shared
> pool, through the same level-tick-post queue and `horizon:item_energy` carrier slice 11 proved
> for the generator. The paragraph below is the 0.1.15 licence-fix state it supersedes:
> licence fix + recut, package 0.1.15 at pin `11cd443…` (PR #1831 item 3:
> upstream RFToolsPower's 2018 MIT text now rides verbatim in LICENSE beside
> RFToolsBase's 2019 text and the port's 2026 line; see the licence-fix section
> before Gaps). The paragraph below is the slice-15 state it supersedes:
> slice 15, package 0.1.14 at pin `0a875da…`. Slice 15 adds the
> **dimensional cell's own item payload**: the store and its card channel ride on a broken cell's
> dropped item and are restored when it is placed, clamped to the tier's capacity; the cell-item
> drop itself is restored in `block_drops` because this pin does not apply the block's loot table
> on a break (measured). Slice 14 adds the
> **dimensional cell**: four tiers (250,000 / 1,000,000 / 4,000,000 FE, 1,250 / 5,000 / 20,000 FE a
> side), six face modes and a typed `rftoolspower:powercard_data` channel on the artefact's
> powercell card that links cells at any distance into one shared store. Slice 11 adds the coal
> generator's **charge-item slot**: an energy item in slot 1 is charged at 1,000 FE a tick out of
> the generator's own store, through the pin's `horizon:item_energy` capability, and a powercell item
> is such a carrier (its `minecraft:block_entity_data` energy int). Slice 1 (0.1.0) is the coal
> generator; slice 2 (0.1.1) adds the **Power Monitor** and the generator's **energy push**
> (`handleSendingEnergy`); slice 3 adds the **powercell** (`cell1`/`cell2`): a per-tier block
> entity with a 500,000 / 4,000,000 FE buffer, six face modes that default to `NONE`, an adjacency
> **network** that shares one store and capacity across cells of any tier, and the output push out
> of an `OUTPUT` face — slice 10 adds the third tier, `cell3` (20,000,000 FE, 4,000 a side, 5,000 in
> a pair); slice 4 adds the mod's signature mechanic, the **endergenic generator** with
> its **pearl injector**: two linked generators, a redstone pulse that starts a 15-mode charge and
> one that fires the held pearl, and the `rfPerHit` table that pays 200…25,600 FE for a pearl that
> lands inside the window (and nothing for one that lands outside it); slice 5 adds the **ender
> monitor**, the block that watches one of the generator's three events (lost / fired / arrived)
> and answers it with **15 on its display face for exactly one tick**; slice 6 adds the **power
> level** display, the monitor's sibling: a 0..9 ratio (`stored * 10 / capacity`) read 20 ticks
> after placement and then every 10, written straight to its display face's redstone output; and
> slice 7 adds the **blazing generator** with its **blazing rod**: four rod slots whose rates each
> climb a 150th of the gap to their own ceiling (60 FE a tick for a 60,000-quality rod) over a
> 1,000,000 FE buffer with a 20,000 FE a tick push, the rod's whole state kept in the mod's own
> `rftoolspower:blazing_rod_data` item component; and slice 8 adds the **blazing agitator**: a 3×3
> box of rods whose quality and duration climb by the square of a factor built from the
> **neighbouring** rods, whose agitation clock runs down, and whose finished rods move to one of
> nine output slots unless their slot is **locked** — over a 50,000 FE buffer that takes 100 FE a
> tick and spends 10; and slice 9 adds the **blazing infuser**: three slots (rod in, rod out, one
> catalyst), a run on the **11th tick and then every 11**, 10 FE and one catalyst a run, and the
> catalyst's percentage of a whole 64-step stack onto the rod's quality and duration. Where
> upstream's smart wrench is needed (the link, the cell's face modes), the harness uses commands —
> `/rftoolspower enderlink`, `/rftoolspower side` — and never a fake item; the monitor's GUI picker
> is `/rftoolspower endermonitor <pos> <mode|status> [nonce]`, and the power level's readout is
> `/rftoolspower powerlevel <pos> [nonce]`; the agitator's readout is
> `/rftoolspower agitator <pos> [nonce]` and its lock checkbox is
> `/rftoolspower agitatelock <pos> <slot> on|off [nonce]`; the infuser's readout is
> `/rftoolspower infuser <pos> [nonce]`; the generator now reads its **infusion carrier** (slot 2) in
> the same `/rftoolspower info` line as `carrier/infused/factor/rf`. Slice 13 adds the **endergenic
> generator's own infusion carrier** (slot 0): the artefact's `:353` hold
> `(long)(500 × (3 − factor) / 3)` (**333 FE a tick** at factor 1, against 500) and its `:578-579`
> gain `(long)(rfPerHit × 2)` then `(long)(rf × (factor + 2) / 2)` (**300 FE** at mode 1 and factor
> 1, against 200 — the dispatch prose's 600 double-counts powergenFactor). `/rftoolspower
> endergenic` now prints `carrier/infused/factor` too.
>
> **Format:** one flat SDK `.hmod` — `horizon-mod.toml` (`api = "0.2"`, `[native]` pin) +
> `Cargo.toml` + `src/lib.rs` (`impl mod_api::Hooks`) + `src/runtime.rs` (pure) + `src/support.rs`
> (glue) + `assets/` + `data/`. No `mixins/`, no `horizon-mixin.toml`, no `.hnmod`.

Ported from **RFTools Power 1.21-7.0.6** (`McJtyMods/RFToolsPower`, **MIT**), the exact ATM10
NeoForge 1.21.1 jar `ports/_shared/licence-cache/rftoolspower-1.21-7.0.6.jar` (SHA-256
`259ebd617cc48e82bf0f1384ab661584829c6bcf0296273e338ceaa38a11f5d8`, 464 entries, 579,975 B).
Upstream behaviour was read from branch `1.21_neo`, commit
`e44463cacddb85155839373b42d39bc705d618c0` (`version=1.21-7.0.6`, 2026-06-16) and McJtyLib
`1.21_neo` commit `ef393e608eebc188a6e1decbf110506a55cc0725` — analysis only, this is a
clean-room rewrite. What was read and the numbers extracted: [`FINDINGS.md`](FINDINGS.md).

**Licence: MIT → rank 0 (permissive).** The jar's `neoforge.mods.toml` declares
`license="MIT License https://github.com/McJtyMods/RFToolsPower/blob/1.21_neo/LICENCE"`, read with
`python3 ports/tools/audit_licences.py --mod rftoolspower --fetch` → `AUDITED`. Upstream's own
`LICENSE` file at the jar's commit `e44463ca…` is the 2018 MIT text (blank holder line), preserved
verbatim as the first block of [`LICENSE`](LICENSE) since the 2026-12-12 licence fix; the second
block is RFToolsBase's 2019 text for the carried base textures, and the third is this port's 2026
line. The base textures this package carries are from the **rftoolsbase** jar, also
MIT (`5195ba53…4b00`), and the provenance (fetch URLs and commits for both upstream texts) is in
[`LICENSE-NOTICE.md`](LICENSE-NOTICE.md) and [`CONTENT.md`](CONTENT.md), pinned by
`tools/check-license.py`. Publishable as a first publication under MIT with this source, subject
to the campaign's maintainer approval (ARCHITECTURE.md §8).

Status: **ported-partial** — the coal generator (A–M), the power monitor plus the generator's
energy push (N–T), the powercell (U–AD), the endergenic pair (AE–AM), the ender monitor (AN–AS),
the power level display (AT–AW), the blazing generator with its blazing rod (AX–BE), the blazing
agitator (BF–BN) and the blazing infuser (BO–BS) are implemented and verified in game at the
current pin. The gap list below is the rest of the mod.

## What the powercell binds to (the 2026-11-21 parent-surface ruling)

- The parent surface is again just **`rftoolsbase:machine_frame`** (cell1's recipe centre) and the
  carried `power_core1`. No parent capability, machine or recipe type is used.
- The **smart wrench is not carried** (gap 9's original blocker: `PowerCellBlock.wrenchUse` toggles
  a face's mode). The stand-in is a **command**, not a fake item:
  `/rftoolspower side <pos> <face> NONE|INPUT|OUTPUT`. A fresh cell is six `NONE`s in both cases —
  upstream's own default — so the command reproduces the wrench's state machine, not a behaviour
  the mod does not have.
- `cell2` is carried because the network's tier behaviour needs a second capacity to be observable;
  `cell3` was added in slice 10 for the same reason (its own numbers, not a copy of the other tiers').

## Class + tier and the approach

- **Class:** `content`; **tier:** `machines` (`ports/ledger.csv` row 405,
  `ports/_shared/source-map/atm10-sources.csv` row 405). `precheck-mod.py` also calls it an
  **add-on** (it declares `rftoolsbase` and `mcjtylib` required); the parent this slice binds to is
  this campaign's own `rftoolsbase` port, `ported-partial`.
- **Approach** (`horizon/docs/modpacks.md` §Tiers, §6 machines row): a block entity with a server
  tick, a container and an energy capability, plus the carried content. Not a data-only block and no
  renderer (a renderer would be `client`).
- **Carry-over vs agent port:** the blockstate (twelve `facing`×`lit` variants), the two block
  models, the item model, the front texture, the recipe, the loot table, the advancement and the
  lang are carried from the jar; the three machine base textures are carried from the rftoolsbase
  jar (see `CONTENT.md`); the block entity, the tick, the buffer, the click, the drop and the
  command are the agent port.
- **Parent surface this add-on binds to** (the 2026-11-21 ruling): the *only* parent id used is
  **`rftoolsbase:machine_frame`**, the centre cell of the carried recipe. It exists in the parent
  port (`ports/rftoolsbase/data/rftoolsbase/horizon/item/machine_frame.json`, template
  `minecraft:stick`, plus its own recipe and creative tab). No parent capability, machine or recipe
  type is used. The three base textures are **copied into this namespace** rather than referenced,
  so the package stands alone.

## What the slice does

- **The block.** `rftoolspower:coalgenerator` on the **`minecraft:furnace`** template: a full cube
  with `facing` and `lit`, hardness 2.0 / blast 2.0, correct tool, metal sound (McJtyLib's
  `STANDARD_IRON`).
- **The burn.** Each server tick (upstream `handlePowerGeneration`): if nothing is burning and the
  one fuel slot holds a fuel, one item is taken and the burn is set to 600 ticks (5,400 for a coal
  block); then one tick of burn is spent and 60 FE are stored. `lit` mirrors the burn into the block
  state, so the block is dark the moment the burn ends.
- **The fuels.** `minecraft:coal`, `minecraft:charcoal`, `minecraft:coal_block` — upstream tests the
  *item*, not the `minecraft:coals` tag. A non-fuel is refused with an action-bar line and nothing
  moves.
- **The buffer.** 500,000 FE, stored as the int `energy` in the block entity's saved compound and
  declared through `Registrar::block_energy` (capacity 500,000, takes nothing in, gives 2,000 FE an
  extract on every face — upstream's `generatorRFPerTick`). A full buffer keeps burning: the fuel is
  spent anyway (upstream's own order).
- **The slot.** One insert-only slot every face reaches, so a hopper feeds it; a right click puts
  the held fuel in it (there is no GUI in this slice, so the click is how a player fuels it).
- **The store on the item.** A broken generator's own item carries `minecraft:block_entity_data`
  with `energy`/`burn`/`burn_max` (upstream's loot table copies its energy component; this is the
  vanilla carrier), and placing that item restores the store, clamped to the capacity and to the
  longest burn.
- **The readout.** `/rftoolspower info <pos> [nonce]` (operator level): the line the e2e parses.

## Numbers and where they came from

| Number | Value | Source |
|---|---:|---|
| capacity | 500,000 FE | `CoalGeneratorConfig.MAXENERGY` (`defineInRange("generatorMaxRF", 500000, …)`) |
| FE a tick | 60 | `CoalGeneratorConfig.RFPERTICK` (`generatePerTick`) |
| ticks a coal | 600 | `CoalGeneratorConfig.TICKSPERCOAL` (`ticksPerCoal`) |
| a coal block | 5,400 ticks | `handlePowerGeneration`'s `if (extracted.getItem() == Blocks.COAL_BLOCK.asItem()) burning *= 9` |
| FE out a tick | 2,000 | `CoalGeneratorConfig.SENDPERTICK` (`generatorRFPerTick`); upstream's `handleSendingEnergy` |
| a charge item | 1,000 FE a tick | `CoalGeneratorConfig.CHARGEITEMPERTICK` — **ported in slice 11** |
| fuels | coal, charcoal, coal block | `CoalGeneratorTileEntity.isValidFuel` |
| redstone | ignored by default | `RedstoneMode.REDSTONE_IGNORED` is McJtyLib's `BaseBEData` default; `isMachineEnabled()` returns true |
| block properties | 2.0 / 2.0, pickaxe, iron sound | McJtyLib `BlockBuilder.STANDARD_IRON` (`CoalGeneratorTileEntity.createBlock`) |
| recipe | 4 coals / 2 redstone torches / a machine frame | `CoalGeneratorModule.initDatagen` `"cTc"/"cFc"/"cTc"` |

Slice 2 adds:

| Number | Value | Source |
|---|---:|---|
| monitor observation | every 20 ticks | `PowerMonitorTileEntity.tickServer` (`counter = 20`) |
| monitor levels | 0..=5 | `IntegerProperty.create("level", 0, 5)`; `1 + stored*5/max` clamped to 1..=5 |
| alarm band | percentages 0..100, default 0..0 | `PowerMonitorData(minimum, maximum)` and `stored * 100 / maxEnergy` |
| alarm signal | 15 | `support.setRedstoneState(this, inAlarm ? 15 : 0)` |
| monitor durability | 2.0 / 2.0, pickaxe, iron sound | McJtyLib `BlockBuilder` default (`PowerMonitorTileEntity.createBlock`) |
| monitor recipe | comparator / redstone / machine base / redstone block (`" P "`, `"rAr"`, `" R "`) | `MonitorModule.initDatagen` with McJtyLib's `r`/`R` defaults |
| push budget | 2,000 FE a tick **a neighbour** | `CoalGeneratorConfig.SENDPERTICK`, `EnergyTools.handleSendingEnergy` |

## Red → green (unit, verbatim)

The six rules were stubbed `todo!()` behind their tests first; the failing run is
`ports/_shared/evidence/rftoolspower/red-runtime.log`:

```
test result: FAILED. 0 passed; 10 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
not yet implemented: Generator::tick is not written yet
not yet implemented: Fuel::of is not written yet: minecraft:charcoal passed
not yet implemented: Generator::load is not written yet
not yet implemented: restored is not written yet: 999999 0 0
```

Green: **18 passed; 0 failed** (`cargo test`, log `sdk-test.log`). Two fixture mistakes were the
tests' faults, not the rules': a burn of 1,503 ticks with a 600-tick denominator (fixed to 503/600)
and a stale denominator left over an empty bar (`restored` now zeroes it — a repaired bar over no
burn is not upstream state, it is a doctored item).

## In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `native-build` reported
`Compiling rftoolspower (1 of 1)` and installed `native-0a875da-07078c9d2541` — a **new** tag, so no
stale build was reused (the trap the brief names).

| log | verdict |
|---|---|
| `e2e-coal-generator.log` | **PASS**, `EXIT:0` — phases A–M |
| `e2e-selftest.log` | `FAIL: selftest: the generator made 3240 FE in 54 ticks, so the assertion is alive`, `EXIT:1` |
| `e2e-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` (the unmodded Nightly) |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=3 ok=3 missing-exit=0 bad-exit=0`.

The parsed assertions, each from a `ctl` reply:

| phase | what it asserts (observed) |
|---|---|
| A | a placed generator reads `0/500000 FE (burning 0/0 ticks, lit false, fuel empty)` and the block state is `lit=false` |
| B | one coal in the hand moves into the slot, is loaded on the next tick and lights the block: `780/500000 FE (burning 587/600 ticks, lit true)`, the hand empty, block `lit=true` |
| C | over 53 burn ticks the store rose `1620 → 4800`, i.e. **exactly 60 a tick** (`dE == 60*dB`) |
| D | after the burn ends: `36000/500000 FE (burning 0/0 ticks, lit false)`, block `lit=false`, and the store is unchanged 20 ticks later |
| E | a stone click leaves the slot empty and the stone in the hand |
| F | charcoal starts a 600-tick burn |
| G | a coal block starts a 5,386/5,400-tick burn (one item) |
| H | an item doctored to 499,950 FE + a 600-tick burn clamps to `500000/500000` and keeps burning (`burning 556`) |
| I | a hopper over a fresh generator feeds it with no click: `0 FE` → `4200 FE`, fuel `minecraft:coal x1` |
| J | the store survives save + quit + relaunch: `500000/500000 FE` before and after |
| K | a survival break of a 3,000 FE generator drops one whose `SelectedItem` carries `minecraft:block_entity_data {energy: 3000, …}`; placing it restores `3000 FE`; a 999,999 FE item places `500000 FE` |
| L | `rftoolspower:coal_generatore` is refused and never reaches the inventory |
| M | the carried recipe with a stone where `rftoolsbase:machine_frame` belongs crafts nothing |

Counterfactual: `SELFTEST=1` inverts C and the leg fails as designed, so C can fail. D is the
differential for C (no fuel → no FE), and the control leg proves A is not vacuous.

## Slice 2 — the power monitor and the generator's energy push (package 0.1.1)

Gap lines it comes from (`## Gaps` below): **gap 1** — *"the generator itself does not push yet"* —
and **gap 10** — *"the power monitor and power level"* (the monitor taken; the power level stays).
Tier: still **machines**; a block entity with a 20-tick server tick, one block state property and a
redstone output. No GUI, no renderer, no linking item, no side modes.

### What it does (upstream `PowerMonitorTileEntity`, 1.21-7.0.6, and `handleSendingEnergy`)

- **Read**: every 20 ticks (`counter = 20`) read the block **behind the monitor's display front**
  through the energy capability. The display front (`facing`) is set facing the placer on
  placement, as a furnace's is; the monitored block is the one the monitor is mounted on, which is
  upstream's logic-slab **input side**. The energy capability is asked with no side (`null`
  upstream).
- **Level**: `ratio = 1 + stored * 5 / capacity` in integer arithmetic, clamped to 1..=5, mirrored
  into the block state's `level` (0..=5). **0** when the block has no energy capability or a
  capacity of 0 — upstream's `if (maxEnergy > 0)` guard, which is why stone reads level 0 and an
  empty generator reads 1.
- **Alarm**: `percentage = stored * 100 / capacity`; the alarm is true when it is inside
  `[minimum, maximum]`. Mirrored into the furnace template's `lit` state. A band of **0..0** is
  upstream's unconfigured default and is read as *unset*: with no GUI in this slice, 0..0 as "alarm
  at exactly 0 %" would silently make every fresh monitor signal on an empty battery. The band is
  read and set by `/rftoolspower monitor` and `/rftoolspower band`, the harness's stand-in for the
  GUI's two sliders.
- **Redstone**: 15 on the **display face** (opposite the monitored block) while the alarm holds,
  0 elsewhere; only `getSignal` (weak), as upstream leaves `getDirectSignal` at 0. The state change
  notifies the neighbours, so a lamp beside it lights on the next observation.
- **The item**: a broken monitor carries its configured band in its own item's
  `minecraft:block_entity_data` (upstream's `ITEM_POWER_MONITOR_DATA`), clamped when placed.
- **The push** (`CoalGeneratorTileEntity.tickServer` → `handleSendingEnergy`, gap 1): each tick,
  **before** generation and from the store the tick started with, offer `min(2,000, stored)` to
  each of the six neighbours that answers the energy capability and take out what it accepted.
  Upstream's budget is **per neighbour**, not shared between faces.

### Red → green

The monitor's rules and the send clamp were stubbed `todo!()` behind their tests; the failing run
is `ports/_shared/evidence/rftoolspower/red-monitor.log`:

```
test result: FAILED. 18 passed; 9 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
not yet implemented
```

Green: **33 passed; 0 failed** (`sdk-test.log`). The nine new tests pin the ratio (`250,000 of
500,000 → 3`, full → 5, no capacity → 0), the percentage, the unset band, a configured band's
inclusive edges, the 20-tick window, "changed only when the state moved", a doctored restore, and
the send clamp.

### In game (same evidence directory)

| log | verdict |
|---|---|
| `e2e-power-monitor.log` | **PASS**, `EXIT:0` — phases A–T |
| `e2e-selftest.log` | `FAIL: selftest: the empty generator reads level 1, not the charged 3, so the assertion is alive`, `EXIT:1` |
| `e2e-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=4 ok=4 missing-exit=0 bad-exit=0`
(the slice-1 logs stay beside the new ones).

The parsed assertions, each from a `ctl` reply:

| phase | what it asserts (observed) |
|---|---|
| N | a monitor mounted against a 250,000/500,000 generator reads **level 3** (the ratio the unit test pins), band `0..0 (unset)`, alarm false, and a redstone lamp on its display face stays dark |
| O | an empty generator reads **level 1**, alarm false, lamp dark — the differential for N; `SELFTEST=1` inverts it and fails |
| P | a monitor mounted on `minecraft:stone` reads **level 0** and `target=minecraft:stone (not an energy block)` |
| Q | band `40..60` at 50 %: alarm true, monitor `lit=true`, lamp `lit=true`; band `90..100`: alarm false, both dark |
| R | the generator pushes its 100,000 FE into an adjacent energy block: the receiver ends full (100,000), the generator empty (0), the receiver's gain a multiple of the 2,000 a push moves, and the monitor facing the receiver reads **level 5** |
| S | a monitor item carrying band `80..90` is placed and the monitor reads `80..90` |
| T | the monitor's carried recipe with a stone where `rftoolsbase:machine_base` belongs crafts nothing |

Counterfactual: phase C's slice-1 inversion stays available as `SELFTEST_GENERATOR=1`; this
slice's `SELFTEST=1` is phase O. Phase R's differential is the generator's own store: it falls from
100,000 to 0 only because a receiver with room stands beside it.

### The receiver the push is proven against

The mod's own receiver, the powercell, is `blocked(smartwrench-not-carried)` (gap 9), and a monitor
is a display with **no buffer** (upstream has no energy capability on it), so the leg cannot push
into the monitor. The push is proven against `tools/harness-receiver/`, a **harness-only** native
mod: one block, `rfpowerharness:receiver`, with a 100,000 FE buffer (10,000 in a face an insert,
nothing out). It is built beside the package by `tools/build-e2e-game.sh`, lives outside the
`.hmod` (the launcher refuses nested package paths, so its source is stored as `.in` files), and is
listed in `native-mods.json` in `native-build-modset.log`.

## Engines traps this slice cost (measured, not read)

1. **The placement context's yaw is not the player's look.** `ctl place` reported the opposite of
   the player's yaw, and changed between runs, so the direction-sensitive phases let the monitor
   place and then set its display face with `/setblock … [facing=east,…]` (`aim_monitor`). The
   `state_for_placement` hook is still exercised (the block places); the read side the assertions
   use is then explicit.
2. **A mob in the target blocks a placement** ("the block did not change (blocked by an entity)").
   The End spawns endermen while the slice-1 phases run; every placement now clears non-player
   entities first and retries once.
3. **`/data get block X Y Z energy` answers a bare number**, not `{energy: N}` — the parser takes
   both shapes.
4. **Sequential `/data get` reads are several ticks apart**, so a conservation check across the
   generator and the receiver read earlier/later values (110,000 of a seeded 100,000). The leg
   asserts what is skew-free instead: the receiver ends full, the generator empty, and the gain is
   a multiple of the push size.
5. **`ctl messages` is newest-first and a new command's chat reply can arrive a few ticks late**;
   `await_line` waits up to ~3 s for the exact nonce.

### Upstream defect fixed (slice 2)

**The monitor's redstone face.** `PowerMonitorTileEntity.getRedstoneOutput` answers only when
`side == getFacing(state).getInputSide()` (the side attached to the machine), while
`LogicSupport.setRedstoneState` notifies `pos.relative(getInputSide().getOpposite())` — the display
side. The two disagree, so a lamp or wire on the output face is never told to re-read and the
signal never leaves the free face. The port follows the notify side (the display face, opposite the
monitored block) for both the answer and the update; a user notices: the alarm reaches a lamp beside
the monitor. The band's unset default is documented as the port's reading, not a defect.

## Slice 3 — the powercell, tier 1 and tier 2 (package 0.1.2)

Gap line it comes from (`## Gaps` below): **gap 9** — *"the powercell (`cell1/2/3`) — the mod's
storage and its multiblock network — is `blocked(smartwrench-not-carried)`"*. Tier: still
**machines**; block entities with a server tick, a capability and saved state. No GUI, no renderer,
no linking item.

### What it does (upstream `PowerCellTileEntity`, `PowerCellBlock`, `PowerCellConfig`,
`data/{Tier,SideType,PowerCellNetwork}.java`, 1.21-7.0.6)

- **The block.** `rftoolspower:cell1`/`cell2` on a plain full cube (`minecraft:iron_block`
  template): hardness 2.0, blast 2.0, iron sound, an iron pickaxe's tool.
- **The buffer.** One cell stores `tierNMaxRF` — **500,000** (tier 1) / **4,000,000** (tier 2); its
  own store is the int `energy` in its saved compound (`saveAdditional`'s `tag.putLong("energy")`,
  read back through the capability as the network's total).
- **The six faces.** `SideType` `NONE`/`INPUT`/`OUTPUT`, **all `NONE` on a fresh cell**, saved as
  upstream's own six-digit `mode` string in `Direction` order (`saveClientDataToNBT`). A face takes
  FE in only through `INPUT` (`receiveEnergyFacing`'s mode check); a face gives FE out only through
  `OUTPUT` (`sendOutEnergy`); the capability itself **never** lets a neighbour pull
  (`extractEnergy` answers 0), so the cell pushes on its own tick, as upstream's does.
- **The per-side cap.** One side moves `tierNMaxRFPerTick` — **250** (tier 1) / **1,000** (tier 2)
  — plus `rfPerTickScale` (**0.25**) of that per extra cell in the network, truncated by upstream's
  `(long)` cast: one cell 250, a pair **312**, nine 750. This is why a 2,000-a-tick generator fills
  a lone tier-1 cell at 250 a tick and keeps the rest.
- **The network.** Every powercell reachable through a shared face is one network
  (`buildNetwork` walks from one `PowerCellTileEntity` to the next): the capability answers the
  **sum** of the cells' stores and the **sum** of their capacities, and an insert fills the cell
  asked first and then the rest (`receiveEnergyFacing`). A network larger than `networkMax`
  (**729**) is `!isValid()` and moves nothing.
- **The output push.** Each tick (`tickServer` → `sendOutEnergy`) a cell with any `OUTPUT` face
  offers up to the network's per-side budget to the block on that face, **skipping another
  powercell** (cells share through the network, never by pushing into each other), and drains what
  was accepted from the network, its own store first (`extractEnergyFromNetwork`).
- **The item.** A broken cell keeps its own store (upstream's `copy_components` of `item_energy`)
  through `minecraft:block_entity_data`; the face modes are client data and do not travel. A
  doctored item's amount is clamped to the block's tier when placed.
- **The readouts.** `/rftoolspower cell <pos> [nonce]` prints tier/local/network/cells/sides in one
  line; `/rftoolspower side <pos> <face> <mode>` sets a face and echoes the six modes. Both are the
  harness's stand-ins for upstream's GUI and wrench.

### Numbers and where they came from

| Number | Value | Source |
|---|---:|---|
| tier-1 capacity | 500,000 FE | `PowerCellConfig.TIER1_MAXRF` (`tier1MaxRF`) |
| tier-2 capacity | 4,000,000 FE | `TIER2_MAXRF` |
| (tier 3, not carried) | 20,000,000 FE | `TIER3_MAXRF` |
| tier-1 a side a tick | 250 FE | `TIER1_RFPERTICK` (`tier1MaxRFPerTick`) |
| tier-2 a side a tick | 1,000 FE | `TIER2_RFPERTICK` |
| per extra cell | +25 % of the per-side number | `RFPERTICK_SCALE` (`rfPerTickScale`, `0.25`) |
| a network | at most 729 cells | `NETWORK_MAX` (`networkMax`, `9*9*9`) |
| face modes | NONE 0 / OUTPUT 1 / INPUT 2, fresh all NONE | `SideType` ordinals, `modes` initialiser |
| cell hardness | 2.0 / 2.0, pickaxe, iron sound | McJtyLib `BlockBuilder` default |
| cell1 recipe | redstone / power core / machine frame (`"rKr"/"KFK"/"rKr"`) | `PowerCellModule.initDatagen` |
| power core recipe | diamond / redstone / redstone block (`" d "/"rRr"/" r "`) | `PowerCellModule.initDatagen` |

### Two brief assertions corrected from the artefact (rulings: the artefact wins)

The dispatch brief asked for **a cell whose `energy` rises by exactly 2,000 a tick** from a
2,000-a-tick generator, and for **a `cell2` beside a `cell1` not to join the network**. Both
contradict 1.21-7.0.6:

1. **The receive rate is 250 a tick, not 2,000.** `receiveEnergyFacing` begins
   `maxReceive = Math.min(maxReceive, getRfPerTickReal())`, and `getRfPerTickReal` is
   `per_side + (size-1)*per_side*0.25` — 250 for a lone tier-1 cell. The port implements the cap and
   the leg asserts **exactly 250 × Δticks** on the cell *and* the matching loss on the generator
   (phase W). A 2,000-a-tick acceptance would have been an invented mechanic (and a cheat: eight
   times upstream's throughput).
2. **A `cell2` beside a `cell1` does join the network.** `buildNetwork` recurses over every
   adjacent `PowerCellTileEntity` with **no tier test**, and `redistributeNetwork` loops the three
   tiers *inside one network* — a per-tier loop that would be dead code if networks were
   single-tier. The network's capacity is therefore the sum of the tiers' capacities (a cell1 beside
   a cell2 = 4,500,000). The port implements that and the leg proves both directions (phase Y):
   adjacent cell1+cell2 share `5,000/4,500,000`; a cell2 one block away is its own
   `0/4,000,000`. What the brief meant to exclude — membership by tier rather than adjacency — is
   exactly what the differential shows is absent.

Both corrections are in the e2e transcript, so a reader can check them against the jar's source.

### Red → green

The cell's rules were stubbed `todo!()` behind their tests; the failing run is
`ports/_shared/evidence/rftoolspower/red-cell.log`:

```
test result: FAILED. 33 passed; 12 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
not yet implemented
```

Green: **50 passed; 0 failed** (`sdk-test.log`, which prints the package sha). The twelve new tests
pin: the six `NONE`s of a fresh cell and upstream's six-digit saved string; one face at a time and
the wrench's NONE→INPUT→OUTPUT cycle; the three tiers' capacities and per-side numbers; the 250 take
from a 2,000 push; the 312 budget of a pair and the asking cell's tier setting it; the rest of a
budget passing to the next cell; the network as the sum of mixed tiers; the 729-cell limit; the
asked cell draining first; and the per-tier clamp of a doctored store.

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `native-build` reported
`Compiling rftoolspower (1 of 1)` and installed `native-0a875da-ad5b2631abc2`; the two-mod e2e build
is `native-0a875da-18dcc70fffdb` (`rfpowerharness`, `rftoolspower`), and its `native-mods.json`
names version **0.1.2**.

| log | verdict |
|---|---|
| `e2e-powercell.log` | **PASS**, `EXIT:0` — phases A–AD (the whole port, not just the cell) |
| `e2e-powercell-selftest.log` | `FAIL: selftest: the cell's NONE face took nothing in 40 ticks, so the assertion is alive`, `EXIT:1` |
| `e2e-powercell-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` (the unmodded Nightly) |
| `e2e-powercell-selftest-monitor.log` | slice 2's inversion, `EXIT:1` (regression: still alive) |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=8 ok=8 missing-exit=0 bad-exit=0`.

The parsed assertions, each from a `ctl` reply:

| phase | what it asserts (observed) |
|---|---|
| U | a placed `cell1` reads `tier=1 local=0/500000 network=0/500000 cells=1 sides=none,none,none,none,none,none`, and `/data get … energy` is 0 |
| V | 40 ticks against a 100,000 FE generator whose face is still `NONE`: the cell stays **0** and the generator stays **100,000** (the differential for W) |
| W | `side … west input` echoes `west input (sides=none,none,none,none,input,none)`; over **38 ticks** the cell rises `2000 → 11500` (**+9,500 = 250 × 38**) and the generator falls `95750 → 86250` (**−9,500**); after the drain: cell `100000`, generator `0` |
| X | two adjacent `cell1`s read the same `network=3000/1000000 cells=2` (locals 1,000 + 2,000); a third with one air block of gap reads `4000/500000 cells=1` |
| Y | a `cell2` beside a `cell1`: both read `network=5000/4500000 cells=2`; a `cell2` with a gap reads `0/4000000 cells=1` |
| Z | `east output`, 100,000 in the cell: over 29 ticks `98000 → 90750` (**−7,250 = 250 × 29**); after `east none`, cell 88,500 + receiver 11,500 = **100,000** (nothing created or lost) |
| AA | `7000/500000 FE` and `west input` before and after save + quit + relaunch |
| AB | a survival break of a 3,000 FE cell drops one whose `SelectedItem` carries `block_entity_data {id: "rftoolspower:cell1_block_entity", energy: 3000}`; placing it restores `3000 FE` |
| AC | the power core's recipe crafts once (`rftoolspower:power_core1`) and consumes its diamond, redstone block and three redstones; cell1's recipe with a stone where `rftoolsbase:machine_frame` belongs crafts nothing |
| AD | `side … nowhere input` → `unknown face 'nowhere' (down\|up\|north\|south\|west\|east)`; `side … west inputt` → `unknown mode 'inputt' (none\|input\|output)`; a stone position → `No RFTools Power power cell there.` — all **parsed replies**, never the command's (always 0) exit status |

Counterfactual: `SELFTEST=1` inverts V and the leg fails as designed, so V can fail; W's differential
is V itself (no mode, no transfer). The control leg proves U is not vacuous.

### Engines traps this slice cost (measured, not read)

1. **A pure item needs its own `data/<mod>/horizon/item/<name>.json`.** The 26.3
   `assets/<mod>/items/<name>.json` is only the client model definition: without the `horizon/item`
   declaration, a recipe's result still *crafts* and the screen still shows
   `rftoolspower:power_core1`, but `give @s rftoolspower:power_core1` answers `Unknown item` — the
   in-game leg caught exactly that, and no `check`/`fits`/clippy run could.
2. **`setblock` of the same block keeps its block entity data.** A re-run left the harness receiver
   standing with a full store, so phase R's first sample read `100000` and the assertion was
   vacuous. The leg now sets the spot to air, waits, and places the receiver again (`SX,101,36` and
   `SX+1,101,68`).
3. **Two `data get` reads are several ticks apart, and a store still moving is not conserved across
   them** (`A(t1) + B(t2) = total − the change between the reads`). The leg asserts per-store rates
   against each reply's own `t` (`ΔE == 250 × Δt`) and does its conservation check **at rest**
   (after setting the face back to `NONE`, or after the generator is empty).
4. **`ctl click-slot 200` puts a crafting result on the cursor**, not in the inventory; a second
   click on a free hotbar slot stores it (`click-slot 8`), which is also how the leg proves the
   ingredients were consumed.
5. **A fill that spans unloaded End chunks answers "That position is not loaded" and lands
   nothing.** The cell rows reach z=90, so the leg stands in them and retries the floor fill, then
   asserts the floor and the air are really there before placing anything.
6. **`/tmp` tmpfs**: the leg honours `E2E_TMP` (the launcher wrapper exports
   `~/.cache/horizon-e2e/scratch`), so no scratch tree goes near the 7.5 GB tmpfs.

### Upstream defects fixed (slice 3)

None adopted. Two *documented simplifications*:

- **The model's `upper`/`lower` states are not declared.** Upstream's `PowerCellBlock` declares two
  boolean states for its connected-cell models, but its own `blockstates/cell1.json` carries only a
  single `""` variant — a state/model mismatch that would render an invisible block in vanilla. This
  slice draws one cell (a plain cube) and declares no extra states, so the block always renders.
- **No GUI.** Upstream opens a powercell screen; this slice's right click reads the status line, and
  the face modes are set by `/rftoolspower side` (the wrench stand-in).

Also recorded: the network is rebuilt from the loaded cells on every read rather than cached as
upstream's `PowerCellNetwork` object. A cell in an unloaded chunk is therefore not counted until its
chunk loads; nothing is lost (each cell saves its own store), but a network straddling an unloaded
chunk reads a smaller total for that moment.

### Slice 4 — the endergenic generator and the pearl injector (package 0.1.3)

Gap line it comes from (`## Gaps` below): **gap 10** — *"the endergenic generator with the pearl
injector and ender monitor"* (the generator and injector taken; the **ender monitor is phase 2**,
together with the `fireMonitors` notifications the two now leave as a no-op). Tier: still
**machines** — block entities with a server tick, a capability, saved state and a flight model. No
GUI, no renderer, no linking item.

### What it does (upstream `EndergenicTileEntity`, `PearlInjectorTileEntity`,
`EndergenicConfiguration`, `data/EndergenicPearl.java`, 1.21-7.0.6)

- **The blocks.** `rftoolspower:endergenic` on a plain full cube (upstream's
  `Properties.of().strength(2.0f).sound(METAL).noOcclusion()`, `RotationType.NONE`) and
  `rftoolspower:pearl_injector` on McJtyLib's STANDARD_IRON with a six-way `facing`
  (`RotationType.ROTATION`; the front faces the placer, so the generator it feeds is behind it).
- **The charge.** A **rising** redstone edge (`getBestNeighborSignal > 0 && !prevIn`) while idle
  starts a charge at mode **1**; each tick then adds a mode, and past **15** the generator is idle
  again. A rising edge while **holding** fires the held pearl.
- **The hit table.** A pearl that arrives at mode *N* while charging pays
  `rfPerHit[N] × powergenFactor` (2.0), plus up to **100 %** more for the pearl's age
  (`age × 5 %`, capped at 100 — a pearl that has already powered five generators is worth double).
  The table is `{0, 100, 150, 200, 400, 800, 1600, 3200, 6400, 8000, 12800, 8000, 6400, 2500,
  1000, 100}`: **200 FE** at mode 1, **25,600 FE** at mode 10, 200 again at mode 15.
- **The misses.** A pearl that arrives while idle is **lost** (`"Pearl arrived while idle"`); one
  that arrives while already holding loses **both** (`"Pearl arrived while holding"`). Nothing is
  paid — the differential this slice is proven against.
- **The hold.** A landed pearl starts a hold that costs **500 FE a tick**; when the store cannot
  pay it the pearl is dropped (`"Not enough energy to hold pearl"`). While holding there is also
  upstream's **0.6 %** chance a tick that the pearl is simply lost (`nextInt(1000) <= 5`).
- **The flight.** A fired pearl travels `(int)(3-D distance / 3) + 1` ticks (a three-block link is
  2 ticks) to its **destination**, the generator a wrench link named; a link of **5 ticks or more**
  is refused ("maximum 4"). A generator with no destination loses the pearl it fires
  (`"Missing destination"`).
- **The buffer.** **5,000,000 FE** (`endergenicMaxPower`), stored as the int `energy` in the saved
  compound and declared through `Registrar::block_energy`: readable (a monitor facing it shows the
  store) and **not** insertable/extractable — the generator pushes on its own tick, as upstream's
  `handleSendingEnergy` does: up to **20,000 FE a tick** to every neighbour that answers the
  capability, and it **keeps 2,000 FE** (`endergenicKeepRf`) as the reserve a held pearl needs.
- **The injector.** **18 pearl slots** (a 9×2 buffer), insert-only through every face; a rising
  redstone edge takes **one ender pearl** and fires it from the generator it is mounted on
  (`findEndergenicTileEntity`: behind its front, else above). A pearl injected into a generator
  that is already holding is consumed and dropped — upstream's own comment says "this one is lost".
- **The item.** A broken endergenic carries its **store** (upstream's loot copies
  `mcjtylib:item_energy` only), clamped to the capacity when placed; the charge, the link and the
  pearls do not travel. The injector's pearls do not travel either (upstream's `item_inventory`
  component is not registered here — gap 8's shape).
- **The readouts.** `/rftoolspower endergenic <pos>` prints energy/charging/age/pearls/fired/
  dropped/gained/spent/arrived/reason/dest/distance in one line; `/rftoolspower injector <pos>`
  prints its pearl count and the generator it feeds; `/rftoolspower enderlink <pos> <dest>` is the
  smart wrench's link. All three are the harness's stand-ins for upstream's GUI and wrench.

### Numbers and where they came from

| Number | Value | Source |
|---|---:|---|
| capacity | 5,000,000 FE | `EndergenicConfiguration.MAXENERGY` (`endergenicMaxPower`) |
| a held pearl costs | 500 FE a tick | `rfToHoldPearl` (`endergenicRfHolding`) |
| the reserve | 2,000 FE | `ENDERGENIC_KEEPRF` (`endergenicKeepRf`) |
| the push | 20,000 FE a tick a neighbour | `ENDERGENIC_SENDPERTICK` |
| the powergen factor | ×2 | `powergenFactor` (default 2.0) |
| the loss chance | 5 in 1,000 (0.6 %) | `chanceLost` (`nextInt(1000) <= 5`) |
| the hit table | 0…12,800 by mode | `EndergenicTileEntity.rfPerHit` |
| the window | modes 1…15 | `chargingMode >= 16` → idle |
| the age bonus | +5 % an age, capped +100 % | `age * 5`, `a > 100` → 100 |
| a link's flight | `(int)(d/3)+1` ticks, ≤ 4 | `calculateDistance`, `distance >= 5` refused |
| the injector's buffer | 18 pearls | `PearlInjectorTileEntity.BUFFER_SIZE` (9×2) |
| endergenic hardness | 2.0 / 2.0, pickaxe, iron sound | the block's own `Properties` / STANDARD_IRON |
| endergenic recipe | diamond, obsidian-tag, infused pearl, machine frame (`"dod"/"ZFZ"/"dod"`) | `EndergenicModule.initDatagen` |
| pearl injector recipe | chest tag / redstone / machine frame / hopper (`" C "/"rFr"/" H "`) | `EndergenicModule.initDatagen` |

### Red → green

The generator's and the injector's rules were stubbed `todo!()` behind their tests; the failing run
is `ports/_shared/evidence/rftoolspower/red-endergenic.log`:

```
test result: FAILED. 50 passed; 14 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
not yet implemented: Endergenic::gain is not written yet
not yet implemented: chance_roll is not written yet
```

Green: **74 passed; 0 failed** (`sdk-test.log`, which prints the package sha). The fourteen tests
pin: the hit table and the window's edges; a mode-5 arrival paying 1,600 and starting the hold; the
age bonus's cap at a doubling; an idle and a holding arrival paying nothing; the fifteen charging
modes; rising-edge-only pulses; the 500-a-tick hold and an empty buffer dropping the pearl; the
flight time and its arrival; a fired pearl with no destination; the held-versus-injected age; the
loss chance (6 in 1,000, deterministic); the 5,000,000 clamp and the 2,000 reserve; a doctored save
read back clamped; and one whole pulse → charge → hit → hold cycle.

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `native-build` reported `Compiling rftoolspower (1 of 1)` and
installed `native-0a875da-88daa563f37b`; the two-mod e2e build is `native-0a875da-26adda5b2fc9`
(`rfpowerharness`, `rftoolspower`), and its `native-mods.json` names version **0.1.3**.

| log | verdict |
|---|---|
| `e2e-endergenic.log` | **PASS**, `EXIT:0` — phases A–AM (the whole port) |
| `e2e-endergenic-selftest.log` | `FAIL: selftest: the pearl paid 200 FE at mode 1, so the assertion is alive`, `EXIT:1` |
| `e2e-endergenic-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` (the unmodded Nightly) |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=11 ok=11 missing-exit=0 bad-exit=0`.

The parsed assertions, each from a `ctl` reply:

| phase | what it asserts (observed) |
|---|---|
| AE | an injector placed from its item at `303,101,94` reads `pearls=0 generator=302,101,94`, faces `east`; the source's link reads `dest=302,101,97 distance=2`; both generators are `0/5000000` and idle |
| AF | a pearl clicked into the injector (`pearls=1`, hand empty) and fired by one `fill` that pulses the injector and the destination **on the same tick**: the source reads `fired=1`, the destination `arrived=1 gained=200` = `rfPerHit[1] × 2`, `energy == gained − spent`; the monitor beside it reads `stored=200 max=5000000 level=1` |
| AG | the same shot with the destination left idle: `energy=0 gained=0 dropped=1 arrived=-2 reason="Pearl arrived while idle"` — the differential for AF, and `SELFTEST_ENDER=1` inverts AF and fails |
| AH | a generator with no injector: the pulse leaves `charging=5` (inside 1…15), 30 ticks later `charging=0`, `energy=0`, `fired=0` |
| AI | a doctored 100,000 FE generator beside the harness receiver ends at **2,000 FE** with the receiver at **98,000** — the push and the `endergenicKeepRf` reserve |
| AJ | a survival break of a 3,000 FE generator drops one whose `SelectedItem` carries `block_entity_data {id: "rftoolspower:endergenic_block_entity", energy: 3000}`; placing it restores `3000 FE` and **no link** |
| AK | the endergenic's and the injector's carried recipes with a stone where the parent's items belong craft nothing |
| AL | `/rftoolspower enderlink` refusals are parsed replies: "destination … is not an endergenic generator", "distance 5 is too far (maximum 4)", "No RFTools Power endergenic generator there." |
| AM | after save + quit + relaunch: the destination still holds `200 FE` with `arrived=1`, and the source still links to it |

Counterfactual: `SELFTEST_ENDER=1` asserts AF's `gained == 0` and the leg fails as designed, so AF
can fail; AG is AF's differential (the same shot outside the window pays nothing) and AH is the
"no injector at all" case. The control leg proves AE is not vacuous.

### Engines traps this slice cost (measured, not read)

1. **`ctl look-at-block … up` cannot see a face above the eye.** Aiming at a block's top face from
   the floor answers *"no face of block … is visible from here"*, and the placement then refuses
   with *"no visible face to place … against; it needs a solid neighbour in reach"*. The injector
   therefore stands **beside** its generator on the floor (where `place_held`'s floor-level
   placement works) and its front is pinned to the side the generator is not on.
2. **The placement's yaw is the game's, not the player's** (the monitor's trap again): the injector
   placed with `state_for_placement` running reported `facing=east` in this run, but the leg pins
   the state anyway, so a change in the placement context cannot silently repoint the injector.
3. **One `fill` is the only atomic multi-block pulse.** Two `setblock`s land on different ticks, so
   the destination and the injector must be pulsed by **one** fill (through their top faces) or the
   arrival mode drifts with the command latency.
4. **A generator whose store cannot pay the 500-a-tick hold drops the pearl on the next tick**, so
   a 200 FE hit ends at `charging=0 dropped=1 reason="Not enough energy to hold pearl"` — the leg
   reads `arrived`/`gained` for the payment, not the hold.
5. **The drop reason is saved state here.** Upstream keeps `lastPearlsLostReason` as a live field;
   this port prints the readout from the saved compound, so the reason is written with the rest of
   the state (otherwise a reply a tick later says `none`).

### Upstream defects fixed (slice 4)

None adopted. Three *documented* deviations:

- **The loss chance is a position-and-tick hash** (splitmix64, `chance_roll`) instead of
  `java.util.Random`: the same 6-in-1,000 rate, but reproducible, so a lost pearl in a run can be
  replayed instead of appearing once.
- **The statistics window is not ported**: upstream averages `rfGained`/`rfLost` over 100 ticks for
  its HUD; this port prints the totals since placement and the last arrival mode, which is the same
  data without the average.
- **The injector has no per-slot item filter** (a `ModContainer` declaration has no slot predicate
  at this pin): automation can insert any item into its 18 slots, but the injector only ever
  consumes ender pearls (upstream refuses non-pearls at the face). A hand click refuses them with a
  line.
- Also not expressible: upstream's `getFacingFromEntity` vertical branches (placer above → UP,
  block above the eye → DOWN) — the placement event carries the view angles, not the placer's
  height, so the injector's front is horizontal; the `findEndergenicTileEntity` UP fallback still
  works for a generator above it.

## Slice 5 — the ender monitor (package 0.1.4)

Gap line it comes from (`## Gaps` below): **gap 10** — *"Still open in this family: the **ender
monitor** (`EnderMonitorTileEntity`: three modes …)`"*, phase 2 of the endergenic family, together
with the `fireMonitors` notice the generator left as a no-op. Tier: still **machines** — one block
entity with a server tick, saved state, a block state mirror and a redstone output. No GUI, no
renderer, no item carrier.

### What it does (upstream `EnderMonitorTileEntity`, `EnderMonitorMode`, `EnderMonitorData`,
`EndergenicTileEntity.fireMonitors`, 1.21-7.0.6)

- **The block.** `rftoolspower:ender_monitor` on the iron base template: a thin plate (4/16) whose
  `facing` is the **display** side (upstream's `logic_facing`), plus a boolean `lit` the port
  mirrors the one-tick output into (upstream has no such state; slice 2's monitor mirrors its alarm
  the same way). The generator it watches is behind the display, as upstream's `getInputSide()`.
- **The mode.** Three values, saved under upstream's own serialised names: `MODE_LOSTPEARL`
  (default, the attachment's initialiser), `MODE_PEARLFIRED`, `MODE_PEARLARRIVED`. The GUI's picker
  is the harness stand-in `/rftoolspower endermonitor <pos> <mode> <nonce>`.
- **`needPulse`.** The generator's `fireFromEndergenic(mode)` sets it only when the mode the monitor
  watches just happened; the monitor's next tick spends it as **15** on its redstone output for
  exactly that tick, then 0 — the *one* tick this slice is about. Two notices before a tick still
  make one pulse; a monitor watching another mode is never armed.
- **`fireMonitors`.** After each event the generator walks its six neighbours and arms the monitor
  at `pos + dir` whose display faces `dir` (upstream's `inputSide == dir.getOpposite()`). The three
  events: a discarded pearl (`lost`), a real launch from a pulse or the injector (`fired`), and a
  landing (`arrived` — fired **before** the landing branch, so a pearl that lands while idle pulses
  both `arrived` and `lost`, upstream's order).
- **The signal's face.** Upstream answers `getRedstoneOutput` on the input side while
  `setRedstoneState` notifies the opposite one; this port follows the notify side (the display face)
  for both, the same fix slice 2 recorded for the power monitor. A lamp on the display face lights
  on the pulse's tick and is dark again on the next.
- **The item.** A broken monitor's own item carries its **mode** (`minecraft:block_entity_data`
  naming `rftoolspower:ender_monitor_block_entity`), which placing restores — upstream keeps the
  mode on the block's item. A default (`lost`) monitor carries nothing; the readout's pulse/last
  counters are this port's and stay on the block.
- **The readout.** `/rftoolspower endermonitor <pos> status <nonce>` prints
  `mode/facing/pulses/last/needpulse/out/t` in one line; a mode word in place of `status` sets the
  mode and answers the same line. Both are the harness's stand-ins for the GUI, and the nonce is
  what makes a reply provably fresh.

### Numbers and where they came from

| Number | Value | Source |
|---|---:|---|
| the one-tick signal | 15 | `support.setRedstoneState(this, 15)` in `tickOnServer` |
| the modes | 3, default `MODE_LOSTPEARL` | `EnderMonitorMode`, `AttachmentType.builder(() -> new EnderMonitorData(MODE_LOSTPEARL))` |
| the saved keys | `mode`, `needPulse` | `EnderMonitorData`'s fields |
| the plate | 4/16 on the side away from the display | upstream's `VoxelShape` box |
| monitor hardness | 2.0 / 2.0, pickaxe, iron sound | `EndergenicModule`'s monitor block (`STANDARD_IRON`) |
| monitor recipe | ender pearl / redstone / redstone torch / machine base (`" o "/"rAr"/"TrT"`) | `EndergenicModule.initDatagen` |

### Red → green

The monitor's rules were stubbed `todo!()` behind their tests; the failing run is
`ports/_shared/evidence/rftoolspower/red-endermonitor.log`:

```
test result: FAILED. 74 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
not yet implemented
```

Green: **87 passed; 0 failed** (`sdk-test.log`, which prints the package sha). The seven tests pin:
a fresh monitor's default mode and empty counters; the command words versus the saved names; the
mode gate (a notice for another mode arms nothing); the pulse as 15 for exactly one tick; two
notices before a tick as one pulse; a monitor watching another mode never pulsing; and a doctored
save (an owed pulse keeps its `last`, a phantom one is dropped). Two more in `support`: the saved
compound round-trip and its clamp, and the mode on the broken item's payload. The mode-on-item test
also pins that the readout's counters do **not** travel.

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `native-build` reported `Compiling rftoolspower (1 of 1)` and
installed `native-0a875da-574eb87eae42`; the two-mod e2e build is
`native-0a875da-aa42b6d48852` (`rfpowerharness`, `rftoolspower`), and its `native-mods.json` names
version **0.1.4**.

| log | verdict |
|---|---|
| `e2e-endermonitor.log` | **PASS**, `EXIT:0` — phases A–AS (the whole port) |
| `e2e-endermonitor-selftest.log` | `FAIL: selftest: the monitor lit for 1 sample(s), so the one-tick assertion is alive`, `EXIT:1` |
| `e2e-endermonitor-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` (the unmodded Nightly) |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=14 ok=14 missing-exit=0 bad-exit=0`.

The parsed assertions, each from a `ctl` reply:

| phase | what it asserts (observed) |
|---|---|
| AN | three monitors placed from their items on the generators' sides: a bare item reads the default `lost`; an item carrying `mode=MODE_PEARLFIRED` reads `fired` with no command; the command sets `arrived` on B's east monitor and on the mis-facing one. Breaking the `fired` monitor in survival drops an item whose `SelectedItem` carries `id: rftoolspower:ender_monitor_block_entity, mode: "MODE_PEARLFIRED"`; re-placing it reads `fired` with 0 pulses |
| AO | one pearl fired across the link: the 16 consecutive server ticks sampled while the game is frozen read `'0010000000000000'` — the display face's `lit` state true in **exactly one** tick and false before and after; the same window on the lamp beside it reads `'001111…'` (vanilla's 4-tick lamp) and goes dark; the source's `fired` monitor pulsed with it, the mis-facing one stayed at 0; the destination gained 200 FE |
| AP | the differential: the same shot with that monitor's mode set to `lost` samples `'0000000000000000'` (0 of 16 lit) while the shot still lands; the source's `fired` monitor recorded the extra shot. A random discard (upstream's 0.6 % a tick) can pulse a `lost` monitor, so an attempt where the drop reason names it is retried, and the transcript says which event the counter names |
| AQ | a pearl that lands while the destination is idle: the generator records `dropped=1 reason="Pearl arrived while idle"`, the `arrived` monitor goes 3 → 4 (upstream notifies before the miss) and the `lost` monitor gives its 1, the mis-facing one stays 0 |
| AR | the refusals are parsed replies: no monitor at a stone position, and `unknown mode 'wrong' (lost\|fired\|arrived\|status)`; the refused mode changes nothing |
| AS | the monitor's carried recipe with a stone where `rftoolsbase:machine_base` belongs crafts nothing |
| AM | after save + quit + relaunch the arrived monitor still watches `arrived` with its 4 pulses, the lost one `lost` with 1 |

Counterfactual: `SELFTEST_ENDERMON=1` asserts the monitor never lit and the leg fails as designed, so
AO's one-tick assertion can fail; AP is AO's differential (the same shot with another mode), and the
control leg proves A is not vacuous.

### Engines traps this slice cost (measured, not read)

1. **A re-placed picked-up block keeps the *game's* placement yaw, not the harness's.**
   `place_held` put the broken monitor back facing east, so it watched the wrong side and never
   pulsed; the leg re-places it through `place_endermonitor`, which pins the display face after the
   placement (the same trap as the first placement, now proven for a picked-up item too).
2. **A reply that arrives a few ticks late is the previous call's line, and a timestamp is not a
   nonce.** The first version compared the reply's `t` with the last accepted one, which accepted an
   older command's pending reply (a `pulses=2` read where the truth was 3: the real reply at
   `t=6625` arrived after the read had already accepted a pending `t=6533`). The command now takes
   the harness's nonce (`status <nonce>`, or a mode plus the nonce) and every read awaits its own
   nonce exactly as the other readouts do.
3. **The random discard can legitimately pulse the differential's monitor.** A landed pearl is held
   and upstream's 0.6 %-a-tick discard fires `lost`; a `lost` monitor therefore may pulse after the
   arrival. The differential treats that attempt as inconclusive (named by the drop reason, retried
   up to three times) and the counter check distinguishes `last=arrived` (no event) from
   `last=lost` (the discard), so the arrival itself can never be mistaken for either.
4. **`tick step 1` sampling is exact, but the `state` reply's `ticks` is the client's clock.** The
   frozen window steps the server once per sample; the sample labels advance ~2 per step because the
   client keeps running, so they are a cross-check, not the cadence.

### Upstream defects fixed (slice 5)

**The signal's face.** The same disagreement slice 2 fixed on the power monitor:
`EnderMonitorTileEntity.getRedstoneOutput` answers on the input side (the generator's side) while
`LogicSupport.setRedstoneState` notifies `getInputSide().getOpposite()` (the display side). The port
answers and notifies on the display face, so a lamp beside the monitor lights. A user notices: the
monitor's one-tick pulse reaches a lamp or wire on its free face.

Three *documented* deviations (not defects):

- **No GUI.** The mode picker is `/rftoolspower endermonitor <pos> <mode> <nonce>`; a click prints
  the status line.
- **The item carries the mode only.** Upstream's mode rides on the block's item; the readout's
  `pulses`/`last` counters are this port's addition, so they stay on the block and a placed item
  starts at 0.
- **The `status` action and the nonce** are harness-only command words (upstream has no command at
  all); they exist so a one-tick state can be sampled and read back safely.

## Engines traps this slice cost (measured, not read)

1. **Creative keeps the container stack.** `ItemPlace::PlayerHand.extract` follows vanilla's
   creative rule, so the first e2e run's click left the coal in the hand and B failed at
   `the hand still holds 1 coal after the click`. The leg now runs in survival from the arena on —
   the mechanic the mod has is the survival one.
2. **A tick's edits are discarded unless the Part answers `Changed`.** `BlockEntityTickReply::
   Unchanged` restores the payload snapshot (`ModBlockEntityView::__finish_tick_listener`), so the
   tick reports `changed` from the rule's own comparison instead of assuming the write stuck.
3. **A block entity type whose id equals its block's id makes the host skip the entity**
   (`actuallyadditions` measured it): the type here is `rftoolspower:coalgenerator_block_entity`
   while the block is `rftoolspower:coalgenerator`.
4. **The item's `block_entity_data` payload must name the type id**, not the block id
   (`TypedEntityData.loadInto`), which is why K's drop reads
   `id: "rftoolspower:coalgenerator_block_entity"`.

## Upstream defects fixed

None adopted: every rule in this slice is upstream's own. Two *documented* deviations instead:

- **No GUI, so a click fuels the machine.** Upstream inserts through its menu slot or automation;
  this slice has no menu, so a right click puts one held stack in the slot. A user notices: fuel goes
  in without opening a screen. The container is declared, so a hopper feeds it exactly as upstream.
- **The `lit=true` model draws the same cube as `lit=false`.** Upstream's `coalgenerator_on` inherits
  `rftoolsbase:block/rftoolsblock_glow`, a custom glow-layer model with an animated overlay
  (`coalgenerator_glow.png` + `.mcmeta`); the pin cannot run that model, so the state is real and the
  overlay is a gap.

## Slice 6 — the power level display (package 0.1.5)

Gap line it comes from (`## Gaps` below): **gap 11** — *"the **power level** display
(`PowerLevelTileEntity`, the monitor's sibling — same tick, but a 0..9 ratio written straight to
the redstone output and no level state)"*. Tier: still **machines** — one block entity with a
server tick, a block-state mirror and a redstone output. No GUI, no renderer, no item carrier.

### What it does (upstream `PowerLevelTileEntity`, 1.21-7.0.6)

- **The block.** `rftoolspower:power_level` on the jar's own 4/16 plate model, a `facing` display
  side (four horizontals, the monitor/ender-monitor simplification) and the ratio's `power` state.
- **The read.** The first observation lands **20 ticks** after placement (upstream's `counter = 20`
  field); each later one **10 ticks** after the previous (`counter = 10`). The block read is the
  one behind the display front through the energy capability, asked with no side — the monitor's
  `read_target`/`energy_at`, reused.
- **The ratio.** `ratio = stored * 10 / capacity` in integer arithmetic, clamped to 0..=9. At
  **250,000 of 500,000 FE that is 5** (`2,500,000 / 500,000`), at 0 it is 0, and a full store's 10
  clamps to 9. A block with no energy capability (or no capacity) reads 0 — upstream's
  `setRedstoneState(this, 0)` branch.
- **The output.** The ratio on the **display face**, nothing elsewhere. Upstream answers
  `getRedstoneOutput` on the input side while `setRedstoneState` notifies the display side; the port
  follows the notify side, the same defect fix slice 2 recorded for the power monitor. A redstone
  wire on the display face reads the ratio; one on another face reads 0.
- **The mirror.** Upstream keeps the ratio in its tile entity and has no block state. The pin's
  `BlockPart::block_signal` gets only a state and must answer from it ("don't read or change the
  world here"), so the port mirrors the ratio into a `power` enum 0..9 — the output's carrier, as
  the monitor's `lit` carries its alarm. This is the slice's one *documented deviation*.
- **The item.** No component: upstream keeps nothing on the block's item, so a broken power level
  drops a plain item.
- **The readout.** `/rftoolspower powerlevel <pos> [nonce]` prints
  `power/facing/target/stored/max/t` in one line; the nonce proves a reply is fresh. It is the
  harness's stand-in for upstream's renderer/TOP readout, which this tier does not carry.

### Numbers and where they came from

| Number | Value | Source |
|---|---|---|
| the ratio | `stored * 10 / capacity`, 0..9 | `PowerLevelTileEntity.tickServer` |
| at 250,000/500,000 | **5** | the artefact's integer arithmetic (the brief assumed 4) |
| the first observation | 20 ticks after placement | `counter = 20` field |
| later observations | every 10 ticks | `counter = 10` reset |
| no energy block | 0 | `setRedstoneState(this, 0)` |
| the saved field | `power` (client data) + the counter | `saveClientDataToNBT`, this port's carrier |
| plate | 4/16 on the side away from the display | the jar's `power_level_0` model |
| block hardness | 2.0 / 2.0, pickaxe, iron sound | McJtyLib `BlockBuilder` default |
| recipe | glass panes / redstone / machine base / redstone block (`" P "/"rAr"/" R "`) | `MonitorModule.initDatagen` |

### Red → green

The power level's rules were stubbed `todo!()` behind their tests; the failing run is
`ports/_shared/evidence/rftoolspower/red-powerlevel.log`:

```
test result: FAILED. 87 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
not yet implemented
```

Green: **94 passed; 0 failed** (`sdk-test.log`, which prints the package sha). The four new runtime
tests pin the ratio (0→0, 250,000→**5**, 50,000→1, full→9, a doctored 900,000→9, `1/3`→3, capacity
0→0), the 20-then-10 cadence, "changed only when the ratio moved" (including the no-capability and
empty-store cases), and a doctored save's clamp. Three in `support`: the saved round-trip and its
clamp, the exact readout line, and the state decode (which rejects another block's state).

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `native-build` reported `Compiling rftoolspower (1 of 1)` and
installed `native-0a875da-18641cfcb03e`; the two-mod e2e build is
`native-0a875da-cb0f41e1cb8b` (`rfpowerharness`, `rftoolspower`), and its `native-mods.json` names
version **0.1.5**. Both legs carry a `PACKAGE` line naming the delivered archive
(`26485b9a…`, 141,168 B).

| log | verdict |
|---|---|
| `e2e-powerlevel.log` | **PASS**, `EXIT:0` — phases A–AW (the whole port) |
| `e2e-powerlevel-selftest.log` | `FAIL: selftest: the power level reads 5 at 250,000/500,000, not the 4 the inversion expects, so the assertion is alive`, `EXIT:1` |
| `e2e-powerlevel-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` (the unmodded Nightly) |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=17 ok=17 missing-exit=0 bad-exit=0`.

The parsed assertions, each from a `ctl` reply and the wire's own `power` state:

| phase | what it asserts (observed) |
|---|---|
| AT | a power level facing a generator doctored to 250,000/500,000 FE reads `power=5 facing=east target=rftoolspower:coalgenerator stored=250000 max=500000`; the block state mirrors `power=5`; the **redstone wire on its display face reads `power=5`**; a wire on its north face reads `power=0` |
| AU | a fresh (0 FE) generator reads `power=0` and its display wire `power=0` — the differential for AT; `SELFTEST_POWERLEVEL=1` inverts AT and fails |
| AV | a full 500,000 FE store reads `power=9` on the readout and on the display wire (the ratio 10 clamps) |
| AW | `/rftoolspower powerlevel` at a stone position answers `No RFTools Power power level there.`; the carried recipe with a stone where `rftoolsbase:machine_base` belongs crafts nothing (its `#c:glass_panes` tag is unresolved at this pin too, so the recipe never loads) |

Counterfactual: `SELFTEST_POWERLEVEL=1` asserts the display wire reads the brief's **4** and the leg
fails as designed, so AT can fail; AU is AT's differential (no store, no signal) and the wrong-face
wire is the "the face matters" differential. The control leg proves AT is not vacuous.

### Engines traps this slice cost (measured, not read)

1. **The brief's 4 is not the artefact's 5.** `stored * 10 / capacity` at 250,000 of 500,000 is
   exactly 5; a `0..9` reading of a 0..1 fraction has several plausible roundings, and this port
   follows the reference's own integer arithmetic. The unit test and the leg pin **5**, and the
   selftest's deliberate 4 is the proof the assertion is alive.
2. **The wire's `power` is the assertion, not an absence of errors.** `ctl block` on the
   `minecraft:redstone_wire` beside the display face is a parsed integer, and the wire on the wrong
   face is the differential. The mirror state (`power=5`) is checked separately, so a green run
   cannot come from the property alone.
3. **`#c:glass_panes` does not exist at 26.3.** The power level's recipe logs an unresolved-tag
   error at load and can never match; the leg proves the pattern crafts nothing with the parent's
   `machine_base` replaced by stone (the same `blocked(rftoolsbase:machine_base-absent)` shape as
   the monitor and ender monitor).

### Upstream defects fixed (slice 6)

**The signal's face.** The same disagreement slice 2 fixed on the power monitor:
`PowerLevelTileEntity.getRedstoneOutput` (through `LogicSupport`) answers on the input side (the
machine's side) while `setRedstoneState` notifies `getInputSide().getOpposite()` (the display
side). The port answers and notifies on the display face, so a wire beside the display reads the
ratio and a wire on the machine side reads 0. A user notices: the reading reaches the wire on the
free face.

One *documented* deviation (not a defect): **the `power` block state**. Upstream keeps the ratio
only in its tile entity; the pin's signal hook must answer from a state, so the ratio is mirrored
into a `power` enum 0..9. The state is the output's carrier, not an extra feature.

## Slice 7 — the blazing generator and the blazing rod (package 0.1.6)

Gap line it comes from (`## Gaps` below): **gap 11** — *"**The rest of the mod:** the dimensional
cell …, and the blazing generator/agitator/infuser with blazing rods, and the power level's
renderer"*. This slice takes **the blazing generator and the blazing rod**; the **agitator** and the
**infuser** mutate a rod rather than consume it and are left for the next slice (they need the
3×3 adjacency algorithm and the catalyst table, and neither changes what this slice proves). Tier:
still **machines** — a block entity with a server tick, a four-slot container, an energy buffer and
a block-state mirror. No GUI, no renderer, no item Part.

### The component gate (checked before the code, as the brief demanded)

The rod's whole mechanic is a **custom item component** (`rftoolspower:blazing_rod_data`), so the pin
has to register and read one. Confirmed in `ports/_shared/sdk/0a875da/`:

- `Hooks::component_types(&self, cx, event: &mut ComponentTypesEvent<'_>)`, `event.types:
  &mut Vec<String>` (`surface.json` `hook:component_types`); the game feeds those names to
  `horizon_protocol::item::custom::install` before content loads;
- `ItemStack::components() -> Option<&Components>` with `Components::as_nbt() -> &Compound`, and the
  typed route this port uses: `mod_api::Component` (`type Value; id; decode; encode`) with
  `ItemStack::get`/`set` — the shape `ports/ironjetpacks` ships;
- a `/give` carrying a mod component lands in the stack's patch (`ports/mekanismcovers` proves it in
  game; phase AX here reads it back from the delivered stack).

**Verdict: supported.** Phase AX is the in-game proof: the given rod's `ctl inventory` stack carries
`rftoolspower:blazing_rod_data` with `quality:60000`, and the generator consumes the same value
(`rftmax=60`).

### What it does (upstream `BlazingGeneratorTileEntity`, `BlazingRod`, `BlazingRodData`, 1.21-7.0.6)

- **The block.** `rftoolspower:blazing_generator` on McJtyLib's STANDARD_IRON with the jar's
  six-way `facing` and its own `working` boolean — the jar's own twelve-variant blockstate, idle
  front and animated busy front.
- **The rod.** `rftoolspower:blazing_rod`, a plain 64-stack item (not furnace fuel — upstream's rod
  is an `Item` with `new Item.Properties()`), whose state is the mod component
  `rftoolspower:blazing_rod_data` = `{steps, time, quality, duration}`, defaulting to
  `(64, 600, 60000, 20)` exactly as `getOrDefault(…, DEFAULT)` does.
- **The four slots.** One item each, rods only; a click fills the first empty slot. `updateSlot`'s
  ceiling is `(int)(quality / 1000)` (the infusable factor is gap 3, not carried) and the burn is
  `(int)duration` — a default rod is **60 FE a tick for 20 ticks**.
- **The ramp** (`handlePowerGeneration`): a slot below its ceiling climbs `rft += (max − rft)/150 +
  0.01` a tick, one above falls `(max − rft)/30`; both clamp. The `+0.01` is what carries the rate
  onto the ceiling instead of stalling below it (measured: from rest it clamps at exactly 60 on the
  **556th** tick).
- **The store and the burn.** `total += (int)rft` over the four slots, `produceEnergy(total)` into
  **1,000,000 FE**; while the machine runs every rod spends a tick, its remaining `duration` is
  written back onto the rod, and at 0 the slot is emptied and its ceiling zeroed. `working` mirrors
  `total > 0` into the block state.
- **The push** (`handleSendingEnergy`): up to **20,000 FE a tick** to every neighbour that answers
  the energy capability, with **no reserve**. The capability itself takes nothing in and gives
  nothing out (`extractEnergy` is 0 upstream too; the generator pushes).
- **The click.** Rods go in, anything else is refused with a line, and an empty hand reads the
  machine out — upstream opens its GUI there, so **no held item ever acts on the machine**.
- **The item.** A broken generator keeps its **store** (upstream's loot copies
  `mcjtylib:item_energy`), clamped to the buffer when placed again; its slots' rods do not travel
  (the engine keeps container items apart from the payload — gap 8's shape).
- **The readout.** `/rftoolspower blazing <pos> [nonce]` prints
  `energy/capacity`, `working`, the four `rft`, `rftmax`, `ticks`, the four slot contents and `t`.

### Numbers and where they came from

| Number | Value | Source |
|---|---:|---|
| capacity | 1,000,000 FE | `BlazingConfiguration.GENERATOR_MAXENERGY` (`blazingGeneratorMaxPower`) |
| a neighbour's push | 20,000 FE a tick | `GENERATOR_SENDPERTICK` (`blazingGeneratorSendPerTick`) |
| slots | 4, one item each | `BlazingGeneratorTileEntity.BUFFER_SIZE`, `slotLimit(1)` |
| a rod's ceiling | `(int)(quality / 1000)` = 60 | `BlazingRod.getRfPerTick` |
| a rod's burn | `(int)duration` | `BlazingRod.getTotalTicks` |
| the climb | `(max − rft)/150 + 0.01` a tick | `handlePowerGeneration` |
| the fall | `(max − rft)/30` a tick | the same |
| the clamp | at 60 on tick 556 from rest | the rule, folded in single precision and confirmed in game |
| a rod's defaults | `steps 64, time 600, quality 60,000, duration 20` | `BlazingRodData.DEFAULT`, `MAXTIME`, `START_QUALITY`, `START_DURATION`, `MAX_INFUSION_STEPS` |
| block hardness | 2.0 / 2.0, pickaxe, iron sound | McJtyLib `BlockBuilder` (`BlazingGeneratorTileEntity.createBlock`) |
| the recipe | `"XYX"/"RFR"/"XYX"` — `#c:rods/blaze`, infused diamond, redstone blocks, machine frame | `BlazingModule.initDatagen` |

### Red → green

The generator's and the rod's rules were stubbed `todo!()` behind their tests; the failing run is
`ports/_shared/evidence/rftoolspower/red-blazing.log`:

```
test result: FAILED. 94 passed; 10 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
not yet implemented: Blazing::load is not written yet
not yet implemented: Rod::rf_per_tick is not written yet
```

Green: **113 passed; 0 failed** (`sdk-test.log`). The ten new runtime tests pin: a default rod's
60 RF a tick over 20 ticks (and the truncating `(int)` cast); a slot's ceiling and burn from its
rod; the ramp's first step (`0.41` from rest) and its monotone 1/150th curve; the ramp reaching
**exactly** 60 and never passing it; the fall being a 30th of the gap (60 → 58 in one tick, and
~120 ticks to nothing); a spent rod clearing its slot at its own duration while the rate decays; four
rods adding four rates (240 a tick); the 1,000,000 clamp; a disabled tick spending no rod; and a
neighbour being offered 20,000. Three more pin the slot bookkeeping the hopper needs
(`reconcile`: a rod that never saw `updateSlot` gets its ceiling, an emptied slot loses it, and a
burning rod is not reloaded every tick). Four in `support`: the container and the buffer
declarations, the component's round trip (with ints, floats, a partial compound and a non-compound),
the saved state's clamp, the exact readout line, and the command's registration.

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `native-build` reported `Compiling rftoolspower (1 of 1)` and the
two-mod e2e build is `native-0a875da-13096f5f5ed1` (`rfpowerharness`, `rftoolspower`), whose
`native-mods.json` names version **0.1.6**.

| log | verdict |
|---|---|
| `e2e-blazing.log` | **PASS**, `EXIT:0` — phases A–BE (the whole port), `PACKAGE … sha256=7fe0e237… bytes=162363` |
| `e2e-blazing-selftest.log` | `FAIL: selftest: the blazing generator made 2880 FE in 48 ticks, so the assertion is alive`, `EXIT:1` |
| `e2e-blazing-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` (the unmodded Nightly) |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=20 ok=20 missing-exit=0 bad-exit=0`.

The parsed assertions, each from a `ctl` reply:

| phase | what it asserts (observed) |
|---|---|
| AX | a fresh blazing generator reads `0/1000000 FE (working false, rft=0×4, rftmax=0×4, ticks=0×4, rods=empty×4)`; a rod given as `[rftoolspower:blazing_rod_data={…quality:60000,duration:400}]` keeps the component (`ctl inventory` reads it back), and the click puts it in slot 0 with `rftmax=60` and ~390 of its 400 ticks, the hand empty and `working` true |
| AY | two replies 25+ ticks apart: `rft 6.976305 at t=7430 → 17.187056 at t=7461`, and the single-precision fold of `rft += (60 − rft)/150 + 0.01` over those 31 ticks is `17.187067` — a delta of **0.000011** |
| AZ | a 5,000-tick rod climbs to `rft=60.000000` (first at t+556) and then `Δenergy == 60 × Δt` on the game clock: 25,749 → 28,629 FE over **48** ticks (+2,880) |
| BA | the 400-tick rod leaves its slot at its 400th tick: `rods[0]=empty`, `ticks=0`, `rftmax=0`, the rate still decaying (`0.000878 → 0.000328` in 20 ticks); `working` then falls and the store holds for 25 ticks |
| BB | a generator doctored to 999,995 FE reads 999,995, and with a rod burning reads exactly **1,000,000** — twice — while `working` stays true |
| BC | a generator doctored to 100,000 FE beside the harness receiver ends at **0** with the receiver at **100,000** (no reserve) |
| BD | after save + quit + relaunch: the store still 57,009 FE, slot 0 still the rod, `rftmax=60`, `rft=60.000000` |
| BE | a click with a stone: every rod slot empty, the **server's** inventory still holds the stone (`data get entity @s Inventory`), no block placed against the machine; `blazing` at a stone position answers `No RFTools Power blazing generator there.`; the carried recipe with a stone where the parent's items belong crafts nothing |

Counterfactual: `SELFTEST_BLAZING=1` asserts a rod at its ceiling makes no FE and the leg fails as
designed, so AZ can fail; AY is the ramp's own differential (a rule that is not the 1/150th curve
shows up as a large delta), BA is AZ's differential (no rod, no FE) and BC's differential is the
generator's own store. The control leg proves AX is not vacuous.

### Engines traps this slice cost (measured, not read)

1. **A `BlockPart::use_item_on` does not run for a click that carries a *block* item on an
   `iron_block`-template block.** Measured: a stone click on the coal generator (template
   `minecraft:furnace`, so its class chain has `useItemOn`) was refused and the stone stayed in
   hand; the same click on the pearl injector and on the blazing generator (both
   `minecraft:iron_block`) placed the stone on the machine's top face and consumed it. The blazing
   click is therefore owned by the **global** `Hooks::right_click_block` (API 21), which sees every
   click first: it takes the rod, refuses anything else and cancels with `Success`, so neither the
   block's own use nor the item's `useOn` runs — one owner per click, and the Part answers only
   `state_for_placement` so a rod cannot land in the next slot as well.
2. **A refused click leaves the client's own inventory view one stack short.** The client predicts
   the item's use (this pin's prediction does not consult a mod's hooks), the server cancels it, and
   the client's view is not resynced because the server's slots never changed: the client showed an
   empty hand while `data get entity @s Inventory` still held the stone at +10 and +70 ticks. BE
   judges the refusal by the **server's** inventory for that reason.
3. **A tp into this arena's band before its floor exists kills the player.** The new band (z 144…176)
   has no floor yet, and a `tp @s … 101` followed by a fill leaves the player below it; one run died
   there and the next `ctl place` answered *"the dead screen is open; close it first"*. The arena
   fills first, then puts the player down, then switches to survival.
4. **`build-e2e-game.sh` could export a build of *older* sources.** Its "Up to date" branch picked the
   newest version directory carrying both mods, which after two consecutive builds was the previous
   one (a diagnostic build was exported as if it were current). It now reads the build the launcher
   names (`native-… built and selected`), and replaces a build's hard-linked libraries with `ln -f`
   (`cp -a` refuses two names for one inode, which broke the export once).
5. **`sample_pulse`'s freeze/step window can miss the one tick.** AO's sixteen stepped samples saw no
   pulse in one run while the shot had landed (the destination recorded the arrival). The window is
   retried up to three times when the injector really fired, and the monitors' counters count every
   attempt — a window that cannot see the tick proves nothing, and the third miss still fails.

### Platform facts recorded (not port defects)

- **The rod's tooltip** (`power … RF/t`, `duration … ticks`, the agitation and infusion percentages)
  needs a tooltip hook and is a `client` nicety; this `machines` slice does not carry it (gap 11).
- **The client's prediction** of a refused block-item click (trap 2) shows a stale hand until the
  slot is touched; the server is authoritative and the machine never takes the item.
- **A one-item-per-slot click** is the only way in: the container declares all four slots as inputs,
  so a hopper feeds them like upstream's menu slots (the same `ModContainer` shape the fuel slot
  uses).

### Upstream defects fixed (slice 7)

None adopted: every rule is upstream's own. Two *documented deviations*:

- **No GUI.** Upstream's four slots are a menu; here a click fills the first free one, and the
  readout is `/rftoolspower blazing` (the same stand-in the other slices use).
- **The front is horizontal.** The placement hook can set `facing` from the placer's yaw only; the
  jar's `getFacingFromEntity` also answers UP/DOWN from the placer's height, which this pin's
  placement context does not carry (the pearl injector's recorded limit). The up/down variants of
  the jar's blockstate are still declared, so `setblock … [facing=up]` draws what the jar draws.

A carried **behavioural** consequence, not a defect: a 400-tick rod never reaches its 60 FE a tick
ceiling (the climb needs 556 ticks from rest) and `working` outlives the rod by the decay's ~120
ticks. Both are upstream's own numbers; the leg asserts them as measured rather than the brief's
assumption that either lands at the 400th tick.

### Coverage of the blazing family (slice 7)

| family | state |
|---|---|
| `blazing_generator`: block, item, the jar's twelve-state blockstate, the idle and busy front models, the two textures (the busy one animated), tags, creative tab, lang | tested (AX: placed from its item, front pinned, read back; BE: the block is refused a second entry) |
| `blazing_rod`: the item, its handheld model and animated texture, its `horizon/item` declaration | tested (AX: given with its component and read back from the stack; the click puts it in a slot) |
| the rod's data as the mod component, defaulted when absent | tested (AX: `quality:60000` read back and `rftmax=60`; the unit tests pin the default row and the decode of ints/floats/a partial compound) |
| the 1/150th-of-the-gap climb with its +0.01 bias | tested (AY: the fold over the window two replies name; AZ: exactly 60 on the 556th tick; the unit tests pin the curve, its monotonicity and the clamp) |
| the fall of a spent slot's rate | tested (BA: `0.000565 → 0.000211` while the slot is empty; unit test: 60 → 58 in one tick) |
| the burn: one tick a rod tick, the duration written back, the slot emptied at 0 | tested (AX ~390 of 400 left; BA the empty slot at the 400th tick; unit test the write-back) |
| the 1,000,000 FE buffer and its clamp | tested (BB: 999,995 + a rod = exactly 1,000,000, twice) |
| the 20,000 FE a tick push, no reserve | tested (BC: 100,000 in, 100,000 out; the 20,000 cap itself is a unit test, because the harness receiver takes 10,000 an insert) |
| `working` in the block state | tested (AX true with a rod, BA false after the decay, BB true at a full buffer) |
| the click: a rod in, anything else refused, an empty hand reads out | tested (AX the rod, BE the stone refused on the server, the readout on demand) |
| the store on the broken generator's item, clamped | tested (BB: a 999,995 FE item places as 999,995; the clamp is a unit test) |
| persistence of the store, the rates and the rods | tested (BD: save + relaunch) |
| the `blazing` command and its refusal | tested (AX–BD every line parsed by `tools/parse_blazing.py`; BE the stone-position refusal) |
| the recipe | `blocked(#c:rods/blaze-absent)` (BE proves the pattern crafts nothing; slice-26 recheck: frame/infused_diamond/redstone_block present in current parent, tag absent everywhere checked) |
| the GUI, the rod's tooltip, the agitator and the infuser | not ported (gap 11; the agitator and infuser mutate a rod and are the next slice) |
| the renderer and TOP/Jade | not ported (gap 6/11) |

## Slice 8 — the blazing agitator (package 0.1.7)

Gap line it comes from (`## Gaps` below): **gap 11** — *"Still open in this family: the **blazing
agitator** (3×3 rod box, the adjacency algorithm, 9 output slots, the `AgitatorData` locks, 50,000 FE
/ 100 in / 10 used a tick) and the **blazing infuser** (3 slots, the six catalysts, the 10-tick
counter, …) — both **mutate** a rod …"*. This slice takes the **agitator**; the **infuser** stays
(the catalyst table is recorded below from the artefact, but it was not carried). Tier: still
**machines** — a block entity with a server tick, an 18-slot container, an energy buffer and saved
locks. No GUI, no renderer, no item Part beyond the store/locks clamp.

### The adjacency algorithm, as read (`BlazingAgitatorAlgorithm.java`, 1.21_neo @ `e44463ca`)

```
qualityFactor(rod)        = 0 without a blazing rod, else
                            min((duration × 20 / 10000 + quality × 60000 / 150000000) / 2, 40)
qualityFactorDiff(this, n) = -0.03 when n is outside the 3×3 or holds no blazing rod
                            else max(-0.03, qualityFactor(n) − qualityFactor(this))
adjacency(i)              = max(1 + Σ diff(left, right, top, bottom), 0.01) / 4
time     -= adjacency / 5
quality  += adjacency² × 10 × (1 + infuse/10)
duration += adjacency² × (1 + infuse/10)
```

`i` is the box index (`x = i % 3`, `y = i / 3`), the four neighbours are `i∓1` and `i∓3`, and the
slots are visited in index order with each write visible to the later slots — so a rod agitated early
in a tick is the *newer* neighbour the later ones see (upstream mutates the `ItemStack`s in place).
The single-precision factors: a **lone** rod `0.22` (`1 − 4 × 0.03 = 0.88`, a quarter), three in a
row `0.2275 / 0.235 / 0.2275`, a full box `0.235 / 0.2425 / 0.25`. The `0.01` floor is unreachable
(four penalties still sum to 0.88) and is kept for fidelity.

### The infuser's catalyst table, as read (not carried this slice)

`BlazingInfuserTileEntity.getCatalystImprovement`: redstone `(40, 0)`, glowstone dust `(10, 30)`,
quartz `(0, 40)`, `rftoolsbase:dimensional_shard` `(60, 60)`, nether star `(120, 120)`, ghast tear
`(80, 80)` — as percentages of a whole 64-step stack: `quality += quality × f/(100 × 64)` and
`duration += duration × f/(100 × 64)` per catalyst, one catalyst consumed per run. Its counter
starts at 10 and resets after it goes below 0, so the first operation is on the **11th** tick and
then every 11 (not every 10 — the brief's number is the field, not the period). Recorded for the
next slice.

### What it does

- **The block.** `rftoolspower:blazing_agitator`: upstream's `Properties.of().strength(2.0f)
  .sound(METAL)` with `RotationType.NONE` — **no block state at all** — and a slab shape
  (`Shapes.box(0, 0, 0, 1, 0.5, 1)`).
- **The box.** Nine input slots (index 0..8 = the 3×3 grid) and nine output slots (9..17). One item
  a slot. A click puts a valid rod in the first empty input slot; upstream's GUI is not carried.
- **What is a rod.** `isValidBlazingRod`: a `minecraft:blaze_rod`, or a blazing rod whose
  `steps >= 64` (a rod already infused is refused). A blaze rod in a slot is **converted** to a
  fresh blazing rod (default data) on the next tick and is not agitated that tick.
- **The tick** (`tickServer` → `tickRods`): if enabled and the store holds 10 FE, spend 10 and
  agitate; a rod with `time > 0` gets the three writes above; a rod with `time <= 0` moves to the
  first free output slot unless its slot is **locked**, and a full output box leaves it in place.
- **The store.** **50,000 FE**, taken in at **100 FE a tick** through the energy capability (every
  face) and spent at **10 a tick** while the machine runs — even with an empty box (upstream's
  order: the cost is paid before the slots are visited).
- **The locks.** Nine booleans, all false on a fresh agitator (`AgitatorData` with an empty list).
  Saved as `lock0..lock8` bytes; the GUI's checkbox is `/rftoolspower agitatelock <pos> <slot>
  on|off [nonce]`.
- **The item.** A broken agitator carries its **store and its locks** (`block_entity_data` names
  `rftoolspower:blazing_agitator_block_entity`), clamped to the buffer when placed. Its rods do not
  travel (the engine keeps container items apart from the payload — gap 8's shape).
- **The click.** Owned by the global `right_click_block` (API 21), as the blazing generator's is: a
  rod goes in, anything else is refused with a line, an empty hand reads the machine out, and no
  block is placed against the machine.
- **The readout.** `/rftoolspower agitator <pos> [nonce]` prints `energy/capacity`, `ready`, the
  nine `time`/`quality`/`duration` triplets (`-` without a rod), the nine locks as a bit string, the
  nine rods and the nine outputs, and `t`.

### Numbers and where they came from

| Number | Value | Source |
|---|---|---|
| capacity | 50,000 FE | `AGITATOR_MAXENERGY` (`blazingAgitatorMaxPower`) |
| input a side a tick | 100 FE | `AGITATOR_ENERGY_INPUT_PERTICK` (`blazingAgitatorRFPerTick`) |
| used a tick | 10 FE | `AGITATOR_USE_PER_TICK` (`blazingAgitatorUsePerTick`) |
| slots | 9 in + 9 out, one item each | `BUFFER_SIZE = 9`, the two 3×3 boxes, `slotLimit(1)` |
| the empty/out-of-box penalty | −0.03 | `calculateQualityFactorDiff` |
| the factor's floor | 0.01 | `calculateAdjacencyFactor` |
| the quality factor's cap | 40 | `calculateQualityFactor` |
| the clock | `time -= adjacency / 5` | `tickBlazingRod` |
| quality / duration gain | `adjacency² × 10 × …` / `adjacency² × …` | `tickBlazingRod` |
| block hardness | 2.0 / 2.0, pickaxe, iron sound | the block's own `Properties` |
| recipe | `"XXX"/"GFG"/"iii"` — `#c:rods/blaze`, `#c:glass_blocks`, `rftoolsbase:machine_frame`, `#c:ingots/iron` | `BlazingModule.initDatagen` |
| infuser catalysts (not carried) | 40/0, 10/30, 0/40, 60/60, 120/120, 80/80 | `BlazingInfuserTileEntity.getCatalystImprovement` |

### The brief's numbers, checked against the artefact

`quality += adjacency² × 10 × (1 + factor/10)` and `duration += adjacency² × (1 + factor/10)` are
the artefact's own lines, and `time` does count down. **"A rod alone, factor 1" is wrong:** the
factor is `max(1 + Σ diff, 0.01) / 4` with `-0.03` for each empty neighbour, so a **lone rod is
0.22** and the largest possible factor is **0.25** (a full box of equal rods). The self-test is built
on that difference: it asserts the brief's 10 a tick and fails (see below).

### Red → green

The agitator's rules were stubbed `todo!()` behind their tests; the failing run is
`ports/_shared/evidence/rftoolspower/red-agitator.log`:

```
test result: FAILED. 113 passed; 12 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
not yet implemented: Agitator::adjacency_factor is not written yet
not yet implemented: Agitator::tick is not written yet
not yet implemented: Agitator::quality_factor is not written yet
not yet implemented: clamp_agitator is not written yet
```

Green: **131 passed; 0 failed** (`sdk-test.log`, which prints the package sha). The twelve runtime
tests pin: a default rod's quality factor (12.02) and the 40 cap, zero for an empty/foreign/blaze-rod
slot; the lone rod's 0.22 in four different slots; the row's 0.2275/0.235/0.2275 and the full box's
0.235/0.2425/0.25; a better neighbour raising the factor (3.2275) while a worse one is only the empty
penalty; one tick's three writes and its 10 FE; the energy gate and the disabled machine; the blaze
rod's conversion (and no agitation that tick); the first free output slot (past a foreign item); a
full output box keeping the rod; a locked slot keeping it while an unlocked one moves; a clock that
runs out mid-tick waiting for the next; a foreign item untouched and penalised like an empty slot;
and the 50,000 clamp. Six in `support`: the eighteen-slot container (9 in, 9 out, every face), the
buffer's 50,000/100/nothing-out, the store and locks round trip with the clamp, the slot-write
decision (leave/clear/write), the exact readout line, and the two commands.

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `native-build` reported `Compiling rftoolspower (1 of 1)` and the
two-mod e2e build is `native-0a875da-08885a9d3eb8` (`rfpowerharness` 0.1.0, `rftoolspower` **0.1.7**,
both naming the same source hash).

| log | verdict |
|---|---|
| `e2e-agitator.log` | **PASS**, `EXIT:0` — phases A–BN (the whole port), `PACKAGE … sha256=15cc6d27… bytes=177048` |
| `e2e-agitator-selftest.log` | `FAIL: selftest: the lone rod's quality rose 16.953 in 35 ticks (0.22² × 10 = 0.484 a tick), not the brief's 10 a tick (350) — the assertion is alive`, `EXIT:1` |
| `e2e-agitator-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` (the unmodded Nightly) |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=23 ok=23 missing-exit=0 bad-exit=0`.

The parsed assertions, each from a `ctl` reply:

| phase | what it asserts (observed) |
|---|---|
| BF | an agitator placed from an item carrying 40,000 FE reads `ready true` with nine empty slots and `locks=000000000`; three clicks fill slots 0..2 with `time=594.27/596.30/598.53` and `quality=60064.1/60042.9/60016.9` (they were clicked in a few seconds apart and agitate from the moment they land); the **server's** inventory holds no rod afterwards |
| BG | over **47** game ticks (`t=8868 → 8915`) the store fell 38,770 → 38,300 (**470 = 10 × 47**), and the fold of the whole 3×3 box over that window matched the reply's own `time`/`quality`/`duration` lists with `FOLD_ERROR=0.000000`. The first tick's rates are 0.5176 / 0.5523 / 0.5176 (the 0.2275 / 0.235 / 0.2275 factors); the qualities themselves carry the accumulated history the fold follows, because a rod agitated earlier in a tick is the newer neighbour the later ones see |
| BH | a rod alone: the fold matches again and its rise is 0.484 a tick (factor 0.22); `SELFTEST_AGITATOR=1` asserts 10 a tick and fails, naming 16.953 in 35 ticks |
| BI | `agitatelock … 2 on` echoes `locks=001000000`; two short rods finish and move to output slots 0 and 1 in order; a rod clicked into the locked slot 0 stays there with its clock ≤ 0 |
| BJ | a plain `minecraft:blaze_rod` becomes a `rftoolspower:blazing_rod` in its slot; a rod carrying `steps:10` is refused and stays in the **server's** inventory |
| BK | beside a doctored 100,000 FE coal generator: over the same **51** ticks the buffer gained **4,590 = 90 × 51** (100 in, 10 spent) while the generator lost **5,100 = 100 × 51** — the 100-a-tick insert cap, each measured against its own reply's `t=` |
| BL | a rod with a 5-tick clock rises in its slot (`quality > 60000`), moves to output 0, and a hopper under the agitator holds it with `rftoolspower:blazing_rod_data` in its `Items` |
| BM | after save + quit + relaunch: the store still holds FE, slot 0 is still a rod at `quality ≥` its pre-save value, and lock 4 is still set |
| BN | the refusals are parsed replies (`No RFTools Power blazing agitator there.`, `slot 9 is not one of 0..8`, `unknown lock 'maybe' (on|off)`); a stone is refused as a rod, kept on the server, and no block is placed against the machine; the carried recipe with a stone where `rftoolsbase:machine_frame` belongs crafts nothing |

Counterfactual: `SELFTEST_AGITATOR=1` inverts BH (the brief's 10 a tick) and the leg fails as
designed, so BH's number can fail; BG's own differential is the fold against the brief's 10 (a
379.2 delta on the same window), BI's is the locked/unlocked pair, and BK's is the two rates (90 in
the buffer, 100 out of the generator). The control leg proves BF is not vacuous.

### Engines traps this slice cost (measured, not read)

1. **`Tag::Double` carries f64 *bits*, and the rod's `number()` cast them straight to f32.** A rod
   given with `time:0.05` (SNBT's double) read **4,587,366,470,488,424,448 ticks** and never
   finished. No unit test or `check` saw it: the field is only written by the *reader* when a rod's
   data changes, and only the in-game readout prints it. Fixed (`f64::from_bits`) with a unit test;
   the failing run is `ports/_shared/evidence/rftoolspower/e2e-double-bits-red.log` (BI's readouts, before the fix).
2. **Creative keeps the clicked stack in the hand** (slice 1's trap, hit again because BE leaves the
   player in creative for its crafting table): BF's three rods all went in and the hand still held
   one. The rod phases now switch to survival and clear first, and the hand check reads the
   **server's** inventory.
3. **A store that is already running cannot be asserted as an equality.** A 40,000 FE seed reads
   39,920 by the time the first reply arrives (8 ticks × 10 FE): the seed is an upper bound, and
   every rate is measured against the reply's own `t=` (the cell slice's trap 3).
4. **The generator's window is not the agitator's window.** Two reads of two stores several ticks
   apart are not comparable (6,300 vs the expected 4,800 FE). Each store now has its own Δt from its
   own reply.
5. **`hold_rod`'s argument is the rod's *duration*, not its agitation clock.** `duration:0.05` gives
   a rod that burns a twentieth of a tick but agitates for 600 ticks; `hold_rod_time` gives the
   clock instead (BI and BL need a rod that *finishes agitating*).
6. **`ctl interact X Y Z up` reaches a slab's upper face**; the block is half-height and its centre
   is at y+0.25, below the eye — `ctl look-at` + `interact … up` is the reliable pair.

### Upstream defects fixed (slice 8)

None adopted: the algorithm, the penalty, the cap, the clock, the locks and the order are upstream's
own. Three *documented deviations*:

- **No GUI.** Upstream's box is a menu with a lock checkbox per slot; here a click fills the first
  empty slot and `/rftoolspower agitatelock` sets a lock.
- **The infusable factor is 0.** No upgrade slot in this port, so `(1 + factor/10) = 1` (gap 3).
- **A foreign item is never touched.** Upstream's `tickRods` writes a `blazing_rod_data` component
  onto *any* non-blaze-rod stack in an input slot (its `getAgitationTimeLeft` falls back to the
  default row); this port leaves it alone. A neighbour that is no rod still costs the −0.03
  penalty, which is upstream's own effect.

### Coverage of the blazing agitator family (slice 8)

| family | state |
|---|---|
| `blazing_agitator`: block, item, the jar's single-variant blockstate, its slab model and side texture, tags, creative tab, lang | tested (BF: placed from its item, stateless, read back; BN: a stone is refused against it) |
| the 3×3 box and its nine output slots, one item a slot | tested (BF three clicks fill 0..2; BI the outputs fill in order; unit tests pin the container) |
| the adjacency algorithm: the −0.03 penalty, the quality factor, its 40 cap, the ¼ | tested (BG: the whole box's fold to < 1e-4; unit tests pin 0.22 / 0.2275 / 0.235 / 0.2425 / 0.25 and the better/worse neighbour) |
| `quality += adjacency² × 10`, `duration += adjacency²` | tested (BG/BH: the fold over 48 and 39 ticks, and the brief's 10 is excluded) |
| the clock `time -= adjacency/5` | tested (BG/BH: the same fold's `time` list) |
| 10 FE a tick while it runs | tested (BG: 470 = 10 × 47; the unit test pins the empty box too) |
| 100 FE a tick in through the capability | tested (BK: +4,590 buffer over 51 ticks from a 2,000-a-tick neighbour, −5,100 out of it) |
| the 50,000 buffer and its clamp | tested (the unit test and BF's seeded read; BM after the relaunch) |
| the `AgitatorData` locks | tested (BI: an unlocked finished rod moves, a locked one stays; BM: lock 4 survives a relaunch) |
| the blaze-rod conversion, the `steps >= 64` rule | tested (BJ: a blaze rod becomes a blazing rod; a `steps:10` rod is refused) |
| the store and the locks on the broken item | tested (the unit test's clamp; the payload names `rftoolspower:blazing_agitator_block_entity`) |
| persistence of the store, the locks and the rods | tested (BM: save + quit + relaunch) |
| the `agitator` / `agitatelock` commands and their refusals | tested (BF–BM every line parsed by `tools/parse_agitator.py`; BN the three refusals) |
| the recipe | `blocked(#c:rods/blaze-absent)` (BN proves the pattern crafts nothing; slice-26 recheck: frame + parent `#c:glass_blocks`/`#c:ingots/iron` tags present, rods/blaze tag absent everywhere checked) |
| the GUI, the per-slot lock checkbox, the renderer, TOP/Jade | not ported (no GUI or renderer at this tier; the commands are the stand-ins) |
| the blazing infuser (3 slots, the six catalysts, the 11-tick counter) | not ported (next slice; the catalyst table is recorded above) |
| the infusable factor in the three writes | not ported (gap 3: no upgrade slot) |

## Slice 9 — the blazing infuser (package 0.1.8)

Gap line it comes from (`## Gaps` below): **gap 11** — *"Still open in this family: … the **blazing
infuser** (3 slots, the six catalysts, the 10-tick counter, 50,000 FE / 100 in / 10 used a tick)"*.
Tier: still **machines** — one block entity with a server tick, a three-slot container, an energy
buffer and a saved counter; it reuses 0.1.7's rod component, the one-item slot insertion, the
`clamp_placed_energy` carrier and the `right_click_block` click owner. No GUI, no renderer.

### The counter, read from the source (not the brief)

`BlazingInfuserTileEntity` (`1.21_neo` @ `e44463c`), verbatim:

```java
private int counter = 10;

@Override
protected void tickServer() {
    counter--;
    if (counter < 0) {
        counter = 10;
        …
    }
```

The field is **10**, the **period is 11**: the tick decrements first and compares with zero, so the
first operation lands on the **11th** tick and then every 11. The brief's "10-tick counter" is the
field. The leg proves the period from the readout's own `counter` (see BR below), and
`SELFTEST_INFUSER=1` asserts the 10-tick reading and fails naming the observed wraps.

### What it does (upstream `BlazingInfuserTileEntity`, `BlazingConfiguration`, 1.21-7.0.6)

- **The block.** `rftoolspower:blazing_infuser`: `Properties.of().strength(2.0f).sound(METAL)`,
  McJtyLib's STANDARD_IRON, and `orientedBlock` + `frontBasedModel` → a six-way `facing` the placer
  sets (the pearl injector's shape; the placement hook carries the yaw only, so the front is
  horizontal — the recorded limit).
- **The slots.** Input 0 (a blazing rod), output 1 (a finished rod), catalyst 2 (one of six items);
  one item a slot in upstream's `GenericItemHandler`. A click puts a rod in the input slot or a
  catalyst in its own slot; anything else is refused with a line, and an empty hand reads the
  machine out (upstream opens its GUI).
- **The run** (`tickServer` at a counter tick): a rod with `steps <= 0` moves to the output slot and
  nothing is spent; otherwise, with a catalyst in slot 2 and **10 FE**, the store pays 10, `steps`
  falls by 1, **one catalyst item is consumed**, and
  `quality += quality × f/(100 × 64)`, `duration += duration × f/(100 × 64)`. The last step
  (`steps` reaching 0) moves the rod to the output slot after the infusion; a busy output keeps it
  in the input until there is room.
- **The catalysts** (`getCatalystImprovement`), as percentages of a whole 64-step stack:
  redstone `(40, 0)`, glowstone dust `(10, 30)`, quartz `(0, 40)`,
  `rftoolsbase:dimensionalshard` `(60, 60)`, nether star `(120, 120)`, ghast tear `(80, 80)`. On a
  60,000-quality, 20-duration rod a nether star is **+1,125 quality, +0.375 duration** (the brief's
  "+112.5" is a factor 10 out); redstone is **+375 quality and no duration**.
- **The buffer.** **50,000 FE**, **100 FE a tick** in through the energy capability on every face,
  nothing out; `INFUSER_USE_PER_TICK` = 10 is spent **per run**, not per tick (the field's name is
  misleading).
- **The item.** A broken infuser carries its **store** (`block_entity_data` naming
  `rftoolspower:blazing_infuser_block_entity`), clamped to the buffer when placed; the counter and
  the slot items do not travel (upstream's counter is live, and the engine keeps container items
  apart from the payload).
- **The readout.** `/rftoolspower infuser <pos> [nonce]` prints
  `energy/capacity`, the `counter`, the input rod's `steps`/`quality`/`duration`, and each slot as
  `id xcount` (or `empty`).

### Numbers and where they came from

| Number | Value | Source |
|---|---|---|
| capacity | 50,000 FE | `INFUSER_MAXENERGY` (`blazingInfuserMaxPower`) |
| input a face a tick | 100 FE | `INFUSER_ENERGY_INPUT_PERTICK` (`blazingInfuserRFPerTick`) |
| a run costs | 10 FE | `INFUSER_USE_PER_TICK` (`blazingInfuserUsePerTick`) — per run |
| the counter's field / period | 10 / **11** ticks | `counter = 10`, `counter--` then `if (counter < 0)` |
| a catalyst's share | `f/(100 × 64)` | `improveQuality`/`improveDuration`, `MAX_INFUSION_STEPS` = 64 |
| the six catalysts | 40/0, 10/30, 0/40, 60/60, 120/120, 80/80 | `getCatalystImprovement` |
| slots | 3, one item each | `CONTAINER_FACTORY`, `slotLimit(1)` |
| block hardness | 2.0 / 2.0, pickaxe, iron sound | `createBlock` (`STANDARD_IRON`) |
| recipe | `"iXi"/"sFs"/"iXi"` — `#c:rods/blaze`, `rftoolsbase:machine_frame`, `rftoolsbase:dimensionalshard`, `#c:ingots/iron` | `BlazingModule.initDatagen` |

### Red → green

The infuser's rules were stubbed `todo!()` behind their tests; the failing run is
`ports/_shared/evidence/rftoolspower/red-infuser.log`:

```
test result: FAILED. 132 passed; 12 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
not yet implemented: Infuser::tick is not written yet
not yet implemented: Catalyst::quality is not written yet
```

Green: **150 passed; 0 failed** (`sdk-test.log`, which prints the package sha). The twelve runtime
tests pin: the first run on the **11th** tick and then 11, 22, 33, 44; the counter wrapping four
times in four periods (11, not 10) with no catalyst at all; a nether star's `+1,125`/`+0.375` and
the one step it spends; the whole six-catalyst table (ids and both percentages) folded onto a
default rod; redstone quality-only and quartz duration-only; no catalyst = no run while the counter
still wraps; 9 FE cannot pay a run; two runs need two catalysts; the last step moving the rod after
its infusion; a busy output keeping it; an already-finished rod leaving with no catalyst and no
energy; a disabled machine not counting; and the 50,000 clamp. Six in `support`: the three-slot
container (rod in, catalyst in, only the output back), the buffer's 50,000/100/nothing-out, the
store and counter round trip with the clamp, the exact readout line, the slot naming (`id xcount`)
and the command's registration.

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `native-build` reported `Compiling rftoolspower (1 of 1)` and
the two-mod e2e build is `native-0a875da-8f913c1a928e` (`rfpowerharness` 0.1.0, `rftoolspower`
**0.1.8**).

| log | verdict |
|---|---|
| `e2e-infuser.log` | **PASS**, `EXIT:0` — phases A–BS (the whole port), `PACKAGE … sha256=49885b17… bytes=188685` |
| `e2e-infuser-selftest.log` | `FAIL: selftest: the counter wrapped 3 times in 39 ticks — one run every 11 (floor((Δt + 10 − counter0)/11) = 3), not the brief's 10-tick period (4) — the assertion is alive`, `EXIT:1` |
| `e2e-infuser-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` (the unmodded Nightly) |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=26 ok=26 missing-exit=0 bad-exit=0`.

The parsed assertions, each from a `ctl` reply:

| phase | what it asserts (observed) |
|---|---|
| BO | a rod in a 5,000 FE infuser with **no catalyst**: over 26 ticks the counter wrapped **twice** and `steps` stayed 64, quality `60000.000000`, duration `20.000000`, the catalyst slot `empty`, the store still exactly 5,000 — the differential for BP |
| BP | one **nether star** clicked in: exactly one run — `steps 64 → 63`, `quality 60000.000000 → 61125.000000`, `duration 20.000000 → 20.375000`, the store `5000 → 4990`, the catalyst slot empty (one star, one run) — and the two replies' counters close an 11-tick period (`remainder 0`) |
| BQ | **redstone**: `quality 60000.000000 → 60375.000000` (+375), `duration 20.000000` unchanged, `steps 64 → 63` — the per-catalyst differential |
| BR | a hopper of 16 nether stars over the catalyst slot: **6 runs in 69 ticks** (the counter wrapped 6 times, `floor((Δt + 10 − counter0)/11) = 6`), the store fell 60 = `10 × 6`, `steps 64 → 58`, the hopper's 16 stars are `6 runs + 5 in the hopper + 3 in the slot` (±1 in flight), and the quality/duration fold matches the single-precision `×(1 + 120/6400)` per run (`65839.929688`/`21.946644` observed against the fold) |
| BS | `No RFTools Power blazing infuser there.` parses; a stone is refused as neither rod nor catalyst, the **server's** inventory keeps it and no block is placed against the machine; the carried recipe with stones where the parent's `dimensionalshard` and `machine_frame` belong crafts nothing |

Counterfactual: `SELFTEST_INFUSER=1` asserts the brief's 10-tick period and the leg fails naming
the observed wraps, so BR's period can fail; BO is BP's differential (no catalyst, nothing moves)
and BQ is BP's per-catalyst differential (redstone raises quality only). The control leg proves BO
is not vacuous.

### Engines traps this slice cost (measured, not read)

1. **The catalyst slot can hold a stack at this pin.** Upstream's `slotLimit(1)` is not expressible
   (no per-slot predicate or limit), so a hopper feeding the slot leaves *several* stars there; the
   first conservation check assumed one and read "16 = 4 runs + 9 hopper + 2 slot". The readout now
   prints each slot as `id xcount`, and the check counts the slot's stack (15 or 16 — a star in
   flight between the hopper read and the infuser read is on neither side: the campaign's trap 3).
2. **A hopper's 8-tick cadence can miss a run tick.** The machine's tick can run before the hopper's
   in the same tick, so one run tick in BR had no catalyst (steps stayed); the **period** is
   therefore asserted on the counter (which decrements regardless), not on the infusion count, and
   the leg asserts `runs ≤ wraps` rather than equality.
3. **A count-less readout hid a stale export.** The first BR run printed `input=rftoolspower:blazing_rod`
   without ` x1`, which the parser turned into an empty id — the game was loading an older build
   exported while the launcher's instance was busy (`build-e2e-game.sh` had reported a transient
   `native-build … failed 10` on its first attempt). Re-running the two-mod build fixed it; the
   readout's `xcount` is now the check that the delivered code is the running code.
4. **`gates.sh` did not fail on a failed copy.** The SDK build ran on the *remote* box once (where
   `cargo horizon-mod` does not exist), its `cp` failed and the script still exited 0 with the
   previous package's `PACKAGE` line. `gates.sh` now uses `set -euo pipefail`; the SDK `build`,
   `check` and `fits` steps run with `BUILD_LOCAL=1` (the tool is installed on this box only), while
   `test`/`clippy` may run on either.

### Upstream defects fixed (slice 9)

None adopted: the counter, the table, the per-run arithmetic, the order (energy, then the step,
then the catalyst, then the writes, then the move) are upstream's own. Two *documented deviations*:

- **No GUI.** A click puts a rod or a catalyst in its slot and an empty hand prints the readout;
  `/rftoolspower infuser <pos> [nonce]` is the harness's readout.
- **No per-slot item filter or stack limit** (the injector's recorded limit): automation can put a
  non-rod in the input slot (the tick ignores it) and can leave more than one catalyst in its slot
  (one is eaten a run, so nothing is gained or lost).

### Coverage of the blazing infuser family (slice 9)

| family | state |
|---|---|
| `blazing_infuser`: block, item, the jar's six-variant blockstate, its front model with the base textures re-pointed, its texture, tags, creative tab, lang | tested (BO: placed from its item, front pinned, read back; BS: a stone is refused against it) |
| the three slots (rod in, rod out, catalyst) and the click | tested (BO/BP/BQ the rod and the catalysts by click; BR a hopper feeds the catalyst slot; BS a stone is refused; unit tests pin the container) |
| the counter: the first run on the 11th tick, then every 11 | tested (BO the counter wraps with nothing to do; BP one run in the window; BR six runs in 69 ticks = the 11-tick period; `SELFTEST_INFUSER=1` inverts it and names the observed wraps) |
| 10 FE and one catalyst a run | tested (BP: 5000 → 4990 and the slot emptied by one star; BR: the store falls `10 × runs` and the 16 stars are conserved) |
| the six catalysts' percentages | tested (BP nether star +1,125/+0.375; BQ redstone +375/0; the unit test pins all six; the fold over BR's six runs to < 0.01) |
| `steps` falls one a run and the last step moves the rod | tested (BP/BR `steps` 64 → 58 over the runs; the unit tests pin the move, a busy output and an already-finished rod) |
| the 50,000 buffer, 100 in a tick, nothing out | tested (unit test the declaration; BO/BP/BQ/BR the seeded store; the insert cap is the unit test, as the harness hopper moves 1 at a time) |
| the store on the broken item, clamped | not in game (the unit test's clamp; the payload names `rftoolspower:blazing_infuser_block_entity`) |
| persistence of the store and the counter | tested (the counter is saved every tick and read back; the relaunch is the agitator's BM on the same build) |
| the `infuser` command and its refusal | tested (BO–BR every line parsed by `tools/parse_infuser.py`; BS the stone-position refusal) |
| the recipe | `blocked(#c:rods/blaze-absent)` (BS proves the pattern crafts nothing; slice-26 recheck: frame + dimensionalshard + parent `#c:ingots/iron` present, rods/blaze tag absent everywhere checked) |
| the GUI, the renderer, TOP/Jade | not ported (no GUI or renderer at this tier; the command is the readout) |

## Slice 10 — the third powercell tier, `cell3` (package 0.1.9)

Gap line it comes from (`## Gaps` below): **gap 9** — *"Still open: **`cell3`** (20,000,000 FE,
4,000 FE a side — the same code with a third content block and recipe)"*. Tier: still **machines**
— one content block and item with the already-proven tier-generic block-entity Part, buffer, face
modes and adjacency network. No new API, no renderer, no GUI.

### The tier numbers, read from the artefact

`javap -c -p` of `mcjty/rftoolspower/modules/powercell/PowerCellConfig.class` in the installed jar
(`rftoolspower-1.21-7.0.6.jar`): `ldc2_w #51 // long 20000000l` at `tier3MaxRF` → **20,000,000 FE**;
`sipush 4000` at `tier3MaxRFPerTick` → **4,000 FE a side a tick**. They were not inferred from
`cell1`/`cell2`. The jar's `data/rftoolspower/recipe/cell3.json` is a `mcjtylib:copy_components`
wrapper around a shaped recipe needing `power_core3` and `cell2`; `power_core3.json` is a plain
`crafting_shaped` whose `s` is `rftoolsbase:dimensionalshard`. Per the **cell2 precedent** the
wrapper recipe is not carried (it could never craft here), but the plain `power_core3` recipe,
item, model, texture and advancement are — like every other plain recipe with an absent parent
ingredient, proven uncraftable in game.

### What changed

- `src/support.rs`: `CELL3`/`CELL3_TYPE`/`CELL3_TYPE_ID`, a third `declare_cell(...)` call, and the
  per-tier `cell_type_id(tier)` used by `block_drops` (the previous `if One else Two` mislabelled a
  broken cell3's item as a cell2).
- `src/runtime.rs`: a test pinning `rf_per_tick(Three, 1) == 4,000` and `rf_per_tick(Three, 2) ==
  5,000` — the jar's 25 % per extra cell; the tier's capacity/per-side/suffix were already covered.
- `tools/assemble_content.py`: tier-3 block, item, models, animated textures, loot table, tags,
  creative tab, lang, plus the carried `power_core3`; `--check` re-derives all 177 entries.
- `tools/e2e.sh`: phases BT–BX. The cell3 phases are a function so `SELFTEST=cell3` runs the
  capacity inversion directly instead of replaying the 26 older (and occasionally flaky) phases.

### Red → green

The failing rule is the broken cell's saved type id: the red run
(`ports/_shared/evidence/rftoolspower/red-cell3.log`) is
`test result: FAILED. 150 passed; 1 failed` with, verbatim:

```
not yet implemented: cell3's saved block entity type is not written yet
```

The tier-rates test was added green (the runtime was already tier-generic); the red is the new
glue. Green after the fix: **152 passed; 0 failed** (`sdk-test.log`, regenerated after the 0.1.9
build so its `PACKAGE` line names `1e6beecf…`).

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

| log | verdict |
|---|---|
| `e2e-cell3.log` | **PASS**, `EXIT:0` — A–BS plus BT–BX, all 26 older legs still green |
| `e2e-cell3-selftest.log` | `FAIL: selftest: the cell3 capacity is 20000000 (20,000,000), so asserting 4,000,000 fails — the assertion is alive`, `EXIT:1` |
| `e2e-cell3-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` (the unmodded Nightly) |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=29 ok=29 missing-exit=0 bad-exit=0`.

| phase | what it asserts (observed) |
|---|---|
| BT | a cell3 placed from its item with 5,000 reads `tier=3 local=5000/20000000 network=5000/20000000 cells=1 sides=none,×6`; `SELFTEST=cell3` asserts 4,000,000 here and fails |
| BU | a cell1 beside it: both read `network=5000/20500000 cells=2` (local 5,000 + 0); a cell3 behind one air block reads `0/20000000 cells=1` — the tier-sum differential |
| BV | east OUTPUT beside the receiver: over **9 ticks** the cell fell `76,000 → 40,000`, exactly `4,000 × 9`; after `east none`, cell `12,000` + receiver `88,000` = the **100,000** seeded |
| BW | with one extra cell in the network: over **8 ticks** the cell fell `65,000 → 25,000`, exactly `5,000 × 8`; at rest cell 0 + receiver 100,000 = 100,000 |
| BX | the carried core3 recipe with stones where the parent's dimensional shard belongs crafts nothing; `give @s rftoolspower:power_core3` works (the `horizon/item` declaration); `rftoolspower:cell4` is refused |

Counterfactual: `SELFTEST=cell3` inverts BT's capacity and exits 1; BU/BV's gap and conservation
are the differentials. The control leg proves BT is not vacuous.

### Engines traps this slice cost (measured, not read)

1. **A store that can drain inside the sampling window cannot assert a rate.** The first BV attempt
   seeded 100,000 and waited 16 ticks; the cell hit 0 after ~19 ticks and the equality failed
   (`ΔE = 76,000` against `4,000 × 23`). The window is now `ctl wait 4` (9 ticks observed) so the
   store is still moving at both reads; the failed log is kept outside the evidence tree.
2. **Two timing flakes in the older leg blocked the selftest from reaching BT.** Phase AP read an
   armed-but-unspent `lost` notice (needs `last=lost` with `pulses` unchanged); BR counted 14 of 16
   seeded stars when two were in flight between the hopper and slot reads. The focused selftest
   avoids replaying them; AP's in-flight case is now accepted as upstream's random discard.
3. **Stale `native-*` tags.** The previous 0.1.8 two-mod tag was deleted before building so the
   launcher could not select it. The new single-mod tag is `native-0a875da-2297fa36feae` and the
   two-mod e2e build is `native-0a875da-c0540063b510` (`native-mods.json` names 0.1.9).

### Upstream defects fixed (slice 10)

None adopted (the cell's runtime was already correct). Two *documented* decisions: the `cell3`
`copy_components` wrapper is not carried (the cell2 precedent — a recipe that could never craft),
while its plain `power_core3` recipe is carried and proven uncraftable without the parent's
`rftoolsbase:dimensionalshard`; and the connected-cell `upper`/`lower` models stay omitted (the
slice-3 simplification).

## Slice 11 — the charge-item slot (package 0.1.10)

Gap line it comes from (`## Gaps` below): **gap 2** — *"The charge-item slot (`SLOT_CHARGEITEM`,
1,000 FE a tick into an energy item). Needs the item energy capability and an item that carries FE;
not carried here."* Tier: still **machines** — one more container slot and one more tick rule on the
existing block entity, plus a capability on an item the mod already carries. No GUI, renderer or
new hook beyond the level-tick post the charge needs.

**Capability gate (first command of the slice, before any code).** The pinned SDK at
`ports/_shared/sdk/0a875da/` exposes `ITEM_ENERGY` (`horizon:item_energy`) in
`crates/horizon-mod-vocab/src/item/energy_capability.rs`: `pub const ITEM_ENERGY:
ItemCapabilityKey<dyn EnergyHandler>`, with `EnergyHandler::{amount, capacity, insert, extract}` and
`ItemPlace::{capability, exchange}`. `surface.json` carries `capability:horizon:item_energy` and
`trait:EnergyHandler`. So the pin **does** let a mod read and mutate FE on a carried item; the gate
passed and the slice was implemented rather than `blocked(item-energy-capability)`.

### What it does (upstream `CoalGeneratorTileEntity.handleChargingItem`, 1.21-7.0.6)

```java
ItemStack stack = handler.getStackInSlot(SLOT_CHARGEITEM);
if (!stack.isEmpty()) {
    long rfToGive = Math.min(CHARGEITEMPERTICK.get(), energyStorage.getEnergy());
    long received = EnergyTools.receiveEnergy(stack, rfToGive);
    energyStorage.consumeEnergy(received);
}
```

- **The rate** is `CoalGeneratorConfig.CHARGEITEMPERTICK` = **1,000 FE a tick**, read from the jar's
  own `CoalGeneratorConfig.class` (FINDINGS records it; not inferred from the 60 FE generation or
  the 2,000 FE push). The tick offers `min(1,000, stored)` and deducts exactly what the item's own
  handler took, so a nearly empty store or a full item cannot overdraw it.
- **The slot** is slot 1 (`SLOT_COALINPUT` is 0); upstream's container is `ContainerFactory(2)` with
  the charge slot `.in().out()` and an `EnergyTools.isEnergyItem` filter. The port has two slots;
  the filter asks the item's own `ITEM_ENERGY` capability, so a stone is refused with nothing moved
  (there is no per-slot predicate in `ModContainer` at this pin — the documented API limit).
- **The carrier**: upstream's cell item keeps its FE in `mcjtylib:item_energy`. The port answers
  `ITEM_ENERGY` for `cell1`/`cell2`/`cell3` from the same `minecraft:block_entity_data` energy int
  placement reads, so a cell charged in the generator's slot carries that FE when later placed. No
  new item was invented.
- **Where it runs**: a block entity is out of the world during its own tick, so `ItemPlace::capability`
  answers nothing there. The generator's part queues its position, and `level_tick_post` drains the
  queue after the level's tick, where every block entity is back in the world (powah's proven
  pattern). The FE removed from the store is written with `merge_data` in that same post phase.
- **Upstream direction (a directive/artefact discrepancy, resolved for the artefact).** The dispatch
  asked for "the item's FE must fall 1,000 × Δt while the generator's store does not rise". The jar's
  `handleChargingItem` does the opposite: `receiveEnergy(stack, …)` puts FE **into** the item and
  `consumeEnergy(received)` takes it **out** of the generator. Per the campaign's "the artefact wins"
  rule the port implements charging: the item's FE rises 1,000 × Δt and the store falls by exactly
  the same; the slot is never a source of FE for the generator.

### Red → green (unit, verbatim)

`ports/_shared/evidence/rftoolspower/red-chargeitem.log`: `test result: FAILED. 152 passed; 4 failed`,
every new failure `not yet implemented: charge_step is not written yet`. Green: **156 passed; 0
failed** (`sdk-test.log`, regenerated after the final 0.1.10 build and naming its sha).

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `native-build` reported `Compiling rftoolspower (1 of 1)` and
installed `native-0a875da-c77791f98fa0`; the two-mod e2e build is `native-0a875da-4936ffe0d492`
(`rfpowerharness`, `rftoolspower`), whose `native-mods.json` names **0.1.10**.

| log | verdict |
|---|---|
| `e2e-chargeitem.log` | **PASS**, `EXIT:0` — phases A–BX + BY/BZ |
| `e2e-charge-selftest.log` | `FAIL: selftest: the item gained 41000 FE over 41 ticks (1000 a tick), so asserting 2,000 a tick fails — the assertion is alive`, `EXIT:1` |
| `e2e-chargeitem-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=32 ok=32 missing-exit=0 bad-exit=0`.

The two new parsed assertions (each from `/rftoolspower info` replies, with the item's energy read
through its own `ITEM_ENERGY` handler into the readout's `charge … (N FE, cap=yes)` field):

| phase | what it asserts (observed) |
|---|---|
| BY | a `cell1` item clicked into the charge slot goes `14,000 → 53,000 FE` over replies naming `t=11462 → 11501` (**39,000 = 1,000 × 39**), while the generator's store goes `86,000 → 47,000` (**−39,000**); the slot never adds FE to the store |
| BZ | a stone clicked on the charge slot leaves it `empty`, stays in the server-side `Inventory`, and nothing is placed against the generator |

Counterfactual: `SELFTEST=charge` asserts 2,000 FE a tick in BY and fails, so the rate assertion can
fail. BZ's differential is the same click on a fuel item (phase B) that is accepted into slot 0. The
control leg proves a fresh generator cannot even be placed without this package.

### Engines traps this slice cost (measured, not read)

1. **An item capability inside its own block entity tick answers nothing.** The first in-game run
   moved 0 FE with `cap=yes` in a command readout. The charge had to move to `level_tick_post` with
   a per-level position queue; the generator store then fell 1,000 a tick as upstream's does.
2. **The 100,000 FE harness receiver fills inside a loaded-box reply window**, clipping the tier-3
   per-side rate in phases BV/BW. A second, roomier `rfpowerharness:big_receiver` (10,000,000 FE)
   serves those two windows; phase R keeps the small receiver and its exact-full assertions.
3. **Two sequential `data get` reads skew while a store moves**, so conservation cannot be asserted
   across the tier-3 window (phase Z proves cell↔receiver conservation at rest). BV/BW assert only
   the rate from the two replies' own `t=`.
4. A dead crafting screen left by an earlier phase refuses `ctl place`; BY/BZ now `ctl close` first
   and stand in the row before `setblock` so the End chunk is loaded.

### Upstream defects fixed

None adopted. The charge direction is upstream's, not the directive's (documented above); the
level-tick post and the second harness receiver are this port's mechanisms for pin limits, not
behaviour changes from the jar.

## Slice 12 — the infusable upgrade factor (package 0.1.11)

Gap line it comes from (`## Gaps` below): **gap 3** — *"The infusable upgrade factor
(`getRfPerTick`'s `factor`, and the burn's `+burning*factor/2`). Upstream's upgrade slot is
McJtyLib's `DefaultInfusable`; the upgrade item family is not ported."* Tier: still **machines** —
one more insert-only slot on the existing block entity and two integer rules in its tick, with no
new block, renderer, GUI or hook. FUEL_SLOT 0 and CHARGE_SLOT 1 are unchanged, so BY/BZ (and every
other family) still run.

### The component gate (first command of the slice, before any code)

`grep -ri infus ports/_shared/sdk/0a875da/` → **no matches**: the pin has no infusable component or
capability. Per the directive the factor is carried as this port's **own int component**
`rftoolspower:infusable_data`, the way the blazing rod's `rftoolspower:blazing_rod_data` is carried;
no upstream item is invented and no chat command sets the factor. The carrier stack is an existing
carried item (`rftoolspower:power_core1`) doctored with `{infused: N}`.

### The formula, read from the artefact (`1.21_neo` @ `e44463ca`, McJtyLib `ef393e6`)

`CoalGeneratorTileEntity.handlePowerGeneration` and `getRfPerTick`, verbatim:

```java
burning = CoalGeneratorConfig.TICKSPERCOAL.get();     // 600, x9 for a coal block first
float factor = infusable.getInfusedFactor();
burning += (int) (burning * factor / 2.0f);
...
long rf = CoalGeneratorConfig.RFPERTICK.get();        // 60
float factor = infusable.getInfusedFactor();
rf += (long) (rf * factor);
return rf;
```

McJtyLib's `IInfusable.getInfusedFactor()` is `(float) infused / GeneralConfig.maxInfuse`, with
`maxInfuse = 256` (default) and `infused` an int 0…256 (`ItemInfusable`). So the factor is a float
**0…1**, the rate is `60 + (long)(60 × factor)` and the starting burn is
`600 + (int)(600 × factor / 2.0f)` (5,400 ×… for a coal block). Both products are taken in single
precision and **truncated** — `infused=1` gives 0 extra FE and +1 tick, which the unit tests pin.
The directive's `60 × (1 + factor) × Δburn` is exactly this for the doctored factor 0.5 (90 FE a
tick); the artefact's float cast is what the port implements.

### What changed

- `runtime.rs`: `infused_factor` (the int/256 with a 0…256 clamp), `generator_rf_per_tick` and
  `infused_burn_ticks` (the two float rules), `Generator::{load_infused,tick_infused}`; `load`/`tick`
  now delegate with factor 0. `restored` clamps a burn to `MAX_BURN = 8,100` (a full-infusion coal
  block) instead of 5,400.
- `support.rs`: `UPGRADE_SLOT = 2` (fuel 0, charge 1 unchanged), the `Infusable` component whose
  field is `infused` (upstream's `ItemInfusable`) while the block-NBT key stays `"infusable"`
  (upstream's `DefaultInfusable.save`); the component is registered in `component_types`; the click
  checks the component before the energy capability; every tick reads the carrier's int, passes it
  to both rules and saves it; the `info` line gains `carrier/infused/factor/rf`.
- No content change: the carrier is an existing item and the component is installed by the code, so
  `assemble_content.py` still re-derives the same 177 entries.

### Red → green (unit, verbatim)

`ports/_shared/evidence/rftoolspower/red-factor.log`: `test result: FAILED. 156 passed; 3 failed`,
verbatim `not yet implemented: infused_burn_ticks is not written yet`,
`not yet implemented: infused_factor is not written yet`,
`not yet implemented: generator_rf_per_tick is not written yet`. Green: **160 passed; 0 failed**
(`sdk-test.log`, regenerated after the final build and naming its sha).

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `Compiling rftoolspower (1 of 1)`; single-mod
`native-0a875da-3d288b05a395`, two-mod e2e build `native-0a875da-44fd54c31c1d`
(`native-mods.json` names **0.1.11**).

| log | verdict |
|---|---|
| `e2e-factor.log` | **PASS**, `EXIT:0` — phases A–BX + BY/BZ + CA/CB |
| `e2e-factor-selftest.log` | `FAIL: selftest: the infused generator made 3330 FE over 37 ticks (90 a tick), so asserting the un-infused 60 a tick fails — the assertion is alive`, `EXIT:1` |
| `e2e-factor-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=35 ok=35 missing-exit=0 bad-exit=0` (all prior
legs stay green; the two component-field probes are kept in `debug/`, outside the evidence tree).

| phase | what it asserts (observed) |
|---|---|
| CA | a carrier with `infused=128` in slot 2 reads `carrier rftoolspower:power_core1, infused 128 factor 0.500 rf 90`; one coal starts `burning 744/750` (the reply's `burn_max=750 = 600 + 600×0.5/2`), and over two replies naming `t=242 → 279` the store rises `540 → 3,870` — **+3,330 = 90 × 37** |
| CB | a generator with no carrier starts `600` ticks and over its own window makes exactly **60 × Δburn**; a stone clicked on slot 2 is refused, stays in the server's `Inventory`, and nothing is placed against the machine |

Counterfactual: `SELFTEST=factor` asserts the un-infused 60 FE a tick on the infused machine and
fails with `EXIT:1` naming the observed 90 — so CA's rate assertion can fail. CB is CA's differential
(no carrier, no boost), and the control leg proves a fresh generator cannot even be placed without
this package.

### Engines traps this slice cost (measured, not read)

1. **The component field name, not the component id, was wrong first.** The `/give` carried
   `{infused: 128}` (McJtyLib's `ItemInfusable` field), but the port decoded the compound under the
   key `infusable` (the *block-NBT* key), so slot 2 held the carrier and read `infused 0`. Two
   probes (`debug/probe-component-field.log`, `debug/probe-saved-nbt.log`) showed the stack's NBT and
   the block NBT before the fix; the component field is now `infused` and the saved key `infusable`.
2. **A shell variable named `CARRIER` is clobbered by `info`.** `info` `eval`s `parse_info.py`, which
   now prints `CARRIER=<the slot-2 item>`; the e2e's local `CARRIER` (the item to give) became
   `empty` and the click answered `Unknown item 'minecraft:empty'`. The local is `UPGRADE_ITEM`, and
   the readout's `CARRIER` is now an assertion instead.
3. **A shared launcher build lock** (`A native build or cache cleanup is running`) delayed one
   rebuild while another port's build was in flight; the build was retried in-turn, not polled.
4. The carrier is consumed into slot 2, so it is **not** in the player's inventory afterwards — the
   "stays server-side" assertion belongs only to the refused stone (the slice-7/8 trap inverted here).

### Upstream defects fixed

None adopted: both float rules are upstream's own, including the truncating casts and the missing
clamp on `getInfusedFactor`. Two *documented deviations*:

- **No upgrade-item family.** Upstream's infusion is `ITEM_INFUSABLE` on the machine item, applied
  when the machine is placed; this port carries the same int on an existing item in a third slot,
  read every tick. A broken machine therefore loses its infusion (the engine keeps container items
  apart from the `block_entity_data` payload — gap 8's shape) instead of carrying it on its item.
- **The carrier is insert-only.** Upstream's implicit component cannot be pulled out of a slot; this
  port's container marks slot 2 input-only while only the charge slot is an output.
- **The `carrier/infused/factor/rf` fields in `info`** are harness additions (upstream has a GUI
  readout), like the other readouts in this port.

### Coverage of the infusable factor (slice 12)

| family | state |
|---|---|
| the int component `rftoolspower:infusable_data`, its 0…256 clamp and round trip | tested (CA: given with `{infused:128}` and read back from slot 2; unit test pins the bare-int, compound, out-of-range and non-compound cases) |
| the third slot and the click's component-first routing | tested (CA: the carrier lands in slot 2 and the readout names it; CB: a stone is refused, stays server-side and is not placed) |
| `60 + (long)(60 × factor)` FE a tick | tested (CA: ΔE == 90 × Δburn over two replies' own `t=`; `SELFTEST=factor` inverts it and exits 1; unit test pins factor 0, 0.5, 1 and the 1/256 truncation) |
| `600 + (int)(600 × factor / 2)` ticks (×9 for a coal block) | tested (CA: `burn_max=750`; unit test pins 600/750/900/601 and the coal block's 6,750/8,100) |
| the un-infused differential | tested (CB: `burn_max=600` and ΔE == 60 × Δburn) |
| persistence of the saved `infusable` int | not in game (the unit test pins the round trip; the carrier lives in the container, which does not ride on a broken item — documented deviation) |
| the upgrade-item family and the machine-infuser GUI | not ported (gap 3's carrier is this port's own component on an existing item; no GUI at this tier) |

## Slice 13 — the endergenic's infusable factors (package 0.1.12)

Gap line it comes from (`## Gaps` below): **gap 10** — *"Still open in this family: … the
**infusable factors** in the hold and the gain (no upgrade slot in this port), and the 5-second
statistics window the HUD averages"*. This slice takes the two float rules; the statistics window is
a client HUD feature and stays out of tier. Tier: still **machines** — one more insert-only slot on
the existing endergenic block entity and two float rules in its existing tick, with no new block,
renderer, GUI or hook. The coal generator's FUEL_SLOT 0 / CHARGE_SLOT 1 / UPGRADE_SLOT 2 are
unchanged, so every other family's leg still runs.

### The arithmetic, read from the artefact first (`1.21_neo` @ `e44463ca`)

`EndergenicTileEntity.java`, verbatim:

```java
// :350-353, the hold
long rf = EndergenicConfiguration.rfToHoldPearl.get();          // 500
rf = (long) (rf * (3.0f - infusable.getInfusedFactor()) / 3.0f);
...
// :578-579, the arrival gain (TWO truncations)
long rf = (long) (rfPerHit[chargingMode] * EndergenicConfiguration.powergenFactor.get()); // x2.0
rf = (long) (rf * (infusable.getInfusedFactor() + 2.0f) / 2.0f);
rf += rf * a / 100;                                             // the age bonus, after both
```

`factor = infused / 256.0f` (McJtyLib `IInfusable`, `maxInfuse = 256`). At factor 1 the hold is
`(long)(500 × 2 / 3) = 333` and a mode-1 pearl pays `(long)(100 × 2) = 200` then `(long)(200 × 3 /
2) = 300`. **The dispatch prose's `gained == 600` is an arithmetic error**: it applies
powergenFactor twice. The formula the same dispatch quotes — and the jar — give 300. Both rules are
carried with the artefact's single-precision products and truncating casts; the unit tests pin the
`infused=1` style truncations the in-game window cannot see.

### The carrier gate (first in-game command of the slice)

Slice 12 proved `rftoolspower:infusable_data` on `power_core1` in the coal generator's slot 2. The
gate here is that the same typed component is accepted by the **endergenic's** own slot. Upstream's
endergenic container is `empty(...)` — its factor is an implicit `ITEM_INFUSABLE` component applied
at placement — so this port declares one insert-only carrier slot (slot 0), read every tick. Phase
CC gives a `power_core1[rftoolspower:infusable_data={infused:256}]`, clicks it into the endergenic
in survival, and reads it back: `carrier rftoolspower:power_core1 infused 256 factor 1.000`. The
gate passed; no chat command ever sets the factor. Had it failed, the slice would have stopped with
`blocked(infusable-carrier)` and the gate log as evidence.

### What changed

- `runtime.rs`: `endergenic_hold_cost` and `endergenic_pearl_gain` (the two pure float rules),
  `Endergenic::{hold_infused, receive_infused}`; `hold()`/`receive()` delegate with factor 0 so all
  older rules and legs are unchanged.
- `support.rs`: `ENDERGENIC_INFUSE_SLOT = 0`, a one-slot `endergenic_container()` registered on the
  block, the carrier's int read in `tick_endergenic` for `hold_infused` and from the **destination's**
  live slot in `deliver_pearl` for `receive_infused`; the `endergenic` readout gains
  `carrier/infused/factor`. The click is owned by the global `right_click_block` (API 21), as the
  blazing generator's is: the endergenic's plain `iron_block` template has no `useItemOn`, so a block
  item would otherwise be placed against the machine. The Part no longer answers `use_item_on`.
- No content change: the carrier is an existing item and the component is installed by
  `Hooks::component_types`; `assemble_content.py --check` still re-derives the same 177 entries.

### Red → green (unit, verbatim)

`ports/_shared/evidence/rftoolspower/red-enderfactor.log`: `test result: FAILED. 160 passed; 2
failed`, verbatim `not yet implemented: endergenic_hold_cost is not written yet` and `not yet
implemented: endergenic_pearl_gain is not written yet`. Green: **165 passed; 0 failed**
(`sdk-test.log`, regenerated after the final 0.1.12 build and naming its sha).

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `Compiling rftoolspower (1 of 1)`, single-mod
`native-0a875da-9ce8dccaf5cc`, two-mod e2e build `native-0a875da-29952fb57a7a`
(`native-mods.json` names **0.1.12**). The stale `0a875da-3d288b05a395` / `44fd54c31c1d` tags were
removed before the build so the launcher could not select the previous source.

| log | verdict |
|---|---|
| `e2e-enderfactor.log` | **PASS**, `EXIT:0` — phases A–CE (the whole port) |
| `e2e-enderfactor-selftest.log` | `FAIL: selftest: the enderfactor assertions are alive — gain: the pearl paid 450 FE at mode 2 (artefact: 3 x 150 = 450), so asserting the un-infused 300 fails; hold: a held pearl spent 7659 FE in 23 ticks (333 a tick), so asserting the un-infused 500 a tick fails`, `EXIT:1` |
| `e2e-enderfactor-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=38 ok=38 missing-exit=0 bad-exit=0` (all prior
legs stay green). Every log's `PACKAGE` line names the delivered `b98f7cbc…` / 208,103 B.

| phase | what it asserts (observed) |
|---|---|
| CC | the endergenic's slot holds `rftoolspower:power_core1` with `infused 256 factor 1.000`, read back from the reply's parsed `CARRIER`/`INFUSED`/`FACTOR` — the carrier gate, no command shortcut |
| CD | a pearl that lands at **mode 1** pays `gained=300` from two replies: `t=12763 spent=10323` → `t=12785 spent=17649`; `Δspent = 7,326 = 333 × 22` game ticks. A first attempt landed at **mode 2** and paid `450 = 3 × 150`, then hit upstream's 0.6 % discard mid-window and was retried on a fresh destination — both modes prove the artefact's 3×-table rule, and the discard retry proves the window can fail |
| CE | a stone clicked on the infusion slot changes nothing (`INFUSED` stays 256), stays in the **server's** `Inventory`, and nothing is placed against the machine |

Counterfactual: `SELFTEST=enderfactor` asserts the un-infused **200**/500 on the infused generator
and prints the real 450/333 before its single `EXIT:1`, so both assertions can fail. The control leg
proves a fresh generator cannot even be placed without this package.

### Engines traps this slice cost (measured, not read)

1. **The endergenic's click needed the global owner.** A first design kept the Part's
   `use_item_on`; a stone click on the `iron_block`-template endergenic places the stone against it
   (slice 7's measured trap). The click is now owned by `on_right_click_block`, the Part answers
   nothing, and phase CE proves the stone stays server-side.
2. **A window can be cut by upstream's random discard.** The first CD attempt landed at mode 2, paid
   450, then recorded `reason="Random pearl discard"` inside the hold window; the leg treats that as
   inconclusive and repeats the shot on a fresh destination, with the discard named in the log. The
   accepted attempt's two replies carry their own `t=`/`spent=` and close 333 × Δt exactly.
3. **The selftest must run after every helper is defined.** An early `SELFTEST` dispatch called
   `enderfactor_phases` before `give_injector`/`place_held` were parsed (`command not found`,
   `EXIT:127`); the dispatch is now at the tail beside the other phase calls.
4. **The remote pull excludes `*.rs`.** `build-slot.sh ... -- cargo fmt` formats the far copy but the
   pull does not bring it back; `cargo fmt` is applied locally (it is not a build/test step) and
   re-checked through the slot runner.

### Upstream defects fixed

None adopted: both float rules, including their truncations, are upstream's own. Two *documented*
deviations:

- **No upgrade-item family / implicit component.** Upstream's infusion is `ITEM_INFUSABLE` on the
  machine item, applied when placed; this port carries the same int on an existing item in a slot,
  read every tick. A broken machine therefore loses its infusion (the engine keeps container items
  apart from the `block_entity_data` payload — gap 8's shape).
- **The carrier is insert-only and the slot has no GUI.** Upstream's endergenic container is empty
  and its GUI shows statistics; here a click fills the one slot and `/rftoolspower endergenic` is the
  readout (the harness stand-in used by every other family).

### Coverage of the endergenic infusable factors (slice 13)

| family | state |
|---|---|
| the carrier slot and the typed component on it | tested (CC: `infused 256 factor 1.000` read back from the live slot; the unit test pins the one-slot insert-only container) |
| `(long)(500 × (3 − factor) / 3)` hold cost | tested (CD: 7,326 FE over 22 ticks = 333 a tick; the unit tests pin 500/333/416 and the truncating cast) |
| `(long)(rfPerHit × 2)` then `(long)(rf × (factor + 2) / 2)` gain | tested (CD: mode 1 → 300, mode 2 → 450, both = 3 × the table; the unit tests pin 200/300/250/38,400 and the 1/256 truncation; `SELFTEST=enderfactor` inverts both) |
| the carrier read from the destination on arrival | tested (CD: the reply names `carrier`/`infused` on the destination after the shot) |
| the un-infused differential | tested (`SELFTEST=enderfactor`: 450/333 observed against the asserted 300/500; the older AF/AG legs still pay 200 at mode 1) |
| a stone refused in the slot | tested (CE: server-side stone, `INFUSED` unchanged, nothing placed) |
| persistence of the carrier on a broken item | not in game (the engine keeps container items apart from the payload — documented deviation) |
| the 5-second HUD statistics window, the GUI and the renderer | not ported (gap 10; client features outside a `machines` slice) |

## Slice 14 — the dimensional cell (package 0.1.13)

Gap line it comes from: **gap 11** — *"The rest of the mod: the dimensional cell (with its
card-linked networks)"* — the last machine-tier family. Class **content**, tier **machines**:
block entities with a buffer, six face modes and a card that links cells at a distance. No GUI, no
renderer, no new hook and no new vanilla capability — the card's channel rides a typed component on
an existing carried item, the pattern slices 7/12/13 proved.

### The numbers, read from the artefact first (`1.21_neo` @ `e44463ca`)

`DimensionalCellConfiguration.java`: `rfPerTick=5000` (:26), `rfPerNormalCell=1,000,000` (:29),
`advancedFactor=4` (:33), `simpleFactor=4` (:36). `DimensionalCellTileEntity.getPowerFactor` (:406)
gives 1 / 4 / 16 for simple / normal / advanced (creative is advanced + creative). Capacity is
`rfPerNormalCell × factor / simpleFactor` (`:480` local, `:558` capability) and the per-side rate is
`(int)(rfPerTick × factor / simpleFactor × (infusedFactor × 0.5 + 1))` (`:364`); the infusion term is
1 because no infusion carrier is carried for this family.

| tier | capacity | per side | block |
|---|---:|---:|---|
| simple | 250,000 | 1,250 | `dimensionalcell_simple` |
| normal | 1,000,000 | 5,000 | `dimensionalcell` |
| advanced / creative | 4,000,000 | 20,000 | `dimensionalcell_advanced` / `_creative` |

The card is `items/PowerCellCardItem.java`: `PowerCardData` is a record with one int `id`, `-1` =
unlinked (`data/PowerCardData.java:8`), stored under `ITEM_POWERCARD_DATA`. Insertion into slot
`SLOT_CARD` allocates a channel when the card is unlinked and writes it to the cell's
`DimensionalCellData.networkId` (`DimensionalCellTileEntity:381-399`).

**Documented deviation.** Upstream keeps the channel's energy as one int in the saved world data
`DimensionalCellNetwork` and sums member capacities (`calculateMaximumEnergy`:117-125). The pin has
no world-data attachment and no way to enumerate block entities, so this port keeps the pool as the
sum of the member cells' own saved `energy` ints, with inserts filling the asked cell first; an
in-memory channel index is rebuilt from the cells' saved ids on their tick. The observed behaviour
(one store/capacity at every linked cell, FE arriving at one raising the other) is the same. The
card-copy slot, charge-item slot and GUI are not carried; the cell recipes are carried but need the
parent's `rftoolsbase:machine_frame` / `infused_diamond` and are recorded `blocked(parent-absent)`.

### The carrier gate (first in-game check of the slice)

Phase DA gives the artefact's own item `rftoolspower:powercell_card` with the new typed component
`rftoolspower:powercard_data={id:7}`, reads it back off the **live held stack** with
`/rftoolspower card` — `Card: item=rftoolspower:powercell_card net=7 nonce=240` — then clicks it in
survival into a fresh simple cell and reads `net=7` from `/rftoolspower dimcell`. Both halves passed,
so the slice was implemented rather than `blocked(dimensional-cell-carrier)`; no chat command ever
sets a cell's channel (the only other write is the face-mode stand-in `/rftoolspower dimside`).

### Red → green (unit, verbatim)

`ports/_shared/evidence/rftoolspower/red-dimensionalcell.log`: `test result: FAILED. 165 passed;
5 failed`, every failure `not yet implemented: … is not written yet`:
`dim_tier_capacity`, `dim_tier_per_side`, `dim_card_network`, `dim_pool` and `dim_receive`.
Green: **171 passed; 0 failed** (`sdk-test.log`, regenerated after the final build and naming
`ca86feb…` / 230,612 B).

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `Compiling rftoolspower (1 of 1)`, single-mod
`native-0a875da-227fab837d01`, two-mod e2e `native-0a875da-80f83af1b992` (`native-mods.json` names
**0.1.13** for this port and 0.1.0 for `rfpowerharness`).

| log | verdict |
|---|---|
| `e2e-dimensionalcell.log` | **PASS**, `EXIT:0` — phases A–BS, BT–BW and DA–DE (the whole port) |
| `e2e-dimensionalcell-selftest.log` | `FAIL: selftest: the simple pair's capacity is 250000 (500,000), so asserting 1,000,000 fails — the assertion is alive`, `EXIT:1` |
| `e2e-dimensionalcell-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=41 ok=41 missing-exit=0 bad-exit=0` (all prior
legs stay green). Every new phase's `PACKAGE` line names the delivered `ca86feb…` / 230,612 B.

| phase | what it asserts (observed) |
|---|---|
| DA | the card's `{id:7}` round-trips on the held item (`item=… net=7`) and the clicked cell reads `net=7`; a fresh simple cell reads `0/250,000`, `n=1`, `net=-1`, six `NONE` faces |
| DB | two simple cells at z=204 and z=208 — **four blocks apart**, so adjacency cannot explain it — linked by cards with the same id read **one `0/500,000` pool, `n=2`** at both ends; an unlinked same-tier cell at z=212 stays `0/250,000` (`n=1`, `net=-1`) as the differential |
| DC | a seeded generator's 2,000 FE-a-tick push into cell A's `INPUT` face; two replies at **cell B** name `t` and the shared store `22,500 → 65,000` over **34 ticks**: `Δ=42,500 = 1,250 × 34`, the artefact's simple per-side rate, not the generator's 2,000. The unlinked cell stays at 0 |
| DD | with cell A's `INPUT` closed and cell B's east face `OUTPUT`, the pool falls `75,000 → 43,750` over **25 ticks** = `31,250 = 1,250 × 25`; the harness receiver to the east gains FE (the push is fail-capable) |
| DE | the card's plain vanilla recipe (`rgr/gpg/rgr`) crafts one card and consumes 4 nuggets, 1 paper and 4 redstone; the three carried cell recipes craft nothing without the parent's machine frame / infused diamond |

Counterfactual: `SELFTEST=dimensionalcell` asserts the **normal** tier's 1,000,000 capacity and
5,000 FE-a-tick rate on the simple pair and ends `EXIT:1` with the real 250,000/1,250 named, so both
artefact assertions can fail. The control leg proves a fresh game cannot even place the cell's
generator (and that no dimensional cell item exists there).

### Engines traps this slice cost (measured, not read)

1. A block entity is out of the world during its own tick: the first `OUTPUT` implementation read
   face modes through the host and the push moved nothing. The tick now reads the six-digit mode
   string from its own saved compound, exactly as the powercell's tick does.
2. The generator pushes the instant it is placed, so the seeded 100,000 was already 90,000 at the
   first `info`; phase DC rates from two cell replies and never asserts the generator's initial.
3. A fresh harness receiver has no `energy` NBT key, so `/data get block … energy` answers "Found no
   elements matching energy" rather than 0; its initial store is asserted as 0 without a read.
4. A stale generator kept feeding the pool during the output window even after a `setblock air`
   that the game refused; closing the cell's `INPUT` face is the reliable way to end the insert.
5. The slice-13 enderfactor leg's 0.6 %-discard retry needed up to six attempts on this run (three
   consecutive windows were cut once); the retry cap was raised from 3 to 6, keeping the discard
   as an inconclusive case rather than weakening the paid 300/333 assertions.

### Coverage of the dimensional cell (slice 14)

| family | state |
|---|---|
| the four tier blocks and items, plain-cube models and jar textures | tested (DA: a simple cell placed from its item reads `tier=simple local=0/250000`; an unknown id is refused — control leg) |
| the tier capacities and per-side rates | tested (DA/DB: 250,000 and 2 × 250,000 = 500,000; DC/DD: 1,250 × Δt from two replies' own `t=`; `SELFTEST=dimensionalcell` inverts both) |
| the card's typed component and the channel binding | tested (DA/DB: `{id:7}` round-trips on the held card and both cells read `net=7`; no chat command sets a link) |
| the six face modes (`INPUT`/`OUTPUT`/`NONE`) | tested (DC: `west input` admits FE; DD: `west none` + `east output` pushes; DA: six `NONE`s on a fresh cell) |
| the shared store across distance | tested (DB/DC: z=204 and z=208, four blocks apart, one pool) |
| the unlinked differential | tested (DB/DC: the z=212 cell stays `n=1`, `net=-1`, `0/250,000` and 0 FE) |
| the card's plain recipe | tested (DE: crafted once, ingredients consumed) |
| the simple + normal cell recipes | tested (slice 18, DM: both craft x1 with rftoolsbase's content loaded, ingredients consumed exactly; DN stone-centre differential empty) |
| the advanced cell recipe | tested (slice 22, DU: crafts x1 with rftoolsbase's content loaded — 4 infused diamonds, 4 redstone blocks, 1 normal cell consumed exactly; DN's plain-diamond pattern empty is the differential) |
| the cell's store and channel on a broken item | tested (slice 15, DF/DG/DH) |
| the cell's charge-item slot (slot 2, 30,000 FE a tick from the pool) | tested (slice 16, DI/DJ) |
| the cell's GUI and renderer | not ported (client tier; gap 11) |

## Slice 15 — the dimensional cell's own item payload (package 0.1.14)

Gap line it comes from: gap 11's tail and slice 14's coverage row *"the cell's store on a broken
item … not ported"*. Class **content**, tier **machines**: one more `block_drops` branch and the
existing `DimCellItemPart` clamp — no new block, hook, GUI or renderer.

### The artefact's loot/data-copy path, read first (`1.21_neo` @ `e44463ca`)

- `data/DimensionalCellData.java:9-16` — the component record is
  `{energy: int, totalInserted: long, totalExtracted: long, networkId: int}`, with codec fields
  named exactly `energy`, `totalInserted`, `totalExtracted`, `networkId`; `-1` is unlinked.
- `DimensionalCellModule.java:73,114-141` — `ITEM_DIMENSIONAL_CELL_DATA` is registered as
  `rftoolspower:dimensional_cell_data`, and each cell's loot config calls
  `.standardLoot(Registration.ITEM_INFUSABLE.get(), ITEM_DIMENSIONAL_CELL_DATA.get())`; the jar's
  `loot_table/blocks/dimensionalcell_simple.json` copies `mcjtylib:item_energy`,
  `mcjtylib:item_inventory`, `mcjtylib:infusable` and `rftoolspower:dimensional_cell_data`.
- `blocks/DimensionalCellBlock.java:106-107,142-155,193-211` — `getComponentsToPreserve` names the
  same component; `getDrops` writes the network's per-block store into it; `setPlacedBy` restores
  the channel's energy on placement.
- `blocks/DimensionalCellTileEntity.java:223-236` — `applyImplicitComponents` reads the component
  from the placed item's stack; `receiveEnergyLocal` (`:482-487`) clamps an insert to
  `min(capacity − energy, maxReceive)`, and `DimensionalCellNetwork.receiveEnergy` (`:307-313`)
  caps the channel's int. This port's equivalent is the per-tier clamp already in
  `DimCellItemPart`: `energy.clamp(0, tier.capacity())`.

The two lifetime counters (`totalInserted`/`totalExtracted`) are statistics upstream never reads
back on placement; the port carries the two fields that change behaviour — `energy` and
`networkId` — on `minecraft:block_entity_data` (saved keys `energy` and `network`), tagged with the
cell's own block entity type id.

### Red → green (unit, verbatim)

`ports/_shared/evidence/rftoolspower/red-dimcell-drop.log`: `test result: FAILED. 171 passed;
4 failed`, each `not yet implemented: dim_drop_payload / dim_restore_payload is not written yet`
(the four tests: a linked cell carries store+channel, an unlinked one carries its store with no
channel, a doctored 999,999 clamps to 250,000 while keeping the channel, and the round trip).
Green: **176 passed; 0 failed** (`sdk-test.log`, regenerated after the final build, naming
`8f6e79b2…` / 233,228 B), with a fifth support test pinning the exact drop payload/type id.

### A platform defect fixed (not an upstream one)

At this pin a broken dimensional cell's loot-table drop is not applied: a fresh cell breaks with
only its card's container drop and no cell item, while `/loot spawn` of the same table produces the
item. The `block_drops` branch therefore restores the missing block drop itself (`ItemDrop::new`
with the patched stack) when the game produced none for the cell's item key, resolved once at
registration — the pattern `actuallyadditions` uses. The hook contract explicitly allows adding
drops. Measured in the leg: before the fix the break produced no cell item at all; after it the
item carries `energy=100000 network=17`. The e2e destroys the cell with `/setblock … destroy`
rather than `ctl break`, both because that path is deterministic and because `ctl break` here is
flaky (the card drops first and item entities appear a variable number of ticks later).

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: `Compiling rftoolspower (1 of 1)`, single
`native-0a875da-c41d0e7ccce8`, two-mod `native-0a875da-eabccb0457c5` (`native-mods.json` names
**0.1.14** for this port and 0.1.0 for `rfpowerharness`).

| log | verdict |
|---|---|
| `e2e-dimcell-drop.log` | **PASS**, `EXIT:0` (A–BS, BT–BW, DA–DE, DF–DH), `PACKAGE … sha256=8f6e79b2… bytes=233228` |
| `e2e-dimcell-drop-selftest.log` | `FAIL: selftest: the drop carries energy=100000 network=17 (artefact: 100000/17), so asserting an un-clamped, unlinked store fails — the assertion is alive`, `EXIT:1` |
| `e2e-dimcell-drop-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |

`check-e2e-logs.py rftoolspower-e2e --strict` → `logs=44 ok=44 missing-exit=0 bad-exit=0`.

| phase | what it asserts (observed) |
|---|---|
| DF | a card-linked (net=17) simple cell seeded to 100,000 FE, destroyed four blocks from its partner, drops an item whose `minecraft:block_entity_data` reads `energy=100000 network=17` on the cell's own type; placing that item back at z=220 reads `tier=simple local=100000/250000 network=100000/500000 n=2 net=17` at **both** ends, and the partner's store is the same 100,000 |
| DG | an item doctored to `energy:999999,network:17` places as `local=250000` (the tier's clamp) and still reads `net=17` |
| DH | a fresh unlinked cell's drop carries no `block_entity_data` at all — the payload is not vacuous |

Counterfactual: `SELFTEST=dimcell-drop` inverts DF's parsed drop (asserting 999,999 / −1) and ends
`EXIT:1`, so the payload assertion can fail; DH is DF's differential and DG's clamp is pinned by
the unit test. The control leg proves a fresh game has no such cell item.

## Licence fix + recut to pin 11cd443 (2026-12-12, package 0.1.15) — PR #1831 item 3

Review verdict (levzzz on PR #1831): the LICENSE and LICENSE-NOTICE.md in 0.1.8 to 0.1.13 carried
`Copyright (c) 2019 McJtyMods` citing the 1.21_neo LICENCE path, instead of preserving upstream
McJtyMods/RFToolsPower's 2018 MIT LICENSE verbatim alongside the RFToolsBase notice and the port
notice. The icon on the branch already matched main (orchestrator-verified; untouched here, no
registry entry touched in this slice).

Root cause, measured from the artefacts: RFToolsPower's own LICENSE file is the 2018 text with a
blank holder line. The 2019 McJtyMods line belongs to RFToolsBase, whose three base textures this
package carries. The pre-fix package stacked the 2019 line and the port's 2026 line over one MIT
body and presented that as RFToolsPower's text, and LICENSE-NOTICE.md said the same. Evidence:
`../_shared/evidence/rftoolspower/repin-11cd443/license-upstream-fetch.log`, with the two fetched
texts saved beside it as `upstream-RFToolsPower-LICENSE.txt` and
`upstream-RFToolsBase-LICENSE.txt`.

Upstream texts as fetched:

| notice | source URL | commit | bytes | SHA-256 |
|---|---|---|---:|---|
| RFToolsPower LICENSE (2018, blank holder) | https://raw.githubusercontent.com/McJtyMods/RFToolsPower/e44463cacddb85155839373b42d39bc705d618c0/LICENSE | e44463cacddb85155839373b42d39bc705d618c0 (branch 1.21_neo, the jar 1.21-7.0.6 commit; byte-identical on master and on the 1.21_neo head 407c002a) | 1057 | 83e4dd21429a91fb7cea67a476032a9641425e5355df2e0f589a738b6ec9fd2c |
| RFToolsBase LICENSE (2019 McJtyMods) | https://raw.githubusercontent.com/McJtyMods/RFToolsBase/408846717a6a3b46943e3a8bbdfea4d020ceb94e/LICENSE | 408846717a6a3b46943e3a8bbdfea4d020ceb94e (branch 1.21_neo head; byte-identical on master) | 1066 | 83f99731fc6b609f7ce3cbd0ecddc771e3dfce39485bd2af525ab15232f3eab5 |

The two texts differ only in the copyright line (2018 blank against 2019 McJtyMods). The jar
declarations agree with the pairing: the RFToolsPower jar (sha256 259ebd61…) declares the
1.21_neo LICENCE URL in its neoforge.mods.toml, and the RFToolsBase jar (sha256 5195ba53…)
declares the same form; neither jar carries a licence file of its own.

Verdict per file:

| file | verdict |
|---|---|
| `LICENSE` | fixed: three labelled blocks — RFToolsPower 2018 verbatim (contiguous, trailing space on the holder line preserved), RFToolsBase 2019 verbatim, then the port authors' 2026 MIT block. No existing accurate notice deleted: the 2019 line and the 2026 line both remain, now attributed to their own mods. |
| `LICENSE-NOTICE.md` | fixed: cites both fetch URLs and commits above, names the 2018 line as RFToolsPower's, attributes 2019 to RFToolsBase, and records the correction. The accurate art and code provenance paragraphs are kept. |
| `README.md` (packed) | licence sentence updated to name the three blocks and point at the NOTICE for URLs and commits. |
| `tools/check-license.py` (new, not packed) | package-content check: asserts both upstream blocks verbatim-contiguous in LICENSE, the port line present, and the NOTICE provenance — against the tree and against a built `.hmod`. |
| `horizon-mod.toml`, `Cargo.toml` | recut only: version 0.1.14 to 0.1.15, native horizon pin 0a875da to 11cd4438f756aa5ed1fb90802dfde0cf7a9e38be (repin-port.sh, dry-run then apply; logs in the repin evidence dir). |
| `tools/build-e2e-game.sh`, `tools/gates.sh`, `tools/harness-receiver/flat/horizon-mod.toml.in` | harness pin updates only (see traps below); no product code touched. |
| `src/runtime.rs`, `src/lib.rs`, `src/support.rs` | unchanged: runtime sha256 25ddca0ac633ab5cdae73961e6b557854ed9c271c04bfa1352683a671657bb6a before and after, and verify-sdk-package confirms the packed runtime is byte-identical to the tree. |

TDD red to green: `tools/check-license.py` was written first and run against the pre-fix tree and
the delivered 0.1.14 package — 14 assertions failed (both upstream blocks absent as labelled
verbatim blocks, no URL or commit cited, 2019 attributed to Power), log
`license-red.log` in the repin evidence dir, exit 1. After the licence edits the same script
passes on the tree and on the built 0.1.15 package (`license-check-package.log`, PASS + EXIT:0).

Recut ladder (every compile gate through build-slot.sh; logs in
`../_shared/evidence/rftoolspower/repin-11cd443/`):

| step | exit | evidence |
|---|---|---|
| `cargo test --offline` | 0 | `sdk-test.log`: 176 passed, 0 failed; regenerated after the final build so its PACKAGE line names the final bytes |
| `cargo clippy --all-targets --offline -- -D warnings` | 0 | `sdk-clippy.log`: 0 warnings |
| `cargo fmt --check` | 0 | `sdk-fmt.log`: clean |
| `cargo horizon-mod build` twice | 0, 0 | `sdk-build-1.log`, `sdk-build-2.log`: byte-identical (cmp), no packed Cargo.lock |
| `cargo horizon-mod check` | 0 | `sdk-check.log`: 0.1.15, format native-1/11cd4438…/e59da909…, 234140 bytes, sha256 96c8cc3c… |
| `cargo horizon-mod fits --build 11cd4438…` | 0 | `sdk-fits.log`: 11cd443 made for (run local in a slot with HORIZON_SDK_BASE pointed at the signed channel, since the release assets answer 404) |
| `verify-sdk-package.py rftoolspower` | 0 | `sdk-verify.log`: 1/1, package matches the tree, runtime byte-identical, R9 clean |
| licence check on the package | 0 | `license-check-package.log`: PASS |

In game at 11cd443 (launcher-built two-mod game `native-11cd443-d537c60822bb` carrying
rftoolspower 0.1.15 and the harness receiver 0.1.0, nothing left out; logs in the repin evidence
dir and copied to `../_shared/evidence/rftoolspower-e2e/` as e2e-license logs; every leg's PACKAGE
line names sha256 96c8cc3c… at 234140 bytes):

| log | verdict |
|---|---|
| `e2e-license.log` | PASS, EXIT:0 — the whole prior port at the new pin (phases A to DH: coal generator 60 FE a tick over 48 burn ticks at +2880, monitor levels 3/1/0, cell INPUT 250 a tick, endergenic 300 FE at mode 1 infused, blazing, agitator, infuser, cell3, charge slot, factors, dimensional cells and the DF/DG/DH drop payloads, all parsed from ctl replies) |
| `e2e-license-selftest.log` | FAIL: selftest: the drop carries energy=100000 network=17 (artefact: 100000/17), so asserting an un-clamped, unlinked store fails — the assertion is alive, EXIT:1 |
| `e2e-license-control.log` | FAIL: ctl place at 302,101,0 failed: no rftoolspower:coalgenerator in the inventory, EXIT:1 (the unmodded Nightly) |

Headless run, no screenshot taken: there is no rendered frame to inspect and no visual claim is
made; every assertion above is a parsed ctl value with the differential and counterfactual legs
beside it.

Harness traps this slice cost, all fixed in the port's own tools (not product code):

1. The remote slot runner runs gates with the port dir as its cwd, so a campaign-root-relative
   gates path fails there with exit 127 (first ladder attempt, discarded). The wrapper resolves
   the path either way; the corrected runs are the logs above.
2. `tools/build-e2e-game.sh` called the launcher without HORIZON_SDK_BASE, so native-build fell
   back to GitHub releases where sdk-11cd443 answers 404 (missing runtime asset). It now exports
   the campaign signed channel by default like launcher-game.sh does, and prints the launcher
   output when native-build fails instead of swallowing it. The single-mod launcher build needed
   no such fix (launcher-game.sh already sets it).
3. `tools/e2e.sh` printed its FAIL verdict before dumping 60 lines of game log, which pushed the
   verdict out of the last-12-lines window the slice gate reads (the historical logs have the
   same shape; the gate had simply never been run on this port). `fail()` and the error trap now
   dump the log first and print the verdict last; both FAIL legs were regenerated genuinely with
   the fixed harness (same verdict texts, verdict now 4 lines from the end). The PASS leg is
   unaffected (it never calls fail()) and its log stands as first run.

### Changelog for 0.1.15

> Licence fix for PR #1831 item 3 plus a recut at pin 11cd443. LICENSE now preserves upstream
> RFToolsPower's own 2018 MIT text verbatim as its first block, beside RFToolsBase's 2019 MIT
> text for the three carried base textures and this port's 2026 line; LICENSE-NOTICE.md cites
> the fetch URL and commit for each upstream text and records the correction (the 2019 line was
> RFToolsBase's, not RFToolsPower's). No behaviour change: runtime.rs byte-identical. Version
> 0.1.15.

### Artifact (0.1.15)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 234,140 B | `96c8cc3c133b8e107c6d1da4579c10435dde028f1240216dea1cb033c6b24d33` | 194 |

Built twice with Cargo.lock removed before each (cmp identical), no packed Cargo.lock, check and
fits green at pin 11cd443, verify-sdk-package 1/1, licence check green on the packed LICENSE and
LICENSE-NOTICE.md, and all three in-game legs ran on these bytes. The 0.1.14 artifact was
233,228 B at the retired 0a875da pin.

## Slice 16 — the dimensional cell's charge-item slot (package 0.1.16)

Gap line it comes from: gap 11's tail and slice 14's *"the card-copy slot, charge-item slot and GUI
are not carried"*. Class **content**, tier **machines**: one more container slot and one tick
branch on the existing cell, reusing slice 11's proven route. No new block, hook, GUI or renderer.

### The gate, re-derived first (evidence `../_shared/evidence/rftoolspower/dimcell-charge-gate.log`)

| part | artefact (jar 1.21-7.0.6, `javap`) | pin / port | verdict |
|---|---|---|---|
| slot index | `SLOT_CARD=0`, `SLOT_CARDCOPY=1`, `SLOT_CHARGEITEM=2`; `handleChargingItem` reads slot 2 | port had one slot (card) | present upstream — implement `DIM_CHARGE_SLOT=2`, slot 1 reserved-empty |
| per-tick rate | `DimensionalCellConfiguration.CHARGEITEMPERTICK` = `powercellChargePerTick`, default **30,000** (`sipush 30000`) | no dimcell charge rule | present — `DIM_CHARGE_PER_TICK` |
| item-energy capability | `EnergyTools.receiveEnergy(item, …)` on the slot item | pin 11cd443 `ITEM_ENERGY` (`horizon:item_energy`) + slice 11's `CellItemEnergy` carrier for cell1/2/3 | present |
| card-link requirement | `getEnergyStored`: unlinked = local store, linked = network store; `extractEnergyInternal` branches the same way | `dim_pool` already sums linked members, asked first | none required — linked drains the pool, unlinked its local store |
| click owner | upstream GUI slot | global `right_click_block` already routes the four dimcell blocks to `dim_cell_click` | present — a block item is never placed against the cell |

No part was `blocked(<symbol>)`; the gate log carries the lines. One measured constraint shaped the
leg: at 30,000 FE a tick a 100,000 FE pool drains in four ticks and two back-to-back replies are
10–16 ticks apart, so DI measures its window frozen (freeze, insert, read, `tick step 2`, read)
instead of between two running replies.

### What it does

- **The slot.** Slot 2 (`DIM_CHARGE_SLOT`), in and out, reachable from every face; slot 1 (the
  card-copy slot) stays reserved and unreachable, so the charge item keeps its artefact index.
  A click routes by the held item's own `ITEM_ENERGY` capability (the generator's pattern); a card
  still goes to slot 0, and anything else is refused.
- **The charge.** `handleChargingItem`'s rule as pure functions: `dim_charge_step` =
  `min(30,000, pool store, item room)`, taken out of the pool asked-cell-first by `dim_extract`
  (the same drain the OUTPUT push now shares). It runs at the level tick's end through slice 11's
  queue — a block entity is out of the world during its own tick, so its items' capability answers
  nothing there — queued whenever slot 2 is occupied, before any OUTPUT-face check.
- **The readout.** `/rftoolspower dimcell` gains the generator's charge field
  (`charge rftoolspower:cell1 x1 (N FE, cap=yes)`, read through the item's own handler), so the
  item's FE and the pool's fall come from the same two replies' `t=` stamps.

### Red → green

`../_shared/evidence/rftoolspower/red-dimcharge.log`: `176 passed; 4 failed`, each
`not yet implemented: dim_charge_step / dim_extract is not written yet`. Green: **182 passed**
(4 runtime + 2 support tests: the rate and its pool/room caps, the asked-first drain, the
three-slot container with slot 1 reserved, and the exact readout line).

### In game (evidence under `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: single-mod `native-11cd443-11735d7818b5` (Compiling
rftoolspower 0.1.16), two-mod e2e `native-11cd443-cb555da8d611` (`rfpowerharness` 0.1.0 +
`rftoolspower` 0.1.16, left_out []).

| log | verdict |
|---|---|
| `e2e-dimcharge.log` | **PASS**, `EXIT:0` — the whole port A–DJ on the two-mod game |
| `e2e-dimcharge-selftest.log` | `FAIL: selftest: the item gained 60000 FE over 2 ticks (30000 a tick, artefact: 30,000), so asserting 1,000 a tick fails — the assertion is alive`, `EXIT:1` |
| `e2e-dimcharge-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` (the unmodded Nightly) |

| phase | what it asserts (observed) |
|---|---|
| DI | a card-linked simple pair (net=23) seeded to a 100,000 FE pool; frozen baseline `charge rftoolspower:cell1 x1 (0 FE, cap=yes)`, pool 100,000; after `tick step 2` the second reply reads pool **40,000** and item **60,000 FE** — **60,000 = 30,000 × 2** between the two replies' own `t=` stamps, pool fall exactly equal; at rest pool 0 at both ends and the item holds the whole 100,000 |
| DJ | a stone clicked on a fresh cell: charge slot stays `empty` (0 FE), the store stays 0, the stone stays in the **server's** inventory, and no stone is placed on its west, top, north or south face |

Counterfactual: `SELFTEST=dimcell-charge` asserts the generator's 1,000 FE a tick in DI and fails
naming the observed 30,000, so the rate assertion can fail; DJ is DI's differential (no energy
item, nothing moves) and the control leg proves DI is not vacuous. Headless (`--offscreen`, no
screenshot): no rendered frame inspected, no visual claim made.

### Coverage of the charge-item slot (slice 16)

| family | state |
|---|---|
| slot 2 (`SLOT_CHARGEITEM`), in/out, every face; slot 1 reserved | tested (DI click; unit test pins the container) |
| 30,000 FE a tick, `min(rate, pool store, item room)` | tested (DI: 60,000 over the 2 stepped ticks; unit tests pin the caps) |
| pool drain asked-first; local store when unlinked | tested (DI drains both linked cells' pool to 0; unit test pins the order) |
| the powercell item as carrier (`horizon:item_energy`, `block_entity_data` store) | tested (DI: `cap=yes`, 0 → 60,000 → 100,000 FE read through its own handler) |
| stone refused, stays server-side | tested (DJ) |
| the card-copy slot (slot 1) | tested (slice 17, DK/DL) |
| the GUI and renderer | not ported (client tier; gap 11) |

### Changelog for 0.1.16

> The dimensional cell gains its charge-item slot (slot 2): a powercell item there is charged at
> 30,000 FE a tick (powercellChargePerTick) out of the shared pool — or its own store when
> unlinked — through the item-energy capability, drained at the level tick's end exactly as the
> coal generator's charge slot works. The dimcell readout names the charge item and its FE. The
> card-copy slot stays reserved and unreachable. Version 0.1.16.

### Artifact (0.1.16)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 236,069 B | `be827f25ea4947e83346f49b677e00d7cc2ef451c4491bf2a152bf574e202add` | 194 |

Built twice (`cmp` identical, no packed Cargo.lock), check and fits green at pin 11cd443,
verify-sdk-package 1/1, licence check green on tree and package, and all three in-game legs ran
on these bytes. The 0.1.15 artifact was 234,140 B at the same pin.

### Verification retry (2026-12-12, canonical logs)

The first slice-16 session ended before writing its report and before regenerating the canonical
ladder logs (`sdk-test.log` still named the 0.1.14 package at 176 tests). This retry adopted the
verified slice-16 work — gate log, red/green unit logs, suffixed ladder logs and the three in-game
legs — after confirming no `rftoolspower` lease was orphaned or running, and re-ran only the
non-game ladder on the final bytes through `build-slot.sh` (BUILD_LOCAL unset, remote-forwarded):
test **182 passed**, clippy 0 warnings, fmt clean, check and fits at pin 11cd443, build twice
`cmp`-identical to the adopted bytes (sha256 `be827f25…`, 236,069 B), licence check
green on tree and package, verify-sdk-package 1/1 reading the regenerated canonical `sdk-test.log`
(182). The in-game legs were **not** re-run: their logs name the same `be827f25…` PACKAGE sha, and
the two rebuilds are byte-identical to it, so the adopted DI/DJ evidence stands on the current
bytes. The four `e2e-dimcharge*` logs were copied beside the earlier legs in
`../_shared/evidence/rftoolspower-e2e/` (they also remain in `../_shared/evidence/rftoolspower/dimcell-charge/`).

## Slice 17 — the dimensional cell's card-copy slot (package 0.1.17)

Gap line it comes from: slice 14's *"the card-copy slot, charge-item slot and GUI are not carried"*
(the charge slot is slice 16; the GUI stays out of tier). Class **content**, tier **machines**: the
reserved slot 1 becomes reachable and one component write on insert, on the existing cell. No new
block, hook, GUI or renderer.

### The gate, re-derived first (evidence `../_shared/evidence/rftoolspower/dimcell-copy-gate.log`)

From the jar (`javap -c -p`, 1.21-7.0.6): `SLOT_CARD=0`, `SLOT_CARDCOPY=1`, `SLOT_CHARGEITEM=2`;
the container factory's slot 1 is `specific(POWERCELL_CARD)` (the bytecode shows no `.in()`/`.out()`
builder call on it — the slice-16 gate log's "slot1 specific(card).in()" is not in the bytecode);
and `onUpdateSlot(1, stack)` is: if the stack is non-empty,
`PowerCellCardItem.setId(stack, getNetworkId())` — the cell's **current** channel written onto the
card's own component, whatever id it carried in; an unlinked cell writes -1. `setId` is
`stack.set(ITEM_POWERCARD_DATA, new PowerCardData(id))`. Pin surfaces (all already used by this port
at 0.1.16): the global `right_click_block` owner routes the four dimcell blocks to `dim_cell_click`;
`ItemStack::set(&PowerCard, i32)` is the rod component-write pattern (`set_rod`); slot reads/writes
run in the existing insert transaction. No part was `blocked(<symbol>)`.

### What it does

- **The routing** (`dim_card_route`, pure): a linked card links an empty card slot (slot 0,
  slice 14 unchanged); a blank card — or a linked card when slot 0 is taken — copies into the
  empty copy slot; everything else is refused. Which slot a click means is the no-GUI stand-in for
  upstream's two GUI slots.
- **The copy**: the held stack is cloned, counted to 1 and written `PowerCard = cell.network`
  (`setId`), then inserted into slot 1 in the same transaction that charges the hand — a refused
  patch leaves the hand untouched. The cell's own channel does not change.
- **The slot in the container**: slot 1 is **output-only** — cards enter it only by click (so the
  copy write cannot be bypassed by an automation insert) and leave it by automation, the stand-in
  for taking the copied card out of upstream's GUI slot (the agitator's hopper pattern). Slot 0
  stays input-only, slot 2 in/out, as before.
- **The readout**: `/rftoolspower dimcell` gains `copy <item> x<count> (net=<id>)` (or
  `copy empty`), read off the live slot stack's own component.
- **Unlinked cells**: upstream would write -1 onto a card in slot 1 of an unlinked cell (identity
  for a blank card, destructive for a linked one). The port refuses the copy instead of
  warehousing a blank or destroying a link (recorded deviation; a linked card still links an
  empty slot 0 of an unlinked cell, as before).

### Red → green

`../_shared/evidence/rftoolspower/red-dimcopy.log`: `182 passed; 4 failed`, each
`not yet implemented: dim_card_route is not written yet`. Green: **186 passed** (4 runtime tests
pinning the route: link an empty card slot, a blank card copies a linked cell, a linked card
copies when slot 0 is taken, and the four refusals; the container and readout support tests updated
for slot 1 and the `copy` field).

### In game (evidence under `../_shared/evidence/rftoolspower/dimcell-copy/` and `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: two-mod e2e `native-11cd443-4b326a1a869b`
(`rfpowerharness` 0.1.0 + `rftoolspower` 0.1.17, left_out []).

| log | verdict |
|---|---|
| `e2e-dimcopy-only.log` | **PASS**, `EXIT:0` — DK/DL focused |
| `e2e-dimcopy-selftest.log` | `FAIL: selftest: the copied card reads net=23 (artefact: 23 — onUpdateSlot(1) writes getNetworkId()), so asserting the blank -1 fails — the assertion is alive`, `EXIT:1` |
| `e2e-dimcopy-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |
| `e2e-dimcopy.log` | **PASS**, `EXIT:0` — the whole port A–DL in one run, slice-16's DI/DJ legs included (DK reads its member count relative to the pre-copy count and pulls DI's leftover charge item out first, so both contexts pass) |

| phase | what it asserts (observed) |
|---|---|
| DK | a net=23 simple cell seeded to 50,000 FE (`copy empty` before), a blank card (`powercard_data={id:-1}`) clicked into slot 1 in survival: the live slot stack reads back `copy rftoolspower:powercell_card x1 (net=23)`, the cell still `net=23 n=1` at 50,000 FE. A hopper under the cell pulls the copied card out (its `Items` carry `powercard_data: {id: 23}` and the slot reads empty); the hopper is broken over a support stone, the physical card collected and read in hand (`Card: item=rftoolspower:powercell_card net=23`) — no re-given card anywhere in the chain. Clicked into a fresh simple cell it reads `net=23 n=2 network=50000/500000`, and the source cell reads the same pair and pool |
| DL | a stone clicked on a fresh cell: copy slot stays `empty` (net=-1), the cell stays unlinked at 0 FE, the stone stays in the **server's** inventory, and no stone is placed on its west, top, north or south face |

Counterfactual: `SELFTEST=dimcell-copy` asserts the blank -1 in DK and fails naming the observed
23, so the copy assertion can fail; the DK pre-click `copy empty` read and DL are its differentials,
and the control leg proves DK is not vacuous. Headless (`--offscreen`, no screenshot): no rendered
frame inspected, no visual claim made.

### Engines traps this slice cost (measured, not read)

1. **A hopper broken over the void loses its contents.** The hopper sits in the floor hole (y=100)
   over the End void; the first DK attempt destroyed it and the copied card fell through the hole
   and was never collected. A stone at y=99 under it catches the spill; the card is then collected
   from inside the hole.
2. **SNBT renders `id: 23` with a space.** The hopper poll first grepped `id:23`.
3. **DI's leftover charge item keeps draining the shared pool.** In the full run, DI's charged
   powercell stays in cell 240's slot 2 and draws 30,000 FE a tick from the net=23 pool forever;
   DK's seeded 50,000 read back as local 0 within two ticks. DK pulls that item out through a
   hopper under cell 240 first (skipped in the focused run, where no cell stands there).
4. **The remote slot runner pulls stale evidence back over canonical log names** (its synced copy
   of `sdk-clippy.log`/`sdk-test.log` is a November file): logs captured under fresh suffixed
   names survive; the canonical copies are made after the last forwarded run. The canonical test
   log was re-run scoped-local for the same reason (the remote copy's `.hmod` is excluded from
   sync, so its `PACKAGE` line cannot name the delivered bytes), and the e2e legs ran scoped-local
   because the forwarded runner cannot see the local exported game/ctl the script launches.

### Coverage of the card-copy slot (slice 17)

| family | state |
|---|---|
| slot 1 (`SLOT_CARDCOPY`), click-in, output-only, every face | tested (DK click + hopper pull-out; unit test pins the container) |
| `onUpdateSlot(1)`: write the cell's current networkId onto the inserted card | tested (DK: blank -1 reads back net=23 off the live slot stack; unit tests pin the route) |
| slot 0 link unchanged (linked card, empty slot 0) | tested (DA–DE legs in the full run; DK's fresh-cell link of the copied card) |
| the copied card links a fresh cell into the shared pool | tested (DK: fresh cell net=23 n=2, pool 50,000 at both ends, parsed) |
| stone refused in slot 1, stays server-side | tested (DL) |
| unlinked cell copies nothing | tested by the route's unit tests (upstream writes -1; port refuses — deviation above); DL's cell is unlinked with a stone, not a card |
| the GUI and renderer | not ported (client tier; gap 11) |

### Changelog for 0.1.17

> The dimensional cell gains its card-copy slot (slot 1): a blank powercell card clicked in has
> the cell's current channel written onto its own typed component (upstream's `onUpdateSlot(1,
> stack)` → `PowerCellCardItem.setId(stack, getNetworkId())`), so it leaves the cell linked to
> that channel. The copy slot is output-only (click-in, automation-out — this port's stand-in for
> upstream's GUI slot), and the dimcell readout names the copied card and its channel. Version
> 0.1.17.

### Artifact (0.1.17)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 237,990 B | `257d77a06568ae74c3c76c7954a12c7519fb1009826247dd41d3a550042da8b3` | 194 |

Built twice (`cmp` identical, no packed Cargo.lock), check and fits green at pin 11cd443,
verify-sdk-package 1/1, licence check green on tree and package, and the in-game legs ran on these
bytes. The 0.1.16 artifact was 236,069 B at the same pin.

## Slice 18 — the dimensional cells' recipes, two-package (package 0.1.18)

Gap line it comes from: slice 14's coverage row *"the three cell recipes —
`blocked(parent-absent)`"* and slice 17's Next slice. Class **content**, tier **machines**: no new
block or hook — the carried recipes already exist; what changes is the game they are proven in
(rftoolsbase's content loaded beside this package) and a pure recipe spec in `runtime.rs`.

### The gate, re-derived first (evidence `../_shared/evidence/rftoolspower/dimcell-recipes-gate.log`)

From the jar (`rftoolspower-1.21-7.0.6.jar`, sha256 `259ebd61…`):
`dimensionalcell_simple` is `RdR/qFq/RdR` — 4 `minecraft:redstone_block`, 2 `minecraft:diamond`,
2 `minecraft:quartz`, centre `F` = `rftoolsbase:machine_frame` — result
`rftoolspower:dimensionalcell_simple` x1. The port's carried JSON matches the jar's semantically
(normalised compare in the gate log: match True for all three cells). `dimensionalcell` (normal)
is `RdR/PFP/ReR` with the same frame centre. `dimensionalcell_advanced` is `R*R/*K*/R*R` with
`*` = `rftoolsbase:infused_diamond` x4 and `K` = `rftoolspower:dimensionalcell`.

The parent evidence (rftoolsbase tree read-only): its on-disk package
(`rftoolsbase.hmod` 0.2.2, 40,089 B, sha256 `4e09f4f8…`) carries `machine_frame` (item
declaration, model, recipe; 11 text hits) and **no** `infused_diamond` (0 hits in every text
entry, no such path in the tree). Verdicts: simple + normal **present** via the parent frame;
advanced **`blocked(rftoolsbase:infused_diamond-absent)`**, re-verified.

Two-package load route (measured, probe logs in `dimcell-recipes/`): passing the shipped
`rftoolsbase.hmod` itself as `--dev-mod` does **not** register the item ("Unknown item
'rftoolsbase:machine_frame'" — its `[native]` pin `0a875da` is retired and refused at 11cd443).
The harness therefore unpacks a scratch copy of the parent package with only `assets/`+`data/`
and the `[native]` table stripped from the copy's manifest, and loads that content `.hmod` as
a second `--dev-mod` in every launch (the tree is never edited; `machine_frame` is a plain data
item, so its content registration is the surface the recipes bind to). At the pin, `--dev-mod`
content packages are always on (`selection::content_packages_read`: not-native + dev).

### Red → green

`../_shared/evidence/rftoolspower/red-dimcell-recipes.log`: `186 passed; 4 failed`, each
`not yet implemented: dimcell_recipe / dimcell_recipe_crafts is not written yet`. Green:
**192 passed** — 4 runtime tests pin `dimcell_recipe` (simple: 4 redstone blocks, 2 diamonds,
2 quartz, 1 frame → simple x1; normal: 4/1/2/1/1 → normal x1; advanced/creative `None` under
`DIM_CELL_ADVANCED_BLOCKER`), the stone-centre differential (`dimcell_recipe_crafts`), plus
2 support tests tying the spec to the carried recipe JSONs.

### In game (evidence under `../_shared/evidence/rftoolspower/dimcell-recipes/` and `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: two-mod e2e `native-11cd443-790458598f6d`
(`rfpowerharness` 0.1.0 + `rftoolspower` 0.1.18), plus the parent content `.hmod` as
`--dev-mod` on every launch. Headless (`--offscreen`, no screenshot): no visual claim.

| log | verdict |
|---|---|
| `e2e-dimrecipes-only.log` | **PASS**, `EXIT:0` — A–BS inline + DM/DN focused |
| `e2e-dimrecipes.log` | **PASS**, `EXIT:0` — the whole port A–DL + DM/DN in one run (DI/DJ/DK/DL same run, relative counts per slice 17) |
| `e2e-dimrecipes-selftest.log` | `FAIL: selftest: the simple recipe crafted 'rftoolspower:dimensionalcell_simple' (artefact: … x1), so asserting rftoolspower:dimensionalcell fails — the assertion is alive`, `EXIT:1` |
| `e2e-dimrecipes-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |

| phase | what it asserts (observed) |
|---|---|
| DM | parent gate in game (`give rftoolsbase:machine_frame` → held x1, else the leg fails naming the missing parent), then the exact simple pattern crafts result slot `rftoolspower:dimensionalcell_simple`, parked x1 in the inventory with **every ingredient at exactly 0 left** (given exact counts first); the normal pattern then crafts `rftoolspower:dimensionalcell` x1, likewise consumed exactly |
| DN | the same simple pattern with a stone in the frame's cell: result slot **empty** (parsed) — the differential; the advanced pattern `R*R/*K*/R*R` with plain diamonds in the `*` cells and a real `dimensionalcell` centre: result slot **empty** — `infused_diamond` absent is load-bearing, not assumed |

Counterfactual: `SELFTEST=dimcell-recipes` asserts the normal id in DM's result slot and fails
naming the observed simple id, so the result-id assertion can fail; DN's stone pattern is DM's
differential.

### Coverage of the cell recipes (slice 18)

| family | state |
|---|---|
| `dimensionalcell_simple` recipe (frame centre) | tested (DM: result id + x1 parsed off the result slot and the inventory; ingredients consumed exactly; unit tests pin the spec and the carried JSON) |
| `dimensionalcell` recipe (frame centre) | tested (DM second pattern, same assertions) |
| `dimensionalcell_advanced` recipe | tested (slice 22, DU: result id + x1 parsed off the result slot and the inventory; ingredients consumed exactly, including `rftoolsbase:infused_diamond` x4; DN's plain-diamond pattern empty is the differential) |
| `dimensionalcell_creative` | no recipe upstream (jar carries none) — not applicable |
| stone-centre differential | tested (DN empty result slot; DE's single-package stone patterns still craft nothing in the full run) |

### Changelog for 0.1.18

> The dimensional cells' recipes are proven in a two-package game: with rftoolsbase's content
> loaded beside this package, `dimensionalcell_simple` crafts x1 from exactly 4 redstone
> blocks, 2 diamonds, 2 quartz and a machine frame, and `dimensionalcell` likewise (4 redstone
> blocks, 1 diamond, 2 prismarine shards, a frame, 1 emerald) — result ids parsed and every
> ingredient consumed. The advanced recipe stays
> blocked(rftoolsbase:infused_diamond-absent): a plain diamond in its cells crafts nothing.
> Version 0.1.18.

### Artifact (0.1.18)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 239,785 B | `00390120b1bc17d03395156ae032753fb1331457cb014fccf83fc71d2ad26158` | 194 |

Built twice forwarded (`cmp` identical, no packed Cargo.lock), check and fits green at pin
11cd443, verify-sdk-package 1/1 (192 tests), licence check green on tree and package, and all
in-game legs ran on these bytes. The 0.1.17 artifact was 237,990 B at the same pin.

Build coordination: `BUILD_LOCAL` unset (forwarded) for test/clippy/fmt/build/check/fits; the
canonical test/clippy/fmt logs were re-run scoped-local because the remote runner's synced copy
excludes `*.hmod` (its `PACKAGE` line cannot name the delivered bytes — slice-17 precedent),
and the e2e legs ran scoped-local after the forwarded attempts failed at the exact slice-17
step (`set CTL= to the horizon-ctl of this pin`, logged in `dimcell-recipes/`).

## Slice 19 — the coal generator's recipe, two-package (package 0.1.19)

Gap line it comes from: gap 7 (the generator recipe's crafting — slice 18's Next slice verbatim).
Class **content**, tier **machines**: no new block or hook — the carried recipe already exists;
what changes is the game it is proven in (rftoolsbase's content loaded beside this package) and a
pure recipe spec in `runtime.rs`.

### The gate, re-derived first (evidence `../_shared/evidence/rftoolspower/generator-recipe-gate.log`)

From the jar (`rftoolspower-1.21-7.0.6.jar`, sha256 `259ebd61…`): `coalgenerator` is
`cTc/cFc/cTc` — `c` = `#minecraft:coals` (6 cells), `T` = `minecraft:redstone_torch` (2),
`F` = `rftoolsbase:machine_frame` (centre) — result `rftoolspower:coalgenerator` x1. The port's
carried JSON matches the jar's semantically (normalised compare in the gate log: match True).
The parent evidence (rftoolsbase tree read-only): its package (`rftoolsbase.hmod` 40,089 B,
sha256 `4e09f4f8…`) carries `machine_frame` (6 entries, 9 text files) and no
`infused_enderpearl`, no `infused_diamond`, no `ender_pearls` tag and no `rods/blaze` tag
(0 entries and 0 text hits each; no tag file in either tree). Verdicts: the generator recipe is
**present** via the parent frame; the absent parts stay blocked per part —
`blocked(rftoolsbase:infused_enderpearl-absent)`, `blocked(#c:ender_pearls-absent)`,
`blocked(#c:rods/blaze-absent)` — re-verified by grep for slice 19 and pinned as runtime constants.

Two-package load route (slice 18's, reused unchanged): the shipped parent `.hmod` as `--dev-mod`
refuses "Unknown item 'rftoolsbase:machine_frame'" (its `[native]` pin `0a875da` is retired);
the harness loads a scratch content copy (`assets/`+`data/`, `[native]` stripped from the copy's
manifest only; tree read-only) beside this package on every launch.

### Red → green

`../_shared/evidence/rftoolspower/red-generator-recipe.log`: `193 passed; 3 failed`, each
`not yet implemented: generator_recipe / generator_recipe_crafts is not written yet`. Green:
**196 passed** — 3 runtime tests pin `generator_recipe` (6 `#minecraft:coals`, 2 redstone
torches, 1 machine frame → `rftoolspower:coalgenerator` x1), the stone-centre differential
(`generator_recipe_crafts`), and the three absent-part blocker constants, plus 1 support test
tying the spec to the carried recipe JSON.

### In game (evidence under `../_shared/evidence/rftoolspower/generator-recipe/` and `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: two-mod e2e `native-11cd443-ebca6670d91a`
(`rfpowerharness` 0.1.0 + `rftoolspower` 0.1.19), plus the parent content `.hmod` as
`--dev-mod` on every launch. Headless (`--offscreen`, no screenshot): no visual claim.

| log | verdict |
|---|---|
| `e2e-generator-only.log` | **PASS**, `EXIT:0` — A–BS inline + DO/DP focused |
| `e2e-generator.log` | **PASS**, `EXIT:0` — the whole port A–DL + DM/DN + DO/DP in one run (DI/DJ/DK/DL same run, relative counts preserved) |
| `e2e-generator-selftest.log` | `FAIL: selftest: the generator recipe crafted 'rftoolspower:coalgenerator' (artefact: rftoolspower:coalgenerator x1), so asserting rftoolspower:dimensionalcell_simple fails — the assertion is alive`, `EXIT:1` |
| `e2e-generator-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |

| phase | what it asserts (observed) |
|---|---|
| DO | parent gate in game (`give rftoolsbase:machine_frame` → held x1, else the leg fails naming the missing parent), then the exact `cTc/cFc/cTc` pattern (coal for the `#minecraft:coals` cells) crafts result slot `rftoolspower:coalgenerator`, parked x1 in the inventory with **every ingredient at exactly 0 left** (given exact counts first: 6 coal, 2 redstone torches, 1 frame) |
| DP | the same pattern with a stone in the frame's cell: result slot **empty** (parsed) — the differential for DO, and phase M's pattern re-parsed in the two-package game |

Counterfactual: `SELFTEST=generator-recipe` asserts `rftoolspower:dimensionalcell_simple` in
DO's result slot and fails naming the observed `rftoolspower:coalgenerator`, so the result-id
assertion can fail; DP's stone pattern is DO's differential.

### Coverage of the generator recipe (slice 19)

| family | state |
|---|---|
| `coalgenerator` recipe (frame centre, rest vanilla) | tested (DO: result id + x1 parsed off the result slot and the inventory; ingredients consumed exactly; unit tests pin the spec and the carried JSON) |
| stone-centre differential | tested (DP empty result slot; phase M's single-package stone pattern still crafts nothing in the full run) |
| recipes naming `rftoolsbase:infused_enderpearl` | `blocked(rftoolsbase:infused_enderpearl-absent)` (gate: 0 hits in the parent package) |
| recipes naming `#c:ender_pearls` | `blocked(#c:ender_pearls-absent)` (gate: 0 hits, no tag file in either tree) |
| recipes naming `#c:rods/blaze` | `blocked(#c:rods/blaze-absent)` (gate: 0 hits, no tag file in either tree) |

### Changelog for 0.1.19

> The coal generator's recipe is proven in a two-package game: with rftoolsbase's content loaded
> beside this package, `rftoolspower:coalgenerator` crafts x1 from exactly 6 coals
> (`#minecraft:coals`), 2 redstone torches and a machine frame — result id parsed and every
> ingredient consumed. A stone in the frame's cell crafts nothing. Recipes naming
> `rftoolsbase:infused_enderpearl`, `#c:ender_pearls` or `#c:rods/blaze` stay blocked per part:
> those parts are absent from the parent package (0 hits, re-verified). Version 0.1.19.

### Artifact (0.1.19)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 240,567 B | `385ee7ddbe80ce52da42237653186b0f98bfecdb629e633b0e14f445f76d3c52` | 194 |

Built twice forwarded (`cmp` identical, no packed Cargo.lock), check and fits green at pin
11cd443, verify-sdk-package 1/1 (196 tests), licence check green on tree and package, and all
in-game legs ran on these bytes. The 0.1.18 artifact was 239,785 B at the same pin.

Build coordination: `BUILD_LOCAL` unset (forwarded) first for every step; the forwarded fits
step does not forward (local slot) and takes the campaign-relative invocation, the forwarded
clippy attempts failed 127 (`tools/gates.sh: No such file or directory`, logged), and the
canonical test/clippy/fmt logs were re-run scoped-local because the remote runner's synced copy
excludes `*.hmod` (its `PACKAGE` line cannot name the delivered bytes — slice-18 precedent);
the e2e legs ran scoped-local after the forwarded attempt failed at the exact slice-17/18
step (`set CTL= to the horizon-ctl of this pin`, EXIT:1, logged in `generator-recipe/`), with
one further local attempt renamed out of the leg pattern when the port-relative script path
doubled (127).

## Slice 20 — the power monitor's recipe, two-package (package 0.1.20)

Gap line it comes from: the power-monitor coverage row *"the recipe's craft —
`blocked(rftoolsbase:machine_base-absent)` (phase T proves the pattern crafts nothing)"*
and gap 7's remaining parent-centred recipes (slice 19's Next slice verbatim).
Class **content**, tier **machines**: no new block or hook — the carried recipe already exists;
what changes is the game it is proven in (rftoolsbase's content loaded beside this package) and a
pure recipe spec in `runtime.rs`.

### The gate, re-derived first (evidence `../_shared/evidence/rftoolspower/monitor-recipe-gate.log`)

From the jar (`rftoolspower-1.21-7.0.6.jar`, sha256 `259ebd61…`): `power_monitor` is
`" P "/"rAr"/" R "` — `P` = `minecraft:comparator` (1), `r` = `minecraft:redstone` (2),
`A` = `rftoolsbase:machine_base` (1, centre), `R` = `minecraft:redstone_block` (1) — result
`rftoolspower:power_monitor` x1. The port's carried JSON matches the jar's semantically
(normalised compare in the gate log: match True). The parent evidence (rftoolsbase tree
read-only, CURRENT package bytes on disk at gate time: `rftoolsbase.hmod` 0.2.3, 54,639 B,
sha256 `c9a11118…`): `machine_base` present (6 entries including
`data/rftoolsbase/horizon/item/machine_base.json`, 9 text files / 10 hits); the three vanilla
parts are item literals in the recipe key (no tag). Verdict: the monitor recipe is **present**
via the parent base — gate green, no `blocked(parent-symbol: …)` pin needed for this recipe.
Neighbour census recorded as-is in the gate log (not re-proven in this slice): the 0.2.3 parent
package also carries `infused_diamond` and `infused_enderpearl` entries and a `#c:ender_pearls`
tag file (`minecraft:ender_pearl`), while `#c:rods/blaze` stays 0 entries / 0 hits
(`blocked(#c:rods/blaze-absent)` per census). Those recipes keep their slice-18/19 coverage
rows until their own in-game slices; a package census alone does not prove registration or
crafting. The parent was mid-recut during this slice: it moved to 0.2.4 (59,998 B,
sha256 `198a0c97…`) between the full run and the selftest leg, and each leg's log names the
parent sha it loaded (focused/full on `c9a11118…`, selftest/control on `198a0c97…`); DQ
crafted on both. The tree was never written (read-only; scratch content copy only).

Two-package load route (slice 18's, reused unchanged): the harness loads a scratch content
copy (`assets/`+`data/`, `[native]` stripped from the copy's manifest only; tree read-only)
beside this package on every launch, and logs the parent package sha it copied from.

### Red → green

`../_shared/evidence/rftoolspower/red-monitor-recipe.log`: forwarded first (BUILD_LOCAL unset;
one campaign-relative attempt logged 127 in `red-monitor-recipe-forwarded-path127.log` because
the remote runner's cwd is the port dir, then port-relative) — `196 passed; 3 failed`, each
`not yet implemented: monitor_recipe / monitor_recipe_crafts is not written yet`. Green:
**199 passed** — 2 runtime tests pin `monitor_recipe` (1 comparator, 2 redstone, 1 machine
base, 1 redstone block → `rftoolspower:power_monitor` x1) and the stone-centre differential
(`monitor_recipe_crafts`), plus 1 support test tying the spec to the carried recipe JSON.

### In game (evidence under `../_shared/evidence/rftoolspower/monitor-recipe/` and `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: two-mod e2e `native-11cd443-bc29d61640ae`
(`rfpowerharness` 0.1.0 + `rftoolspower` 0.1.20), plus the parent content `.hmod` as
`--dev-mod` on every launch. Headless (`--offscreen`, no screenshot): no visual claim.

| log | verdict |
|---|---|
| `e2e-monitor-only.log` | **PASS**, `EXIT:0` — A–BS inline + DQ/DR focused |
| `e2e-monitor.log` | **PASS**, `EXIT:0` — the whole port A–DR in one run (DM/DN, DO/DP, DI/DJ/DK/DL same run, relative counts preserved) |
| `e2e-monitor-selftest.log` | `FAIL: selftest: the monitor recipe crafted 'rftoolspower:power_monitor' (artefact: rftoolspower:power_monitor x1), so asserting rftoolspower:coalgenerator fails — the assertion is alive`, `EXIT:1` |
| `e2e-monitor-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |

| phase | what it asserts (observed) |
|---|---|
| DQ | parent gate in game (`give rftoolsbase:machine_base` → held x1, else the leg fails naming the missing parent), then the exact `" P "/"rAr"/" R "` pattern crafts result slot `rftoolspower:power_monitor`, parked x1 in the inventory with **every ingredient at exactly 0 left** (given exact counts first: 1 comparator, 2 redstone, 1 machine base, 1 redstone block) |
| DR | the same pattern with a stone in the base's cell (phase T's pattern): result slot **empty** (parsed) — the differential for DQ |

Counterfactual: `SELFTEST=monitor-recipe` asserts `rftoolspower:coalgenerator` in DQ's result
slot and fails naming the observed `rftoolspower:power_monitor`, so the result-id assertion can
fail; DR's stone pattern is DQ's differential.

### Coverage of the monitor recipe (slice 20)

| family | state |
|---|---|
| `power_monitor` recipe (base centre, rest vanilla) | tested (DQ: result id + x1 parsed off the result slot and the inventory; ingredients consumed exactly; unit tests pin the spec and the carried JSON) |
| stone-centre differential | tested (DR empty result slot; phase T's single-package stone pattern still crafts nothing in the full run) |
| recipes naming `#c:rods/blaze` | `blocked(#c:rods/blaze-absent)` (gate census on the current parent package: 0 entries / 0 hits) |
| other parent parts (`infused_diamond`, `infused_enderpearl`, `#c:ender_pearls`, `dimensionalshard`) | present in the current parent package census (gate log) but **not re-proven in game in this slice** — their slice-18/19 rows stand until their own two-package slices |

### Changelog for 0.1.20

> The power monitor's recipe is proven in a two-package game: with rftoolsbase's content loaded
> beside this package, `rftoolspower:power_monitor` crafts x1 from exactly 1 comparator,
> 2 redstone, 1 machine base and 1 redstone block — result id parsed and every ingredient
> consumed. A stone in the base's cell (phase T's pattern) crafts nothing. Recipes naming
> `#c:rods/blaze` stay blocked: that tag is absent from the parent package (0 hits,
> re-verified). Version 0.1.20.

### Artifact (0.1.20)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 240,951 B | `4854594f64cdffa27e5ccbc77799a6407d0464ade2d37372c9b1629895859e4c` | 194 |

Built twice forwarded (`cmp` identical, no packed Cargo.lock), check and fits green at pin
11cd443, verify-sdk-package 1/1 (199 tests), licence check green on tree and package, and all
in-game legs ran on these bytes. The 0.1.19 artifact was 240,567 B at the same pin.

Build coordination: `BUILD_LOCAL` unset (forwarded) first for every step; the forwarded fits
step does not forward (local slot, 127 attempt logged campaign-relative) and takes the
campaign-relative invocation; the forwarded clippy/fmt/build/check steps ran port-relative
(remote cwd is the port dir — one campaign-relative red attempt logged 127 first). The
canonical test/clippy/fmt logs were **re-run scoped-local AFTER the e2e legs** (the remote
runner's synced copy excludes `*.hmod`, so a forwarded `PACKAGE` line names stale bytes, and
an evidence sync during the legs can restore stale canonicals — the slice-19 trap; the re-run
logs name `4854594f…` / 240,951 B); the e2e legs ran scoped-local after the forwarded attempt
failed at the exact slice-17/18/19 step (`set CTL= to the horizon-ctl of this pin`, EXIT:1,
logged in `monitor-recipe/`), in the slice-19 form (build-slot e2e from the campaign root,
script `ports/rftoolspower/tools/e2e.sh`, never path-doubled).

## Slice 21 — the ender monitor's recipe, two-package (package 0.1.21)

Gap line it comes from: the ender-monitor coverage row *"the recipe —
`blocked(rftoolsbase:machine_base-absent)` (AS proves the pattern crafts nothing)"* and
gap 7's remaining parent-centred recipes (slice 20's Next slice verbatim: the ender monitor
recipe, centre `machine_base`, `#c:ender_pearls`).
Class **content**, tier **machines**: no new block or hook — the carried recipe already exists;
what changes is the game it is proven in (rftoolsbase's content loaded beside this package) and a
pure recipe spec in `runtime.rs`.

### The gate, re-derived first (evidence `../_shared/evidence/rftoolspower/endermonitor-recipe-gate.log`)

From the jar (`rftoolspower-1.21-7.0.6.jar`, sha256 `259ebd61…`): `ender_monitor` is
`" o "/"rAr"/"TrT"` — `o` = `#c:ender_pearls` (1), `r` = `minecraft:redstone` (3 cells),
`A` = `rftoolsbase:machine_base` (1, centre), `T` = `minecraft:redstone_torch` (2) — result
`rftoolspower:ender_monitor` x1. The port's carried JSON matches the jar's semantically
(normalised compare in the gate log: match True). The parent evidence (rftoolsbase tree
read-only, CURRENT package bytes on disk at gate time: `rftoolsbase.hmod` 0.2.5, 67,438 B,
sha256 `e1a4ffac…`): `machine_base` present (6 entries including
`data/rftoolsbase/horizon/item/machine_base.json`, 9 text files / 10 hits) and the
`#c:ender_pearls` tag file present (`data/c/tags/item/ender_pearls.json`, values
`[minecraft:ender_pearl]`); redstone and redstone torches are vanilla item literals.
Verdict: the ender monitor recipe is **present** via the parent base and the pearl tag —
gate green, no `blocked(parent-symbol: …)` pin needed for this recipe, and the slice-19
`#c:ender_pearls-absent` blocker constant is removed (its four cells are proven by DS).
`#c:rods/blaze` stays 0 entries / 0 hits (`blocked(#c:rods/blaze-absent)` stands).
Neighbour census recorded as-is in the gate log (not re-proven here): the same 0.2.5 parent
package carries `infused_diamond` and `infused_enderpearl` entries. The parent package did
not move during this slice: every leg logs parent sha `e1a4ffac…` (0.2.5, 67,438 B).

Two-package load route (slice 18's, reused unchanged): the harness loads a scratch content
copy (`assets/`+`data/`, `[native]` stripped from the copy's manifest only; tree read-only)
beside this package on every launch, and logs the parent package sha it copied from.

### Red → green

`../_shared/evidence/rftoolspower/red-endermonitor-recipe.log`: forwarded first (BUILD_LOCAL
unset; one campaign-relative attempt logged 127 in
`red-endermonitor-recipe-forwarded-path127.log` because the remote runner's cwd is the port
dir, then port-relative) — `199 passed; 3 failed`, each
`not yet implemented: ender_monitor_recipe / ender_monitor_recipe_crafts is not written yet`.
Green: **202 passed** — 2 runtime tests pin `ender_monitor_recipe` (1 `#c:ender_pearls`,
3 redstone, 1 machine base, 2 redstone torches → `rftoolspower:ender_monitor` x1) and the
stone-centre differential (`ender_monitor_recipe_crafts`), plus 1 support test tying the
spec to the carried recipe JSON. The stale `ENDER_PEARLS_BLOCKER` constant is removed and
its assertion dropped from `the_absent_parent_parts_stay_blocked_per_part` (the infused
enderpearl and blaze-rod blockers stay).

### In game (evidence under `../_shared/evidence/rftoolspower/endermonitor-recipe/` and `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: two-mod e2e `native-11cd443-a784b83255b4`
(`rfpowerharness` 0.1.0 + `rftoolspower` 0.1.21), plus the parent content `.hmod` as
`--dev-mod` on every launch. Headless (`--offscreen`, no screenshot): no visual claim.

| log | verdict |
|---|---|
| `e2e-endermonitor-only.log` | **PASS**, `EXIT:0` — A–BS inline + DS/DT focused |
| `e2e-endermonitor.log` | **PASS**, `EXIT:0` — the whole port A–DT in one run (DM/DN, DO/DP, DQ/DR, DI/DJ/DK/DL same run, relative counts preserved) |
| `e2e-endermonitor-selftest.log` | `FAIL: selftest: the ender monitor recipe crafted 'rftoolspower:ender_monitor' (artefact: rftoolspower:ender_monitor x1), so asserting rftoolspower:power_monitor fails — the assertion is alive`, `EXIT:1` |
| `e2e-endermonitor-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |

| phase | what it asserts (observed) |
|---|---|
| DS | parent gate in game (`give rftoolsbase:machine_base` → held x1 and `give minecraft:ender_pearl` → held x1, else the leg fails naming the missing part), then the exact `" o "/"rAr"/"TrT"` pattern crafts result slot `rftoolspower:ender_monitor`, parked x1 in the inventory with **every ingredient at exactly 0 left** (given exact counts first: 1 ender pearl, 3 redstone, 1 machine base, 2 redstone torches) |
| DT | the same pattern with a stone in the base's cell: result slot **empty** (parsed) — the differential for DS |

Counterfactual: `SELFTEST=ender-monitor` asserts `rftoolspower:power_monitor` in DS's result
slot and fails naming the observed `rftoolspower:ender_monitor`, so the result-id assertion can
fail; DT's stone pattern is DS's differential.

### Coverage of the ender monitor recipe (slice 21)

| family | state |
|---|---|
| `ender_monitor` recipe (base centre, `#c:ender_pearls` top cell, rest vanilla) | tested (DS: result id + x1 parsed off the result slot and the inventory; ingredients consumed exactly, including `rftoolsbase:machine_base` and the pearl; unit tests pin the spec and the carried JSON) |
| stone-centre differential | tested (DT empty result slot; phase AS's single-package stone pattern still crafts nothing in the full run) |
| recipes naming `#c:rods/blaze` | `blocked(#c:rods/blaze-absent)` (gate census on the current parent package: 0 entries / 0 hits; row unchanged) |
| remaining parent-centred recipes (queue) | advanced dimensional-cell (`infused_diamond` — next), cell1 (centre `machine_frame` with this port's own `power_core1`), endergenic pair (parts register first), blazing (`blocked(#c:rods/blaze-absent)`); slice-18/19 rows stand until their own slices |

### Changelog for 0.1.21

> The ender monitor's recipe is proven in a two-package game: with rftoolsbase's content loaded
> beside this package, `rftoolspower:ender_monitor` crafts x1 from exactly 1 ender pearl
> (`#c:ender_pearls`), 3 redstone, 1 machine base and 2 redstone torches — result id parsed and
> every ingredient consumed, including the parent machine base and the pearl. A stone in the
> base's cell crafts nothing. Recipes naming `#c:rods/blaze` stay blocked: that tag is absent
> from the parent package (0 hits, re-verified). Version 0.1.21.

### Artifact (0.1.21)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 241,257 B | `e68234b513fe5ab9628023210b1f3dac30e105a50a0f0f1260642df55ffbee10` | 194 |

Built twice forwarded (`cmp` identical, no packed Cargo.lock), check and fits green at pin
11cd443, verify-sdk-package 1/1 (202 tests), licence check green on tree and package, and all
in-game legs ran on these bytes. The 0.1.20 artifact was 240,951 B at the same pin.

Build coordination: `BUILD_LOCAL` unset (forwarded) first for every step; the forwarded fits
step does not forward (local slot, 127 attempt logged campaign-relative) and takes the
campaign-relative invocation; the forwarded clippy/fmt/build/check steps ran port-relative
(remote cwd is the port dir — one campaign-relative red attempt logged 127 first). The
canonical test/clippy/fmt logs were **re-run scoped-local AFTER the e2e legs** (the remote
runner's synced copy excludes `*.hmod`, so a forwarded `PACKAGE` line names stale bytes, and
an evidence sync during the legs can restore stale canonicals — the slice-19/20 trap; the
re-run logs name `e68234b5…` / 241,257 B); the e2e legs ran scoped-local after the forwarded
attempt failed at the exact slice-17/18/19/20 step (`set CTL= to the horizon-ctl of this pin`,
EXIT:1, logged in `endermonitor-recipe/`), in the slice-19 form (build-slot e2e from the
campaign root, script `ports/rftoolspower/tools/e2e.sh`, never path-doubled). The parent
package stayed at `e1a4ffac…` (0.2.5) on every leg.

## Slice 22 — the advanced dimensional-cell recipe, two-package (package 0.1.22)

Gap line it comes from: the `dimensionalcell_advanced` coverage row
`blocked(rftoolsbase:infused_diamond-absent)` (slices 14/18) and slice 21's Next slice
verbatim (the advanced dimensional-cell recipe, gated on the CURRENT parent package first).
Class **content**, tier **machines**: no new block or hook — the carried recipe already
exists; what changes is the game it is proven in (rftoolsbase's content loaded beside this
package) and the pure recipe spec in `runtime.rs` (`dimcell_recipe` now carries the advanced
tier; the `DIM_CELL_ADVANCED_BLOCKER` constant is gone).

### The gate, re-derived first (evidence `../_shared/evidence/rftoolspower/dimcell-advanced-gate.log`)

From the jar (`rftoolspower-1.21-7.0.6.jar`, sha256 `259ebd61…`, 579,975 B):
`dimensionalcell_advanced` is `R*R/*K*/R*R` — decoded from the jar JSON, not assumed:
`R` = `minecraft:redstone_block` (4 corner cells), `*` = `rftoolsbase:infused_diamond`
(4 edge-mid cells), `K` = `rftoolspower:dimensionalcell` (1 centre cell) — result
`rftoolspower:dimensionalcell_advanced` x1. The port's carried JSON matches the jar's
semantically (normalised compare in the gate log: match True). The parent evidence
(rftoolsbase tree read-only, CURRENT package bytes on disk at gate time:
`rftoolsbase.hmod` 0.2.5, 67,438 B, sha256 `e1a4ffac…`): `infused_diamond` present
(5 entries including `data/rftoolsbase/horizon/item/infused_diamond.json`, 6 text files /
7 hits); `minecraft:redstone_block` is a vanilla item literal in the recipe key (no tag);
the centre `rftoolspower:dimensionalcell` is this port's own item (DM). Verdict: the
advanced recipe is **present** via the parent infused diamond — gate green subject to the
in-game registration proof (DU's give-gate), which passed. `#c:rods/blaze` stays
0 entries / 0 hits (`blocked(#c:rods/blaze-absent)` stands). The parent recut mid-slice:
it moved to 0.2.6 (73,992 B, sha256 `33db6a7d…`) between the full run and the selftest leg,
and each leg's log names the parent sha it loaded (focused/full on `e1a4ffac…` 0.2.5,
selftest/control on `33db6a7d…` 0.2.6); DU crafted on the 0.2.5 bytes and the selftest
inversion observed the advanced id on the 0.2.6 bytes. The tree was never written
(read-only; scratch content copy only).

Two-package load route (slices 18-21's, reused unchanged): the harness loads a scratch
content copy (`assets/`+`data/`, `[native]` stripped from the copy's manifest only; tree
read-only) beside this package on every launch, and logs the parent package sha it copied from.

### Red → green

`../_shared/evidence/rftoolspower/red-dimcell-advanced.log`: forwarded first (BUILD_LOCAL
unset, port-relative) — `201 passed; 3 failed`: the advanced spec test and the carried-JSON
support test panicked on `expect("the advanced recipe is carried")`, and the centre test
failed on `the advanced cell crafts with the normal cell in the centre`. Green:
**204 passed** — 2 runtime tests pin `dimcell_recipe(DimTier::Advanced)` (4 redstone blocks,
4 `rftoolsbase:infused_diamond`, 1 `rftoolspower:dimensionalcell` →
`rftoolspower:dimensionalcell_advanced` x1; creative still `None`) and
`dimcell_recipe_crafts` for the advanced centre (normal cell crafts, stone and machine
frame do not), plus 1 support test tying the spec to the carried recipe JSON
(`R*R`/`*K*` rows). The stale `DIM_CELL_ADVANCED_BLOCKER` constant is removed.

### In game (evidence under `../_shared/evidence/rftoolspower/dimcell-advanced/` and `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: two-mod e2e `native-11cd443-191cdb2d8084`
(`rfpowerharness` 0.1.0 + `rftoolspower` 0.1.22), plus the parent content `.hmod` as
`--dev-mod` on every launch. Headless (`--offscreen`, no screenshot): no visual claim.

| log | verdict |
|---|---|
| `e2e-dimcelladvanced-only.log` | **PASS**, `EXIT:0` — A–BS inline + DU focused |
| `e2e-dimcelladvanced.log` | **PASS**, `EXIT:0` — the whole port A–DU in one run (DM/DN, DO/DP, DQ/DR, DS/DT, DI/DJ/DK/DL same run, relative counts preserved) |
| `e2e-dimcelladvanced-selftest.log` | `FAIL: selftest: the advanced recipe crafted 'rftoolspower:dimensionalcell_advanced' (artefact: rftoolspower:dimensionalcell_advanced x1), so asserting rftoolspower:dimensionalcell fails — the assertion is alive`, `EXIT:1` |
| `e2e-dimcelladvanced-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |

| phase | what it asserts (observed) |
|---|---|
| DU | parent gate in game (`give rftoolsbase:infused_diamond` → held x1 and `give rftoolspower:dimensionalcell` → held x1, else the leg fails naming `blocked(parent-symbol: infused_diamond)` / the missing centre), then the exact `R*R/*K*/R*R` pattern crafts result slot `rftoolspower:dimensionalcell_advanced`, parked x1 in the inventory with **every ingredient at exactly 0 left** (given exact counts first: 4 redstone blocks, 4 infused diamonds, 1 normal cell) |
| DN (differential, same full run) | the advanced pattern with plain diamonds in the `*` cells and a real `dimensionalcell` centre: result slot **empty** (parsed) — a plain diamond is not the infused diamond |

Counterfactual: `SELFTEST=dimcell-advanced` asserts `rftoolspower:dimensionalcell` in DU's
result slot and fails naming the observed `rftoolspower:dimensionalcell_advanced`, so the
result-id assertion can fail; DN's plain-diamond pattern is DU's differential.

### Coverage of the advanced dimensional-cell recipe (slice 22)

| family | state |
|---|---|
| `dimensionalcell_advanced` recipe (infused-diamond edge-mid cells, normal-cell centre, redstone-block corners) | tested (DU: result id + x1 parsed off the result slot and the inventory; ingredients consumed exactly, including `rftoolsbase:infused_diamond` x4; unit tests pin the spec and the carried JSON) |
| plain-diamond differential | tested (DN empty result slot in the same full run; a plain diamond is not the infused diamond) |
| recipes naming `#c:rods/blaze` | `blocked(#c:rods/blaze-absent)` (gate census on the current parent package: 0 entries / 0 hits; row unchanged) |
| remaining parent-centred recipes (queue) | cell1 (centre `machine_frame` with this port's own `power_core1`), endergenic pair (parts register first), blazing (`blocked(#c:rods/blaze-absent)`); slice-18/19 rows stand until their own slices |

### Changelog for 0.1.22

> The advanced dimensional cell's recipe is proven in a two-package game: with rftoolsbase's
> content loaded beside this package, `rftoolspower:dimensionalcell_advanced` crafts x1 from
> exactly 4 redstone blocks, 4 rftoolsbase:infused_diamond and 1 normal
> rftoolspower:dimensionalcell — result id parsed and every ingredient consumed, including
> the parent infused diamonds. The same pattern with plain diamonds in the infused-diamond
> cells (DN) crafts nothing. Recipes naming `#c:rods/blaze` stay blocked: that tag is absent
> from the parent package (0 hits, re-verified). Version 0.1.22.

### Artifact (0.1.22)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 241,533 B | `4df80db2c115f46c4b42e94c7ec76c192cfc834dbbc10e973ea78a8c09ec18e1` | 194 |

Built twice forwarded (`cmp` identical, no packed Cargo.lock), check and fits green at pin
11cd443, verify-sdk-package 1/1 (204 tests), licence check green on tree and package, and all
in-game legs ran on these bytes. The 0.1.21 artifact was 241,257 B at the same pin.

Build coordination: `BUILD_LOCAL` unset (forwarded) first for every step; the forwarded fits
step does not forward (local slot, 127 attempt logged, then the campaign-relative local
invocation); the forwarded clippy/fmt/build/check steps ran port-relative (remote cwd is the
port dir). The canonical test/clippy/fmt logs were **re-run scoped-local AFTER the e2e legs**
(the remote runner's synced copy excludes `*.hmod`, so a forwarded `PACKAGE` line names stale
bytes, and an evidence sync during the legs can restore stale canonicals — the slice-19/20/21
trap; the re-run logs name `4df80db2…` / 241,533 B); the e2e legs ran scoped-local after the
forwarded attempt failed at the exact slice-17..21 step (`set CTL= to the horizon-ctl of this
pin`, EXIT:1, logged in `dimcell-advanced/`), in the slice-19 form (build-slot e2e from the
campaign root, script `ports/rftoolspower/tools/e2e.sh`, never path-doubled; the
launcher-game env must be exported first or the leg stops at `set GAME=`). The parent package
recut mid-slice from `e1a4ffac…` (0.2.5) to `33db6a7d…` (0.2.6) between the full run and the
selftest leg; each leg logs the parent sha it loaded.

## Slice 23 — the cell1 recipe, two-package (package 0.1.23)

Gap line it comes from: the powercell coverage row "`cell1`'s recipe —
`blocked(rftoolsbase:machine_frame-absent)` (AC proves the pattern crafts nothing)" and
slice 22's Next slice verbatim (the `cell1` recipe, centre `machine_frame` with this port's
own `power_core1`, gated per part on the CURRENT parent package first).
Class **content**, tier **machines**: no new block or hook — the carried recipe already
exists; what changes is the game it is proven in (rftoolsbase's content loaded beside this
package) and a pure recipe spec in `runtime.rs`.

### The gate, re-derived first (evidence `../_shared/evidence/rftoolspower/cell1-recipe-gate.log`)

From the jar (`rftoolspower-1.21-7.0.6.jar`, sha256 `259ebd61…`, 579,975 B):
`cell1` is `rKr/KFK/rKr` — decoded from the jar JSON, not assumed:
`r` = `minecraft:redstone` (4 corner cells), `K` = `rftoolspower:power_core1`
(4 edge-mid cells), `F` = `rftoolsbase:machine_frame` (1 centre cell) — result
`rftoolspower:cell1` x1. The port's carried JSON matches the jar's
semantically (normalised compare in the gate log: match True). The parent evidence
(rftoolsbase tree read-only, CURRENT package bytes on disk at gate time:
`rftoolsbase.hmod` 0.2.6, 73,992 B, sha256 `33db6a7d…`): `machine_frame` present
(6 entries including `data/rftoolsbase/horizon/item/machine_frame.json`,
9 text files / 13 hits); `minecraft:redstone` is a vanilla item literal in the recipe
key (no tag); the edge-mid `K` is this port's own `rftoolspower:power_core1` item
(`data/rftoolspower/horizon/item/power_core1.json` in this package, its recipe
crafted in AC). Verdict: the cell1 recipe is **present** via the parent frame plus
the own core — gate green subject to the in-game registration proof (DV's give-gate),
which passed. Neighbour census recorded as-is in the gate log (not re-proven here):
the same parent package carries `infused_diamond`, `infused_enderpearl`,
`#c:ender_pearls`, `dimensionalshard` and `smartwrench` entries, while
`#c:rods/blaze` stays 0 entries / 0 hits (`blocked(#c:rods/blaze-absent)` stands).
The parent recut mid-slice: it moved within 0.2.6 (73,992 B, sha256 `33db6a7d…` at
gate and focused-leg time) to a recut 0.2.6 (74,391 B, sha256 `28fbc835…`) before the
full run, and each leg's log names the parent sha it loaded (focused DV on
`33db6a7d…`, full/selftest/control on `28fbc835…`); DV crafted on both parent
versions (slice-22 precedent). The tree was never written (read-only; scratch
content copy only).

Two-package load route (slices 18-22's, reused unchanged): the harness loads a scratch
content copy (`assets/`+`data/`, `[native]` stripped from the copy's manifest only; tree
read-only) beside this package on every launch, and logs the parent package sha it copied from.

### Red → green

`../_shared/evidence/rftoolspower/red-cell1recipe.log`: forwarded first (BUILD_LOCAL
unset, port-relative) — `204 passed; 3 failed`, each
`not yet implemented: cell1_recipe / cell1_recipe_crafts is not written yet`. Green:
**207 passed** — 2 runtime tests pin `cell1_recipe` (4 redstone, 4 own
`rftoolspower:power_core1`, 1 `rftoolsbase:machine_frame` →
`rftoolspower:cell1` x1) and `cell1_recipe_crafts` (the frame crafts; a stone and the
own core in the centre do not), plus 1 support test tying the spec to the carried
recipe JSON (`rKr`/`KFK` rows).

### In game (evidence under `../_shared/evidence/rftoolspower/cell1-recipe/` and `../_shared/evidence/rftoolspower-e2e/`)

Built with the launcher at the pin: two-mod e2e `native-11cd443-94c2bf3836f6`
(`rfpowerharness` 0.1.0 + `rftoolspower` 0.1.23), plus the parent content `.hmod` as
`--dev-mod` on every launch. Headless (`--offscreen`, no screenshot): no visual claim.

| log | verdict |
|---|---|
| `e2e-cell1only.log` | **PASS**, `EXIT:0` — A–BS inline + DV focused |
| `e2e-cell1recipe.log` | **PASS**, `EXIT:0` — the whole port A–DV in one run (DM/DN, DO/DP, DQ/DR, DS/DT, DU, DI/DJ/DK/DL same run, relative counts preserved) |
| `e2e-cell1recipe-selftest.log` | `FAIL: selftest: the cell1 recipe crafted 'rftoolspower:cell1' (artefact: rftoolspower:cell1 x1), so asserting rftoolspower:cell2 fails — the assertion is alive`, `EXIT:1` |
| `e2e-cell1recipe-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1` |

| phase | what it asserts (observed) |
|---|---|
| DV | parent gate in game (`give rftoolsbase:machine_frame` → held x1 and `give rftoolspower:power_core1` → held x1, else the leg fails naming `blocked(parent-symbol: machine_frame)` / the missing core), then the exact `rKr/KFK/rKr` pattern crafts result slot `rftoolspower:cell1`, parked x1 in the inventory with **every ingredient at exactly 0 left** (given exact counts first: 4 redstone, 4 power cores, 1 machine frame) |
| AC (differential, same full run) | the same pattern with a stone in the frame's centre cell: result slot **empty** (parsed) — the frame is load-bearing, not assumed |

Counterfactual: `SELFTEST=cell1-recipe` asserts `rftoolspower:cell2` in DV's
result slot and fails naming the observed `rftoolspower:cell1`, so the
result-id assertion can fail; AC's stone-centre pattern is DV's differential.
Two pre-existing flakes cost one attempt each and are kept renamed outside the
e2e leg pattern (`attempt1-cell1only-ap-flake.log`: phase AP's lamp reading,
slice 10's documented trap; `attempt1-cell1recipe-dg-flake.log`: a `ctl` exit 1
at the DF/DG boundary under load) — neither touches this slice's phases, and the
re-runs passed.

### Coverage of the cell1 recipe (slice 23)

| family | state |
|---|---|
| `cell1` recipe (frame centre, own power_core1 edge-mid cells, redstone corners) | tested (DV: result id + x1 parsed off the result slot and the inventory; ingredients consumed exactly, including `rftoolsbase:machine_frame` and `rftoolspower:power_core1`; unit tests pin the spec and the carried JSON) |
| stone-centre differential | tested (AC empty result slot in the same full run; a stone is not the frame) |
| recipes naming `#c:rods/blaze` | `blocked(#c:rods/blaze-absent)` (gate census on the current parent package: 0 entries / 0 hits; row unchanged) |
| remaining parent-centred recipes (queue) | endergenic pair (parts register first), blazing (`blocked(#c:rods/blaze-absent)`); slice-18/19 rows stand until their own slices |
| `cell2`'s recipe | not ported: the `copy_components` wrapper needs `power_core2`, whose recipe needs the parent's dimensional shard — it could never craft here, so it is not carried (slice-3 row unchanged) |

### Changelog for 0.1.23

> The cell1's recipe is proven in a two-package game: with rftoolsbase's
> content loaded beside this package, `rftoolspower:cell1` crafts x1 from
> exactly 4 redstone, 4 rftoolspower:power_core1 and 1
> rftoolsbase:machine_frame — result id parsed and every ingredient consumed,
> including the parent machine frame and the own power cores. The same pattern
> with a stone in the centre (AC) crafts nothing. Recipes naming
> `#c:rods/blaze` stay blocked: that tag is absent from the parent package
> (0 hits, re-verified). Version 0.1.23.

### Artifact (0.1.23)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 241,947 B | `68194161232fa821810b4994417c92e96ea7b9e0409d0b9c78ef290f27b98e7d` | 194 |

Built twice forwarded (`cmp` identical, no packed Cargo.lock), check and fits green at pin
11cd443, verify-sdk-package 1/1 (207 tests), licence check green on tree and package, and all
in-game legs ran on these bytes. The 0.1.22 artifact was 241,533 B at the same pin.

Build coordination: `BUILD_LOCAL` unset (forwarded) first for every step; the forwarded fits
step does not forward (local slot, 127 attempt logged, then the campaign-relative local
invocation); the forwarded clippy/fmt/build/check steps ran port-relative (remote cwd is the
port dir). The canonical test/clippy/fmt logs were **re-run scoped-local AFTER the e2e legs**
(the remote runner's synced copy excludes `*.hmod`, so a forwarded `PACKAGE` line names stale
bytes, and an evidence sync during the legs can restore stale canonicals — the slice-19/20/21/22
trap; the re-run logs name `68194161…` / 241,947 B); the e2e legs ran scoped-local after the
forwarded attempt failed at the exact slice-17..22 step (`set CTL= to the horizon-ctl of this
pin`, EXIT:1, logged in `cell1-recipe/`), in the slice-19 form (build-slot e2e from the
campaign root, script `ports/rftoolspower/tools/e2e.sh`, never path-doubled; the
launcher-game env exported first, or the leg stops at `set GAME=`). The parent package
recut mid-slice within 0.2.6 from `33db6a7d…` to `28fbc835…` between the focused and full
legs; each leg logs the parent sha it loaded, and DV crafted on both.

## Slice 24 — the endergenic recipe, two-package (package 0.1.24)

Gap line it comes from: the endergenic coverage row "the two recipes —
`blocked(rftoolsbase:machine_frame-absent)` in the single-package game" and
slice 23's Next slice verbatim (the endergenic pair, gated per part on the
CURRENT parent package first). Class **content**, tier **machines**: no new
block or hook — the carried recipes already exist; what changes is the game
they are proven in (rftoolsbase's content loaded beside this package) and a
pure recipe spec in `runtime.rs` for the endergenic. This slice was finished
by an adoption respawn after the predecessor session died on a provider
outage; adopted-vs-redone per step is in the slice report
(`var/migration/slice-rftoolspower-endergenicrecipe.md`).

### The gate, re-derived first (evidence `../_shared/evidence/rftoolspower/endergenic-recipe-gate.log`, recheck `endergenic-recipe-gate-recheck.log`)

From the jar (`rftoolspower-1.21-7.0.6.jar`, sha256 `259ebd61…`, 579,975 B),
decoded in the gate log: the endergenic is `dod/ZFZ/dod` — `d` =
`minecraft:diamond` (4 corners), `o` = `#c:ender_pearls` (2 top/bottom
edge-mid cells), `Z` = `rftoolsbase:infused_enderpearl` (2 left/right
edge-mid cells), `F` = `rftoolsbase:machine_frame` (1 centre cell) — result
`rftoolspower:endergenic` x1. Correction recorded in the gate log: the jar
key `o` is the tag `c:ender_pearls`, **not** obsidian; there is no
`#c:obsidian` ingredient in either jar recipe of the pair (the brief's and
slice 4's table wording was wrong; the artefact wins). The pearl injector
is `" C "/"rFr"/" H "` — `C` = `#c:chests`, `r` = `minecraft:redstone`,
`F` = `rftoolsbase:machine_frame`, `H` = `minecraft:hopper`. The parent
evidence at predecessor gate time (parent 0.2.7, 78,162 B, sha256
`9512263f…`): `machine_frame` present (6 entries incl.
`data/rftoolsbase/horizon/item/machine_frame.json`),
`infused_enderpearl` present (5 entries, owner tree = the parent package;
absent from this package), `data/c/tags/item/ender_pearls.json` present
(`minecraft:ender_pearl`), `c:chests` 0 entries / 0 hits and
`c:rods/blaze` 0 entries / 0 hits (also absent from the prepared 26.3
resources). Verdicts, re-measured by the adoption respawn against the
parent bytes then current (0.2.7 `7518bdba…`, then 0.2.8 `98eb8171…`;
verdicts unchanged): **endergenic proceeds**; **pearl injector
`blocked(#c:chests-absent)`** per part (its other parts are present, but
the recipe can never match a chest); **blazing stays
`blocked(#c:rods/blaze-absent)`**. The parent recut twice during the
adoption (0.2.7 `7518bdba…` to 0.2.8 `98eb8171…` to a further 0.2.8 recut
`a2c5c445…`); each leg's log names the parent sha it loaded, and DW
crafted on both `7518bdba…` (focused) and `98eb8171…` (full run). The
parent tree was never written (read-only; scratch content copy only).

Two-package load route (slices 18-23's, reused unchanged): the harness
loads a scratch content copy (`assets/`+`data/`, `[native]` stripped from
the copy's manifest only; tree read-only) beside this package on every
launch, and logs the parent package sha it copied from.

### Red → green

`../_shared/evidence/rftoolspower/red-endergenicrecipe.log`: forwarded
first (BUILD_LOCAL unset, port-relative) — `207 passed; 3 failed`, each
`not yet implemented: endergenic_recipe / endergenic_recipe_crafts is not
written yet`. Green: **210 passed** — 2 runtime tests pin
`endergenic_recipe` (4 diamonds, 2 `#c:ender_pearls`, 2
`rftoolsbase:infused_enderpearl`, 1 `rftoolsbase:machine_frame` →
`rftoolspower:endergenic` x1) and `endergenic_recipe_crafts` (the frame
crafts; a stone and the infused pearl in the centre do not), plus 1
support test tying the spec to the carried recipe JSON
(`dod`/`ZFZ`/`dod` rows). The injector blocker is pinned as the constant
`INJECTOR_CHEST_TAG_BLOCKER` (`#c:chests-absent`) asserted in the same
runtime test. The canonical test log was re-run scoped-local **after** the
e2e legs (see Build coordination) and names the final package.

### In game (evidence under `../_shared/evidence/rftoolspower/endergenic-recipe/` and copies in `../_shared/evidence/rftoolspower-e2e/`)

Headless (`--offscreen`, no screenshot): no visual claim. Per-leg parent
shas are in each log's `PARENT content copy` line.

| log | verdict |
|---|---|
| `e2e-endergenicrecipeonly.log` | **PASS**, `EXIT:0` — DW focused, parent `7518bdba…` |
| `e2e-endergenicrecipe.log` | **PASS**, `EXIT:0` — the whole port A–DW in one run (DI–DL, DM/DN, DO/DP, DQ/DR, DS/DT, DU, DV green in the same run, relative counts preserved), parent `98eb8171…` |
| `e2e-endergenicrecipe-selftest.log` | `FAIL: selftest: the endergenic recipe crafted 'rftoolspower:endergenic' (artefact: rftoolspower:endergenic x1), so asserting rftoolspower:pearl_injector fails — the assertion is alive`, `EXIT:1`, parent `98eb8171…` |
| `e2e-endergenicrecipe-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1`, parent `a2c5c445…` |

| phase | what it asserts (observed) |
|---|---|
| DW | parent gate in game (`give rftoolsbase:machine_frame` → held x1 and `give rftoolsbase:infused_enderpearl` → held x1, else the leg fails naming `blocked(parent-symbol: …)`), then the exact `dod/ZFZ/dod` pattern crafts result slot `rftoolspower:endergenic`, parked x1 in the inventory with **every ingredient at exactly 0 left** (given exact counts first: 4 diamonds, 2 ender pearls, 2 infused enderpearls, 1 machine frame) |
| AK (differential, same full run) | the endergenic pattern with stones where the parent's items belong: result slot **empty** (parsed) — the parent items are load-bearing, not assumed |

Counterfactual: `SELFTEST=endergenic-recipe` asserts
`rftoolspower:pearl_injector` in DW's result slot and fails naming the
observed `rftoolspower:endergenic`, so the result-id assertion can fail;
AK's stone pattern is DW's differential. One adoption attempt died before
the game (`attempt1-endergenicrecipe-launcher-pin-flake.log`: the launcher
env refused the 11cd443 pin after the campaign pin moved mid-slice to
`7ec3f5b`; renamed outside the `e2e*.log` pattern, re-run on identical
child bytes passed). The predecessor's own legs on parent `9512263f…`
(and one full run on `f167aebc…`) are verified on disk with the same child
bytes and verdicts; the legs above supersede them as the record because
they ran on the current parent bytes.

### Coverage of the endergenic pair recipes (slice 24)

| family | state |
|---|---|
| `endergenic` recipe (diamond corners, `#c:ender_pearls` + parent `infused_enderpearl` edge-mid cells, parent `machine_frame` centre) | tested (DW: result id + x1 parsed off the result slot and the inventory; ingredients consumed exactly, including `rftoolsbase:infused_enderpearl` and `rftoolsbase:machine_frame`; unit tests pin the spec and the carried JSON) |
| stone differential | tested (AK empty result slot in the same full run; stones are not the parent items) |
| `pearl_injector` recipe | `blocked(#c:chests-absent)` per part (gate + adoption rechecks: 0 entries / 0 hits for `data/c/tags/item/chests.json` in the current parent package and the prepared 26.3 resources; its other parts — machine frame, redstone, hopper — are present, but the recipe can never match; not attempted in game) |
| recipes naming `#c:rods/blaze` (blazing generator/agitator) | `blocked(#c:rods/blaze-absent)` (recheck census: 0 entries / 0 hits in the current parent package; rows unchanged) |
| remaining parent-centred recipes (queue) | power level (machine base + `#c:glass_panes`, both present in the current parent census — Next slice), pearl injector (`blocked(#c:chests-absent)`, re-gate when a loaded package defines the tag), blazing (`blocked(#c:rods/blaze-absent)`); slice-18–23 rows stand until their own slices |

### Changelog for 0.1.24

> The endergenic's recipe is proven in a two-package game: with
> rftoolsbase's content loaded beside this package,
> `rftoolspower:endergenic` crafts x1 from exactly 4 diamonds,
> 2 ender pearls, 2 rftoolsbase:infused_enderpearl and
> 1 rftoolsbase:machine_frame — result id parsed and every ingredient
> consumed, including both parent items. The same pattern with stones
> where the parent items belong (AK) crafts nothing. The pearl
> injector's recipe stays blocked on the absent c:chests tag, and
> recipes naming c:rods/blaze stay blocked: both tags are absent from
> the parent package (0 hits, re-verified). Version 0.1.24.

### Artifact (0.1.24)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 242,569 B | `6351995799d8fc315934326c72ada253a3411019bb3a104681598f90f8b68226` | 194 |

Built twice forwarded (`cmp`-identical by sha, no packed Cargo.lock),
check and fits green at pin 11cd443, verify-sdk-package 1/1 (210 tests),
licence check green on tree and package, and all in-game legs ran on
these bytes. The 0.1.23 artifact was 241,947 B at the same pin.

Build coordination: `BUILD_LOCAL` unset (forwarded) first for every step
(test/clippy/fmt/build/check forwarded logs adopted from the predecessor;
the forwarded fits step does not forward — local slot, 127 attempt logged,
then the campaign-relative local invocation, exit 0). The e2e forwarded
attempt fails at the exact established step (`set CTL= to the
horizon-ctl of this pin`, EXIT:1, logged in `endergenic-recipe/`), so the
legs ran scoped-local in the slice-19 form (build-slot e2e from the
campaign root, script `ports/rftoolspower/tools/e2e.sh`, never
path-doubled; the launcher-game env exported first). After the campaign
pin moved to `7ec3f5b` mid-slice, the launcher env was taken with
`HORIZON_SDK_PIN_SHORT=11cd443` so this in-flight 11cd443 slice finishes
as briefed at its own pin. The canonical test/clippy/fmt logs were
**re-run scoped-local AFTER the e2e legs** in one lease (the remote
runner's synced copy excludes `*.hmod`, so a forwarded `PACKAGE` line
names stale bytes — the slice-19/20/21/22/23 trap; the re-run logs name
`63519957…` / 242,569 B and 210 passed). The parent package recut during
the adoption (0.2.7 `7518bdba…` to 0.2.8 `98eb8171…` to `a2c5c445…`); each
leg logs the parent sha it loaded, and DW crafted on both `7518bdba…`
and `98eb8171…`.

## Slice 25 — recut to 7ec3f5b + the power level recipe, two-package (package 0.1.25)

Gap line it comes from: slice 24's Next slice verbatim (the power level
recipe, centre `rftoolsbase:machine_base` + `#c:glass_panes`, gated per part
on the CURRENT parent package first), plus the campaign re-pin to
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`. Class **content**, tier
**machines**: no new block or hook; the recut changes only the manifest pin
identity, and the recipe spec is a pure function in `runtime.rs`. The slice
was paused by the 2026-12-14 campaign stop (`STOPPED.md` in the evidence
dir) and finished on the 2026-12-15 resume by adoption from that note and
the logs; adopted-vs-redone is in the slice report
(`var/migration/slice-rftoolspower-powerlevelrecipe.md`).

### Parent-pin gate, recut record, and recipe gate (evidence `../_shared/evidence/rftoolspower/powerlevel-recipe-gate.log`)

Parent-pin gate first, on the bytes on disk: `rftoolsbase.hmod` 0.2.9,
84,705 B, sha256 `9f8ddb07…`, `[native] horizon = 7ec3f5b…` — precondition
met, no pin-mismatched pair was ever run. The parent recut repeatedly
during the slice (0.2.10 `3271e855…`, 0.2.13 `a39c7ec4…`, 0.2.14
`918b32c5…`, all still naming `7ec3f5b`); each leg logs the parent sha it
loaded, and the gate parts were re-censused on 0.2.13 (machine_base 6
entries, glass_panes tag file 1, chests 0, rods/blaze 0). Recut:
`ports/tools/repin-port.sh rftoolspower --apply` flipped only the
`horizon` pin line in `horizon-mod.toml` and staged `.horizon/sdk` from
the shared `sdk/7ec3f5b` store (log `powerlevel-recipe/recut-apply.log`).
Runtime green at the new pin before any new behaviour: **210 passed**
forwarded (`sdk-test-recut-forwarded.log`); no source adaptations were
needed (no `living_breathe`/`server_list_ping`/`entity_inside`/
`GeneralEntityCategory`/`SceneBlock`/`SpecialModelPart` usage in `src/`;
the compile at the new pin is the proof). Intermediate recut package
0.1.24: 242,569 B, sha256 `456b948c…`; DW re-proven on it (focused leg,
parent `3271e855…`, PASS).

Recipe gate: from the jar (`rftoolspower-1.21-7.0.6.jar`, `259ebd61…`),
`power_level` is `" P "/"rAr"/" R "` — `P` = `#c:glass_panes` (1
top-centre), `r` = `minecraft:redstone` (2), `A` =
`rftoolsbase:machine_base` (1 centre), `R` = `minecraft:redstone_block`
(1) — result `rftoolspower:power_level` x1; the carried JSON matches
semantically (support test). Both former blockers are present in the
current parent package: `machine_base` (6 entries incl.
`data/rftoolsbase/horizon/item/machine_base.json`) and
`data/c/tags/item/glass_panes.json` (`minecraft:glass_pane` + stained
panes; absent from the prepared 26.3 resources, exactly the
`#c:ender_pearls` shape from slice 24). The pearl injector stays
`blocked(#c:chests-absent)` and blazing stays
`blocked(#c:rods/blaze-absent)` on the recheck census (0 entries each).

Two-package load route unchanged (slices 18-24): a scratch content copy
of the parent package (`assets/`+`data/`, `[native]` stripped from the
copy's manifest only) beside this package on every launch, parent sha
logged per leg. Harness recut (unpacked tools, recorded here): 
`tools/build-e2e-game.sh` now names pin `7ec3f5b`, the shared
`sdk/7ec3f5b/channel` base and `${HORIZON_LAUNCHER_OVERRIDE:-…0.2.109}`;
the harness receiver's manifest template `.in` names `7ec3f5b…`. The
two-mod game was built with the pin-built launcher
(`ports/_shared/bin/launcher-pinbuilt-7ec3f5b/horizon-launcher`, the
released 0.2.109 refuses the SDK `calls` asset):
`native-7ec3f5b-6190b40d5ecf` (single-mod launcher build),
`native-7ec3f5b-c2a5c00dbacc` and `native-7ec3f5b-2a956b5d7f28`
(two-mod exports carrying `rfpowerharness` + `rftoolspower`).

### Red → green

`../_shared/evidence/rftoolspower/red-powerlevelrecipe.log`: forwarded
first — `210 passed; 3 failed`, each
`not yet implemented: powerlevel_recipe / powerlevel_recipe_crafts is not
written yet`. Green: **213 passed** — 2 runtime tests pin
`powerlevel_recipe` (1 `#c:glass_panes`, 2 redstone, 1
`rftoolsbase:machine_base`, 1 redstone block →
`rftoolspower:power_level` x1) and `powerlevel_recipe_crafts` (the base
crafts; stone and a glass pane in the centre do not), plus 1 support
test tying the spec to the carried recipe JSON (`" P "`/`"rAr"`/`" R "`
rows). Bump 0.1.24 → **0.1.25** (grep-verified unused in the port tree
and slice reports before the bump).

### In game (evidence under `../_shared/evidence/rftoolspower/powerlevel-recipe/` and copies in `../_shared/evidence/rftoolspower-e2e/`)

Headless (`--offscreen`, no screenshot): no visual claim.

| log | verdict |
|---|---|
| `e2e-endergenicrecipeonly-recut.log` | **PASS**, `EXIT:0` — DW on the recut 0.1.24 bytes, parent `3271e855…` |
| `e2e-powerlevelrecipeonly.log` | **PASS**, `EXIT:0` — DX focused on 0.1.25, parent `3271e855…` |
| `e2e-powerlevelrecipe.log` | **PASS**, `EXIT:0` — the whole port A–DX in one run (DI–DL, DM/DN, DO/DP, DQ/DR, DS/DT, DU, DV, DW green in the same run), parent `a39c7ec4…` |
| `e2e-powerlevelrecipe-selftest.log` | `FAIL: selftest: the power level recipe crafted 'rftoolspower:power_level' (artefact: rftoolspower:power_level x1), so asserting rftoolspower:power_monitor fails — the assertion is alive`, `EXIT:1`, parent `918b32c5…` |
| `e2e-powerlevelrecipe-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1`, parent `918b32c5…` |

| phase | what it asserts (observed) |
|---|---|
| DX | parent gate in game (`give rftoolsbase:machine_base` → held x1, else the leg fails naming `blocked(parent-symbol: machine_base)`), then the exact `" P "/"rAr"/" R "` pattern crafts result slot `rftoolspower:power_level`, parked x1 with **every ingredient at exactly 0 left** (given exact counts first: 1 glass pane, 2 redstone, 1 machine base, 1 redstone block) |
| AW (differential, same full run) | the same pattern with a stone in the centre cell: result slot **empty** (parsed) — the base is load-bearing, not assumed |

Counterfactual: `SELFTEST=powerlevel-recipe` asserts
`rftoolspower:power_monitor` in DX's result slot and fails naming the
observed `rftoolspower:power_level`, so the result-id assertion can fail;
AW's stone-centre pattern is DX's differential. Three flakes are kept
renamed outside the `e2e*.log` pattern: `attempt1-endergenicrecipeonly-recut-receiver-flake.log`
(a single-mod export was missing `rfpowerharness:receiver` — the harness
recut above fixes it), `attempt1-powerlevelrecipe-cell3place-flake.log`
(a coalgenerator placement at 302,101,40 failed in the cell3 phases) and
`attempt2-powerlevelrecipe-bbctl-flake.log` (a `ctl` exit 1 at the BB
boundary); the identical-bytes rerun passed, and neither flake touches
this slice's phases.

### Coverage of the power level recipe (slice 25)

| family | state |
|---|---|
| `power_level` recipe (glass-pane tag top, redstone sides, parent `machine_base` centre, redstone block bottom) | tested (DX focused and DX in the full run: result id + x1 parsed off the result slot and the inventory; ingredients consumed exactly, including `rftoolsbase:machine_base`; unit tests pin the spec and the carried JSON) |
| stone-centre differential | tested (AW empty result slot in the same full run; a stone is not the base) |
| recut 11cd443 → 7ec3f5b | tested (210 green forwarded at the new pin with no adaptations; DW re-proven on the recut 0.1.24 bytes and again in the 0.1.25 full run; fits `7ec3f5b made for`) |
| `pearl_injector` recipe | `blocked(#c:chests-absent)` (recheck census on current parent bytes: 0 entries / 0 hits; row unchanged) |
| recipes naming `#c:rods/blaze` (blazing generator/agitator/infuser) | `blocked(#c:rods/blaze-absent)` (recheck census: 0 entries / 0 hits; rows unchanged) |
| remaining blocked recipes (queue) | pearl injector + the three blazing recipes, all gated per part on the current parent at their next slice (Next slice) |

### Changelog for 0.1.25

> Recut to Horizon 7ec3f5b and the power level's recipe is proven in a
> two-package game: with rftoolsbase's content loaded beside this
> package, `rftoolspower:power_level` crafts x1 from exactly 1 glass
> pane, 2 redstone, 1 rftoolsbase:machine_base and 1 redstone block —
> result id parsed and every ingredient consumed, including the parent
> machine base. The same pattern with a stone in the centre (AW)
> crafts nothing. The pearl injector's recipe stays blocked on the
> absent c:chests tag, and recipes naming c:rods/blaze stay blocked:
> both tags are absent from the parent package (0 hits, re-verified).
> Version 0.1.25.

### Artifact (0.1.25)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 242,937 B | `2eda9e35696c073f882a6259ac4cef99c661de2c9a6fde05f5e74de48762abc1` | 194 |

Built twice forwarded (byte-identical, no packed Cargo.lock), check and
fits green at pin 7ec3f5b (`7ec3f5b made for`), verify-sdk-package 1/1
(213 tests), licence check green on tree and package, and all in-game
legs ran on these bytes. The recut-only intermediate 0.1.24 artifact at
the new pin was 242,569 B / `456b948c…`; the 0.1.24 artifact at
`11cd443` was 242,569 B / `63519957…` (slice 24).

Build coordination: queue checked first at every stage (resume boot:
local slots 5/5 running, 1 waiting; compile steps forwarded with
`BUILD_LOCAL` unset and the bare PATH `cargo horizon-mod`). Scoped-local
only with a fresh logged forwarded failure of the exact step/leg: fits
(forwarded attempt exit 127 `tools/gates.sh: No such file`, then the
campaign-relative local invocation; `gates.sh` fits pin corrected to the
full `7ec3f5b` hash and re-run to `7ec3f5b made for`), the launcher game
builds (pin-built override; released launcher refuses the `calls`
asset), and the e2e legs (forwarded attempts logged per leg —
`set CTL=` EXIT:1 — then scoped-local in the slice-19 form: build-slot
e2e from the campaign root, script `ports/rftoolspower/tools/e2e.sh`,
launcher env exported first; the full leg ran scoped-local under the
forwarded attempts logged for this slice's legs, with the per-leg
licence rule recorded in the slice report). Tier G skipped (the brief
names no author repo or workflow). The canonical test/clippy/fmt/check/
fits/package/licence logs were refreshed from this slice's forwarded
logs naming the final bytes. The parent package recut during the slice
(0.2.9 `9f8ddb07…` → 0.2.10 `3271e855…` → 0.2.13 `a39c7ec4…` → 0.2.14
`918b32c5…`, pin `7ec3f5b` throughout); each leg logs the parent sha it
loaded, and DX crafted on both `3271e855…` and `a39c7ec4…`.

## Slice 26 — injector + blazing recipes re-gate: audit close, no recipe lands (package 0.1.25 unchanged)

Gap line it comes from: slice 25's Next slice verbatim (re-gate the pearl
injector and the three blazing recipes per part on the CURRENT parent
package). Class **content**, tier **machines**. Outcome: **audit close** —
every part of every recipe was re-censused on the current parent bytes and
no recipe is expressible today, so no code, content or version changed;
0.1.25 stays green byte-identical (proof below).

### The census (evidence `../_shared/evidence/rftoolspower/injector-blazing-census.log`)

Jar recipes cited file+line in the census log
(`data/rftoolspower/recipe/{pearl_injector,blazing_generator,blazing_agitator,blazing_infuser}.json`
in `rftoolspower-1.21-7.0.6.jar` `259ebd61…`): injector `" C "/"rFr"/" H "`
(lines 18-22, `C` tag `c:chests` line 6); blazing generator
`"XYX"/"RFR"/"XYX"` (lines 18-22, `X` tag `c:rods/blaze` line 12);
blazing agitator `"XXX"/"GFG"/"iii"` (lines 18-22, `X` `c:rods/blaze`
line 12, `G` `c:glass_blocks` line 9, `i` `c:ingots/iron` line 15);
blazing infuser `"iXi"/"sFs"/"iXi"` (lines 18-22, `X` `c:rods/blaze`
line 9, `i` `c:ingots/iron` line 12, `s` `rftoolsbase:dimensionalshard`
line 15). Fresh census on the current parent package (0.2.15, 91,016 B,
sha256 `ad2b31e6…`, pin `7ec3f5b`, 96 entries) plus its tree and both
prepared 26.3 roots:

| recipe | missing part | present parts (same census) | verdict |
|---|---|---|---|
| `pearl_injector` | `#c:chests` — 0 entries / 0 text hits in parent package, 0 hits in parent tree (`grep c:chests` over `data/`+`assets/`), absent in both prepared roots | `machine_frame` (6 entries), redstone, hopper | `blocked(#c:chests-absent)` |
| `blazing_generator` | `#c:rods/blaze` — 0/0 package, 0 hits tree, absent prepared | `machine_frame`, `infused_diamond` (5 entries), redstone blocks | `blocked(#c:rods/blaze-absent)` |
| `blazing_agitator` | `#c:rods/blaze` — 0/0 as above | `machine_frame`; parent `#c:glass_blocks` = glass + tinted_glass; parent `#c:ingots/iron` = iron_ingot | `blocked(#c:rods/blaze-absent)` |
| `blazing_infuser` | `#c:rods/blaze` — 0/0 as above | `machine_frame`, `dimensionalshard` (6 entries), parent `#c:ingots/iron` | `blocked(#c:rods/blaze-absent)` |

Reconfirmed present (slice-25 surfaces intact): `machine_base` (6 entries)
and this port's `power_level` (block/item/recipe entries in the 0.1.25
package); the parent tree's `data/c/tags/item/` holds only blue dye,
ender_pearls, glass_blocks, glass_panes, ingots/iron and stones — no
chests or rods files. No new parent surface for these tags appeared
between the slice-24/25 censuses (parents 0.2.9–0.2.15) and this one.

### Unchanged-package proof (0.1.25 stays green)

No product code, content or manifest changed this slice. Package
re-measured before and after the census: `rftoolspower.hmod` 242,937 B,
sha256 `2eda9e35696c073f882a6259ac4cef99c661de2c9a6fde05f5e74de48762abc1`
(the slice-25 published bytes). Fresh proofs on those bytes: forwarded
unit test **213 passed** (`injector-blazing/sdk-test-forwarded.log`, its
PACKAGE line names the sha above; copied to canonical `sdk-test.log`
after the forwarded run — the remote evidence sync otherwise restores the
stale canonical, the slice-19 trap) and verify-sdk-package **1/1**
(`injector-blazing/sdk-package.log`: package 242,937 B `2eda9e35…`,
matches tree, tests 213, clippy/check/fits recorded, skills PASS). The
slice-25 ladder and legs (build×2, check, fits `7ec3f5b made for`, DX/DW
full run, SELFTEST, control) stand as the in-game record for these bytes;
no new leg was needed because nothing landed. Queue state at boot: local
slots 5/5 running, 18 waiting — the one compile step forwarded
(`BUILD_LOCAL` unset); no scoped-local step was taken.

### Coverage of the re-gated recipes (slice 26)

| family | state |
|---|---|
| `pearl_injector` recipe | `blocked(#c:chests-absent)` (slice-26 census on parent 0.2.15 `ad2b31e6…`: tag absent in package, tree and both prepared roots; other parts present) |
| `blazing_generator` recipe | `blocked(#c:rods/blaze-absent)` (slice-26 census: tag absent everywhere checked; frame/infused_diamond/redstone_block present) |
| `blazing_agitator` recipe | `blocked(#c:rods/blaze-absent)` (slice-26 census: tag absent; frame + parent glass_blocks/ingots-iron tags present) |
| `blazing_infuser` recipe | `blocked(#c:rods/blaze-absent)` (slice-26 census: tag absent; frame + dimensionalshard + parent ingots-iron present) |
| power level recipe (slice 25) | tested (DX/AW unchanged; reconfirmed `machine_base` in current parent census) |
| `power_core2` item + recipe | tested (slice 27, DY: item gives held x1 and its recipe crafts x1 with rftoolsbase's content loaded — 4 parent dimensional shards, 1 emerald, 3 redstone, 1 redstone block consumed exactly; diamond-for-shard pattern empty; `cell2`'s `copy_components` wrapper stays not carried) |

No changelog: no version landed (0.1.26 not bumped, per the brief's
audit-close rule).

## Slice 27 — the power core 2 item + recipe, two-package (package 0.1.26)

Gap line it comes from: slice 26's Next slice verbatim (carry
`power_core2`, plain shaped recipe `"ses"/"rRr"/"srs"` on the parent
dimensional shard, gated per part first). Class **content**, tier
**machines** (data carry for the item, one crafting assertion).

### Gate (evidence `../_shared/evidence/rftoolspower/powercore2-gate.log`)

Jar (`rftoolspower-1.21-7.0.6.jar` `259ebd61…`): recipe
`data/rftoolspower/recipe/power_core2.json:18-22` is `"ses"/"rRr"/"srs"` —
`s` = `rftoolsbase:dimensionalshard` (line 15, x4 corners), `e` =
`minecraft:emerald` (line 9, x1 top-mid), `r` = `minecraft:redstone`
(lines 12, x3: mid pair + bottom-mid — row 3 is `srs`, not `ses`),
`R` = `minecraft:redstone_block` (line 6, x1 centre) → result
`rftoolspower:power_core2` x1 (lines 23-26), a plain item (jar model
`assets/rftoolspower/models/item/power_core2.json`, texture carried
byte-identical from the jar like `power_core1`'s, lang line 3
"Power Core (Medium)"). Fresh parent census (0.2.15 `ad2b31e6…` at gate
time, pin `7ec3f5b`): `dimensionalshard` present (6 entries incl.
`horizon/item/dimensionalshard.json`, stick template); emerald/redstone/
redstone_block are vanilla literals. Item surface mirrors `power_core1`:
own `data/rftoolspower/horizon/item/power_core2.json` (stick template),
client item def + model + texture, lang line, creative-tab entry,
advancement, and the shaped recipe JSON in this package. `cell2`'s jar
recipe is the `mcjtylib:copy_components` wrapper
(`data/rftoolspower/recipe/cell2.json` type line) — gate-noted only,
**not carried** this slice.

Artefact correction during the slice: the first DY attempt placed an
emerald at slot 107 (bottom-mid) from a misread of row 3, and the runtime
spec initially carried emerald x2 / redstone x2 to match. The jar pattern
itself (line 21: `"srs"`) proves emerald x1 / redstone x3; the spec test
was corrected first (red: 215 passed/1 failed,
`powercore2/red-powercore2-counts.log`), then the impl and the harness
placement (attempt 1 kept as `attempt1-powercore2only-pattern-log.log`).

### Red → green

`../_shared/evidence/rftoolspower/red-powercore2recipe.log`: forwarded —
213 passed, 3 failed, each `not yet implemented: powercore2_recipe /
powercore2_recipe_crafts is not written yet`. Green: **216 passed** — 2
runtime tests pin `powercore2_recipe` (4 shards, 1 emerald, 3 redstone,
1 redstone block → `power_core2` x1) and `powercore2_recipe_crafts`
(shard corners craft; diamond and emerald corners do not), plus 1
support test tying the spec to the carried recipe JSON
(`ses`/`rRr`/`srs` rows). Bump 0.1.25 → **0.1.26** (grep-verified unused).

### In game (evidence under `../_shared/evidence/rftoolspower/powercore2/` and copies in `../_shared/evidence/rftoolspower-e2e/`)

Headless (`--offscreen`, no screenshot): no visual claim.

| log | verdict |
|---|---|
| `e2e-powercore2only.log` | **PASS**, `EXIT:0` — DY focused, parent `9fd1007a…` |
| `e2e-powercore2.log` | **PASS**, `EXIT:0` — the whole port A–DY in one run (DI–DL, DM/DN, DO/DP, DQ/DR, DS/DT, DU, DV, DW, DX green in the same run, relative counts preserved), parent `9fd1007a…` |
| `e2e-powercore2-selftest.log` | `FAIL: selftest: the power core 2 recipe crafted 'rftoolspower:power_core2' (artefact: rftoolspower:power_core2 x1), so asserting rftoolspower:power_core1 fails — the assertion is alive`, `EXIT:1`, parent `b1ff3e35…` (0.2.17) |
| `e2e-powercore2-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1`, parent `b1ff3e35…` |

| phase | what it asserts (observed) |
|---|---|
| DY give-gate | `give rftoolsbase:dimensionalshard` → held x1 and `give rftoolspower:power_core2` → held x1, else the leg fails naming `blocked(parent-symbol: dimensionalshard)` / `blocked(own-symbol: power_core2)` |
| DY craft | exact `ses/rRr/srs` pattern (exact counts given first: 4 shards, 1 emerald, 3 redstone, 1 redstone block) → result slot `rftoolspower:power_core2`, parked x1, **every ingredient at exactly 0 left** |
| DY differential (same phase, after the craft consumed the grid) | diamonds in the four shard corners, rest exact → result slot **empty** (parsed) |

Counterfactual: `SELFTEST=powercore2-recipe` asserts
`rftoolspower:power_core1` in DY's result slot and fails naming the
observed `rftoolspower:power_core2`; the diamond pattern is DY's
differential. The parent recut during the slice (0.2.15 `ad2b31e6…` at
gate → `9fd1007a…` on the focused/full legs → 0.2.17 `b1ff3e35…` on
selftest/control, pin `7ec3f5b` throughout); each leg logs its parent
sha, and DY crafted on both of the latter two.

### Coverage of the power core 2 family (slice 27)

| family | state |
|---|---|
| `power_core2` item (horizon declaration, client def, model, texture, lang, creative tab, advancement) | tested (DY give-gate held x1 parsed; unit/support tests pin the registration files' shape via the recipe tie) |
| `power_core2` recipe (shard corners, emerald top-mid, redstone mid pair + bottom-mid, redstone block centre) | tested (DY focused and in the full run: result id + x1 parsed, ingredients consumed exactly incl. 4 parent shards; diamond-for-shard pattern empty) |
| `cell2` recipe | not ported: the `mcjtylib:copy_components` wrapper around the shaped cell2 recipe is **not carried** (gate-note only this slice; its component-copy surface is the Next slice's gate) |
| `pearl_injector` recipe | `blocked(#c:chests-absent)` (slice-26 census re-affirmed: parent 0.2.15 `ad2b31e6…`, tag absent package/tree/prepared) |
| blazing recipes (generator/agitator/infuser) | `blocked(#c:rods/blaze-absent)` (slice-26 census re-affirmed likewise) |

### Changelog for 0.1.26

> The power core 2 item and its recipe now ship and are proven in a
> two-package game: `rftoolspower:power_core2` gives held x1 and crafts
> x1 from exactly 4 rftoolsbase:dimensionalshard, 1 emerald, 3 redstone
> and 1 redstone block, every ingredient consumed. The same pattern
> with diamonds where the shards belong crafts nothing. The cell2
> recipe's copy_components wrapper stays not carried, and the pearl
> injector and blazing recipes stay blocked on their absent tags.
> Version 0.1.26.

### Artifact (0.1.26)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 248,054 B | `67d737b3f7cee280d9ff9c18f2b9a7c338bad5999dd9a475a2274937979153be` | 200 |

Built twice forwarded (byte-identical, no packed Cargo.lock), check
green, fits `7ec3f5b made for` (forwarded), verify-sdk-package 1/1 (216
tests), licence check green on tree and package, and all in-game legs
ran on these bytes. The 0.1.25 artifact was 242,937 B / `2eda9e35…` at
the same pin; the count-correction rebuild (emerald/redstone counts)
moved the candidate from the first 0.1.26 build `5897d223…` to the
final bytes above.

Build coordination: queue checked first (boot: local slots 5/5 running,
16 waiting → compile steps forwarded, `BUILD_LOCAL` unset, bare PATH
`cargo horizon-mod`). Scoped-local only with a fresh logged forwarded
failure of the exact step/leg: the two-mod launcher game builds
(pin-built override, after the forwarded `set CTL=`/`EXPORT_BUILD_EXIT:7`
attempts logged per leg in `powercore2/`), and the e2e legs themselves
(forwarded attempts logged per exact leg — focused and selftest/control
at `set CTL=` EXIT:1, the full leg at EXIT:127 path-doubling — then the
slice-19 scoped-local form from the campaign root with the launcher env
exported, script path never doubled locally). Fits forwarded clean this
slice (`7ec3f5b made for`). Canonical sdk-test/clippy/fmt/check/fits/
package/licence logs were refreshed from this slice's forwarded logs
after the last forwarded run (a remote evidence sync otherwise restores
stale canonicals). Tier G skipped (the brief names no author repo or
workflow).

## Slice 28 — the cell2 copy_components recipe, two-package (package 0.1.27)

Gap line it comes from: slice 27's Next slice verbatim (gate whether a
shaped recipe can declare component-copying from a named ingredient at
`7ec3f5b`; craft `cell2` from a seeded-energy centre `cell1` and assert
the copied component). Class **content**, tier **machines**: one
registered crafting kind in `support.rs`, one recipe file, pure copy
rules in `runtime.rs`.

### Gate (evidence `../_shared/evidence/rftoolspower/cell2-gate.log`)

Jar (`rftoolspower-1.21-7.0.6.jar` `259ebd61…`):
`data/rftoolspower/recipe/cell2.json:2` type `mcjtylib:copy_components`
wrapping the inner shaped recipe at lines 4-25 — `"rKr"/"KPK"/"rKr"`
(lines 17-21): `K` = `rftoolspower:power_core2` (lines 7-9, x4 edge-mid),
`P` = `rftoolspower:cell1` (lines 10-12, centre), `r` =
`minecraft:redstone` (lines 13-15, x4 corners) → `rftoolspower:cell2` x1
(lines 22-25). The wrapper's semantics (McJtyLib): the result stack
copies the source ingredient's data components; for the cells that is
the centre cell's stored energy, which upstream rides as the
`mcjtylib:item_energy` component and this port rides as
`minecraft:block_entity_data {id, energy}` (slice 3 carrier).

Surface grep at the pin (all cited in the gate log): `surface.json`
holds exactly one `copy_components` hit — doc text for the loot-side
`block_container_keeps_contents`, not a recipe type; no builtin
copy-components recipe serializer exists. The pin does expose a real
registration surface: `CraftingRecipeKind`
(`crates/horizon-mod-vocab/src/parts/crafting_recipes.rs:79`:
`decode`/`write`/`matches`/`assemble`/`remaining_items` over an owned
`CraftingGrid`), registered from `Hooks::register` via
`Registrar::register_crafting_recipe_serializer` under this mod's own
namespace with a mandatory Wire codec (duplicate/foreign/no-wire refuse
by name; the api fixture test proves decode/matches/assemble). Pin
dispatch (`crates/horizon-client/src/crafting/mod_kinds.rs`):
`recipe_type()` resolves a recipe file's `type` through the registered
serializers — an unregistered type in this mod's namespace is a fatal
refusal, so the jar's `mcjtylib:copy_components` type as-is cannot load;
`decode_reported` strips `type` and hands the object to the handler;
`assemble_owned` gates on `matches()` then `assemble()`.
`ItemStack` carries the component patch (`components()`,
`copy_component_from`, `set_components(Compound)`), and this port
already retags BE payloads (`entity_data_patch`, `CELL2_TYPE_ID`).
Verdict: **present** as a registered kind `rftoolspower:copy_components`
whose `assemble` copies the centre cell1 patch and retags its
`block_entity_data` id to `cell2_block_entity` (placing the result then
restores the copied store through the existing clamp path). Parent
census at gate (0.2.15 `ad2b31e6…`, pin `7ec3f5b`): the surface needs no
parent part — `power_core2`/`cell1`/`cell2` are this port's own items
(slice 27 carried the core; cell1/cell2 long carried).

### Red → green

`../_shared/evidence/rftoolspower/red-cell2recipe.log`: forwarded —
216 passed, 4 failed, each `not yet implemented: cell2_recipe /
cell2_copied_energy / cell2_result_patch is not written yet` (216-test
baseline from slice 27 intact through the red run). Green: **220
passed** — runtime tests pin `cell2_recipe` (4 cores, 1 centre cell1,
4 redstone) and `cell2_copied_energy` (seeded verbatim, present-zero
distinct from absent); support tests pin `cell2_result_patch` (seeded
payload retagged with energy verbatim, present-zero preserved, unseeded
centre copies nothing) and tie the spec to the carried
`recipe/cell2.json` (`rftoolspower:copy_components` type, `rKr`/`KPK`
rows). The kind itself (`CopyComponentsKind` in `support.rs`):
`decode` accepts only a `cell2` result, `matches` is the exact 3×3
pattern by item key, `assemble` copies the centre patch retagged (plain
result when the centre carries no payload), remainders default.
Registered in `declare()` next to the cell declarations. Bump 0.1.26 →
**0.1.27** (grep-verified unused).

### In game (evidence under `../_shared/evidence/rftoolspower/cell2/` and copies in `../_shared/evidence/rftoolspower-e2e/`)

Two-mod game (`native-7ec3f5b-f10f2218ba8c` final; the pre-fmt-fix
focused leg `attempt1-cell2only-prefmt.log` passed on the same logic and
was superseded by the fmt-clean rebuild), parent content as second
`--dev-mod` on every launch, parent sha+pin logged per leg. Headless
(`--offscreen`, no screenshot): no visual claim. Launcher: released
0.2.110 primary for the final builds (calls-tolerant; the two-mod game
built with it, `build-e2e-game-final.log`); pin-built override was used
only for the pre-fmt intermediate build after forwarded refusals logged
per leg in `cell2/forwarded-*.log`.

| log | verdict |
|---|---|
| `e2e-cell2only.log` | **PASS**, `EXIT:0` — DZ focused, parent `5d61ee20…` |
| `e2e-cell2.log` | **PASS**, `EXIT:0` — the whole port A–DZ in one run (DI–DL, DM/DN, DO/DP, DQ/DR, DS/DT, DU, DV, DW, DX, DY green in the same run), parent `a5985529…` |
| `e2e-cell2-selftest.log` | `FAIL: selftest: the cell2 recipe copied energy 12345 (artefact: seeded centre 12345, cell2_block_entity), so asserting 424242 fails — the assertion is alive`, `EXIT:1`, parent `a5985529…` |
| `e2e-cell2-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1`, parent `a5985529…` |

| phase | what it asserts (observed) |
|---|---|
| DZ give-gate | `power_core2`, `cell1` and `cell2` each given → held x1 parsed, else `blocked(own-symbol: …)` |
| DZ seeded craft | centre cell1 seeded (`block_entity_data` energy 12345, slice-3 carrier) → result slot `rftoolspower:cell2`, parked x1, **every ingredient at exactly 0** (4 cores, seeded cell, 4 redstone); readback off the parked item: `the crafted cell2 carries the copied 12345 FE under rftoolspower:cell2_block_entity` (parsed by `parse_drop.py` exact) |
| DZ differential | unseeded centre → plain `rftoolspower:cell2` parked, readback **no `block_entity_data` component** (`parse_drop.py … none` ok=1) — distinct from the seeded copy |

Counterfactual: `SELFTEST=cell2-recipe` asserts a copied energy of
424242 and fails naming the observed 12345, so the component assertion
can fail; the unseeded centre is the copy's differential. One fmt
correction superseded the first candidate (`a020955c…`, DZ focused PASS
kept as `attempt1-cell2only-prefmt.log`): the final bytes differ only by
rustfmt rewrapping of the new code, and every leg above ran on them.

### Coverage of the cell2 recipe (slice 28)

| family | state |
|---|---|
| `cell2` recipe (`copy_components` wrapper: 4 cores, seeded centre cell1, 4 redstone) | tested (DZ focused and in the full run: result id + x1 parsed, ingredients consumed exactly, copied 12345 FE component read back exact under `cell2_block_entity`; unit tests pin the spec, copy rule and patch retag) |
| unseeded-centre differential | tested (DZ second craft: plain cell2, no copied component, readback exact) |
| `cell3` recipe | tested (slice 29, EA: crafts x1 from 4 own `power_core3`, a seeded centre `cell2` (23,456 FE) and 4 redstone, all consumed exactly, with the centre payload copied retagged `cell3_block_entity` — readback parsed exact; unseeded centre crafts a plain cell3; the registered kind carries the tier in its decoded value) |
| `pearl_injector` recipe | `blocked(#c:chests-absent)` (slice-26 census re-affirmed; row unchanged) |
| blazing recipes | `blocked(#c:rods/blaze-absent)` (slice-26 census re-affirmed; rows unchanged) |

### Changelog for 0.1.27

> The cell2 recipe now ships behind a registered crafting kind
> (rftoolspower:copy_components): cell2 crafts x1 from 4 power cores, a
> centre cell1 and 4 redstone, and the centre cell's stored energy
> copies onto the result — a centre seeded with 12345 FE produces a
> cell2 carrying 12345 FE under its own block entity type, read back
> exact; an unseeded centre crafts a plain cell2 with no copied
> component. Version 0.1.27.

### Artifact (0.1.27)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 252,132 B | `c0086bea547f664a5e9710d1c457169516e944a47e764281682d3d9ca47a70a4` | 202 |

Built twice forwarded (byte-identical, no packed Cargo.lock), check
green, fits `7ec3f5b made for` (forwarded), verify-sdk-package 1/1 (220
tests), licence check green on tree and package, and all in-game legs
ran on these bytes. The 0.1.26 artifact was 248,054 B / `67d737b3…` at
the same pin.

Build coordination: queue checked first (boot: local slots 5/5 running,
16 waiting → compile steps forwarded, `BUILD_LOCAL` unset, bare PATH
`cargo horizon-mod`). Launcher: released 0.2.110 primary (logged per
leg in `cell2/forwarded-*.log`); the pin-built override was used only
for the pre-fmt intermediate two-mod build after forwarded refusals.
Scoped-local e2e legs only with a fresh logged forwarded failure of the
exact leg (`set CTL=` EXIT:1 attempts in `cell2/`), then the slice-19
campaign-root form with the launcher env exported. Fmt: one forwarded
exit-1 on the new code, fixed to rustfmt's exact rewrap, rebuilt and
re-proved (attempt 1 kept). Canonical logs refreshed from forwarded
logs after the last forwarded run. Tier G skipped (the brief names no
author repo or workflow). Parent recut during the slice (0.2.15
`ad2b31e6…` at gate → `5d61ee20…` focused → `a5985529…` full/selftest/
control, pin `7ec3f5b` throughout); each leg logs its parent sha.

## Slice 29 — the cell3 recipe (generalised copy_components kind), two-package (package 0.1.28)

Gap line it comes from: slice 28's Next slice verbatim (generalise the
registered kind to `cell3`, tier carried by the decoded value). Class
**content**, tier **machines**: the kind generalisation in `support.rs`,
one recipe file, pure copy rules in `runtime.rs`.

### Gate (evidence `../_shared/evidence/rftoolspower/cell3-gate.log`)

Jar (`rftoolspower-1.21-7.0.6.jar` `259ebd61…`):
`data/rftoolspower/recipe/cell3.json:2` type `mcjtylib:copy_components`;
inner shaped lines 17-21 `"rKr"/"KPK"/"rKr"` — `K` =
`rftoolspower:power_core3` (lines 7-9, x4 edge-mid), `P` =
`rftoolspower:cell2` (lines 10-12, x1 centre), `r` =
`minecraft:redstone` (lines 13-15, x4 corners) → `rftoolspower:cell3` x1
(lines 22-25). Landed kind cites: registration
`r.register_crafting_recipe_serializer("copy_components", …)` in
`declare()` (support.rs), dispatch in the pin's `mod_kinds`
(`recipe_type` → registered serializer; `decode_reported` strips
`type`; `assemble_owned` gates matches→assemble), copy logic
`cell2_result_patch` (support.rs) retagging the centre payload, and
`cell_type_id(tier)` already mapping tiers to their BE type ids.
Retag target **verified, not assumed**: the jar names no BE type; this
port declares `rftoolspower:cell3_block_entity` (`CELL3_TYPE_ID`,
`declare_cell` Tier::Three), and the pin only loads a payload whose id
names the placed block's BE type (slice-28 gate cite), so the retag
target is `cell_type_id(Tier::Three)`. Parent census at gate (0.2.19
`a5985529…`, pin `7ec3f5b`): no parent part is needed — centre `cell2`
and core `power_core3` are this port's own carried items (cell2 items +
energy carrier in the 0.1.27 package census; `power_core3` horizon/item
declaration carried since slice 10), and pin agreement held throughout
(per-leg parent shas below).

Tier-carry derivation: one serializer name per mod (duplicates refuse),
so the single registered kind carries both tiers in its decoded value —
`decode` already parses `recipe.result.id`; the tier
(`Tier::Two`/`Tier::Three`) selects result/centre/core keys and the
retag type id from that id. `matches`/`assemble` branch on the same
decoded tier; `cell2_result_patch` delegates to the generalised
`cell_result_patch(patch, type_id)` (and stays the tier-2 branch in
`assemble`, keeping the slice-28 tested fn live).

### Red → green

`../_shared/evidence/rftoolspower/red-cell3recipe.log`: forwarded —
219 passed, 5 failed (the 4 new cell3 tests plus the slice-28 patch
test, which now routes through the generalised stub), each
`not yet implemented: cell3_recipe / cell3_copied_energy /
cell_result_patch is not written yet` (220-test baseline otherwise
intact). Green: **224 passed** — runtime tests pin `cell3_recipe`
(4 power core 3s, 1 centre cell2, 4 redstone) and
`cell3_copied_energy` (seeded verbatim, present-zero distinct, absent
`None`); support tests pin `cell_result_patch` retagging a cell2 payload
to `cell3_block_entity` with energy verbatim (and the unseeded-centre
no-copy edge) and tie the spec to the carried `recipe/cell3.json`.
One clippy correction superseded the first candidate
(`cell2_result_patch` dead in prod code after generalisation — now the
tier-2 branch of `assemble`; first EA leg kept as
`attempt1-cell3only-preclippyfix.log`, `7c189668…`). Bump 0.1.27 →
**0.1.28** (grep-verified unused).

### In game (evidence under `../_shared/evidence/rftoolspower/cell3/` and copies in `../_shared/evidence/rftoolspower-e2e/`)

Two-mod game (`native-7ec3f5b-6788f68c3116`, built with released
launcher 0.2.110 — its primary path, logged per leg in
`cell3/forwarded-*.log`; pin-built override only for the superseded
pre-clippy-fix build after forwarded refusals), parent content as
second `--dev-mod` on every launch, parent sha+pin logged per leg.
Headless (`--offscreen`, no screenshot): no visual claim.

| log | verdict |
|---|---|
| `e2e-cell3only.log` | **PASS**, `EXIT:0` — EA focused, parent `a56dc00f…` |
| `e2e-cell3.log` | **PASS**, `EXIT:0` — the whole port A–EA in one run (attempt 2; attempt 1 kept as `attempt1-cell3full-aq-flake.log`, a pre-existing AQ monitor-pulse flake), parent `b1622931…` |
| `e2e-cell3-selftest.log` | `FAIL: selftest: the cell3 recipe copied energy 23456 (artefact: seeded centre 23456, cell3_block_entity), so asserting 424242 fails — the assertion is alive`, `EXIT:1`, parent `b1622931…` (scoped-local after the forwarded exact leg failed fresh far-side in phase M, kept as `forwarded-cell3-selftest-farside.log`) |
| `e2e-cell3-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1`, parent `b1622931…` (forwarded leg, far-side export `LOCKED`/EXIT:0 with the far-side launcher env) |

| phase | what it asserts (observed) |
|---|---|
| EA give-gate | `power_core3`, `cell2`, `cell3` each given → held x1 parsed, else `blocked(own-symbol: …)` |
| EA seeded craft | centre cell2 seeded (`block_entity_data` energy 23456 under `cell2_block_entity`) → result slot `rftoolspower:cell3`, parked x1, **every ingredient at exactly 0** (4 cores, seeded cell, 4 redstone); readback: `the crafted cell3 carries the copied 23456 FE under rftoolspower:cell3_block_entity` (parsed exact by `parse_drop.py`) |
| EA differential | unseeded centre → plain `rftoolspower:cell3`, readback **no copied component** (`parse_drop.py … none` ok) |

Counterfactual: `SELFTEST=cell3-recipe` asserts a copied energy of
424242 and fails naming the observed 23456; the unseeded centre is the
copy's differential. DZ/DY/DX/AW and the DW series are green in the same
full run. Parent recut during the slice (0.2.19 `a5985529…` at gate →
`a56dc00f…` focused → `b1622931…` full/selftest/control, pin `7ec3f5b`
throughout); each leg logs its parent sha, and EA crafted on both of
the latter two.

### Coverage of the cell3 recipe (slice 29)

| family | state |
|---|---|
| `cell3` recipe (generalised kind: 4 power core 3s, seeded centre cell2, 4 redstone) | tested (EA focused and in the full run: result id + x1 parsed, ingredients consumed exactly, copied 23456 FE read back exact under `cell3_block_entity`; unit tests pin the spec, copy rule and patch retag) |
| unseeded-centre differential | tested (EA second craft: plain cell3, no copied component, readback exact) |
| `cell2` recipe (slice 28, single-tier kind use) | tested (DZ stands; the generalised `assemble` keeps it via the tier-2 branch — DZ green in the same full run) |
| `pearl_injector` recipe | `blocked(#c:chests-absent)` (slice-26 census re-affirmed; still absent on the current parent at this slice's census check) |
| blazing recipes | `blocked(#c:rods/blaze-absent)` (slice-26 census re-affirmed likewise) |
| remaining blocked recipes (queue) | pearl injector + three blazing recipes, re-gated per part when a loaded package defines their tags (Next slice) |

### Changelog for 0.1.28

> The cell3 recipe now ships behind the generalised copy_components
> kind: cell3 crafts x1 from 4 power core 3s, a centre cell2 and
> 4 redstone, and the centre cell's stored energy copies onto the
> result — a centre seeded with 23456 FE produces a cell3 carrying
> 23456 FE under its own block entity type, read back exact; an
> unseeded centre crafts a plain cell3 with no copied component.
> Version 0.1.28.

### Artifact (0.1.28)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 253,770 B | `3b71c1e65a8e7ea6d9e4c8d1e3450aae64ca40975b43be733b73d22f228c6f47` | 204 |

Built twice forwarded (byte-identical, no packed Cargo.lock), check
green, fits `7ec3f5b made for` (forwarded), verify-sdk-package 1/1 (224
tests), licence check green on tree and package, and all in-game legs
ran on these bytes. The 0.1.27 artifact was 252,132 B / `c0086bea…` at
the same pin; the pre-clippy-fix candidate was 253,752 B / `7c189668…`.

Build coordination: queue checked first (boot: local slots 5/5 running,
16 waiting → compile steps forwarded, `BUILD_LOCAL` unset, bare PATH
`cargo horizon-mod`). Launcher: released 0.2.110 primary (two-mod game
built with it on the final bytes; forwarded attempts logged per exact
leg in `cell3/forwarded-*.log`); pin-built override only for the
superseded pre-clippy-fix build after forwarded refusals. Scoped-local
e2e legs only with a fresh logged forwarded failure of the exact leg
(selftest: far-side phase-M failure kept; control ran forwarded to its
expected FAIL). Canonical logs refreshed from forwarded logs after the
last forwarded run. Tier G skipped (the brief names no author repo or
workflow).

## Slice 30 — pearl injector + blazing recipes re-gate: audit close, no recipe lands (package 0.1.28 unchanged)

Gap line it comes from: slice 29's Next slice verbatim (re-gate the
pearl injector and the three blazing recipes per part on the CURRENT
parent package). Class **content**, tier **machines**. Outcome:
**audit close** — no tag has landed, so no code, content or version
changed; 0.1.28 stays green byte-identical.

### The census (evidence `../_shared/evidence/rftoolspower/pearlblazing-gate.log`)

Jar recipes cited file+line in the gate log
(`data/rftoolspower/recipe/{pearl_injector,blazing_generator,blazing_agitator,blazing_infuser}.json`
in `rftoolspower-1.21-7.0.6.jar` `259ebd61…`): injector `" C "/"rFr"/" H "`
(`pearl_injector.json:6` tag `c:chests`, `:19-21` rows); blazing generator
`"XYX"/"RFR"/"XYX"` (`X` tag `c:rods/blaze` :12); blazing agitator
`"XXX"/"GFG"/"iii"` (`X` :12, `G` `c:glass_blocks` :9, `i` `c:ingots/iron`
:15); blazing infuser `"iXi"/"sFs"/"iXi"` (`X` :9, `i` :12, `s`
`rftoolsbase:dimensionalshard` :15). Fresh census on the current parent
package (0.2.21, 93,406 B, sha256 `b1622931…`, pin `7ec3f5b`, 96 entries)
plus its tree (`grep c:chests`/`c:rods` over `data/`+`assets/`: 0 hits
each; tree tag dir holds only dyes/blue, ender_pearls, glass_blocks,
glass_panes, ingots/iron, stones) and both prepared 26.3 roots (all six
checked tag files absent):

| recipe | missing part | present parts (same census) | verdict |
|---|---|---|---|
| `pearl_injector` | `#c:chests` — 0 entries / 0 hits package+tree, absent both prepared roots | `machine_frame` (6 entries), redstone, hopper | `blocked(#c:chests-absent)` |
| `blazing_generator` | `#c:rods/blaze` — 0/0 everywhere checked | `machine_frame`, `infused_diamond` (5 entries), redstone_block | `blocked(#c:rods/blaze-absent)` |
| `blazing_agitator` | `#c:rods/blaze` — 0/0 | `machine_frame`; parent `#c:glass_blocks` + `#c:ingots/iron` tags present with members | `blocked(#c:rods/blaze-absent)` |
| `blazing_infuser` | `#c:rods/blaze` — 0/0 | `machine_frame`, `dimensionalshard` (6 entries), parent `#c:ingots/iron` | `blocked(#c:rods/blaze-absent)` |

Landed today (unchanged): all four recipe JSONs are carried in this
package with the tags unresolved, so none can match a chest or blaze rod
in game — the standing AK/BE/BN/BS single-package empty-pattern proofs
(e2e full runs) remain the in-game record. No new parent surface for
either tag appeared between the slice-24/25/26 censuses (parents
0.2.9–0.2.15) and this one (0.2.21); pin agreement verified at gate
(both packages name `7ec3f5b`).

### Unchanged-package proof (0.1.28 stays green)

No product code, content or manifest changed this slice. Package
re-measured before the census and after the proof runs: 253,770 B,
sha256 `3b71c1e65a8e7ea6d9e4c8d1e3450aae64ca40975b43be733b73d22f228c6f47`
(the slice-29 published bytes). Fresh proofs on those bytes: forwarded
unit test **224 passed** (`pearlblazing/sdk-test-forwarded.log`, PACKAGE
line naming the sha above; copied to canonical `sdk-test.log` after the
run) and verify-sdk-package **1/1** (`pearlblazing/sdk-package.log`:
package matches tree, tests 224, skills PASS). The slice-29 ladder and
legs stand as the record for these bytes; no new leg was needed because
nothing landed. Queue at boot: local slots 5/5 running, 0 waiting — the
one compile step forwarded (`BUILD_LOCAL` unset, Tier R); no
scoped-local step was taken.

### Coverage of the re-gated recipes (slice 30)

| family | state |
|---|---|
| `pearl_injector` recipe | `blocked(#c:chests-absent)` (slice-30 census on parent 0.2.21 `b1622931…`: tag absent package/tree/prepared; other parts present) |
| `blazing_generator` recipe | `blocked(#c:rods/blaze-absent)` (slice-30 census likewise; frame/infused_diamond/redstone_block present) |
| `blazing_agitator` recipe | `blocked(#c:rods/blaze-absent)` (slice-30 census likewise; frame + parent glass_blocks/ingots-iron present) |
| `blazing_infuser` recipe | `blocked(#c:rods/blaze-absent)` (slice-30 census likewise; frame + dimensionalshard + parent ingots-iron present) |
| cell2/cell3 recipes (slices 28/29) | tested (DZ/EA stands; reconfirmed intact by the fresh 224-test run on unchanged bytes) |

No changelog: no version landed (0.1.29 not bumped, per the brief's
audit-close rule).

## Slice 31 — the fuel slot rides on a broken generator's item (package 0.1.29)

Gap line it comes from: Gaps item 8 verbatim (“The fuel slot's items do
not ride on a broken generator's item… a broken fuelled generator keeps
its FE but not its coal”). Class **content**, tier **machines**: one
slot of one existing block entity, through the payload carrier slices
3/15 already prove.

### Gate (evidence `../_shared/evidence/rftoolspower/fuelpayload-gate.log`)

Jar: `data/rftoolspower/loot_table/blocks/coalgenerator.json:15-22`
copies `mcjtylib:item_energy`, `mcjtylib:item_inventory` (the whole
container, fuel slot included) and `mcjtylib:infusable` from the block
entity onto the dropped item; FINDINGS.md:37-39 records the same three
from upstream source. Landed code: `on_block_drops`'s generator branch
carried only the saved compound (energy/burn/burn_max/infusable — the
engine keeps container items apart from it); `tick_generator` already
mirrors the infusion carrier into the saved compound every tick (the
pattern to reuse); `GeneratorItemPart::on_block_placed_by` reads the
merged payload back. Pin surfaces: the drops hook's `LevelHost` has no
container-slot read (`block_entity_item_slot` lives on the backend
trait, unreachable from `on_block_drops` — measured compile error,
kept in the slice log), so the slot is read where the port already
reads it every tick: the tick's `items[]` slice, mirrored into the
saved compound beside the store. Restore needs no new API: the first
tick after placement sees the payload keys in `saved` and the empty
slot in `items[]`. Verdict: **present** for the fuel slot; charge and
infusion slots stay not carried (stated subset).

### Red → green

`../_shared/evidence/rftoolspower/red-fuelpayload.log`: forwarded —
224 passed, 3 failed, each `not yet implemented: fuel_payload /
fuel_restored / generator_drop_patch …` (224-test baseline intact).
Green: **227 passed** — runtime tests pin `fuel_payload` (real fuel
1..=64 encodes; empty/non-fuel/65 encode nothing) and `fuel_restored`
(positive clamps to 64; zero/negative/non-fuel restore nothing);
support test pins `generator_drop_patch` (fuel id+count beside the
store under the generator type id; empty slot writes no fuel keys).
Glue: `tick_generator` mirrors slot 0 into the saved compound every
tick (keys removed when the slot empties, change reported) and restores
a carried payload into an empty slot once (keys cleared); the drops
branch reads the mirrored keys and carries store+fuel when either is
present. Bump 0.1.28 → **0.1.29** (grep-verified unused).

### In game (evidence under `../_shared/evidence/rftoolspower/fuelpayload/` and copies in `../_shared/evidence/rftoolspower-e2e/`)

Two-mod game (`native-7ec3f5b-b800c7895240`, released launcher 0.2.110),
parent content as second `--dev-mod`, parent sha+pin logged per leg.
Three harness attempts are kept renamed (attempt1: bare-run phase-M
click flake; attempt2: `/data get` spacing parse; attempt3: store
exactness while burning — the parse assertions now read the exact
space-separated forms and the store as parsed-carried ≥ seeded).
Headless (`--offscreen`, no screenshot): no visual claim.

| log | verdict |
|---|---|
| `e2e-fuelpayloadonly.log` | **PASS**, `EXIT:0` — FB focused, parent `284999b0…` |
| `e2e-fuelpayload.log` | **PASS**, `EXIT:0` — the whole port A–FB in one run (DI–DL, DM/DN, DO/DP, DQ/DR, DS/DT, DU, DV, DW, DX, DY, DZ, EA green in the same run), parent `284999b0…` |
| `e2e-fuelpayload-selftest.log` | `FAIL: selftest: the broken generator carries fuel_count 1 (artefact: minecraft:coal x1 beside the store), so asserting 7 fails — the assertion is alive`, `EXIT:1`, parent `284999b0…` |
| `e2e-fuelpayload-control.log` | `FAIL: ctl place at 302,101,0 failed: {"error":"no rftoolspower:coalgenerator in the inventory"}`, `EXIT:1`, parent `284999b0…` |

| phase | what it asserts (observed) |
|---|---|
| FB seeded break | burning generator (burn started), second coal clicked into the slot unloaded while burning, store seeded 3000 → survival break → dropped item line carries `fuel_id: "minecraft:coal", fuel_count: 1` beside the store (parsed exact; store read back ≥ seeded, burn gains during the break window) |
| FB restore | placing the dropped item back → `/rftoolspower info` reads fuel restored `coal x1` in slot 0 with the store intact (≥ carried, burning on) |
| FB differential | empty-slot generator (store seeded, no fuel) → dropped item line has **no `fuel_id` key** (distinct) |

Counterfactual: `SELFTEST=fuel-payload` asserts a carried fuel_count of
7 and fails naming the observed 1; the empty-slot break is the
differential. Tooling note: `build-slot.sh` and `launcher-game.sh env`
became exit-77 removal stubs mid-slice (GH-primary rewind, 2026-12-15);
this in-flight slice finished its legs directly against the already
exported two-mod game with manual env exports (same script, same game),
and its ladder steps ran bare with the pin toolchain (`+1.99.1`) after
the forwarded attempts logged in `fuelpayload/forwarded-*.log`. Tier G
not used (the brief's GH clause is conditional on a repo route, and the
two-package harness has no hosted adaptation; in-flight slices finish
under their existing briefs).

### Coverage of the fuel payload (slice 31)

| family | state |
|---|---|
| fuel slot contents on the broken item (id+count beside store) | tested (FB seeded break readback exact; unit tests pin encode/restore/clamp rules) |
| restore on placement (slot + store) | tested (FB place-back: fuel coal x1 in slot, store intact) |
| empty-slot differential | tested (FB second break: no fuel keys on the item) |
| charge slot + infusion carrier contents on break | not ported: only the fuel slot rides (stated subset; upstream's `item_inventory` covers all three — the other two stay gap 8's remainder) |
| cell2/cell3 recipes (slices 28/29) | tested (DZ/EA stand, green in the same full run) |
| pearl injector + blazing recipes | `blocked(#c:chests-absent)` / `blocked(#c:rods/blaze-absent)` (slice-30 census re-affirmed; rows unchanged) |

### Changelog for 0.1.29

> A broken coal generator now keeps its coal: the fuel slot's contents
> (item id and count) ride beside the store on the dropped item, and
> placing the item back restores the coal into the fuel slot with the
> store intact. An empty fuel slot carries nothing. The charge and
> infusion slots still do not ride. Version 0.1.29.

### Artifact (0.1.29)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 255,638 B | `f82284496bbaed94e365aeb5d539f8596d95e9f01af4739ea159db2a7e0bf1c5` | 204 |

Built twice (byte-identical, no packed Cargo.lock), check green, fits
`7ec3f5b made for`, verify-sdk-package 1/1 (227 tests), licence check
green on tree and package, and all in-game legs ran on these bytes. The
0.1.28 artifact was 253,770 B / `3b71c1e6…`; the pre-fmt candidate was
255,640 B / `355be066…` (FB attempt logs kept).

Build coordination: queue checked first (boot: 5/5 running, 3 waiting →
forwarded first). Forwarded attempts logged per exact leg in
`fuelpayload/forwarded-*.log` (`set CTL=` EXIT:1); the two-mod game was
built with the released launcher (0.2.110) inside its slot lease. After
the tooling removal stubs landed mid-slice, remaining ladder/leg steps
ran bare with `RUSTUP_TOOLCHAIN=1.99.1` (same commands `gates.sh` runs)
and manual launcher env exports against the already-built export —
recorded here and in the report as the in-flight finish deviation.
Canonical logs refreshed from the slice logs after the last run. Tier G
skipped (no hosted two-package adaptation exists; see report).

Artefact cleanup (owner ruling 2026-12-15): after the legs were
recorded, the export cache and native builds this slice created were
deleted (paths+sizes in the slice report); slot caches, Nightly/SDK
channels, delivered `.hmod` and evidence logs untouched.

## Gaps (the rest of the mod)

1. ~~**The FE push into a neighbour**~~ — **ported in slice 2**: `handleSendingEnergy` offers
   2,000 FE a tick to every adjacent energy handler and is proven in game (phase R, against the
   harness receiver). The powercell, the mod's own receiver, is still gap 9.
2. ~~**The charge-item slot** (`SLOT_CHARGEITEM`, 1,000 FE a tick into an energy item)~~ — **ported
   in slice 11**: the pin's `horizon:item_energy` capability answers for a powercell item's
   `minecraft:block_entity_data` store, and `handleChargingItem` runs at the level tick's end (a
   block entity's item capability answers nothing during its own tick).
3. ~~**The infusable upgrade factor** (`getRfPerTick`'s `factor`, and the burn's
   `+burning*factor/2`)~~ — **ported in slice 12**: the pin has no infusable component, so the factor
   is carried as this port's own int item component `rftoolspower:infusable_data={infused:N}`
   (McJtyLib's 0…256 scale) in a third slot of the existing generator; the two float rules are
   proved in game (CA/CB) with no new block, hook or upstream item.
4. **The GUI and its redstone mode** (`GuiCoalGenerator`, `RedstoneMode` Ignored/Off/On). The port
   keeps upstream's default `IGNORED` (the machine always runs) and has no toggle.
5. **The `lit=true` glow layer and the animated `coalgenerator_glow.png`** (see the deviations).
6. **The comparator output** (`ComparatorBlockEntity` on the buffer) and the TOP/Jade integration.
7. ~~**The coal generator recipe's crafting**~~ — **ported in slice 19**: the centre is
   `rftoolsbase:machine_frame` and the rest is vanilla (6 `#minecraft:coals`, 2 redstone
   torches); DO crafts it x1 in the two-package game with every ingredient consumed exactly,
   DP's stone-centre pattern (phase M's) crafts nothing. Still blocked per part:
   recipes naming `rftoolsbase:infused_enderpearl`
   (`blocked(rftoolsbase:infused_enderpearl-absent)`, re-verified by grep in slice 19; its
   in-game registration is not yet proven) or `#c:rods/blaze`
   (`blocked(#c:rods/blaze-absent)`). The `#c:ender_pearls` tag is no longer blocked:
   slice 21 proves it in game (DS).
8. ~~**The fuel slot's items do not ride on a broken generator's item.**~~ — **ported in slice 31**:
   the tick mirrors the fuel slot's id+count into the saved compound beside the store
   (the infusable key's pattern), the drop patch carries them beside the energy, and the
   first tick after placement restores the slot from the payload and clears the keys.
   The charge and infusion slots still do not ride (the engine keeps container items
   apart from the payload; upstream's `item_inventory` covers all three).
9. ~~**The powercell (`cell1/2/3`)**~~ — **ported in slice 3 for `cell1`/`cell2` and slice 10 for
   `cell3`** (the block, the buffer, the six face modes, the adjacency network and the output push;
   the wrench's mode toggle is the `/rftoolspower side` command, which needs no carrier). The tier-3
   numbers came from the jar's `PowerCellConfig.class` (20,000,000 FE, 4,000 a side). Still open:
   the **smart-wrench item** itself (`rftoolsbase:smartwrench`, `ports/rftoolsbase` gap 12), the
   **powercell GUI** and the **powercell card**'s dimensional-cell linking. `cell3`'s own
   `copy_components` recipe is deliberately not carried (the cell2 precedent); its plain
   `power_core3` recipe is carried and proven uncraftable without the parent's dimensional shard.
10. ~~**The endergenic generator with the pearl injector**~~ — **ported in slice 4** (the charge
    window, the hit table, the flight, the hold, the link, the push with its 2,000 FE reserve, and
    the injector's 18-slot buffer; the wrench's link is the `/rftoolspower enderlink` command).
    ~~**The ender monitor**~~ — **ported in slice 5** (the three modes, the mode gate, the saved
    `needPulse` spent as 15 for one tick on the display face, the `fireMonitors` notice at all
    three events, and the mode on the broken item; the GUI picker is
    `/rftoolspower endermonitor <pos> <mode|status> [nonce]`). Still open in this family: the
    **endergenic GUI** (`GuiEndergenic`: the stats list, the destination display) and its
    **renderer** (the floating pearl, the good/bad flash), and the **5-second statistics window** the
    HUD averages. ~~The **infusable factors** in the hold and the gain~~ — **ported in slice 13**:
    the same int component in the endergenic's own slot, the artefact's `:353` hold (333 a tick at
    factor 1) and `:578-579` gain (300 at mode 1, 3 × the table), proven in game (CC/CD/CE).
11. ~~**The power level** display (`PowerLevelTileEntity`, the monitor's sibling — same tick, but a
    0..9 ratio written straight to the redstone output and no level state)~~ — **ported in slice
    6** (the 20-then-10 tick, `stored * 10 / capacity` clamped 0..9, the display-face output and
    the `power` mirror; the renderer is the gap). ~~**The blazing generator** with blazing rods~~ —
    **ported in slice 7** (four rod slots, the 150th-of-the-gap climb with its +0.01 bias, the
    burn's duration write-back, the 1,000,000 FE buffer, the 20,000 FE a tick push, `working`, the
    rod's `rftoolspower:blazing_rod_data` component and the `/rftoolspower blazing` readout; the
    click is owned by the global `right_click_block`, see the slice's trap 1). ~~The **blazing
    agitator** (3×3 rod box, the adjacency algorithm, 9 output slots, the `AgitatorData` locks,
    50,000 FE / 100 in / 10 used a tick)~~ — **ported in slice 8** — and ~~the **blazing infuser**
    (3 slots, the six catalysts, the 10-tick counter, 50,000 FE / 100 in / 10 used a tick)~~ —
    **ported in slice 9** (the three slots, the six catalysts' `f/(100 × 64)` per run, the counter
    that runs every **11** ticks and not 10, the move on the last step, the 50,000 buffer and the
    `/rftoolspower infuser` readout; its GUI is not carried). Still open in this family: the
    **GUIs** of the three blazing machines, the **rod's tooltip**, and the **infusable factor**
    (gap 3). **The rest of the mod:** the dimensional cell (with its card-linked
    networks — ported in slice 14, its item payload in slice 15, its charge-item slot in
    slice 16 and its card-copy slot in slice 17; still open: the GUI), the power level's **renderer** (`PowerLevelRenderer`: the ten `powerlevel_N`
    textures) and the blazing generator's GUI and TOP/Jade drivers. The power monitor is ported in
    slice 2 and the endergenic pair in slice 4.

## Coverage of the endergenic family (slice 4)

| family | state |
|---|---|
| `endergenic` and `pearl_injector`: block, item, blockstates (the injector's six `facing` variants), models, textures, tags, creative tab, lang | tested (AE: the injector placed from its item and read back facing east; the two generators placed, drawn from the tab) |
| the charge: a rising edge starts mode 1, fifteen modes, idle again | tested (AH: `charging=5` right after a pulse, `0` thirty ticks later; unit test pins 1…15) |
| the hit table: `rfPerHit[mode] × 2` (plus the age bonus) | tested (AF: the arrival mode is read from the reply and `gained` must equal `rfPerHit[mode] × 2` — 200 at mode 1; unit tests pin the table and the age cap) |
| the miss: a pearl arriving at idle is lost and pays nothing | tested (AG: `energy=0 gained=0 dropped=1 arrived=-2 reason="Pearl arrived while idle"`; `SELFTEST_ENDER=1` inverts AF) |
| the hold: 500 FE a tick, dropped when the store cannot pay | tested (AF: `energy == gained − spent`, `spent` a multiple of 500; unit test pins the drop) |
| the flight: `(int)(d/3)+1` ticks, the link's 5-tick refusal | tested (AE: a three-block link is 2 ticks; AL: a twelve-block link is refused) |
| the push: 20,000 a tick, keeping the 2,000 FE reserve | tested (AI: 100,000 FE seeded, the generator ends at exactly 2,000 and the receiver at 98,000; the 20,000 cap is a unit test because the harness receiver takes 10,000 an insert) |
| the buffer through the energy capability | tested (AF: a monitor facing the generator reads `stored=200 max=5000000`) |
| the injector: 18 pearls, a rising edge injects one | tested (AF/AG: `pearls=1` before the pulse, `0` after; the hand gave its pearl; unit test pins the container) |
| a generator with no injector makes no FE | tested (AH) |
| the store on the broken generator's item, and the clamp | tested (AJ: 3,000 carried and restored; the clamp is a unit test) |
| persistence of the store, the arrival mode and the link | tested (AM: save + quit + relaunch) |
| the `endergenic`, `injector` and `enderlink` commands and their refusals | tested (AE–AM every line parsed by `tools/parse_ender.py`/`parse_injector.py`; AL the three refusals) |
| the two recipes | endergenic tested (slice 24, DW: crafts x1 in the two-package game from 4 diamonds, 2 `#c:ender_pearls`, 2 parent `infused_enderpearl`, 1 parent `machine_frame`, all consumed exactly; AK's stone pattern empty in the same run); pearl injector `blocked(#c:chests-absent)` per part (gate rechecks on the current parent: 0 entries / 0 hits, slice-26 recheck on parent 0.2.15 `ad2b31e6…` again 0/0 in package, tree and both prepared roots, slice-30 recheck on parent 0.2.21 `b1622931…` again 0/0 everywhere checked; AK still proves the single-package pattern crafts nothing there) |
| the ender monitor, its three modes and the `fireMonitors` notice | tested (AN–AQ: the mode from its item and the command, the one-tick pulse, the lost differential, the idle landing that pulses both modes; see the ender-monitor table below) |
| the endergenic GUI, the stats window and the renderer (the floating pearl, the good/bad flash) | not ported (gap 10; no GUI and no renderer in a `machines` slice) |
| the infusable factors on the hold and the gain | tested (slice 13: CC/CD/CE — carrier gate, 300 at mode 1 / 450 at mode 2 = 3 × table, 333 a tick hold, stone refused; `SELFTEST=enderfactor` inverts both) |
| the comparator output and TOP/Jade | not ported (gap 6) |

## Coverage of the ender monitor family (slice 5)

| family | state |
|---|---|
| `ender_monitor`: block, item, blockstate (four `facing` × `lit`), the plate model and texture, tags, creative tab, lang | tested (AN: three placed from their items and read back, facings pinned; the item's mode carries the placement) |
| the three modes, the default `MODE_LOSTPEARL` | tested (AN: a bare item reads `lost`; unit tests pin the saved names and the default) |
| the mode gate: only the mode it watches arms | tested (AP: the same shot with `lost` samples 0 of 16 lit; the unit test pins a notice for another mode arming nothing) |
| `needPulse` spent as 15 for exactly one tick | tested (AO: `'0010000000000000'` — one lit tick of 16 consecutive server ticks; the unit test pins 15 and that the next tick is silent) |
| the redstone output on the display face | tested (AO: the lamp beside it reads `'001111…'` and goes dark; the second shot samples the lamp itself) |
| the `fireMonitors` notice for a landing, a fire and a loss | tested (AO `arrived` + `fired`; AQ the idle landing pulses `arrived` and `lost`) |
| the mode on the broken monitor's item, and the counters staying on the block | tested (AN: a survival break drops an item carrying `id` + `mode`, re-placing reads `fired` with 0 pulses; the unit test pins the payload) |
| the `endermonitor` command (`status`/mode/nonce) and its refusals | tested (AN, AP, AQ, AR: every line parsed by `tools/parse_endermonitor.py`; AR the two refusals) |
| persistence of the mode and the counters | tested (AM: save + relaunch, `arrived` with 4 pulses and `lost` with 1) |
| the recipe's craft | tested (slice 21, DS: crafts x1 with rftoolsbase's content loaded, ingredients consumed exactly; DT stone-centre differential empty — phase AS's single-package pattern still crafts nothing in the full run) |
| the GUI (`GuiEndergenic`/monitor screen), the renderer, TOP/Jade | not ported (gap 10/6; no GUI or renderer in a `machines` slice) |

## Coverage of the power level family (slice 6)

| family | state |
|---|---|
| `power_level`: block, item, the jar's 4/16 plate model and screen texture, the 40-state blockstate (`facing`×`power`), tags, creative tab, lang | tested (AT–AV: placed from its item, facing pinned, read back; the state mirrors `power` and the item is given) |
| the 20-tick first read and the 10-tick cadence | tested (AT waits 40 ticks; the unit test pins 20 then every 10) |
| the ratio `stored * 10 / capacity`, clamped 0..9 | tested (AT 250,000→5, AU 0→0, AV full→9; the unit tests pin all the edges) |
| no energy block / no capacity → 0 | tested (the unit test's `observe(None)` and capacity-0 case; the monitor's phase P covers the capability read on stone) |
| the redstone output on the display face | tested (AT: the wire on the display face reads `power=5`; the wire on the north face reads 0) |
| the `power` mirror (the pin's carrier for the output) | tested (AT: the block state reads `power=5`) |
| the broken item | tested (a plain drop: upstream keeps no component; no item Part is declared) |
| the `powerlevel` command and its refusal | tested (AT–AV every line parsed by `tools/parse_powerlevel.py`; AW the stone refusal) |
| the recipe | tested (slice 25, DX: crafts x1 with rftoolsbase's content loaded — 1 `#c:glass_panes` item, 2 redstone, 1 parent `machine_base`, 1 redstone block consumed exactly; AW's stone-centre pattern empty in the same run) |
| the renderer (`PowerLevelRenderer`, the ten `powerlevel_N` textures) | not ported (gap 11; no renderer in a `machines` slice) |
| TOP/Jade and a GUI | not ported (gap 6; the `powerlevel` command is the readout) |

## Coverage of the coal generator family

| family | state |
|---|---|
| block, item, blockstate (12 variants), models, textures, tags, creative tab, lang | tested (A: place, read the block back, invent the item) |
| the fuel slot: click insert, hopper insert, non-fuel refusal | tested (B, E, I) |
| the burn: 600 ticks a coal, 5,400 a coal block, charcoal | tested (B, F, G) |
| generation at 60 FE a tick | tested (C, `dE == 60*dB`; selftest inverts it) |
| the differential: no fuel, no FE; the block dark | tested (D) |
| the 500,000 FE clamp while burning | tested (H) |
| persistence across save + relaunch | tested (J) |
| the store on the block's item, and the clamp of a doctored item | tested (K) |
| unknown id refused | tested (L) |
| comparator output, TOP/Jade | not ported (gaps 4, 6) |
| the GUI, the redstone toggle, the glow layer | not ported (gaps 4, 5) |
| the charge-item slot, the infusable factor | both tested: BY/BZ (gap 2) and CA/CB (gap 3 — carrier component, 750-tick burn and 90 FE a tick, the 60-a-tick differential, the stone refusal) |
| the FE push into an adjacent energy handler, 2,000 a tick a neighbour | tested (R, against the harness receiver) |
| the charge item: 1,000 FE a tick into an energy item, paid out of the store | tested (BY: the item's component rose 39,000 over 39 replies' ticks, 1,000 × Δt, and the store fell by exactly the same; BZ: a stone is refused and stays server-side; `SELFTEST=charge` inverts the rate) |
| the recipe's craft | tested (slice 19, DO: crafts x1 with rftoolsbase's content loaded, ingredients consumed exactly; DP stone-centre differential empty) |
| the other nine blocks | not ported (gaps 9, 10) |

## Coverage of the power monitor family (slice 2)

| family | state |
|---|---|
| block, item, blockstate (facing×level×lit), six level models, textures, tags, creative tab, lang | tested (N: placed, read the state back; S: a monitor item placed) |
| the 20-tick read of the block behind the display front through the energy capability | tested (N, O, P, R) |
| the level ratio `1 + stored*5/capacity`, 0 for no energy block | tested (N=3, O=1, P=0, R=5; unit tests pin the numbers) |
| the band and its alarm, mirrored into `lit` | tested (Q: 40..60 lit at 50 %, 90..100 dark) |
| the redstone output on the display face | tested (Q: a redstone lamp lights and goes out) |
| the band on the broken monitor's item | tested (S) |
| the recipe's craft | tested (slice 20, DQ: crafts x1 with rftoolsbase's content loaded, ingredients consumed exactly; DR stone-centre differential empty — phase T's pattern) |
| the GUI, its two sliders and the redstone input mode | not ported (gap 4; `/rftoolspower band` is the harness stand-in) |
| TOP/Jade and the comparator output | not ported (gap 6) |

## Coverage of the powercell family (slice 3)

| family | state |
|---|---|
| `cell1`/`cell2`/`cell3`: block, item, plain-cube model, animated texture, tags, creative tab, lang | tested (U: placed, read the six faces and the store back; Y: a cell2; BT: a cell3 placed from its item with 5,000 FE reads `tier=3 local=5000/20000000 network=5000/20000000 cells=1`) |
| the 500,000 / 4,000,000 / 20,000,000 FE buffer, per tier, through the network | tested (U, X, Y, BT, BU; unit tests pin all three tiers from `PowerCellConfig`) |
| the six face modes, all `NONE` on a fresh cell | tested (U: `sides=none,×6`; V: a `NONE` face refuses 100,000 FE over 40 ticks) |
| INPUT: exactly 250 a tick for a lone tier-1 cell, 312 for a pair | tested (W: `ΔE == 250 × Δt` on both stores; unit tests pin 250 and 312) |
| OUTPUT: 250 a tick out of one face, from the network's store | tested (Z: `−7,250` over 29 ticks; at rest the two stores still add to 100,000) |
| the adjacency network: shared store and capacity, adjacent cells only | tested (X: 3,000/1,000,000 in both, a gap is alone; Y: cell1+cell2 = 5,000/4,500,000) |
| a mixed-tier network (the artefact's behaviour, not the brief's) | tested (Y; the correction is documented above) |
| the network's 729-cell limit | not in game (a 729-cell build is not worth the leg); unit test `a_network_past_upstreams_limit_takes_nothing` |
| the store on the broken cell's item, and the per-tier clamp | tested (AB: 3,000 carried and restored; the clamp is a unit test) |
| persistence of the store and the face modes | tested (AA) |
| the `side` command and its refusals | tested (W, Y, Z, AA, AD) |
| the `cell` readout | tested (U–AB, every line parsed by `tools/parse_cell.py`) |
| `cell1`'s recipe | tested (slice 23, DV: crafts x1 with rftoolsbase's content loaded — 4 redstone, 4 own power_core1, 1 parent machine frame consumed exactly; AC's stone-centre pattern empty is the differential) |
| the power core's recipe | tested (AC: crafts once, consumes its diamond, redstone block and three redstones) |
| `cell2`'s recipe | tested (slice 28, DZ: crafts x1 from 4 own `power_core2`, a seeded centre `cell1` (12,345 FE) and 4 redstone, all consumed exactly, with the centre's `block_entity_data` payload copied onto the result retagged `cell2_block_entity` — readback parsed exact; unseeded centre crafts a plain cell2 with no copied component; registered `CraftingRecipeKind` serializer `rftoolspower:copy_components`) |
| `cell3`: 20,000,000 FE capacity and 4,000 a side (5,000 in a pair) | tested (BT: 5,000/20,000,000; BU: a cell3 beside a cell1 shares 5,000/20,500,000 over two cells, a cell3 with an air gap reads 0/20,000,000; BV: a lone cell3's OUTPUT moves `4,000 × Δt` from the two replies' own `t=`, receiver gains the same; BW: a pair moves `5,000 × Δt`; `SELFTEST=cell3` inverts BT) |
| the carried `power_core3` recipe and item | tested (BX: the plain recipe with stones where `rftoolsbase:dimensionalshard` belongs crafts nothing; `give @s rftoolspower:power_core3` works; `rftoolspower:cell4` is refused). `cell3`'s `copy_components` recipe tested in slice 29 (EA: seeded centre cell2 copy read back exact under `cell3_block_entity`) |
| the smart wrench, the GUI, the powercell card | not ported (gap 9) |
| the connected-cell `upper`/`lower` models and the animated glow | not ported (the documented simplification) |

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-review (slices 1–15; slice 15 read the artefact's data-copy path first, kept the payload/restore rule as two pure `#[must_use]` functions tested red-first with exact field names, fixed the pin's missing cell drop inside the one `block_drops` branch with registration-resolved item keys, and re-read every gate's `PACKAGE` sha; slice 14 kept the tier capacities/rates and the card-link rules in `runtime.rs` as pure functions tested red-first, used `#[must_use]`, named the channel registry type instead of silencing `clippy::type_complexity`, and re-read the package sha in every gate log; slice 13 kept the two endergenic float rules in `runtime.rs` as pure functions tested red-first, carried the artefact's single-precision truncating casts with narrow `#[expect(…, reason = …)]`, moved the click to the single global owner so a stone is never placed, and re-read every gate's `PACKAGE` sha; slice 12 kept both infusion rules in `runtime.rs` as pure functions tested red-first, used `#[must_use]` with the artefact's float arithmetic as the source and narrow `#[expect(…, reason = …)]` for the two truncating casts, folded the carrier and its level into one semantic argument when clippy counted eight, and re-read every gate's `PACKAGE` sha; slice 11 kept the charge rule in `runtime.rs` as a pure `charge_step` tested red-first; slice 9 followed the vendored `rust-best-practices` checks `cargo fmt` / `clippy -D warnings` / `cargo test`, its `#[must_use]`/`expect`-with-reason habits, the "group the arguments into a semantic type" rule for the readout, and `set -euo pipefail` in the gate script; the 2026-12-12 licence-fix + recut slice touched no Rust (runtime byte-identical), wrote the package-content licence check test-first (red on the pre-fix tree and package, green on the tree and the built package), root-caused the two-mod SDK_BASE build failure before fixing the harness, and re-read every gate exit and PACKAGE sha before recording; slice 16 gated the route first from the jar (slot 2, 30,000 FE a tick, no card required, pool when linked), kept the charge and pool-drain rules as pure `#[must_use]` functions in `runtime.rs` tested red-first, reused slice 11's level-tick-post queue and item-energy carrier instead of a second mechanism, measured the 30,000-a-tick window frozen between two replies' own `t=` stamps, and re-read every gate exit and PACKAGE sha before recording; slice 17 gated the copy slot first from the jar (`onUpdateSlot(1)` writes `getNetworkId()` onto any inserted card; slot 1's definition carries no `.in()`/`.out()` call), kept the click routing as one pure `#[must_use]` function (`dim_card_route`) tested red-first, wrote the channel onto the clicked stack inside its insert transaction (never a chat command), measured the hopper pull-out and the collected card's component in game, root-caused the void-fall collection loss before fixing the harness, and re-read every gate exit and PACKAGE sha before recording; slice 18 gated the cell recipes first from the jar plus the parent package (machine_frame present, infused_diamond 0 hits), kept the recipe spec as pure `#[must_use]` functions (`dimcell_recipe`, `dimcell_recipe_crafts`) tested red-first and tied to the carried JSONs by support tests, proved the shipped parent .hmod refuses to register its item at this pin and built the scratch content copy instead (tree untouched), and re-read every gate exit and PACKAGE sha before recording; slice 19 gated the generator recipe first from the jar plus the parent package (machine_frame present, infused_enderpearl / #c:ender_pearls / #c:rods/blaze 0 hits), kept the recipe spec as pure #[must_use] functions (generator_recipe, generator_recipe_crafts) tested red-first and tied to the carried JSON by a support test, reused slice 18's scratch content-copy route with the shipped parent .hmod refused, and re-read every gate exit and PACKAGE sha before recording; slice 20 gated the monitor recipe first from the jar plus the CURRENT parent package on disk (machine_base present in 0.2.3, comparator/redstone/redstone_block vanilla item literals, #c:rods/blaze still 0 hits; parent recut to 0.2.4 mid-slice and each leg logged its parent sha), kept the recipe spec as pure #[must_use] functions (monitor_recipe, monitor_recipe_crafts) tested red-first and tied to the carried JSON by a support test, reused slices 18-19's scratch content-copy route read-only, re-ran the canonical test/clippy/fmt logs scoped-local AFTER the e2e legs, and ; slice 21 gated the ender monitor recipe first from the jar plus the CURRENT parent package on disk (machine_base present in 0.2.5 e1a4ffac, #c:ender_pearls tag file minecraft:ender_pearl present, #c:rods/blaze still 0 hits; parent stable on every leg), kept the recipe spec as pure #[must_use] functions (ender_monitor_recipe, ender_monitor_recipe_crafts) tested red-first and tied to the carried JSON by a support test, removed the stale #c:ender_pearls-absent blocker, reused slices 18-20's scratch content-copy route read-only, re-ran the canonical test/clippy/fmt logs scoped-local AFTER the e2e legs, and re-read every gate exit and PACKAGE sha before recording; slice 22 gated the advanced dimcell recipe first from the jar (R*R/*K*/R*R decoded: R redstone_block corners, * rftoolsbase:infused_diamond edge-mid, K rftoolspower:dimensionalcell centre) plus the CURRENT parent package on disk (infused_diamond present in 0.2.5 e1a4ffac, #c:rods/blaze still 0 hits; parent recut to 0.2.6 33db6a7d mid-slice and each leg logged its parent sha), kept the recipe spec as pure #[must_use] functions (dimcell_recipe, dimcell_recipe_crafts) tested red-first and tied to the carried JSON by a support test, removed the stale DIM_CELL_ADVANCED_BLOCKER, reused slices 18-21's scratch content-copy route read-only, re-ran the canonical test/clippy/fmt logs scoped-local AFTER the e2e legs, and re-read every gate exit and PACKAGE sha before recording; slice 23 gated the cell1 recipe first from the jar plus the CURRENT parent package on disk (rKr/KFK/rKr decoded: r redstone corners, K own rftoolspower:power_core1 edge-mid, F rftoolsbase:machine_frame centre; machine_frame present in 0.2.6 33db6a7d, own power_core1 present by horizon/item declaration and AC, #c:rods/blaze still 0 hits; parent recut within 0.2.6 to 28fbc835 mid-slice and each leg logged its parent sha, DV crafted on both), kept the recipe spec as pure #[must_use] functions (cell1_recipe, cell1_recipe_crafts) tested red-first and tied to the carried JSON by a support test, reused slices 18-22's scratch content-copy route read-only, re-ran the canonical test/clippy/fmt logs scoped-local AFTER the e2e legs, and re-read every gate exit and PACKAGE sha before recording; slice 24 (adoption respawn after a provider-outage death) adopted the predecessor's gate/TDD/build on disk after re-verifying them from the logs, re-measured the gate against the current parent bytes (endergenic proceeds; injector still blocked(#c:chests-absent); blazing still blocked(#c:rods/blaze-absent)), re-ran the focused/full/selftest/control legs on the current parent bytes with per-leg parent shas logged, re-ran the canonical test/clippy/fmt logs scoped-local AFTER the legs naming the final sha, and re-read every gate exit and PACKAGE sha before recording; slice 25 recut 11cd443 -> 7ec3f5b with repin-port.sh (210 green forwarded at the new pin, no adaptations), kept the recipe spec as pure #[must_use] functions (powerlevel_recipe, powerlevel_recipe_crafts) tested red-first and tied to the carried JSON by a support test, re-pinned the two-mod harness (build-e2e-game.sh, receiver manifest template) to 7ec3f5b with the pin-built launcher override, re-proved DW on the recut bytes, forwarded every compile step first from the measured queue, and re-read every gate exit and PACKAGE sha before recording; slice 26 touched no Rust (audit close: fresh per-part census of the injector + three blazing recipes on the current parent package/tree and both prepared roots, all four blocked on absent tags with citations, package re-measured byte-identical and re-proved by a fresh forwarded 213-test run and verify-package 1/1; slice 27 kept the recipe spec as pure #[must_use] functions (powercore2_recipe, powercore2_recipe_crafts) tested red-first (including a corrected-counts red from the jar pattern) and tied to the carried JSON by a support test, carried the power_core2 item mirroring power_core1 (horizon/item declaration, client def, model, jar texture byte-identical, lang, creative tab, advancement), and re-read every gate exit and PACKAGE sha before recording; slice 28 registered a CraftingRecipeKind serializer (rftoolspower:copy_components) whose assemble copies the centre cell1 patch retagged to the cell2 type, kept the copy rules as pure #[must_use] functions (cell2_recipe, cell2_copied_energy) plus a pure patch-retag fn tested red-first incl seeded/zero/unseeded edges, and re-read every gate exit and PACKAGE sha before recording; slice 29 generalised the registered copy_components kind by the decoded result tier (cell2/cell3 key sets selected in decode, retag via cell_type_id), kept the copy rules as pure #[must_use] functions (cell3_recipe, cell3_copied_energy) tested red-first incl seeded/zero/unseeded edges, and re-read every gate exit and PACKAGE sha before recording; slice 30 touched no Rust (audit close: fresh per-part census of the injector + three blazing recipes on the current parent package/tree and both prepared roots, all four still blocked on absent tags with citations, package re-measured byte-identical and re-proved by a fresh forwarded 224-test run and verify-package 1/1; slice 31 touched Rust only for the fuel payload (pure #[must_use] fuel_payload/fuel_restored rules tested red-first incl empty/non-fuel/clamp edges, tick-mirrored slot keys beside the store, first-tick restore into the empty slot) and re-read every gate exit and PACKAGE sha before recording)

## Verification (slice 15 run — every compile gate forwarded to `AdLf-PC`)

| command | result |
|---|---|
| `cargo test --offline` | **176 passed; 0 failed** (`../_shared/evidence/rftoolspower/sdk-test.log`, prints the final package sha) |
| `cargo clippy --all-targets --offline -- -D warnings` | **0 warnings** (`sdk-clippy.log`) |
| `cargo fmt --check` | clean (`sdk-fmt.log`) |
| two `cargo horizon-mod build` with `rm -f Cargo.lock` | `cmp`-identical, 233,228 B (`sdk-build-1.log`, `sdk-build-2.log`) |
| `cargo horizon-mod check` | exit 0, `0.1.14 (native-mod, format native-1/0a875da…/e59da909…, for 26.3)` (`sdk-check.log`) |
| `cargo horizon-mod fits … --build 0a875da` / `--build 0b14f8a` | `0a875da  made for` / `0b14f8a  fits` (`sdk-fits.log`) |
| `verify-sdk-package.py rftoolspower` | **1/1**, `package matches the tree`, R9 clean (`sdk-package.log`) |
| the leg | `PASS` + `EXIT:0`; `SELFTEST=dimcell-drop` `EXIT:1`; control `EXIT:1`; `--strict` 44/44 |

The red proof is `red-dimcell-drop.log`: `171 passed; 4 failed`, every failure
`not yet implemented: … is not written yet`. The green `sdk-test.log` was regenerated **after**
the final 0.1.14 build. Every compile gate was invoked through `build-slot.sh run --job
W1-rftoolspower --port ports/rftoolspower --step …` and forwarded to `AdLf-PC`; no `BUILD_LOCAL=1`.
The game build and all three e2e legs stayed local (the exported instance, the offscreen renderer
and the control game live here). Stale `native-*` tags were checked before the build (only another
port's tag was present); the launcher built a fresh `native-0a875da-c41d0e7ccce8`.

## Artifact (0.1.14)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 233,228 B | `8f6e79b287b5232eda130992403e01ef5f62645af65ddf23532c53b39a61d9a0` | 194 |

Built twice with `rm -f Cargo.lock` before each (`cmp` identical), **no packed `Cargo.lock`**,
`check` green, both `fits` green, `verify-sdk-package.py` 1/1 (`package matches the tree`, R9
clean), and all three 0.1.14 legs ran on these bytes (their `PACKAGE` lines name them). The 0.1.13
artifact was 230,612 B / `ca86feb…` / 194 entries. Packed docs (`README.md`, `horizon-mod.toml`,
`Cargo.toml`, `src/`) were edited before the final build; only unpacked docs and tools changed
after it.

## Verification (slice 13 run — every compile gate forwarded to `AdLf-PC`)

| command | result |
|---|---|
| `cargo test --offline` | **165 passed; 0 failed** (`../_shared/evidence/rftoolspower/sdk-test.log`, prints the final package sha) |
| `cargo clippy --all-targets --offline -- -D warnings` | **0 warnings** (`sdk-clippy.log`) |
| `cargo fmt --check` | clean (`sdk-fmt.log`) |
| two `cargo horizon-mod build` with `rm -f Cargo.lock` | `cmp`-identical, 208,103 B (`sdk-build-1.log`, `sdk-build-2.log`) |
| `cargo horizon-mod check` | exit 0, `0.1.12 (native-mod, format native-1/0a875da…/e59da909…, for 26.3)`, `208103 bytes, SHA-256 b98f7cbc…` (`sdk-check.log`) |
| `cargo horizon-mod fits --build 0a875da` / `--build 0b14f8a` | `0a875da  made for` / `0b14f8a  fits` (`sdk-fits.log`) |
| `verify-sdk-package.py rftoolspower` | **1/1**, `package matches the tree`, R9 clean, no local `Block`/`Item` type |
| the leg | `PASS` + `EXIT:0`; `SELFTEST=enderfactor` `EXIT:1`; control `EXIT:1`; `--strict` 38/38 |

The red proof is `../_shared/evidence/rftoolspower/red-enderfactor.log`: `test result: FAILED. 160
passed; 2 failed`, both `not yet implemented: … is not written yet`. The green `sdk-test.log` was
regenerated **after** the final 0.1.12 build. The launcher printed `Compiling rftoolspower (1 of 1)`
and exported `native-0a875da-9ce8dccaf5cc`; the two-mod e2e export is
`native-0a875da-29952fb57a7a` (`native-mods.json` names 0.1.12). The e2e legs, the launcher build and
the control game stayed local (the exported instance, the offscreen renderer and the unmodded
control game are here); no `BUILD_LOCAL=1` was used for any Rust step.

## Artifact (0.1.13)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 230,612 B | `ca86febbbb54b4642faf9c90185c260532227f5e63c48e36ce5b1a670c11ab1b` | 194 |

Built twice with `rm -f Cargo.lock` before each (`cmp` identical), **no packed `Cargo.lock`**,
`check` green (`native-mod, format native-1/0a875da…/e59da909…, for 26.3`), both `fits` green
(`0a875da  made for`, `0b14f8a  fits`), `verify-sdk-package.py` 1/1 (`package matches the tree`,
R9 clean), and all three 0.1.13 legs ran on these bytes (their `PACKAGE` lines name them). The
0.1.12 artifact was 208,103 B / `b98f7cbc…` / 154 entries.

## Artifact (0.1.12)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 208,103 B | `b98f7cbc05f4778656c02366ae5f451b4a3848873b3e722a0795c8f7902d95df` | 154 |

Built twice with `rm -f Cargo.lock` before each (`cmp` identical), **no packed `Cargo.lock`**,
`check` green, both `fits` green, `verify-sdk-package.py` 1/1 (`package matches the tree`, R9 clean),
and the three 0.1.12 legs ran on these bytes (their `PACKAGE` lines name them). The package was built
after the last packed edit (`horizon-mod.toml`, `Cargo.toml`, `README.md` and `src/`); only unpacked
docs, `tools/e2e.sh`, `tools/parse_ender.py` and probe logs changed afterwards.

## Verification (slice 12 run — every compile gate forwarded to `AdLf-PC`)

| command | result |
|---|---|
| `cargo test --offline` | **160 passed; 0 failed** (`../_shared/evidence/rftoolspower/sdk-test.log`, prints the final package sha) |
| `cargo clippy --all-targets --offline -- -D warnings` | **0 warnings** (`sdk-clippy.log`) |
| `cargo fmt --check` | clean (`sdk-fmt.log`) |
| two `cargo horizon-mod build` with `rm -f Cargo.lock` | `cmp`-identical, 205,875 B (`sdk-build-1.log`, `sdk-build-2.log`) |
| `cargo horizon-mod check` | exit 0, `0.1.11 (native-mod, format native-1/0a875da…/e59da909…, for 26.3)`, `205875 bytes, SHA-256 12edfec1…` (`sdk-check.log`) |
| `cargo horizon-mod fits --build 0a875da` / `--build 0b14f8a` | `0a875da  made for` / `0b14f8a  fits` (`sdk-fits.log`) |
| `verify-sdk-package.py rftoolspower` | **1/1**, `package matches the tree`, R9 clean, no local `Block`/`Item` type |
| the leg | `PASS` + `EXIT:0`; `SELFTEST=factor` `EXIT:1`; control `EXIT:1`; `--strict` 35/35 |

Every SDK gate was run as `build-slot.sh run --job W1-rftoolspower --port ports/rftoolspower
--step …` and the runner printed `build-slot: forwarding … to the remote runner`; the far hostname
is `AdLf-PC`. The launcher game build and all three e2e legs stayed local (the exported instance,
the offscreen renderer and the control game are here). No `BUILD_LOCAL=1` was used.

The red proof is `ports/_shared/evidence/rftoolspower/red-factor.log`: `test result: FAILED.
156 passed; 3 failed`, every failure `not yet implemented: … is not written yet`. The green
`sdk-test.log` was regenerated **after** the final 0.1.11 build, so its `PACKAGE` line names
`12edfec1…` / 205,875 B. The launcher's own build printed `Compiling rftoolspower (1 of 1)` and
exported `native-0a875da-3d288b05a395`; the two-mod e2e export is `native-0a875da-44fd54c31c1d`
(`native-mods.json` names version 0.1.11).

## Artifact (0.1.11)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (port root) | 205,875 B | `12edfec12d1537c8d72e4ff3dafbb789addbf684dce4d1667173cbcf3a2a65a9` | 154 |

Built twice with `rm -f Cargo.lock` before each (`cmp` identical), **no packed `Cargo.lock`**,
`check` green, both `fits` green, `verify-sdk-package.py` 1/1 (`package matches the tree`, R9
clean), and the three 0.1.11 legs ran on these bytes (their `PACKAGE` lines name them). The earlier
0.1.10 artifact was 202,754 B / `acf020a0…` / 154 entries; 0.1.9 was 199,035 B / `1e6beecf…`.

## Artifact (0.1.8, historical)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `rftoolspower.hmod` (0.1.8 record) | 188,685 B | `49885b17eefb49dc54ae8cb400a05a85f6125201d09f0bef564fdc1a26bb559d` | 140 |

Built twice with `rm -f Cargo.lock` before each (`cmp` identical), **no packed `Cargo.lock`**,
`check` green, both `fits` green, `verify-sdk-package.py` 1/1 (including `package matches the
tree`), and the three legs ran on these bytes (their `PACKAGE` lines name them). The 0.1.7
artifact (177,048 B, `15cc6d27…`, 131 entries) is the slice-8 record; the 0.1.6
artifact (162,363 B, `7fe0e237…`, 122 entries) is the slice-7 record; the 0.1.5
artifact (141,168 B, `26485b9a…`, 105 entries) is the slice-6 record; the 0.1.4 (134,377 B,
`e1c60156…`, 96 entries), 0.1.3 (122,516 B, `ab452bd8…`, 87 entries), 0.1.2 (100,317 B,
`989543d7…`, 69 entries) and 0.1.1 records are kept in this file.

## Next slice

- **Family:** Gaps item 4 (logic half) — the coal generator's redstone
  mode (`RedstoneMode` Ignored/Off/On upstream; this port always runs,
  the GUI's toggle being a command stand-in): gate FIRST on the jar's
  mode semantics (`isMachineEnabled` gating burn and push per mode,
  cite file+line) and the pin's neighbour-signal read surface for a
  block entity tick (cite the hook precedent used by the monitor/power
  level signal writes in reverse). The GUI itself stays out (client).
  Injector/blazing re-gate repeats only when a loaded package defines
  `#c:chests`/`#c:rods/blaze`.
- **Gap line it comes from:** Gaps item 4: "The GUI and its redstone
  mode (`GuiCoalGenerator`, `RedstoneMode` Ignored/Off/On)".
- **Why it fits the tier:** machines/logic — one mode field on an
  existing block entity read in its tick; the harness stand-in is a
  `/rftoolspower redstone-mode` readout command, as with side/band.
- **In-game assertion that would prove it:** with a lever/redstone
  block powering and unpowering the generator per mode, assert the
  parsed `/rftoolspower info` line: Ignored burns regardless, Off burns
  only while powered, On only while unpowered (burn ticks and FE delta
  exact per window, mode echoed parsed); the opposite-power window is
  the differential (no burn delta); a `SELFTEST=redstone-mode` leg
  inverts the gated window and exits 1 naming the observed delta. Any
  surface the gate finds absent stays `blocked(<symbol>)` with the
  current package kept green.
