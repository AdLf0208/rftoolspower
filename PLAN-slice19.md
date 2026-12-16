# Slice 19 plan — coal generator recipe, two-package (0.1.19)

Goal: craft `rftoolspower:coalgenerator` from its carried pattern in a two-package game
(parent content copy as second `--dev-mod`, slice-18 route), assert result id/count and
exact consumption; stone-centre differential empty; `SELFTEST=generator-recipe` inverts.

Tasks:
1. Gate (log): jar recipe vs port JSON normalised compare; parent package hits for
   `machine_frame` (present), `infused_enderpearl` / `#c:ender_pearls` / `#c:rods/blaze`
   (0 hits -> `blocked(symbol)` per part).
2. TDD: runtime tests for `generator_recipe` / `generator_recipe_crafts` + blocker
   constants, support test tying spec to carried JSON; red forwarded (todo stubs),
   then minimal pure implementation.
3. Bump 0.1.19 (horizon-mod.toml + Cargo.toml).
4. e2e phases DO (craft, exact consumption) / DP (stone differential), called in the
   full run after DM/DN; `GENERATORRECIPE_ONLY=1` focused; selftest inverts DO.
5. Ladder forwarded first per step (BUILD_LOCAL unset); scoped-local canonical
   test/clippy/fmt (remote sync excludes .hmod -> stale PACKAGE) and e2e legs after
   logged forwarded failure (`set CTL= …` EXIT:1) only.
6. notes.md slice-19 section, gap 7 coal row, coverage, changelog 0.1.19, Skills line,
   Next slice; both strict gates exit 0. No publishing.
