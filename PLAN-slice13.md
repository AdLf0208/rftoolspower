# Slice 13 — the endergenic generator's infusable factors (0.1.12)

Gap 10's remaining line: *"the infusable factors in the hold and the gain (no upgrade slot in this port)"*.
Class content, tier machines. One more slot on the existing endergenic block entity and two float
rules in its existing tick, reusing slice 12's `rftoolspower:infusable_data={infused:N}` component.

## Artefact arithmetic (`1.21_neo` @ `e44463ca`, read first)

- `EndergenicTileEntity.java:353` hold: `long rf = rfToHoldPearl (500); rf = (long)(rf * (3.0f - factor) / 3.0f);`
  → factor 0 = 500, factor 1 = **333** (truncated).
- `EndergenicTileEntity.java:578-579` gain (two truncations, not one):
  `long rf = (long)(rfPerHit[mode] * powergenFactor(2.0)); rf = (long)(rf * (factor + 2.0f) / 2.0f);`
  → mode 1, factor 0 = 200; mode 1, factor 1 = **300**.
- **Dispatch discrepancy:** the prose says `gained == 600`; that double-counts powergenFactor. Both
  the artefact and the dispatch's own quoted formula give **300**. Follow the artefact; flag in report.

## Steps

1. Carrier gate: add a one-slot endergenic container + read the typed component + expose it in the
   `endergenic` readout. Confirm in game that `{infused:256}` is accepted and read back before
   claiming any factor behaviour. If not → `blocked(infusable-carrier)` with evidence.
2. TDD red: `endergenic_hold_cost` / `endergenic_pearl_gain` stubbed `todo!()` behind unit tests;
   capture the verbatim failing run.
3. Implement the two rules (single precision + truncating casts, as the artefact), wire
   `hold_infused` and `receive_infused` into the tick and the pearl delivery.
4. Ladder: test / clippy / fmt; bump to 0.1.12; two `rm Cargo.lock` builds (`cmp`-identical); check;
   fits ×2 (pin + 0b14f8a); `verify-sdk-package` 1/1. Regenerate `sdk-test.log` after the final build.
5. In game: new CC/CD phases with two time-stamped replies each for gain and hold, a stone refusal,
   and `SELFTEST=enderfactor` inverting both to the un-infused 200/500. Control leg. `--strict`.
6. Record in notes.md / VALIDATION.md / FINDINGS.md; report with the `SKILLS:` first line.
