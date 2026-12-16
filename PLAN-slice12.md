# Slice 12 plan — the infusable upgrade factor (0.1.11)

**Gap:** gap 3 — *"The infusable upgrade factor (`getRfPerTick`'s `factor`, and the burn's
`+burning*factor/2`). Upstream's upgrade slot is McJtyLib's `DefaultInfusable`; the upgrade item
family is not ported."* Class content / tier **machines**: one more container slot and two integer
rules on the existing block entity, no new block, hook or renderer.

**Gate (first, before code):** `grep -ri infus ports/_shared/sdk/0a875da/` → **no matches**:
the pin has no infusable component/capability. Per the brief, carry the factor as this port's own
int item component (`rftoolspower:infusable_data`, field `infused`), the way the blazing rod's
`blazing_rod_data` is carried. No upstream item is invented; no chat command sets the factor.

**Artefact, read at `1.21_neo` @ `e44463ca` (McJtyLib `ef393e6`):**
- `CoalGeneratorTileEntity.handlePowerGeneration`: `burning += (int)(burning * factor / 2.0f)`
  on fuel insertion, after the coal-block `×9`;
- `getRfPerTick`: `long rf = 60; rf += (long)(rf * factor); return rf;`;
- `IInfusable.getInfusedFactor() = (float) infused / GeneralConfig.maxInfuse`, `maxInfuse = 256`,
  `infused` is an int 0..256 (McJtyLib's `ItemInfusable` record / block NBT key `"infusable"`).

**Shape:** FUEL_SLOT 0 and CHARGE_SLOT 1 stay; add UPGRADE_SLOT 2 (insert-only). The carrier is an
existing carried item (`rftoolspower:power_core1`) doctored with the component. The click routes
fuel → 0, a component-carrying stack → 2, an energy item → 1, anything else refused. The tick
reads `infused` from slot 2, passes it to `load_infused`/`tick_infused`, and persists it under the
block's `"infusable"` key. The `info` readout gains `infused=N factor=X rf=N`.

**TDD order:** runtime rules red → glue → in-game CA/CB red on the old package → green → ladder →
bump 0.1.10 → 0.1.11 (horizon-mod.toml + Cargo.toml, before build) → two `cmp` builds, check,
both `fits`, `verify-sdk-package` → game build + legs (main `EXIT:0`, `SELFTEST=factor` `EXIT:1`,
control `EXIT:1`) → `--strict` → notes/VALIDATION/FINDINGS coverage.

**In-game proof:** two `/rftoolspower info` replies' own `t=`/`energy=`/`burn=`; with factor 0.5
(`infused=128`) assert `ΔE == 90 × ΔB` and `burn_max == 750`; the un-infused machine asserts
`ΔE == 60 × ΔB` and `burn_max == 600`; `SELFTEST=factor` asserts the un-infused amount on the
infused machine and fails; a stone in slot 2 is refused and stays server-side.
