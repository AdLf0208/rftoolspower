# Plan — rftoolspower licence fix + recut to pin 11cd443 (package 0.1.15)

Goal: PR #1831 item 3 — the delivered `.hmod` must preserve upstream
McJtyMods/RFToolsPower's 2018 MIT LICENSE verbatim, alongside the RFToolsBase
2019 notice (for the three carried base textures) and the port authors'
2026 notice. Recut at campaign pin `11cd443` first (port is on retired
`0a875da`), `src/runtime.rs` byte-identical (ironjetpacks recut precedent).

Root cause (measured): the tree/package `LICENSE` carries
`Copyright (c) 2019 McJtyMods` as if it were RFToolsPower's text.
2019 McJtyMods is RFToolsBase's LICENSE; RFToolsPower's own LICENSE
(at jar commit `e44463cacddb85155839373b42d39bc705d618c0`, branch
`1.21_neo`) is `Copyright (c) 2018 ` (blank holder), 1057 B,
sha256 `83e4dd21429a91fb7cea67a476032a9641425e5355df2e0f589a738b6ec9fd2c`,
byte-identical on `master` and on `1.21_neo` head `407c002a…`.

## Steps

1. TDD red: add `tools/check-license.py` (tree + `.hmod` content assertions:
   both upstream blocks verbatim-contiguous, port line present, NOTICE cites
   URL+commit for each upstream and does not attribute 2019 to Power).
   Run it before the fix; expect exit 1 — log
   `../_shared/evidence/rftoolspower/repin-11cd443/license-red.log`.
   Also save fetched upstream texts + provenance log in the same dir.
2. Assemble `LICENSE` byte-exactly from the fetched files: Power 2018
   verbatim block, RFToolsBase 2019 verbatim block, then the port authors'
   2026 MIT block. Rewrite `LICENSE-NOTICE.md` attribution paragraphs
   (keep the accurate art/code provenance). Touch the README licence
   sentence to match. Re-run check → exit 0.
3. Recut: `ports/tools/repin-port.sh rftoolspower --bump patch`
   (print-diff, then apply) → manifest 0.1.14 → 0.1.15, pin
   `11cd4438…`; bump `Cargo.toml` to match; update harness pin refs
   (`tools/build-e2e-game.sh` PIN, harness-receiver `.in` manifest,
   `tools/gates.sh` fits builds). Prove `src/runtime.rs` sha unchanged.
4. Ladder through `build-slot.sh` (logs in `repin-11cd443/`):
   test, clippy, fmt, build x2 byte-identical, check, fits
   (`HORIZON_SDK_BASE=…/sdk/11cd443/channel`), verify-sdk-package,
   licence check against tree and the built `.hmod`.
5. In game: `launcher-game.sh build rftoolspower`, then
   `tools/build-e2e-game.sh` (two-mod set with the harness receiver at
   the new pin), then through `build-slot.sh e2e`:
   default full leg PASS/`EXIT:0`, `SELFTEST=dimcell-drop` FAIL/`EXIT:1`,
   `CONTROL=1` FAIL/`EXIT:1`. Headless: no screenshot, no visual claim.
6. Record in `notes.md` (fix section per file, changelog with no backslash
   escapes, `## Next slice` kept from gap list), run both acceptance
   gates (`check-slice.py rftoolspower --strict`,
   `check-e2e-logs.py rftoolspower --strict` plus the `-e2e` dir),
   write `var/migration/slice-rftoolspower-license.md`. No publishing.
