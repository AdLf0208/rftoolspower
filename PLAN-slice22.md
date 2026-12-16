# Slice 22 plan — advanced dimensional-cell recipe, two-package (0.1.22)

Goal: craft `rftoolspower:dimensionalcell_advanced` from its carried pattern
`R*R/*K*/R*R` in a two-package game (parent content copy as second `--dev-mod`,
slices 18-21 route), assert result id/count and exact consumption including
`rftoolsbase:infused_diamond` x4; DN's plain-diamond advanced pattern is the
parsed empty differential; `SELFTEST=dimcell-advanced` inverts naming the
observed id; DM/DN + DO/DP + DQ/DR + DS/DT and A-DL green in the same full run.

Tasks:
1. Gate first (log `dimcell-advanced-gate.log`): jar recipe vs port JSON normalised
   compare (`R*R/*K*/R*R`, `R` = minecraft:redstone_block 4 corners,
   `*` = rftoolsbase:infused_diamond 4 edge-mid, `K` = rftoolspower:dimensionalcell
   1 centre -> `rftoolspower:dimensionalcell_advanced` x1); CURRENT parent package
   on disk censused per part (infused_diamond entries/text, parent sha logged per
   leg; parent may recut mid-slice, log as-is). Absent in game ->
   `blocked(parent-symbol: infused_diamond)` pinned constants, keep 0.1.21.
   Blazing `blocked(#c:rods/blaze-absent)` stands.
2. TDD red: runtime tests for the advanced spec/craft rules (extend
   `dimcell_recipe`/`dimcell_recipe_crafts`, stub-fail first), support test tying
   spec to carried JSON; red forwarded first (BUILD_LOCAL unset).
3. Minimal pure implementation in runtime.rs (Advanced becomes Some; remove
   `DIM_CELL_ADVANCED_BLOCKER`); bump 0.1.22 (horizon-mod.toml + Cargo.toml) only
   if gate landed in game.
4. e2e phase DU (craft, exact consumption, in-game give-gate for infused_diamond
   and centre dimensionalcell), called in full run after DS/DT inside
   `dimensionalcell_phases`; `DIMCELLADVANCED_ONLY=1` focused; DN plain-diamond
   leg stays the differential; selftest + control legs. Forwarded e2e attempt
   first (expect slice-17..21 `set CTL=` EXIT:1), then scoped-local legs in
   slice-19 form (build-slot e2e campaign root, script never path-doubled).
5. Ladder: forwarded first per step (BUILD_LOCAL unset; fits does-not-forward
   attempt logged, campaign-relative local); canonical test/clippy/fmt scoped-local
   (remote sync excludes *.hmod -> stale PACKAGE); RERUN canonicals AFTER e2e legs
   (stale-sync trap, say which); build x2 cmp, check, fits, verify-package, licence.
6. notes.md slice-22 section, advanced coverage row, queue rows updated
   (cell1/energenic/blazing), changelog 0.1.22, Skills line, Next slice; both
   strict gates exit 0. No publishing (0.1.21 PR #1831 retained).
