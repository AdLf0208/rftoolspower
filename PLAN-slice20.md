# Slice 20 plan — power monitor recipe, two-package (0.1.20)

Goal: craft `rftoolspower:power_monitor` from its carried pattern in a two-package game
(parent content copy as second `--dev-mod`, slice-18/19 route), assert result id/count and
exact consumption including `rftoolsbase:machine_base`; stone-centre (phase T pattern)
differential empty parsed; `SELFTEST=monitor-recipe` inverts; generator DO/DP and dimcell
DM/DN legs green in the same full run.

Tasks:
1. Gate first (log `monitor-recipe-gate.log`): jar recipe vs port JSON normalised compare
   (`" P "/"rAr"/" R "`, comparator 1, redstone 2, machine_base 1 centre, redstone_block 1
   -> `rftoolspower:power_monitor` x1); CURRENT parent package on disk censused per part
   (machine_base entries/text, vanilla parts, tag files; neighbour parts recorded as-is).
   Absent monitor part -> `blocked(parent-symbol: part)` pinned constants, keep 0.1.19.
2. TDD red: runtime tests for `monitor_recipe` / `monitor_recipe_crafts` (todo stubs),
   support test tying spec to carried JSON; red forwarded first (BUILD_LOCAL unset).
3. Minimal pure implementation in runtime.rs; bump 0.1.20 (horizon-mod.toml + Cargo.toml)
   only if gate landed.
4. e2e phases DQ (craft, exact consumption) / DR (stone differential, phase T pattern),
   called in the full run after DO/DP inside `dimensionalcell_phases`; `MONITORRECIPE_ONLY=1`
   focused (A-BS inline + DQ/DR, slice-19 focused form); selftest + control legs.
   Forwarded e2e attempt first (expect the exact slice-17/18/19 `set CTL=` EXIT:1),
   then scoped-local port-relative legs only.
5. Ladder: forwarded first per step (BUILD_LOCAL unset; fits does-not-forward attempt
   logged, campaign-relative local); canonical test/clippy/fmt scoped-local (remote sync
   excludes *.hmod -> stale PACKAGE); RERUN canonicals AFTER e2e legs (stale-sync trap,
   say which in report/notes); build x2 cmp, check, fits, verify-package, licence.
6. notes.md slice-20 section, monitor coverage row, changelog 0.1.20, Skills line,
   Next slice; both strict gates exit 0. No publishing (0.1.19 PR #1831 retained).
