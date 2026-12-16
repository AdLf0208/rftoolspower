# Slice 21 plan — ender monitor recipe, two-package (0.1.21)

Goal: craft `rftoolspower:ender_monitor` from its carried pattern in a two-package game
(parent content copy as second `--dev-mod`, slices 18-20 route), assert result id/count and
exact consumption including `rftoolsbase:machine_base` and the `#c:ender_pearls` member
`minecraft:ender_pearl`; stone-centre differential empty parsed; `SELFTEST=ender-monitor`
inverts naming observed id; DQ/DR monitor + DO/DP generator + DM/DN legs green in same full run.

Tasks:
1. Gate first (log `endermonitor-recipe-gate.log`): jar recipe vs port JSON normalised compare
   (`" o "/"rAr"/"TrT"`, `#c:ender_pearls` 1, redstone 3, machine_base 1 centre,
   redstone_torch 2 -> `rftoolspower:ender_monitor` x1); CURRENT parent package on disk censused
   per part (machine_base entries/text, `#c:ender_pearls` tag members); parent sha logged per leg.
   Absent part -> `blocked(parent-symbol: part)` pinned constants, keep 0.1.20. Blazing blocked stands.
2. TDD red: runtime tests for `ender_monitor_recipe` / `ender_monitor_recipe_crafts` (todo stubs),
   support test tying spec to carried JSON; red forwarded first (BUILD_LOCAL unset).
3. Minimal pure implementation in runtime.rs (replace stale `#c:ender_pearls-absent` blocker);
   bump 0.1.21 (horizon-mod.toml + Cargo.toml) only if gate landed.
4. e2e phases DS (craft, exact consumption) / DT (stone differential), called in full run after
   DQ/DR inside `dimensionalcell_phases`; `ENDERMONITORRECIPE_ONLY=1` focused; selftest + control legs.
   Forwarded e2e attempt first (expect slice-17/18/19/20 `set CTL=` EXIT:1),
   then scoped-local legs in slice-19 form (build-slot e2e campaign root, script never path-doubled).
5. Ladder: forwarded first per step (BUILD_LOCAL unset; fits does-not-forward attempt logged,
   campaign-relative local); canonical test/clippy/fmt scoped-local (remote sync excludes *.hmod ->
   stale PACKAGE); RERUN canonicals AFTER e2e legs (stale-sync trap, say which); build x2 cmp,
   check, fits, verify-package, licence.
6. notes.md slice-21 section, ender-monitor coverage row, changelog 0.1.21, Skills line,
   Next slice (advanced dimcell); both strict gates exit 0. No publishing (0.1.20 PR #1831 retained).
