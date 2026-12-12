# Licence notice — RFTools Power for Horizon

The code and content of this package are a clean-room rewrite of **RFTools Power 1.21-7.0.6**,
whose `neoforge.mods.toml` declares:

    license="MIT License https://github.com/McJtyMods/RFToolsPower/blob/1.21_neo/LICENCE"

Upstream's own licence file in that repository is `LICENSE` (the jar's URL spells it
`LICENCE`). At the commit the jar was built from — branch `1.21_neo`, commit
`e44463cacddb85155839373b42d39bc705d618c0` (2026-06-16) — that file reads
`Copyright (c) 2018 ` with the holder name blank, exactly as upstream ships it.
It is fetched from
<https://raw.githubusercontent.com/McJtyMods/RFToolsPower/e44463cacddb85155839373b42d39bc705d618c0/LICENSE>
(1057 bytes, SHA-256 `83e4dd21429a91fb7cea67a476032a9641425e5355df2e0f589a738b6ec9fd2c`;
byte-identical on `master` and on the `1.21_neo` head) and is preserved **verbatim** as
the first block of [`LICENSE`](LICENSE), under the heading that names it.

Correction (PR #1831 item 3): packages up to 0.1.14 carried
`Copyright (c) 2019 McJtyMods` as RFTools Power's licence text. That line is not
RFTools Power's — it is RFToolsBase's copyright line (next section). The 2018 block
above is now carried verbatim alongside it; the 2019 line is kept, but attributed to
the mod it belongs to.

## Art carried from a second MIT jar

`assets/rftoolspower/textures/block/base/{machineside,machinebottom,machinetop}.png` are the three
machine base textures the generator's own block model names. Upstream keeps them in
**RFToolsBase** (`rftoolsbase-1.21-6.0.11.jar`, SHA-256 `5195ba53…4b00`), which declares
`license="MIT License …/LICENCE"` in the same form. RFToolsBase's own `LICENSE` file is
`Copyright (c) 2019 McJtyMods` — fetched from
<https://raw.githubusercontent.com/McJtyMods/RFToolsBase/408846717a6a3b46943e3a8bbdfea4d020ceb94e/LICENSE>
(branch `1.21_neo` head `408846717a6a3b46943e3a8bbdfea4d020ceb94e`, 1066 bytes, SHA-256
`83f99731fc6b609f7ce3cbd0ecddc771e3dfce39485bd2af525ab15232f3eab5`, also byte-identical on
`master`) — and is preserved **verbatim** as the second block of [`LICENSE`](LICENSE).
They are copied into this package's namespace because a Horizon package must stand
alone (one `.hmod`, no second content package); the model is re-pointed to match. No other file in
this package comes from that jar.

Every other carried file — the blockstate, the two block models, the item model, the front texture,
the recipe, the loot table, the advancement and the lang lines — comes from the RFTools Power jar
itself.

## This port

The third block of [`LICENSE`](LICENSE) is this package's own MIT notice
(`Copyright (c) 2026 the Horizon port authors`). The three blocks together are the
licence this package is offered under: upstream RFTools Power 2018, upstream
RFToolsBase 2019 for its three textures, and the port authors 2026 for the rewrite.
`tools/check-license.py` pins all three blocks and this provenance; it runs against
both the tree and the delivered `.hmod`.

## Provenance of the code

`src/` was written from the mod's observed behaviour and its public repository (branch `1.21_neo`,
commit `e44463ca…`), as recorded in `FINDINGS.md`. No Java source was copied or translated, and no
jar was decompiled.
