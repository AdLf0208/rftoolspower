#!/usr/bin/env bash
# In-game check for RFTools Power slice 1 — the coal generator.
#
# Upstream's `CoalGeneratorTileEntity` (1.21-7.0.6) burns one coal for 600 ticks at 60 FE a
# tick (a coal block nine times as long) into a 500,000 FE buffer, lights its front while it
# burns, takes fuel from an input slot and gives its store out through the energy capability.
# This leg proves those rules in a real game and nothing else.
#
# Mod commands are typed with `ctl chat "/cmd"`: the chat path reaches the dispatcher the SDK's
# `register_commands`/`run_mod_command` register into.
#
# The End, in the void at x=300 (an empty level: no ambient item entities, no terrain in the
# way). The arena floor is y=100; machines stand at y=101.
#
# GAME must be a game built with THIS package (flat SDK `.hmod`, mod API 0.2):
#   ports/tools/launcher-game.sh build rftoolspower
#   eval "$(ports/tools/launcher-game.sh env rftoolspower)"
#   bash ports/rftoolspower/tools/e2e.sh
#
# Phases:
#  A  a generator placed from its item is empty: 0/500,000 FE, burning 0/0, lit false, and the
#     block's own `lit` state is false
#  B  a right click with one coal puts it in the fuel slot, spends it from the hand, starts a
#     600-tick burn and lights the block (`lit=true`)
#  C  while it burns, FE rises by exactly 60 a tick: over N ticks `Δenergy == 60 * Δburn`
#  D  the burn runs out: burning 0/0, the block is dark again, and FE stops rising (the
#     differential: no fuel, no FE)
#  E  a non-fuel (stone) is refused: the slot stays empty, the hand keeps the stone
#  F  charcoal is fuel: a 600-tick burn
#  G  a coal block is one item and a 5,400-tick burn
#  H  the buffer clamps at 500,000 FE, and a full generator still burns
#  I  a hopper over the generator feeds its slot (the container declaration)
#  J  the store survives save + quit + relaunch
#  K  a broken generator's item carries the store, and placing it restores it; a doctored
#     +999,999 FE item is clamped to the capacity
#  L  an unknown item id is refused (the block is `rftoolspower:coalgenerator`, nothing else)
#  M  the carried recipe cannot be crafted in this build: its centre cell names
#     `rftoolsbase:machine_frame`, and the same pattern with any other block crafts nothing
#     (upstream's recipe, blocked on the parent — the `rftoolsstorage` precedent)
#  N  a monitor placed with its read side against a 250,000 FE generator shows level 3 and no
#     alarm; a redstone lamp on its display side stays dark
#  O  the same against an empty generator: level 1, no alarm, lamp dark (the differential)
#  P  the same against `minecraft:stone`: level 0, "not an energy block"
#  Q  the alarm band: 40..60 at 50 % lights the lamp, 90..100 puts it out
#  R  the generator pushes its store into an adjacent energy block (the harness receiver): the
#     receiver ends full and the generator empty, and the monitor facing the receiver reads 5
#  S  a monitor item's `block_entity_data` band is restored when it is placed
#  T  the monitor's carried recipe needs `rftoolsbase:machine_base`; without it, nothing crafts
#  U  a fresh cell1 is empty, one cell in its network, and its six faces are NONE
#  V  that fresh cell refuses the generator's push (the differential for W)
#  W  with its west face INPUT it takes exactly 250 FE a tick (tier1MaxRFPerTick) and the
#     generator's store falls by the same amount
#  X  a second cell1 beside it shares one network (stored and capacity), while a cell with a gap
#     does not
#  Y  a cell2 beside a cell1 joins the same network (upstream gates the network on adjacency, not
#     on tier) and a cell2 with a gap does not
#  Z  an OUTPUT face pushes the network's 250 a tick into a neighbour (the harness receiver)
#  AA the cell's store and its face modes survive save + relaunch
#  AB a broken cell carries its own store on its item and placing it gives it back
#  AC the power core crafts and is consumed; cell1's recipe crafts nothing without the parent's
#     machine frame
#  AD the `side` command's refusals are parsed replies, not the command's (always 0) status
#  AE a generator, a destination three blocks away and the injector that feeds the link all place
#     and read back; the link is 2 ticks ((int)(3/3)+1) and both generators start empty
#  AF a pearl fired inside the destination's 1..15 charging window pays rfPerHit[mode] x 2, and
#     the store is exactly what the generator gained minus what holding spent
#  AG the same shot with the destination left idle: the pearl is lost and nothing is paid (the
#     differential for AF)
#  AH a generator with no injector charges through the window and stays at 0 FE
#  AI the generator pushes its store into a neighbour and keeps exactly its 2,000 FE reserve
#  AJ a broken endergenic carries its store (and only its store) on its item
#  AK both carried recipes need the parent's machine frame, so neither crafts here
#  AL the enderlink command's refusals are parsed replies (a stone, a 5-tick link, no generator)
#  AM the store and the link survive save + relaunch
#  FD a comparator beside the coal generator reads 0 at 0, 250,000 and 500,000 FE, a stone
#     neighbour reads 0, and a redstone-block neighbour reads 15 (the control): the artefact has
#     no comparator rule over the generator's buffer, so the absence is measured, not assumed
#  FE a broken generator's item carries its charge slot (a full cell, whole payload) and its
#     infusion carrier (infused 128) beside the store; placing it back restores both slots and
#     the store; empty slots carry neither key, and a doctored unknown-id payload restores nothing
#  FF the coal generator's GUI opens on a right click with its three container slots and its
#     energy bar drawn from the menu's short data slots (a 250,000 FE store displays 249,984),
#     a coal clicked onto the fuel slot stacks there, and a stone is refused by its menu rule
#  FG the power monitor's GUI opens with its two band sliders, the screen's data slots carrying
#     the level and the band; a click on the maximum track at 60 % writes 60 to the server band,
#     a click on the minimum track at 20 % writes 20, a click between the rows changes nothing
#     (the differential), and a click at the maximum track's edge writes 100
#  FH the dimensional cell's GUI opens with its three container slots and its energy bar (500
#     per mille at 125,000 of 250,000 FE), the None/In/Out buttons set all six faces on the
#     server (read back by `dimcell`), a click between them changes nothing, Stats clears the
#     seeded counters, the bar falls to 0 as the charge slot drains the pool, and a card in the
#     link slot binds the cell while a stone is refused
#  FI the blazing generator's GUI opens with its four rod slots, its energy bar and its four rate
#     labels: two rods with different ceilings (60 and 10) read back as the `blazing` readout's
#     (int) rft values in the menu's data slots, the bar follows the store in its 32-FE units,
#     and a click on the bar (no control) changes nothing
#  FJ the blazing agitator's GUI opens with its eighteen slots, its energy bar, its nine lock
#     toggles and its redstone widget: lock00 toggles box slot 0's lock on the server (readout and
#     menu data agree), a click between two toggles changes nothing, the redstone widget cycles
#     ignored/off/on and the mode gates the tick (Off + powered holds the store, On spends 10 a
#     tick), a rod goes into menu slot 300 while a stone is refused, and the bar follows the store
#  FK the blazing infuser's GUI opens with its three slots and its energy bar: a stone is refused
#     by all three slots, a rod goes into menu slot 300 and one nether star into 302 raises the
#     `infuser` quality by exactly 1,125 on the one run it allows, and the bar's 32-FE data are
#     sandwiched between two `infuser` reads of the falling store
#  FL the endergenic's GUI opens with its energy bar and the four 5-second statistics: the Gain/
#     Lost/Launched/Chances lines read the same window the `endergenic` readout names (a landed
#     pearl pays, the failed hold drops it), a click on a statistics line changes nothing (the
#     differential) while the carrier slot refuses a stone and takes a carrier, and the source's
#     own window shows the one pearl it launched and the one charge it started
#  FQ the coal generator's GUI redstone widget at (154,46,16,16): a press cycles the saved mode
#     Ignored -> Off (read back by `redstone-mode <pos> status` and the menu's third data slot),
#     a powered generator in Off holds lit=false with 0 burn and 0 store, a second press Off ->
#     On burns again (ΔE = 60 × Δburn, lit true), and a click between the widgets changes nothing
#
#  AN an ender monitor placed on a generator's side reads the default `lost` mode, and the
#     `endermonitor` command sets each of the three modes (arrived on the destination, lost and a
#     mis-facing one beside it, fired on the source); a broken monitor's item carries its mode and
#     placing it restores it
#  AO one pearl fired across the link pulses the destination's `arrived` monitor for exactly one
#     tick (a per-tick sample of its `lit` state and of the lamp on its display face) and the
#     source's `fired` monitor; the `lost` and the mis-facing monitors never pulse
#  AP the differential: the same shot with that monitor's mode set to `lost` does not pulse it,
#     while the shot still lands and is recorded as an arrival (an attempt where upstream's random
#     pearl discard fired the lost monitor is named and retried; the arrival itself must not)
#  AQ a pearl that lands while the destination is idle pulses the `arrived` monitor (upstream
#     fires it before the miss) and the `lost` monitor, and the generator records the loss
#  AR the `endermonitor` command's refusals are parsed replies, and a refused mode changes nothing
#  AS the ender monitor's carried recipe needs `rftoolsbase:machine_base`, so it crafts nothing here
#
#  AX a blazing generator placed from its item is empty (no rod, no rate, working false), and a rod
#     given with the mod's own `rftoolspower:blazing_rod_data` component keeps it: the game reads it
#     back and the click puts the rod in slot 0 with a 60 FE a tick ceiling and 400 ticks to burn
#  AY the slot's rate climbs the artefact's curve: one 1/150th of the gap to the ceiling plus 0.01 a
#     tick, folded in single precision over the window the two replies name
#  AZ at the ceiling the store rises by exactly 60 FE per game tick, and it takes the ramp ~556
#     ticks to get there (the 400-tick rod never does — asserted, not assumed)
#  BA the rod is spent at its 400th tick: the slot empties, the rate decays a 30th of the gap a
#     tick, `working` falls and the store stops (the differential for AZ)
#  BB a doctored 999,995 FE generator clamps at 1,000,000 while its rod burns
#  BC the generator pushes its store into a neighbour with no reserve: 100,000 FE in, 100,000 out
#  BD the store, the rates and the rods survive save + relaunch
#  BE a stone is refused as a rod, the `blazing` refusal parses, and the carried recipe needs the
#     parent's machine frame and the absent `#c:rods/blaze` tag, so it crafts nothing here
#
#  BF an agitator placed with a store reads empty (nine slots, nine locks off) and three clicks fill
#     slots 0..2 with the rod's own `blazing_rod_data` (time 600)
#  BG three rods in a row agitate exactly as the adjacency algorithm folds them: quality and duration
#     climb by adjacency^2 (0.5176/0.5523/0.5176 a tick at the artefact's 0.2275/0.235 factors, not
#     a factor of 1), the clocks run down, and the 50,000 buffer spends exactly 10 FE a tick
#  BH a rod alone rises 0.484 a tick (its factor is 0.22); SELFTEST_AGITATOR=1 asserts the brief's
#     10 a tick and fails
#  BI a finished rod moves to the first free output slot, and a locked slot keeps its rod
#  BJ a vanilla blaze rod becomes a blazing rod; a rod already infused (steps 10) is refused and
#     stays in the server's inventory
#  BK the buffer takes exactly 100 FE a tick from a neighbour (the insert cap) and spends 10
#  BL a finished rod's component reaches the output box and a hopper under it pulls the rod out
#  BM the store, the locks and the rods survive save + relaunch
#  BN the agitator's refusals parse, a stone is refused as a rod, and the carried recipe needs the
#     parent's machine frame and the absent `#c:rods/blaze` tag
#
#  BO a rod in an energised infuser with no catalyst does not move: over a window the counter wraps
#     but steps, quality, duration and the store are unchanged (the differential for BP)
#  BP one nether star infuses exactly once — steps 64 -> 63, quality 60,000 -> 61,125, duration
#     20 -> 20.375, the store -10 and the catalyst consumed — and the two replies' counters and
#     ticks close an 11-tick period (the field is 10, the period 11)
#  BQ redstone raises quality by 375 (+40 %) and leaves duration alone: the per-catalyst differential
#  BR a hopper feeding nether stars runs the machine over a window where a 10-tick period would
#     predict a different count: the runs equal floor((dt + 10 - counter0)/11), each costs one star
#     and 10 FE, and the quality/duration fold is the single-precision per-run percentage
#  BS the infuser's refusals parse, a stone is refused as neither rod nor catalyst, and the carried
#     recipe needs the parent's dimensional shard and machine frame
#
#  BT a cell3 placed from its item with 5,000 FE reads tier=3, 5,000/20,000,000 locally and in its
#     own one-cell network (the capacity from the jar's PowerCellConfig.class)
#  BU a cell1 beside it sums the capacities to 20,500,000 over two cells; a cell3 with one air block
#     of gap reads only its own 20,000,000 (the tier-sum differential)
#  BV a lone cell3's east OUTPUT face pushes exactly 4,000 FE a tick (tier3MaxRFPerTick) into the
#     harness receiver; both replies' own t= close the rate and at rest the two stores still add up
#  BW with one extra cell in the network the same face moves 5,000 a tick: the 25 % per extra cell
#  BX the carried core3 recipe crafts nothing without the parent's dimensional shard, the core3 item
#     is carried, and a fourth-tier id is refused
#
#  BY a powercell item in the generator's charge slot gains exactly 1,000 FE a tick (upstream's
#     CHARGEITEMPERTICK), read from the item's own energy component through the two info replies'
#     t= values; the generator's store falls by exactly the same amount (it is never fed by the slot)
#  BZ a stone in the charge slot is refused: the slot stays empty, the stone stays in the inventory
#     server-side, and nothing is placed against the generator
#
#  CA an infusion carrier (an existing carried item with this port's own int component) in the third
#     slot raises the burn to 600 + (int)(600 * factor / 2) = 750 and the rate to 60 + 30 = 90 FE a
#     tick, proved from two info replies' own t=/energy=/burn= values (ΔE == 90 × Δburn)
#  CB the un-infused generator gives 60 × Δburn and a 600-tick burn (the differential), and a stone
#     in the infusion slot is refused and stays in the server's inventory
#  CC the endergenic accepts the typed infusion component in its own slot: the readout names the
#     carrier and reads infused=256 / factor=1.000 (the carrier gate — no chat-command shortcut)
#  CD a mode-1 pearl pays rfPerHit[mode] × 2 × (factor+2)/2 = 300 at full infusion (not the prose's
#     600), and a held pearl spends (long)(500 × (3-factor)/3) = 333 a tick, both from two replies'
#     own t=/spent= values; the un-infused 200/500 are the counterfactual
#  CE a stone in the endergenic's infusion slot is refused, kept server-side and not placed
#
#  DA the carrier gate: a powercell_card's typed rftoolspower:powercard_data={id:7} round-trips in
#     the hand and binds a fresh simple cell to channel 7 (never set by chat command)
#  DB two simple cells four blocks apart, linked by the same card id, read one 0/500,000 pool
#     (n=2) at both ends; an unlinked same-tier cell stays 0/250,000 (the differential)
#  DC a generator's 2,000 FE-a-tick push into cell A's INPUT face raises cell B by exactly the
#     artefact's 1,250 FE a side a tick over two replies' own t= values
#  DD an OUTPUT face pushes the shared pool into a harness receiver at the same 1,250 a tick
#  DE the card's plain vanilla recipe crafts and consumes; the three cell recipes with a stone
#     where the parent's machine frame belongs craft nothing (DM crafts them with the frame)
#  DF a broken linked cell's item carries its store and channel and restores the pool; DG a
#     doctored store clamps to the tier; DH a fresh unlinked cell's drop carries no payload
#  DI a powercell item in the dimensional cell's charge slot (slot 2) gains exactly 30,000 FE a
#     tick (powercellChargePerTick) out of the card-linked pool, measured over a frozen two-tick
#     step between two dimcell replies' own t= values; at rest the item holds the whole seed
#  DJ a stone is refused in the charge slot: kept server-side, store unchanged, nothing placed
#  DK a blank card clicked into the copy slot (slot 1) of a net=23 cell reads back net=23 off
#     its own component (onUpdateSlot(1) writes getNetworkId()); the copied card comes back out
#     through a hopper under the cell and links a fresh cell into the same 50,000 FE pool
#  DL a stone is refused in the copy slot: kept server-side, cell stays unlinked, nothing placed
#  DM two-package craft: with rftoolsbase's content loaded as a second --dev-mod, the simple
#     cell recipe (RdR/qFq/RdR, frame centre) crafts 1x dimensionalcell_simple and consumes
#     exactly 4 redstone blocks, 2 diamonds, 2 quartz and 1 frame; the normal recipe likewise
#  DN the stone-centre differential crafts nothing, and the advanced pattern with a plain
#     diamond where rftoolsbase:infused_diamond belongs crafts nothing too (DU's differential)
#  DO two-package craft: with rftoolsbase's content loaded as a second --dev-mod, the coal
#     generator recipe (cTc/cFc/cTc, frame centre) crafts 1x rftoolspower:coalgenerator
#     from exactly 6 coals, 2 redstone torches and 1 frame
#  DP the stone-centre differential crafts nothing (phase M's pattern, parsed empty)
#  DQ two-package craft: with rftoolsbase's content loaded as a second --dev-mod, the power
#     monitor recipe (" P "/"rAr"/" R ", machine_base centre) crafts 1x
#     rftoolspower:power_monitor from exactly 1 comparator, 2 redstone, 1 machine base and
#     1 redstone block
#  DR the stone-centre differential crafts nothing (phase T's pattern, parsed empty)
#  DS two-package craft: with rftoolsbase's content loaded as a second --dev-mod, the ender
#     monitor recipe (" o "/"rAr"/"TrT", machine_base centre, #c:ender_pearls) crafts 1x
#     rftoolspower:ender_monitor from exactly 1 ender pearl, 3 redstone, 1 machine base and
#     2 redstone torches
#  DT the stone-centre differential crafts nothing (parsed empty)
#  DU two-package craft: with rftoolsbase's content loaded as a second --dev-mod, the
#     advanced dimensional-cell recipe (R*R/*K*/R*R, infused_diamond edge-mid cells,
#     normal-cell centre) crafts 1x rftoolspower:dimensionalcell_advanced from exactly
#     4 redstone blocks, 4 rftoolsbase:infused_diamond and 1 rftoolspower:dimensionalcell;
#     DN's plain-diamond pattern is the parsed empty differential
#  DV two-package craft: with rftoolsbase's content loaded as a second --dev-mod, the
#     cell1 recipe (rKr/KFK/rKr, machine_frame centre, own power_core1 edge-mid cells)
#     crafts 1x rftoolspower:cell1 from exactly 4 redstone, 4 rftoolspower:power_core1
#     and 1 rftoolsbase:machine_frame; AC's stone-centre pattern is the parsed empty
#     differential
#  DW two-package craft: with rftoolsbase's content loaded as a second --dev-mod, the
#     endergenic recipe ("dod"/"ZFZ"/"dod", machine_frame centre, infused_enderpearl
#     edge-mid cells, #c:ender_pearls top/bottom) crafts 1x rftoolspower:endergenic
#     from exactly 4 diamonds, 2 ender pearls, 2 rftoolsbase:infused_enderpearl and
#     1 rftoolsbase:machine_frame; AK's stone-centre pattern is the parsed empty
#     differential. The pearl injector's recipe stays blocked(#c:chests-absent).
#
# SELFTEST=dimensionalcell inverts DB/DC (it asserts the normal tier's 1,000,000 capacity and
# 5,000 FE a tick on the simple pair) and exits 1;
# SELFTEST=factor inverts CA (it asserts the un-infused 60 FE a tick on the infused machine) and
# exits non-zero;
# SELFTEST=charge inverts BY (it asserts 2,000 FE a tick) and exits non-zero;
# SELFTEST=cell3 inverts BT (it asserts the tier-2 capacity) and exits non-zero;
# SELFTEST=1 inverts phase V (the cell's NONE face must have taken the generator's FE) and exits
# non-zero, proving the face-mode assertion can fail; SELFTEST_MONITOR=1 keeps slice 2's inversion
# of O; SELFTEST_GENERATOR=1 keeps slice 1's inversion of C; SELFTEST_ENDER=1 inverts AF;
# SELFTEST_ENDERMON=1 inverts AO (the monitor must not have lit);
# SELFTEST_POWERLEVEL=1 inverts the power level's 5 (it asserts the brief's mistaken 4);
# SELFTEST_BLAZING=1 asserts a rod at its ceiling makes no FE (AZ inverted) and exits non-zero;
# SELFTEST_AGITATOR=1 asserts a rod alone rises the brief's 10 a tick (BH inverted) and exits 1;
# SELFTEST_INFUSER=1 asserts the brief's old 10-tick infuser period (BR inverted) and exits 1;
# SELFTEST=dimcell-charge inverts DI (it asserts 1,000 FE a tick on the dimensional cell's charge
# slot, whose artefact rate is 30,000); SELFTEST=dimcell-copy inverts DK (it asserts the copied
# card stayed blank at net=-1, whose artefact write is the cell's channel 23);
# SELFTEST=dimcell-recipes inverts DM (it asserts the normal cell's id where the simple cell
# crafted) and exits 1; DIMRECIPES_ONLY=1 runs DM/DN alone;
# SELFTEST=generator-recipe inverts DO (it asserts a dimensionalcell_simple id where the
# coalgenerator crafted) and exits 1; GENERATORRECIPE_ONLY=1 runs DO/DP alone;
# SELFTEST=monitor-recipe inverts DQ (it asserts a coalgenerator id where the power monitor
# crafted) and exits 1; MONITORRECIPE_ONLY=1 runs DQ/DR alone;
# SELFTEST=ender-monitor inverts DS (it asserts a power_monitor id where the ender monitor
# crafted) and exits 1; ENDERMONITORRECIPE_ONLY=1 runs DS/DT alone;
# SELFTEST=dimcell-advanced inverts DU (it asserts a dimensionalcell id where the
# advanced cell crafted) and exits 1; DIMCELLADVANCED_ONLY=1 runs DU alone;
# SELFTEST=cell1-recipe inverts DV (it asserts a cell2 id where the cell1 crafted)
# and exits 1; CELL1RECIPE_ONLY=1 runs DV alone;
# SELFTEST=endergenic-recipe inverts DW (it asserts a pearl_injector id where the
# endergenic crafted) and exits 1; ENDERGENICRECIPE_ONLY=1 runs DW alone;
# SELFTEST=powerlevel-recipe inverts DX (it asserts a power_monitor id where the
# power level crafted) and exits 1; POWERLEVELRECIPE_ONLY=1 runs DX alone;
# SELFTEST=powercore2-recipe inverts DY (it asserts a power_core1 id where the
# power core 2 crafted) and exits 1; POWERCORE2RECIPE_ONLY=1 runs DY alone;
# SELFTEST=cell2-recipe inverts DZ (it asserts a copied energy of 424242 where
# the seeded 12345 copied) and exits 1; CELL2RECIPE_ONLY=1 runs DZ alone;
# SELFTEST=cell3-recipe inverts EA (it asserts a copied energy of 424242 where
# the seeded 23456 copied) and exits 1; CELL3RECIPE_ONLY=1 runs EA alone;
# SELFTEST=fuel-payload inverts FB (it asserts a carried fuel_count of 7 where
# the slot held 1 coal) and exits 1; FUELPAYLOAD_ONLY=1 runs FB alone;
# SELFTEST=item-payload inverts FE (it asserts a carried charge_count of 7 where
# the charge slot held one cell) and exits 1; ITEMPAYLOAD_ONLY=1 runs FE alone;
# SELFTEST=redstone-mode inverts FC (it asserts the burn falls while an off-mode
# generator is powered, where the artefact refuses to burn) and exits 1;
# REDSTONEMODE_ONLY=1 runs FC alone;
# SELFTEST=comparator inverts FD (it asserts the 250,000 FE generator's comparator reads 7,
# where the artefact answers no comparator rule at all) and exits 1; COMPARATOR_ONLY=1 runs FD
# alone;
# SELFTEST=enderfactor inverts CC/CD (the un-infused 200 gain / 500 hold on an infused generator)
# and exits 1. CC checks the carrier gate first: a typed component in the endergenic's own slot.
# CONTROL=1 runs phase A on the Nightly WITHOUT this package (CONTROL_GAME, exported by
# launcher-game.sh): the generator item does not exist, so A fails and the log says why.
set -Eeuo pipefail
export LC_ALL=C

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
TMP=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$TMP/rftoolspower-e2e.sock}
SELFTEST=${SELFTEST:-0}
# `SELFTEST=charge` is the charge-rate inversion: it asserts 2,000 FE a tick in phase BY and exits 1.
# `SELFTEST=cell3` is the tier-3 inversion: it asserts the tier-2 capacity in phase BT and exits 1.
# Keep the older numeric SELFTEST=1 (phase V) working alongside them.
SELFTEST_CHARGE=0
if [ "$SELFTEST" = charge ]; then
    SELFTEST_CHARGE=1
    SELFTEST=0
fi
# `SELFTEST=factor` is the infusion inversion: it asserts the un-infused 60 FE a tick in CA and
# exits 1. It runs only CA/CB, so an older phase cannot flake before the inversion is reached.
SELFTEST_FACTOR=0
if [ "$SELFTEST" = factor ]; then
    SELFTEST_FACTOR=1
    SELFTEST=0
fi
SELFTEST_CELL3=0
if [ "$SELFTEST" = cell3 ]; then
    SELFTEST_CELL3=1
    SELFTEST=0
fi
SELFTEST_MONITOR=${SELFTEST_MONITOR:-0}
SELFTEST_ENDERMON=${SELFTEST_ENDERMON:-0}
SELFTEST_POWERLEVEL=${SELFTEST_POWERLEVEL:-0}
SELFTEST_BLAZING=${SELFTEST_BLAZING:-0}
SELFTEST_AGITATOR=${SELFTEST_AGITATOR:-0}
SELFTEST_INFUSER=${SELFTEST_INFUSER:-0}
# `SELFTEST=enderfactor` inverts CC/CD: it asserts the un-infused 200 gain / 500 hold on the
# infused generator and exits 1, so both artefact assertions can fail.
SELFTEST_ENDERFACTOR=0
if [ "$SELFTEST" = enderfactor ]; then
    SELFTEST_ENDERFACTOR=1
    SELFTEST=0
fi
# `SELFTEST=dimensionalcell` inverts BU/BV/BW: it asserts the normal tier's 1,000,000 capacity
# and 5,000 per-side rate on a pair of linked *simple* cells (250,000 and 1,250) and exits 1.
SELFTEST_DIM=0
if [ "$SELFTEST" = dimensionalcell ]; then
    SELFTEST_DIM=1
    SELFTEST=0
fi
# `SELFTEST=dimcell-drop` inverts DF: it asserts a broken linked cell's dropped item carries an
# un-clamped store and no channel, and exits 1, so the artefact's payload/restore assertion can fail.
SELFTEST_DIMDROP=0
if [ "$SELFTEST" = dimcell-drop ]; then
    SELFTEST_DIMDROP=1
    SELFTEST=0
fi
# `SELFTEST=dimcell-charge` inverts DI: it asserts the generator's 1,000 FE a tick charge rate on
# the dimensional cell (30,000 a tick upstream, `powercellChargePerTick`), and exits 1.
SELFTEST_DIMCHARGE=0
if [ "$SELFTEST" = dimcell-charge ]; then
    SELFTEST_DIMCHARGE=1
    SELFTEST=0
fi
# `SELFTEST=dimcell-copy` inverts DK: it asserts the copied card stayed blank (net=-1) on the
# dimensional cell (onUpdateSlot(1) writes the cell's channel, 23), and exits 1.
SELFTEST_DIMCOPY=0
if [ "$SELFTEST" = dimcell-copy ]; then
    SELFTEST_DIMCOPY=1
    SELFTEST=0
fi
# `SELFTEST=dimcell-recipes` inverts DM: it asserts the normal tier's id where
# `dimensionalcell_simple` crafted, and exits 1.
SELFTEST_DIMRECIPES=0
if [ "$SELFTEST" = dimcell-recipes ]; then
    SELFTEST_DIMRECIPES=1
    SELFTEST=0
fi
# `SELFTEST=generator-recipe` inverts DO: it asserts a dimensionalcell_simple id where
# `rftoolspower:coalgenerator` crafted, and exits 1.
SELFTEST_GENERATORRECIPE=0
if [ "$SELFTEST" = generator-recipe ]; then
    SELFTEST_GENERATORRECIPE=1
    SELFTEST=0
fi
# `SELFTEST=monitor-recipe` inverts DQ: it asserts a coalgenerator id where
# `rftoolspower:power_monitor` crafted, and exits 1.
SELFTEST_MONITORRECIPE=0
if [ "$SELFTEST" = monitor-recipe ]; then
    SELFTEST_MONITORRECIPE=1
    SELFTEST=0
fi
# `SELFTEST=ender-monitor` inverts DS: it asserts a power_monitor id where
# `rftoolspower:ender_monitor` crafted, and exits 1.
SELFTEST_ENDERMONITORRECIPE=0
if [ "$SELFTEST" = ender-monitor ]; then
    SELFTEST_ENDERMONITORRECIPE=1
    SELFTEST=0
fi
# `SELFTEST=dimcell-advanced` inverts DU: it asserts a dimensionalcell id where
# `rftoolspower:dimensionalcell_advanced` crafted, and exits 1.
SELFTEST_DIMCELLADVANCED=0
if [ "$SELFTEST" = dimcell-advanced ]; then
    SELFTEST_DIMCELLADVANCED=1
    SELFTEST=0
fi
# `SELFTEST=cell1-recipe` inverts DV: it asserts a cell2 id where
# `rftoolspower:cell1` crafted, and exits 1.
SELFTEST_CELL1RECIPE=0
if [ "$SELFTEST" = cell1-recipe ]; then
    SELFTEST_CELL1RECIPE=1
    SELFTEST=0
fi
# `SELFTEST=endergenic-recipe` inverts DW: it asserts a pearl_injector id where
# `rftoolspower:endergenic` crafted, and exits 1.
SELFTEST_ENDERGENICRECIPE=0
if [ "$SELFTEST" = endergenic-recipe ]; then
    SELFTEST_ENDERGENICRECIPE=1
    SELFTEST=0
fi
# `SELFTEST=powerlevel-recipe` inverts DX: it asserts a power_monitor id where
# `rftoolspower:power_level` crafted, and exits 1.
SELFTEST_POWERLEVELRECIPE=0
if [ "$SELFTEST" = powerlevel-recipe ]; then
    SELFTEST_POWERLEVELRECIPE=1
    SELFTEST=0
fi
# `SELFTEST=powercore2-recipe` inverts DY: it asserts a power_core1 id where
# `rftoolspower:power_core2` crafted, and exits 1.
SELFTEST_POWERCORE2RECIPE=0
if [ "$SELFTEST" = powercore2-recipe ]; then
    SELFTEST_POWERCORE2RECIPE=1
    SELFTEST=0
fi
# `SELFTEST=cell2-recipe` inverts DZ: it asserts a copied energy of 424242
# where the seeded centre energy (12345) copied, and exits 1.
SELFTEST_CELL2RECIPE=0
if [ "$SELFTEST" = cell2-recipe ]; then
    SELFTEST_CELL2RECIPE=1
    SELFTEST=0
fi
# `SELFTEST=cell3-recipe` inverts EA: it asserts a copied energy of 424242
# where the seeded centre energy (23456) copied, and exits 1.
SELFTEST_CELL3RECIPE=0
if [ "$SELFTEST" = cell3-recipe ]; then
    SELFTEST_CELL3RECIPE=1
    SELFTEST=0
fi
# `SELFTEST=fuel-payload` inverts FB: it asserts a carried fuel_count of 7
# where the slot held 1 coal, and exits 1.
SELFTEST_FUELPAYLOAD=0
if [ "$SELFTEST" = fuel-payload ]; then
    SELFTEST_FUELPAYLOAD=1
    SELFTEST=0
fi
# `SELFTEST=item-payload` inverts FE: it asserts a carried charge_count of 7
# where the charge slot held one cell, and exits 1.
SELFTEST_ITEMPAYLOAD=0
if [ "$SELFTEST" = item-payload ]; then
    SELFTEST_ITEMPAYLOAD=1
    SELFTEST=0
fi
# `SELFTEST=redstone-mode` inverts FC: it asserts the burn falls while an
# off-mode generator is powered, and exits 1.
SELFTEST_REDSTONEMODE=0
if [ "$SELFTEST" = redstone-mode ]; then
    SELFTEST_REDSTONEMODE=1
    SELFTEST=0
fi
# `SELFTEST=comparator` inverts FD: it asserts the 250,000 FE generator's comparator reads 7,
# where the artefact answers no comparator rule at all, and exits 1.
SELFTEST_COMPARATOR=0
if [ "$SELFTEST" = comparator ]; then
    SELFTEST_COMPARATOR=1
    SELFTEST=0
fi
# `SELFTEST=generator-gui` inverts FF: it asserts the energy bar displays 7 FE where a
# 250,000 FE store displays (250,000/32)*32 = 249,984, and exits 1.
SELFTEST_GENERATORGUI=0
if [ "$SELFTEST" = generator-gui ]; then
    SELFTEST_GENERATORGUI=1
    SELFTEST=0
fi
# `SELFTEST=monitor-gui` inverts FG: it asserts the maximum slider displays 7 % where the
# 100 % edge click set 100, and exits 1.
SELFTEST_MONITORGUI=0
if [ "$SELFTEST" = monitor-gui ]; then
    SELFTEST_MONITORGUI=1
    SELFTEST=0
fi
# `SELFTEST=dimcell-gui` inverts FH: it asserts the dimensional cell's energy bar displays 7
# per-mille where the drained cell displays 0, and exits 1.
SELFTEST_DIMCELLGUI=0
if [ "$SELFTEST" = dimcell-gui ]; then
    SELFTEST_DIMCELLGUI=1
    SELFTEST=0
fi
# `SELFTEST=blazing-gui` inverts FI: it asserts the blazing generator's gen0 label reads one more
# than the `blazing` readout's `(int) rft` at the slot's ceiling, and exits 1.
SELFTEST_BLAZINGGUI=0
if [ "$SELFTEST" = blazing-gui ]; then
    SELFTEST_BLAZINGGUI=1
    SELFTEST=0
fi
# `SELFTEST=blazing-redstone` inverts FI's redstone window: it asserts the burn falls while an
# off-mode blazing generator is powered, and exits 1.
SELFTEST_BLAZINGREDSTONE=0
if [ "$SELFTEST" = blazing-redstone ]; then
    SELFTEST_BLAZINGREDSTONE=1
    SELFTEST=0
fi
# `SELFTEST=blazing-rodswap` inverts FN: it asserts the swapped slot's label reads one more
# than the `blazing` readout's `(int) rft` at its ceiling, and exits 1.
SELFTEST_BLAZINGRODSWAP=0
if [ "$SELFTEST" = blazing-rodswap ]; then
    SELFTEST_BLAZINGRODSWAP=1
    SELFTEST=0
fi
# `SELFTEST=blazing-infusable` inverts FO: it asserts the infused generator's label reads one
# more than its ceiling, and exits 1.
SELFTEST_BLAZINGINFUSABLE=0
if [ "$SELFTEST" = blazing-infusable ]; then
    SELFTEST_BLAZINGINFUSABLE=1
    SELFTEST=0
fi
# `SELFTEST=agitator-infusable` inverts FP: it asserts the infused rod gains the same as the
# plain one, and exits 1.
SELFTEST_AGITATORINFUSABLE=0
if [ "$SELFTEST" = agitator-infusable ]; then
    SELFTEST_AGITATORINFUSABLE=1
    SELFTEST=0
fi
# `SELFTEST=agitator-gui` inverts FJ: it asserts lock00 reads 1 after it was pressed off, and
# exits 1.
SELFTEST_AGITATORGUI=0
if [ "$SELFTEST" = agitator-gui ]; then
    SELFTEST_AGITATORGUI=1
    SELFTEST=0
fi
# `SELFTEST=infuser-gui` inverts FK: it asserts the energy bar rose where the store fell, and
# exits 1.
SELFTEST_INFUSERGUI=0
if [ "$SELFTEST" = infuser-gui ]; then
    SELFTEST_INFUSERGUI=1
    SELFTEST=0
fi
# `SELFTEST=endergenic-gui` inverts FL: it asserts the Lost line stayed 0 after a pearl was lost
# to a destination that could not hold it, and exits 1.
SELFTEST_ENDERGENICGUI=0
if [ "$SELFTEST" = endergenic-gui ]; then
    SELFTEST_ENDERGENICGUI=1
    SELFTEST=0
fi
# `SELFTEST=injector-gui` inverts FM: it asserts the menu's pearl slot stayed empty after a pearl
# was clicked into it, and exits 1.
SELFTEST_INJECTORGUI=0
if [ "$SELFTEST" = injector-gui ]; then
    SELFTEST_INJECTORGUI=1
    SELFTEST=0
fi
# `SELFTEST=generator-redstone-widget` inverts FQ: it asserts the first widget press left the
# saved mode Ignored where it cycled it to Off, and exits 1.
SELFTEST_GENERATORREDSTONEWIDGET=0
if [ "$SELFTEST" = generator-redstone-widget ]; then
    SELFTEST_GENERATORREDSTONEWIDGET=1
    SELFTEST=0
fi
CONTROL=${CONTROL:-0}
KEEP=${KEEP:-0}
WORLD=RFToolsPowerE2E
X0=300
SX=$((X0 + 2))
CAPACITY=500000
PER_TICK=60
TICKS_PER_COAL=600
TICKS_PER_COAL_BLOCK=5400
BLOCK=rftoolspower:coalgenerator
MONITOR=rftoolspower:power_monitor
POWER_LEVEL=rftoolspower:power_level
DUST=minecraft:redstone_wire
CELL=rftoolspower:cell1
CELL2=rftoolspower:cell2
CELL3=rftoolspower:cell3
CORE=rftoolspower:power_core1
CORE3=rftoolspower:power_core3
RECEIVER=rfpowerharness:receiver
BIG_RECEIVER=rfpowerharness:big_receiver
BLAZING=rftoolspower:blazing_generator
ROD_ITEM=rftoolspower:blazing_rod
COAL=minecraft:coal
CHARCOAL=minecraft:charcoal
COAL_BLOCK=minecraft:coal_block
STONE=minecraft:stone
AGITATOR=rftoolspower:blazing_agitator
INFUSER=rftoolspower:blazing_infuser

[ -n "$CTL" ] || { echo "set CTL= to the horizon-ctl of this pin (launcher-game.sh env)" >&2; exit 1; }
[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -n "$GAME" ] || { echo "set GAME= to a game built with this package (launcher-game.sh env)" >&2; exit 1; }
if [ "$CONTROL" = 1 ]; then
    [ -n "${CONTROL_GAME:-}" ] || { echo "set CONTROL_GAME= to the unmodded Nightly game" >&2; exit 1; }
    GAME=$CONTROL_GAME
fi
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }
# Name the delivered bytes this leg proves (the campaign's rule: a log names the package it ran
# against). The control leg does not load the package, so it says nothing.
if [ "$CONTROL" = 0 ] && [ -f "$PORT/rftoolspower.hmod" ]; then
    echo "PACKAGE rftoolspower.hmod sha256=$(sha256sum "$PORT/rftoolspower.hmod" | cut -d' ' -f1) bytes=$(stat -c%s "$PORT/rftoolspower.hmod")"
fi

SCRATCH=$(mktemp -d "$TMP/rftoolspower-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME" "$HORIZON_HOME" "$HORIZON_LAUNCHER_HOME"
rm -f "$SOCK"

# Slice 18: the parent package's CONTENT half, loaded as a second --dev-mod in every launch.
# The shipped rftoolsbase.hmod carries [native] at the retired pin 0a875da (its SDK assets
# answer 404), so the game refuses the item from it directly; unpack a copy in scratch with
# only assets/+data/ and the [native] table stripped from the copy's manifest (the
# rftoolsbase tree is read-only and never edited). machine_frame is a plain data item, so
# its content registration is the surface the cell recipes bind to.
PARENT_PKG=$CLONE/ports/rftoolsbase/rftoolsbase.hmod
# Hosted (Tier G) has no sibling port trees; fetch the published parent package
# (sha-pinned) instead. A local run has it on disk and never downloads.
PARENT_URL=${PARENT_URL:-https://github.com/AdLf0208/rftools_base/releases/download/rftoolsbase-0.2.28/rftoolsbase.hmod}
PARENT_SHA=${PARENT_SHA:-d7d11ab2e5243e7fda9ab0e23d0e8b0b45dd33c553fa6a78f2c52bd44d43612c}
if [ ! -f "$PARENT_PKG" ] && [ "${GITHUB_ACTIONS:-}" = true ]; then
    mkdir -p "$(dirname "$PARENT_PKG")"
    if curl -fsSL -o "$PARENT_PKG" "$PARENT_URL" \
        && echo "$PARENT_SHA  $PARENT_PKG" | sha256sum -c --quiet -; then
        echo "PARENT package fetched: $PARENT_URL (sha256 verified)"
    else
        rm -f "$PARENT_PKG"
        echo "PARENT package download failed: $PARENT_URL" >&2
    fi
fi
PARENT_HMOD=$SCRATCH/rftoolsbase-content.hmod
if [ -f "$PARENT_PKG" ]; then
    python3 - "$PARENT_PKG" "$PARENT_HMOD" <<'PY'
import re, sys, zipfile
src, dst = sys.argv[1], sys.argv[2]
zin = zipfile.ZipFile(src)
man = zin.read("horizon-mod.toml").decode()
man = re.sub(r"(?ms)^\[native\].*?(?=^\[|\Z)", "", man)
assert not re.search(r"(?m)^\[native\]", man), "parent manifest strip failed"
with zipfile.ZipFile(dst, "w", zipfile.ZIP_DEFLATED) as zout:
    zout.writestr("horizon-mod.toml", man)
    for n in zin.namelist():
        if n.startswith(("assets/", "data/")):
            zout.writestr(n, zin.read(n))
PY
    echo "PARENT content copy: $PARENT_HMOD ($(stat -c%s "$PARENT_HMOD") bytes, from $PARENT_PKG sha256=$(sha256sum "$PARENT_PKG" | cut -d' ' -f1))"
else
    echo "PARENT package missing: $PARENT_PKG (the dimcell-recipes phases will fail their gate)"
fi

# Hosted (Tier G): the template exports a game carrying only this mod, while the
# receiver phases need the harness receiver as a second native mod. Build the
# two-mod export here with the launcher the job provides; a local run exports it
# beforehand (build-e2e-game.sh) and never enters this branch.
if [ "$CONTROL" = 0 ] && [ "${GITHUB_ACTIONS:-}" = true ] && [ -n "${LAUNCHER:-}" ] && [ -x "${LAUNCHER:-}" ]; then
    echo "== hosted: rebuilding the export with the harness receiver =="
    CLONE="$CLONE" PORT="$PORT" HORIZON_E2E_ROOT="${E2E_ROOT:-$HOME/.cache/horizon-e2e}" \
        LAUNCHER="$LAUNCHER" EXPORT="$(dirname "$GAME")" \
        bash "$PORT/tools/build-e2e-game.sh"
fi

ctl() { LAST_CTL="$*"; "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
fail() { ctl logs --lines 60 >&2 || true; echo "FAIL: $*" >&2; exit 1; }
on_error() {
    local s=$? cmd=${LAST_CTL:-none}
    ctl logs --lines 40 >&2 || true
    echo "the screen at the failure: $(ctl screen 2>&1 | head -c 400)" >&2
    echo "FAIL: line $1: '$2' exited $s (last ctl: $cmd)" >&2
}
trap 'on_error "$LINENO" "$BASH_COMMAND"' ERR

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() { # launch [WORLD]
    local world=${1:-$WORLD}
    rm -f "$SOCK"
    cd "$SCRATCH"
    local args=(--game "$GAME" --world "$world" --seed 20261105 --creative --offscreen
                --wait --game-dir "$SCRATCH/game" --resources "$RES")
    [ -f "$PARENT_HMOD" ] && args+=(--dev-mod "$PARENT_HMOD")
    "$CTL" --socket "$SOCK" launch "${args[@]}" >/dev/null
    ctl wait-ready 180
    ctl wait 40
}

# `ctl block` answers {pos, block, state, loaded}; the state is a string such as
# `rftoolspower:coalgenerator[facing=north,lit=false]`.
block_name() { ctl block "$1" "$2" "$3" | jq -r '.block // empty'; }
block_lit() { ctl block "$1" "$2" "$3" | jq -r '.state // empty' | sed -n 's/.*lit=\(true\|false\).*/\1/p'; }

arena() {
    ctl command "execute in minecraft:the_end run tp @s $X0.5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$X0" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the End arena chunk never loaded"
    # The fill spans several chunks and `loaded` above only checks one of them, so a first fill
    # can answer "That position is not loaded"; retry the floor until it is really there.
    local attempt
    for attempt in 1 2 3 4 5; do
        ctl command "execute in minecraft:the_end run fill $((X0 - 4)) 100 -24 $((X0 + 6)) 100 48 minecraft:stone" >/dev/null
        ctl wait 6 >/dev/null
        [ "$(block_name "$X0" 100 0)" = "minecraft:stone" ] && break
        echo "  the arena floor fill did not land (attempt $attempt); waiting for the chunks" >&2
        ctl wait 40 >/dev/null
    done
    ctl command "execute in minecraft:the_end run fill $((X0 - 4)) 101 -24 $((X0 + 6)) 108 48 minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $X0.5 101 0.5" >/dev/null
    ctl wait 20
    [ "$(block_name "$X0" 100 0)" = "minecraft:stone" ] || fail "the arena floor is not stone"
    [ "$(block_name "$X0" 101 0)" = "minecraft:air" ] || fail "the arena air above the floor is not air"
}

# The newest chat line matching PATTERN, waiting up to ~3 s for it to arrive. A command's reply
# comes back on the chat path, so it can miss the first read under load; this is a bounded wait
# on a message, never a build-slot poll.
await_line() { # await_line PATTERN
    local line=""
    for _ in 1 2 3 4 5 6; do
        line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 "$1" || true)
        [ -n "$line" ] && break
        ctl wait 5 >/dev/null
    done
    printf '%s\n' "$line"
}

# `/rftoolspower info X Y Z`: the line, then the parsed fields.
NONCE_TAG=""
info() { # info X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    NONCE_TAG=$NONCE
    local line
    say "rftoolspower info $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower info reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    ev=$(python3 "$PORT/tools/parse_info.py" "$line")
    eval "$ev"
    [ "${ok:-0}" = 1 ] || fail "the info line did not parse: $line"
    echo "  $line" >&2
    echo "  parsed: energy=$ENERGY/$CAPACITY burn=$BURN/$BURN_MAX lit=$LIT fuel=$FUEL_ITEM x$FUEL_COUNT charge=$CHARGE_ITEM x$CHARGE_COUNT ($CHARGE_FE FE)" >&2
}

expect_energy() { [ "$ENERGY" = "$1" ] || fail "the generator holds $ENERGY FE, expected $1"; }
expect_burn() { [ "$BURN" = "$1" ] || fail "the burn is $BURN ticks, expected $1"; }
expect_burn_max() { [ "$BURN_MAX" = "$1" ] || fail "the burn bar's denominator is $BURN_MAX, expected $1"; }
expect_lit() { [ "$LIT" = "$1" ] || fail "the readout says lit=$LIT, expected $1"; }
expect_fuel() {
    [ "$FUEL_ITEM" = "$1" ] && [ "$FUEL_COUNT" = "$2" ] \
        || fail "the fuel slot holds $FUEL_ITEM x$FUEL_COUNT, expected $1 x$2"
}
expect_block_lit() { # expect_block_lit X Y Z true|false
    local got
    got=$(block_lit "$1" "$2" "$3")
    [ "$got" = "$4" ] || fail "the block state at $1,$2,$3 has lit='$got', expected $4"
}

# Hold one item in the first hotbar slot and select it.
hold() { # hold ITEM [COUNT]
    ctl command "item replace entity @s hotbar.0 with $1 ${2:-1}" >/dev/null
    ctl wait 4 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
}

held_count() { # held_count ITEM -> how many of ITEM the inventory holds
    ctl inventory | jq -r --arg i "$1" '[.hotbar[], .main[] | select(.item == $i) | .count] | add // 0'
}

# An item click that empties the hand can be followed by the block's "use without item",
# which opens its menu (the GUI slices): close whatever screen the interaction left before the
# next command. Doing nothing on the playing screen (a close there would open the pause menu).
close_any_screen() {
    local screen
    screen=$(ctl screen | jq -r '.screen // "playing"')
    if [ "$screen" != "playing" ]; then
        echo "  closing the $screen screen the interaction left open" >&2
        ctl close >/dev/null 2>&1 || true
        ctl wait 2 >/dev/null
    fi
}

# A mob standing in a position blocks a placement (the End spawns endermen while the earlier
# phases run), so clear every non-player entity before one and retry once after clearing again.
clear_mobs() {
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
}

# Open a crafting table at X Y Z for the player standing beside it. `ctl interact` races the
# teleport under load (this run's first attempt answered "0 grid slots" once), so the table is
# re-set and the click retried; a block that is really there and a click that landed opens the grid.
open_crafting_table() { # X Y Z
    local x=$1 y=$2 z=$3 attempt grid
    for attempt in 1 2 3; do
        ctl close >/dev/null 2>&1 || true
        ctl setblock "$x" "$y" "$z" minecraft:air >/dev/null
        ctl setblock "$x" "$y" "$z" minecraft:crafting_table >/dev/null
        ctl wait 2 >/dev/null
        if [ "$(block_name "$x" "$y" "$z")" != "minecraft:crafting_table" ]; then
            echo "  the crafting table at $x,$y,$z did not place (attempt $attempt)" >&2
            ctl wait 20 >/dev/null
            continue
        fi
        ctl command "execute in minecraft:the_end run tp @s $((x - 1)).5 $y $((z)).5" >/dev/null
        ctl wait 4 >/dev/null
        ctl interact "$x" "$y" "$z" >/dev/null || fail "the crafting table did not take the click"
        ctl wait 6 >/dev/null
        grid=$(ctl screen | jq '[.slots[]? | select(.slot >= 100)] | length')
        [ "$grid" = 10 ] && return 0
        echo "  the crafting table's grid did not open ($grid grid slots, attempt $attempt)" >&2
    done
    fail "the crafting table at $x,$y,$z never opened its grid"
}


place_block() { # place_block X Y Z ITEM
    local x=$1 y=$2 z=$3 item=$4
    close_any_screen
    clear_mobs
    PLACE_REPLY=$(ctl place "$x" "$y" "$z" --item "$item" 2>&1) && return 0
    clear_mobs
    PLACE_REPLY=$(ctl place "$x" "$y" "$z" --item "$item" 2>&1) && return 0
    return 1
}

place_generator() { # place_generator X Y Z
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold "$BLOCK"
    local aim reply
    aim=$(ctl look-at-block "$x" $((y - 1)) "$z" up 2>&1) \
        || fail "cannot aim at the floor under $x,$y,$z: $aim"
    place_block "$x" "$y" "$z" "$BLOCK" \
        || fail "ctl place at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 6 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$BLOCK" ] || fail "the generator did not place at $x,$y,$z"
}

# Right-click the generator from two blocks away, holding ITEM.
click_with() { # click_with X Y Z ITEM [COUNT]
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold "$4" "${5:-1}"
    ctl interact "$x" "$y" "$z" >/dev/null
    ctl wait 12 >/dev/null
}

# A survival break: `block_drops` does not fire for a creative break, so the store-on-the-item
# phase switches the player to survival and holds the generator's own tool.
break_block() { # break_block X Y Z TOOL
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold "$4"
    ctl break "$x" "$y" "$z" >/dev/null || fail "ctl break at $x,$y,$z failed"
    ctl wait 10 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "minecraft:air" ] || fail "the block at $x,$y,$z is not air after the break"
}

# The chat line `/data get entity @s SelectedItem` replies for the generator in hand.
held_item_line() {
    ctl select "$BLOCK" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "data get entity @s SelectedItem" >/dev/null
    ctl wait 6 >/dev/null
    ctl messages 8 | jq -r '.chat[]' | grep -m1 'has the following entity data' || true
}

pick_up() { # pick_up X Y Z
    ctl collect 8 >/dev/null 2>&1 || true
    ctl wait 10 >/dev/null
    if [ "$(held_count "$BLOCK")" = 0 ]; then
        ctl command "execute in minecraft:the_end run tp @s $1.5 $2 $3.5" >/dev/null
        ctl wait 20 >/dev/null
    fi
    [ "$(held_count "$BLOCK")" != 0 ] \
        || fail "the broken generator's item was not picked up: $(ctl inventory | jq -c '{hotbar,main}')"
}

place_kept() { # place_kept X Y Z — place the generator item the player already carries
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl select "$BLOCK" >/dev/null
    ctl wait 2 >/dev/null
    ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null
    place_block "$x" "$y" "$z" "$BLOCK" \
        || fail "ctl place at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 6 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$BLOCK" ] || fail "the carried generator did not place at $x,$y,$z"
}

# `/rftoolspower monitor X Y Z`: the line, then the parsed fields.
monitor() { # monitor X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower monitor $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower monitor reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_monitor.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the monitor line did not parse: $line"
    echo "  $line" >&2
    echo "  parsed: level=$LEVEL band=$MIN..$MAX unset=$UNSET target=$TARGET energy=$IS_ENERGY stored=$STORED/$MAXE alarm=$ALARM" >&2
}

expect_level() { [ "$LEVEL" = "$1" ] || fail "the monitor reads level $LEVEL, expected $1"; }
expect_alarm() { [ "$ALARM" = "$1" ] || fail "the monitor's alarm is $ALARM, expected $1"; }
expect_monitor_band() {
    [ "$MIN" = "$1" ] && [ "$MAX" = "$2" ] \
        || fail "the monitor's band is $MIN..$MAX, expected $1..$2"
}
expect_target() {
    [ "$TARGET" = "$1" ] || fail "the monitor faces $TARGET, expected $1"
}
expect_stored() { [ "$STORED" = "$1" ] || fail "the monitor reads $STORED FE, expected $1"; }

# The `level` and `lit` properties of a monitor's block state.
block_level() { ctl block "$1" "$2" "$3" | jq -r '.state // empty' | sed -n 's/.*level=\([0-9]*\).*/\1/p'; }
block_lit() { ctl block "$1" "$2" "$3" | jq -r '.state // empty' | sed -n 's/.*lit=\(true\|false\).*/\1/p'; }
expect_block_level() { # expect_block_level X Y Z N
    local got; got=$(block_level "$1" "$2" "$3")
    [ "$got" = "$4" ] || fail "the monitor block at $1,$2,$3 has level='$got', expected $4"
}
expect_lamp() { # expect_lamp X Y Z true|false
    local got; got=$(block_lit "$1" "$2" "$3")
    [ "$got" = "$4" ] || fail "the redstone lamp at $1,$2,$3 has lit='$got', expected $4 (state $(ctl block "$1" "$2" "$3" | jq -r '.state'))"
}

# The `energy` int in a block entity's saved compound (`/data get block`).
energy_of() { # energy_of X Y Z -> the amount
    ctl command "data get block $1 $2 $3 energy" >/dev/null
    ctl wait 4 >/dev/null
    local line
    line=$(await_line 'has the following block data')
    [ -n "$line" ] || fail "no /data get block reply for $1,$2,$3: $(ctl messages 8 | jq -c '.chat')"
    echo "  data get $1,$2,$3: $line" >&2
    eval "$(python3 "$PORT/tools/parse_data_energy.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the data reply at $1,$2,$3 carries no energy: $line"
    echo "$ENERGY"
}

# Place a block from the hotbar with the player east of it. A monitor's `facing` is its display
# front, set facing the placer (as a furnace's is); it reads the block behind it, so a monitor
# placed this way watches the block to its west.
place_facing_player() { # place_facing_player X Y Z ITEM
    local x=$1 y=$2 z=$3 item=$4
    ctl command "execute in minecraft:the_end run tp @s $((x + 3)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl select "$item" >/dev/null
    ctl wait 2 >/dev/null
    ctl look-at "$x.5" "$y.5" "$z.5" >/dev/null || fail "cannot aim at $x,$y,$z"
    place_block "$x" "$y" "$z" "$item" \
        || fail "ctl place $item at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 6 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$item" ] || fail "$item did not place at $x,$y,$z"
    echo "  placed: $(ctl block "$x" "$y" "$z" | jq -r '.state')" >&2
}

# The harness cannot drive the placer's yaw `ctl place` reports (it is the game's placement
# context, not the player's look), so the direction-sensitive phases set the monitor's display
# face explicitly once it is placed. `facing` is the display front; the monitor reads the block
# behind it, so `facing=east` reads the block to its west.
aim_monitor() { # aim_monitor X Y Z FACE
    ctl command "execute in minecraft:the_end run setblock $1 $2 $3 $MONITOR[facing=$4,level=0,lit=false]" >/dev/null \
        || fail "cannot set the monitor's facing at $1,$2,$3"
    ctl wait 4 >/dev/null
    [ "$(block_name "$1" "$2" "$3")" = "$MONITOR" ] || fail "the monitor vanished from $1,$2,$3"
}

place_monitor() { # place_monitor X Y Z — a fresh monitor from the hotbar, watching the block west
    hold "$MONITOR"
    place_facing_player "$1" "$2" "$3" "$MONITOR"
}

# `/rftoolspower powerlevel X Y Z <nonce>`: the line, then the parsed fields.
powerlevel() { # powerlevel X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower powerlevel $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower powerlevel reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_powerlevel.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the power level line did not parse: $line"
    echo "  $line" >&2
    echo "  parsed: power=$POWER facing=$FACING target=$TARGET energy=$IS_ENERGY stored=$STORED/$MAXE" >&2
}

expect_power() { [ "$POWER" = "$1" ] || fail "the power level reads power=$POWER, expected $1"; }

# The `power` property of a redstone wire: what the wire beside the display face actually sees.
dust_power() { ctl block "$1" "$2" "$3" | jq -r '.state // empty' | sed -n 's/.*power=\([0-9]*\).*/\1/p'; }

# A power level placed from its item (so `state_for_placement` runs), then its display face pinned:
# `ctl place`'s yaw is the game's, not the player's (the monitor/ender-monitor trap).
place_powerlevel() { # place_powerlevel X Y Z FACE
    local x=$1 y=$2 z=$3 face=$4 dx=2 aim
    [ "$face" = west ] && dx=-2
    ctl command "execute in minecraft:the_end run setblock $x $y $z minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x + dx)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold "$POWER_LEVEL"
    ctl wait 2 >/dev/null
    aim=$(ctl look-at-block "$x" $((y - 1)) "$z" up 2>&1) \
        || fail "cannot aim at the floor under $x,$y,$z: $aim"
    place_block "$x" "$y" "$z" "$POWER_LEVEL" \
        || fail "ctl place $POWER_LEVEL at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 4 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$POWER_LEVEL" ] || fail "the power level is not at $x,$y,$z"
}

aim_powerlevel() { # aim_powerlevel X Y Z FACE
    ctl command "execute in minecraft:the_end run setblock $1 $2 $3 $POWER_LEVEL[facing=$4,power=0]" >/dev/null \
        || fail "cannot set the power level's facing at $1,$2,$3"
    ctl wait 4 >/dev/null
    [ "$(block_name "$1" "$2" "$3")" = "$POWER_LEVEL" ] || fail "the power level vanished from $1,$2,$3"
}

# --- the blazing generator (slice 7) -------------------------------------
# The rod's whole mechanic is the mod's own item component, so the rig gives rods with an explicit
# `rftoolspower:blazing_rod_data={steps,time,quality,duration}` and reads the same stack back.
blazing_arena() {
    # This band has no floor yet, and a tp into the void followed by the fill leaves the player
    # below it: the first run of this leg died there ("the dead screen is open" at the next
    # place). The player is put down on the floor only after it is filled.
    ctl command "gamemode creative" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((SX + 1)).5 101 158.5" >/dev/null
    ctl wait 2 >/dev/null
    local attempt
    for attempt in 1 2 3; do
        ctl command "execute in minecraft:the_end run fill $((SX - 6)) 100 144 $((SX + 8)) 100 176 minecraft:stone" >/dev/null
        ctl wait 6 >/dev/null
        [ "$(block_name "$SX" 100 158)" = "minecraft:stone" ] && break
        echo "  the blazing arena floor fill did not land (attempt $attempt); waiting" >&2
        ctl wait 40 >/dev/null
    done
    [ "$(block_name "$SX" 100 158)" = "minecraft:stone" ] || fail "the blazing arena floor is not stone"
    ctl command "execute in minecraft:the_end run fill $((SX - 6)) 101 144 $((SX + 8)) 108 176 minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 101 158)" = "minecraft:air" ] || fail "the blazing arena air fill did not land"
    ctl command "execute in minecraft:the_end run tp @s $((SX + 1)).5 101 158.5" >/dev/null
    ctl wait 20 >/dev/null
    # The clicks the rods need are survival clicks (a creative hand keeps the stack, the cell
    # slice's trap), and the rod phase starts from an empty inventory.
    ctl command "gamemode survival" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl wait 6 >/dev/null
}

aim_blazing() { # aim_blazing X Y Z
    # The placement's yaw is the game's, not the player's (the monitor/ender-monitor trap), so the
    # front is pinned after the placement; a `setblock` of the same block keeps its block entity.
    ctl command "execute in minecraft:the_end run setblock $1 $2 $3 $BLAZING[facing=north,working=false]" >/dev/null \
        || fail "cannot pin the blazing generator's facing at $1,$2,$3"
    ctl wait 4 >/dev/null
    [ "$(block_name "$1" "$2" "$3")" = "$BLAZING" ] || fail "the blazing generator vanished from $1,$2,$3"
}

place_blazing() { # place_blazing X Y Z [ITEM] — a fresh generator from the hotbar
    local x=$1 y=$2 z=$3 item=${4:-$BLAZING} aim
    ctl command "execute in minecraft:the_end run setblock $x $y $z minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold "$item"
    aim=$(ctl look-at-block "$x" $((y - 1)) "$z" up 2>&1) \
        || fail "cannot aim at the floor under $x,$y,$z: $aim"
    place_block "$x" "$y" "$z" "$BLAZING" \
        || fail "ctl place at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 6 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$BLAZING" ] || fail "the blazing generator did not place at $x,$y,$z"
    aim_blazing "$x" "$y" "$z"
    echo "  placed: $(ctl block "$x" "$y" "$z" | jq -r '.state')" >&2
}

place_blazing_kept() { # place_blazing_kept X Y Z — the generator item the player already carries
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run setblock $x $y $z minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl select "$BLAZING" >/dev/null
    ctl wait 2 >/dev/null
    ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null || fail "cannot aim at the floor under $x,$y,$z"
    place_block "$x" "$y" "$z" "$BLAZING" \
        || fail "ctl place at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 6 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$BLAZING" ] || fail "the carried blazing generator did not place at $x,$y,$z"
    aim_blazing "$x" "$y" "$z"
}

hold_rod() { # hold_rod DURATION [QUALITY]
    ctl command "item replace entity @s hotbar.0 with $ROD_ITEM[rftoolspower:blazing_rod_data={steps:64,time:600,quality:${2:-60000},duration:$1}] 1" >/dev/null \
        || fail "the game refused the rod with its component"
    ctl wait 4 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
}

hold_rod_time() { # hold_rod_time TIME [DURATION] — a rod whose agitation clock is nearly out
    ctl command "item replace entity @s hotbar.0 with $ROD_ITEM[rftoolspower:blazing_rod_data={steps:64,time:$1,quality:60000,duration:${2:-20}}] 1" >/dev/null \
        || fail "the game refused the rod with its component"
    ctl wait 4 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
}

click_held() { # click_held X Y Z — right-click with whatever hotbar slot 1 holds
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
    ctl interact "$x" "$y" "$z" >/dev/null
    ctl wait 10 >/dev/null
}

# The *server's* inventory of the local player, as the `/data get entity @s Inventory` line. A
# refused click leaves the stack there; the client's own view can lose it to a prediction.
server_inventory() {
    ctl command "data get entity @s Inventory" >/dev/null
    ctl wait 4 >/dev/null
    await_line 'has the following entity data'
}

# `/rftoolspower blazing X Y Z <nonce>`: the line, then the parsed fields (BZ_*).
blazing() { # blazing X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower blazing $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower blazing reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_blazing.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the blazing line did not parse: $line"
    echo "  $line" >&2
}

expect_bz_energy() { [ "$BZ_ENERGY" = "$1" ] || fail "the blazing generator holds $BZ_ENERGY FE, expected $1"; }
expect_bz_working() { [ "$BZ_WORKING" = "$1" ] || fail "the blazing generator reports working=$BZ_WORKING, expected $1"; }
expect_bz_rod() { # expect_bz_rod SLOT ITEM|empty
    local rod
    eval "rod=\$BZ_ROD$1"
    [ "$rod" = "$2" ] || fail "blazing slot $1 holds '$rod', expected '$2'"
}

set_blaze_rs() { # set_blaze_rs X Z ignored|off|on|status
    NONCE=$(( ${NONCE:-0} + 1 ))
    say "rftoolspower redstone-mode $1 101 $2 $3 $NONCE"
    local line
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh redstone-mode reply for '$3': $(ctl messages 8 | jq -c '.chat')"
    echo "  $line" >&2
    RS_LINE=$line
    case "$line" in
        *"unknown '$3'"*) fail "the redstone-mode command refused '$3': $line" ;;
    esac
}

# --- the blazing agitator (slice 8) --------------------------------------
# A slab, `RotationType.NONE`: no state to pin, and the click is the only way a rod goes in (the
# GUI is not carried). The readout names every slot's own rod data, which is what the fold needs.
place_agitator() { # place_agitator X Y Z — a fresh agitator from the hotbar
    local x=$1 y=$2 z=$3 aim
    ctl command "execute in minecraft:the_end run setblock $x $y $z minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold "$AGITATOR"
    aim=$(ctl look-at-block "$x" $((y - 1)) "$z" up 2>&1) \
        || fail "cannot aim at the floor under $x,$y,$z: $aim"
    place_block "$x" "$y" "$z" "$AGITATOR" \
        || fail "ctl place at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 6 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$AGITATOR" ] || fail "the agitator did not place at $x,$y,$z"
    echo "  placed: $(ctl block "$x" "$y" "$z" | jq -r '.state')" >&2
}

place_agitator_kept() { # place_agitator_kept X Y Z — the agitator item the player already carries
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run setblock $x $y $z minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl select "$AGITATOR" >/dev/null
    ctl wait 2 >/dev/null
    ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null || fail "cannot aim at the floor under $x,$y,$z"
    place_block "$x" "$y" "$z" "$AGITATOR" \
        || fail "ctl place at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 6 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$AGITATOR" ] || fail "the carried agitator did not place at $x,$y,$z"
}

# An agitator with `FE` in its own store: the machine's item carries `block_entity_data`, which
# the block entity reads back on placement (the buffer clamps it to 50,000).
energised_agitator() { # energised_agitator X Y Z FE
    ctl command "give @s $AGITATOR[minecraft:block_entity_data={id:\"rftoolspower:blazing_agitator_block_entity\",energy:$4}]" >/dev/null
    ctl wait 6 >/dev/null
    place_agitator_kept "$1" "$2" "$3"
}

# A right click on the agitator's top face: the slab's upper surface is below the eye at y=101.
click_agitator() { # click_agitator X Y Z
    local open
    open=$(ctl screen 2>/dev/null | jq -r '.screen' 2>/dev/null || echo '?')
    [ "$open" = playing ] || fail "click_agitator: a screen is already open before the click: $open"
    ctl command "execute in minecraft:the_end run tp @s $(($1 - 2)).5 101 $3.5" >/dev/null || fail "click_agitator: tp"
    ctl wait 6 >/dev/null || fail "click_agitator: wait after tp"
    ctl select 1 >/dev/null || fail "click_agitator: select"
    ctl wait 2 >/dev/null || fail "click_agitator: wait after select"
    ctl look-at "$1.5" "$2.25" "$3.5" >/dev/null || fail "cannot aim at the agitator at $1,$2,$3"
    ctl interact "$1" "$2" "$3" up >/dev/null || fail "click_agitator: interact"
    ctl wait 10 >/dev/null || fail "click_agitator: wait after interact"
    # Measured 2026-12-19 (run 50474236736): one `interact` delivers two uses, the
    # second with an empty hand - the rod is in slot 300 and the agitator's
    # empty-hand menu is open right after it. A real single right click does not
    # do this (upstream's useWithoutItem never runs after a consumed item use);
    # close it so the next click starts on a clean screen.
    ctl close >/dev/null 2>&1 || true
}

# `/rftoolspower agitator X Y Z <nonce>`: the line, then the parsed fields (AG_*).
agitator() { # agitator X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower agitator $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower agitator reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_agitator.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the agitator line did not parse: $line"
    echo "  $line" >&2
}

expect_ag_energy() { [ "$AG_ENERGY" = "$1" ] || fail "the agitator holds $AG_ENERGY FE, expected $1"; }
expect_ag_rod() { # expect_ag_rod SLOT ITEM|empty
    local held
    eval "held=\$AG_ROD$1"
    [ "$held" = "$2" ] || fail "agitator slot $1 holds '$held', expected '$2'"
}
expect_ag_out() { # expect_ag_out SLOT ITEM|empty
    local held
    eval "held=\$AG_OUT$1"
    [ "$held" = "$2" ] || fail "agitator output $1 holds '$held', expected '$2'"
}
expect_ag_lock() { # expect_ag_lock SLOT 0|1
    local locked
    eval "locked=\$AG_LOCK$1"
    [ "$locked" = "$2" ] || fail "agitator slot $1's lock is $locked, expected $2"
}

# The 3×3 box folded from the two replies' own values over the ticks their `t=` names.
ag_fold() { # ag_fold T0 T1 TIME0 QUALITY0 DURATION0 TIME1 QUALITY1 DURATION1
    eval "$(python3 "$PORT/tools/parse_agitator.py" --fold "$1" "$2" "$3" "$4" "$5" "$6" "$7" "$8")"
}

# --- the blazing infuser (slice 9) ---------------------------------------
# A full cube with a six-way `facing`. The GUI is not carried, so a click is the only way a rod or a
# catalyst goes in; the readout names the counter, which is what makes the 11-tick period solvable
# from two replies (`parse_infuser.py --period`).
place_infuser() { # place_infuser X Y Z — a fresh infuser from the hotbar
    local x=$1 y=$2 z=$3 aim
    ctl command "execute in minecraft:the_end run setblock $x $y $z minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold "$INFUSER"
    aim=$(ctl look-at-block "$x" $((y - 1)) "$z" up 2>&1) \
        || fail "cannot aim at the floor under $x,$y,$z: $aim"
    place_block "$x" "$y" "$z" "$INFUSER" \
        || fail "ctl place at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 6 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$INFUSER" ] || fail "the infuser did not place at $x,$y,$z"
    # The placement's yaw is the game's, not the player's (the monitor/injector trap): pin the front
    # so a change in the placement context cannot silently repoint the machine.
    ctl command "execute in minecraft:the_end run setblock $x $y $z $INFUSER[facing=north]" >/dev/null
    ctl wait 4 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$INFUSER" ] || fail "the infuser vanished from $x,$y,$z"
    echo "  placed: $(ctl block "$x" "$y" "$z" | jq -r '.state')" >&2
}

place_infuser_kept() { # place_infuser_kept X Y Z — the infuser item the player already carries
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run setblock $x $y $z minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl select "$INFUSER" >/dev/null
    ctl wait 2 >/dev/null
    ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null || fail "cannot aim at the floor under $x,$y,$z"
    place_block "$x" "$y" "$z" "$INFUSER" \
        || fail "ctl place at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 6 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$INFUSER" ] || fail "the carried infuser did not place at $x,$y,$z"
    ctl command "execute in minecraft:the_end run setblock $x $y $z $INFUSER[facing=north]" >/dev/null
    ctl wait 4 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$INFUSER" ] || fail "the infuser vanished from $x,$y,$z"
}

# An infuser with `FE` in its own store: the machine's item carries `block_entity_data`, which the
# block entity reads back on placement (the buffer clamps it to 50,000).
energised_infuser() { # energised_infuser X Y Z FE
    ctl command "give @s $INFUSER[minecraft:block_entity_data={id:\"rftoolspower:blazing_infuser_block_entity\",energy:$4}]" >/dev/null
    ctl wait 6 >/dev/null
    place_infuser_kept "$1" "$2" "$3"
}

# A right click with whatever hotbar slot 1 holds: a rod into the input slot, a catalyst into its
# own slot. Survival, because a creative hand keeps the clicked stack (the cell slice's trap).
click_infuser() { # click_infuser X Y Z
    ctl command "execute in minecraft:the_end run tp @s $(($1 - 2)).5 101 $3.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
    ctl look-at "$1.5" "$2.5" "$3.5" >/dev/null || fail "cannot aim at the infuser at $1,$2,$3"
    ctl interact "$1" "$2" "$3" >/dev/null
    ctl wait 10 >/dev/null
    # One `interact` delivers two uses, the second with an empty hand when the first consumed
    # the item: the infuser's empty-hand use opens its menu now (slice 40), so close it before
    # the next command (the agitator's click helper does the same).
    close_any_screen
}

# `/rftoolspower infuser X Y Z <nonce>`: the line, then the parsed fields (IN_*).
infuser() { # infuser X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower infuser $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower infuser reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_infuser.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the infuser line did not parse: $line"
    echo "  $line" >&2
}

expect_in_steps() { [ "$IN_STEPS" = "$1" ] || fail "the input rod has $IN_STEPS steps, expected $1"; }
expect_in_catalyst() { [ "$IN_CATALYST" = "$1" ] || fail "the catalyst slot holds '$IN_CATALYST', expected '$1'"; }
expect_in_quality() { [ "$IN_QUALITY" = "$1" ] || fail "the input rod's quality is $IN_QUALITY, expected $1"; }
expect_in_duration() { [ "$IN_DURATION" = "$1" ] || fail "the input rod's duration is $IN_DURATION, expected $1"; }

# The counter solved over the window two replies name: PERIOD_RUNS is how many times it wrapped,
# PERIOD_REMAINDER must be 0 for an 11-tick period, PERIOD_FIELD is what 11 ticks predicts for this
# phase and PERIOD_TEN what the brief's old 10 ticks would.
inf_period() { # inf_period COUNTER0 COUNTER1 T0 T1
    eval "$(python3 "$PORT/tools/parse_infuser.py" --period "$1" "$2" "$3" "$4")"
}

echo "== launch (The End arena, the package's own content and code) =="
launch
arena
# Survival from here: vanilla's creative rule keeps a container stack in the hand
# (`ItemPlace`), so the fuel a click moves would never leave it. The mod's mechanic is the
# survival one, and a survival break is also what fires `block_drops`.
ctl command "gamemode survival" >/dev/null
ctl wait 4 >/dev/null

# The infusable factor is a function so `SELFTEST=factor` can run just CA/CB and exit 1 without
# replaying the older (and occasionally flaky) phases before reaching the inversion.
infusable_phases() {
# --- the infusable upgrade factor (slice 12) ---------------------------------
# Upstream `handlePowerGeneration`/`getRfPerTick` (1.21-7.0.6):
#   burning += (int)(burning * factor / 2.0f)   (after the coal block's x9)
#   rf = 60 + (long)(60 * factor)
# with `factor = infused / 256.0f` (McJtyLib IInfusable, maxInfuse 256). This port carries the int
# on an existing carried item with its own `rftoolspower:infusable_data` component, in slot 2.
UPGRADE_ITEM="$CORE[rftoolspower:infusable_data={infused:128}]"   # factor 0.5

echo "== CA: an infusion carrier raises the burn to 750 and the rate to 90 FE a tick =="
ctl close >/dev/null 2>&1 || true
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
AX=$SX; AY=101; AZ=44
ctl command "execute in minecraft:the_end run tp @s $((AX - 2)).5 103 $AZ.5" >/dev/null
ctl wait 20 >/dev/null
ctl setblock "$AX" 100 "$AZ" minecraft:stone >/dev/null
ctl setblock "$AX" "$AY" "$AZ" minecraft:air >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$AX" 100 "$AZ")" = minecraft:stone ] || fail "no floor under the infusion generator at $AX,100,$AZ"
place_generator "$AX" "$AY" "$AZ"
info "$AX" "$AY" "$AZ"
expect_energy 0
[ "$INFUSED" = 0 ] || fail "a fresh generator already carries an infusion: '$INFUSED'"
[ "$RF" = 60 ] || fail "a fresh generator's rate is $RF, expected 60"
# The carrier goes in slot 2: the click checks the component before the energy capability.
ctl command "item replace entity @s hotbar.0 with $UPGRADE_ITEM 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl look-at "$AX.5" 101.5 "$AZ.5" >/dev/null || fail "cannot aim at the infusion generator at $AX,$AY,$AZ"
ctl interact "$AX" "$AY" "$AZ" >/dev/null
ctl wait 12 >/dev/null
info "$AX" "$AY" "$AZ"
[ "$CARRIER" = "$CORE" ] || fail "the infusion slot holds '$CARRIER', expected $CORE"
[ "$INFUSED" = 128 ] || fail "the carrier's component was not read: infused=$INFUSED, expected 128"
[ "$FACTOR" = 0.500 ] || fail "the factor is $FACTOR, expected 0.500 (128/256)"
[ "$RF" = 90 ] || fail "the rate is $RF, expected 60 + (long)(60*0.5) = 90"
# One coal starts a 750-tick burn; the store then rises 90 a tick, with no adjacent energy block.
ctl command "item replace entity @s hotbar.0 with $COAL 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl look-at "$AX.5" 101.5 "$AZ.5" >/dev/null || fail "cannot aim at the infusion generator"
ctl interact "$AX" "$AY" "$AZ" >/dev/null
ctl wait 4 >/dev/null
info "$AX" "$AY" "$AZ"
[ "$BURN_MAX" = 750 ] || fail "the burn started at $BURN_MAX ticks, expected 600 + (int)(600*0.5/2) = 750"
[ "$BURN" -gt 0 ] || fail "the coal did not start a burn: burn=$BURN"
F0=$ENERGY; B0=$BURN; T0=$T
ctl wait 30 >/dev/null
info "$AX" "$AY" "$AZ"
F_DT=$((T - T0)); F_DB=$((B0 - BURN)); F_DE=$((ENERGY - F0))
[ "$F_DT" -ge 20 ] || fail "the two replies name only $F_DT ticks; the window is too small"
[ "$F_DB" -gt 0 ] || fail "the burn did not advance over the window: $B0 -> $BURN"
if [ "$SELFTEST_FACTOR" = 1 ]; then
    echo "(selftest: asserting the un-infused 60 FE a tick on the infused machine)"
    [ "$F_DE" = $((60 * F_DB)) ] \
        || fail "selftest: the infused generator made $F_DE FE over $F_DB ticks (90 a tick), so asserting the un-infused 60 a tick fails — the assertion is alive"
fi
[ "$F_DE" = $((90 * F_DB)) ] \
    || fail "the generator made $F_DE FE over $F_DB ticks ($((F_DE / F_DB)) a tick), expected 90 x $F_DB = $((90 * F_DB)) (60 x (1 + 0.5) x burn)"
echo "  the carrier's factor 0.5 gave a 750-tick burn and 90 FE a tick (dE == 90 x dBurn over the two replies' own ticks)"

echo "== CB: the un-infused differential and a stone refused in the infusion slot =="
IX=$SX; IY=101; IZ=46
ctl command "execute in minecraft:the_end run tp @s $((IX - 2)).5 103 $IZ.5" >/dev/null
ctl wait 20 >/dev/null
ctl setblock "$IX" 100 "$IZ" minecraft:stone >/dev/null
ctl setblock "$IX" "$IY" "$IZ" minecraft:air >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$IX" 100 "$IZ")" = minecraft:stone ] || fail "no floor under the un-infused generator at $IX,100,$IZ"
place_generator "$IX" "$IY" "$IZ"
ctl command "item replace entity @s hotbar.0 with $COAL 1" >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl look-at "$IX.5" 101.5 "$IZ.5" >/dev/null || fail "cannot aim at the un-infused generator"
ctl interact "$IX" "$IY" "$IZ" >/dev/null
ctl wait 4 >/dev/null
info "$IX" "$IY" "$IZ"
[ "$INFUSED" = 0 ] || fail "a generator with no carrier reports infused=$INFUSED"
[ "$BURN_MAX" = 600 ] || fail "the un-infused burn is $BURN_MAX, expected 600"
U0=$ENERGY; UB0=$BURN; UT0=$T
ctl wait 30 >/dev/null
info "$IX" "$IY" "$IZ"
U_DT=$((T - UT0)); U_DB=$((UB0 - BURN)); U_DE=$((ENERGY - U0))
[ "$U_DT" -ge 20 ] || fail "the un-infused window is only $U_DT ticks"
[ "$U_DE" = $((60 * U_DB)) ] \
    || fail "the un-infused generator made $U_DE FE over $U_DB ticks, expected 60 x $U_DB"
echo "  with no carrier: a 600-tick burn and exactly 60 FE a tick (the differential for CA)"
# A stone answers neither fuel, nor the infusion component, nor the energy capability.
ctl command "item replace entity @s hotbar.0 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl look-at "$AX.5" 101.5 "$AZ.5" >/dev/null || fail "cannot aim at the infusion generator for the stone"
ctl interact "$AX" "$AY" "$AZ" >/dev/null
ctl wait 10 >/dev/null
info "$AX" "$AY" "$AZ"
[ "$INFUSED" = 128 ] || fail "the stone changed the infusion level: $INFUSED"
SERVER=$(server_inventory)
case "$SERVER" in
    *'"minecraft:stone"'*) ;;
    *) fail "the server lost the stone: a refused infusion click must change nothing ($SERVER)" ;;
esac
for cell in "$((AX - 1)) 101 $AZ" "$AX 102 $AZ" "$AX 101 $((AZ + 1))"; do
    [ "$(block_name $cell)" = minecraft:air ] \
        || fail "the refused stone was placed against the generator at $cell ($(block_name $cell))"
done
echo "  a stone is refused in the infusion slot, kept on the server and nothing is placed against the machine"
}

if [ "$SELFTEST_FACTOR" = 1 ]; then
    infusable_phases
    fail "selftest: the infusion inversion did not fail"
fi

# The endergenic's infusable factors are a function so `SELFTEST=enderfactor` can run just CC/CD.
enderfactor_phases() {
# --- the endergenic generator's infusable factors (slice 13) ---------------------------------
# `EndergenicTileEntity.java` @ e44463ca, read first:
#   :353   rf = rfToHoldPearl (500); rf = (long)(rf * (3.0f - factor) / 3.0f);
#   :578   rf = (long)(rfPerHit[mode] * powergenFactor (2.0));
#   :579   rf = (long)(rf * (factor + 2.0f) / 2.0f);   then the age bonus
# Factor 1: the gain is 3x the table (mode 1 = 100*3 = 300), the hold 333 FE a tick. The dispatch
# prose's 600 double-counts powergenFactor; the artefact and its own quoted formula both give 300.
CARRIER_ITEM="$CORE[rftoolspower:infusable_data={infused:256}]"

echo "== CC: the carrier gate — a typed component is accepted by the endergenic's slot =="
ctl close >/dev/null 2>&1 || true
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
EFX=$SX; EFY=101; EFZ=190
ctl command "execute in minecraft:the_end run tp @s $EFX.5 101 $((EFZ + 4)).5" >/dev/null
ctl wait 40 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((EFX - 3)) 100 186 $((EFX + 5)) 100 198 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$EFX" 100 "$EFZ")" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$EFX" 100 "$EFZ")" = minecraft:stone ] || fail "no floor under the endergenic infusion arena"
ctl command "execute in minecraft:the_end run fill $((EFX - 3)) 101 186 $((EFX + 5)) 108 198 minecraft:air" >/dev/null
ctl wait 8 >/dev/null

# Place a fresh, seeded destination and click the carrier into its one slot. A survival click is
# needed so the stack actually leaves the hand, as in the coal generator's infusion phases.
place_infused_dest() {
    ctl command "gamemode creative" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run setblock $EFX $EFY $((EFZ + 3)) minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "give @s $ENDER[minecraft:block_entity_data={id:\"$ENDERGENIC_ENTITY\",energy:20000}]" >/dev/null
    ctl wait 8 >/dev/null
    place_held "$EFX" "$EFY" $((EFZ + 3)) "$ENDER"
    ctl command "gamemode survival" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with $CARRIER_ITEM 1" >/dev/null
    ctl wait 8 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((EFX - 2)).5 101 $((EFZ + 3)).5" >/dev/null
    ctl wait 6 >/dev/null
    ctl look-at "$EFX.5" 101.5 "$((EFZ + 3)).5" >/dev/null \
        || fail "cannot aim at the infusion destination $EFX,$EFY,$((EFZ + 3))"
    ctl interact "$EFX" "$EFY" $((EFZ + 3)) >/dev/null
    ctl wait 10 >/dev/null
    # The carrier left the hand on the first use, so the interaction's second use is an empty
    # hand: the endergenic opens its menu now. Close it before the chat commands below.
    close_any_screen
    ender_state "$EFX" "$EFY" $((EFZ + 3))
    [ "$CARRIER" = "$CORE" ] \
        || fail "blocked(infusable-carrier): the endergenic slot holds '$CARRIER', expected $CORE"
    [ "$INFUSED" = 256 ] \
        || fail "blocked(infusable-carrier): the component was not read: infused=$INFUSED, expected 256"
    [ "$FACTOR" = 1.000 ] \
        || fail "blocked(infusable-carrier): the factor is $FACTOR, expected 1.000"
    ctl command "gamemode creative" >/dev/null
    ctl wait 4 >/dev/null
}
place_infused_dest
echo "  GATE: the endergenic's slot holds $CARRIER with infused=$INFUSED factor=$FACTOR"

# The destination exists now, so the source can be linked to it.
give_injector
place_injector "$((EFX + 1))" "$EFY" "$EFZ" east
give_ender
place_held "$EFX" "$EFY" "$EFZ" "$ENDER"
link "$EFX" "$EFY" "$EFZ" "$EFX" "$EFY" $((EFZ + 3))
ender_state "$EFX" "$EFY" "$EFZ"
[ "$DEST" = "$EFX,101,$((EFZ + 3))" ] || fail "the source did not link to the destination: '$DEST'"

echo "== CD: a mode-1 pearl pays the artefact's 300 and a held pearl spends 333 a tick =="
# Upstream's 0.6%-a-tick discard can end a hold inside a sampling window. A window whose `dropped`
# counter moved is inconclusive; the shot is repeated on a fresh destination (up to three times).
CD_ATTEMPT=0
while :; do
    CD_ATTEMPT=$((CD_ATTEMPT + 1))
    [ "$CD_ATTEMPT" = 1 ] || place_infused_dest
    ender_state "$EFX" "$EFY" $((EFZ + 3))
    D0=$DROPPED; S0=$SPENT; T0=$T
    pearl_into_injector "$((EFX + 1))" "$EFY" "$EFZ"
    pulse_fill "$EFX" 102 "$EFZ" "$((EFX + 1))" 102 $((EFZ + 3))
    ctl wait 14 >/dev/null
    ender_state "$EFX" "$EFY" "$EFZ"
    [ "$FIRED" -ge "$CD_ATTEMPT" ] || fail "the source fired $FIRED pearls after $CD_ATTEMPT attempts"
    ender_state "$EFX" "$EFY" $((EFZ + 3))
    [ "$ARRIVED" -ge 1 ] && [ "$ARRIVED" -le 15 ] \
        || fail "the pearl arrived at mode $ARRIVED, outside the 1..15 window"
    EXPECT=$(( RF_PER_HIT[ARRIVED] * 3 ))
    UNINFUSED=$(( RF_PER_HIT[ARRIVED] * 2 ))
    if [ "$SELFTEST_ENDERFACTOR" = 1 ] && [ "$GAINED" != "$UNINFUSED" ]; then
        SELFTEST_GAIN_FAIL=1
        SELFTEST_GAIN_NOTE="the pearl paid $GAINED FE at mode $ARRIVED (artefact: 3 x ${RF_PER_HIT[ARRIVED]} = $EXPECT), so asserting the un-infused $UNINFUSED fails"
        echo "(selftest gain: $SELFTEST_GAIN_NOTE)" >&2
    fi
    [ "$GAINED" = "$EXPECT" ] \
        || fail "the pearl paid $GAINED FE at mode $ARRIVED, expected $EXPECT (rfPerHit ${RF_PER_HIT[ARRIVED]} x 2 x (1+2)/2; the artefact's :578-579, not the prose's 600)"
    [ "$INFUSED" = 256 ] || fail "the carrier changed during the shot: infused=$INFUSED"
    A_DROPPED=$DROPPED; A_SPENT=$SPENT; A_T=$T
    [ "$A_DROPPED" = "$D0" ] || { echo "  attempt $CD_ATTEMPT: a pearl was discarded before the first read; repeating" >&2; continue; }
    ctl wait 14 >/dev/null
    ender_state "$EFX" "$EFY" $((EFZ + 3))
    [ "$DROPPED" = "$A_DROPPED" ] || { echo "  attempt $CD_ATTEMPT: a pearl was discarded inside the hold window; repeating" >&2; continue; }
    H_DT=$((T - A_T)); H_DS=$((SPENT - A_SPENT))
    [ "$H_DT" -ge 8 ] || fail "the hold window is only $H_DT ticks"
    if [ "$SELFTEST_ENDERFACTOR" = 1 ] && [ "$H_DS" != $((500 * H_DT)) ]; then
        SELFTEST_HOLD_FAIL=1
        SELFTEST_HOLD_NOTE="a held pearl spent $H_DS FE in $H_DT ticks (333 a tick), so asserting the un-infused 500 a tick fails"
        echo "(selftest hold: $SELFTEST_HOLD_NOTE)" >&2
    fi
    [ "$H_DS" = $((333 * H_DT)) ] \
        || fail "a held pearl spent $H_DS FE over $H_DT ticks ($((H_DS / H_DT)) a tick), expected 333 x $H_DT = $((333 * H_DT)) (the artefact's (long)(500*(3-1)/3))"
    break
done
[ "$CD_ATTEMPT" -le 6 ] || fail "six hold windows were all cut by the upstream discard"
if [ "${SELFTEST_GAIN_FAIL:-0}" = 1 ] || [ "${SELFTEST_HOLD_FAIL:-0}" = 1 ]; then
    fail "selftest: the enderfactor assertions are alive — gain: ${SELFTEST_GAIN_NOTE:-passed as un-infused}; hold: ${SELFTEST_HOLD_NOTE:-passed as un-infused}"
fi

echo "== CE: a stone in the infusion slot is refused, kept server-side and not placed =="
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with $STONE 1" >/dev/null
ctl wait 6 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((EFX - 2)).5 101 $((EFZ + 3)).5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at "$EFX.5" 101.5 "$((EFZ + 3)).5" >/dev/null || fail "cannot aim at the destination for the stone"
ctl interact "$EFX" "$EFY" $((EFZ + 3)) >/dev/null
ctl wait 10 >/dev/null
close_any_screen
ender_state "$EFX" "$EFY" $((EFZ + 3))
[ "$INFUSED" = 256 ] || fail "the stone changed the infusion level: $INFUSED"
SERVER=$(server_inventory)
case "$SERVER" in
    *'"minecraft:stone"'*) ;;
    *) fail "the server lost the stone: a refused infusion click must change nothing ($SERVER)" ;;
esac
for cell in "$((EFX - 1)) 101 $((EFZ + 3))" "$EFX 102 $((EFZ + 3))" "$EFX 101 $((EFZ + 4))"; do
    [ "$(block_name $cell)" = minecraft:air ] \
        || fail "the refused stone was placed against the endergenic at $cell ($(block_name $cell))"
done
echo "  a stone is refused in the endergenic's infusion slot, kept on the server and nothing is placed"
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
}

echo "== A: a generator placed from its item is empty and dark =="
place_generator "$SX" 101 0
info "$SX" 101 0
expect_energy 0
expect_burn 0
expect_fuel empty 0
expect_lit false
expect_block_lit "$SX" 101 0 false
echo "  block $(ctl block "$SX" 101 0 | jq -r '.state')"

echo "== B: one coal in the fuel slot starts a 600-tick burn and lights the block =="
click_with "$SX" 101 0 "$COAL" 1
info "$SX" 101 0
[ "$BURN" -gt 0 ] || fail "the generator is not burning after a coal was inserted"
expect_burn_max "$TICKS_PER_COAL"
expect_fuel empty 0
expect_lit true
expect_block_lit "$SX" 101 0 true
[ "$(held_count "$COAL")" = 0 ] || fail "the hand still holds $(held_count "$COAL") coal after the click"
echo "  the coal left the hand, the tick loaded it: burning $BURN/$BURN_MAX, lit=true"

echo "== C: while it burns, FE rises by exactly 60 a tick =="
info "$SX" 101 0
E0=$ENERGY; B0=$BURN
ctl wait 40 >/dev/null
info "$SX" 101 0
E1=$ENERGY; B1=$BURN
dE=$((E1 - E0)); dB=$((B0 - B1))
echo "  over $dB burn ticks: $E0 -> $E1 FE (+$dE)"
[ "$dB" -ge 20 ] || fail "only $dB burn ticks passed; the window is too small to assert"
if [ "${SELFTEST_GENERATOR:-0}" = 1 ]; then
    echo "(selftest: asserting the generator made no FE while burning)"
    [ "$dE" = 0 ] || fail "selftest: the generator made $dE FE in $dB ticks, so the assertion is alive"
fi
[ "$dE" = $((PER_TICK * dB)) ] || fail "FE rose $dE over $dB ticks, expected $((PER_TICK * dB)) (60 a tick)"
echo "  $dE FE in $dB ticks: exactly $PER_TICK a tick"

echo "== D: the burn runs out, the block goes dark and FE stops rising =="
ctl wait 620 >/dev/null
info "$SX" 101 0
expect_burn 0
expect_burn_max 0
expect_lit false
expect_block_lit "$SX" 101 0 false
STOPPED=$ENERGY
ctl wait 20 >/dev/null
info "$SX" 101 0
[ "$ENERGY" = "$STOPPED" ] || fail "with no fuel the store still moved: $STOPPED -> $ENERGY"
expect_fuel empty 0
echo "  no fuel, no FE: $ENERGY FE held and unchanged over 20 ticks"

echo "== E: a stone is refused as fuel =="
click_with "$SX" 101 0 "$STONE" 1
info "$SX" 101 0
expect_fuel empty 0
expect_burn 0
[ "$(held_count "$STONE")" -ge 1 ] || fail "the stone left the hand; a non-fuel click must change nothing"
echo "  the stone stayed in the hand and the slot stayed empty"

echo "== F: charcoal is fuel =="
click_with "$SX" 101 0 "$CHARCOAL" 1
info "$SX" 101 0
expect_fuel empty 0
expect_burn_max "$TICKS_PER_COAL"
[ "$BURN" -gt 0 ] || fail "charcoal did not start a burn"
echo "  charcoal: burning $BURN/$BURN_MAX"

echo "== G: a coal block is one item and a 5,400-tick burn =="
ctl command "execute in minecraft:the_end run setblock $SX 101 -6 minecraft:air" >/dev/null
place_generator "$SX" 101 -6
click_with "$SX" 101 -6 "$COAL_BLOCK" 1
info "$SX" 101 -6
expect_fuel empty 0
expect_burn_max "$TICKS_PER_COAL_BLOCK"
[ "$BURN" -gt 5000 ] || fail "a coal block started a $BURN-tick burn, expected 5,400"
echo "  one coal block: burning $BURN/$BURN_MAX"

echo "== H: the buffer clamps at 500,000 FE and a full generator keeps burning =="
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:600,burn_max:600,energy:499950}]" >/dev/null
ctl wait 8 >/dev/null
place_kept "$SX" 101 6
info "$SX" 101 6
echo "  placed from a doctored item at $ENERGY FE, burning $BURN"
[ "$ENERGY" -ge 499950 ] || fail "the item's store did not arrive: $ENERGY FE"
ctl wait 20 >/dev/null
info "$SX" 101 6
expect_energy "$CAPACITY"
[ "$BURN" -gt 0 ] || fail "the full generator stopped burning"
[ "$BURN" -lt 600 ] || fail "the burn did not advance at a full buffer"
echo "  499,950 + 50 FE of room: $ENERGY/$CAPACITY and still burning ($BURN left)"

echo "== I: a hopper over the generator feeds its slot =="
ctl command "execute in minecraft:the_end run setblock $SX 101 -12 minecraft:air" >/dev/null
place_generator "$SX" 101 -12
ctl command "execute in minecraft:the_end run setblock $SX 102 -12 minecraft:hopper[facing=down]" >/dev/null
ctl wait 4 >/dev/null
[ "$(block_name "$SX" 102 -12)" = "minecraft:hopper" ] || fail "the hopper did not place over the generator"
info "$SX" 101 -12
expect_energy 0
ctl command "item replace block $SX 102 -12 container.0 with $COAL 2" >/dev/null
ctl wait 8 >/dev/null
ctl wait 60 >/dev/null
info "$SX" 101 -12
[ "$ENERGY" -gt 0 ] || fail "the hopper never fed the generator: still $ENERGY FE with no click"
echo "  the hopper fed the slot with no click: $ENERGY FE, fuel $FUEL_ITEM x$FUEL_COUNT"

echo "== J: the store survives save and relaunch =="
ctl command "execute in minecraft:the_end run setblock $SX 102 -12 minecraft:air" >/dev/null
info "$SX" 101 6
SAVED=$ENERGY
ctl save >/dev/null
ctl wait 10 >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 2
launch
ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 0.5" >/dev/null
ctl wait 40 >/dev/null
[ "$(block_name "$SX" 101 6)" = "$BLOCK" ] || fail "the generator did not survive the relaunch"
info "$SX" 101 6
[ "$ENERGY" -ge "$SAVED" ] || fail "after the relaunch the store is $ENERGY, was $SAVED before save"
echo "  after save + relaunch: $ENERGY/$CAPACITY FE (was $SAVED)"

echo "== K: a broken generator carries its store, and a doctored item is clamped =="
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:0,burn_max:0,energy:3000}]" >/dev/null
ctl wait 8 >/dev/null
place_kept "$SX" 101 12
info "$SX" 101 12
expect_energy 3000
break_block "$SX" 101 12 minecraft:iron_pickaxe
pick_up "$SX" 101 12
DROP_LINE=$(held_item_line)
[ -n "$DROP_LINE" ] || fail "no /data get reply for the picked-up generator: $(ctl messages 8 | jq -c '.chat')"
echo "  $DROP_LINE" >&2
DROP=$(python3 "$PORT/tools/parse_drop.py" "$DROP_LINE" 3000) || true
eval "$DROP"
[ "${ok:-0}" = 1 ] || fail "the dropped generator does not carry 3,000 FE: $DROP_LINE"
echo "  the item carries $carried FE (burn $burn)"
place_kept "$SX" 101 12
info "$SX" 101 12
[ "$ENERGY" -ge 3000 ] || fail "the placed-back generator holds $ENERGY FE, expected at least 3,000"
echo "  placed back at $ENERGY FE"

ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:0,energy:999999}]" >/dev/null
ctl wait 8 >/dev/null
place_kept "$SX" 101 -18
info "$SX" 101 -18
expect_energy "$CAPACITY"
echo "  999,999 FE asked by the item, $ENERGY held after placement"

echo "== L: an unknown id is refused =="
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
ctl command "item replace entity @s hotbar.0 with rftoolspower:coal_generatore" >/dev/null || true
ctl wait 6 >/dev/null
UNKNOWN=$(ctl inventory | jq -r '[.hotbar[], .main[] | select(.item == "rftoolspower:coal_generatore")] | length')
[ "$UNKNOWN" = 0 ] || fail "an unknown id found its way into the inventory"
ctl messages 8 | jq -r '.chat[]' | grep -qi "unknown item\|No such item\|Unknown item" \
    || fail "the game did not refuse the unknown id: $(ctl messages 8 | jq -c '.chat')"
echo "  rftoolspower:coal_generatore is refused and the slot stays empty"

echo "== M: the carried recipe needs the parent's machine frame =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
for item in "$COAL" "$STONE" minecraft:redstone_torch; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 8 >/dev/null
TX=$((SX + 4)); TY=101; TZ=0
open_crafting_table "$TX" "$TY" "$TZ"
# "cTc" / "cFc" / "cTc" on the table's grid (100..108): coals at 100,102,103,105,106,108,
# redstone torches at 101 and 107, and a stone where `rftoolsbase:machine_frame` belongs (104).
place_one() { # place_one ITEM CELL
    local item=$1 cell=$2 src
    src=$(ctl screen | jq -r --arg i "$item" '[.slots[]? | select(.slot < 36 and .item == $i) | .slot] | first // ""')
    [ -n "$src" ] || fail "no $item in the inventory for the recipe"
    ctl click-slot "$src" >/dev/null
    ctl wait 1 >/dev/null
    ctl click-slot "$cell" right >/dev/null
    ctl wait 1 >/dev/null
    ctl click-slot "$src" >/dev/null
    ctl wait 1 >/dev/null
}
place_one "$COAL" 100
place_one minecraft:redstone_torch 101
place_one "$COAL" 102
place_one "$COAL" 103
place_one "$STONE" 104
place_one "$COAL" 105
place_one "$COAL" 106
place_one minecraft:redstone_torch 107
place_one "$COAL" 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  the generator recipe with a stone where rftoolsbase:machine_frame belongs: '$RESULT'" >&2
[ "$RESULT" = "empty" ] || fail "a stone in the frame's cell crafted $RESULT"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
echo "  the frame is what the recipe needs and RFToolsBase is not in this build (blocked, not dead data)"

# --- the power monitor ---------------------------------------------------
# The unit test pins the ratio: 1 + stored * 5 / capacity, integer, clamped to 1..=5. A
# generator doctored to 250,000 of 500,000 FE must therefore show level 3 before the leg runs.
echo "== N: a monitor facing a 250,000 FE generator reads level 3 =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
for z in 18 24 30 36 42; do
    ctl command "execute in minecraft:the_end run fill $((SX - 1)) 101 $z $((SX + 4)) 101 $z minecraft:air" >/dev/null
done
ctl wait 6 >/dev/null
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:0,burn_max:0,energy:250000}]" >/dev/null
ctl wait 8 >/dev/null
place_kept "$SX" 101 18
info "$SX" 101 18
expect_energy 250000
place_monitor "$((SX + 1))" 101 18
aim_monitor "$((SX + 1))" 101 18 east
ctl command "execute in minecraft:the_end run setblock $((SX + 2)) 101 18 minecraft:redstone_lamp" >/dev/null
ctl wait 40 >/dev/null
monitor "$((SX + 1))" 101 18
expect_level 3
expect_monitor_band 0 0
expect_alarm 0
expect_target "$BLOCK"
expect_stored 250000
[ "$MAXE" = "$CAPACITY" ] || fail "the monitor reads capacity $MAXE, expected $CAPACITY"
expect_block_level "$((SX + 1))" 101 18 3
expect_block_lit "$((SX + 1))" 101 18 false
expect_lamp "$((SX + 2))" 101 18 false
echo "  250,000/500,000 FE reads level 3, the unset band is silent and the lamp is dark"

echo "== O: an empty generator reads level 1 and still no alarm (the differential) =="
place_generator "$SX" 101 24
place_monitor "$((SX + 1))" 101 24
aim_monitor "$((SX + 1))" 101 24 east
ctl command "execute in minecraft:the_end run setblock $((SX + 2)) 101 24 minecraft:redstone_lamp" >/dev/null
ctl wait 40 >/dev/null
info "$SX" 101 24
expect_energy 0
monitor "$((SX + 1))" 101 24
expect_target "$BLOCK"
expect_stored 0
expect_level 1
expect_alarm 0
expect_block_level "$((SX + 1))" 101 24 1
expect_lamp "$((SX + 2))" 101 24 false
if [ "$SELFTEST_MONITOR" = 1 ]; then
    echo "(selftest: asserting the empty generator reads the charged level)"
    [ "$LEVEL" = 3 ] || fail "selftest: the empty generator reads level $LEVEL, not the charged 3, so the assertion is alive"
fi
echo "  an empty generator is level 1, not 3: the level follows the store"

echo "== P: a monitor facing stone reads level 0, not an energy block =="
ctl command "execute in minecraft:the_end run setblock $SX 101 30 minecraft:stone" >/dev/null
ctl wait 4 >/dev/null
place_monitor "$((SX + 1))" 101 30
aim_monitor "$((SX + 1))" 101 30 east
ctl wait 40 >/dev/null
monitor "$((SX + 1))" 101 30
expect_level 0
expect_target minecraft:stone
[ "$IS_ENERGY" = 0 ] || fail "a stone answered the energy capability"
expect_alarm 0
expect_block_level "$((SX + 1))" 101 30 0
echo "  stone: level 0 and 'not an energy block' — the monitor is not reading a phantom battery"

echo "== Q: the alarm band lights the lamp at 50 % and puts it out above it =="
say "rftoolspower band $((SX + 1)) 101 18 40 60"
ctl wait 8 >/dev/null
ctl wait 40 >/dev/null
monitor "$((SX + 1))" 101 18
expect_monitor_band 40 60
[ "$UNSET" = 0 ] || fail "the band 40..60 reads as unset"
expect_alarm 1
expect_block_lit "$((SX + 1))" 101 18 true
expect_lamp "$((SX + 2))" 101 18 true
echo "  50 % inside 40..60: alarm true, the monitor's display face gives 15 and the lamp is lit"
say "rftoolspower band $((SX + 1)) 101 18 90 100"
ctl wait 8 >/dev/null
ctl wait 40 >/dev/null
monitor "$((SX + 1))" 101 18
expect_monitor_band 90 100
expect_alarm 0
expect_block_lit "$((SX + 1))" 101 18 false
expect_lamp "$((SX + 2))" 101 18 false
echo "  50 % outside 90..100: the alarm and the lamp go out (the signal is not stuck)"

echo "== R: the generator pushes 2,000 FE a tick into an adjacent energy block =="
ctl command "clear @s" >/dev/null
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:0,burn_max:0,energy:100000}]" >/dev/null
ctl wait 8 >/dev/null
place_kept "$((SX - 1))" 101 36
info "$((SX - 1))" 101 36
expect_energy 100000
# An air step first: a re-run leaves the previous run's receiver standing with its store, and a
# `setblock` of the same block keeps the block entity's data (the receiver must start empty).
ctl command "execute in minecraft:the_end run setblock $SX 101 36 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
ctl command "execute in minecraft:the_end run setblock $SX 101 36 $RECEIVER" >/dev/null
ctl wait 4 >/dev/null
[ "$(block_name "$SX" 101 36)" = "$RECEIVER" ] || fail "the harness receiver did not place at $SX,101,36"
# Sample at once: 100,000 at 2,000 a tick fills a 100,000 receiver in fifty ticks, so a later
# sample would catch the transfer already finished (and a full receiver accepts nothing).
G0=$(energy_of "$((SX - 1))" 101 36); R0=$(energy_of "$SX" 101 36)
echo "  before: generator $G0 FE, receiver $R0 FE"
[ "$R0" -lt 100000 ] || fail "the receiver was already full ($R0 FE) before the window: the sample is too late"
ctl wait 100 >/dev/null
G1=$(energy_of "$((SX - 1))" 101 36); R1=$(energy_of "$SX" 101 36)
echo "  after 100 ticks: generator $G1 FE, receiver $R1 FE"
[ "$R1" -gt "$R0" ] || fail "the generator never pushed: the receiver still holds $R1 FE"
[ "$G1" = 0 ] || fail "the generator still holds $G1 FE after pushing into a receiver with room"
[ "$R1" = 100000 ] || fail "the receiver holds $R1 FE, expected its full 100,000"
[ $(((R1 - R0) % 2000)) = 0 ] \
    || fail "the receiver gained $((R1 - R0)) FE, not a multiple of the 2,000 a tick a push moves"
echo "  the generator's 100,000 FE moved into the receiver in 2,000-FE pushes (it ends full, the generator empty)"
place_monitor "$((SX + 1))" 101 36
aim_monitor "$((SX + 1))" 101 36 east
ctl wait 30 >/dev/null
monitor "$((SX + 1))" 101 36
expect_target "$RECEIVER"
expect_stored 100000
[ "$MAXE" = 100000 ] || fail "the monitor reads the receiver's capacity as $MAXE, expected 100,000"
expect_level 5
expect_block_level "$((SX + 1))" 101 36 5
echo "  the monitor facing the receiver reads its full store: level 5"

echo "== S: a monitor item's band is restored when it is placed =="
ctl command "clear @s" >/dev/null
ctl command "give @s $MONITOR[minecraft:block_entity_data={id:\"rftoolspower:power_monitor_block_entity\",level:0,minimum:80,maximum:90,alarm:0b,counter:20}]" >/dev/null
ctl wait 8 >/dev/null
place_facing_player "$((SX + 1))" 101 42 "$MONITOR"
ctl wait 8 >/dev/null
monitor "$((SX + 1))" 101 42
expect_monitor_band 80 90
[ "$UNSET" = 0 ] || fail "the item's 80..90 band read as unset"
echo "  the placed monitor kept the item's 80..90 band"

echo "== T: the monitor's carried recipe needs the parent's machine base =="
ctl command "clear @s" >/dev/null
for item in minecraft:comparator minecraft:redstone minecraft:redstone_block "$STONE"; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 8 >/dev/null
TX=$((SX + 4)); TY=101; TZ=42
open_crafting_table "$TX" "$TY" "$TZ"
# " P " / "rAr" / " R " with a stone where `rftoolsbase:machine_base` belongs.
place_one minecraft:comparator 101
place_one minecraft:redstone 103
place_one "$STONE" 104
place_one minecraft:redstone 105
place_one minecraft:redstone_block 107
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  the monitor recipe with a stone where rftoolsbase:machine_base belongs: '$RESULT'" >&2
[ "$RESULT" = "empty" ] || fail "a stone in the machine base's cell crafted $RESULT"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
echo "  the machine base is what the monitor's recipe needs and RFToolsBase is not in this build"


# --- the powercell -------------------------------------------------------
# Everything above has used rows z=0..42. The cells get their own floor and rows (44..90).
# The cell rows reach z=90, further than the slice-1/2 arena, so stand in them first: a fill that
# spans unloaded chunks answers "That position is not loaded" and lands nothing.
ctl command "execute in minecraft:the_end run tp @s $((SX)).5 101 68.5" >/dev/null
ctl wait 40 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 44 $((SX + 6)) 100 90 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 68)" = "minecraft:stone" ] && break
    echo "  the cell arena floor fill did not land (attempt $attempt); waiting for the chunks" >&2
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 68)" = "minecraft:stone" ] || fail "the cell arena floor is not stone"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 44 $((SX + 6)) 108 90 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
[ "$(block_name "$SX" 101 68)" = "minecraft:air" ] || fail "the cell arena air fill did not land"
ctl command "gamemode creative" >/dev/null

# A cell item, optionally doctored to carry ENERGY (`minecraft:block_entity_data`, the same
# carrier the generator uses; `TypedEntityData.loadInto` needs the id to match the type).
give_cell() { # give_cell ITEM [ENERGY]
    local item=$1 energy=${2:-} type
    ctl command "clear @s" >/dev/null
    if [ -n "$energy" ]; then
        type=rftoolspower:cell1_block_entity
        [ "$item" = "$CELL2" ] && type=rftoolspower:cell2_block_entity
        [ "$item" = "$CELL3" ] && type=rftoolspower:cell3_block_entity
        ctl command "give @s $item[minecraft:block_entity_data={id:\"$type\",energy:$energy}]" >/dev/null
    else
        ctl command "give @s $item" >/dev/null
    fi
    ctl wait 8 >/dev/null
}

# The client's inventory copy can lag a /give (or a clear+give pair) under load; opening the
# inventory screen and clicking a slot is a server round trip whose answer carries the slot
# contents, a stronger resync than the one-way slot packets a stale copy may have missed.
resync_inventory() {
    local screen
    screen=$(ctl screen 2>/dev/null | jq -r '.screen // "playing"')
    [ "$screen" = playing ] || return 0
    ctl open-inventory >/dev/null 2>&1 || return 0
    ctl wait 4 >/dev/null
    # Pick hotbar slot 0 up and put it back: whatever the copy thought, the server's answer
    # now names the slot's real stack.
    ctl click-slot 0 >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
    ctl click-slot 0 >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
    ctl close >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null
}

place_held() { # place_held X Y Z ITEM — place the item the player already carries
    local x=$1 y=$2 z=$3 item=$4 attempt selected=0
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    # The client's inventory copy can lag a /give under load (measured 2026-12-21: a select 8
    # ticks after the give failed and the phase stopped), so the select is retried - with an
    # inventory resync between tries, because a stale copy can outlast a plain wait - before it
    # is allowed to fail.
    for attempt in 1 2 3 4 5 6 7 8 9 10 11 12; do
        if ctl select "$item" >/dev/null 2>&1; then
            selected=1
            break
        fi
        resync_inventory
        ctl wait 15 >/dev/null
    done
    [ "$selected" = 1 ] || fail "place_held: $item never appeared in the hotbar: client=$(ctl inventory | jq -c '{hotbar,main}')"
    ctl wait 2 >/dev/null
    ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null \
        || fail "cannot aim at the floor under $x,$y,$z"
    place_block "$x" "$y" "$z" "$item" \
        || fail "ctl place $item at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 6 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$item" ] || fail "$item did not place at $x,$y,$z"
}

pick_up_item() { # pick_up_item X Y Z ITEM
    ctl collect 8 >/dev/null 2>&1 || true
    ctl wait 10 >/dev/null
    if [ "$(held_count "$4")" = 0 ]; then
        ctl command "execute in minecraft:the_end run tp @s $1.5 $2 $3.5" >/dev/null
        ctl wait 20 >/dev/null
    fi
    [ "$(held_count "$4")" != 0 ] \
        || fail "the broken $4 was not picked up: $(ctl inventory | jq -c '{hotbar,main}')"
}

held_item_line_for() { # held_item_line_for ITEM
    ctl select "$1" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "data get entity @s SelectedItem" >/dev/null
    ctl wait 6 >/dev/null
    ctl messages 8 | jq -r '.chat[]' | grep -m1 'has the following entity data' || true
}

cell_state() { # cell_state X Y Z — the `/rftoolspower cell` line, parsed
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower cell $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower cell reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_cell.py" "$line" --nonce "$NONCE")"
    [ "${ok:-0}" = 1 ] || fail "the cell line did not parse: $line"
    echo "  $line" >&2
}

side_set() { # side_set X Y Z FACE MODE
    local line
    say "rftoolspower side $1 $2 $3 $4 $5"
    line=$(await_line "Power Cell side at $1,$2,$3: $4 $5")
    [ -n "$line" ] || fail "no 'Power Cell side' reply for $4 $5: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_side.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the side reply did not parse: $line"
    [ "$REFUSAL" = none ] && [ "$FACE" = "$4" ] && [ "$MODE" = "$5" ] \
        || fail "the side command answered $REFUSAL/$FACE/$MODE for $4 $5: $line"
    echo "  $line" >&2
}

side_refused() { # side_refused X Y Z FACE MODE KIND WORD
    local line
    say "rftoolspower side $1 $2 $3 $4 $5"
    line=$(await_line "unknown $6 '$7'")
    [ -n "$line" ] || fail "no 'unknown $6' refusal for $4 $5: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_side.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the refusal did not parse: $line"
    [ "$REFUSAL" = "$6" ] && [ "$WORD" = "$7" ] \
        || fail "expected a $6 refusal naming '$7', got $REFUSAL/${WORD:-none}: $line"
    echo "  $line" >&2
}

expect_tier() { [ "$TIER" = "$1" ] || fail "the cell is tier $TIER, expected $1"; }
expect_cells() { [ "$CELLS" = "$1" ] || fail "the network holds $CELLS cells, expected $1"; }
expect_local() { [ "$LOCAL" = "$1" ] || fail "the cell holds $LOCAL FE locally, expected $1"; }
expect_network() {
    [ "$NETWORK" = "$1" ] && [ "$NCAP" = "$2" ] \
        || fail "the network reads $NETWORK/$NCAP FE, expected $1/$2"
}
expect_sides() { [ "$SIDES" = "$1" ] || fail "the cell's faces are $SIDES, expected $1"; }

# cell3 is a function so `SELFTEST=cell3` can run just its capacity inversion and exit 1
# instead of replaying (and flaking in) the 26 older phases before reaching it.
cell3_phases() {
# --- cell3 (slice 10) -------------------------------------------------------
# The numbers are read from the jar's own PowerCellConfig.class (javap: `ldc2_w long 20000000l`
# for tier3MaxRF and `sipush 4000` for tier3MaxRFPerTick), not inferred from cell1/cell2. The cell's
# runtime was already tier-generic; what is new here is the carried block/item/drop payload and the
# game reading those tier-3 numbers back.
# The cells get the still-free rows z=80..88 of the cell arena (floor z=44..90, filled above).

echo "== BT: a cell3 placed from its item with 5,000 FE reads its tier-3 capacity =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
give_cell "$CELL3" 5000
place_held "$SX" 101 80 "$CELL3"
cell_state "$SX" 101 80
expect_tier 3
expect_cells 1
expect_local 5000
expect_network 5000 20000000
expect_sides "none,none,none,none,none,none"
if [ "$SELFTEST_CELL3" = 1 ]; then
    echo "(selftest: asserting the tier-3 cell has the tier-2 capacity)"
    [ "$NCAP" = 4000000 ] \
        || fail "selftest: the cell3 capacity is $NCAP (20,000,000), so asserting 4,000,000 fails — the assertion is alive"
fi
echo "  tier=3 local=5000/20000000 network=5000/20000000 cells=1, six NONE faces"

echo "== BU: an adjacent cell1 sums the capacities; one block of air does not =="
give_cell "$CELL" 0
place_held "$SX" 101 81 "$CELL"
cell_state "$SX" 101 80
expect_tier 3
expect_cells 2
expect_network 5000 20500000
cell_state "$SX" 101 81
expect_tier 1
expect_cells 2
expect_network 5000 20500000
give_cell "$CELL3" 0
place_held "$SX" 101 83 "$CELL3"
cell_state "$SX" 101 83
expect_cells 1
expect_local 0
expect_network 0 20000000
echo "  adjacent cell3+cell1 share 5,000/20,500,000; a cell3 behind one air block reads 0/20,000,000"

echo "== BV: a lone cell3's OUTPUT face pushes exactly 4,000 FE a side a tick =="
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 85 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 85 $BIG_RECEIVER" >/dev/null
ctl wait 4 >/dev/null
[ "$(block_name "$((SX + 1))" 101 85)" = "$BIG_RECEIVER" ] \
    || fail "the harness receiver did not place at $((SX + 1)),101,85"
give_cell "$CELL3" 500000
place_held "$SX" 101 85 "$CELL3"
cell_state "$SX" 101 85
side_set "$SX" 101 85 east output
expect_sides "none,none,none,none,none,output"
# Let the mode write land before T0. The big receiver cannot fill inside the window, so neither
# the cell's 500,000 store nor the neighbour's room clips the 4,000-a-tick rate.
ctl wait 2 >/dev/null
cell_state "$SX" 101 85
T0=$T; E0=$LOCAL; R0=$(energy_of "$((SX + 1))" 101 85)
ctl wait 4 >/dev/null
cell_state "$SX" 101 85
DT=$((T - T0)); DE=$((E0 - LOCAL))
echo "  over $DT ticks: cell $E0 -> $LOCAL FE (-$DE)"
[ "$DT" -ge 6 ] || fail "only $DT ticks passed; the window is too small to assert"
[ "$DE" = $((4000 * DT)) ] \
    || fail "the cell gave out $DE FE over $DT ticks, expected $((4000 * DT)): tier3MaxRFPerTick is 4,000 (a pair is 5,000)"
# The receiver took the FE the rate assertion measured. Conservation across two sequential reads
# is not assertable while the store moves (phase Z proves it at rest); here the rate is the point.
side_set "$SX" 101 85 east none
R1=$(energy_of "$((SX + 1))" 101 85)
[ "$R1" -gt 0 ] || fail "the receiver never took any FE: it still holds $R1"
echo "  the lone tier-3 cell pushed 4,000 a tick into the receiver ($R1 FE and rising)"

echo "== BW: a pair moves 5,000 a side — the 25 % per extra cell, in game =="
give_cell "$CELL" 0
place_held "$SX" 101 87 "$CELL"
give_cell "$CELL3" 500000
place_held "$SX" 101 88 "$CELL3"
cell_state "$SX" 101 88
expect_tier 3
expect_cells 2
expect_network 500000 20500000
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 88 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 88 $BIG_RECEIVER" >/dev/null
ctl wait 4 >/dev/null
cell_state "$SX" 101 88
side_set "$SX" 101 88 east output
# Let the mode write land, as in BV; the big receiver has room for the whole window.
ctl wait 2 >/dev/null
cell_state "$SX" 101 88
T0=$T; E0=$LOCAL; R0=$(energy_of "$((SX + 1))" 101 88)
ctl wait 1 >/dev/null
cell_state "$SX" 101 88
DT=$((T - T0)); DE=$((E0 - LOCAL))
echo "  over $DT ticks: pair $E0 -> $LOCAL FE (-$DE)"
[ "$DT" -ge 5 ] || fail "only $DT ticks passed; the window is too small to assert"
[ "$DE" = $((5000 * DT)) ] \
    || fail "the pair gave out $DE FE over $DT ticks, expected $((5000 * DT)): 4,000 + 25 %"
side_set "$SX" 101 88 east none
R1=$(energy_of "$((SX + 1))" 101 88)
[ "$R1" -gt 0 ] || fail "the receiver never took any FE: it still holds $R1"
echo "  a cell3 with one extra cell moves 5,000 a side into the receiver ($R1 FE and rising)"

echo "== BX: the carried core3 recipe crafts nothing here, and an unknown id is refused =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
for item in minecraft:diamond minecraft:emerald minecraft:redstone_block minecraft:redstone "$STONE"; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 8 >/dev/null
TX10=$((SX + 4)); TY10=101; TZ10=88
open_crafting_table "$TX10" "$TY10" "$TZ10"
# "sds"/"rRr"/"ses": stones stand where the parent's rftoolsbase:dimensionalshard belongs.
place_one "$STONE" 100
place_one minecraft:diamond 101
place_one "$STONE" 102
place_one minecraft:redstone 103
place_one minecraft:redstone_block 104
place_one minecraft:redstone 105
place_one "$STONE" 106
place_one minecraft:emerald 107
place_one "$STONE" 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  power_core3's recipe with stones where the parent's dimensional shard belongs: '$RESULT'" >&2
[ "$RESULT" = "empty" ] || fail "the core3 recipe crafted $RESULT without the parent's dimensional shard"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl command "clear @s" >/dev/null
ctl command "give @s $CORE3" >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count "$CORE3")" = 1 ] \
    || fail "the carried power_core3 item is not registered: $(ctl inventory | jq -c '{hotbar,main}')"
ctl command "item replace entity @s hotbar.0 with rftoolspower:cell4" >/dev/null || true
ctl wait 6 >/dev/null
UNKNOWN=$(ctl inventory | jq -r '[.hotbar[], .main[] | select(.item == "rftoolspower:cell4")] | length')
[ "$UNKNOWN" = 0 ] || fail "an unknown fourth tier found its way into the inventory"
ctl messages 8 | jq -r '.chat[]' | grep -qi "unknown item\|No such item\|Unknown item" \
    || fail "the game did not refuse rftoolspower:cell4: $(ctl messages 8 | jq -c '.chat')"
echo "  the core3 item is carried, a cell4 id is refused, and the core3 recipe needs the parent"
}

# The charge-item slot is a function so `SELFTEST=charge` can run just its rate inversion and exit 1
# without replaying the 29 older phases before reaching it.
chargeitem_phases() {
# --- the charge-item slot (slice 11) -----------------------------------------
# Upstream `handleChargingItem`: `min(CHARGEITEMPERTICK, stored)` — 1,000 FE a tick from
# CoalGeneratorConfig — inserted into the charge-slot item's `Capabilities.Energy.ITEM` handler and
# consumed from the generator's own store. A powercell item answers that capability with the energy
# int in its `minecraft:block_entity_data` component, the same store a placed cell reads.

echo "== BY: a powercell item in the charge slot takes exactly 1,000 FE a tick out of the store =="
ctl close >/dev/null 2>&1 || true
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
CX=$SX; CY=101; CZ=40   # the main arena floor reaches z=48; this row is clear
# Stand in the row first: a setblock in an unloaded chunk lands nothing, and the player would fall
# through the missing floor before the placement (the cell arena's trap).
ctl command "execute in minecraft:the_end run tp @s $((CX - 2)).5 103 $CZ.5" >/dev/null
ctl wait 20 >/dev/null
ctl setblock "$CX" 100 "$CZ" minecraft:stone >/dev/null
ctl setblock "$CX" "$CY" "$CZ" minecraft:air >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$CX" 100 "$CZ")" = minecraft:stone ] || fail "no floor under the charge generator at $CX,100,$CZ"
# A seeded store, no fuel and no adjacent energy block: nothing generates and nothing is pushed,
# so every FE the item gains must have left this store through the charge slot.
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:0,burn_max:0,energy:100000}]" >/dev/null
ctl wait 4 >/dev/null
place_held "$CX" "$CY" "$CZ" "$BLOCK" || fail "the seeded generator did not place at $CX,$CY,$CZ"
info "$CX" "$CY" "$CZ"
[ "$ENERGY" = 100000 ] || fail "the seeded generator holds $ENERGY FE, expected 100000"
[ "$CHARGE_ITEM" = empty ] || fail "a fresh generator already has a charge item: '$CHARGE_ITEM'"
click_with "$CX" "$CY" "$CZ" "$CELL"
info "$CX" "$CY" "$CZ"
[ "$CHARGE_ITEM" = "$CELL" ] || fail "the right click did not put the cell in the charge slot: '$CHARGE_ITEM'"
# The item's own energy component, as the SDK's ITEM_ENERGY handler reads it. The level tick
# charges it during the click and this reply's latency, so it need not be zero yet: the rate below
# is measured between the two replies' own t= values, not from insertion.
Y_T0=$T; Y_FE0=$CHARGE_FE; Y_E0=$ENERGY
ctl wait 30 >/dev/null
info "$CX" "$CY" "$CZ"
Y_DT=$((T - Y_T0)); Y_DFE=$((CHARGE_FE - Y_FE0)); Y_DE=$((ENERGY - Y_E0))
[ "$Y_DT" -ge 20 ] || fail "the two replies name only $Y_DT ticks; the window is too small to assert"
if [ "$SELFTEST_CHARGE" = 1 ]; then
    echo "(selftest: asserting the charge rate is 2,000 FE a tick, not the artefact's 1,000)"
    [ "$Y_DFE" = $((2000 * Y_DT)) ] \
        || fail "selftest: the item gained $Y_DFE FE over $Y_DT ticks ($((Y_DFE / Y_DT)) a tick), so asserting 2,000 a tick fails — the assertion is alive"
fi
[ "$Y_DFE" = $((1000 * Y_DT)) ] \
    || fail "the charge item gained $Y_DFE FE over $Y_DT ticks ($((Y_DFE / Y_DT)) a tick), expected 1,000 x $Y_DT = $((1000 * Y_DT))"
[ "$Y_DE" = $((0 - Y_DFE)) ] \
    || fail "the generator's store changed by $Y_DE FE while the item gained $Y_DFE; the slot must pay exactly what the item took, never feed the generator"
echo "  the item's component rose $Y_DFE FE over $Y_DT ticks (1,000 x dt) and the store fell by exactly the same"

echo "== BZ: a stone is refused in the charge slot and stays in the inventory =="
BX=$SX; BY=101; BZZ=42
ctl close >/dev/null 2>&1 || true
ctl command "execute in minecraft:the_end run tp @s $((BX - 2)).5 103 $BZZ.5" >/dev/null
ctl wait 20 >/dev/null
ctl setblock "$BX" 100 "$BZZ" minecraft:stone >/dev/null
ctl setblock "$BX" "$BY" "$BZZ" minecraft:air >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$BX" 100 "$BZZ")" = minecraft:stone ] || fail "no floor under the refusal generator at $BX,100,$BZZ"
hold "$BLOCK"
ctl look-at-block "$BX" 100 "$BZZ" up >/dev/null \
    || fail "cannot aim at the floor under $BX,$BY,$BZZ"
place_block "$BX" "$BY" "$BZZ" "$BLOCK" \
    || fail "ctl place at $BX,$BY,$BZZ failed: $PLACE_REPLY"
info "$BX" "$BY" "$BZZ"
[ "$CHARGE_ITEM" = empty ] || fail "a fresh generator already has a charge item: '$CHARGE_ITEM'"
ctl command "item replace entity @s hotbar.0 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((BX - 2)).5 101 $BZZ.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at "$BX.5" 101.5 "$BZZ.5" >/dev/null || fail "cannot aim at the generator at $BX,$BY,$BZZ"
ctl interact "$BX" "$BY" "$BZZ" >/dev/null
ctl wait 10 >/dev/null
info "$BX" "$BY" "$BZZ"
[ "$CHARGE_ITEM" = empty ] || fail "the stone was accepted into the charge slot: '$CHARGE_ITEM'"
[ "$CHARGE_FE" = 0 ] || fail "a refused stone somehow holds $CHARGE_FE FE"
SERVER=$(server_inventory)
case "$SERVER" in
    *'"minecraft:stone"'*) ;;
    *) fail "the server lost the stone: a refused click must change nothing ($SERVER)" ;;
esac
for cell in "$((BX - 1)) 101 $BZZ" "$BX 102 $BZZ" "$BX 101 $((BZZ + 1))"; do
    [ "$(block_name $cell)" = minecraft:air ] \
        || fail "the refused stone was placed against the generator at $cell ($(block_name $cell))"
done
echo "  a stone is refused, kept on the server and nothing is placed against the machine"
}

if [ "$SELFTEST_CELL3" = 1 ]; then
    cell3_phases
    fail "selftest: the tier-3 capacity inversion did not fail"
fi

echo "== U: a fresh cell1 is empty, alone in its network, and all six faces are NONE =="
give_cell "$CELL" 0
place_held "$SX" 101 48 "$CELL"
cell_state "$SX" 101 48
expect_tier 1
expect_cells 1
expect_local 0
expect_network 0 500000
expect_sides "none,none,none,none,none,none"
[ "$(energy_of "$SX" 101 48)" = 0 ] || fail "a fresh cell's saved energy is not 0"
echo "  a fresh cell1: local 0/500000, one cell in the network, six NONE faces"

echo "== V: a fresh cell refuses the push (its west face is NONE) =="
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:0,burn_max:0,energy:100000}]" >/dev/null
ctl wait 8 >/dev/null
place_held "$((SX - 1))" 101 48 "$BLOCK"
info "$((SX - 1))" 101 48
expect_energy 100000
ctl wait 40 >/dev/null
cell_state "$SX" 101 48
expect_local 0
info "$((SX - 1))" 101 48
expect_energy 100000
if [ "$SELFTEST" = 1 ]; then
    echo "(selftest: asserting the NONE face took the generator's FE)"
    [ "$LOCAL" != 0 ] || fail "selftest: the cell's NONE face took nothing in 40 ticks, so the assertion is alive"
fi
echo "  40 ticks against a 100,000 FE generator: the cell still holds 0 and the generator 100,000"

echo "== W: with its west face INPUT the cell takes exactly 250 FE a tick =="
side_set "$SX" 101 48 west input
expect_sides "none,none,none,none,input,none"
cell_state "$SX" 101 48
T0=$T; E0=$LOCAL
info "$((SX - 1))" 101 48
GT0=$T; GE0=$ENERGY
ctl wait 20 >/dev/null
cell_state "$SX" 101 48
DT=$((T - T0))
DE=$((LOCAL - E0))
echo "  over $DT ticks: cell $E0 -> $LOCAL FE (+$DE)"
[ "$DT" -ge 10 ] || fail "only $DT ticks passed; the window is too small to assert"
[ "$DE" = $((250 * DT)) ] \
    || fail "the cell took $DE FE over $DT ticks, expected exactly $((250 * DT)): tier1MaxRFPerTick is 250 a side a tick, not the generator's 2,000"
info "$((SX - 1))" 101 48
GDT=$((T - GT0)); GDROP=$((GE0 - ENERGY))
echo "  over $GDT ticks: generator $GE0 -> $ENERGY FE (-$GDROP)"
[ "$GDT" -ge 10 ] || fail "only $GDT generator ticks passed; the window is too small to assert"
[ "$GDROP" = $((250 * GDT)) ] \
    || fail "the generator lost $GDROP FE over $GDT ticks, expected $((250 * GDT)): it keeps the 1,750 a tick the cell refuses"
echo "  the tier-1 cap is upstream's: 250 a tick reaches the cell, the rest stays in the generator"
ctl wait 420 >/dev/null
cell_state "$SX" 101 48
expect_local 100000
info "$((SX - 1))" 101 48
expect_energy 0
echo "  the generator's 100,000 FE arrived: cell 100,000, generator 0"

echo "== X: a second cell1 beside it shares one network; a cell with a gap does not =="
give_cell "$CELL" 1000
place_held "$SX" 101 54 "$CELL"
give_cell "$CELL" 2000
place_held "$SX" 101 55 "$CELL"
cell_state "$SX" 101 54
expect_cells 2
expect_local 1000
expect_network 3000 1000000
cell_state "$SX" 101 55
expect_cells 2
expect_local 2000
expect_network 3000 1000000
give_cell "$CELL" 4000
place_held "$SX" 101 57 "$CELL"
cell_state "$SX" 101 57
expect_cells 1
expect_local 4000
expect_network 4000 500000
echo "  adjacent (54/55): both read the 3,000/1,000,000 network; with a gap (57): its own 4,000/500,000"

echo "== Y: a cell2 beside a cell1 joins the same network (adjacency, not tier) =="
give_cell "$CELL" 5000
place_held "$SX" 101 60 "$CELL"
give_cell "$CELL2"
place_held "$SX" 101 61 "$CELL2"
cell_state "$SX" 101 60
expect_cells 2
expect_local 5000
expect_network 5000 4500000
cell_state "$SX" 101 61
expect_cells 2
expect_local 0
expect_network 5000 4500000
give_cell "$CELL2"
place_held "$SX" 101 63 "$CELL2"
cell_state "$SX" 101 63
expect_cells 1
expect_local 0
expect_network 0 4000000
echo "  cell1+cell2 share 5,000/4,500,000; the cell2 with a gap is its own 4,000,000"

echo "== Z: an OUTPUT face pushes the network's FE into a neighbour =="
give_cell "$CELL" 100000
place_held "$SX" 101 68 "$CELL"
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 68 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 68 $RECEIVER" >/dev/null
ctl wait 4 >/dev/null
[ "$(block_name "$((SX + 1))" 101 68)" = "$RECEIVER" ] || fail "the harness receiver did not place at $((SX + 1)),101,68"
side_set "$SX" 101 68 east output
expect_sides "none,none,none,none,none,output"
cell_state "$SX" 101 68
T0=$T; E0=$LOCAL
ctl wait 20 >/dev/null
cell_state "$SX" 101 68
DT=$((T - T0))
DE=$((E0 - LOCAL))
echo "  over $DT ticks: cell $E0 -> $LOCAL FE (-$DE)"
[ "$DT" -ge 10 ] || fail "only $DT ticks passed; the window is too small to assert"
[ "$DE" = $((250 * DT)) ] \
    || fail "the cell gave out $DE FE over $DT ticks, expected exactly $((250 * DT)) (tier1MaxRFPerTick)"
# Stop the push before reading the receiver: two stores that are still moving are read a few
# ticks apart, so a conservation check across them needs both at rest.
side_set "$SX" 101 68 east none
cell_state "$SX" 101 68
STILL=$LOCAL
R1=$(energy_of "$((SX + 1))" 101 68)
[ "$R1" -gt 0 ] || fail "the OUTPUT face never reached the receiver: it still holds $R1 FE"
[ $((STILL + R1)) = 100000 ] \
    || fail "at rest the cell ($STILL) and the receiver ($R1) hold $((STILL + R1)) FE between them, not the 100,000 that was seeded"
echo "  the cell pushed 250 FE a tick out of its OUTPUT face; at rest the two stores still add to 100,000"

echo "== AA: a cell keeps its store and its face modes across save + relaunch =="
give_cell "$CELL" 7000
place_held "$SX" 101 74 "$CELL"
side_set "$SX" 101 74 west input
cell_state "$SX" 101 74
SAVED=$LOCAL
ctl save >/dev/null
ctl wait 10 >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 2
launch
ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 74.5" >/dev/null
ctl wait 40 >/dev/null
[ "$(block_name "$SX" 101 74)" = "$CELL" ] || fail "the cell did not survive the relaunch"
cell_state "$SX" 101 74
[ "$LOCAL" -ge "$SAVED" ] || fail "after the relaunch the cell holds $LOCAL FE, was $SAVED before the save"
expect_sides "none,none,none,none,input,none"
echo "  after save + relaunch: $LOCAL/$LCAP FE, west face still input"

echo "== AB: a broken cell carries its own store =="
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
give_cell "$CELL" 3000
place_held "$SX" 101 78 "$CELL"
cell_state "$SX" 101 78
expect_local 3000
break_block "$SX" 101 78 minecraft:iron_pickaxe
pick_up_item "$SX" 101 78 "$CELL"
DROP_LINE=$(held_item_line_for "$CELL")
[ -n "$DROP_LINE" ] || fail "no /data get reply for the picked-up cell: $(ctl messages 8 | jq -c '.chat')"
echo "  $DROP_LINE" >&2
DROP=$(python3 "$PORT/tools/parse_drop.py" "$DROP_LINE" 3000 rftoolspower:cell1_block_entity) || true
eval "$DROP"
[ "${ok:-0}" = 1 ] || fail "the dropped cell does not carry 3,000 FE: $DROP_LINE"
echo "  the item carries $carried FE"
place_held "$SX" 101 78 "$CELL"
cell_state "$SX" 101 78
[ "$LOCAL" -ge 3000 ] || fail "the placed-back cell holds $LOCAL FE, expected at least 3,000"
echo "  placed back at $LOCAL FE"

echo "== AC: the power core crafts, and the cell's recipe needs the parent's machine frame =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
for item in minecraft:diamond minecraft:redstone minecraft:redstone_block; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 8 >/dev/null
TX=$((SX + 4)); TY=101; TZ=78
open_crafting_table "$TX" "$TY" "$TZ"
D0=$(held_count minecraft:diamond); R0=$(held_count minecraft:redstone); B0=$(held_count minecraft:redstone_block)
# " d " / "rRr" / " r ": a diamond over a redstone block, redstone around it.
place_one minecraft:diamond 101
place_one minecraft:redstone 103
place_one minecraft:redstone_block 104
place_one minecraft:redstone 105
place_one minecraft:redstone 107
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  the power core's recipe: '$RESULT'" >&2
[ "$RESULT" = "$CORE" ] || fail "the power core's recipe made '$RESULT'"
# The output slot puts the craft on the cursor; a second click stores it in the hotbar.
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count "$CORE")" = 1 ] || fail "the crafted core is not in the inventory: $(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
LEFT=$(ctl screen | jq '[.slots[]? | select(.slot >= 100 and .slot <= 108 and .item != null)] | length')
[ "$LEFT" = 0 ] || fail "the crafting grid still holds $LEFT ingredients after the craft"
D1=$(held_count minecraft:diamond); R1=$(held_count minecraft:redstone); B1=$(held_count minecraft:redstone_block)
[ $((D0 - D1)) = 1 ] || fail "the core's diamond was not consumed ($D0 -> $D1)"
[ $((R0 - R1)) = 3 ] || fail "the core's three redstones were not consumed ($R0 -> $R1)"
[ $((B0 - B1)) = 1 ] || fail "the core's redstone block was not consumed ($B0 -> $B1)"
echo "  the core crafted once and its diamond, redstone block and three redstones were consumed"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl command "clear @s" >/dev/null
for item in minecraft:redstone minecraft:stone "$CORE"; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 8 >/dev/null
ctl interact "$TX" "$TY" "$TZ" >/dev/null || fail "the crafting table did not take the second click"
ctl wait 6 >/dev/null
# "rKr" / "KFK" / "rKr" with a stone where `rftoolsbase:machine_frame` belongs.
place_one minecraft:redstone 100
place_one "$CORE" 101
place_one minecraft:redstone 102
place_one "$CORE" 103
place_one minecraft:stone 104
place_one "$CORE" 105
place_one minecraft:redstone 106
place_one "$CORE" 107
place_one minecraft:redstone 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  cell1's recipe with a stone where rftoolsbase:machine_frame belongs: '$RESULT'" >&2
[ "$RESULT" = "empty" ] || fail "a stone in the machine frame's cell crafted $RESULT"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
echo "  the machine frame is what cell1's recipe needs and RFToolsBase is not in this build"

echo "== AD: the side command's refusals are parsed replies, not the exit status =="
side_refused "$SX" 101 48 nowhere input face nowhere
side_refused "$SX" 101 48 west inputt mode inputt
say "rftoolspower side $SX 101 30 west input"
LINE=$(await_line "power cell there")
[ -n "$LINE" ] || fail "no refusal for a position with no cell: $(ctl messages 8 | jq -c '.chat')"
eval "$(python3 "$PORT/tools/parse_side.py" "$LINE")"
[ "${ok:-0}" = 1 ] || fail "the no-cell refusal did not parse: $LINE"
[ "$REFUSAL" = target ] || fail "a stone position answered '$REFUSAL', expected a no-cell refusal: $LINE"
echo "  $LINE"
echo "  a bad face, a bad mode and a position with no cell are three parsed refusals"

# --- the endergenic generator and the pearl injector ---------------------
# Upstream's `EndergenicTileEntity` (1.21-7.0.6): a generator charges through modes 1..15 on a
# redstone pulse, and a pearl fired at it from another generator pays `RF_PER_HIT[mode] *
# powergenFactor` when it lands inside that window — and nothing when it lands at idle, where the
# pearl is lost. A pearl that lands starts a hold that costs 500 FE a tick. The pearl injector
# fires one pearl into the generator it is mounted on, on its own redstone pulse.
#
# The rows below z=92 are this slice's; the earlier slices' arena ends at z=90. Two generators are
# the minimum upstream's own tooltip names ("you need at least two generators for this to work"),
# and the link is the wrench's, set here by `/rftoolspower enderlink` — the harness's stand-in for
# the smart wrench the parent port does not carry.
ENDER=rftoolspower:endergenic
INJECTOR=rftoolspower:pearl_injector
ENDERGENIC_ENTITY=rftoolspower:endergenic_block_entity
# `EndergenicTileEntity.rfPerHit` and `powergenFactor`: the gain the leg checks against the mode it
# reads from the reply.
RF_PER_HIT=(0 100 150 200 400 800 1600 3200 6400 8000 12800 8000 6400 2500 1000 100)
POWERGEN_FACTOR=2

ender_arena() {
    ctl command "execute in minecraft:the_end run tp @s $((SX)).5 101 106.5" >/dev/null
    ctl wait 40 >/dev/null
    local attempt
    for attempt in 1 2 3; do
        ctl command "execute in minecraft:the_end run fill $((SX - 6)) 100 92 $((SX + 8)) 100 124 minecraft:stone" >/dev/null
        ctl wait 6 >/dev/null
        [ "$(block_name "$SX" 100 106)" = "minecraft:stone" ] && break
        echo "  the endergenic arena floor fill did not land (attempt $attempt); waiting" >&2
        ctl wait 40 >/dev/null
    done
    [ "$(block_name "$SX" 100 106)" = "minecraft:stone" ] || fail "the endergenic arena floor is not stone"
    ctl command "execute in minecraft:the_end run fill $((SX - 6)) 101 92 $((SX + 8)) 108 124 minecraft:air" >/dev/null
    ctl wait 8 >/dev/null
    [ "$(block_name "$SX" 101 106)" = "minecraft:air" ] || fail "the endergenic arena air fill did not land"
    ctl command "gamemode creative" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl wait 4 >/dev/null
}

ender_state() { # ender_state X Y Z — the `/rftoolspower endergenic` line, parsed
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower endergenic $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower endergenic reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_ender.py" "$line" --nonce "$NONCE")"
    [ "${ok:-0}" = 1 ] || fail "the endergenic line did not parse: $line"
    echo "  $line" >&2
    echo "  parsed: energy=$ENERGY/$ECAP charging=$CHARGING gained=$GAINED spent=$SPENT arrived=$ARRIVED reason=$REASON dest=$DEST rfpt=$RFPT lost5=$LOST5 launched5=$LAUNCHED5 chances5=$CHANCES5 win_ticks=$WIN_TICKS" >&2
}

injector_state() { # injector_state X Y Z — the `/rftoolspower injector` line, parsed
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower injector $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower injector reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_injector.py" "$line" --nonce "$NONCE")"
    [ "${ok:-0}" = 1 ] || fail "the injector line did not parse: $line"
    echo "  $line" >&2
    echo "  parsed: pearls=$PEARLS generator=$GENERATOR" >&2
}

give_ender() { # give_ender [ENERGY] — a generator item, optionally carrying a store
    ctl command "clear @s" >/dev/null
    if [ -n "${1:-}" ]; then
        ctl command "give @s $ENDER[minecraft:block_entity_data={id:\"$ENDERGENIC_ENTITY\",energy:$1}]" >/dev/null
    else
        ctl command "give @s $ENDER" >/dev/null
    fi
    ctl wait 8 >/dev/null
}

give_injector() {
    ctl command "clear @s" >/dev/null
    ctl command "give @s $INJECTOR" >/dev/null
    ctl wait 8 >/dev/null
}

# The injector sits on top of its generator; its front is pinned up so the generator behind it is
# the block below. `ctl place` exercises `state_for_placement` first (the block is placed from its
# item), then the state is set explicitly — the `aim_monitor` precedent: the placement context's
# face is the game's, not the harness's, and the direction is what the phase needs.
# The injector stands on the floor beside its generator, its front away from it (upstream's
# `getFacingFromEntity`: the front faces the placer, so the generator is behind it). It is placed
# from its item — `state_for_placement` runs — and then the front is pinned: `ctl place`'s
# placement yaw is the game's, not the player's (the monitor phases found this on 2026-11-21).
place_injector() { # place_injector X Y Z FACE
    local x=$1 y=$2 z=$3 face=${4:-east}
    ctl command "execute in minecraft:the_end run setblock $x $y $z minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    # Approach from the generator's far side: the block being aimed at must not be shadowed.
    ctl command "execute in minecraft:the_end run tp @s $((x + 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl select "$INJECTOR" >/dev/null
    ctl wait 2 >/dev/null
    ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null \
        || fail "cannot aim at the floor under $x,$y,$z: $(ctl block "$x" $((y - 1)) "$z" | jq -c '.')"
    place_block "$x" "$y" "$z" "$INJECTOR" \
        || fail "ctl place $INJECTOR at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 4 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$INJECTOR" ] || fail "the injector is not at $x,$y,$z"
    echo "  injector: $(ctl block "$x" "$y" "$z" | jq -r '.state')" >&2
    local state
    state=$(ctl block "$x" "$y" "$z" | jq -r '.state')
    case "$state" in
        *facing="$face"*) ;;
        *)
            ctl command "execute in minecraft:the_end run setblock $x $y $z $INJECTOR[facing=$face]" >/dev/null
            ctl wait 4 >/dev/null
            state=$(ctl block "$x" "$y" "$z" | jq -r '.state')
            echo "  (the placement's front was '$state'; pinned to facing=$face)" >&2
            ;;
    esac
    case "$state" in
        *facing="$face"*) ;;
        *) fail "the injector's front is '$state', expected facing=$face" ;;
    esac
}

# One atomic redstone pulse: a fill places every cell in the same tick, so two blocks see the same
# rising edge (one command per block would let them fire on different ticks).
pulse_fill() { # pulse_fill X1 Y1 Z1 X2 Y2 Z2
    ctl command "execute in minecraft:the_end run fill $1 $2 $3 $4 $5 $6 minecraft:redstone_block" >/dev/null
    ctl wait 3 >/dev/null
    ctl command "execute in minecraft:the_end run fill $1 $2 $3 $4 $5 $6 minecraft:air" >/dev/null
    ctl wait 3 >/dev/null
}

link() { # link X Y Z DX DY DZ
    local line
    say "rftoolspower enderlink $1 $2 $3 $4 $5 $6"
    line=$(await_line "Endergenic link at $1,$2,$3")
    [ -n "$line" ] || fail "no link reply for $1,$2,$3 -> $4,$5,$6: $(ctl messages 8 | jq -c '.chat')"
    echo "  $line" >&2
}

# One ender pearl into the injector from a survival click, so it leaves the hand.
pearl_into_injector() { # pearl_into_injector X Y Z
    local x=$1 y=$2 z=$3
    ctl command "gamemode survival" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "give @s minecraft:ender_pearl 1" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x + 2)).5 $y $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
    ctl interact "$x" "$y" "$z" >/dev/null
    ctl wait 8 >/dev/null
    # One `interact` delivers two uses, the second with an empty hand once the pearl left it:
    # the injector's empty-hand use opens its menu now (slice 43), so close it before the next
    # command (the infuser's click helper does the same).
    close_any_screen
    injector_state "$x" "$y" "$z"
    [ "$PEARLS" = 1 ] || fail "the pearl click left $PEARLS pearls in the injector at $x,$y,$z"
    [ "$(held_count minecraft:ender_pearl)" = 0 ] || fail "the pearl stayed in the hand after the click"
    ctl command "gamemode creative" >/dev/null
    ctl wait 4 >/dev/null
}

expect_ender_energy() { [ "$ENERGY" = "$1" ] || fail "the endergenic holds $ENERGY FE, expected $1"; }
expect_charging() { [ "$CHARGING" = "$1" ] || fail "the endergenic's charging mode is $CHARGING, expected $1"; }

# `/rftoolspower endergenicui X Y Z <nonce>`: the endergenic menu's data slots, what its screen
# draws, parsed. EUI_ENERGY/EUI_CAPACITY are the bar scaled back to FE; EUI_RFPT/EUI_LOST/
# EUI_LAUNCHED/EUI_CHANCES are the four 5-second statistics.
endergenicui() { # endergenicui X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower endergenicui $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower endergenicui reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_enderui.py" "$line" --nonce "$NONCE")"
    [ "${ok:-0}" = 1 ] || fail "the endergenicui line did not parse: $line"
    echo "  $line" >&2
    echo "  parsed: energy=$EUI_ENERGY capacity=$EUI_CAPACITY rfpt=$EUI_RFPT lost=$EUI_LOST launched=$EUI_LAUNCHED chances=$EUI_CHANCES" >&2
}

# Open a placed endergenic's menu as an empty-hand right click does and read its geometry: the
# window dump (one container slot, 36 player slots) and the screen origin from the slot-9 widget.
# Retried for the reason FJ/FK are: the menu-open packet can lag the interaction.
open_endergenic_gui() { # open_endergenic_gui X Y Z
    local x=$1 y=$2 z=$3 attempt rect
    ctl command "item replace entity @s hotbar.1 with minecraft:air" >/dev/null
    ctl wait 2 >/dev/null
    ctl select 2 >/dev/null
    ctl wait 2 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    for attempt in 1 2 3; do
        ctl look-at "$x.5" 101.5 "$z.5" >/dev/null || fail "cannot aim at the endergenic at $x,101,$z"
        ctl interact "$x" 101 "$z" >/dev/null 2>&1 || true
        ctl wait 10 >/dev/null
        GUI_SCREEN=$(ctl screen)
        [ "$(echo "$GUI_SCREEN" | jq -r '.screen')" = container ] && break
        echo "  the endergenic's menu did not open on attempt $attempt ($GUI_SCREEN); retrying" >&2
        ctl wait 20 >/dev/null
    done
    echo "$GUI_SCREEN" | jq -e '.screen == "container"' >/dev/null || fail "no container screen opened: $GUI_SCREEN"
    echo "$GUI_SCREEN" | jq -e '.title[0].text | startswith("Endergenic")' >/dev/null \
        || fail "the opened screen is not the endergenic's: $(echo "$GUI_SCREEN" | jq -c '.title')"
    FL_SLOTS=$(echo "$GUI_SCREEN" | jq '[.slots[]? | select(.slot == 300)] | length')
    [ "$FL_SLOTS" = 1 ] || fail "the endergenic menu shows $FL_SLOTS of its one slot: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot >= 300)]')"
    FL_PLAYER=$(echo "$GUI_SCREEN" | jq '[.slots[]? | select(.slot < 300)] | length')
    [ "$FL_PLAYER" = 36 ] || fail "the endergenic menu shows $FL_PLAYER player slots, expected 36"
    echo "  the screen opened with slot 300 and $(echo "$GUI_SCREEN" | jq '.slots | length') slots in all" >&2
    FL_UI=$(ctl ui)
    rect=$(jq -c '[.widgets[] | select(.id == "slot-9") | .bounds][0]' <<<"$FL_UI")
    [ "$rect" != null ] || { echo "$FL_UI" >&2; fail "the endergenic screen has no slot-9 widget"; }
    FL_OX=$(jq -r '.[0] - 8 | floor' <<<"$rect")
    FL_OY=$(jq -r '.[1] - 84 | floor' <<<"$rect")
    echo "  screen origin $FL_OX,$FL_OY" >&2
}

# Open a placed injector's menu as an empty-hand right click does and read its geometry: the
# window dump (eighteen pearl slots, 36 player slots) and the screen origin from the slot-9
# widget (playerSlots(10, 70)). Retried for the reason FL is: the menu-open packet can lag.
open_injector_gui() { # open_injector_gui X Y Z
    local x=$1 y=$2 z=$3 attempt rect
    ctl command "item replace entity @s hotbar.1 with minecraft:air" >/dev/null
    ctl wait 2 >/dev/null
    ctl select 2 >/dev/null
    ctl wait 2 >/dev/null
    # Stand east of the injector: its generator sits west, so the interaction ray is never
    # shadowed by the block between the player and the machine (the FL helper stands where
    # nothing intervenes).
    ctl command "execute in minecraft:the_end run tp @s $((x + 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    for attempt in 1 2 3; do
        ctl look-at "$x.5" 101.5 "$z.5" >/dev/null || fail "cannot aim at the injector at $x,101,$z"
        ctl interact "$x" 101 "$z" >/dev/null 2>&1 || true
        ctl wait 10 >/dev/null
        GUI_SCREEN=$(ctl screen)
        [ "$(echo "$GUI_SCREEN" | jq -r '.screen')" = container ] && break
        echo "  the injector's menu did not open on attempt $attempt ($GUI_SCREEN); retrying" >&2
        ctl wait 20 >/dev/null
    done
    echo "$GUI_SCREEN" | jq -e '.screen == "container"' >/dev/null || fail "no container screen opened: $GUI_SCREEN"
    echo "$GUI_SCREEN" | jq -e '.title[0].text | startswith("Pearl Injector")' >/dev/null \
        || fail "the opened screen is not the injector's: $(echo "$GUI_SCREEN" | jq -c '.title')"
    FM_SLOTS=$(echo "$GUI_SCREEN" | jq '[.slots[]? | select(.slot >= 300 and .slot <= 317)] | length')
    [ "$FM_SLOTS" = 18 ] || fail "the injector menu shows $FM_SLOTS of its eighteen pearl slots: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot >= 300)]')"
    FM_PLAYER=$(echo "$GUI_SCREEN" | jq '[.slots[]? | select(.slot < 300)] | length')
    [ "$FM_PLAYER" = 36 ] || fail "the injector menu shows $FM_PLAYER player slots, expected 36"
    echo "  the screen opened with slots 300-317 and $(echo "$GUI_SCREEN" | jq '.slots | length') slots in all" >&2
    FM_UI=$(ctl ui)
    rect=$(jq -c '[.widgets[] | select(.id == "slot-9") | .bounds][0]' <<<"$FM_UI")
    [ "$rect" != null ] || { echo "$FM_UI" >&2; fail "the injector screen has no slot-9 widget"; }
    FM_OX=$(jq -r '.[0] - 10 | floor' <<<"$rect")
    FM_OY=$(jq -r '.[1] - 70 | floor' <<<"$rect")
    echo "  screen origin $FM_OX,$FM_OY" >&2
}

echo "== AE: a generator, its destination and the injector that feeds the link =="
ender_arena
for z in 94 97; do
    ctl command "execute in minecraft:the_end run setblock $SX 101 $z minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 $z minecraft:air" >/dev/null
done
ctl wait 4 >/dev/null
# The injector first (placed with nothing to its east), then the source west of it, then the
# destination three blocks south: A -> B is a 2-tick flight, ((int)(3/3)+1).
give_injector
place_injector "$((SX + 1))" 101 94 east
give_ender
place_held "$SX" 101 94 "$ENDER"
give_ender
place_held "$SX" 101 97 "$ENDER"
injector_state "$((SX + 1))" 101 94
[ "$GENERATOR" = "$SX,101,94" ] || fail "the injector points at generator '$GENERATOR', expected $SX,101,94"
[ "$PEARLS" = 0 ] || fail "a fresh injector holds $PEARLS pearls"
link "$SX" 101 94 "$SX" 101 97
ender_state "$SX" 101 94
[ "$DEST" = "$SX,101,97" ] || fail "the source's link is $DEST, expected $SX,101,97"
[ "$DISTANCE" = 2 ] || fail "a three-block link is $DISTANCE ticks, expected 2 ((int)(3/3)+1)"
expect_ender_energy 0
ender_state "$SX" 101 97
expect_ender_energy 0
expect_charging 0
echo "  A links to B three blocks away (a 2-tick flight); both are empty and idle"

echo "== AF: a pearl that lands inside the window pays the hit table's amount =="
pearl_into_injector "$((SX + 1))" 101 94
# One fill pulses the injector and B on the same tick, through their top faces. It also covers the
# air above A, so A sees an edge too: A is idle, and it starts a charge the injector's fire resets.
pulse_fill $SX 102 94 $((SX + 1)) 102 97
ctl wait 20 >/dev/null
injector_state "$((SX + 1))" 101 94
[ "$PEARLS" = 0 ] || fail "the injector still holds $PEARLS pearls after its pulse"
ender_state "$SX" 101 94
[ "$FIRED" = 1 ] || fail "the source fired $FIRED pearls, expected 1"
ender_state "$SX" 101 97
[ "$ARRIVED" -ge 1 ] && [ "$ARRIVED" -le 15 ] \
    || fail "the pearl arrived at charging=$ARRIVED, outside the 1..15 window"
EXPECT=$(( RF_PER_HIT[ARRIVED] * POWERGEN_FACTOR ))
[ "$GAINED" = "$EXPECT" ] \
    || fail "the pearl paid $GAINED FE at mode $ARRIVED, expected $EXPECT (rfPerHit ${RF_PER_HIT[ARRIVED]} x $POWERGEN_FACTOR)"
[ "$ENERGY" = $(( GAINED - SPENT )) ] \
    || fail "the store is $ENERGY but the generator gained $GAINED and spent $SPENT holding"
[ $(( SPENT % 500 )) = 0 ] || fail "the hold cost $SPENT is not a multiple of the 500 a tick"
if [ "${SELFTEST_ENDER:-0}" = 1 ]; then
    echo "(selftest: asserting the pearl paid nothing)"
    [ "$GAINED" = 0 ] || fail "selftest: the pearl paid $GAINED FE at mode $ARRIVED, so the assertion is alive"
fi
echo "  the pearl landed at mode $ARRIVED and paid $GAINED FE (rfPerHit ${RF_PER_HIT[ARRIVED]} x $POWERGEN_FACTOR); holding spent $SPENT"
# Let the hold end (a big gain pays 500 a tick until the store cannot) so the monitor below reads a
# store at rest: two reads a few ticks apart of a moving store are not comparable.
for _ in 1 2 3 4 5 6 7 8 9 10 11 12; do
    [ "$CHARGING" = -1 ] || break
    ctl wait 10 >/dev/null
    ender_state "$SX" 101 97
done
[ "$CHARGING" != -1 ] || fail "the generator is still holding a pearl after 120 ticks"
# The endergenic's buffer is a real energy capability: a monitor facing B reads the same store.
place_monitor "$((SX + 1))" 101 97
aim_monitor "$((SX + 1))" 101 97 east
ctl wait 30 >/dev/null
ender_state "$SX" 101 97
monitor "$((SX + 1))" 101 97
expect_target "$ENDER"
[ "$STORED" = "$ENERGY" ] || fail "the monitor reads $STORED FE but the generator holds $ENERGY"
[ "$MAXE" = "$ECAP" ] || fail "the monitor reads capacity $MAXE, expected $ECAP"
[ "$IS_ENERGY" = 1 ] || fail "the endergenic did not answer the energy capability"
echo "  the monitor facing the generator reads its $ENERGY/$ECAP FE through the capability"

echo "== AG: a pearl that lands while the destination is idle is lost and pays nothing =="
for z in 108 111; do
    ctl command "execute in minecraft:the_end run setblock $SX 101 $z minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 $z minecraft:air" >/dev/null
done
ctl wait 4 >/dev/null
give_injector
place_injector "$((SX + 1))" 101 108 east
give_ender
place_held "$SX" 101 108 "$ENDER"
give_ender
place_held "$SX" 101 111 "$ENDER"
link "$SX" 101 108 "$SX" 101 111
pearl_into_injector "$((SX + 1))" 101 108
# Only the injector is pulsed: the destination never leaves idle, so the pearl has nowhere to land.
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 102 108 minecraft:redstone_block" >/dev/null
ctl wait 3 >/dev/null
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 102 108 minecraft:air" >/dev/null
ctl wait 24 >/dev/null
ender_state "$SX" 101 111
expect_ender_energy 0
[ "$GAINED" = 0 ] || fail "an idle destination paid $GAINED FE for a pearl it should have lost"
[ "$DROPPED" = 1 ] || fail "the destination dropped $DROPPED pearls, expected the one it lost"
[ "$REASON" = "Pearl arrived while idle" ] || fail "the drop reason is '$REASON', expected 'Pearl arrived while idle'"
[ "$ARRIVED" = -2 ] || fail "the destination records an arrival at mode $ARRIVED but paid nothing"
injector_state "$((SX + 1))" 101 108
[ "$PEARLS" = 0 ] || fail "the injector kept its pearl after the pulse"
ender_state "$SX" 101 108
[ "$FIRED" = 1 ] || fail "the source fired $FIRED pearls, expected 1"
echo "  the same shot outside the window: the pearl is lost, the destination gains 0 FE"

echo "== AH: a generator with no injector stays empty even while it charges =="
ctl command "execute in minecraft:the_end run setblock $SX 101 114 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
give_ender
place_held "$SX" 101 114 "$ENDER"
ender_state "$SX" 101 114
expect_ender_energy 0
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 114 minecraft:redstone_block" >/dev/null
ctl wait 3 >/dev/null
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 114 minecraft:air" >/dev/null
ctl wait 2 >/dev/null
ender_state "$SX" 101 114
[ "$CHARGING" -ge 1 ] && [ "$CHARGING" -le 15 ] \
    || fail "the pulse left the generator at charging=$CHARGING, expected a mode inside 1..15"
ctl wait 30 >/dev/null
ender_state "$SX" 101 114
expect_charging 0
expect_ender_energy 0
[ "$GAINED" = 0 ] || fail "a generator with no injector gained $GAINED FE"
[ "$FIRED" = 0 ] || fail "a generator with no injector fired $FIRED pearls"
echo "  a charge runs 1..15 and expires with no pearl: 0 FE, nothing fired"

echo "== AI: the endergenic pushes out and keeps its 2,000 FE reserve =="
ctl command "execute in minecraft:the_end run setblock $SX 101 117 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 117 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
give_ender 100000
place_held "$SX" 101 117 "$ENDER"
ender_state "$SX" 101 117
expect_ender_energy 100000
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 117 $RECEIVER" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$((SX + 1))" 101 117)" = "$RECEIVER" ] || fail "the harness receiver did not place beside the generator"
ctl wait 40 >/dev/null
ender_state "$SX" 101 117
expect_ender_energy 2000
R_ENDER=$(energy_of "$((SX + 1))" 101 117)
[ "$R_ENDER" = 98000 ] \
    || fail "the receiver holds $R_ENDER FE, expected 98,000: the generator pushes all but its 2,000 FE reserve"
echo "  the 100,000 FE store moved into the receiver and the generator kept exactly $ENERGY FE"

echo "== AJ: a broken endergenic carries its store on its item =="
ctl command "execute in minecraft:the_end run setblock $SX 101 120 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
give_ender 3000
place_held "$SX" 101 120 "$ENDER"
ender_state "$SX" 101 120
expect_ender_energy 3000
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
break_block "$SX" 101 120 minecraft:iron_pickaxe
pick_up_item "$SX" 101 120 "$ENDER"
DROP_LINE=$(held_item_line_for "$ENDER")
[ -n "$DROP_LINE" ] || fail "no /data get reply for the picked-up endergenic: $(ctl messages 8 | jq -c '.chat')"
echo "  $DROP_LINE" >&2
DROP=$(python3 "$PORT/tools/parse_drop.py" "$DROP_LINE" 3000 "$ENDERGENIC_ENTITY") || true
eval "$DROP"
[ "${ok:-0}" = 1 ] || fail "the dropped endergenic does not carry 3,000 FE: $DROP_LINE"
echo "  the item carries $carried FE"
place_held "$SX" 101 120 "$ENDER"
ender_state "$SX" 101 120
[ "$ENERGY" -ge 3000 ] || fail "the placed-back generator holds $ENERGY FE, expected at least 3,000"
[ "$DEST" = none ] || fail "the store's item carried the link ($DEST) as well; upstream copies the store only"
echo "  placed back at $ENERGY FE, with no link carried over"

echo "== AK: both endergenic recipes need the parent's machine frame, so neither crafts here =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
for item in minecraft:diamond minecraft:ender_pearl minecraft:stone; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 8 >/dev/null
TX=$((SX + 4)); TY=101; TZ=94
open_crafting_table "$TX" "$TY" "$TZ"
# "dod" / "ZFZ" / "dod": diamonds and ender pearls in the outer cells, stones where
# `rftoolsbase:infused_enderpearl` (Z) and `rftoolsbase:machine_frame` (F) belong.
for cell in 100 102 106 108; do place_one minecraft:diamond "$cell"; done
for cell in 101 107; do place_one minecraft:ender_pearl "$cell"; done
place_one "$STONE" 103
place_one "$STONE" 104
place_one "$STONE" 105
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  the endergenic recipe with stones where the parent's items belong: '$RESULT'" >&2
[ "$RESULT" = "empty" ] || fail "the endergenic recipe crafted $RESULT without the parent"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
# " C " / "rFr" / " H " with a chest for C, a stone for the machine frame, and a hopper for H.
ctl command "clear @s" >/dev/null
for item in minecraft:chest minecraft:redstone minecraft:hopper minecraft:stone; do
    ctl command "give @s $item 4" >/dev/null
done
ctl wait 8 >/dev/null
ctl interact "$TX" "$TY" "$TZ" >/dev/null || fail "the crafting table did not take the second click"
ctl wait 6 >/dev/null
place_one minecraft:chest 101
place_one minecraft:redstone 103
place_one "$STONE" 104
place_one minecraft:redstone 105
place_one minecraft:hopper 107
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  the pearl injector's recipe with a stone where rftoolsbase:machine_frame belongs: '$RESULT'" >&2
[ "$RESULT" = "empty" ] || fail "the injector's recipe crafted $RESULT without the parent"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
echo "  the machine frame is what both recipes need and RFToolsBase is not in this build"

echo "== AL: the enderlink command's refusals are parsed replies =="
ctl command "execute in minecraft:the_end run setblock $SX 101 105 minecraft:stone" >/dev/null
ctl wait 4 >/dev/null
say "rftoolspower enderlink $SX 101 94 $SX 101 105"
LINE=$(await_line "is not an endergenic generator")
[ -n "$LINE" ] || fail "no refusal for a stone destination: $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE"
ctl command "execute in minecraft:the_end run setblock $SX 101 106 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
give_ender
place_held "$SX" 101 106 "$ENDER"
say "rftoolspower enderlink $SX 101 94 $SX 101 106"
LINE=$(await_line "is too far")
[ -n "$LINE" ] || fail "no 'too far' refusal for a twelve-block link: $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE"
say "rftoolspower enderlink $SX 101 105 $SX 101 94"
LINE=$(await_line "endergenic generator there")
[ -n "$LINE" ] || fail "no refusal for a source that is not a generator: $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE"
echo "  12 blocks is a 5-tick flight, upstream's maximum is 4; a stone is not a generator either way"

# --- the ender monitor ---------------------------------------------------
# Upstream's `EnderMonitorTileEntity` (1.21-7.0.6): one of three modes decides which generator
# event it reports (`MODE_LOSTPEARL`, `MODE_PEARLFIRED`, `MODE_PEARLARRIVED`), and
# `fireFromEndergenic(mode)` arms `needPulse` only when the event is the mode it watches. The
# next tick puts 15 on its redstone output and clears it — one tick, no more. The generator's
# side is `fireMonitors`: the neighbour in `dir` answers when its `logic_facing` input side is
# `dir`, which in this port (whose `facing` is the display) means a monitor at generator+`dir`
# with `facing=dir`.
#
# The rig: source A at z=130 with its injector, destination B at z=133 (a 2-tick link), four
# monitors — `arrived` on B's east side with a lamp on its display face, `lost` on B's west,
# `arrived` on B's south but facing **north** (the wrong side: the display points at the
# generator), and `fired` on A's west.
ENDERMON=rftoolspower:ender_monitor
ENDER_MON_ENTITY=rftoolspower:ender_monitor_block_entity
LAMP=minecraft:redstone_lamp
ENDERMON_IN=$SCRATCH/endermonitor-samples.in
ENDERMON_SAMPLES=$SCRATCH/endermonitor-samples.txt
MONX=$((SX + 1)); MONY=101; MONZ=133      # the `arrived` monitor
LOSTX=$((SX - 1)); LOSTZ=133               # the `lost` monitor
WRONGZ=134                                 # the mis-facing `arrived` monitor
FIREDX=$((SX - 1)); FIREDZ=130             # the `fired` monitor
LAMPX=$((SX + 2)); LAMPZ=133

monitor_arena() {
    ctl command "execute in minecraft:the_end run tp @s $SX.5 101 130.5" >/dev/null
    ctl wait 40 >/dev/null
    local attempt
    for attempt in 1 2 3; do
        ctl command "execute in minecraft:the_end run fill $((SX - 6)) 100 126 $((SX + 8)) 100 140 minecraft:stone" >/dev/null
        ctl wait 6 >/dev/null
        [ "$(block_name "$SX" 100 136)" = "minecraft:stone" ] && break
        echo "  the monitor arena floor fill did not land (attempt $attempt); waiting" >&2
        ctl wait 40 >/dev/null
    done
    [ "$(block_name "$SX" 100 136)" = "minecraft:stone" ] || fail "the monitor arena floor is not stone"
    ctl command "execute in minecraft:the_end run fill $((SX - 6)) 101 126 $((SX + 8)) 108 140 minecraft:air" >/dev/null
    ctl wait 8 >/dev/null
    [ "$(block_name "$SX" 101 133)" = "minecraft:air" ] || fail "the monitor arena air fill did not land"
    ctl command "gamemode creative" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl wait 4 >/dev/null
}

give_endermonitor() { # give_endermonitor [MODE] — an item, optionally carrying its mode
    ctl command "clear @s" >/dev/null
    if [ -n "${1:-}" ]; then
        ctl command "give @s $ENDERMON[minecraft:block_entity_data={id:\"$ENDER_MON_ENTITY\",mode:\"$1\"}]" >/dev/null
    else
        ctl command "give @s $ENDERMON" >/dev/null
    fi
    ctl wait 8 >/dev/null
}

# A monitor placed from its item (so `state_for_placement` runs), then its display face pinned:
# `ctl place`'s yaw is the game's, not the player's (the monitor phases found this).
place_endermonitor() { # X Y Z FACE
    local x=$1 y=$2 z=$3 face=$4 state dx=2
    # Approach from the side the display faces, so the block behind the target (the generator)
    # never shadows the floor the item is placed on.
    [ "$face" = west ] && dx=-2
    ctl command "execute in minecraft:the_end run setblock $x $y $z minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x + dx)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl select "$ENDERMON" >/dev/null
    ctl wait 2 >/dev/null
    ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null \
        || fail "cannot aim at the floor under $x,$y,$z"
    place_block "$x" "$y" "$z" "$ENDERMON" \
        || fail "ctl place $ENDERMON at $x,$y,$z failed: $PLACE_REPLY"
    ctl wait 4 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "$ENDERMON" ] || fail "the ender monitor is not at $x,$y,$z"
    state=$(ctl block "$x" "$y" "$z" | jq -r '.state')
    echo "  placed: $state" >&2
    case "$state" in
        *facing="$face"*) ;;
        *)
            ctl command "execute in minecraft:the_end run setblock $x $y $z $ENDERMON[facing=$face,lit=false]" >/dev/null
            ctl wait 4 >/dev/null
            state=$(ctl block "$x" "$y" "$z" | jq -r '.state')
            echo "  (the placement's facing was not $face; pinned to $state)" >&2
            ;;
    esac
    case "$state" in
        *facing="$face"*) ;;
        *) fail "the ender monitor's state is '$state', expected facing=$face" ;;
    esac
}

# The fresh `/rftoolspower endermonitor <pos> status <nonce>` line: the nonce is what proves it is
# this call's reply (a reply that arrives a few ticks late is still the *previous* call's line).
endermonitor_state() { # X Y Z
    local x=$1 y=$2 z=$3 line="" attempt want
    want=$(( ${NONCE:-0} + 1 ))
    NONCE=$want
    say "rftoolspower endermonitor $x $y $z status $want"
    for attempt in $(seq 1 12); do
        line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 "nonce=$want" || true)
        [ -n "$line" ] && break
        ctl wait 5 >/dev/null
    done
    [ -n "$line" ] || fail "no fresh /rftoolspower endermonitor reply for $x,$y,$z (nonce $want): $(ctl messages 12 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_endermonitor.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the ender monitor line did not parse: $line"
    [ "${NONCE:-}" = "$want" ] || fail "the reply's nonce is '${NONCE:-none}', sent $want: $line"
    echo "  $line" >&2
    echo "  parsed: mode=$MODE facing=$FACING pulses=$PULSES last=$LAST needpulse=$NEEDPULSE out=$OUT" >&2
}

set_monitor_mode() { # X Y Z lost|fired|arrived
    local line="" attempt
    NONCE=$(( ${NONCE:-0} + 1 ))
    say "rftoolspower endermonitor $1 $2 $3 $4 $NONCE"
    for attempt in $(seq 1 12); do
        line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
        [ -n "$line" ] && break
        ctl wait 5 >/dev/null
    done
    [ -n "$line" ] || fail "no fresh mode reply for $1,$2,$3 $4 (nonce $NONCE): $(ctl messages 12 | jq -c '.chat')"
    echo "  $line" >&2
}

expect_monitor_mode() { [ "$MODE" = "$1" ] || fail "the monitor's mode is $MODE, expected $1"; }
expect_monitor_pulses() {
    [ "$PULSES" = "$1" ] || fail "the monitor has pulsed $PULSES times, expected $1"
}

# One pulse of the rig with the game frozen, so one sample is exactly one server tick.
#
# With the game running, a `ctl block` round trip costs about half a tick and `wait 1` adds a whole
# one, so a one-tick window falls between two samples: the first attempt sampled the monitor every
# other tick and read `lit=false` 24 times, while the lamp beside it (vanilla's lamp keeps its light
# for 4 ticks after the power goes) still showed the pulse. Here every `tick step 1` is awaited
# (`Stepping 1 tick(s)`), and the `block` read between two steps sees that tick's state, so the 16
# samples are 16 consecutive server ticks and a one-tick pulse is exactly one `lit=true`. The
# `state` reply's `ticks` field is the client's clock (it keeps running while the server is frozen:
# the samples' labels are ~2 apart and are not the server tick), so it is only a cross-check.
sample_pulse() { # X Y Z BLOCK
    ctl command "tick freeze" >/dev/null
    {
        echo "command execute in minecraft:the_end run fill $SX 102 130 $((SX + 1)) 102 133 minecraft:redstone_block"
        for _ in $(seq 1 16); do
            echo "command tick step 1"
            echo "state"
            echo "block $1 $2 $3"
        done
        echo "command execute in minecraft:the_end run fill $SX 102 130 $((SX + 1)) 102 133 minecraft:air"
        echo "command tick unfreeze"
    } > "$ENDERMON_IN"
    ctl script "$ENDERMON_IN" > "$ENDERMON_SAMPLES" 2>&1 || true
    ctl command "tick unfreeze" >/dev/null 2>&1 || true
    eval "$(python3 "$PORT/tools/parse_pulse_samples.py" "$ENDERMON_SAMPLES" "$4")"
    echo "  samples of $4 at $1,$2,$3: '$PULSE_SEQUENCE' ($PULSE_LIT read lit of $PULSE_SAMPLES, over ticks $PULSE_TICKS)" >&2
    [ "$PULSE_SAMPLES" -ge 12 ] || fail "only $PULSE_SAMPLES samples of $4 came back; the frozen sampling did not run"
}

echo "== AN: the ender monitors stand on the generators' sides and read their modes =="
monitor_arena
give_injector
place_injector "$((SX + 1))" 101 130 east
give_ender
place_held "$SX" 101 130 "$ENDER"
# A seeded destination: a pearl's hold costs 500 FE a tick, and a destination that cannot pay drops
# it — which is itself a `lost` event. The differential below needs an arrival with *no* loss, so
# every shot starts from a destination refilled with 100,000 FE.
reset_destination() { # [ENERGY]
    ctl command "execute in minecraft:the_end run setblock $SX 101 133 minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    give_ender "${1:-}"
    place_held "$SX" 101 133 "$ENDER"
}
reset_destination 100000
link "$SX" 101 130 "$SX" 101 133
give_endermonitor
place_endermonitor "$MONX" "$MONY" "$MONZ" east
give_endermonitor
place_endermonitor "$SX" 101 "$WRONGZ" north
# The source's monitor is placed from an item that carries its mode (upstream's mode rides on the
# block's item), so no command is needed to configure it.
give_endermonitor MODE_PEARLFIRED
place_endermonitor "$FIREDX" 101 "$FIREDZ" west
ctl command "execute in minecraft:the_end run setblock $LAMPX 101 $LAMPZ $LAMP" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$LAMPX" 101 "$LAMPZ")" = "$LAMP" ] || fail "the lamp did not place beside the monitor"
endermonitor_state "$MONX" "$MONY" "$MONZ"
expect_monitor_mode lost
[ "$LAST" = none ] || fail "a fresh monitor's last mode is $LAST, expected none"
expect_monitor_pulses 0
[ "$OUT" = 0 ] || fail "a fresh monitor answers out=$OUT, expected 0"
[ "$NEEDPULSE" = false ] || fail "a fresh monitor owes a pulse"
case "$(ctl block "$MONX" "$MONY" "$MONZ" | jq -r '.state')" in
    *lit=false*) ;;
    *) fail "a fresh monitor's state is not lit=false" ;;
esac
set_monitor_mode "$MONX" "$MONY" "$MONZ" arrived
endermonitor_state "$MONX" "$MONY" "$MONZ"
expect_monitor_mode arrived
[ "$FACING" = east ] || fail "the monitor faces '$FACING', expected its display east"
set_monitor_mode "$SX" 101 "$WRONGZ" arrived
endermonitor_state "$SX" 101 "$WRONGZ"
expect_monitor_mode arrived
[ "$FACING" = north ] || fail "the mis-facing monitor reads facing=$FACING, expected north"
endermonitor_state "$FIREDX" 101 "$FIREDZ"
expect_monitor_mode fired
echo "  three monitors: arrived on B's east (with a lamp on its display face), arrived on B's south facing the generator, fired on A's west (from its item's mode, no command)"
# The other direction: a broken configured monitor keeps its mode on the item, and placing it
# restores it. The counters are the readout's and stay on the block, so the placed one starts at 0.
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
break_block "$FIREDX" 101 "$FIREDZ" minecraft:iron_pickaxe
pick_up_item "$FIREDX" 101 "$FIREDZ" "$ENDERMON"
DROP_LINE=$(held_item_line_for "$ENDERMON")
[ -n "$DROP_LINE" ] || fail "no /data get reply for the picked-up ender monitor: $(ctl messages 8 | jq -c '.chat')"
echo "  $DROP_LINE" >&2
case "$DROP_LINE" in
    *"id: \"$ENDER_MON_ENTITY\""*) ;;
    *) fail "the dropped ender monitor does not name its block entity type: $DROP_LINE" ;;
esac
case "$DROP_LINE" in
    *"mode: \"MODE_PEARLFIRED\""*) ;;
    *) fail "the dropped ender monitor does not carry its mode: $DROP_LINE" ;;
esac
# `place_endermonitor` re-places the item this player picked up and pins the display face (the
# placement context's yaw is the game's, not the harness's — the same trap as the first placement).
place_endermonitor "$FIREDX" 101 "$FIREDZ" west
endermonitor_state "$FIREDX" 101 "$FIREDZ"
expect_monitor_mode fired
expect_monitor_pulses 0
[ "$LAST" = none ] || fail "the placed monitor's last mode is $LAST, expected none (the counters stay on the block)"
echo "  the broken monitor's item carries id=$ENDER_MON_ENTITY mode=MODE_PEARLFIRED; placed back it watches 'fired' with 0 pulses"
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null

echo "== AO: an arrival pulses the arrived monitor for exactly one tick =="
# The window is sixteen consecutive *stepped* server ticks. A window that saw no pulse while the
# shot really fired is inconclusive, not a failure — the freeze/step hand-off is the harness's, and
# one run missed it entirely ('0000000000000000') while the destination recorded the arrival; such
# an attempt is retried, and the monitors' counters count every attempt. A real regression (no
# pulse ever) fails on the third window.
AO_ATTEMPTS=0
while :; do
    AO_ATTEMPTS=$((AO_ATTEMPTS + 1))
    pearl_into_injector "$((SX + 1))" 101 130
    sample_pulse "$MONX" "$MONY" "$MONZ" "$ENDERMON"
    [ "$PULSE_TICK_LIT" = 1 ] && break
    injector_state "$((SX + 1))" 101 130
    [ "$PEARLS" = 0 ] \
        || fail "the pulse left $PEARLS pearl(s) in the injector, so the shot never fired ('$PULSE_SEQUENCE')"
    echo "  attempt $AO_ATTEMPTS: the shot fired but the window saw no pulse ('$PULSE_SEQUENCE'); sampling again" >&2
    [ "$AO_ATTEMPTS" -lt 3 ] \
        || fail "three windows saw no pulse although the injector fired each shot ('$PULSE_SEQUENCE'); the monitor never lit"
done
if [ "${SELFTEST_ENDERMON:-0}" = 1 ]; then
    echo "(selftest: asserting the monitor never lit)"
    [ "$PULSE_LIT" = 0 ] || fail "selftest: the monitor lit for $PULSE_LIT sample(s), so the one-tick assertion is alive"
fi
case "$PULSE_SEQUENCE" in
    *0) ;;
    *) fail "the monitor was still lit at the end of the window: '$PULSE_SEQUENCE'" ;;
esac
endermonitor_state "$MONX" "$MONY" "$MONZ"
expect_monitor_mode arrived
expect_monitor_pulses "$AO_ATTEMPTS"
[ "$LAST" = arrived ] || fail "the monitor's last mode is $LAST, expected arrived"
[ "$NEEDPULSE" = false ] || fail "the monitor still owes a pulse after it fired"
[ "$OUT" = 0 ] || fail "the monitor still answers out=$OUT after the pulse"
case "$(ctl block "$MONX" "$MONY" "$MONZ" | jq -r '.state')" in
    *lit=false*) ;;
    *) fail "the monitor's state is still lit after the pulse" ;;
esac
endermonitor_state "$FIREDX" 101 "$FIREDZ"
expect_monitor_mode fired
expect_monitor_pulses "$AO_ATTEMPTS"
[ "$LAST" = fired ] || fail "the source monitor's last mode is $LAST, expected fired"
endermonitor_state "$SX" 101 "$WRONGZ"
expect_monitor_pulses 0
ender_state "$SX" 101 133
[ "$GAINED" -gt 0 ] || fail "the destination paid nothing, so the shot did not land"
[ "$ARRIVED" -ge 1 ] || fail "the destination did not record the arrival (arrived=$ARRIVED)"
# A landed pearl is held and can be lost to upstream's 0.6 %-a-tick chance before this read; that is
# a later event, not a failed landing, so the loss counter is allowed to be 1 with that reason.
case "$REASON" in
    none | "Random pearl discard") ;;
    *) fail "the destination records a loss it should not have ('$REASON')" ;;
esac
echo "  the arrival lit the monitor for exactly one sampled tick, the source's fired monitor pulsed with it, the mis-facing one never did, and the destination gained $GAINED FE (dropped=$DROPPED, reason=$REASON)"
# The same shot again, this time sampling the lamp on the display face: the monitor's 15 is a real
# redstone output, not only a block state.
reset_destination 100000
pearl_into_injector "$((SX + 1))" 101 130
sample_pulse "$LAMPX" 101 "$LAMPZ" "$LAMP"
[ "$PULSE_LIT" -ge 1 ] \
    || fail "the lamp on the monitor's display face never lit ('$PULSE_SEQUENCE')"
case "$PULSE_SEQUENCE" in
    *0) ;;
    *) fail "the lamp was still lit at the end of the window: '$PULSE_SEQUENCE'" ;;
esac
[ "$(block_lit "$LAMPX" 101 "$LAMPZ")" = false ] || fail "the lamp is still lit after the pulse"
endermonitor_state "$MONX" "$MONY" "$MONZ"
expect_monitor_pulses "$((AO_ATTEMPTS + 1))"
endermonitor_state "$FIREDX" 101 "$FIREDZ"
expect_monitor_pulses "$((AO_ATTEMPTS + 1))"
echo "  the second shot lit the lamp on the display face and went dark again"

echo "== AP: the same shot does not pulse a monitor watching another mode =="
set_monitor_mode "$MONX" "$MONY" "$MONZ" lost
endermonitor_state "$MONX" "$MONY" "$MONZ"
MON_BEFORE=$PULSES
endermonitor_state "$FIREDX" 101 "$FIREDZ"
FIRED_BEFORE=$PULSES
# A lit sample on a `lost` monitor is legal only when one event can fire it: upstream's random
# pearl discard (0.6 % a tick while a landed pearl is held). That event is named by the drop
# reason, so an attempt where it fired is inconclusive, not a failure — retried. An arrival that
# lit it is the defect under test and fails at once.
ATTEMPT=0
INCONCLUSIVE=0
while :; do
    ATTEMPT=$((ATTEMPT + 1))
    reset_destination 100000
    pearl_into_injector "$((SX + 1))" 101 130
    sample_pulse "$MONX" "$MONY" "$MONZ" "$ENDERMON"
    if [ "$PULSE_LIT" = 0 ]; then
        break
    fi
    ender_state "$SX" 101 133
    if [ "$DROPPED" -ge 1 ] && [ "$REASON" = "Random pearl discard" ]; then
        INCONCLUSIVE=$((INCONCLUSIVE + 1))
        echo "  attempt $ATTEMPT: upstream's random discard fired the lost monitor ('$PULSE_SEQUENCE'); retrying ($INCONCLUSIVE inconclusive)" >&2
        [ "$INCONCLUSIVE" -lt 3 ] || fail "three attempts all lost the landed pearl to the random discard; the mode gate was never sampled"
        continue
    fi
    fail "a monitor set to 'lost' lit for $PULSE_LIT sample(s) on an arrival ('$PULSE_SEQUENCE', reason=$REASON)"
done
[ "$(block_lit "$LAMPX" 101 "$LAMPZ")" = false ] \
    || fail "the lamp lit on a monitor watching another mode"
ender_state "$SX" 101 133
[ "$GAINED" -gt 0 ] || fail "the differential's shot did not land"
[ "$ARRIVED" -ge 1 ] || fail "the differential's arrival was not recorded (arrived=$ARRIVED)"
case "$REASON" in
    none | "Random pearl discard") ;;
    *) fail "the differential's shot records a loss it should not have ('$REASON')" ;;
esac
# One shot per attempt; the source's fired monitor proves each attempt really fired a pearl.
endermonitor_state "$FIREDX" 101 "$FIREDZ"
expect_monitor_pulses "$((FIRED_BEFORE + ATTEMPT))"
endermonitor_state "$MONX" "$MONY" "$MONZ"
expect_monitor_mode lost
# The landing pays into the destination and the pearl is then held, so a discard can add a `lost`
# pulse after a window too. Which event the counter names is what matters: `arrived` means nothing
# was noticed (so the count did not move), `lost` means a discard was (at most one per attempt).
PULSES_AFTER_AP=$PULSES
if [ "$LAST" = arrived ]; then
    [ "$PULSES_AFTER_AP" = "$MON_BEFORE" ] \
        || fail "the lost-mode monitor moved from $MON_BEFORE to $PULSES_AFTER_AP pulses but names 'arrived'"
else
    [ "$LAST" = lost ] || fail "the lost-mode monitor's last mode is $LAST"
    if [ "$PULSES_AFTER_AP" = "$MON_BEFORE" ] && [ "$NEEDPULSE" = true ]; then
        # Upstream's 0.6 % discard can arm this monitor between two replies: `last` is already
        # 'lost' but the one-tick pulse has not been spent, so `pulses` has not moved yet. That is
        # an in-flight notice, not an arrival lighting a lost-mode monitor.
        echo "  the lost notice is armed (needpulse=true) but not yet spent: pulses still $MON_BEFORE"
    else
        # A pearl held in the destination has upstream's 0.6 % random discard per tick, so
        # previously held pearls can add a `lost` pulse or two during one attempt. The gate is
        # that a lost-mode monitor does NOT light on arrival and that its last event is `lost`.
        [ "$PULSES_AFTER_AP" -gt "$MON_BEFORE" ] && [ "$PULSES_AFTER_AP" -le "$((MON_BEFORE + ATTEMPT + 2))" ] \
            || fail "after $ATTEMPT landing(s) the lost-mode monitor reads $PULSES_AFTER_AP pulses, expected $MON_BEFORE..$((MON_BEFORE + ATTEMPT + 2)) with last=lost"
    fi
fi
echo "  mode=lost: $ATTEMPT shot(s) left the monitor silent (lit never set over $PULSE_SAMPLES samples; pulses $MON_BEFORE -> $PULSES_AFTER_AP, last=$LAST), while every shot still landed and the source's fired monitor recorded $ATTEMPT more"

echo "== AQ: a pearl lost at an idle destination pulses both arrived and lost =="
# Reset the destination first: the previous shot left a pearl in its hold, and a random discard of
# that pearl would pulse the `lost` monitor below before this phase's shot does.
reset_destination
endermonitor_state "$MONX" "$MONY" "$MONZ"
BASE_PULSES=$PULSES
[ "$BASE_PULSES" -ge 2 ] \
    || fail "the arrived monitor reads $BASE_PULSES pulses before the miss, expected at least the two arrivals"
give_endermonitor
place_endermonitor "$LOSTX" 101 "$LOSTZ" west
set_monitor_mode "$LOSTX" 101 "$LOSTZ" lost
set_monitor_mode "$MONX" "$MONY" "$MONZ" arrived
endermonitor_state "$MONX" "$MONY" "$MONZ"
expect_monitor_pulses "$BASE_PULSES"
pearl_into_injector "$((SX + 1))" 101 130
# Only the injector is pulsed: the destination stays idle, so the pearl has nowhere to land.
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 102 130 minecraft:redstone_block" >/dev/null
ctl wait 3 >/dev/null
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 102 130 minecraft:air" >/dev/null
ctl wait 24 >/dev/null
ender_state "$SX" 101 133
[ "$DROPPED" = 1 ] || fail "the destination dropped $DROPPED pearls, expected the one it lost"
[ "$REASON" = "Pearl arrived while idle" ] || fail "the drop reason is '$REASON', expected 'Pearl arrived while idle'"
endermonitor_state "$MONX" "$MONY" "$MONZ"
expect_monitor_pulses "$((BASE_PULSES + 1))"
MISS_PULSES=$PULSES
[ "$LAST" = arrived ] || fail "the arrived monitor's last mode is $LAST after the miss"
endermonitor_state "$LOSTX" 101 "$LOSTZ"
expect_monitor_pulses 1
[ "$LAST" = lost ] || fail "the lost monitor's last mode is $LAST, expected lost"
endermonitor_state "$FIREDX" 101 "$FIREDZ"
expect_monitor_pulses "$((FIRED_BEFORE + ATTEMPT + 1))"
endermonitor_state "$SX" 101 "$WRONGZ"
expect_monitor_pulses 0
echo "  the miss pulsed the arrived monitor ($BASE_PULSES -> $MISS_PULSES) and the lost monitor (1); the mis-facing one stayed at 0"

echo "== AR: the endermonitor command's refusals are parsed replies =="
ctl command "execute in minecraft:the_end run setblock $SX 101 138 minecraft:stone" >/dev/null
ctl wait 4 >/dev/null
say "rftoolspower endermonitor $SX 101 138 lost"
LINE=$(await_line "ender monitor there")
[ -n "$LINE" ] || fail "no refusal for a position with no monitor: $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE"
say "rftoolspower endermonitor $MONX $MONY $MONZ wrong"
LINE=$(await_line "unknown mode 'wrong'")
[ -n "$LINE" ] || fail "no refusal for an unknown mode: $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE"
endermonitor_state "$MONX" "$MONY" "$MONZ"
expect_monitor_mode arrived
expect_monitor_pulses "$((BASE_PULSES + 1))"
echo "  a stone position and an unknown mode are refused, and the monitor's mode did not change"

echo "== AS: the ender monitor's recipe needs the parent's machine base, so it crafts nothing =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
for item in minecraft:ender_pearl minecraft:redstone minecraft:redstone_torch minecraft:stone; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 8 >/dev/null
TX2=$((SX + 4)); TY2=101; TZ2=130
open_crafting_table "$TX2" "$TY2" "$TZ2"
# " o " / "rAr" / "TrT": an ender pearl up, redstone beside the centre, redstone torches below,
# and a stone where `rftoolsbase:machine_base` belongs.
place_one minecraft:ender_pearl 101
place_one minecraft:redstone 103
place_one "$STONE" 104
place_one minecraft:redstone 105
place_one minecraft:redstone_torch 106
place_one minecraft:redstone 107
place_one minecraft:redstone_torch 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  the ender monitor's recipe with a stone where rftoolsbase:machine_base belongs: '$RESULT'" >&2
[ "$RESULT" = "empty" ] || fail "the ender monitor's recipe crafted $RESULT without the parent"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
echo "  the machine base is what the monitor's recipe needs and RFToolsBase is not in this build"

echo "== AM: the store and the link survive save + relaunch =="
ctl save >/dev/null
ctl wait 10 >/dev/null
ender_state "$SX" 101 97
SAVED_ENERGY=$ENERGY
SAVED_ARRIVED=$ARRIVED
ctl quit >/dev/null 2>&1 || true
sleep 2
launch
ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 97.5" >/dev/null
ctl wait 40 >/dev/null
[ "$(block_name "$SX" 101 97)" = "$ENDER" ] || fail "the endergenic did not survive the relaunch"
ender_state "$SX" 101 97
[ "$ENERGY" = "$SAVED_ENERGY" ] || fail "after the relaunch the store is $ENERGY, was $SAVED_ENERGY"
[ "$ARRIVED" = "$SAVED_ARRIVED" ] || fail "after the relaunch the arrival mode is $ARRIVED, was $SAVED_ARRIVED"
KEPT_ENERGY=$ENERGY
KEPT_ARRIVED=$ARRIVED
ender_state "$SX" 101 94
[ "$DEST" = "$SX,101,97" ] || fail "after the relaunch the source's link is $DEST, expected $SX,101,97"
echo "  after save + relaunch: B holds $KEPT_ENERGY FE (its mode-$KEPT_ARRIVED arrival) and A still links to B"
# The ender monitors keep the mode they were set to and the pulses they gave.
[ "$(block_name "$MONX" "$MONY" "$MONZ")" = "$ENDERMON" ] || fail "the ender monitor did not survive the relaunch"
endermonitor_state "$MONX" "$MONY" "$MONZ"
expect_monitor_mode arrived
expect_monitor_pulses "$((BASE_PULSES + 1))"
[ "$LAST" = arrived ] || fail "after the relaunch the monitor's last mode is $LAST, expected arrived"
endermonitor_state "$LOSTX" 101 "$LOSTZ"
expect_monitor_mode lost
expect_monitor_pulses 1
echo "  after save + relaunch: the arrived monitor still watches 'arrived' with $((BASE_PULSES + 1)) pulses, the lost one 'lost' with 1"

echo "== AT: a power level on a 250,000 FE generator gives 5 on its display face =="
# A clear band in the monitor arena (its floor spans z 126..140); the earlier phases left blocks
# at z 130..138, so clear the strip this rig uses first.
ctl command "execute in minecraft:the_end run tp @s $((SX + 1)).5 101 136.5" >/dev/null
ctl wait 20 >/dev/null
ctl command "execute in minecraft:the_end run fill $((SX - 2)) 101 135 $((SX + 4)) 108 139 minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:0,burn_max:0,energy:250000}]" >/dev/null
ctl wait 8 >/dev/null
place_kept "$SX" 101 136
info "$SX" 101 136
expect_energy 250000
place_powerlevel "$((SX + 1))" 101 136 east
aim_powerlevel "$((SX + 1))" 101 136 east
ctl command "execute in minecraft:the_end run setblock $((SX + 2)) 101 136 $DUST" >/dev/null
# The wrong face: a wire on the block's north side, which is not the display.
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 135 $DUST" >/dev/null
ctl wait 40 >/dev/null
powerlevel "$((SX + 1))" 101 136
expect_power 5
[ "$FACING" = east ] || fail "the power level faces '$FACING', expected its display east"
[ "$TARGET" = "$BLOCK" ] || fail "the power level reads target=$TARGET, expected $BLOCK"
expect_stored 250000
[ "$MAXE" = "$CAPACITY" ] || fail "the power level reads capacity $MAXE, expected $CAPACITY"
PSTATE=$(ctl block "$((SX + 1))" 101 136 | jq -r '.state')
case "$PSTATE" in
    *power=5*) ;;
    *) fail "the power level's state does not mirror power=5: $PSTATE" ;;
esac
DISPLAY_POWER=$(dust_power "$((SX + 2))" 101 136)
WRONG_POWER=$(dust_power "$((SX + 1))" 101 135)
echo "  display wire: $(ctl block "$((SX + 2))" 101 136 | jq -c '{block,state}')" >&2
echo "  north wire:   $(ctl block "$((SX + 1))" 101 135 | jq -c '{block,state}')" >&2
if [ "$SELFTEST_POWERLEVEL" = 1 ]; then
    echo "(selftest: asserting the brief's mistaken 4, so the assertion is alive)"
    [ "$DISPLAY_POWER" = 4 ] \
        || fail "selftest: the power level reads $DISPLAY_POWER at 250,000/500,000, not the 4 the inversion expects, so the assertion is alive"
fi
[ "$DISPLAY_POWER" = 5 ] \
    || fail "the redstone wire on the display face reads power=$DISPLAY_POWER, expected 5 (state $(ctl block "$((SX + 2))" 101 136 | jq -r '.state'))"
[ "$WRONG_POWER" = 0 ] \
    || fail "the wire on the power level's north face reads power=$WRONG_POWER, expected 0 (state $(ctl block "$((SX + 1))" 101 135 | jq -r '.state'))"
echo "  250,000/500,000 FE: the display face's wire reads power=5, the mirror says power=5, and the wire on another face reads 0"

echo "== AU: an empty generator reads 0 (the differential for AT) =="
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
place_generator "$SX" 101 138
info "$SX" 101 138
expect_energy 0
place_powerlevel "$((SX + 1))" 101 138 east
aim_powerlevel "$((SX + 1))" 101 138 east
ctl command "execute in minecraft:the_end run setblock $((SX + 2)) 101 138 $DUST" >/dev/null
ctl wait 40 >/dev/null
powerlevel "$((SX + 1))" 101 138
expect_power 0
expect_stored 0
EMPTY_POWER=$(dust_power "$((SX + 2))" 101 138)
echo "  empty display wire: $(ctl block "$((SX + 2))" 101 138 | jq -c '{block,state}')" >&2
[ "$EMPTY_POWER" = 0 ] || fail "the display wire on an empty generator reads power=$EMPTY_POWER, expected 0"
echo "  0/500,000 FE: power=0 on the readout and on the display face's wire — the signal follows the store"

echo "== AV: a full generator reads 9, not 10 =="
ctl command "clear @s" >/dev/null
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:0,burn_max:0,energy:500000}]" >/dev/null
ctl wait 8 >/dev/null
place_kept "$SX" 101 139
info "$SX" 101 139
expect_energy 500000
place_powerlevel "$((SX + 1))" 101 139 east
aim_powerlevel "$((SX + 1))" 101 139 east
ctl command "execute in minecraft:the_end run setblock $((SX + 2)) 101 139 $DUST" >/dev/null
ctl wait 40 >/dev/null
powerlevel "$((SX + 1))" 101 139
expect_power 9
FULL_POWER=$(dust_power "$((SX + 2))" 101 139)
echo "  full display wire: $(ctl block "$((SX + 2))" 101 139 | jq -c '{block,state}')" >&2
[ "$FULL_POWER" = 9 ] || fail "the display wire on a full generator reads power=$FULL_POWER, expected 9 (the ratio clamps to 9)"
echo "  500,000/500,000 FE: the ratio 10 clamps to 9 on the readout and on the display face's wire"

echo "== AW: the powerlevel refusal and the recipe's parent are parsed =="
ctl command "execute in minecraft:the_end run setblock $SX 101 141 minecraft:stone" >/dev/null
ctl wait 4 >/dev/null
say "rftoolspower powerlevel $SX 101 141"
LINE=$(await_line "power level there")
[ -n "$LINE" ] || fail "no refusal for a position with no power level: $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE"
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
for item in minecraft:glass_pane minecraft:redstone minecraft:redstone_block minecraft:stone; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 8 >/dev/null
TX2=$((SX + 4)); TY2=101; TZ2=136
open_crafting_table "$TX2" "$TY2" "$TZ2"
# " P " / "rAr" / " R ": a glass pane up, redstone beside the centre, a stone where
# `rftoolsbase:machine_base` belongs, and a redstone block below.
place_one minecraft:glass_pane 101
place_one minecraft:redstone 103
place_one "$STONE" 104
place_one minecraft:redstone 105
place_one minecraft:redstone_block 107
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  the power level's recipe with a stone where rftoolsbase:machine_base belongs: '$RESULT'" >&2
[ "$RESULT" = "empty" ] || fail "the power level's recipe crafted $RESULT without the parent"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
echo "  a stone position and the missing parent are the recipe's limit here (RFToolsBase is not in this build)"

# --- the blazing generator (slice 7) -------------------------------------
echo "== AX: a blazing generator places empty, and a given rod carries its component =="
blazing_arena
place_blazing "$SX" 101 150
blazing "$SX" 101 150
expect_bz_energy 0
expect_bz_working 0
for slot in 0 1 2 3; do
    expect_bz_rod "$slot" empty
done
[ "$BZ_RFTMAX0" = 0 ] && [ "$BZ_TICKS0" = 0 ] || fail "a fresh generator's slot 0 reads rftmax=$BZ_RFTMAX0 ticks=$BZ_TICKS0"
hold_rod 400
ROD_COMPONENTS=$(ctl inventory | jq -r '.held.components // ""')
echo "  the given rod's stack: $ROD_COMPONENTS" >&2
case "$ROD_COMPONENTS" in
    *rftoolspower:blazing_rod_data*) ;;
    *) fail "the given rod carries no rftoolspower:blazing_rod_data component: $ROD_COMPONENTS" ;;
esac
case "$ROD_COMPONENTS" in
    *quality*60000*) ;;
    *) fail "the rod's component does not carry quality 60000: $ROD_COMPONENTS" ;;
esac
click_held "$SX" 101 150
blazing "$SX" 101 150
expect_bz_rod 0 "$ROD_ITEM"
[ "$BZ_RFTMAX0" = 60 ] || fail "the rod's ceiling is $BZ_RFTMAX0, expected 60 (60,000 quality / 1,000)"
[ "$BZ_TICKS0" -gt 300 ] && [ "$BZ_TICKS0" -le 400 ] \
    || fail "the rod has $BZ_TICKS0 ticks left of its 400"
[ "$(held_count "$ROD_ITEM")" = 0 ] || fail "the hand still holds $(held_count "$ROD_ITEM") rod(s) after the click"
ctl wait 4 >/dev/null
blazing "$SX" 101 150
expect_bz_working 1
echo "  the rod went into slot 0 with a ceiling of 60 and $BZ_TICKS0 ticks left; the generator is working"

echo "== AY: the slot's rate climbs the artefact's 1/150th-of-the-gap curve =="
blazing "$SX" 101 150
R0=$BZ_RFT0; T0=$BZ_T; CEIL=$BZ_RFTMAX0
ctl wait 25 >/dev/null
blazing "$SX" 101 150
R1=$BZ_RFT0; T1=$BZ_T
eval "$(python3 "$PORT/tools/parse_blazing.py" --ramp "$R0" "$T0" "$R1" "$T1" "$CEIL")"
echo "  rft $R0 at t=$T0 -> $R1 at t=$T1: the fold says $RAMP_EXPECTED (delta $RAMP_DELTA)" >&2
[ "$RAMP_RISING" = 1 ] || fail "the rate did not climb: $R0 -> $R1"
python3 - "$RAMP_DELTA" <<'RAMPCHECK' || fail "the rate at $R1 is not the 150-tick fold of $R0 ($RAMP_EXPECTED, delta $RAMP_DELTA)"
import sys
sys.exit(0 if float(sys.argv[1]) < 0.0001 else 1)
RAMPCHECK
echo "  the climb is one 1/150th of the gap plus 0.01 a tick, to six decimals"

echo "== AZ: at its ceiling the store rises by exactly 60 FE a game tick =="
place_blazing "$SX" 101 158
hold_rod 5000
click_held "$SX" 101 158
REACHED=0
for _ in $(seq 1 45); do
    blazing "$SX" 101 158
    [ "$BZ_RFT0" = "60.000000" ] && { REACHED=1; break; }
    ctl wait 20 >/dev/null
done
[ "$REACHED" = 1 ] || fail "the rate settled at $BZ_RFT0 after its rod's whole ramp, expected the ceiling 60"
E0=$BZ_ENERGY; T0=$BZ_T
ctl wait 40 >/dev/null
blazing "$SX" 101 158
E1=$BZ_ENERGY; T1=$BZ_T
DE=$((E1 - E0)); DT=$((T1 - T0))
echo "  over $DT ticks: $E0 -> $E1 FE (+$DE)" >&2
[ "$DT" -ge 20 ] || fail "only $DT ticks passed; the window is too small to assert"
if [ "$SELFTEST_BLAZING" = 1 ]; then
    echo "(selftest: asserting a rod at its ceiling makes no FE)"
    [ "$DE" = 0 ] || fail "selftest: the blazing generator made $DE FE in $DT ticks, so the assertion is alive"
fi
[ "$DE" = $((60 * DT)) ] || fail "FE rose $DE over $DT ticks, expected $((60 * DT)) (one rod at its 60 ceiling)"

echo "== BA: the 400-tick rod is spent, the slot empties and the rate decays away =="
SPENT=0
for _ in $(seq 1 40); do
    blazing "$SX" 101 150
    [ "$BZ_ROD0" = empty ] && { SPENT=1; break; }
    ctl wait 20 >/dev/null
done
[ "$SPENT" = 1 ] || fail "the 400-tick rod was never spent: slot 0 still holds '$BZ_ROD0'"
[ "$BZ_TICKS0" = 0 ] || fail "the spent slot still reads $BZ_TICKS0 ticks"
[ "$BZ_RFTMAX0" = 0 ] || fail "the spent slot's ceiling is $BZ_RFTMAX0, expected 0"
DECAY0=$BZ_RFT0
ctl wait 20 >/dev/null
blazing "$SX" 101 150
DECAY1=$BZ_RFT0
echo "  the spent slot's rate: $DECAY0 -> $DECAY1" >&2
python3 - "$DECAY0" "$DECAY1" <<'DECAYCHECK' || fail "the spent slot's rate did not fall: $DECAY0 -> $DECAY1"
import sys
sys.exit(0 if float(sys.argv[2]) < float(sys.argv[1]) else 1)
DECAYCHECK
CALM=0
for _ in $(seq 1 25); do
    blazing "$SX" 101 150
    [ "$BZ_WORKING" = 0 ] && { CALM=1; break; }
    ctl wait 20 >/dev/null
done
[ "$CALM" = 1 ] || fail "the generator still reports working after its rod was spent and its rate decayed"
E0=$BZ_ENERGY; T0=$BZ_T
ctl wait 20 >/dev/null
blazing "$SX" 101 150
[ "$BZ_ENERGY" = "$E0" ] || fail "with no rod the store still moved: $E0 -> $BZ_ENERGY"
echo "  no rod, no FE: the store held $BZ_ENERGY for $((BZ_T - T0)) ticks and working is false"

echo "== BB: a doctored 999,995 FE generator clamps at the million =="
ctl command "give @s $BLAZING[minecraft:block_entity_data={id:\"rftoolspower:blazing_generator_block_entity\",energy:999995}]" >/dev/null
ctl wait 6 >/dev/null
place_blazing_kept "$SX" 101 166
blazing "$SX" 101 166
expect_bz_energy 999995
hold_rod 600
click_held "$SX" 101 166
ctl wait 40 >/dev/null
blazing "$SX" 101 166
expect_bz_energy 1000000
expect_bz_working 1
ctl wait 20 >/dev/null
blazing "$SX" 101 166
expect_bz_energy 1000000
echo "  999,995 FE plus a 60 FE ceiling stops at exactly 1,000,000 and keeps burning"

echo "== BC: the generator pushes its store into a neighbour, with no reserve =="
ctl command "execute in minecraft:the_end run setblock $SX 101 172 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 172 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
ctl command "give @s $BLAZING[minecraft:block_entity_data={id:\"rftoolspower:blazing_generator_block_entity\",energy:100000}]" >/dev/null
ctl wait 6 >/dev/null
place_blazing_kept "$SX" 101 172
blazing "$SX" 101 172
expect_bz_energy 100000
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 172 $RECEIVER" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$((SX + 1))" 101 172)" = "$RECEIVER" ] || fail "the harness receiver did not place beside the blazing generator"
ctl wait 40 >/dev/null
blazing "$SX" 101 172
expect_bz_energy 0
PUSHED=$(energy_of "$((SX + 1))" 101 172)
[ "$PUSHED" = 100000 ] || fail "the receiver holds $PUSHED FE, expected the generator's whole 100,000 (no reserve)"
echo "  the 100,000 FE store moved into the receiver and the generator ends empty"

echo "== BD: the store, the rates and the rods survive save + relaunch =="
blazing "$SX" 101 158
SAVED_ENERGY=$BZ_ENERGY
SAVED_RFT=$BZ_RFT0
ctl save >/dev/null
ctl wait 10 >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 2
launch
ctl command "execute in minecraft:the_end run tp @s $((SX + 1)).5 101 158.5" >/dev/null
ctl wait 30 >/dev/null
[ "$(block_name "$SX" 101 158)" = "$BLAZING" ] || fail "the blazing generator did not survive the relaunch"
blazing "$SX" 101 158
[ "$BZ_ENERGY" -ge "$SAVED_ENERGY" ] || fail "after the relaunch the store is $BZ_ENERGY, was $SAVED_ENERGY before save"
expect_bz_rod 0 "$ROD_ITEM"
[ "$BZ_RFTMAX0" = 60 ] || fail "after the relaunch the ceiling is $BZ_RFTMAX0, expected 60"
[ "$BZ_RFT0" = "60.000000" ] || fail "after the relaunch the rate is $BZ_RFT0, was $SAVED_RFT at its ceiling"
echo "  after save + relaunch: $BZ_ENERGY FE, slot 0 still the rod with a ceiling of 60 and rft $BZ_RFT0"

echo "== BE: a stone is refused as a rod, and the carried recipe needs the parent =="
place_blazing "$SX" 101 176
ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 176.5" >/dev/null
ctl wait 6 >/dev/null
ctl command "item replace entity @s hotbar.0 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
INTERACT=$(ctl interact "$SX" 101 176 2>&1) || true
echo "  ctl interact on a blazing generator with a stone: $INTERACT" >&2
ctl wait 10 >/dev/null
blazing "$SX" 101 176
expect_bz_rod 0 empty
# The server is the authority. The *client's* own view loses the stack, because it predicts the
# placement and this pin's prediction does not consult a mod's hooks — measured: the client shows an
# empty hand while the entity's own Inventory still holds the stone (a refused click changed
# nothing). So the assertion reads the server's inventory through a command, and the cells around
# the machine (which the client predicted a stone into) are read back from the server too.
SERVER_INV=$(server_inventory)
echo "  the server's inventory after the click: $SERVER_INV" >&2
case "$SERVER_INV" in
    *'"minecraft:stone"'*) ;;
    *) fail "the server lost the stone: a non-rod click must change nothing ($SERVER_INV)" ;;
esac
for cell in "$((SX - 1)) 101 176" "$SX 102 176" "$SX 101 177"; do
    [ "$(block_name $cell)" = "minecraft:air" ] \
        || fail "the refused stone was placed against the machine at $cell ($(block_name $cell))"
done
echo "  the server kept the stone and no block was placed against the machine; every rod slot stayed empty"
ctl command "execute in minecraft:the_end run setblock $SX 101 178 minecraft:stone" >/dev/null
ctl wait 4 >/dev/null
say "rftoolspower blazing $SX 101 178"
LINE=$(await_line "blazing generator there")
[ -n "$LINE" ] || fail "no refusal for a position with no blazing generator: $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE" >&2
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
TX3=$((SX + 4)); TY3=101; TZ3=170
open_crafting_table "$TX3" "$TY3" "$TZ3"
# The grid's ingredients are given with the table already open: a give issued before it was read
# back by the screen one run (the client's inventory view had not caught up after the refused click).
for item in minecraft:blaze_rod minecraft:redstone_block "$STONE"; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 10 >/dev/null
echo "  the table's inventory: $(ctl screen | jq -c '[.slots[]? | select(.slot < 36 and .item != null) | {slot, item, count}]')" >&2
# "XYX" / "RFR" / "XYX": blaze rods where `#c:rods/blaze` belongs, redstone blocks at R, a stone
# where `rftoolsbase:machine_frame` (and where its `infused_diamond` Y) belongs.
place_one minecraft:blaze_rod 100
place_one "$STONE" 101
place_one minecraft:blaze_rod 102
place_one minecraft:redstone_block 103
place_one "$STONE" 104
place_one minecraft:redstone_block 105
place_one minecraft:blaze_rod 106
place_one "$STONE" 107
place_one minecraft:blaze_rod 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  the blazing generator's recipe with a stone where rftoolsbase:machine_frame belongs: '$RESULT'" >&2
[ "$RESULT" = "empty" ] || fail "the blazing generator's recipe crafted $RESULT without the parent"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
echo "  the machine frame and the absent #c:rods/blaze tag are the recipe's limit here"

# --- the blazing agitator (slice 8) --------------------------------------
echo "== BF: an agitator with a store fills its 3x3 box from clicks =="
# BE left the player in creative for its crafting table, and vanilla's creative rule keeps the
# clicked stack in the hand (`ItemPlace`), so the rod phases run in survival.
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
energised_agitator "$SX" 101 146 40000
agitator "$SX" 101 146
# The store has already spent a few ticks' worth between the placement and this read (it runs as
# soon as it has 10 FE), so the seed is an upper bound, not an equality.
python3 - "$AG_ENERGY" <<'SEEDED' || fail "the agitator holds $AG_ENERGY FE, expected just under the 40,000 seeded"
import sys
sys.exit(0 if 39000 <= int(sys.argv[1]) <= 40000 else 1)
SEEDED
[ "$AG_READY" = 1 ] || fail "a 40,000 FE agitator is not ready ($AG_READY)"
for slot in 0 1 2 3 4 5 6 7 8; do
    expect_ag_rod "$slot" empty
    expect_ag_lock "$slot" 0
done
for _ in 1 2 3; do
    hold_rod 600
    click_agitator "$SX" 101 146
done
agitator "$SX" 101 146
for slot in 0 1 2; do
    expect_ag_rod "$slot" "$ROD_ITEM"
    expect_ag_out "$slot" empty
done
SERVER_INV=$(server_inventory)
if printf '%s' "$SERVER_INV" | grep -q "rftoolspower:blazing_rod"; then
    fail "the server still holds a rod after the three clicks: $SERVER_INV"
fi
# A rod whose clock started at 600 and is still running: it has been agitated since it landed.
python3 - "$AG_TIME0" <<'TIME600' || fail "slot 0's clock reads $AG_TIME0, expected just under 600"
import sys
sys.exit(0 if 0.0 < 600.0 - float(sys.argv[1]) < 60.0 else 1)
TIME600
echo "  three clicks filled slots 0..2: time $AG_TIME0/$AG_TIME1/$AG_TIME2, quality $AG_QUALITY0 (the store is being spent)"

echo "== BG: three rods in a row agitate at the adjacency square, and a tick costs 10 FE =="
agitator "$SX" 101 146
E0=$AG_ENERGY; T0=$AG_T
A_TIME0=$AG_TIME0,$AG_TIME1,$AG_TIME2,-,-,-,-,-,-
A_QUALITY0=$AG_QUALITY0,$AG_QUALITY1,$AG_QUALITY2,-,-,-,-,-,-
A_DURATION0=$AG_DURATION0,$AG_DURATION1,$AG_DURATION2,-,-,-,-,-,-
Q_LEFT0=$AG_QUALITY0; Q_MIDDLE0=$AG_QUALITY1
ctl wait 40 >/dev/null
agitator "$SX" 101 146
E1=$AG_ENERGY; T1=$AG_T
DT=$((T1 - T0)); DE=$((E0 - E1))
A_TIME1=$AG_TIME0,$AG_TIME1,$AG_TIME2,-,-,-,-,-,-
A_QUALITY1=$AG_QUALITY0,$AG_QUALITY1,$AG_QUALITY2,-,-,-,-,-,-
A_DURATION1=$AG_DURATION0,$AG_DURATION1,$AG_DURATION2,-,-,-,-,-,-
echo "  over $DT ticks: $E0 -> $E1 FE (-$DE), quality $Q_LEFT0/$Q_MIDDLE0 -> $AG_QUALITY0/$AG_QUALITY1" >&2
[ "$DT" -ge 20 ] || fail "only $DT ticks passed; the window is too small to assert"
[ "$DE" = $((10 * DT)) ] || fail "the store fell $DE over $DT ticks, expected $((10 * DT)) (10 FE a tick)"
ag_fold "$T0" "$T1" "$A_TIME0" "$A_QUALITY0" "$A_DURATION0" "$A_TIME1" "$A_QUALITY1" "$A_DURATION1"
echo "  the fold: $FOLD_QUALITY (error $FOLD_ERROR against the reply's own values)" >&2
python3 - "$FOLD_ERROR" <<'FOLDOK' || fail "the rods are not the adjacency algorithm's fold (largest delta $FOLD_ERROR over $FOLD_TICKS ticks)"
import sys
sys.exit(0 if float(sys.argv[1]) < 0.0001 else 1)
FOLDOK
python3 - "$Q_LEFT0" "$AG_QUALITY0" "$FOLD_TICKS" <<'ADJACENCY' \
    || fail "slot 0's quality rose $((0)) — it is not adjacency² × 10 a tick"
import sys
first, now, ticks = float(sys.argv[1]), float(sys.argv[2]), int(sys.argv[3])
rise = now - first
# The brief's claim (a factor of 1) would be 10 a tick; the artefact's edge rod is 0.2275² × 10.
sys.exit(0 if 0.0 < rise < 10.0 * ticks * 0.1 else 1)
ADJACENCY
echo "  the three rods' quality/duration rose and their clocks fell exactly as the adjacency algorithm folds"

echo "== BH: a rod alone is agitated by its own factor (the brief's 1 is wrong) =="
energised_agitator "$SX" 101 152 5000
hold_rod 600
click_agitator "$SX" 101 152
agitator "$SX" 101 152
L_T0=$AG_T; L_TIME0=$AG_TIME0,-,-,-,-,-,-,-,-; L_QUALITY0=$AG_QUALITY0,-,-,-,-,-,-,-,-
L_DURATION0=$AG_DURATION0,-,-,-,-,-,-,-,-
L_Q0=$AG_QUALITY0
ctl wait 30 >/dev/null
agitator "$SX" 101 152
L_T1=$AG_T
L_TIME1=$AG_TIME0,-,-,-,-,-,-,-,-; L_QUALITY1=$AG_QUALITY0,-,-,-,-,-,-,-,-
L_DURATION1=$AG_DURATION0,-,-,-,-,-,-,-,-
ag_fold "$L_T0" "$L_T1" "$L_TIME0" "$L_QUALITY0" "$L_DURATION0" "$L_TIME1" "$L_QUALITY1" "$L_DURATION1"
echo "  the lone rod: quality $L_Q0 -> $AG_QUALITY0 in $FOLD_TICKS ticks (fold $FOLD_QUALITY, error $FOLD_ERROR)" >&2
python3 - "$FOLD_ERROR" <<'FOLDOK1' || fail "the lone rod is not the adjacency algorithm's fold (delta $FOLD_ERROR)"
import sys
sys.exit(0 if float(sys.argv[1]) < 0.0001 else 1)
FOLDOK1
if [ "$SELFTEST_AGITATOR" = 1 ]; then
    echo "(selftest: asserting a rod alone rises 10 a tick, the brief's factor of 1)"
    python3 - "$L_Q0" "$AG_QUALITY0" "$FOLD_TICKS" <<'BRIEFRISE' \
        || fail "selftest: the lone rod's quality rose $(python3 -c "print(round($AG_QUALITY0 - $L_Q0, 3))") in $FOLD_TICKS ticks (0.22² × 10 = 0.484 a tick), not the brief's 10 a tick ($((10 * FOLD_TICKS))) — the assertion is alive"
import sys
first, now, ticks = float(sys.argv[1]), float(sys.argv[2]), int(sys.argv[3])
rise = now - first
sys.exit(0 if abs(rise - 10.0 * ticks) < 0.5 else 1)
BRIEFRISE
fi
python3 - "$L_Q0" "$AG_QUALITY0" "$FOLD_TICKS" <<'LONE' || fail "the lone rod's rise is not a quarter of a lone rod's factor"
import sys
first, now, ticks = float(sys.argv[1]), float(sys.argv[2]), int(sys.argv[3])
rise = now - first
expected = 0.22 * 0.22 * 10.0 * ticks
sys.exit(0 if abs(rise - expected) < 0.05 * max(1.0, expected) else 1)
LONE
[ "$AG_READY" = 1 ] || fail "the lone-rod agitator ran out of FE"
echo "  a rod alone rises 0.484 a tick (0.22² × 10), not the brief's 10: its factor is 0.22, not 1"

echo "== BI: a finished rod moves to the output box unless its slot is locked =="
energised_agitator "$SX" 101 154 5000
say "rftoolspower agitatelock $SX 101 154 2 on $((NONCE + 1))"
NONCE=$((NONCE + 1))
LINE=$(await_line "nonce=$NONCE")
[ -n "$LINE" ] || fail "no fresh agitatelock reply: $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE" >&2
eval "$(python3 "$PORT/tools/parse_agitator.py" "$LINE")"
[ "${ok:-0}" = 1 ] || fail "the agitatelock echo did not parse: $LINE"
expect_ag_lock 2 1
hold_rod_time 0.05
click_agitator "$SX" 101 154
hold_rod_time 0.05
click_agitator "$SX" 101 154
# Slots 0 and 1 hold the two short rods; slot 2 is empty and locked (its lock is the differential).
MOVED=0
for _ in $(seq 1 30); do
    agitator "$SX" 101 154
    [ "$AG_ROD0" = empty ] && [ "$AG_OUT0" = "$ROD_ITEM" ] && { MOVED=1; break; }
    ctl wait 5 >/dev/null
done
[ "$MOVED" = 1 ] || fail "neither short rod left its slot (slot0 '$AG_ROD0', out0 '$AG_OUT0')"
[ "$AG_OUT1" = "$ROD_ITEM" ] || fail "the second short rod did not reach output slot 1 ('$AG_OUT1')"
expect_ag_lock 2 1
echo "  both finished rods moved to the output box in order and the locked slot 2 kept its lock"

# The locked slot keeps a *rod*: put a spent rod into it and watch it stay.
say "rftoolspower agitatelock $SX 101 154 0 on $((NONCE + 1))"
NONCE=$((NONCE + 1))
LINE=$(await_line "nonce=$NONCE")
[ -n "$LINE" ] || fail "no fresh agitatelock reply for slot 0: $(ctl messages 8 | jq -c '.chat')"
eval "$(python3 "$PORT/tools/parse_agitator.py" "$LINE")"
expect_ag_lock 0 1
hold_rod_time 0.01
click_agitator "$SX" 101 154
KEPT=0
for _ in $(seq 1 30); do
    agitator "$SX" 101 154
    [ "$AG_ROD0" = "$ROD_ITEM" ] && { KEPT=1; break; }
    ctl wait 5 >/dev/null
done
[ "$KEPT" = 1 ] || fail "the rod clicked into the locked slot 0 never arrived ('$AG_ROD0')"
ctl wait 20 >/dev/null
agitator "$SX" 101 154
expect_ag_rod 0 "$ROD_ITEM"
python3 - "$AG_TIME0" <<'SPENT' || fail "the locked slot's rod is not spent (time $AG_TIME0)"
import sys
sys.exit(0 if float(sys.argv[1]) <= 0.0 else 1)
SPENT
echo "  a spent rod stays in its locked slot ($AG_ROD0, time $AG_TIME0) while an unlocked one moves out"

echo "== BJ: a blaze rod becomes a blazing rod, and an infused rod is refused =="
energised_agitator "$SX" 101 156 5000
hold minecraft:blaze_rod
click_agitator "$SX" 101 156
CONVERTED=0
for _ in $(seq 1 20); do
    agitator "$SX" 101 156
    [ "$AG_ROD0" = "$ROD_ITEM" ] && { CONVERTED=1; break; }
    ctl wait 5 >/dev/null
done
[ "$CONVERTED" = 1 ] || fail "the clicked blaze rod never became a blazing rod ('$AG_ROD0')"
echo "  a vanilla blaze rod became a blazing rod in slot 0"
# A blazing rod that has already been infused (steps < 64) is not valid on the left side.
ctl command "item replace entity @s hotbar.0 with $ROD_ITEM[rftoolspower:blazing_rod_data={steps:10,time:600,quality:60000,duration:20}] 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $(($SX - 2)).5 101 156.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at "$SX.5" 101.25 156.5 >/dev/null || fail "cannot aim at the agitator at $SX,101,156"
ctl interact "$SX" 101 156 up >/dev/null
ctl wait 10 >/dev/null
agitator "$SX" 101 156
expect_ag_rod 1 empty
SERVER_INV=$(server_inventory)
printf '%s' "$SERVER_INV" | grep -Eq 'steps: *10' \
    || fail "the refused infused rod is not in the server's inventory: $SERVER_INV"
echo "  an already-infused rod (steps 10) was refused and stayed in the server's inventory"

echo "== BK: the agitator takes 100 FE a tick from a neighbour and spends 10 =="
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",energy:100000}]" >/dev/null
ctl wait 6 >/dev/null
place_kept "$((SX + 1))" 101 160
energised_agitator "$SX" 101 160 0
# Each store's rate is measured against its own reply's tick (a store still moving is not
# conserved across two reads several ticks apart — the cell slice's trap 3).
agitator "$SX" 101 160
A_E0=$AG_ENERGY
A_T0=$AG_T
info "$((SX + 1))" 101 160
G_E0=$ENERGY
G_T0=$T
ctl wait 40 >/dev/null
agitator "$SX" 101 160
A_DT=$((AG_T - A_T0))
A_E1=$AG_ENERGY
info "$((SX + 1))" 101 160
G_DT=$((T - G_T0))
G_E1=$ENERGY
G_DE=$((G_E0 - G_E1))
A_DE=$((A_E1 - A_E0))
echo "  over $A_DT agitator / $G_DT generator ticks: generator $G_E0 -> $G_E1 (-$G_DE), agitator $A_E0 -> $A_E1 (+$A_DE)" >&2
[ "$A_DT" -ge 20 ] || fail "only $A_DT ticks passed; the window is too small to assert"
[ "$G_DE" = $((100 * G_DT)) ] || fail "the generator lost $G_DE FE over $G_DT ticks, expected $((100 * G_DT)) (the 100-a-tick insert cap)"
[ "$A_DE" = $((90 * A_DT)) ] || fail "the agitator gained $A_DE FE over $A_DT ticks, expected $((90 * A_DT)) (100 in, 10 spent)"
echo "  the buffer takes exactly 100 FE a tick and spends 10, so an idle box still nets 90"

echo "== BL: a finished rod's component reaches the output box and leaves with it =="
energised_agitator "$SX" 101 162 5000
hold_rod_time 5
click_agitator "$SX" 101 162
agitator "$SX" 101 162
[ "$AG_ROD0" = "$ROD_ITEM" ] || fail "the short rod did not land in slot 0 ('$AG_ROD0')"
Q_BEFORE=$AG_QUALITY0
python3 - "$Q_BEFORE" <<'ROSE' || fail "the short rod's quality did not rise in its slot ($Q_BEFORE)"
import sys
sys.exit(0 if float(sys.argv[1]) > 60000.0 else 1)
ROSE
OUT=0
for _ in $(seq 1 40); do
    agitator "$SX" 101 162
    [ "$AG_ROD0" = empty ] && [ "$AG_OUT0" = "$ROD_ITEM" ] && { OUT=1; break; }
    ctl wait 10 >/dev/null
done
[ "$OUT" = 1 ] || fail "the finished rod never reached output slot 0 ('$AG_OUT0')"
# A hopper under the agitator pulls the output slot out; its own inventory proves the item, and its
# `rftoolspower:blazing_rod_data` proves the component the agitator wrote.
ctl command "execute in minecraft:the_end run setblock $SX 100 162 minecraft:hopper[facing=down]" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$SX" 100 162)" = "minecraft:hopper" ] || fail "the hopper did not place under the agitator"
PULLED=0
for _ in $(seq 1 30); do
    ctl command "data get block $SX 100 162 Items" >/dev/null
    ctl wait 4 >/dev/null
    LINE=$(await_line 'has the following block data')
    case "$LINE" in
        *rftoolspower:blazing_rod_data*) PULLED=1; break ;;
    esac
    ctl wait 10 >/dev/null
done
[ "$PULLED" = 1 ] || fail "the hopper holds no blazing rod with its data: $LINE"
echo "  the hopper's Items: $(printf '%s' "$LINE" | cut -c1-220)" >&2
agitator "$SX" 101 162
expect_ag_out 0 empty
echo "  the agitated rod with its component left the agitator for the hopper"

echo "== BM: the store, the locks and the rods survive save + relaunch =="
say "rftoolspower agitatelock $SX 101 146 4 on $((NONCE + 1))"
NONCE=$((NONCE + 1))
LINE=$(await_line "nonce=$NONCE")
[ -n "$LINE" ] || fail "no fresh agitatelock reply before the save: $(ctl messages 8 | jq -c '.chat')"
eval "$(python3 "$PORT/tools/parse_agitator.py" "$LINE")"
expect_ag_lock 4 1
agitator "$SX" 101 146
SAVED_ENERGY=$AG_ENERGY; SAVED_QUALITY=$AG_QUALITY0
ctl save >/dev/null
ctl wait 10 >/dev/null
ctl quit >/dev/null 2>&1 || true
sleep 2
launch
ctl command "execute in minecraft:the_end run tp @s $((SX + 1)).5 101 146.5" >/dev/null
ctl wait 30 >/dev/null
[ "$(block_name "$SX" 101 146)" = "$AGITATOR" ] || fail "the agitator did not survive the relaunch"
agitator "$SX" 101 146
expect_ag_rod 0 "$ROD_ITEM"
expect_ag_lock 4 1
[ "$AG_ENERGY" -gt 0 ] || fail "the store is empty after the relaunch (was $SAVED_ENERGY)"
python3 - "$SAVED_QUALITY" "$AG_QUALITY0" <<'KEPTQUAL' || fail "after the relaunch slot 0's quality is $AG_QUALITY0, was $SAVED_QUALITY before the save"
import sys
sys.exit(0 if float(sys.argv[2]) >= float(sys.argv[1]) else 1)
KEPTQUAL
echo "  after save + relaunch: $AG_ENERGY FE, slot 0 still a rod at quality $AG_QUALITY0, lock 4 set"

echo "== BN: the agitator's refusals are parsed replies, and its recipe needs the parent =="
ctl command "execute in minecraft:the_end run setblock $SX 101 168 minecraft:stone" >/dev/null
ctl wait 4 >/dev/null
say "rftoolspower agitator $SX 101 168"
LINE=$(await_line "blazing agitator there")
[ -n "$LINE" ] || fail "no refusal for a position with no agitator: $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE" >&2
say "rftoolspower agitatelock $SX 101 146 9 on"
LINE=$(await_line "slot 9 is not one of 0..8")
[ -n "$LINE" ] || fail "no refusal for slot 9: $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE" >&2
say "rftoolspower agitatelock $SX 101 146 3 maybe"
LINE=$(await_line "unknown lock 'maybe'")
[ -n "$LINE" ] || fail "no refusal for the lock word 'maybe': $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE" >&2
# A stone is not a rod: the server keeps it and no slot takes it.
energised_agitator "$SX" 101 170 5000
ctl command "item replace entity @s hotbar.0 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $(($SX - 2)).5 101 170.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at "$SX.5" 101.25 170.5 >/dev/null || fail "cannot aim at the agitator at $SX,101,170"
ctl interact "$SX" 101 170 up >/dev/null
ctl wait 10 >/dev/null
agitator "$SX" 101 170
for slot in 0 1 2 3 4 5 6 7 8; do
    expect_ag_rod "$slot" empty
done
SERVER_INV=$(server_inventory)
case "$SERVER_INV" in
    *'"minecraft:stone"'*) ;;
    *) fail "the server lost the stone: a non-rod click must change nothing ($SERVER_INV)" ;;
esac
for cell in "$((SX - 1)) 101 170" "$SX 102 170" "$SX 101 171"; do
    [ "$(block_name $cell)" = "minecraft:air" ] \
        || fail "the refused stone was placed against the agitator at $cell ($(block_name $cell))"
done
echo "  a stone is refused as a rod, kept on the server and nothing is placed against the machine"
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
TX4=$((SX + 4)); TY4=101; TZ4=160
open_crafting_table "$TX4" "$TY4" "$TZ4"
for item in minecraft:blaze_rod minecraft:glass "minecraft:iron_ingot" "$STONE"; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 10 >/dev/null
# "XXX" / "GFG" / "iii": blaze rods where `#c:rods/blaze` belongs, glass where `#c:glass_blocks`,
# iron ingots at `i`, and a stone where `rftoolsbase:machine_frame` belongs.
place_one minecraft:blaze_rod 100
place_one minecraft:blaze_rod 101
place_one minecraft:blaze_rod 102
place_one minecraft:glass 103
place_one "$STONE" 104
place_one minecraft:glass 105
place_one minecraft:iron_ingot 106
place_one minecraft:iron_ingot 107
place_one minecraft:iron_ingot 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  the agitator's recipe with a stone where rftoolsbase:machine_frame belongs: '$RESULT'" >&2
[ "$RESULT" = "empty" ] || fail "the agitator's recipe crafted $RESULT without the parent"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
echo "  the machine frame and the absent #c:rods/blaze tag are the recipe's limit here"

echo "== BO: a rod with no catalyst does not move (the differential) =="
# BN left the player in creative for its crafting table; the clicks here are survival clicks (a
# creative hand keeps the clicked stack — the cell slice's trap).
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
energised_infuser "$SX" 101 172 5000
infuser "$SX" 101 172
[ "$IN_ENERGY" = 5000 ] || fail "the seeded infuser reads $IN_ENERGY FE, expected exactly 5000 (it has no way to spend it)"
[ "$IN_STEPS" = "-" ] || fail "a fresh infuser's input slot reports steps '$IN_STEPS', expected '-'"
expect_in_catalyst empty
hold_rod 20
click_infuser "$SX" 101 172
infuser "$SX" 101 172
expect_in_steps 64
[ "$IN_INPUT" = "$ROD_ITEM" ] || fail "the rod did not land in the input slot ('$IN_INPUT')"
echo "  the rod is in the input slot (steps=$IN_STEPS), the catalyst slot '$IN_CATALYST'"
I_T0=$IN_T; I_C0=$IN_COUNTER
ctl wait 25 >/dev/null
infuser "$SX" 101 172
inf_period "$I_C0" "$IN_COUNTER" "$I_T0" "$IN_T"
expect_in_steps 64
expect_in_quality 60000.000000
expect_in_duration 20.000000
expect_in_catalyst empty
[ "$IN_ENERGY" = 5000 ] || fail "the store moved to $IN_ENERGY FE with no catalyst"
[ "$PERIOD_REMAINDER" = 0 ] || fail "the counter does not close an 11-tick period (remainder $PERIOD_REMAINDER over $PERIOD_TICKS ticks)"
[ "$PERIOD_RUNS" -ge 1 ] || fail "the counter did not wrap in $PERIOD_TICKS ticks"
echo "  over $PERIOD_TICKS ticks the counter wrapped $PERIOD_RUNS time(s) and nothing was infused or spent"

echo "== BP: one nether star infuses once: a run on the 11th tick, +1,125 quality =="
energised_infuser "$SX" 101 174 5000
hold_rod 20
click_infuser "$SX" 101 174
infuser "$SX" 101 174
expect_in_steps 64
I_T0=$IN_T; I_C0=$IN_COUNTER; I_E0=$IN_ENERGY
hold minecraft:nether_star 1
click_infuser "$SX" 101 174
infuser "$SX" 101 174
expect_in_catalyst empty
expect_in_steps 63
# 60,000 + 60,000 × 120 / (100 × 64) = 61,125 — the brief's +112.5 is a factor 10 out.
expect_in_quality 61125.000000
expect_in_duration 20.375000
[ "$IN_ENERGY" = $((I_E0 - 10)) ] || fail "the store is $IN_ENERGY FE, expected $((I_E0 - 10)) (a run spends 10)"
inf_period "$I_C0" "$IN_COUNTER" "$I_T0" "$IN_T"
[ "$PERIOD_REMAINDER" = 0 ] || fail "the counter does not close an 11-tick period (remainder $PERIOD_REMAINDER over $PERIOD_TICKS ticks)"
[ "$PERIOD_RUNS" -ge 1 ] || fail "no counter tick happened in $PERIOD_TICKS ticks"
echo "  one star, one run: steps 64 -> $IN_STEPS, quality 60,000 -> $IN_QUALITY, duration 20 -> $IN_DURATION, store -10"

echo "== BQ: redstone is quality-only (+40 %) — the per-catalyst differential =="
energised_infuser "$SX" 101 176 5000
hold_rod 20
click_infuser "$SX" 101 176
infuser "$SX" 101 176
expect_in_steps 64
hold minecraft:redstone 1
click_infuser "$SX" 101 176
infuser "$SX" 101 176
expect_in_catalyst empty
expect_in_steps 63
expect_in_quality 60375.000000
expect_in_duration 20.000000
echo "  redstone: quality 60,000 -> $IN_QUALITY (+375), duration unchanged at $IN_DURATION (the star moved both)"

echo "== BR: a hopper feeds catalysts, and the counter's period is 11, not 10 =="
ctl command "execute in minecraft:the_end run setblock $SX 102 172 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
energised_infuser "$SX" 101 172 20000
hold_rod 20
click_infuser "$SX" 101 172
infuser "$SX" 101 172
expect_in_steps 64
[ "$IN_INPUT" = "$ROD_ITEM" ] || fail "the rod did not land in the input slot ('$IN_INPUT')"
# A hopper above the machine: one star at a time is pushed into the catalyst slot, so every run has
# one to eat (the input slot is occupied, and the output slot takes no insert).
ctl command "execute in minecraft:the_end run setblock $SX 102 172 minecraft:hopper[facing=down]" >/dev/null
ctl wait 4 >/dev/null
ctl command "item replace block $SX 102 172 container.0 with minecraft:nether_star 16" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$SX" 102 172)" = "minecraft:hopper" ] || fail "the hopper did not place above the infuser"
hopper_stars() { # hopper_stars X Y Z -> the first stack's count
    ctl command "data get block $1 $2 $3 Items[0].count" >/dev/null
    ctl wait 4 >/dev/null
    local line
    line=$(await_line 'has the following block data')
    printf '%s' "$line" | sed -n 's/.*has the following block data: *\([0-9-]*\).*/\1/p'
}
infuser "$SX" 101 172
I_T0=$IN_T; I_C0=$IN_COUNTER; I_E0=$IN_ENERGY; I_STEPS0=$IN_STEPS
I_Q0=$IN_QUALITY; I_D0=$IN_DURATION
# Wait until the 11- and 10-tick predictions for this phase differ, so the selftest's inversion is
# a real difference and not a coincidence of the window.
for attempt in $(seq 1 8); do
    ctl wait 11 >/dev/null
    infuser "$SX" 101 172
    inf_period "$I_C0" "$IN_COUNTER" "$I_T0" "$IN_T"
    [ "$PERIOD_FIELD" != "$PERIOD_TEN" ] && [ "$PERIOD_RUNS" -ge 3 ] && break
done
RUNS=$((I_STEPS0 - IN_STEPS))
STARS=$(hopper_stars "$SX" 102 172)
[ -n "$STARS" ] || fail "the hopper did not answer its own stack count"
# One catalyst a run, conserved exactly: 16 seeded = runs so far + what the hopper still holds + the
# one in the catalyst slot (a run consumes the slot's star before the hopper refills it). `steps`
# names the runs exactly, so this needs no timing assumption between the two reads.
CAT_N=${IN_CATALYST_COUNT:-0}
TOTAL=$(( (64 - IN_STEPS) + STARS + CAT_N ))
echo "  over $PERIOD_TICKS ticks: $RUNS run(s) (counter wrapped $PERIOD_RUNS), '$STARS' stars left in the hopper ($CAT_N in the slot), store $I_E0 -> $IN_ENERGY" >&2
# One catalyst a run, conserved: 16 seeded = runs + what the hopper holds + what the catalyst slot
# holds. The hopper and the infuser are two reads a few ticks apart (the campaign's trap 3), so a
# star that moved from the hopper into the slot between them is counted on neither side: 16 or 15.
[ "$TOTAL" -ge 15 ] && [ "$TOTAL" -le 16 ] \
    || fail "the 16 seeded nether stars are not one a run: $((64 - IN_STEPS)) runs + '$STARS' in the hopper + $CAT_N in the slot = $TOTAL"
[ "$PERIOD_REMAINDER" = 0 ] || fail "the counter does not close an 11-tick period (remainder $PERIOD_REMAINDER over $PERIOD_TICKS ticks)"
[ "$PERIOD_RUNS" -ge 3 ] || fail "only $PERIOD_RUNS counter tick(s) in $PERIOD_TICKS ticks; the window is too small to assert the period"
[ "$PERIOD_RUNS" = "$PERIOD_FIELD" ] || fail "the counter wrapped $PERIOD_RUNS times, not floor((Δt + 10 - counter0)/11) = $PERIOD_FIELD over $PERIOD_TICKS ticks (counter0 $I_C0): the period is 11"
[ "$RUNS" -le "$PERIOD_RUNS" ] || fail "$RUNS runs in $PERIOD_RUNS counter ticks: a run tick cannot be outrun"
[ "$RUNS" -ge 1 ] || fail "the machine never ran"
[ $((I_E0 - IN_ENERGY)) = $((10 * RUNS)) ] || fail "the store fell $((I_E0 - IN_ENERGY)) FE over $RUNS runs, expected $((10 * RUNS))"
python3 - "$RUNS" "$I_Q0" "$IN_QUALITY" "$I_D0" "$IN_DURATION" <<'INFOLD' \
    || fail "the rod is not the catalyst's per-run percentage fold (quality $I_Q0 -> $IN_QUALITY, duration $I_D0 -> $IN_DURATION over $RUNS runs)"
import struct
import sys
runs, q0, q1, d0, d1 = int(sys.argv[1]), *map(float, sys.argv[2:6])
f32 = lambda x: struct.unpack("<f", struct.pack("<f", x))[0]
quality, duration = f32(q0), f32(d0)
for _ in range(runs):
    quality = f32(quality + f32(f32(quality * f32(120.0)) / f32(100.0 * 64.0)))
    duration = f32(duration + f32(f32(duration * f32(120.0)) / f32(100.0 * 64.0)))
sys.exit(0 if abs(quality - q1) < 0.5 and abs(duration - d1) < 0.01 else 1)
INFOLD
if [ "$SELFTEST_INFUSER" = 1 ]; then
    echo "(selftest: asserting the brief's 10-tick period: $PERIOD_TEN counter ticks, not the artefact's 11)"
    [ "$PERIOD_RUNS" = "$PERIOD_TEN" ] || fail "selftest: the counter wrapped $PERIOD_RUNS times in $PERIOD_TICKS ticks — one run every 11 (floor((Δt + 10 − counter0)/11) = $PERIOD_FIELD), not the brief's 10-tick period ($PERIOD_TEN) — the assertion is alive"
fi
echo "  one catalyst a run, 10 FE a run, and $RUNS runs in $PERIOD_TICKS ticks (the artefact's 11, not the field's 10)"

echo "== BS: the infuser's refusals parse, a stone is refused, and its recipe needs the parent =="
ctl command "execute in minecraft:the_end run setblock $SX 101 168 minecraft:stone" >/dev/null
ctl wait 4 >/dev/null
say "rftoolspower infuser $SX 101 168"
LINE=$(await_line "blazing infuser there")
[ -n "$LINE" ] || fail "no refusal for a position with no infuser: $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE" >&2
# A stone is neither a rod nor a catalyst: the server keeps it and no slot takes it.
energised_infuser "$SX" 101 174 5000
ctl command "item replace entity @s hotbar.0 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $(($SX - 2)).5 101 174.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at "$SX.5" 101.5 174.5 >/dev/null || fail "cannot aim at the infuser at $SX,101,174"
ctl interact "$SX" 101 174 >/dev/null
ctl wait 10 >/dev/null
infuser "$SX" 101 174
[ "$IN_INPUT" = empty ] || fail "the input slot took a stone ('$IN_INPUT')"
[ "$IN_CATALYST" = empty ] || fail "the catalyst slot took a stone ('$IN_CATALYST')"
SERVER_INV=$(server_inventory)
case "$SERVER_INV" in
    *'"minecraft:stone"'*) ;;
    *) fail "the server lost the stone: a refused click must change nothing ($SERVER_INV)" ;;
esac
for cell in "$((SX - 1)) 101 174" "$SX 102 174" "$SX 101 175"; do
    [ "$(block_name $cell)" = "minecraft:air" ] \
        || fail "the refused stone was placed against the infuser at $cell ($(block_name $cell))"
done
echo "  a stone is refused, kept on the server and nothing is placed against the machine"
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
TX9=$((SX + 4)); TY9=101; TZ9=176
open_crafting_table "$TX9" "$TY9" "$TZ9"
for item in minecraft:blaze_rod minecraft:iron_ingot "$STONE"; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 10 >/dev/null
# "iXi" / "sFs" / "iXi": iron ingots at `i`, blaze rods where `#c:rods/blaze` belongs, and stones
# where the parent's `rftoolsbase:dimensionalshard` (`s`) and `rftoolsbase:machine_frame` (`F`) go.
place_one minecraft:iron_ingot 100
place_one minecraft:blaze_rod 101
place_one minecraft:iron_ingot 102
place_one "$STONE" 103
place_one "$STONE" 104
place_one "$STONE" 105
place_one minecraft:iron_ingot 106
place_one minecraft:blaze_rod 107
place_one minecraft:iron_ingot 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  the infuser's recipe with stones where the parent's items belong: '$RESULT'" >&2
[ "$RESULT" = "empty" ] || fail "the infuser's recipe crafted $RESULT without the parent"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
echo "  the parent's dimensional shard and machine frame are the recipe's limit here"

DIM_SIMPLE_ITEM=rftoolspower:dimensionalcell_simple
DIM_CARD_ITEM=rftoolspower:powercell_card

dim_cell_state() { # dim_cell_state X Y Z — the `/rftoolspower dimcell` line, parsed
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower dimcell $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower dimcell reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_dimcell.py" "$line" --nonce "$NONCE")"
    [ "${ok:-0}" = 1 ] || fail "the dimensional-cell line did not parse: $line"
    echo "  $line" >&2
}

dim_side_set() { # dim_side_set X Y Z FACE MODE
    local line
    say "rftoolspower dimside $1 $2 $3 $4 $5"
    line=$(await_line "Dimensional Cell side at $1,$2,$3: $4 $5")
    [ -n "$line" ] || fail "no 'Dimensional Cell side' reply for $4 $5: $(ctl messages 8 | jq -c '.chat')"
    echo "  $line" >&2
}

dim_give_cell() { # dim_give_cell X Y Z [ENERGY]
    local x=$1 y=$2 z=$3 energy=${4:-}
    ctl command "gamemode creative" >/dev/null
    ctl command "clear @s" >/dev/null
    if [ -n "$energy" ]; then
        ctl command "give @s $DIM_SIMPLE_ITEM[minecraft:block_entity_data={id:\"rftoolspower:dimensionalcell_block_entity\",energy:$energy}]" >/dev/null
    else
        ctl command "give @s $DIM_SIMPLE_ITEM" >/dev/null
    fi
    ctl wait 8 >/dev/null
    place_held "$x" "$y" "$z" "$DIM_SIMPLE_ITEM"
}

dim_click_card() { # dim_click_card X Y Z ID — click a card carrying {id:ID} into the cell
    local x=$1 y=$2 z=$3 id=$4 line
    ctl command "gamemode creative" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "give @s $DIM_CARD_ITEM[rftoolspower:powercard_data={id:$id}] 1" >/dev/null
    ctl wait 10 >/dev/null
    # The gate: the typed component round-trips on the existing item, read from the live hand.
    NONCE=$(( ${NONCE:-0} + 1 ))
    say "rftoolspower card $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "blocked(dimensional-cell-carrier): no /rftoolspower card reply: $(ctl messages 8 | jq -c '.chat')"
    local card_item card_net
    card_item=$(printf '%s\n' "$line" | sed -n 's/.*item=\([^ ]*\).*/\1/p')
    card_net=$(printf '%s\n' "$line" | sed -n 's/.*net=\(-[0-9]*\|[0-9]*\).*/\1/p')
    echo "  GATE: $line" >&2
    [ "$card_item" = "$DIM_CARD_ITEM" ] && [ "$card_net" = "$id" ] \
        || fail "blocked(dimensional-cell-carrier): the card component did not round-trip: item=$card_item net=$card_net, expected $DIM_CARD_ITEM/$id"
    # A survival click is needed so the stack really leaves the hand (slice 13's trap).
    ctl command "gamemode survival" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "give @s $DIM_CARD_ITEM[rftoolspower:powercard_data={id:$id}] 1" >/dev/null
    ctl wait 8 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl look-at "$x.5" 101.5 "$z.5" >/dev/null \
        || fail "cannot aim at the dimensional cell at $x,101,$z"
    ctl interact "$x" 101 "$z" >/dev/null
    ctl wait 10 >/dev/null
    close_any_screen
    dim_cell_state "$x" 101 "$z"
    [ "$DNET" = "$id" ] \
        || fail "blocked(dimensional-cell-carrier): the cell did not bind to the card's channel: net=$DNET, expected $id"
    ctl command "gamemode creative" >/dev/null
    ctl wait 4 >/dev/null
}

dimensionalcell_phases() {
# --- the dimensional cell (slice 14) -----------------------------------------
# `DimensionalCellConfiguration` @ e44463ca: rfPerTick 5000, rfPerNormalCell 1,000,000,
# simpleFactor 4, advancedFactor 4. `getPowerFactor` 1/4/16 gives simple 250,000/1,250,
# normal 1,000,000/5,000, advanced 4,000,000/20,000. Two simple cells linked by a card at
# z=204 and z=208 are four blocks apart, so adjacency cannot explain the shared pool.

echo "== DA: the carrier gate — a typed component round-trips and binds a cell to a channel =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 208.5" >/dev/null
ctl wait 40 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 200 $((SX + 8)) 100 216 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 204)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 204)" = minecraft:stone ] || fail "no floor under the dimensional-cell arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 200 $((SX + 8)) 108 216 minecraft:air" >/dev/null
ctl wait 8 >/dev/null

dim_give_cell "$SX" 101 204
dim_cell_state "$SX" 101 204
[ "$DTILE" = simple ] || fail "the cell is tier $DTILE, expected simple"
[ "$DN" = 1 ] || fail "a lone cell reports $DN members, expected 1"
[ "$DNET" = -1 ] || fail "a fresh cell is unlinked (net=$DNET), expected -1"
[ "$DNCAP" = 250000 ] || fail "the simple cell's capacity is $DNCAP, expected 250,000"
[ "$DLCAP" = 250000 ] || fail "the simple cell's own limit is $DLCAP, expected 250,000"
echo "  a fresh simple cell reads 0/250,000, one member, net=-1, six NONE faces"
dim_click_card "$SX" 101 204 7
echo "  the card's rftoolspower:powercard_data={id:7} round-tripped and bound cell A to channel 7"

echo "== DB: two card-linked cells four blocks apart share one store and one capacity =="
dim_give_cell "$SX" 101 208
dim_click_card "$SX" 101 208 7
dim_cell_state "$SX" 101 204
[ "$DN" = 2 ] || fail "the linked pair reads $DN members, expected 2 (the cells are 4 blocks apart)"
[ "$DNET" = 7 ] || fail "cell A's channel is $DNET, expected 7"
[ "$DNCAP" = 500000 ] || fail "the pair's capacity is $DNCAP, expected 2 x 250,000"
dim_cell_state "$SX" 101 208
[ "$DN" = 2 ] || fail "cell B reads $DN members, expected the same two"
[ "$DNCAP" = 500000 ] || fail "cell B's shared capacity is $DNCAP, expected 500,000"
# The differential: an unlinked cell of the same tier stays at its own capacity.
dim_give_cell "$SX" 101 212
dim_cell_state "$SX" 101 212
[ "$DN" = 1 ] && [ "$DNET" = -1 ] || fail "an unlinked cell joined the pool: n=$DN net=$DNET"
[ "$DNCAP" = 250000 ] || fail "the unlinked differential reads $DNCAP, expected 250,000"
if [ "$SELFTEST_DIM" = 1 ]; then
    echo "(selftest: asserting the normal tier's 1,000,000 capacity on the simple pair)"
    [ "$DNCAP" = 500000 ] \
        || fail "selftest: the simple pair's capacity is $DNCAP (500,000), so asserting 1,000,000 fails — the assertion is alive"
fi
echo "  the pair reads one 0/500,000 pool (n=2) at both ends; a same-tier cell with no card stays 0/250,000"

echo "== DC: an insert into cell A raises cell B by exactly 1,250 FE a tick =="
# The generator pushes 2,000 a tick; the simple cell's per-side cap is 1,250, so the *cell* sets
# the rate. Sample at both ends of a window using each reply's own t= and network= values.
dim_side_set "$SX" 101 204 west input
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:0,burn_max:0,energy:100000}]" >/dev/null
ctl wait 8 >/dev/null
place_held "$((SX - 1))" 101 204 "$BLOCK"
info "$((SX - 1))" 101 204
# The generator starts pushing the moment it is placed, so the first read sees whatever is left
# of the seeded 100,000 — the assertion below is the cell's per-side rate from two cell replies,
# not the generator's untouched initial store.
BW_G0=$ENERGY
[ "$BW_G0" -gt 0 ] && [ "$BW_G0" -le 100000 ] \
    || fail "the seeded generator reads $BW_G0 FE, expected 1..100,000"
ctl wait 2 >/dev/null
dim_cell_state "$SX" 101 208
BW_T0=$DT; BW_E0=$DNETWORK
ctl wait 24 >/dev/null
dim_cell_state "$SX" 101 208
BW_DT=$((DT - BW_T0)); BW_DE=$((DNETWORK - BW_E0))
echo "  read at cell B over $BW_DT ticks: shared store $BW_E0 -> $DNETWORK (+$BW_DE FE)"
[ "$BW_DT" -ge 12 ] || fail "only $BW_DT ticks passed; the rate window is too small"
[ "$BW_DE" -gt 0 ] || fail "an insert into cell A never reached cell B: +$BW_DE over $BW_DT ticks"
[ "$BW_DE" = $((1250 * BW_DT)) ] \
    || fail "cell B rose $BW_DE FE over $BW_DT ticks, expected 1250 x $BW_DT = $((1250 * BW_DT)): the artefact's simple per-side rate is 1,250, not the generator's 2,000"
if [ "$SELFTEST_DIM" = 1 ]; then
    echo "(selftest: asserting the normal tier's 5,000 per-side rate on the simple pair)"
    [ "$BW_DE" = $((5000 * BW_DT)) ] \
        || fail "selftest: the shared store rose $BW_DE over $BW_DT ticks (1,250 a tick), so asserting 5,000 a tick fails — the assertion is alive"
fi
dim_cell_state "$SX" 101 212
[ "$DNETWORK" = 0 ] || fail "the unlinked differential changed store: $DNETWORK (expected 0)"
echo "  the link crosses four blocks: 1,250 FE a tick from two replies' own t= values; the unlinked cell stays empty"

echo "== DD: an OUTPUT face pushes the pool into a neighbour at the same per-side rate =="
# The generator may refuse a setblock while its block entity is loaded; closing cell A's INPUT face
# is the reliable way to stop its 2,000-a-tick push, so only the OUTPUT face feeds the receiver.
dim_side_set "$SX" 101 204 west none
ctl command "execute in minecraft:the_end run setblock $((SX - 1)) 101 204 minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 208 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 208 $BIG_RECEIVER" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$((SX + 1))" 101 208)" = "$BIG_RECEIVER" ] \
    || fail "the harness receiver did not place east of cell B"
dim_side_set "$SX" 101 208 east output
ctl wait 2 >/dev/null
dim_cell_state "$SX" 101 204
BX_T0=$DT; BX_E0=$DNETWORK
# A fresh receiver has no `energy` NBT key yet, so its initial store is exactly 0; asking
# /data get for a missing key answers "Found no elements matching energy" instead of 0.
BX_R0=0
ctl wait 16 >/dev/null
dim_cell_state "$SX" 101 204
BX_DT=$((DT - BX_T0)); BX_DE=$((BX_E0 - DNETWORK))
BX_R1=$(energy_of "$((SX + 1))" 101 208)
echo "  over $BX_DT ticks: the pool fell $BX_DE FE and the receiver gained $((BX_R1 - BX_R0))"
[ "$BX_DT" -ge 8 ] || fail "the output window is only $BX_DT ticks"
[ "$BX_DE" = $((1250 * BX_DT)) ] \
    || fail "the OUTPUT face moved $BX_DE FE over $BX_DT ticks, expected 1250 x $BX_DT"
[ $((BX_R1 - BX_R0)) -gt 0 ] \
    || fail "the OUTPUT face never reached the receiver: it still holds $((BX_R1 - BX_R0)) FE"
echo "  OUTPUT moves the artefact's 1,250 FE a side a tick out of the shared pool"

echo "== DE: the card's plain recipe crafts and consumes; the cell recipes need the parent =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 214
for item in minecraft:gold_nugget minecraft:paper minecraft:redstone; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 10 >/dev/null
# rgr / gpg / rgr
place_one minecraft:redstone 100
place_one minecraft:gold_nugget 101
place_one minecraft:redstone 102
place_one minecraft:gold_nugget 103
place_one minecraft:paper 104
place_one minecraft:gold_nugget 105
place_one minecraft:redstone 106
place_one minecraft:gold_nugget 107
place_one minecraft:redstone 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
[ "$RESULT" = "$DIM_CARD_ITEM" ] \
    || fail "the card's plain vanilla recipe crafted '$RESULT', expected $DIM_CARD_ITEM"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
# Slot 200 lands the result on the cursor; slot 8 is where the other recipes park their output.
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count "$DIM_CARD_ITEM")" -ge 1 ] \
    || fail "the crafted card never reached the inventory: $(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
[ "$(held_count minecraft:gold_nugget)" = 12 ] \
    || fail "the craft did not consume four gold nuggets: $(held_count minecraft:gold_nugget) left"
[ "$(held_count minecraft:paper)" = 15 ] \
    || fail "the craft did not consume one paper: $(held_count minecraft:paper) left"
[ "$(held_count minecraft:redstone)" = 12 ] \
    || fail "the craft did not consume four redstone: $(held_count minecraft:redstone) left"
echo "  the card crafts from 4 gold nuggets, 1 paper and 4 redstone, and the ingredients were consumed"
# The cell recipes centre on rftoolsbase:machine_frame / infused_diamond, which this build lacks.
ctl command "clear @s" >/dev/null
for item in "$STONE" minecraft:prismarine_shard minecraft:diamond minecraft:redstone_block minecraft:emerald; do
    ctl command "give @s $item 16" >/dev/null
done
ctl wait 10 >/dev/null
place_one "$STONE" 100
place_one minecraft:diamond 101
place_one minecraft:redstone_block 102
place_one minecraft:prismarine_shard 103
place_one "$STONE" 104
place_one minecraft:prismarine_shard 105
place_one minecraft:redstone_block 106
place_one minecraft:diamond 107
place_one minecraft:redstone_block 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
[ "$RESULT" = empty ] \
    || fail "a dimensional cell crafted as '$RESULT' without the parent's machine_frame"
ctl close >/dev/null 2>&1 || true
echo "  with a stone (or diamond) where the parent's machine frame / infused diamond belongs, the cell recipes craft nothing; DM crafts simple+normal with the real frame"
    # Slice 15: this helper is self-contained so SELFTEST=dimcell-drop can run it alone.
    dimcell_drop_phases
    # Slice 16: likewise self-contained so SELFTEST=dimcell-charge can run it alone.
    dimcell_charge_phases
    # Slice 17: likewise self-contained so SELFTEST=dimcell-copy can run it alone.
    dimcell_copy_phases
    # Slice 18: likewise self-contained so SELFTEST=dimcell-recipes can run it alone.
    dimcell_recipes_phases
    # Slice 19: likewise self-contained so SELFTEST=generator-recipe can run it alone.
    generator_recipe_phases
    # Slice 20: likewise self-contained so SELFTEST=monitor-recipe can run it alone.
    monitor_recipe_phases
    # Slice 21: likewise self-contained so SELFTEST=ender-monitor can run it alone.
    ender_monitor_recipe_phases
    # Slice 22: likewise self-contained so SELFTEST=dimcell-advanced can run it alone.
    dimcell_advanced_recipe_phases
    # Slice 23: likewise self-contained so SELFTEST=cell1-recipe can run it alone.
    cell1_recipe_phases
    # Slice 24: likewise self-contained so SELFTEST=endergenic-recipe can run it alone.
    endergenic_recipe_phases
    # Slice 25: likewise self-contained so SELFTEST=powerlevel-recipe can run it alone.
    powerlevel_recipe_phases
    # Slice 27: likewise self-contained so SELFTEST=powercore2-recipe can run it alone.
    powercore2_recipe_phases
    # Slice 28: likewise self-contained so SELFTEST=cell2-recipe can run it alone.
    cell2_recipe_phases
    # Slice 29: likewise self-contained so SELFTEST=cell3-recipe can run it alone.
    cell3_recipe_phases
    # Slice 31: likewise self-contained so SELFTEST=fuel-payload can run it alone.
    fuel_payload_phases
}

# --- the dimensional cell's own item payload (slice 15) --------------------------------------
# The artefact's `DimensionalCellModule` loot copies `ITEM_DIMENSIONAL_CELL_DATA`, whose
# `DimensionalCellData` record is `{energy, totalInserted, totalExtracted, networkId}`; `getDrops`
# writes the store into it and `setPlacedBy` restores it. This port carries the two fields that
# change behaviour (the store and the channel) on `minecraft:block_entity_data` and clamps the store
# to the tier on placement. A fresh band at z=220/224 keeps this leg independent of DA–DE's stores.
dimcell_drop_phases() {
echo "== DF: a broken linked cell carries its store and channel, and placing it restores the pool =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 224.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 218 $((SX + 8)) 100 234 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 220)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 220)" = minecraft:stone ] || fail "no floor under the drop-payload arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 218 $((SX + 8)) 108 234 minecraft:air" >/dev/null
ctl wait 8 >/dev/null

dim_give_cell "$SX" 101 220
dim_click_card "$SX" 101 220 17
dim_give_cell "$SX" 101 224
dim_click_card "$SX" 101 224 17
# Seed a known store on cell A only; the pool's store is the sum of the members' own stores.
ctl command "execute in minecraft:the_end run data merge block $SX 101 220 {energy:100000}" >/dev/null
ctl wait 8 >/dev/null
dim_cell_state "$SX" 101 220
[ "$DN" = 2 ] || fail "the linked pair reads $DN members, expected 2"
[ "$DNET" = 17 ] || fail "cell A's channel is $DNET, expected 17"
[ "$DNETWORK" = 100000 ] || fail "the seeded pool reads $DNETWORK, expected 100,000"

ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
# A survival `ctl break` is flaky here (the card in the cell's slot drops too and item entities
# appear a variable number of ticks later), so destroy the block through the game's drop path:
# `/setblock ... destroy` runs its loot table and fires `block_drops` deterministically.
ctl command "execute in minecraft:the_end run setblock $SX 101 220 minecraft:air destroy" >/dev/null
ctl wait 20 >/dev/null
[ "$(block_name "$SX" 101 220)" = minecraft:air ] || fail "the cell at $SX,101,220 was not destroyed"
# The card from the cell's slot is collected first, so collect until the cell itself is held, then
# read its payload off the live held stack with `data get`.
for attempt in 1 2 3 4 5; do
    ctl collect 8 >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    [ "$(held_count "$DIM_SIMPLE_ITEM")" != 0 ] && break
    ctl command "execute in minecraft:the_end run tp @s $SX.5 101 220.5" >/dev/null
    ctl wait 12 >/dev/null
    [ "$(held_count "$DIM_SIMPLE_ITEM")" != 0 ] && break
done
[ "$(held_count "$DIM_SIMPLE_ITEM")" != 0 ] \
    || fail "the broken cell item was never collected: items=$(ctl entities 12 item | jq -c .) inventory=$(ctl inventory | jq -c '{hotbar,main}')"
DROP_LINE=$(held_item_line_for "$DIM_SIMPLE_ITEM")
[ -n "$DROP_LINE" ] || fail "no /data get reply for the picked-up dimensional cell: $(ctl messages 8 | jq -c '.chat')"
echo "  $DROP_LINE" >&2
DROP=$(python3 "$PORT/tools/parse_dimdrop.py" "$DROP_LINE" 100000 17 rftoolspower:dimensionalcell_block_entity) || true
DD=$(printf '%s\n' "$DROP" | sed -e 's/^ok=/DD_OK=/' -e 's/^component=/DD_COMPONENT=/' -e 's/^energy=/DD_ENERGY=/' -e 's/^network=/DD_NETWORK=/')
eval "$DD"
[ "${DD_OK:-0}" = 1 ] \
    || fail "the dropped cell does not carry energy=100000 network=17 on its own type: $DROP_LINE"
echo "  the broken cell's item carries energy=$DD_ENERGY network=$DD_NETWORK"
if [ "$SELFTEST_DIMDROP" = 1 ]; then
    # The inversion: assert the artefact's data-copy path did *not* run — an un-clamped store and
    # no channel. The real 100000/17 makes this fail, so the payload assertion can fail.
    [ "$DD_ENERGY" = 999999 ] && [ "$DD_NETWORK" = -1 ] \
        || fail "selftest: the drop carries energy=$DD_ENERGY network=$DD_NETWORK (artefact: 100000/17), so asserting an un-clamped, unlinked store fails — the assertion is alive"
fi

# Four blocks from its partner at z=224, the placed item restores the shared pool and the link.
place_held "$SX" 101 220 "$DIM_SIMPLE_ITEM"
dim_cell_state "$SX" 101 220
[ "$DN" = 2 ] || fail "the placed-back cell reads $DN members, expected 2"
[ "$DNET" = 17 ] || fail "the placed-back cell's channel is $DNET, expected 17"
[ "$DNETWORK" = 100000 ] || fail "the restored pool reads $DNETWORK, expected the same 100,000"
dim_cell_state "$SX" 101 224
[ "$DN" = 2 ] && [ "$DNET" = 17 ] && [ "$DNETWORK" = 100000 ] \
    || fail "the partner did not see the restored pool: n=$DN net=$DNET network=$DNETWORK"
echo "  placed four blocks from its partner: n=2 net=17 with the same 100,000 FE pool at both ends"

echo "== DG: a doctored store above 250,000 clamps on placement, keeping the channel =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "give @s $DIM_SIMPLE_ITEM[minecraft:block_entity_data={id:\"rftoolspower:dimensionalcell_block_entity\",energy:999999,network:17}]" >/dev/null
ctl wait 8 >/dev/null
place_held "$SX" 101 228 "$DIM_SIMPLE_ITEM"
dim_cell_state "$SX" 101 228
[ "$DLOCAL" = 250000 ] \
    || fail "a doctored 999,999 FE item placed as $DLOCAL, expected the simple tier's clamp 250,000"
[ "$DNET" = 17 ] || fail "the clamp lost the channel: net=$DNET, expected 17"
echo "  a 999,999 FE item clamps to local=250,000 and still reads net=17"

echo "== DH: a fresh unlinked cell's drop carries no payload (the differential) =="
dim_give_cell "$SX" 101 232
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run setblock $SX 101 232 minecraft:air destroy" >/dev/null
ctl wait 20 >/dev/null
pick_up_item "$SX" 101 232 "$DIM_SIMPLE_ITEM"
FRESH_LINE=$(held_item_line_for "$DIM_SIMPLE_ITEM")
DROP=$(python3 "$PORT/tools/parse_dimdrop.py" "$FRESH_LINE" none) || true
DH=$(printf '%s\n' "$DROP" | sed -e 's/^ok=/DH_OK=/' -e 's/^component=/DH_COMPONENT=/')
eval "$DH"
[ "${DH_OK:-0}" = 1 ] \
    || fail "a fresh unlinked cell's drop carried a payload: $FRESH_LINE"
echo "  a fresh unlinked cell drops no store and no channel — the payload is not vacuous"
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# --- the dimensional cell's charge-item slot (slice 16) ---------------------------------------
# Upstream `DimensionalCellTileEntity.handleChargingItem` (slot 2, `SLOT_CHARGEITEM`):
# `min(CHARGEITEMPERTICK, getEnergyStored())` — 30,000 FE a tick from
# `DimensionalCellConfiguration.powercellChargePerTick` — inserted into the slot item's energy
# handler and extracted from the pool (`getEnergyStored`/`extractEnergyInternal`: the local store
# unlinked, the shared network store linked). A powercell item answers that handler with the energy
# int in its `minecraft:block_entity_data`, the same store placement reads (slice 11's carrier).
#
# At 30,000 FE a tick a 100,000 FE pool drains in four ticks, and two back-to-back replies are
# 10-16 ticks apart, so the rate window is measured frozen: freeze the clock, insert the item,
# read a baseline, step exactly two server ticks, and read again — the two replies' own `t=`
# stamps name the window whatever the harness latency is. A frozen read polls with `sleep`, never
# `ctl wait` (which counts game ticks and would never return while frozen).
dim_cell_state_frozen() { # dim_cell_state_frozen X Y Z — as dim_cell_state, without ctl wait
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line="" tries
    say "rftoolspower dimcell $1 $2 $3 $NONCE"
    for tries in $(seq 1 50); do
        line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
        [ -n "$line" ] && break
        sleep 0.2
    done
    [ -n "$line" ] || fail "no fresh frozen /rftoolspower dimcell reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_dimcell.py" "$line" --nonce "$NONCE")"
    [ "${ok:-0}" = 1 ] || fail "the frozen dimensional-cell line did not parse: $line"
    echo "  $line" >&2
}

dimcell_charge_phases() {
echo "== DI: a powercell item in the charge slot takes exactly 30,000 FE a tick out of the pool =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 244.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 236 $((SX + 8)) 100 252 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 240)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 240)" = minecraft:stone ] || fail "no floor under the dimcell-charge arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 236 $((SX + 8)) 108 252 minecraft:air" >/dev/null
ctl wait 8 >/dev/null

dim_give_cell "$SX" 101 240
dim_click_card "$SX" 101 240 23
dim_give_cell "$SX" 101 244
dim_click_card "$SX" 101 244 23
# Seed a known pool on cell A only; with no charge item and no OUTPUT face it cannot move.
ctl command "execute in minecraft:the_end run data merge block $SX 101 240 {energy:100000}" >/dev/null
ctl wait 8 >/dev/null
dim_cell_state "$SX" 101 240
[ "$DN" = 2 ] || fail "the linked pair reads $DN members, expected 2"
[ "$DNET" = 23 ] || fail "cell A's channel is $DNET, expected 23"
[ "$DNETWORK" = 100000 ] || fail "the seeded pool reads $DNETWORK, expected 100,000"
[ "$DCHARGE_ITEM" = empty ] || fail "a fresh linked cell already holds a charge item: '$DCHARGE_ITEM'"
echo "  card-linked pair (net=23) seeded to a 100,000 FE pool, charge slot empty"

# Click a plain cell1 item (energy 0) into the charge slot, frozen so no tick can drain the pool
# between the insertion and the baseline read.
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "give @s $CELL 1" >/dev/null
ctl wait 8 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 240.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at "$SX.5" 101.5 240.5 >/dev/null \
    || fail "cannot aim at the dimensional cell at $SX,101,240"
ctl command "tick freeze" >/dev/null
ctl interact "$SX" 101 240 >/dev/null
sleep 1
dim_cell_state_frozen "$SX" 101 240
for attempt in 1 2 3; do
    [ "$DCHARGE_ITEM" = "$CELL" ] && break
    ctl command "tick step 1" >/dev/null
    sleep 0.5
    dim_cell_state_frozen "$SX" 101 240
done
[ "$DCHARGE_ITEM" = "$CELL" ] \
    || fail "the right click did not put the powercell in the charge slot: '$DCHARGE_ITEM'"
[ "$DCHARGE_CAP" = yes ] || fail "the charge item answers no item-energy capability (cap=$DCHARGE_CAP)"
DI_T0=$DT; DI_FE0=$DCHARGE_FE; DI_E0=$DNETWORK
ctl command "tick step 2" >/dev/null
sleep 0.5
dim_cell_state_frozen "$SX" 101 240
ctl command "tick unfreeze" >/dev/null
close_any_screen
DI_DT=$((DT - DI_T0)); DI_DFE=$((DCHARGE_FE - DI_FE0)); DI_DE=$((DI_E0 - DNETWORK))
echo "  frozen window: replies at t=$DI_T0 -> $DT (dt=$DI_DT), pool $DI_E0 -> $DNETWORK, item $DI_FE0 -> $DCHARGE_FE FE"
[ "$DI_DT" -ge 1 ] || fail "the two frozen replies name $DI_DT ticks; the window did not step"
if [ "$SELFTEST_DIMCHARGE" = 1 ]; then
    echo "(selftest: asserting the generator's 1,000 FE a tick charge rate on the dimensional cell)"
    [ "$DI_DFE" = $((1000 * DI_DT)) ] \
        || fail "selftest: the item gained $DI_DFE FE over $DI_DT ticks ($((DI_DFE / DI_DT)) a tick, artefact: 30,000), so asserting 1,000 a tick fails — the assertion is alive"
fi
[ "$DI_DFE" = $((30000 * DI_DT)) ] \
    || fail "the charge item gained $DI_DFE FE over $DI_DT frozen ticks, expected 30000 x $DI_DT = $((30000 * DI_DT)) (powercellChargePerTick)"
[ "$DI_DE" = "$DI_DFE" ] \
    || fail "the pool fell $DI_DE FE while the item gained $DI_DFE; the charge slot must pay exactly what the item took"
echo "  the item's component rose $DI_DFE FE over the $DI_DT stepped ticks (30,000 x dt) and the pool fell by exactly the same"
# At rest the pool is empty and the item holds the whole seeded 100,000: nothing was created or lost,
# and a drained pool charges no further.
ctl wait 8 >/dev/null
dim_cell_state "$SX" 101 240
[ "$DNETWORK" = 0 ] || fail "the drained pool reads $DNETWORK, expected 0"
[ "$DCHARGE_FE" = 100000 ] \
    || fail "the charged item holds $DCHARGE_FE FE at rest, expected the seeded 100,000"
dim_cell_state "$SX" 101 244
[ "$DNETWORK" = 0 ] || fail "the partner cell reads a $DNETWORK FE pool at rest, expected the same drained 0"
echo "  at rest: pool 0 at both ends, the item holds the whole 100,000 FE seed"

echo "== DJ: a stone is refused in the charge slot and stays server-side =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
ctl close >/dev/null 2>&1 || true
dim_give_cell "$SX" 101 248
dim_cell_state "$SX" 101 248
[ "$DCHARGE_ITEM" = empty ] || fail "a fresh dimensional cell already holds a charge item: '$DCHARGE_ITEM'"
ctl command "gamemode survival" >/dev/null
ctl command "item replace entity @s hotbar.0 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 248.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at "$SX.5" 101.5 248.5 >/dev/null || fail "cannot aim at the dimensional cell at $SX,101,248"
ctl interact "$SX" 101 248 >/dev/null
ctl wait 10 >/dev/null
dim_cell_state "$SX" 101 248
[ "$DCHARGE_ITEM" = empty ] || fail "the stone was accepted into the charge slot: '$DCHARGE_ITEM'"
[ "$DCHARGE_FE" = 0 ] || fail "a refused stone somehow holds $DCHARGE_FE FE"
[ "$DNETWORK" = 0 ] || fail "the refused stone changed the store: $DNETWORK, expected 0"
SERVER=$(server_inventory)
case "$SERVER" in
    *'"minecraft:stone"'*) ;;
    *) fail "the server lost the stone: a refused click must change nothing ($SERVER)" ;;
esac
for cell in "$((SX - 1)) 101 248" "$SX 102 248" "$SX 101 247" "$SX 101 249"; do
    [ "$(block_name $cell)" = minecraft:air ] \
        || fail "the refused stone was placed against the dimensional cell at $cell ($(block_name $cell))"
done
echo "  a stone is refused, kept on the server, the store unchanged and nothing placed against the cell"
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# --- the dimensional cell's card-copy slot (slice 17) ---------------------------------------
# Upstream `DimensionalCellTileEntity.onUpdateSlot(1, stack)` (`SLOT_CARDCOPY`, the container's
# second slot, specific to the powercell card): any non-empty stack inserted there gets
# `PowerCellCardItem.setId(stack, getNetworkId())` — the cell's CURRENT channel written onto the
# stack's own `rftoolspower:powercard_data` component, whatever id it carried in. This port has
# no GUI, so the click routes by `dim_card_route`: a blank card (or a linked card when slot 0 is
# taken) goes to slot 1 and the write happens on the clicked stack inside the insert transaction.
# Slot 1 is output-only in the container, so a hopper under the cell takes the copied card back
# out — the stand-in for taking it out of upstream's GUI slot.
dimcell_copy_phases() {
echo "== DK: a blank card in slot 1 of a net=23 cell reads back net=23 and links a fresh cell =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 260.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 254 $((SX + 8)) 100 270 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 256)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 256)" = minecraft:stone ] || fail "no floor under the dimcell-copy arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 254 $((SX + 8)) 108 270 minecraft:air" >/dev/null
ctl wait 8 >/dev/null

dim_give_cell "$SX" 101 256
dim_click_card "$SX" 101 256 23
# In the full run DI's net=23 pair still stands, and DI's charge item (in cell 240's slot 2,
# still hungry) keeps draining the shared pool at 30,000 FE a tick — a seed merged into cell A
# would reach that item inside two ticks (measured: local reads back 0). Pull it out through a
# hopper under cell 240 first; in the focused run no cell stands there and this is skipped.
if [ "$(block_name "$SX" 101 240)" = "$DIM_SIMPLE_ITEM" ]; then
    ctl command "execute in minecraft:the_end run setblock $SX 100 240 minecraft:hopper[facing=down]" >/dev/null
    ctl wait 6 >/dev/null
    for attempt in $(seq 1 30); do
        dim_cell_state "$SX" 101 240
        [ "$DCHARGE_ITEM" = empty ] && break
        ctl wait 10 >/dev/null
    done
    [ "$DCHARGE_ITEM" = empty ] \
        || fail "DI's leftover charge item never left cell 240's charge slot: '$DCHARGE_ITEM'"
    echo "  DI's leftover charge item pulled out of cell 240, so the net=23 pool can hold a seed"
fi
# Seed a known pool on cell A only; the copied card must link a fresh cell into exactly this pool.
ctl command "execute in minecraft:the_end run data merge block $SX 101 256 {energy:50000}" >/dev/null
ctl wait 8 >/dev/null
dim_cell_state "$SX" 101 256
# In the full run DI's net=23 pair still stands, so the member count is relative: the copy must
# not change it, and the fresh cell must add exactly one member.
DK_N0=$DN
[ "$DNET" = 23 ] || fail "the source cell's channel is $DNET, expected 23"
[ "$DNETWORK" = 50000 ] || fail "the seeded pool reads $DNETWORK, expected 50,000"
[ "$DCOPY_ITEM" = empty ] || fail "the copy slot already holds '$DCOPY_ITEM' before the blank click"
echo "  source cell linked (net=23, n=$DK_N0), seeded to 50,000 FE, copy slot empty"

# Click a blank card (powercard_data={id:-1}) into slot 1, in survival so the stack really
# leaves the hand and the write lands on the slot's own stack.
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "give @s $DIM_CARD_ITEM[rftoolspower:powercard_data={id:-1}] 1" >/dev/null
ctl wait 8 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 256.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at "$SX.5" 101.5 256.5 >/dev/null \
    || fail "cannot aim at the dimensional cell at $SX,101,256"
ctl interact "$SX" 101 256 >/dev/null
ctl wait 10 >/dev/null
close_any_screen
dim_cell_state "$SX" 101 256
[ "$DCOPY_ITEM" = "$DIM_CARD_ITEM" ] \
    || fail "the blank card never reached the copy slot: '$DCOPY_ITEM'"
[ "$DCOPY_COUNT" = 1 ] || fail "the copied card reads x$DCOPY_COUNT, expected x1"
[ "$DNET" = 23 ] || fail "the copy changed the cell's own channel: net=$DNET, expected 23"
[ "$DN" = "$DK_N0" ] || fail "the copied card joined the cell to more members: n=$DN, expected $DK_N0 (unchanged)"
[ "$DNETWORK" = 50000 ] || fail "the copy changed the pool: $DNETWORK, expected 50,000"
if [ "$SELFTEST_DIMCOPY" = 1 ]; then
    echo "(selftest: asserting the copied card stayed blank at net=-1)"
    [ "$DCOPY_NET" = -1 ] \
        || fail "selftest: the copied card reads net=$DCOPY_NET (artefact: 23 — onUpdateSlot(1) writes getNetworkId()), so asserting the blank -1 fails — the assertion is alive"
fi
[ "$DCOPY_NET" = 23 ] \
    || fail "the blank card read back net=$DCOPY_NET from the live copy-slot stack, expected 23 (the cell's channel written by the click)"
echo "  the blank card in slot 1 reads back net=23 off its own component; the cell still reads net=23, n=$DN, 50,000 FE"

# A hopper under the cell pulls the copied card out of the output-only copy slot; the hopper's
# own Items prove the component travelled with the stack.
ctl command "execute in minecraft:the_end run setblock $SX 100 256 minecraft:hopper[facing=down]" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$SX" 100 256)" = "minecraft:hopper" ] || fail "the hopper did not place under the cell"
PULLED=0
for _ in $(seq 1 30); do
    ctl command "data get block $SX 100 256 Items" >/dev/null
    ctl wait 4 >/dev/null
    LINE=$(await_line 'has the following block data')
    case "$LINE" in
        *powercell_card*powercard_data*|*powercard_data* )
            case "$LINE" in
                *id:\ 23*|*id:23*) PULLED=1; break ;;
            esac
            ;;
    esac
    ctl wait 10 >/dev/null
done
[ "$PULLED" = 1 ] || fail "the hopper holds no copied card with net=23: $LINE"
echo "  the hopper's Items carry the copied card with its net=23 component: $(printf '%s' "$LINE" | cut -c1-220)" >&2
dim_cell_state "$SX" 101 256
[ "$DCOPY_ITEM" = empty ] || fail "the copy slot still holds '$DCOPY_ITEM' after the hopper took it"

# Break the hopper and collect the physical copied card, then read its component off the live
# held stack — no re-given doctored card anywhere in this chain. The hopper sits in the floor
# hole over the void, so a stone under it catches the spill (measured: without it the card
# falls into the void and is never collected).
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
ctl command "execute in minecraft:the_end run setblock $SX 99 256 minecraft:stone" >/dev/null
ctl wait 4 >/dev/null
ctl command "execute in minecraft:the_end run setblock $SX 100 256 minecraft:air destroy" >/dev/null
ctl wait 20 >/dev/null
[ "$(block_name "$SX" 100 256)" = minecraft:air ] || fail "the hopper was not destroyed"
for attempt in 1 2 3 4 5; do
    ctl collect 8 >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    [ "$(held_count "$DIM_CARD_ITEM")" != 0 ] && break
    ctl command "execute in minecraft:the_end run tp @s $SX.5 100 256.5" >/dev/null
    ctl wait 12 >/dev/null
    ctl collect 8 >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    [ "$(held_count "$DIM_CARD_ITEM")" != 0 ] && break
    ctl command "execute in minecraft:the_end run tp @s $((SX - 1)).5 101 256.5" >/dev/null
    ctl wait 12 >/dev/null
    [ "$(held_count "$DIM_CARD_ITEM")" != 0 ] && break
done
[ "$(held_count "$DIM_CARD_ITEM")" != 0 ] \
    || fail "the copied card was never collected from the broken hopper: inventory=$(ctl inventory | jq -c '{hotbar,main}')"
ctl select "$DIM_CARD_ITEM" >/dev/null
ctl wait 4 >/dev/null
NONCE=$(( ${NONCE:-0} + 1 ))
say "rftoolspower card $NONCE"
line=$(await_line "nonce=$NONCE")
[ -n "$line" ] || fail "no /rftoolspower card reply for the collected copied card: $(ctl messages 8 | jq -c '.chat')"
COPY_CARD_NET=$(printf '%s\n' "$line" | sed -n 's/.*net=\(-[0-9]*\|[0-9]*\).*/\1/p')
echo "  the collected card in hand: $line" >&2
[ "$COPY_CARD_NET" = 23 ] \
    || fail "the collected copied card reads net=$COPY_CARD_NET in hand, expected 23"

# A fresh cell (placed without clearing the inventory, so the collected card survives) takes
# the copied card in slot 0 and joins the source cell's pool: net=23, one more member, the seeded 50,000.
ctl command "gamemode creative" >/dev/null
ctl command "give @s $DIM_SIMPLE_ITEM 1" >/dev/null
ctl wait 8 >/dev/null
place_held "$SX" 101 264 "$DIM_SIMPLE_ITEM"
ctl command "gamemode survival" >/dev/null
ctl select "$DIM_CARD_ITEM" >/dev/null
ctl wait 2 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 264.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at "$SX.5" 101.5 264.5 >/dev/null \
    || fail "cannot aim at the fresh dimensional cell at $SX,101,264"
ctl interact "$SX" 101 264 >/dev/null
ctl wait 10 >/dev/null
dim_cell_state "$SX" 101 264
[ "$DNET" = 23 ] || fail "the fresh cell reads net=$DNET after the copied card, expected 23"
[ "$DN" = $((DK_N0 + 1)) ] || fail "the fresh cell reads n=$DN members, expected $((DK_N0 + 1)) (the $DK_N0 before the copy, plus fresh)"
[ "$DNETWORK" = 50000 ] || fail "the fresh cell's pool reads $DNETWORK, expected the source's seeded 50,000"
dim_cell_state "$SX" 101 256
[ "$DN" = $((DK_N0 + 1)) ] && [ "$DNET" = 23 ] && [ "$DNETWORK" = 50000 ] \
    || fail "the source cell did not see the copied card's fresh member: n=$DN net=$DNET network=$DNETWORK"
echo "  the copied card linked the fresh cell into the shared pool: net=23, n=$DN, 50,000 FE at both ends"
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null

echo "== DL: a stone is refused in the copy slot and stays server-side =="
ctl close >/dev/null 2>&1 || true
dim_give_cell "$SX" 101 268
dim_cell_state "$SX" 101 268
[ "$DCOPY_ITEM" = empty ] || fail "a fresh dimensional cell already holds a copied card: '$DCOPY_ITEM'"
[ "$DNET" = -1 ] || fail "the stone-differential cell is linked (net=$DNET), expected -1"
ctl command "gamemode survival" >/dev/null
ctl command "item replace entity @s hotbar.0 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 268.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at "$SX.5" 101.5 268.5 >/dev/null || fail "cannot aim at the dimensional cell at $SX,101,268"
ctl interact "$SX" 101 268 >/dev/null
ctl wait 10 >/dev/null
dim_cell_state "$SX" 101 268
[ "$DCOPY_ITEM" = empty ] || fail "the stone was accepted into the copy slot: '$DCOPY_ITEM'"
[ "$DCOPY_NET" = -1 ] || fail "a refused stone somehow copied net=$DCOPY_NET"
[ "$DNET" = -1 ] || fail "the refused stone linked the cell: net=$DNET, expected -1"
[ "$DNETWORK" = 0 ] || fail "the refused stone changed the store: $DNETWORK, expected 0"
SERVER=$(server_inventory)
case "$SERVER" in
    *'"minecraft:stone"'*) ;;
    *) fail "the server lost the stone: a refused click must change nothing ($SERVER)" ;;
esac
for cell in "$((SX - 1)) 101 268" "$SX 102 268" "$SX 101 267" "$SX 101 269"; do
    [ "$(block_name $cell)" = minecraft:air ] \
        || fail "the refused stone was placed against the dimensional cell at $cell ($(block_name $cell))"
done
echo "  a stone is refused in the copy slot, kept on the server, the cell stays unlinked and nothing placed against it"
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# --- the dimensional-cell recipes, two-package (slice 18) ------------------------------------
# Jar `data/rftoolspower/recipe/dimensionalcell_simple.json` (259ebd61…): pattern
# RdR/qFq/RdR with R=minecraft:redstone_block, d=minecraft:diamond, q=minecraft:quartz,
# F=rftoolsbase:machine_frame, result 1x rftoolspower:dimensionalcell_simple. The frame is
# carried by the parent package (loaded above as a second --dev-mod content package), so in
# this two-package game the recipe crafts; DE's stone-centre pattern is the differential.
# The normal recipe (RdR/PFP/ReR) shares the centre. The advanced recipe's `*` ingredient,
# rftoolsbase:infused_diamond, is present in the current parent package (slice 22 gate);
# DN below proves a plain diamond in those cells crafts nothing (DU crafts it for real).
dimcell_recipes_phases() {
echo "== DM: two-package craft of dimensionalcell_simple (and dimensionalcell) =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 280.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 272 $((SX + 8)) 100 292 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 278)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 278)" = minecraft:stone ] || fail "no floor under the dimcell-recipes arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 272 $((SX + 8)) 108 292 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
# The gate inside the game: the parent frame must be a known item before any pattern fills.
ctl command "give @s rftoolsbase:machine_frame 1" >/dev/null
ctl wait 8 >/dev/null
[ "$(held_count rftoolsbase:machine_frame)" = 1 ] \
    || fail "rftoolsbase:machine_frame is not registered in this game (parent content missing): inventory=$(ctl inventory | jq -c '{hotbar,main}')"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 278
# Exact counts, so the consumption assertions below are exact zeroes, not deltas.
ctl command "give @s minecraft:redstone_block 4" >/dev/null
ctl command "give @s minecraft:diamond 2" >/dev/null
ctl command "give @s minecraft:quartz 2" >/dev/null
ctl command "give @s rftoolsbase:machine_frame 1" >/dev/null
ctl wait 10 >/dev/null
# RdR / qFq / RdR
place_one minecraft:redstone_block 100
place_one minecraft:diamond 101
place_one minecraft:redstone_block 102
place_one minecraft:quartz 103
place_one rftoolsbase:machine_frame 104
place_one minecraft:quartz 105
place_one minecraft:redstone_block 106
place_one minecraft:diamond 107
place_one minecraft:redstone_block 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  simple pattern result slot: '$RESULT'" >&2
if [ "$SELFTEST_DIMRECIPES" = 1 ]; then
    echo "(selftest: asserting the normal cell's id where the simple cell crafted)"
    [ "$RESULT" = "rftoolspower:dimensionalcell" ] \
        || fail "selftest: the simple recipe crafted '$RESULT' (artefact: rftoolspower:dimensionalcell_simple x1), so asserting rftoolspower:dimensionalcell fails — the assertion is alive"
fi
[ "$RESULT" = "$DIM_SIMPLE_ITEM" ] \
    || fail "the two-package simple pattern crafted '$RESULT', expected $DIM_SIMPLE_ITEM x1"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count "$DIM_SIMPLE_ITEM")" = 1 ] \
    || fail "the crafted dimensionalcell_simple never reached the inventory x1: screen=$(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
for item in minecraft:redstone_block minecraft:diamond minecraft:quartz rftoolsbase:machine_frame; do
    [ "$(held_count "$item")" = 0 ] \
        || fail "the simple craft left $(held_count "$item") x $item unconsumed, expected exact consumption"
done
echo "  dimensionalcell_simple crafted x1 from 4 redstone blocks, 2 diamonds, 2 quartz and 1 machine frame, all consumed exactly"
# The normal recipe shares the centre: RdR / PFP / ReR -> rftoolspower:dimensionalcell x1.
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
ctl command "give @s minecraft:redstone_block 4" >/dev/null
ctl command "give @s minecraft:diamond 1" >/dev/null
ctl command "give @s minecraft:prismarine_shard 2" >/dev/null
ctl command "give @s rftoolsbase:machine_frame 1" >/dev/null
ctl command "give @s minecraft:emerald 1" >/dev/null
ctl wait 10 >/dev/null
place_one minecraft:redstone_block 100
place_one minecraft:diamond 101
place_one minecraft:redstone_block 102
place_one minecraft:prismarine_shard 103
place_one rftoolsbase:machine_frame 104
place_one minecraft:prismarine_shard 105
place_one minecraft:redstone_block 106
place_one minecraft:emerald 107
place_one minecraft:redstone_block 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  normal pattern result slot: '$RESULT'" >&2
[ "$RESULT" = "rftoolspower:dimensionalcell" ] \
    || fail "the two-package normal pattern crafted '$RESULT', expected rftoolspower:dimensionalcell x1"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count rftoolspower:dimensionalcell)" = 1 ] \
    || fail "the crafted dimensionalcell never reached the inventory x1"
for item in minecraft:redstone_block minecraft:diamond minecraft:prismarine_shard rftoolsbase:machine_frame minecraft:emerald; do
    [ "$(held_count "$item")" = 0 ] \
        || fail "the normal craft left $(held_count "$item") x $item unconsumed, expected exact consumption"
done
echo "  dimensionalcell crafted x1 from 4 redstone blocks, 1 diamond, 2 prismarine shards, 1 machine frame and 1 emerald, all consumed exactly"
ctl close >/dev/null 2>&1 || true

echo "== DN: the stone-centre differential and the plain-diamond advanced differential =="
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 282
ctl command "give @s minecraft:redstone_block 4" >/dev/null
ctl command "give @s minecraft:diamond 2" >/dev/null
ctl command "give @s minecraft:quartz 2" >/dev/null
ctl command "give @s $STONE 1" >/dev/null
ctl wait 10 >/dev/null
# RdR / qSq / RdR with stone in the frame's cell: the pattern DE proved single-package.
place_one minecraft:redstone_block 100
place_one minecraft:diamond 101
place_one minecraft:redstone_block 102
place_one minecraft:quartz 103
place_one "$STONE" 104
place_one minecraft:quartz 105
place_one minecraft:redstone_block 106
place_one minecraft:diamond 107
place_one minecraft:redstone_block 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
[ "$RESULT" = empty ] \
    || fail "the stone-centre simple pattern crafted '$RESULT', expected empty (the frame is the recipe)"
echo "  stone in the frame's cell: result slot empty — the differential for DM"
ctl close >/dev/null 2>&1 || true
# Advanced: R*R/*K*/R*R with a plain diamond where rftoolsbase:infused_diamond belongs.
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 286
ctl command "give @s minecraft:redstone_block 4" >/dev/null
ctl command "give @s minecraft:diamond 4" >/dev/null
ctl command "give @s rftoolspower:dimensionalcell 1" >/dev/null
ctl wait 10 >/dev/null
place_one minecraft:redstone_block 100
place_one minecraft:diamond 101
place_one minecraft:redstone_block 102
place_one minecraft:diamond 103
place_one rftoolspower:dimensionalcell 104
place_one minecraft:diamond 105
place_one minecraft:redstone_block 106
place_one minecraft:diamond 107
place_one minecraft:redstone_block 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
[ "$RESULT" = empty ] \
    || fail "the advanced pattern crafted '$RESULT' with a plain diamond in the infused_diamond cells"
echo "  advanced pattern with diamond for infused_diamond: empty — a plain diamond is not the infused diamond (the differential for DU)"
ctl close >/dev/null 2>&1 || true
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# --- the coal generator recipe, two-package (slice 19) ---------------------------------------
# Jar `data/rftoolspower/recipe/coalgenerator.json` (259ebd61…): pattern cTc/cFc/cTc with
# c=#minecraft:coals, T=minecraft:redstone_torch, F=rftoolsbase:machine_frame, result 1x
# rftoolspower:coalgenerator. The frame is carried by the parent package (loaded above as a
# second --dev-mod content package), so in this two-package game the recipe crafts; phase
# M's stone-centre pattern is the differential. Absent parts stay blocked per part:
# rftoolsbase:infused_enderpearl, #c:ender_pearls, #c:rods/blaze (gate log, 0 hits).
generator_recipe_phases() {
echo "== DO: two-package craft of the coal generator =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 300.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 294 $((SX + 8)) 100 310 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 300)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 300)" = minecraft:stone ] || fail "no floor under the generator-recipe arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 294 $((SX + 8)) 108 310 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
# The gate inside the game: the parent frame must be a known item before any pattern fills.
ctl command "give @s rftoolsbase:machine_frame 1" >/dev/null
ctl wait 8 >/dev/null
[ "$(held_count rftoolsbase:machine_frame)" = 1 ] \
    || fail "rftoolsbase:machine_frame is not registered in this game (parent content missing): inventory=$(ctl inventory | jq -c '{hotbar,main}')"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 300
# Exact counts, so the consumption assertions below are exact zeroes, not deltas.
ctl command "give @s $COAL 6" >/dev/null
ctl command "give @s minecraft:redstone_torch 2" >/dev/null
ctl command "give @s rftoolsbase:machine_frame 1" >/dev/null
ctl wait 10 >/dev/null
# cTc / cFc / cTc (coal stands in for the #minecraft:coals tag cell)
place_one "$COAL" 100
place_one minecraft:redstone_torch 101
place_one "$COAL" 102
place_one "$COAL" 103
place_one rftoolsbase:machine_frame 104
place_one "$COAL" 105
place_one "$COAL" 106
place_one minecraft:redstone_torch 107
place_one "$COAL" 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  generator pattern result slot: '$RESULT'" >&2
if [ "$SELFTEST_GENERATORRECIPE" = 1 ]; then
    echo "(selftest: asserting a dimensionalcell_simple id where the coalgenerator crafted)"
    [ "$RESULT" = "rftoolspower:dimensionalcell_simple" ] \
        || fail "selftest: the generator recipe crafted '$RESULT' (artefact: rftoolspower:coalgenerator x1), so asserting rftoolspower:dimensionalcell_simple fails — the assertion is alive"
fi
[ "$RESULT" = "$BLOCK" ] \
    || fail "the two-package generator pattern crafted '$RESULT', expected $BLOCK x1"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count "$BLOCK")" = 1 ] \
    || fail "the crafted coalgenerator never reached the inventory x1: screen=$(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
for item in "$COAL" minecraft:redstone_torch rftoolsbase:machine_frame; do
    [ "$(held_count "$item")" = 0 ] \
        || fail "the generator craft left $(held_count "$item") x $item unconsumed, expected exact consumption"
done
echo "  coalgenerator crafted x1 from 6 coals, 2 redstone torches and 1 machine frame, all consumed exactly"
ctl close >/dev/null 2>&1 || true

echo "== DP: the stone-centre differential crafts nothing =="
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 304
ctl command "give @s $COAL 6" >/dev/null
ctl command "give @s minecraft:redstone_torch 2" >/dev/null
ctl command "give @s $STONE 1" >/dev/null
ctl wait 10 >/dev/null
# cTc / cSc / cTc with stone in the frame's cell: phase M's pattern, now parsed here too.
place_one "$COAL" 100
place_one minecraft:redstone_torch 101
place_one "$COAL" 102
place_one "$COAL" 103
place_one "$STONE" 104
place_one "$COAL" 105
place_one "$COAL" 106
place_one minecraft:redstone_torch 107
place_one "$COAL" 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
[ "$RESULT" = empty ] \
    || fail "the stone-centre generator pattern crafted '$RESULT', expected empty (the frame is the recipe)"
echo "  stone in the frame's cell: result slot empty — the differential for DO (and phase M)"
ctl close >/dev/null 2>&1 || true
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# --- the power monitor recipe, two-package (slice 20) ---------------------------------------
# Jar `data/rftoolspower/recipe/power_monitor.json` (259ebd61…): pattern " P "/"rAr"/" R "
# with P=minecraft:comparator, r=minecraft:redstone, A=rftoolsbase:machine_base,
# R=minecraft:redstone_block, result 1x rftoolspower:power_monitor. The base is carried by
# the parent package (loaded above as a second --dev-mod content package), so in this
# two-package game the recipe crafts; phase T's stone-centre pattern is the differential.
monitor_recipe_phases() {
echo "== DQ: two-package craft of the power monitor =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 318.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 312 $((SX + 8)) 100 328 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 318)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 318)" = minecraft:stone ] || fail "no floor under the monitor-recipe arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 312 $((SX + 8)) 108 328 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
# The gate inside the game: the parent base must be a known item before any pattern fills.
ctl command "give @s rftoolsbase:machine_base 1" >/dev/null
ctl wait 8 >/dev/null
[ "$(held_count rftoolsbase:machine_base)" = 1 ] \
    || fail "rftoolsbase:machine_base is not registered in this game (parent content missing): inventory=$(ctl inventory | jq -c '{hotbar,main}')"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 318
# Exact counts, so the consumption assertions below are exact zeroes, not deltas.
ctl command "give @s minecraft:comparator 1" >/dev/null
ctl command "give @s minecraft:redstone 2" >/dev/null
ctl command "give @s rftoolsbase:machine_base 1" >/dev/null
ctl command "give @s minecraft:redstone_block 1" >/dev/null
ctl wait 10 >/dev/null
# " P " / "rAr" / " R "
place_one minecraft:comparator 101
place_one minecraft:redstone 103
place_one rftoolsbase:machine_base 104
place_one minecraft:redstone 105
place_one minecraft:redstone_block 107
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  monitor pattern result slot: '$RESULT'" >&2
if [ "$SELFTEST_MONITORRECIPE" = 1 ]; then
    echo "(selftest: asserting a coalgenerator id where the power monitor crafted)"
    [ "$RESULT" = "rftoolspower:coalgenerator" ] \
        || fail "selftest: the monitor recipe crafted '$RESULT' (artefact: rftoolspower:power_monitor x1), so asserting rftoolspower:coalgenerator fails — the assertion is alive"
fi
[ "$RESULT" = "$MONITOR" ] \
    || fail "the two-package monitor pattern crafted '$RESULT', expected $MONITOR x1"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count "$MONITOR")" = 1 ] \
    || fail "the crafted power_monitor never reached the inventory x1: screen=$(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
for item in minecraft:comparator minecraft:redstone rftoolsbase:machine_base minecraft:redstone_block; do
    [ "$(held_count "$item")" = 0 ] \
        || fail "the monitor craft left $(held_count "$item") x $item unconsumed, expected exact consumption"
done
echo "  power_monitor crafted x1 from 1 comparator, 2 redstone, 1 machine base and 1 redstone block, all consumed exactly"
ctl close >/dev/null 2>&1 || true

echo "== DR: the stone-centre differential crafts nothing =="
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 322
ctl command "give @s minecraft:comparator 1" >/dev/null
ctl command "give @s minecraft:redstone 2" >/dev/null
ctl command "give @s $STONE 1" >/dev/null
ctl command "give @s minecraft:redstone_block 1" >/dev/null
ctl wait 10 >/dev/null
# " P " / "rSr" / " R " with stone in the base's cell: phase T's pattern, now parsed here.
place_one minecraft:comparator 101
place_one minecraft:redstone 103
place_one "$STONE" 104
place_one minecraft:redstone 105
place_one minecraft:redstone_block 107
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
[ "$RESULT" = empty ] \
    || fail "the stone-centre monitor pattern crafted '$RESULT', expected empty (the machine base is the recipe)"
echo "  stone in the machine base's cell: result slot empty — the differential for DQ (and phase T)"
ctl close >/dev/null 2>&1 || true
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# --- the ender monitor recipe, two-package (slice 21) --------------------------------------
# Jar `data/rftoolspower/recipe/ender_monitor.json` (259ebd61…): pattern " o "/"rAr"/"TrT"
# with o=#c:ender_pearls, r=minecraft:redstone, A=rftoolsbase:machine_base,
# T=minecraft:redstone_torch, result 1x rftoolspower:ender_monitor. The base and the
# #c:ender_pearls tag (minecraft:ender_pearl) are carried by the parent package (loaded
# above as a second --dev-mod content package), so in this two-package game the recipe
# crafts; the stone-centre pattern is the differential.
ender_monitor_recipe_phases() {
local ENDERMONITOR=rftoolspower:ender_monitor
echo "== DS: two-package craft of the ender monitor =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 326.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 320 $((SX + 8)) 100 336 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 326)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 326)" = minecraft:stone ] || fail "no floor under the ender-monitor-recipe arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 320 $((SX + 8)) 108 336 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
# The gate inside the game: the parent base and the tag's pearl member must be known
# items before any pattern fills.
ctl command "give @s rftoolsbase:machine_base 1" >/dev/null
ctl command "give @s minecraft:ender_pearl 1" >/dev/null
ctl wait 8 >/dev/null
[ "$(held_count rftoolsbase:machine_base)" = 1 ] \
    || fail "rftoolsbase:machine_base is not registered in this game (parent content missing): inventory=$(ctl inventory | jq -c '{hotbar,main}')"
[ "$(held_count minecraft:ender_pearl)" = 1 ] \
    || fail "minecraft:ender_pearl (the #c:ender_pearls member) is not held x1: inventory=$(ctl inventory | jq -c '{hotbar,main}')"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 326
# Exact counts, so the consumption assertions below are exact zeroes, not deltas.
ctl command "give @s minecraft:ender_pearl 1" >/dev/null
ctl command "give @s minecraft:redstone 3" >/dev/null
ctl command "give @s rftoolsbase:machine_base 1" >/dev/null
ctl command "give @s minecraft:redstone_torch 2" >/dev/null
ctl wait 10 >/dev/null
# " o " / "rAr" / "TrT"
place_one minecraft:ender_pearl 101
place_one minecraft:redstone 103
place_one rftoolsbase:machine_base 104
place_one minecraft:redstone 105
place_one minecraft:redstone_torch 106
place_one minecraft:redstone 107
place_one minecraft:redstone_torch 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  ender monitor pattern result slot: '$RESULT'" >&2
if [ "$SELFTEST_ENDERMONITORRECIPE" = 1 ]; then
    echo "(selftest: asserting a power_monitor id where the ender monitor crafted)"
    [ "$RESULT" = "rftoolspower:power_monitor" ] \
        || fail "selftest: the ender monitor recipe crafted '$RESULT' (artefact: rftoolspower:ender_monitor x1), so asserting rftoolspower:power_monitor fails — the assertion is alive"
fi
[ "$RESULT" = "$ENDERMONITOR" ] \
    || fail "the two-package ender monitor pattern crafted '$RESULT', expected $ENDERMONITOR x1"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count "$ENDERMONITOR")" = 1 ] \
    || fail "the crafted ender_monitor never reached the inventory x1: screen=$(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
for item in minecraft:ender_pearl minecraft:redstone rftoolsbase:machine_base minecraft:redstone_torch; do
    [ "$(held_count "$item")" = 0 ] \
        || fail "the ender monitor craft left $(held_count "$item") x $item unconsumed, expected exact consumption"
done
echo "  ender_monitor crafted x1 from 1 ender pearl, 3 redstone, 1 machine base and 2 redstone torches, all consumed exactly"
ctl close >/dev/null 2>&1 || true

echo "== DT: the stone-centre differential crafts nothing =="
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 330
ctl command "give @s minecraft:ender_pearl 1" >/dev/null
ctl command "give @s minecraft:redstone 3" >/dev/null
ctl command "give @s $STONE 1" >/dev/null
ctl command "give @s minecraft:redstone_torch 2" >/dev/null
ctl wait 10 >/dev/null
# " o " / "rSr" / "TrT" with stone in the base's cell.
place_one minecraft:ender_pearl 101
place_one minecraft:redstone 103
place_one "$STONE" 104
place_one minecraft:redstone 105
place_one minecraft:redstone_torch 106
place_one minecraft:redstone 107
place_one minecraft:redstone_torch 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
[ "$RESULT" = empty ] \
    || fail "the stone-centre ender monitor pattern crafted '$RESULT', expected empty (the machine base is the recipe)"
echo "  stone in the machine base's cell: result slot empty — the differential for DS"
ctl close >/dev/null 2>&1 || true
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# --- the advanced dimensional-cell recipe, two-package (slice 22) -------------------------
# Jar `data/rftoolspower/recipe/dimensionalcell_advanced.json` (259ebd61…): pattern
# R*R/*K*/R*R with R=minecraft:redstone_block (4 corners), *=rftoolsbase:infused_diamond
# (4 edge-mid cells), K=rftoolspower:dimensionalcell (centre) — result 1x
# rftoolspower:dimensionalcell_advanced. The infused diamond is carried by the parent
# package (loaded above as a second --dev-mod content package; gate log), so in this
# two-package game the recipe crafts; DN's plain-diamond pattern is the differential.
dimcell_advanced_recipe_phases() {
local DIMADVANCED=rftoolspower:dimensionalcell_advanced
echo "== DU: two-package craft of the advanced dimensional cell =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 340.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 334 $((SX + 8)) 100 350 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 340)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 340)" = minecraft:stone ] || fail "no floor under the advanced-dimcell-recipe arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 334 $((SX + 8)) 108 350 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
# The gate inside the game: the parent infused diamond and this port's normal cell
# must be known items before any pattern fills.
ctl command "give @s rftoolsbase:infused_diamond 1" >/dev/null
ctl command "give @s rftoolspower:dimensionalcell 1" >/dev/null
ctl wait 8 >/dev/null
[ "$(held_count rftoolsbase:infused_diamond)" = 1 ] \
    || fail "blocked(parent-symbol: infused_diamond): rftoolsbase:infused_diamond is not registered in this game (parent content missing): inventory=$(ctl inventory | jq -c '{hotbar,main}')"
[ "$(held_count rftoolspower:dimensionalcell)" = 1 ] \
    || fail "rftoolspower:dimensionalcell (the advanced centre) is not held x1: inventory=$(ctl inventory | jq -c '{hotbar,main}')"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 340
# Exact counts, so the consumption assertions below are exact zeroes, not deltas.
ctl command "give @s minecraft:redstone_block 4" >/dev/null
ctl command "give @s rftoolsbase:infused_diamond 4" >/dev/null
ctl command "give @s rftoolspower:dimensionalcell 1" >/dev/null
ctl wait 10 >/dev/null
# R*R / *K* / R*R
place_one minecraft:redstone_block 100
place_one rftoolsbase:infused_diamond 101
place_one minecraft:redstone_block 102
place_one rftoolsbase:infused_diamond 103
place_one rftoolspower:dimensionalcell 104
place_one rftoolsbase:infused_diamond 105
place_one minecraft:redstone_block 106
place_one rftoolsbase:infused_diamond 107
place_one minecraft:redstone_block 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  advanced dimcell pattern result slot: '$RESULT'" >&2
if [ "$SELFTEST_DIMCELLADVANCED" = 1 ]; then
    echo "(selftest: asserting a dimensionalcell id where the advanced cell crafted)"
    [ "$RESULT" = "rftoolspower:dimensionalcell" ] \
        || fail "selftest: the advanced recipe crafted '$RESULT' (artefact: rftoolspower:dimensionalcell_advanced x1), so asserting rftoolspower:dimensionalcell fails — the assertion is alive"
fi
[ "$RESULT" = "$DIMADVANCED" ] \
    || fail "the two-package advanced pattern crafted '$RESULT', expected $DIMADVANCED x1"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count "$DIMADVANCED")" = 1 ] \
    || fail "the crafted dimensionalcell_advanced never reached the inventory x1: screen=$(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
for item in minecraft:redstone_block rftoolsbase:infused_diamond rftoolspower:dimensionalcell; do
    [ "$(held_count "$item")" = 0 ] \
        || fail "the advanced craft left $(held_count "$item") x $item unconsumed, expected exact consumption"
done
echo "  dimensionalcell_advanced crafted x1 from 4 redstone blocks, 4 infused diamonds and 1 normal dimensional cell, all consumed exactly"
ctl close >/dev/null 2>&1 || true
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# --- the cell1 recipe, two-package (slice 23) ----------------------------------------------
# Jar `data/rftoolspower/recipe/cell1.json` (259ebd61…): pattern rKr/KFK/rKr with
# r=minecraft:redstone (4 corners), K=rftoolspower:power_core1 (4 edge-mid cells),
# F=rftoolsbase:machine_frame (centre) — result 1x rftoolspower:cell1. The frame is
# carried by the parent package (loaded above as a second --dev-mod content package;
# gate log) and the core is this port's own item, so in this two-package game the
# recipe crafts; AC's stone-centre pattern (same run, phase AC) is the differential.
cell1_recipe_phases() {
echo "== DV: two-package craft of cell1 =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 354.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 348 $((SX + 8)) 100 364 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 354)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 354)" = minecraft:stone ] || fail "no floor under the cell1-recipe arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 348 $((SX + 8)) 108 364 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
# The gate inside the game: the parent frame and this port's own power core must be
# known items before any pattern fills.
ctl command "give @s rftoolsbase:machine_frame 1" >/dev/null
ctl command "give @s rftoolspower:power_core1 1" >/dev/null
ctl wait 8 >/dev/null
[ "$(held_count rftoolsbase:machine_frame)" = 1 ] \
    || fail "blocked(parent-symbol: machine_frame): rftoolsbase:machine_frame is not registered in this game (parent content missing): inventory=$(ctl inventory | jq -c '{hotbar,main}')"
[ "$(held_count rftoolspower:power_core1)" = 1 ] \
    || fail "rftoolspower:power_core1 (the cell1 edge-mid core) is not held x1: inventory=$(ctl inventory | jq -c '{hotbar,main}')"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 354
# Exact counts, so the consumption assertions below are exact zeroes, not deltas.
ctl command "give @s minecraft:redstone 4" >/dev/null
ctl command "give @s rftoolspower:power_core1 4" >/dev/null
ctl command "give @s rftoolsbase:machine_frame 1" >/dev/null
ctl wait 10 >/dev/null
# rKr / KFK / rKr
place_one minecraft:redstone 100
place_one rftoolspower:power_core1 101
place_one minecraft:redstone 102
place_one rftoolspower:power_core1 103
place_one rftoolsbase:machine_frame 104
place_one rftoolspower:power_core1 105
place_one minecraft:redstone 106
place_one rftoolspower:power_core1 107
place_one minecraft:redstone 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  cell1 pattern result slot: '$RESULT'" >&2
if [ "$SELFTEST_CELL1RECIPE" = 1 ]; then
    echo "(selftest: asserting a cell2 id where the cell1 crafted)"
    [ "$RESULT" = "rftoolspower:cell2" ] \
        || fail "selftest: the cell1 recipe crafted '$RESULT' (artefact: rftoolspower:cell1 x1), so asserting rftoolspower:cell2 fails — the assertion is alive"
fi
[ "$RESULT" = "rftoolspower:cell1" ] \
    || fail "the two-package cell1 pattern crafted '$RESULT', expected rftoolspower:cell1 x1"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count rftoolspower:cell1)" = 1 ] \
    || fail "the crafted cell1 never reached the inventory x1: screen=$(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
for item in minecraft:redstone rftoolspower:power_core1 rftoolsbase:machine_frame; do
    [ "$(held_count "$item")" = 0 ] \
        || fail "the cell1 craft left $(held_count "$item") x $item unconsumed, expected exact consumption"
done
echo "  cell1 crafted x1 from 4 redstone, 4 power_core1 and 1 machine frame, all consumed exactly"
ctl close >/dev/null 2>&1 || true
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# --- the endergenic recipe, two-package (slice 24) -----------------------------------------
# Jar `data/rftoolspower/recipe/endergenic.json` (259ebd61…): pattern dod/ZFZ/dod with
# d=minecraft:diamond (4 corners), o=#c:ender_pearls (2, top/bottom edge-mid),
# Z=rftoolsbase:infused_enderpearl (2, left/right edge-mid), F=rftoolsbase:machine_frame
# (centre) — result 1x rftoolspower:endergenic. Both parent items and the #c:ender_pearls
# tag file ride in the parent package (gate log); AK's stone-centre pattern (same full
# run) is the differential. The pearl injector's recipe is not attempted:
# blocked(#c:chests-absent) — no loaded package defines that tag at the pin.
endergenic_recipe_phases() {
echo "== DW: two-package craft of the endergenic =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 368.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 362 $((SX + 8)) 100 378 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 368)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 368)" = minecraft:stone ] || fail "no floor under the endergenic-recipe arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 362 $((SX + 8)) 108 378 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
# The gate inside the game: both parent items must be known items before any pattern fills.
ctl command "give @s rftoolsbase:machine_frame 1" >/dev/null
ctl command "give @s rftoolsbase:infused_enderpearl 1" >/dev/null
ctl wait 8 >/dev/null
[ "$(held_count rftoolsbase:machine_frame)" = 1 ] \
    || fail "blocked(parent-symbol: machine_frame): rftoolsbase:machine_frame is not registered in this game (parent content missing): inventory=$(ctl inventory | jq -c '{hotbar,main}')"
[ "$(held_count rftoolsbase:infused_enderpearl)" = 1 ] \
    || fail "blocked(parent-symbol: infused_enderpearl): rftoolsbase:infused_enderpearl is not registered in this game (parent content missing): inventory=$(ctl inventory | jq -c '{hotbar,main}')"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 368
# Exact counts, so the consumption assertions below are exact zeroes, not deltas.
ctl command "give @s minecraft:diamond 4" >/dev/null
ctl command "give @s minecraft:ender_pearl 2" >/dev/null
ctl command "give @s rftoolsbase:infused_enderpearl 2" >/dev/null
ctl command "give @s rftoolsbase:machine_frame 1" >/dev/null
ctl wait 10 >/dev/null
# dod / Z F Z / dod — slots 100..108
place_one minecraft:diamond 100
place_one minecraft:ender_pearl 101
place_one minecraft:diamond 102
place_one rftoolsbase:infused_enderpearl 103
place_one rftoolsbase:machine_frame 104
place_one rftoolsbase:infused_enderpearl 105
place_one minecraft:diamond 106
place_one minecraft:ender_pearl 107
place_one minecraft:diamond 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  endergenic pattern result slot: '$RESULT'" >&2
if [ "$SELFTEST_ENDERGENICRECIPE" = 1 ]; then
    echo "(selftest: asserting a pearl_injector id where the endergenic crafted)"
    [ "$RESULT" = "rftoolspower:pearl_injector" ] \
        || fail "selftest: the endergenic recipe crafted '$RESULT' (artefact: rftoolspower:endergenic x1), so asserting rftoolspower:pearl_injector fails — the assertion is alive"
fi
[ "$RESULT" = "rftoolspower:endergenic" ] \
    || fail "the two-package endergenic pattern crafted '$RESULT', expected rftoolspower:endergenic x1"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count rftoolspower:endergenic)" = 1 ] \
    || fail "the crafted endergenic never reached the inventory x1: screen=$(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
for item in minecraft:diamond minecraft:ender_pearl rftoolsbase:infused_enderpearl rftoolsbase:machine_frame; do
    [ "$(held_count "$item")" = 0 ] \
        || fail "the endergenic craft left $(held_count "$item") x $item unconsumed, expected exact consumption"
done
echo "  endergenic crafted x1 from 4 diamonds, 2 ender pearls, 2 infused enderpearls and 1 machine frame, all consumed exactly"
ctl close >/dev/null 2>&1 || true
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# Slice 25: the power level's own carried recipe in the two-package game.
# " P "/"rAr"/" R ": P=#c:glass_panes (1, top-centre), r=minecraft:redstone
# (2, mid-left/right), A=rftoolsbase:machine_base (1, centre),
# R=minecraft:redstone_block (1, bottom-centre) — result 1x
# rftoolspower:power_level. AW's stone-centre pattern (same full run) is
# the differential.
powerlevel_recipe_phases() {
echo "== DX: two-package craft of the power level =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 386.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 380 $((SX + 8)) 100 392 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 386)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 386)" = minecraft:stone ] || fail "no floor under the powerlevel-recipe arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 380 $((SX + 8)) 108 392 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
# The gate inside the game: the parent base must be a known item before any pattern fills.
ctl command "give @s rftoolsbase:machine_base 1" >/dev/null
ctl wait 8 >/dev/null
[ "$(held_count rftoolsbase:machine_base)" = 1 ] \
    || fail "blocked(parent-symbol: machine_base): rftoolsbase:machine_base is not registered in this game (parent content missing): inventory=$(ctl inventory | jq -c '{hotbar,main}')"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 386
# Exact counts, so the consumption assertions below are exact zeroes, not deltas.
ctl command "give @s minecraft:glass_pane 1" >/dev/null
ctl command "give @s minecraft:redstone 2" >/dev/null
ctl command "give @s rftoolsbase:machine_base 1" >/dev/null
ctl command "give @s minecraft:redstone_block 1" >/dev/null
ctl wait 10 >/dev/null
# " P " / "rAr" / " R " — slots 100..108
place_one minecraft:glass_pane 101
place_one minecraft:redstone 103
place_one rftoolsbase:machine_base 104
place_one minecraft:redstone 105
place_one minecraft:redstone_block 107
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  power level pattern result slot: '$RESULT'" >&2
if [ "$SELFTEST_POWERLEVELRECIPE" = 1 ]; then
    echo "(selftest: asserting a power_monitor id where the power level crafted)"
    [ "$RESULT" = "rftoolspower:power_monitor" ] \
        || fail "selftest: the power level recipe crafted '$RESULT' (artefact: rftoolspower:power_level x1), so asserting rftoolspower:power_monitor fails — the assertion is alive"
fi
[ "$RESULT" = "rftoolspower:power_level" ] \
    || fail "the two-package power level pattern crafted '$RESULT', expected rftoolspower:power_level x1"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count rftoolspower:power_level)" = 1 ] \
    || fail "the crafted power level never reached the inventory x1: screen=$(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
for item in minecraft:glass_pane minecraft:redstone rftoolsbase:machine_base minecraft:redstone_block; do
    [ "$(held_count "$item")" = 0 ] \
        || fail "the power level craft left $(held_count "$item") x $item unconsumed, expected exact consumption"
done
echo "  power_level crafted x1 from 1 glass pane, 2 redstone, 1 machine base and 1 redstone block, all consumed exactly"
ctl close >/dev/null 2>&1 || true
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# Slice 27: the power core 2 item + its own carried recipe in the
# two-package game. "ses"/"rRr"/"srs": s=rftoolsbase:dimensionalshard
# (4 corners), e=minecraft:emerald (1, top-mid), r=minecraft:redstone
# (3: mid pair + bottom-mid), R=minecraft:redstone_block (1 centre) —
# result 1x rftoolspower:power_core2. The diamond-for-shard pattern after
# the craft (grid empty, all consumed) is the differential.
powercore2_recipe_phases() {
echo "== DY: two-package craft of the power core 2 =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 404.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 398 $((SX + 8)) 100 410 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 404)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 404)" = minecraft:stone ] || fail "no floor under the powercore2-recipe arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 398 $((SX + 8)) 108 410 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
# The gates inside the game: both the parent shard and the own item must be
# known items before any pattern fills.
ctl command "give @s rftoolsbase:dimensionalshard 1" >/dev/null
ctl command "give @s rftoolspower:power_core2 1" >/dev/null
ctl wait 8 >/dev/null
[ "$(held_count rftoolsbase:dimensionalshard)" = 1 ] \
    || fail "blocked(parent-symbol: dimensionalshard): rftoolsbase:dimensionalshard is not registered in this game (parent content missing): inventory=$(ctl inventory | jq -c '{hotbar,main}')"
[ "$(held_count rftoolspower:power_core2)" = 1 ] \
    || fail "blocked(own-symbol: power_core2): rftoolspower:power_core2 is not registered in this game (own item declaration missing): inventory=$(ctl inventory | jq -c '{hotbar,main}')"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 404
# Exact counts, so the consumption assertions below are exact zeroes, not deltas.
ctl command "give @s rftoolsbase:dimensionalshard 4" >/dev/null
ctl command "give @s minecraft:emerald 1" >/dev/null
ctl command "give @s minecraft:redstone 3" >/dev/null
ctl command "give @s minecraft:redstone_block 1" >/dev/null
ctl wait 10 >/dev/null
# ses / rRr / srs — slots 100..108
place_one rftoolsbase:dimensionalshard 100
place_one minecraft:emerald 101
place_one rftoolsbase:dimensionalshard 102
place_one minecraft:redstone 103
place_one minecraft:redstone_block 104
place_one minecraft:redstone 105
place_one rftoolsbase:dimensionalshard 106
place_one minecraft:redstone 107
place_one rftoolsbase:dimensionalshard 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  power core 2 pattern result slot: '$RESULT'" >&2
if [ "$SELFTEST_POWERCORE2RECIPE" = 1 ]; then
    echo "(selftest: asserting a power_core1 id where the power core 2 crafted)"
    [ "$RESULT" = "rftoolspower:power_core1" ] \
        || fail "selftest: the power core 2 recipe crafted '$RESULT' (artefact: rftoolspower:power_core2 x1), so asserting rftoolspower:power_core1 fails — the assertion is alive"
fi
[ "$RESULT" = "rftoolspower:power_core2" ] \
    || fail "the two-package power core 2 pattern crafted '$RESULT', expected rftoolspower:power_core2 x1"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count rftoolspower:power_core2)" = 1 ] \
    || fail "the crafted power core 2 never reached the inventory x1: screen=$(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
for item in rftoolsbase:dimensionalshard minecraft:emerald minecraft:redstone minecraft:redstone_block; do
    [ "$(held_count "$item")" = 0 ] \
        || fail "the power core 2 craft left $(held_count "$item") x $item unconsumed, expected exact consumption"
done
echo "  power_core2 crafted x1 from 4 dimensional shards, 1 emerald, 3 redstone and 1 redstone block, all consumed exactly"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
# Differential: diamonds where the shards belong craft nothing. The grid is
# empty (the craft consumed every cell), so no clearing is needed.
ctl command "clear @s" >/dev/null
ctl command "give @s minecraft:diamond 4" >/dev/null
ctl command "give @s minecraft:emerald 1" >/dev/null
ctl command "give @s minecraft:redstone 3" >/dev/null
ctl command "give @s minecraft:redstone_block 1" >/dev/null
ctl wait 10 >/dev/null
open_crafting_table "$SX" 101 404
place_one minecraft:diamond 100
place_one minecraft:emerald 101
place_one minecraft:diamond 102
place_one minecraft:redstone 103
place_one minecraft:redstone_block 104
place_one minecraft:redstone 105
place_one minecraft:diamond 106
place_one minecraft:redstone 107
place_one minecraft:diamond 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  power core 2 pattern with diamonds for shards: result slot '$RESULT' (the differential)" >&2
[ "$RESULT" = "empty" ] \
    || fail "the diamond-for-shard pattern crafted '$RESULT', expected empty (the shard corners are load-bearing)"
ctl close >/dev/null 2>&1 || true
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# Slice 28: the cell2 recipe — the registered copy_components kind around
# the shaped "rKr"/"KPK"/"rKr" (K=power_core2 x4 edge-mid, P=cell1 centre,
# r=redstone x4 corners). The centre cell's seeded block_entity_data
# energy copies onto the result, retagged to the cell2 type; an unseeded
# centre crafts a plain cell2 with no copied component.
cell2_recipe_phases() {
echo "== DZ: two-package craft of cell2 with copied centre energy =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 420.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 414 $((SX + 8)) 100 426 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 420)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 420)" = minecraft:stone ] || fail "no floor under the cell2-recipe arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 414 $((SX + 8)) 108 426 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
# Gates inside the game: the own core, the own centre cell and the result
# item must all be known items before any pattern fills.
ctl command "give @s rftoolspower:power_core2 1" >/dev/null
ctl command "give @s rftoolspower:cell1 1" >/dev/null
ctl command "give @s rftoolspower:cell2 1" >/dev/null
ctl wait 8 >/dev/null
[ "$(held_count rftoolspower:power_core2)" = 1 ] \
    || fail "blocked(own-symbol: power_core2): rftoolspower:power_core2 is not registered in this game: inventory=$(ctl inventory | jq -c '{hotbar,main}')"
[ "$(held_count rftoolspower:cell1)" = 1 ] \
    || fail "blocked(own-symbol: cell1): rftoolspower:cell1 is not registered in this game: inventory=$(ctl inventory | jq -c '{hotbar,main}')"
[ "$(held_count rftoolspower:cell2)" = 1 ] \
    || fail "blocked(own-symbol: cell2): rftoolspower:cell2 is not registered in this game: inventory=$(ctl inventory | jq -c '{hotbar,main}')"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
# Seeded centre: a cell1 carrying 12345 FE in its block_entity_data (the
# slice-3 carrier), given in exact counts with the rest of the pattern.
open_crafting_table "$SX" 101 420
ctl command "give @s rftoolspower:cell1[minecraft:block_entity_data={id:\"rftoolspower:cell1_block_entity\",energy:12345}] 1" >/dev/null
ctl command "give @s rftoolspower:power_core2 4" >/dev/null
ctl command "give @s minecraft:redstone 4" >/dev/null
ctl wait 10 >/dev/null
# rKr / KPK / rKr — slots 100..108
place_one minecraft:redstone 100
place_one rftoolspower:power_core2 101
place_one minecraft:redstone 102
place_one rftoolspower:power_core2 103
place_one rftoolspower:cell1 104
place_one rftoolspower:power_core2 105
place_one minecraft:redstone 106
place_one rftoolspower:power_core2 107
place_one minecraft:redstone 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  cell2 pattern result slot: '$RESULT'" >&2
[ "$RESULT" = "rftoolspower:cell2" ] \
    || fail "the two-package cell2 pattern crafted '$RESULT', expected rftoolspower:cell2 x1"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count rftoolspower:cell2)" = 1 ] \
    || fail "the crafted cell2 never reached the inventory x1: screen=$(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
for item in rftoolspower:power_core2 rftoolspower:cell1 minecraft:redstone; do
    [ "$(held_count "$item")" = 0 ] \
        || fail "the cell2 craft left $(held_count "$item") x $item unconsumed, expected exact consumption"
done
echo "  cell2 crafted x1 from 4 power cores, 1 seeded cell1 and 4 redstone, all consumed exactly"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
# The copied component, read back off the parked result item itself.
CELL2_LINE=$(held_item_line_for rftoolspower:cell2)
[ -n "$CELL2_LINE" ] || fail "no /data get reply for the crafted cell2: $(ctl messages 8 | jq -c '.chat')"
echo "  $CELL2_LINE" >&2
CELL2_DROP=$(python3 "$PORT/tools/parse_drop.py" "$CELL2_LINE" 12345 rftoolspower:cell2_block_entity) || true
eval "$CELL2_DROP"
if [ "$SELFTEST_CELL2RECIPE" = 1 ]; then
    echo "(selftest: asserting a copied energy of 424242 where the seeded 12345 copied)"
    [ "$carried" = 424242 ] \
        || fail "selftest: the cell2 recipe copied energy $carried (artefact: seeded centre 12345, cell2_block_entity), so asserting 424242 fails — the assertion is alive"
fi
[ "${ok:-0}" = 1 ] || fail "the crafted cell2 does not carry the copied 12345 FE under cell2_block_entity: $CELL2_LINE"
echo "  the crafted cell2 carries the copied $carried FE under rftoolspower:cell2_block_entity"
# Differential: an unseeded centre crafts a plain cell2 — distinct readback,
# no block_entity_data component at all. The grid is empty (consumed).
ctl command "clear @s" >/dev/null
ctl command "give @s rftoolspower:cell1 1" >/dev/null
ctl command "give @s rftoolspower:power_core2 4" >/dev/null
ctl command "give @s minecraft:redstone 4" >/dev/null
ctl wait 10 >/dev/null
open_crafting_table "$SX" 101 420
place_one minecraft:redstone 100
place_one rftoolspower:power_core2 101
place_one minecraft:redstone 102
place_one rftoolspower:power_core2 103
place_one rftoolspower:cell1 104
place_one rftoolspower:power_core2 105
place_one minecraft:redstone 106
place_one rftoolspower:power_core2 107
place_one minecraft:redstone 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  cell2 pattern with an unseeded centre: result slot '$RESULT'" >&2
[ "$RESULT" = "rftoolspower:cell2" ] \
    || fail "the unseeded-centre pattern crafted '$RESULT', expected a plain rftoolspower:cell2"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
PLAIN_LINE=$(held_item_line_for rftoolspower:cell2)
[ -n "$PLAIN_LINE" ] || fail "no /data get reply for the plain cell2: $(ctl messages 8 | jq -c '.chat')"
echo "  $PLAIN_LINE" >&2
PLAIN_DROP=$(python3 "$PORT/tools/parse_drop.py" "$PLAIN_LINE" none) || true
eval "$PLAIN_DROP"
[ "${ok:-0}" = 1 ] || fail "the unseeded-centre cell2 carries a component it must not: $PLAIN_LINE"
echo "  the unseeded-centre cell2 carries no copied component (distinct differential)"
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# Slice 29: the cell3 recipe — the same registered copy_components kind
# generalised by the decoded tier ("rKr"/"KPK"/"rKr" with K=power_core3
# x4 edge-mid, P=cell2 centre, r=redstone x4 corners). The centre cell2's
# seeded block_entity_data energy copies onto the result, retagged to
# the cell3 type; an unseeded centre crafts a plain cell3.
cell3_recipe_phases() {
echo "== EA: two-package craft of cell3 with copied centre energy =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 434.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 428 $((SX + 8)) 100 440 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 434)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 434)" = minecraft:stone ] || fail "no floor under the cell3-recipe arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 428 $((SX + 8)) 108 440 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
ctl command "give @s rftoolspower:power_core3 1" >/dev/null
ctl command "give @s rftoolspower:cell2 1" >/dev/null
ctl command "give @s rftoolspower:cell3 1" >/dev/null
ctl wait 8 >/dev/null
[ "$(held_count rftoolspower:power_core3)" = 1 ] \
    || fail "blocked(own-symbol: power_core3): rftoolspower:power_core3 is not registered in this game: inventory=$(ctl inventory | jq -c '{hotbar,main}')"
[ "$(held_count rftoolspower:cell2)" = 1 ] \
    || fail "blocked(own-symbol: cell2): rftoolspower:cell2 is not registered in this game: inventory=$(ctl inventory | jq -c '{hotbar,main}')"
[ "$(held_count rftoolspower:cell3)" = 1 ] \
    || fail "blocked(own-symbol: cell3): rftoolspower:cell3 is not registered in this game: inventory=$(ctl inventory | jq -c '{hotbar,main}')"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
open_crafting_table "$SX" 101 434
ctl command "give @s rftoolspower:cell2[minecraft:block_entity_data={id:\"rftoolspower:cell2_block_entity\",energy:23456}] 1" >/dev/null
ctl command "give @s rftoolspower:power_core3 4" >/dev/null
ctl command "give @s minecraft:redstone 4" >/dev/null
ctl wait 10 >/dev/null
# rKr / KPK / rKr — slots 100..108
place_one minecraft:redstone 100
place_one rftoolspower:power_core3 101
place_one minecraft:redstone 102
place_one rftoolspower:power_core3 103
place_one rftoolspower:cell2 104
place_one rftoolspower:power_core3 105
place_one minecraft:redstone 106
place_one rftoolspower:power_core3 107
place_one minecraft:redstone 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  cell3 pattern result slot: '$RESULT'" >&2
[ "$RESULT" = "rftoolspower:cell3" ] \
    || fail "the two-package cell3 pattern crafted '$RESULT', expected rftoolspower:cell3 x1"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
[ "$(held_count rftoolspower:cell3)" = 1 ] \
    || fail "the crafted cell3 never reached the inventory x1: screen=$(ctl screen | jq -c '[.slots[]? | select(.item != null) | {slot, item, count}]')"
for item in rftoolspower:power_core3 rftoolspower:cell2 minecraft:redstone; do
    [ "$(held_count "$item")" = 0 ] \
        || fail "the cell3 craft left $(held_count "$item") x $item unconsumed, expected exact consumption"
done
echo "  cell3 crafted x1 from 4 power core 3s, 1 seeded cell2 and 4 redstone, all consumed exactly"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
CELL3_LINE=$(held_item_line_for rftoolspower:cell3)
[ -n "$CELL3_LINE" ] || fail "no /data get reply for the crafted cell3: $(ctl messages 8 | jq -c '.chat')"
echo "  $CELL3_LINE" >&2
CELL3_DROP=$(python3 "$PORT/tools/parse_drop.py" "$CELL3_LINE" 23456 rftoolspower:cell3_block_entity) || true
eval "$CELL3_DROP"
if [ "$SELFTEST_CELL3RECIPE" = 1 ]; then
    echo "(selftest: asserting a copied energy of 424242 where the seeded 23456 copied)"
    [ "$carried" = 424242 ] \
        || fail "selftest: the cell3 recipe copied energy $carried (artefact: seeded centre 23456, cell3_block_entity), so asserting 424242 fails — the assertion is alive"
fi
[ "${ok:-0}" = 1 ] || fail "the crafted cell3 does not carry the copied 23456 FE under cell3_block_entity: $CELL3_LINE"
echo "  the crafted cell3 carries the copied $carried FE under rftoolspower:cell3_block_entity"
ctl command "clear @s" >/dev/null
ctl command "give @s rftoolspower:cell2 1" >/dev/null
ctl command "give @s rftoolspower:power_core3 4" >/dev/null
ctl command "give @s minecraft:redstone 4" >/dev/null
ctl wait 10 >/dev/null
open_crafting_table "$SX" 101 434
place_one minecraft:redstone 100
place_one rftoolspower:power_core3 101
place_one minecraft:redstone 102
place_one rftoolspower:power_core3 103
place_one rftoolspower:cell2 104
place_one rftoolspower:power_core3 105
place_one minecraft:redstone 106
place_one rftoolspower:power_core3 107
place_one minecraft:redstone 108
RESULT=$(ctl screen | jq -r '[.slots[]? | select(.slot == 200) | .item] | first // "empty"')
echo "  cell3 pattern with an unseeded centre: result slot '$RESULT'" >&2
[ "$RESULT" = "rftoolspower:cell3" ] \
    || fail "the unseeded-centre pattern crafted '$RESULT', expected a plain rftoolspower:cell3"
ctl click-slot 200 >/dev/null
ctl wait 3 >/dev/null
ctl click-slot 8 >/dev/null
ctl wait 6 >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
PLAIN3_LINE=$(held_item_line_for rftoolspower:cell3)
[ -n "$PLAIN3_LINE" ] || fail "no /data get reply for the plain cell3: $(ctl messages 8 | jq -c '.chat')"
echo "  $PLAIN3_LINE" >&2
PLAIN3_DROP=$(python3 "$PORT/tools/parse_drop.py" "$PLAIN3_LINE" none) || true
eval "$PLAIN3_DROP"
[ "${ok:-0}" = 1 ] || fail "the unseeded-centre cell3 carries a component it must not: $PLAIN3_LINE"
echo "  the unseeded-centre cell3 carries no copied component (distinct differential)"
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# Slice 31: the fuel slot rides on a broken generator's item (Gaps item 8).
# A burning generator takes a second coal into its slot (the tick loads
# fuel only when idle), the store is seeded exact, and a survival break
# must carry fuel_id + fuel_count beside the store on the dropped item;
# placing that item restores slot and store. An empty-slot break carries
# no fuel keys (the differential).
fuel_payload_phases() {
echo "== FB: a broken fuelled generator carries its fuel slot =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 446.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 440 $((SX + 8)) 100 452 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 446)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 446)" = minecraft:stone ] || fail "no floor under the fuel-payload arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 440 $((SX + 8)) 108 452 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
ctl command "give @s $BLOCK 1" >/dev/null
ctl wait 6 >/dev/null
place_kept "$SX" 101 446
info "$SX" 101 446
expect_energy 0
expect_fuel empty 0
# First coal starts the burn and empties the slot; the second coal then
# sits in the slot unloaded while burning (the tick loads only when idle).
click_with "$SX" 101 446 "$COAL" 1
info "$SX" 101 446
[ "$BURN" -gt 0 ] || fail "the generator is not burning after the first coal"
expect_fuel empty 0
click_with "$SX" 101 446 "$COAL" 1
info "$SX" 101 446
expect_fuel "$COAL" 1
ctl command "execute in minecraft:the_end run data merge block $SX 101 446 {energy:3000}" >/dev/null
ctl wait 2 >/dev/null
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
break_block "$SX" 101 446 minecraft:iron_pickaxe
pick_up "$SX" 101 446
FUEL_LINE=$(held_item_line)
[ -n "$FUEL_LINE" ] || fail "no /data get reply for the picked-up generator: $(ctl messages 8 | jq -c '.chat')"
echo "  $FUEL_LINE" >&2
FUEL_COUNT=$(printf '%s' "$FUEL_LINE" | grep -o 'fuel_count: *[0-9]*' | head -1 | tr -d ' ' | cut -d: -f2)
echo "  dropped item carries fuel_count=${FUEL_COUNT:-absent}"
if [ "$SELFTEST_FUELPAYLOAD" = 1 ]; then
    echo "(selftest: asserting a carried fuel_count of 7 where the slot held 1)"
    [ "$FUEL_COUNT" = 7 ] \
        || fail "selftest: the broken generator carries fuel_count ${FUEL_COUNT:-absent} (artefact: minecraft:coal x1 beside the store), so asserting 7 fails — the assertion is alive"
fi
case "$FUEL_LINE" in
    *'fuel_id: "minecraft:coal"'*'fuel_count: 1'*) : ;;
    *) fail "the dropped generator does not carry fuel_id minecraft:coal x1 beside its store: $FUEL_LINE" ;;
esac
FUEL_DROP=$(python3 "$PORT/tools/parse_drop.py" "$FUEL_LINE" 3000 rftoolspower:coalgenerator_block_entity) || true
eval "$FUEL_DROP"
[ "${carried:-0}" -ge 3000 ] || fail "the dropped generator does not carry its seeded store (parsed carried=${carried:-none}): $FUEL_LINE"
echo "  the dropped item carries fuel minecraft:coal x1 beside $carried FE"
# Placing the dropped item back restores slot and store.
place_kept "$SX" 101 446
info "$SX" 101 446
expect_fuel "$COAL" 1
[ "$ENERGY" -ge 3000 ] || fail "the placed-back generator holds $ENERGY FE, expected at least the carried 3000"
echo "  placed back: fuel restored (coal x1 in slot), store at $ENERGY FE"
# Differential: an empty fuel slot carries no fuel keys at all. A fresh
# generator two blocks north: the restored one still holds its coal (the
# container keeps its contents now), so the differential must not replace it.
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
ctl command "give @s $BLOCK 1" >/dev/null
ctl wait 6 >/dev/null
place_kept "$SX" 101 448
ctl command "execute in minecraft:the_end run data merge block $SX 101 448 {energy:3000}" >/dev/null
ctl wait 4 >/dev/null
info "$SX" 101 448
expect_fuel empty 0
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
break_block "$SX" 101 448 minecraft:iron_pickaxe
pick_up "$SX" 101 448
PLAIN_LINE=$(held_item_line)
[ -n "$PLAIN_LINE" ] || fail "no /data get reply for the plain picked-up generator: $(ctl messages 8 | jq -c '.chat')"
echo "  $PLAIN_LINE" >&2
case "$PLAIN_LINE" in
    *fuel_id*) fail "the empty-slot generator carries a fuel payload it must not: $PLAIN_LINE" ;;
esac
echo "  the empty-slot generator carries no fuel keys (distinct differential)"
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
}

# Slice 34: the charge and infusion slots ride on a broken generator's item
# (Gaps item 8's remainder). A generator holding a full powercell item in its
# charge slot and an infusion carrier in slot 2 is broken in survival: the
# dropped item carries both stacks (id, count and their own components - the
# cell's whole FE, the carrier's infused level) beside the store; placing it
# back restores both slots and the store. Empty slots carry neither key, and
# a doctored payload with an unknown item id restores nothing (the differential).
payload_phases() {
echo "== FE: a broken generator carries its charge and infusion slots =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 480.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 474 $((SX + 8)) 100 486 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 480)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 480)" = minecraft:stone ] || fail "no floor under the item-payload arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 474 $((SX + 8)) 108 486 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
ctl command "give @s $BLOCK 1" >/dev/null
ctl wait 6 >/dev/null
place_kept "$SX" 101 480
info "$SX" 101 480
expect_energy 0
# A seeded store pays the charge slot; the cell carries 499,000 FE so the first
# ticks in the slot reach its 500,000 cap - the full-charge hold below.
ctl command "execute in minecraft:the_end run data merge block $SX 101 480 {energy:200000}" >/dev/null
ctl wait 4 >/dev/null
click_with "$SX" 101 480 "$CELL[minecraft:block_entity_data={id:\"rftoolspower:cell1_block_entity\",energy:499000}]"
info "$SX" 101 480
[ "$CHARGE_ITEM" = "$CELL" ] || fail "the cell did not reach the charge slot: '$CHARGE_ITEM'"
[ "$CHARGE_FE" = 500000 ] || fail "the charge item holds $CHARGE_FE FE, expected its 500,000 cap"
FE_T0=$T
ctl wait 20 >/dev/null
info "$SX" 101 480
[ "$CHARGE_FE" = 500000 ] || fail "a full charge item moved to $CHARGE_FE FE; its cap must hold"
echo "  the charge item is full (500,000 FE) and holds over $((T - FE_T0)) ticks"
# The carrier goes into slot 2 with its own component.
click_with "$SX" 101 480 "$CORE[rftoolspower:infusable_data={infused:128}]"
info "$SX" 101 480
[ "$CARRIER" = "$CORE" ] || fail "the carrier did not reach the infusion slot: '$CARRIER'"
[ "$INFUSED" = 128 ] || fail "the carrier's component was not read: infused=$INFUSED"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
break_block "$SX" 101 480 minecraft:iron_pickaxe
pick_up "$SX" 101 480
LINE=$(held_item_line)
[ -n "$LINE" ] || fail "no /data get reply for the picked-up generator: $(ctl messages 8 | jq -c '.chat')"
echo "  $LINE" >&2
ITEM_DROP=$(python3 "$PORT/tools/parse_itempayload.py" "$LINE") || true
eval "$ITEM_DROP"
if [ "$SELFTEST_ITEMPAYLOAD" = 1 ]; then
    echo "(selftest: must fail) asserting a carried charge_count of 7 where the slot held 1"
    [ "$charge_count" = 7 ] \
        || fail "selftest: the broken generator carries charge_count ${charge_count} (artefact: a cell x1 in the charge slot), so asserting 7 fails - the assertion is alive"
fi
[ "$charge_id" = "$CELL" ] || fail "the dropped generator does not carry the charge slot's cell: charge_id=${charge_id}"
[ "$charge_count" = 1 ] || fail "the carried charge count is $charge_count, expected 1"
[ "$charge_energy" = 500000 ] || fail "the carried charge item holds ${charge_energy} FE, expected the full 500,000 (the item's whole payload rides)"
[ "$carrier_id" = "$CORE" ] || fail "the dropped generator does not carry the infusion slot's carrier: carrier_id=${carrier_id}"
[ "$carrier_infused" = 128 ] || fail "the carried carrier's infused is ${carrier_infused}, expected 128"
[ "$(held_count "$CELL")" = 0 ] || fail "the cell also dropped as its own item: the payload must not duplicate it (inventory $(ctl inventory | jq -c '{hotbar,main}'); entities $(ctl entities | jq -c '.'))"
echo "  the dropped item carries charge $charge_id x$charge_count ($charge_energy FE) and carrier $carrier_id (infused $carrier_infused), no separate cell drop"
# Placing it back restores both slots and the store.
place_kept "$SX" 101 480
info "$SX" 101 480
[ "$CHARGE_ITEM" = "$CELL" ] || fail "the placed-back generator's charge slot holds '$CHARGE_ITEM', expected the cell"
[ "$CHARGE_FE" = 500000 ] || fail "the restored charge item holds $CHARGE_FE FE, expected the carried 500,000"
[ "$CARRIER" = "$CORE" ] || fail "the placed-back generator's infusion slot holds '$CARRIER', expected the carrier"
[ "$INFUSED" = 128 ] || fail "the restored carrier reads infused=$INFUSED, expected 128"
echo "  placed back: charge $CHARGE_ITEM x$CHARGE_COUNT ($CHARGE_FE FE), carrier $CARRIER, infused $INFUSED"
SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((SX + 2)).5 103 480.5" >/dev/null
ctl look-at "$SX.5" 101.2 480.5 >/dev/null || true
ctl wait 10 >/dev/null
ctl screenshot "$SHOT_DIR/fe-itempayload.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fe-itempayload.png" ] || fail "no screenshot at $SHOT_DIR/fe-itempayload.png"
echo "  screenshot: $SHOT_DIR/fe-itempayload.png ($(stat -c%s "$SHOT_DIR/fe-itempayload.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fe-itempayload.png" | cut -d' ' -f1))"
# Differential: empty charge and infusion slots carry neither key. A fresh rig
# two blocks south: the restored generator at z=480 still holds its items (the
# container keeps its contents now), so the differential must not replace it.
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
ctl command "give @s $BLOCK 1" >/dev/null
ctl wait 6 >/dev/null
place_kept "$SX" 101 482
ctl command "execute in minecraft:the_end run data merge block $SX 101 482 {energy:3000}" >/dev/null
ctl wait 4 >/dev/null
info "$SX" 101 482
[ "$CHARGE_ITEM" = empty ] || fail "the fresh generator already holds '$CHARGE_ITEM'"
[ "$CARRIER" = empty ] || fail "the fresh generator already holds a carrier '$CARRIER'"
ctl command "gamemode survival" >/dev/null
ctl wait 6 >/dev/null
break_block "$SX" 101 482 minecraft:iron_pickaxe
pick_up "$SX" 101 482
PLAIN_LINE=$(held_item_line)
[ -n "$PLAIN_LINE" ] || fail "no /data get reply for the plain picked-up generator: $(ctl messages 8 | jq -c '.chat')"
echo "  $PLAIN_LINE" >&2
case "$PLAIN_LINE" in
    *charge_item*|*carrier_item*) fail "the empty-slot generator carries an item payload it must not: $PLAIN_LINE" ;;
esac
echo "  the empty-slot generator carries neither item key (distinct differential)"
# A payload merged into a placed generator restores exactly: a real cell with a
# seeded 12,345 FE comes back into the empty charge slot.
ctl command "gamemode creative" >/dev/null
ctl wait 4 >/dev/null
ctl command "clear @s" >/dev/null
ctl command "give @s $BLOCK 1" >/dev/null
ctl wait 6 >/dev/null
place_kept "$SX" 101 484
ctl command "execute in minecraft:the_end run data merge block $SX 101 484 {charge_item:{id:\"rftoolspower:cell1\",count:1,components:{\"minecraft:block_entity_data\":{id:\"rftoolspower:cell1_block_entity\",energy:12345}}}}" >/dev/null
ctl wait 10 >/dev/null
info "$SX" 101 484
[ "$CHARGE_ITEM" = "$CELL" ] || fail "a merged payload did not restore its cell: '$CHARGE_ITEM'"
[ "$CHARGE_FE" = 12345 ] || fail "the restored cell holds $CHARGE_FE FE, expected the payload's 12,345"
echo "  a merged payload restores its cell x1 with the payload's 12,345 FE"
# A doctored payload naming an unknown item restores nothing and is cleared.
ctl command "clear @s" >/dev/null
ctl command "give @s $BLOCK 1" >/dev/null
ctl wait 6 >/dev/null
place_kept "$SX" 101 486
ctl command "execute in minecraft:the_end run data merge block $SX 101 486 {charge_item:{id:\"rftoolspower:no_such_item\",count:1}}" >/dev/null
ctl wait 10 >/dev/null
info "$SX" 101 486
[ "$CHARGE_ITEM" = empty ] || fail "a doctored payload with an unknown id restored '$CHARGE_ITEM'"
echo "  a doctored payload with an unknown item id restores nothing (the item codec validates it)"
ctl wait 4 >/dev/null
}

# --- the coal generator's redstone mode (slice 32) ------------------------------------------
# McJtyLib's BaseBEData.rsMode gates CoalGeneratorTileEntity's handlePowerGeneration only
# (tickServer :123-133 returns before it; handleSendingEnergy at :126 runs regardless), and
# isWorking() (:167-169) is burning AND enabled. The GUI's three buttons are the harness's
# /rftoolspower redstone-mode command here (the side/band stand-in pattern).
redstone_mode_phases() {
echo "== FC: the redstone mode gates the coal generator's burn (not its push) =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 460.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 4)) 100 454 $((SX + 8)) 100 466 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 460)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 460)" = minecraft:stone ] || fail "no floor under the redstone-mode arena"
ctl command "execute in minecraft:the_end run fill $((SX - 4)) 101 454 $((SX + 8)) 108 466 minecraft:air" >/dev/null
ctl wait 8 >/dev/null
ctl command "give @s $BLOCK 1" >/dev/null
ctl wait 6 >/dev/null
place_kept "$SX" 101 460
info "$SX" 101 460
expect_energy 0

# The two lever positions: a redstone block beside the generator, or air.
power_on()  { ctl command "execute in minecraft:the_end run setblock $((SX - 1)) 101 460 minecraft:redstone_block" >/dev/null; ctl wait 4 >/dev/null; }
power_off() { ctl command "execute in minecraft:the_end run setblock $((SX - 1)) 101 460 minecraft:air" >/dev/null; ctl wait 4 >/dev/null; }
set_mode() { # set_mode ignored|off|on
    NONCE=$(( ${NONCE:-0} + 1 ))
    say "rftoolspower redstone-mode $SX 101 460 $1 $NONCE"
    local line
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh redstone-mode reply for '$1': $(ctl messages 8 | jq -c '.chat')"
    echo "  $line" >&2
    case "$line" in
        *"unknown '$1'"*) fail "the redstone-mode command refused '$1': $line" ;;
    esac
}
# One measured window: burn and energy before, then 20 ticks later; DB/DE/DT are the deltas.
window_open() {
    info "$SX" 101 460
    local b0=$BURN e0=$ENERGY t0=$T
    ctl wait 20 >/dev/null
    info "$SX" 101 460
    DB=$((b0 - BURN)); DE=$((ENERGY - e0)); DT=$((T - t0))
    echo "  window: burn -$DB, energy +$DE over $DT ticks (mode $MODE, power $POWER, lit $LIT)"
}
expect_mode() { [ "$MODE" = "$1" ] || fail "the info line echoes mode $MODE, expected $1"; }
expect_power() { [ "$POWER" = "$1" ] || fail "the info line reads power $POWER, expected $1"; }

# One coal starts the burn; a second sits in the slot and is loaded when the first ends.
click_with "$SX" 101 460 "$COAL" 2

echo "-- FC1: Ignored burns powered and unpowered"
set_mode ignored
power_on
window_open
expect_mode ignored; expect_power 15
[ "$DB" -gt 0 ] || fail "ignored+powered: the burn did not move"
[ "$DE" = $((60 * DB)) ] || fail "ignored+powered: +$DE FE over $DB burn ticks, expected 60 a tick"
# One frame of the generator while it burns, read-open against the parsed placement
# (the workflow uploads e2e-shots/ and the report records the verdict + hash).
SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fc-generator.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fc-generator.png" ] || fail "no screenshot at $SHOT_DIR/fc-generator.png"
echo "  screenshot: $SHOT_DIR/fc-generator.png ($(stat -c%s "$SHOT_DIR/fc-generator.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fc-generator.png" | cut -d' ' -f1))"
power_off
window_open
expect_power 0
[ "$DB" -gt 0 ] || fail "ignored+unpowered: the burn did not move"

echo "-- FC2: Off refuses while powered, burns while unpowered"
set_mode off
power_on
window_open
expect_mode off; expect_power 15
[ "$DB" = 0 ] || fail "off+powered: the burn moved $DB ticks"
[ "$DE" = 0 ] || fail "off+powered: the store moved $DE FE"
[ "$LIT" = false ] || fail "off+powered: the readout says lit=$LIT"
[ "$(block_lit "$SX" 101 460)" = false ] || fail "off+powered: the block is lit"
if [ "$SELFTEST_REDSTONEMODE" = 1 ]; then
    echo "(selftest: must fail) asserting the burn falls while the off-mode generator is powered"
    [ "$DB" -gt 0 ] || fail "selftest: the off-mode generator under power moved its burn by $DB ticks (the artefact refuses), so asserting it burns fails - the assertion is alive"
fi
# The push is not gated (tickServer :126 runs before the isMachineEnabled return at :128):
# a receiver beside it fills while the burn stays frozen. Seed enough that the transfer
# cannot finish between the two samples (the receiver takes 10,000 a face a tick and the
# generator sends 2,000 a tick; a 5,000 seed completed inside the command latency).
ctl command "execute in minecraft:the_end run data merge block $SX 101 460 {energy:100000}" >/dev/null
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 460 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 460 $RECEIVER" >/dev/null
ctl wait 4 >/dev/null
[ "$(block_name "$((SX + 1))" 101 460)" = "$RECEIVER" ] || fail "the harness receiver did not place beside the generator"
G0=$(energy_of "$SX" 101 460); R0=$(energy_of "$((SX + 1))" 101 460)
window_open
G1=$(energy_of "$SX" 101 460); R1=$(energy_of "$((SX + 1))" 101 460)
echo "  push while disabled: generator $G0 -> $G1 FE, receiver $R0 -> $R1 FE (burn -$DB)"
[ "$R1" -gt "$R0" ] || fail "the push was gated: the receiver stayed at $R1 FE"
[ "$G1" -lt "$G0" ] || fail "the push was gated: the generator stayed at $G1 FE"
[ "$DB" = 0 ] || fail "the burn moved $DB ticks while the mode was off and powered"
ctl command "execute in minecraft:the_end run setblock $((SX + 1)) 101 460 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
power_off
window_open
[ "$DB" -gt 0 ] || fail "off+unpowered: the burn did not move"

echo "-- FC3: On refuses while unpowered, burns while powered"
set_mode on
window_open
expect_mode on; expect_power 0
[ "$DB" = 0 ] || fail "on+unpowered: the burn moved $DB ticks"
power_on
window_open
expect_power 15
[ "$DB" -gt 0 ] || fail "on+powered: the burn did not move"
power_off
echo "  the mode gates the burn both ways and leaves the push running"
}

# --- the coal generator's comparator readout (slice 33, gate close) --------------------------
# The 1.21-7.0.6 artefact has no comparator rule over the generator's energy buffer: 0 hits for
# comparator/analog/getAnalogOutputSignal/updateNeighbourForOutputSignal across RFToolsPower
# (CoalGeneratorTileEntity and its GenericEnergyStorage), McJtyLib at the commit the port cites
# and RFToolsBase. The pin does stamp the analogue hooks (BlockPart::has_analog_output /
# analog_output), so this phase measures the absence in game instead of assuming it.
comparator_phases() {
echo "== FD: the coal generator answers a comparator with 0 at every store =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((SX + 6)).5 101 476.5" >/dev/null
ctl wait 30 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 2)) 100 466 $((SX + 14)) 100 478 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 470)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 470)" = minecraft:stone ] || fail "no floor under the comparator arena"
ctl command "execute in minecraft:the_end run fill $((SX - 2)) 101 466 $((SX + 14)) 108 478 minecraft:air" >/dev/null
ctl wait 8 >/dev/null

# Orientation probe: a comparator at z=471 with a redstone block and a wire swapped between
# z=470 and z=472. Exactly one arrangement reads 15; it names the comparator's input side.
PROBE_X=$SX
ctl command "execute in minecraft:the_end run setblock $PROBE_X 101 470 minecraft:redstone_block" >/dev/null
ctl command "execute in minecraft:the_end run setblock $PROBE_X 101 471 minecraft:comparator[facing=north]" >/dev/null
ctl command "execute in minecraft:the_end run setblock $PROBE_X 101 472 $DUST" >/dev/null
ctl wait 12 >/dev/null
PROBE_A=$(dust_power "$PROBE_X" 101 472)
ctl command "execute in minecraft:the_end run setblock $PROBE_X 101 470 $DUST" >/dev/null
ctl command "execute in minecraft:the_end run setblock $PROBE_X 101 472 minecraft:redstone_block" >/dev/null
ctl wait 12 >/dev/null
PROBE_B=$(dust_power "$PROBE_X" 101 470)
echo "  orientation: source at the facing side / wire behind reads $PROBE_A; wire at the facing side / source behind reads $PROBE_B" >&2
if [ "$PROBE_A" = 15 ] && [ "$PROBE_B" = 0 ]; then
    CMP_FACING=north
elif [ "$PROBE_A" = 0 ] && [ "$PROBE_B" = 15 ]; then
    CMP_FACING=south
else
    fail "a comparator beside a redstone block read $PROBE_A/$PROBE_B - the harness cannot observe a comparator signal"
fi
ctl command "execute in minecraft:the_end run setblock $PROBE_X 101 470 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock $PROBE_X 101 471 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock $PROBE_X 101 472 minecraft:air" >/dev/null
ctl wait 4 >/dev/null

# One rig per store: generator at z=470, comparator at z=471 (facing chosen so its input is the
# generator), wire at z=472.
MID_SIGNAL=""
i=0
for store in 0 250000 500000; do
    X=$((SX + i * 4))
    i=$((i + 1))
    ctl command "clear @s" >/dev/null
    ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:0,burn_max:0,energy:$store}]" >/dev/null
    ctl wait 8 >/dev/null
    place_kept "$X" 101 470
    info "$X" 101 470
    expect_energy "$store"
    ctl command "execute in minecraft:the_end run setblock $X 101 471 minecraft:comparator[facing=$CMP_FACING]" >/dev/null
    ctl command "execute in minecraft:the_end run setblock $X 101 472 $DUST" >/dev/null
    ctl wait 12 >/dev/null
    SIG=$(dust_power "$X" 101 472)
    echo "  store $store FE: the comparator's wire reads power=$SIG" >&2
    [ "$SIG" = 0 ] || fail "the comparator beside a $store FE generator reads power=$SIG, expected 0 (the artefact has no comparator rule)"
    [ "$store" != 250000 ] || MID_SIGNAL=$SIG
done

# The control: the same comparator geometry beside a redstone block reads 15, and beside stone 0.
CTRL_X=$((SX + 12))
ctl command "execute in minecraft:the_end run setblock $CTRL_X 101 470 minecraft:redstone_block" >/dev/null
ctl command "execute in minecraft:the_end run setblock $CTRL_X 101 471 minecraft:comparator[facing=$CMP_FACING]" >/dev/null
ctl command "execute in minecraft:the_end run setblock $CTRL_X 101 472 $DUST" >/dev/null
ctl wait 12 >/dev/null
CTRL_ON=$(dust_power "$CTRL_X" 101 472)
[ "$CTRL_ON" = 15 ] || fail "the comparator beside a redstone block reads power=$CTRL_ON, expected 15 (the control)"
ctl command "execute in minecraft:the_end run setblock $CTRL_X 101 470 minecraft:stone" >/dev/null
ctl wait 12 >/dev/null
CTRL_OFF=$(dust_power "$CTRL_X" 101 472)
[ "$CTRL_OFF" = 0 ] || fail "the comparator beside stone reads power=$CTRL_OFF, expected 0 (the stone differential)"
echo "  control: redstone block -> power=15, stone -> power=0"

SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((SX + 6)).5 103 477.5" >/dev/null
ctl look-at "$((SX + 6)).5" 101.2 471.5 >/dev/null || true
ctl wait 10 >/dev/null
ctl screenshot "$SHOT_DIR/fd-comparator.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fd-comparator.png" ] || fail "no screenshot at $SHOT_DIR/fd-comparator.png"
echo "  screenshot: $SHOT_DIR/fd-comparator.png ($(stat -c%s "$SHOT_DIR/fd-comparator.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fd-comparator.png" | cut -d' ' -f1))"

if [ "$SELFTEST_COMPARATOR" = 1 ]; then
    echo "(selftest: must fail) asserting the 250,000 FE generator's comparator reads 7"
    [ "$MID_SIGNAL" = 7 ] || fail "selftest: the comparator at 250,000 FE reads $MID_SIGNAL, not the 7 the inversion expects, so the assertion is alive"
fi
}

generator_gui_phases() {
echo "== FF: the coal generator's GUI opens with its three slots and its energy bar =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
GUIX=$SX; GUIZ=520
ctl command "execute in minecraft:the_end run tp @s $((GUIX + 4)).5 101 $((GUIZ + 4)).5" >/dev/null
ctl wait 20 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((GUIX - 2)) 100 $((GUIZ - 2)) $((GUIX + 14)) 100 $((GUIZ + 6)) minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$GUIX" 100 "$GUIZ")" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$GUIX" 100 "$GUIZ")" = minecraft:stone ] || fail "no floor under the GUI arena"
ctl command "execute in minecraft:the_end run fill $((GUIX - 2)) 101 $((GUIZ - 2)) $((GUIX + 14)) 108 $((GUIZ + 6)) minecraft:air" >/dev/null
ctl wait 8 >/dev/null

# A generator seeded to 250,000 FE with no fuel: its store does not move during the reads.
ctl command "clear @s" >/dev/null
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:0,burn_max:0,energy:250000}]" >/dev/null
ctl wait 8 >/dev/null
place_kept "$GUIX" 101 "$GUIZ"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
info "$GUIX" 101 "$GUIZ"
expect_energy 250000
# The menu's data slots: a short carries 250,000 FE as 7,812 (x 32 = 249,984), capacity 15,625.
[ "$MENU_SLOT1" = 15625 ] || fail "the capacity data slot is $MENU_SLOT1, expected 500,000/32 = 15,625"
[ "$MENU_SLOT0" = 7812 ] || fail "the energy data slot is $MENU_SLOT0, expected 250,000/32 = 7,812"
[ "$MENU_ENERGY" = 249984 ] || fail "the displayed energy is $MENU_ENERGY, expected (250,000/32)*32 = 249,984"
GUI_BAR=$((MENU_ENERGY * 54 / 500000))
echo "  the energy bar of a 250,000 FE store: displayed $MENU_ENERGY/$MENU_CAPACITY FE, $GUI_BAR of 54 px" >&2

# Fill the three slots through the generator's own click (the proven path), so the GUI below
# displays a container that really holds them.
click_with "$GUIX" 101 "$GUIZ" "$COAL"
click_with "$GUIX" 101 "$GUIZ" "$CELL"
click_with "$GUIX" 101 "$GUIZ" "$CORE[rftoolspower:infusable_data={infused:128}]"
# A second coal: the first became the burn, so this one waits in the fuel slot and the GUI
# below has all three slots filled.
click_with "$GUIX" 101 "$GUIZ" "$COAL"
info "$GUIX" 101 "$GUIZ"
[ "$BURN" -gt 0 ] && [ "$BURN_MAX" = 600 ] || fail "the coal did not start a 600-tick burn: burning $BURN/$BURN_MAX"
[ "$FUEL_COUNT" = 1 ] || fail "the fuel slot holds $FUEL_ITEM x$FUEL_COUNT while burning, expected $COAL x1"
[ "$CHARGE_ITEM" = "$CELL" ] || fail "the charge slot holds $CHARGE_ITEM, expected $CELL"
[ "$CARRIER" = "$CORE" ] || fail "the infusion slot holds $CARRIER, expected $CORE"
[ "$MENU_ENERGY" = $(( (ENERGY / 32) * 32 )) ] || fail "the menu displays $MENU_ENERGY FE while the store is $ENERGY - the data slot is not this tick's store"

# Open the screen as an empty-hand right click does (the engine's own click path, as the
# crafting-table phases open theirs), then read the menu: the three container slots.
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((GUIX - 2)).5 101 $GUIZ.5" >/dev/null
ctl wait 10 >/dev/null
ctl look-at "$GUIX.5" 101.5 "$GUIZ.5" >/dev/null || fail "cannot aim at the generator at $GUIX,101,$GUIZ"
ctl interact "$GUIX" 101 "$GUIZ" >/dev/null || fail "the interact on the generator failed"
ctl wait 10 >/dev/null
GUI_SCREEN=$(ctl screen)
echo "$GUI_SCREEN" | jq -e '.screen == "container"' >/dev/null || fail "no container screen opened: $GUI_SCREEN"
echo "$GUI_SCREEN" | jq -e '.title[0].text == "Coal Generator"' >/dev/null || fail "the opened screen is not the generator's: $(echo "$GUI_SCREEN" | jq -c '.title')"
GUI_SLOTS=$(echo "$GUI_SCREEN" | jq '[.slots[]? | select(.slot >= 300 and .slot <= 302)] | length')
[ "$GUI_SLOTS" = 3 ] || fail "the generator's menu shows $GUI_SLOTS of its three container slots: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot >= 300)]')"
echo "  the screen opened with slots 300-302 and $(echo "$GUI_SCREEN" | jq '.slots | length') slots in all" >&2
slot_item() { echo "$GUI_SCREEN" | jq -r --argjson s "$1" '[.slots[]? | select(.slot == $s) | .item] | first // "empty"'; }
slot_count() { echo "$GUI_SCREEN" | jq -r --argjson s "$1" '[.slots[]? | select(.slot == $s) | .count] | first // 0'; }
[ "$(slot_item 300)" = "$COAL" ] && [ "$(slot_count 300)" = 1 ] \
    || fail "the GUI's fuel slot shows $(slot_item 300) x$(slot_count 300), expected $COAL x1"
[ "$(slot_item 301)" = "$CELL" ] || fail "the GUI's charge slot shows $(slot_item 301), expected $CELL"
[ "$(slot_item 302)" = "$CORE" ] || fail "the GUI's infusion slot shows $(slot_item 302), expected $CORE"
echo "  the screen shows: fuel $(slot_item 300) x$(slot_count 300), charge $(slot_item 301) x$(slot_count 301), carrier $(slot_item 302) x$(slot_count 302)" >&2

# A positive menu click: a second coal from the hotbar stacks onto the fuel slot.
echo "  menu before the clicks: $(ctl menu | jq -c '{carried, slots: [.slots[]? | select(.slot >= 300)]}')" >&2
ctl command "item replace entity @s hotbar.0 with $COAL 1" >/dev/null
ctl wait 4 >/dev/null
echo "  hotbar 0 holds: $(ctl screen | jq -c '[.slots[]? | select(.slot == 0)] | first')" >&2
echo "  click hotbar 0: $(ctl click-slot 0)" >&2
ctl wait 2 >/dev/null
echo "  carried after the pickup: $(ctl menu | jq -c '.carried')" >&2
echo "  click slot 300: $(ctl click-slot 300)" >&2
ctl wait 4 >/dev/null
echo "  menu after the click: $(ctl menu | jq -c '{carried, slots: [.slots[]? | select(.slot >= 300)]}')" >&2
GUI_SCREEN=$(ctl screen)
[ "$(slot_item 300)" = "$COAL" ] && [ "$(slot_count 300)" = 2 ] \
    || fail "the menu click did not stack a second coal: slot 300 is $(slot_item 300) x$(slot_count 300)"
echo "  a menu click stacked the fuel: $(slot_item 300) x$(slot_count 300)" >&2

# The menu's own rules: a stone is refused by the fuel slot (upstream's slot predicate).
ctl command "item replace entity @s hotbar.3 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
echo "  click hotbar 3: $(ctl click-slot 3)" >&2
ctl wait 2 >/dev/null
echo "  click slot 300 with a stone: $(ctl click-slot 300)" >&2
ctl wait 4 >/dev/null
GUI_SCREEN=$(ctl screen)
[ "$(slot_item 300)" = "$COAL" ] && [ "$(slot_count 300)" = 2 ] \
    || fail "a stone changed the fuel slot: $(slot_item 300) x$(slot_count 300)"
echo "  a stone is refused: the fuel slot still holds $(slot_item 300) x$(slot_count 300)" >&2
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null

SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/ff-generator-gui.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/ff-generator-gui.png" ] || fail "no screenshot at $SHOT_DIR/ff-generator-gui.png"
echo "  screenshot: $SHOT_DIR/ff-generator-gui.png ($(stat -c%s "$SHOT_DIR/ff-generator-gui.png") bytes, sha256 $(sha256sum "$SHOT_DIR/ff-generator-gui.png" | cut -d' ' -f1))"
ctl close >/dev/null
ctl wait 4 >/dev/null

# The client's screen is a copy: the server's own container must hold the same three.
info "$GUIX" 101 "$GUIZ"
[ "$FUEL_ITEM" = "$COAL" ] && [ "$FUEL_COUNT" = 2 ] \
    || fail "the server's fuel slot holds $FUEL_ITEM x$FUEL_COUNT after the menu clicks, expected $COAL x2"
[ "$CHARGE_ITEM" = "$CELL" ] || fail "the server's charge slot holds $CHARGE_ITEM, expected $CELL"
[ "$CARRIER" = "$CORE" ] || fail "the server's infusion slot holds $CARRIER, expected $CORE"

if [ "$SELFTEST_GENERATORGUI" = 1 ]; then
    echo "(selftest: must fail) asserting the energy bar displays 7 FE"
    [ "$MENU_ENERGY" = 7 ] || fail "selftest: the bar displays $MENU_ENERGY FE (artefact: (250,000/32)*32 = 249,984), so asserting 7 fails - the assertion is alive"
fi
}

# --- the coal generator GUI's redstone widget (slice 49) -----------------------------------
# Upstream's `coalgenerator.gui` puts an `imagechoicelabel('redstone')` at (154,46,16,16) on the
# 180 x 152 window, cycling Ignored/Off/On (mcjtylib.setRsMode); GuiCoalGenerator sets its choice
# from getRSMode().ordinal(). The port's menu carries the mode in a third data slot, and the
# widget is a menu button the server applies, as the blazing generator's widget (slice 44) is.
generator_redstone_widget_phases() {
echo "== FQ: the coal generator's GUI redstone widget cycles the mode and the mode gates the burn =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
GUIX=$SX; GUIZ=640
ctl command "execute in minecraft:the_end run tp @s $((GUIX + 4)).5 101 $((GUIZ + 4)).5" >/dev/null
ctl wait 20 >/dev/null
local attempt
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((GUIX - 2)) 100 $((GUIZ - 2)) $((GUIX + 14)) 100 $((GUIZ + 6)) minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$GUIX" 100 "$GUIZ")" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$GUIX" 100 "$GUIZ")" = minecraft:stone ] || fail "no floor under the generator widget arena"
ctl command "execute in minecraft:the_end run fill $((GUIX - 2)) 101 $((GUIZ - 2)) $((GUIX + 14)) 108 $((GUIZ + 6)) minecraft:air" >/dev/null
ctl wait 8 >/dev/null

# A generator seeded with a long burn and a store, placed from its item; a redstone block beside
# it is the powered position (the FC arena's lever).
ctl command "clear @s" >/dev/null
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:5400,burn_max:5400,energy:100000}]" >/dev/null
ctl wait 8 >/dev/null
place_kept "$GUIX" 101 "$GUIZ"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
info "$GUIX" 101 "$GUIZ"
[ "$BURN" -gt 0 ] || fail "the seeded generator is not burning: $BURN/$BURN_MAX"
[ "$MODE" = ignored ] || fail "a fresh generator reads mode $MODE, expected ignored"
ctl command "execute in minecraft:the_end run setblock $((GUIX - 1)) 101 $GUIZ minecraft:redstone_block" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$((GUIX - 1))" 101 "$GUIZ")" = minecraft:redstone_block ] || fail "the redstone block did not place beside the generator"

# Open the menu on an empty-hand click (upstream's useWithoutItem), then find the screen's origin
# from the first main-inventory slot's widget: the screen places it at (10, 70). Stand east of the
# generator: the redstone block is on its west side.
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((GUIX + 2)).5 101 $GUIZ.5" >/dev/null
ctl wait 10 >/dev/null
ctl look-at "$GUIX.5" 101.5 "$GUIZ.5" >/dev/null || fail "cannot aim at the generator at $GUIX,101,$GUIZ"
ctl interact "$GUIX" 101 "$GUIZ" >/dev/null || fail "the interact on the generator failed"
ctl wait 10 >/dev/null
GUI_SCREEN=$(ctl screen)
echo "$GUI_SCREEN" | jq -e '.screen == "container"' >/dev/null || fail "no container screen opened: $GUI_SCREEN"
echo "$GUI_SCREEN" | jq -e '.title[0].text == "Coal Generator"' >/dev/null || fail "the opened screen is not the generator's: $(echo "$GUI_SCREEN" | jq -c '.title')"
GUI_UI=$(ctl ui)
GUI_RECT=$(jq -c '[.widgets[] | select(.id == "slot-9") | .bounds][0]' <<<"$GUI_UI")
[ "$GUI_RECT" != null ] || { echo "$GUI_UI" >&2; fail "the generator screen has no slot-9 widget"; }
GUI_OX=$(jq -r '.[0] - 10 | floor' <<<"$GUI_RECT")
GUI_OY=$(jq -r '.[1] - 70 | floor' <<<"$GUI_RECT")
echo "  screen origin $GUI_OX,$GUI_OY" >&2

gen_rs() { # gen_rs ignored|off|on|status
    NONCE=$(( ${NONCE:-0} + 1 ))
    say "rftoolspower redstone-mode $GUIX 101 $GUIZ $1 $NONCE"
    local line
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh redstone-mode reply for '$1': $(ctl messages 8 | jq -c '.chat')"
    echo "  $line" >&2
    RS_LINE=$line
    case "$line" in
        *"unknown '$1'"*) fail "the redstone-mode command refused '$1': $line" ;;
    esac
}

# The widget's data slot starts at Ignored (0); one press at the widget's centre (162,54 from the
# window's corner (154,46) 16 x 16) cycles it to Off, a second to On.
info "$GUIX" 101 "$GUIZ"
[ "$MENU_SLOT2" = 0 ] || fail "the menu's redstone data slot reads $MENU_SLOT2 before any press, expected 0 (Ignored)"
ctl click-at $((GUI_OX + 162)) $((GUI_OY + 54)) >/dev/null || fail "the redstone widget click failed"
ctl wait 6 >/dev/null
gen_rs status
case "$RS_LINE" in *": off "*) ;; *) fail "after one press the saved mode reads '$RS_LINE', expected off" ;; esac
info "$GUIX" 101 "$GUIZ"
[ "$MENU_SLOT2" = 1 ] || fail "the menu's redstone data slot reads $MENU_SLOT2 after one press, expected 1 (Off)"
FIRST_PRESS_MODE=$MODE
echo "  press 1: the widget cycled Ignored -> Off (the saved mode and the menu data agree)" >&2

# Off + powered: the burn and the store hold, and the block is not lit.
info "$GUIX" 101 "$GUIZ"
local B0=$BURN E0=$ENERGY T0=$T
ctl wait 20 >/dev/null
info "$GUIX" 101 "$GUIZ"
local DB=$((B0 - BURN)) DE=$((ENERGY - E0)) DT=$((T - T0))
echo "  off + powered: burn -$DB, energy +$DE over $DT ticks (mode $MODE, power $POWER, lit $LIT)" >&2
[ "$DT" -ge 20 ] || fail "only $DT ticks passed; the window is too small to assert"
[ "$DB" = 0 ] || fail "off+powered: the burn moved $DB ticks"
[ "$DE" = 0 ] || fail "off+powered: the store moved $DE FE"
[ "$LIT" = false ] || fail "off+powered: the readout says lit=$LIT"
[ "$(block_lit "$GUIX" 101 "$GUIZ")" = false ] || fail "off+powered: the block is lit"
if [ "$SELFTEST_GENERATORREDSTONEWIDGET" = 1 ]; then
    echo "(selftest: must fail) asserting the first widget press left the mode ignored"
    [ "$FIRST_PRESS_MODE" = ignored ] || fail "selftest: the widget press left the saved mode $FIRST_PRESS_MODE (artefact: off), so asserting ignored fails - the assertion is alive"
fi

# A second press: Off -> On, and the powered generator burns again.
ctl click-at $((GUI_OX + 162)) $((GUI_OY + 54)) >/dev/null || fail "the second redstone widget click failed"
ctl wait 6 >/dev/null
gen_rs status
case "$RS_LINE" in *": on "*) ;; *) fail "after two presses the saved mode reads '$RS_LINE', expected on" ;; esac
info "$GUIX" 101 "$GUIZ"
[ "$MENU_SLOT2" = 2 ] || fail "the menu's redstone data slot reads $MENU_SLOT2 after two presses, expected 2 (On)"
echo "  press 2: Off -> On (the saved mode and the menu data agree)" >&2
local B1=$BURN E1=$ENERGY T1=$T
ctl wait 20 >/dev/null
info "$GUIX" 101 "$GUIZ"
local DB2=$((B1 - BURN)) DE2=$((ENERGY - E1)) DT2=$((T - T1))
echo "  on + powered: burn -$DB2, energy +$DE2 over $DT2 ticks (mode $MODE, power $POWER, lit $LIT)" >&2
[ "$DT2" -ge 20 ] || fail "only $DT2 ticks passed; the window is too small to assert"
[ "$DB2" -gt 0 ] || fail "on+powered: the burn did not move"
[ "$DE2" = $((60 * DB2)) ] || fail "on+powered: +$DE2 FE over $DB2 burn ticks, expected 60 a tick"
[ "$LIT" = true ] || fail "on+powered: the readout says lit=$LIT"

# The differential: a click between the widgets is no button and changes nothing.
gen_rs status
local BEFORE_RS=$MODE
ctl click-at $((GUI_OX + 120)) $((GUI_OY + 30)) >/dev/null || fail "the between-widgets click failed"
ctl wait 6 >/dev/null
gen_rs status
[ "$MODE" = "$BEFORE_RS" ] || fail "a click between the widgets changed the mode: $BEFORE_RS -> $MODE"
echo "  a click between the widgets changed nothing (the differential)" >&2

SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fq-generator-widget.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fq-generator-widget.png" ] || fail "no screenshot at $SHOT_DIR/fq-generator-widget.png"
echo "  screenshot: $SHOT_DIR/fq-generator-widget.png ($(stat -c%s "$SHOT_DIR/fq-generator-widget.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fq-generator-widget.png" | cut -d' ' -f1))"
ctl close >/dev/null
ctl wait 4 >/dev/null
}

# `/rftoolspower monitorui X Y Z <nonce>`: the monitor's menu data slots (what its screen draws)
# as the block entity holds them, then the parsed fields.
monitorui() { # monitorui X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower monitorui $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower monitorui reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_monitorui.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the monitorui line did not parse: $line"
    echo "  parsed: level=$UI_LEVEL min=$UI_MIN max=$UI_MAX" >&2
}

power_monitor_gui_phases() {
echo "== FG: the power monitor's GUI opens with its two band sliders and a click moves the band =="
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
MGX=$SX; MGZ=560
ctl command "execute in minecraft:the_end run tp @s $((MGX + 3)).5 101 $((MGZ + 3)).5" >/dev/null
ctl wait 20 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((MGX - 2)) 100 $((MGZ - 2)) $((MGX + 14)) 100 $((MGZ + 6)) minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$MGX" 100 "$MGZ")" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$MGX" 100 "$MGZ")" = minecraft:stone ] || fail "no floor under the monitor GUI arena"
ctl command "execute in minecraft:the_end run fill $((MGX - 2)) 101 $((MGZ - 2)) $((MGX + 14)) 108 $((MGZ + 6)) minecraft:air" >/dev/null
ctl wait 8 >/dev/null

# A generator seeded to 250,000 FE: the monitor in front of it reads level 3.
ctl command "clear @s" >/dev/null
ctl command "give @s $BLOCK[minecraft:block_entity_data={id:\"rftoolspower:coalgenerator_block_entity\",burn:0,burn_max:0,energy:250000}]" >/dev/null
ctl wait 8 >/dev/null
place_kept "$MGX" 101 "$MGZ"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
info "$MGX" 101 "$MGZ"
expect_energy 250000
place_monitor "$((MGX + 1))" 101 "$MGZ"
aim_monitor "$((MGX + 1))" 101 "$MGZ" east
ctl wait 40 >/dev/null
monitor "$((MGX + 1))" 101 "$MGZ"
expect_level 3
expect_monitor_band 0 0

# Open the monitor's GUI as an empty-hand right click does. Stand due south of it: from the
# generator's side the aim would pass through the generator's block.
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((MGX + 1)).5 101 $((MGZ + 2)).5" >/dev/null
ctl wait 10 >/dev/null
ctl look-at "$((MGX + 1)).5" 101.5 "$MGZ.5" >/dev/null || fail "cannot aim at the monitor at $((MGX + 1)),101,$MGZ"
ctl interact "$((MGX + 1))" 101 "$MGZ" >/dev/null || fail "the interact on the monitor failed"
ctl wait 10 >/dev/null
GUI_SCREEN=$(ctl screen)
echo "$GUI_SCREEN" | jq -e '.screen == "container"' >/dev/null || fail "no container screen opened: $GUI_SCREEN"
echo "$GUI_SCREEN" | jq -e '.title[0].text == "Power Monitor"' >/dev/null || fail "the opened screen is not the monitor's: $(echo "$GUI_SCREEN" | jq -c '.title')"
MON_SLOTS=$(echo "$GUI_SCREEN" | jq '[.slots[]? | select(.slot >= 300)] | length')
[ "$MON_SLOTS" = 0 ] || fail "the monitor's hidden slot is listed: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot >= 300)]')"
MON_TOTAL=$(echo "$GUI_SCREEN" | jq '.slots | length')
[ "$MON_TOTAL" = 36 ] || fail "the monitor's screen lists $MON_TOTAL slots, expected the 36 player slots (its one container slot is hidden): $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | .slot]')"
echo "  the screen opened with its one container slot hidden and $MON_TOTAL player slots in all" >&2
# The screen's origin in absolute GUI pixels, from the first main-inventory slot's widget: the
# screen places it at (8, 84) (`native_screen`'s inventory_x/inventory_y). `click-at` takes
# absolute pixels, while `screen_click`'s `at` is window-relative - this click is at ox + 74, 13.
MON_UI=$(ctl ui)
MON_RECT=$(jq -c '[.widgets[] | select(.id == "slot-9") | .bounds][0]' <<<"$MON_UI")
[ "$MON_RECT" != null ] || { echo "$MON_UI" >&2; fail "the monitor screen has no slot-9 widget"; }
MON_OX=$(jq -r '.[0] - 8 | floor' <<<"$MON_RECT")
MON_OY=$(jq -r '.[1] - 84 | floor' <<<"$MON_RECT")
echo "  screen origin $MON_OX,$MON_OY" >&2
monitorui "$((MGX + 1))" 101 "$MGZ"
[ "$UI_LEVEL" = 3 ] || fail "the screen's level data is $UI_LEVEL, expected 3"
[ "$UI_MIN" = 0 ] && [ "$UI_MAX" = 0 ] || fail "the screen's band data is $UI_MIN..$UI_MAX, expected the 0..0 default"

# The maximum track at 60 %: x = 40 + 172*0.60 = 143, the second row's centre y = 33.
ctl click-at $((MON_OX + 143)) $((MON_OY + 33)) >/dev/null || fail "the click on the maximum slider failed"
ctl wait 6 >/dev/null
monitor "$((MGX + 1))" 101 "$MGZ"
expect_monitor_band 0 60
monitorui "$((MGX + 1))" 101 "$MGZ"
[ "$UI_MAX" = 60 ] || fail "the screen's maximum data is $UI_MAX after the click, expected 60"
echo "  a click at 60 % of the maximum track moved the band to 0..60" >&2

# The minimum track at 20 %: x = 40 + 172*0.20 = 74, the first row's centre y = 19.
ctl click-at $((MON_OX + 74)) $((MON_OY + 19)) >/dev/null || fail "the click on the minimum slider failed"
ctl wait 6 >/dev/null
monitor "$((MGX + 1))" 101 "$MGZ"
expect_monitor_band 20 60
monitorui "$((MGX + 1))" 101 "$MGZ"
[ "$UI_MIN" = 20 ] || fail "the screen's minimum data is $UI_MIN after the click, expected 20"

# The differential: a click between the two rows is no slider and changes nothing.
ctl click-at $((MON_OX + 126)) $((MON_OY + 26)) >/dev/null || fail "the click between the rows failed"
ctl wait 6 >/dev/null
monitor "$((MGX + 1))" 101 "$MGZ"
expect_monitor_band 20 60
echo "  a click between the rows left the band at 20..60 (no slider there)" >&2

# The maximum track at 100 %: its right edge.
ctl click-at $((MON_OX + 212)) $((MON_OY + 33)) >/dev/null || fail "the click at the maximum track's edge failed"
ctl wait 6 >/dev/null
monitor "$((MGX + 1))" 101 "$MGZ"
expect_monitor_band 20 100
monitorui "$((MGX + 1))" 101 "$MGZ"
[ "$UI_MAX" = 100 ] || fail "the screen's maximum data is $UI_MAX after the edge click, expected 100"

SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fg-monitor-gui.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fg-monitor-gui.png" ] || fail "no screenshot at $SHOT_DIR/fg-monitor-gui.png"
echo "  screenshot: $SHOT_DIR/fg-monitor-gui.png ($(stat -c%s "$SHOT_DIR/fg-monitor-gui.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fg-monitor-gui.png" | cut -d' ' -f1))"
ctl close >/dev/null
ctl wait 4 >/dev/null

if [ "$SELFTEST_MONITORGUI" = 1 ]; then
    echo "(selftest: must fail) asserting the maximum slider displays 7 %"
    [ "$UI_MAX" = 7 ] || fail "selftest: the maximum displays $UI_MAX % (artefact: the 100 % edge click), so asserting 7 fails - the assertion is alive"
fi
}

# `/rftoolspower dimui X Y Z <nonce>`: the dimensional cell's menu data slots (what its screen
# draws) and the six faces, then the parsed fields.
dimui() { # dimui X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower dimui $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower dimui reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_dimui.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the dimui line did not parse: $line"
    echo "  parsed: bar=$UI_BAR/1000 inserted=${UI_INS}k extracted=${UI_EXT}k sides=$UI_SIDES" >&2
}

expect_dim_sides() { # expect_dim_sides MODE -> all six faces read MODE
    local want="$1,$1,$1,$1,$1,$1"
    [ "$DSIDES" = "$want" ] || fail "the cell's faces read $DSIDES, expected six $1"
}

dimcell_gui_phases() {
echo "== FH: the dimensional cell's GUI opens with its three slots, its energy bar and its four buttons =="
DIM_CELL_ITEM=rftoolspower:dimensionalcell_simple
DIM_CARD_ITEM=rftoolspower:powercell_card
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
FHX=$SX; FHZ=620
ctl command "execute in minecraft:the_end run tp @s $((FHX + 4)).5 101 $((FHZ + 4)).5" >/dev/null
ctl wait 20 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((FHX - 2)) 100 $((FHZ - 2)) $((FHX + 14)) 100 $((FHZ + 6)) minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$FHX" 100 "$FHZ")" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$FHX" 100 "$FHZ")" = minecraft:stone ] || fail "no floor under the dimensional cell's GUI arena"
ctl command "execute in minecraft:the_end run fill $((FHX - 2)) 101 $((FHZ - 2)) $((FHX + 14)) 108 $((FHZ + 6)) minecraft:air" >/dev/null
ctl wait 8 >/dev/null

# A simple cell seeded to half its store, with the lifetime counters the Stats button clears.
ctl command "give @s $DIM_CELL_ITEM[minecraft:block_entity_data={id:\"rftoolspower:dimensionalcell_block_entity\",energy:125000,inserted:5000,extracted:9000}]" >/dev/null
ctl wait 8 >/dev/null
place_held "$FHX" 101 "$FHZ" "$DIM_CELL_ITEM"
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
dim_cell_state "$FHX" 101 "$FHZ"
[ "$DNETWORK" = 125000 ] && [ "$DNCAP" = 250000 ] \
    || fail "the placed cell reads $DNETWORK/$DNCAP, expected the seeded 125,000/250,000"
dimui "$FHX" 101 "$FHZ"
[ "$UI_BAR" = 500 ] || fail "the bar reads $UI_BAR per mille, expected 125,000/250,000 = 500"
[ "$UI_INS" = 5 ] && [ "$UI_EXT" = 9 ] \
    || fail "the counters read ${UI_INS}k/${UI_EXT}k, expected the seeded 5k/9k"
echo "  a 125,000/250,000 cell: bar=$UI_BAR (half), inserted=${UI_INS}k extracted=${UI_EXT}k" >&2

# Open the cell's GUI as an empty-hand right click does.
ctl command "execute in minecraft:the_end run tp @s $((FHX + 2)).5 101 $((FHZ + 2)).5" >/dev/null
ctl wait 10 >/dev/null
ctl look-at "$FHX.5" 101.5 "$FHZ.5" >/dev/null || fail "cannot aim at the dimensional cell at $FHX,101,$FHZ"
ctl interact "$FHX" 101 "$FHZ" >/dev/null || fail "the interact on the dimensional cell failed"
ctl wait 10 >/dev/null
GUI_SCREEN=$(ctl screen)
echo "$GUI_SCREEN" | jq -e '.screen == "container"' >/dev/null || fail "no container screen opened: $GUI_SCREEN"
echo "$GUI_SCREEN" | jq -e '.title[0].text | startswith("Dimensional Cell")' >/dev/null || fail "the opened screen is not the cell's: $(echo "$GUI_SCREEN" | jq -c '.title')"
FH_SLOTS=$(echo "$GUI_SCREEN" | jq '[.slots[]? | select(.slot >= 300 and .slot <= 302)] | length')
[ "$FH_SLOTS" = 3 ] || fail "the cell's menu shows $FH_SLOTS of its three container slots: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot >= 300)]')"
echo "  the screen opened with slots 300-302 and $(echo "$GUI_SCREEN" | jq '.slots | length') slots in all" >&2
FH_UI=$(ctl ui)
FH_RECT=$(jq -c '[.widgets[] | select(.id == "slot-9") | .bounds][0]' <<<"$FH_UI")
[ "$FH_RECT" != null ] || { echo "$FH_UI" >&2; fail "the cell screen has no slot-9 widget"; }
FH_OX=$(jq -r '.[0] - 10 | floor' <<<"$FH_RECT")
FH_OY=$(jq -r '.[1] - 70 | floor' <<<"$FH_RECT")
echo "  screen origin $FH_OX,$FH_OY" >&2

# The three all-faces buttons (GuiDimensionalCell.init), read back from the server's own faces.
ctl click-at $((FH_OX + 156)) $((FH_OY + 34)) >/dev/null || fail "the In button click failed"
ctl wait 6 >/dev/null
dim_cell_state "$FHX" 101 "$FHZ"
expect_dim_sides input
echo "  In: six input faces" >&2
ctl click-at $((FH_OX + 156)) $((FH_OY + 51)) >/dev/null || fail "the Out button click failed"
ctl wait 6 >/dev/null
dim_cell_state "$FHX" 101 "$FHZ"
expect_dim_sides output
echo "  Out: six output faces" >&2
ctl click-at $((FH_OX + 156)) $((FH_OY + 17)) >/dev/null || fail "the None button click failed"
ctl wait 6 >/dev/null
dim_cell_state "$FHX" 101 "$FHZ"
expect_dim_sides none
echo "  None: six NONE faces" >&2
# The differential: a click between the columns is no button and changes nothing.
ctl click-at $((FH_OX + 138)) $((FH_OY + 34)) >/dev/null || fail "the between-buttons click failed"
ctl wait 6 >/dev/null
dim_cell_state "$FHX" 101 "$FHZ"
expect_dim_sides none
echo "  a click between the buttons left the six faces NONE" >&2

# The Stats button clears both lifetime counters.
ctl click-at $((FH_OX + 116)) $((FH_OY + 17)) >/dev/null || fail "the Stats button click failed"
ctl wait 6 >/dev/null
dimui "$FHX" 101 "$FHZ"
[ "$UI_INS" = 0 ] && [ "$UI_EXT" = 0 ] \
    || fail "Stats left the counters at ${UI_INS}k/${UI_EXT}k, expected 0k/0k"
echo "  Stats: inserted/extracted 5k/9k -> ${UI_INS}k/${UI_EXT}k" >&2

# The bar tracks the store: a cell item in the charge slot drains the pool, and the bar falls to
# the drained store's own ratio.
ctl command "item replace entity @s hotbar.0 with $CELL 1" >/dev/null
ctl wait 4 >/dev/null
ctl click-slot 0 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 302 >/dev/null
ctl wait 20 >/dev/null
ctl click-slot 302 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 0 >/dev/null
ctl wait 6 >/dev/null
dim_cell_state "$FHX" 101 "$FHZ"
dimui "$FHX" 101 "$FHZ"
[ "$DNETWORK" = 0 ] || fail "the charge slot left $DNETWORK FE in the pool, expected 0 after the drain"
[ "$UI_BAR" = 0 ] || fail "the bar reads $UI_BAR after the drain, expected 0 (it tracks the store)"
echo "  the charge slot drained the 125,000 FE pool: bar $UI_BAR == $DNETWORK of $DNCAP" >&2

# A linked card clicked into the link slot binds the cell (upstream's onUpdateSlot(0)).
ctl command "clear @s" >/dev/null
ctl command "give @s $DIM_CARD_ITEM[rftoolspower:powercard_data={id:41}] 1" >/dev/null
ctl wait 6 >/dev/null
ctl click-slot 0 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 300 >/dev/null
ctl wait 6 >/dev/null
dim_cell_state "$FHX" 101 "$FHZ"
[ "$DNET" = 41 ] || fail "a card in the link slot left the cell at net=$DNET, expected 41"
echo "  a card in the link slot bound the cell to channel 41" >&2
# The menu's own rule: a stone is refused by the card slot.
ctl command "item replace entity @s hotbar.3 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 300 >/dev/null
ctl wait 4 >/dev/null
GUI_SCREEN=$(ctl screen)
[ "$(echo "$GUI_SCREEN" | jq -r '[.slots[]? | select(.slot == 300) | .item] | first // "empty"')" = "$DIM_CARD_ITEM" ] \
    || fail "a stone changed the link slot: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot == 300)]')"
echo "  a stone is refused: the link slot still holds the card" >&2
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null

SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fh-dimcell-gui.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fh-dimcell-gui.png" ] || fail "no screenshot at $SHOT_DIR/fh-dimcell-gui.png"
echo "  screenshot: $SHOT_DIR/fh-dimcell-gui.png ($(stat -c%s "$SHOT_DIR/fh-dimcell-gui.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fh-dimcell-gui.png" | cut -d' ' -f1))"
ctl close >/dev/null
ctl wait 4 >/dev/null

if [ "$SELFTEST_DIMCELLGUI" = 1 ]; then
    echo "(selftest: must fail) asserting the energy bar displays 7 per mille"
    [ "$UI_BAR" = 7 ] || fail "selftest: the bar displays $UI_BAR (artefact: 0 after the charge drained the cell), so asserting 7 fails - the assertion is alive"
fi
}

# --- the blazing generator's GUI (slice 38) ------------------------------
# `/rftoolspower blazeui X Y Z <nonce>`: the blazing generator's menu data slots (what its screen
# draws), parsed into BZUI_ENERGY/BZUI_CAPACITY/BZUI_RATE0..3/BZUI_T.
blazeui() { # blazeui X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower blazeui $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower blazeui reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_blazeui.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the blazeui line did not parse: $line"
    echo "  $line" >&2
}

blazing_gui_phases() {
echo "== FI: the blazing generator's GUI opens with its four rod slots, its energy bar and four rate labels =="
blazing_arena
# This band (z 180..192) has no floor yet: fill it before putting the player down (a tp into
# the void followed by the fill leaves it below, the arena's own trap).
local attempt
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((SX - 6)) 100 180 $((SX + 8)) 100 192 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 184)" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 184)" = minecraft:stone ] || fail "no floor under the blazing GUI arena"
ctl command "execute in minecraft:the_end run fill $((SX - 6)) 101 180 $((SX + 8)) 108 192 minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((SX + 1)).5 101 184.5" >/dev/null
ctl wait 20 >/dev/null
place_blazing "$SX" 101 184
# Two rods with different ceilings (60 and 10) and long lives: the four labels must differ.
hold_rod 20000
ctl command "item replace entity @s hotbar.1 with $ROD_ITEM[rftoolspower:blazing_rod_data={steps:64,time:600,quality:10000,duration:20000}] 1" >/dev/null
ctl wait 4 >/dev/null
# An empty hand opens the menu (upstream's useWithoutItem); hotbar slot 3 holds nothing.
ctl select 3 >/dev/null
ctl wait 2 >/dev/null
ctl interact "$SX" 101 184 >/dev/null || fail "the interact on the blazing generator failed"
ctl wait 10 >/dev/null
GUI_SCREEN=$(ctl screen)
echo "$GUI_SCREEN" | jq -e '.screen == "container"' >/dev/null || fail "no container screen opened: $GUI_SCREEN"
echo "$GUI_SCREEN" | jq -e '.title[0].text | startswith("Blazing Generator")' >/dev/null \
    || fail "the opened screen is not the blazing generator's: $(echo "$GUI_SCREEN" | jq -c '.title')"
FI_SLOTS=$(echo "$GUI_SCREEN" | jq '[.slots[]? | select(.slot >= 300 and .slot <= 303)] | length')
[ "$FI_SLOTS" = 4 ] || fail "the blazing menu shows $FI_SLOTS of its four rod slots: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot >= 300)]')"
echo "  the screen opened with slots 300-303 and $(echo "$GUI_SCREEN" | jq '.slots | length') slots in all" >&2
FI_UI=$(ctl ui)
FI_RECT=$(jq -c '[.widgets[] | select(.id == "slot-9") | .bounds][0]' <<<"$FI_UI")
[ "$FI_RECT" != null ] || { echo "$FI_UI" >&2; fail "the blazing screen has no slot-9 widget"; }
FI_OX=$(jq -r '.[0] - 10 | floor' <<<"$FI_RECT")
FI_OY=$(jq -r '.[1] - 70 | floor' <<<"$FI_RECT")
echo "  screen origin $FI_OX,$FI_OY" >&2
# The menu's own rod rule: two rods go in, each through its slot.
ctl click-slot 0 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 300 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 1 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 301 >/dev/null
ctl wait 6 >/dev/null
GUI_SCREEN=$(ctl screen)
FI_RODA=$(echo "$GUI_SCREEN" | jq -r '[.slots[]? | select(.slot == 300) | .item] | first // "empty"')
FI_RODB=$(echo "$GUI_SCREEN" | jq -r '[.slots[]? | select(.slot == 301) | .item] | first // "empty"')
[ "$FI_RODA" = "$ROD_ITEM" ] && [ "$FI_RODB" = "$ROD_ITEM" ] \
    || fail "the menu rod slots hold '$FI_RODA'/'$FI_RODB', expected two rods"
echo "  two rods went into the menu's slots 300/301" >&2
# The menu's own rod rule: a stone is refused by the rod slots.
ctl command "item replace entity @s hotbar.3 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 302 >/dev/null
ctl wait 4 >/dev/null
GUI_SCREEN=$(ctl screen)
[ "$(echo "$GUI_SCREEN" | jq -r '[.slots[]? | select(.slot == 302) | .item] | first // "empty"')" = "empty" ] \
    || fail "a stone went into rod slot 2: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot == 302)]')"
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
echo "  a stone is refused: rod slot 2 stayed empty" >&2
# Wait for both slots to settle on their own ceilings (60 needs 556 ticks; 10 comes earlier).
SETTLED=0
for _ in $(seq 1 45); do
    blazing "$SX" 101 184
    [ "$BZ_RFT0" = "60.000000" ] && { SETTLED=1; break; }
    ctl wait 20 >/dev/null
done
[ "$SETTLED" = 1 ] || fail "the rate settled at $BZ_RFT0 after its rod's whole ramp, expected the ceiling 60"
[ "$BZ_RFT1" = "10.000000" ] || fail "slot 1's rate is $BZ_RFT1, expected its own 10 ceiling"
# The labels draw from the menu's data slots: each must be the readout's (int) rft.
blazeui "$SX" 101 184
[ "$BZUI_RATE0" = "${BZ_RFT0%%.*}" ] || fail "label gen0 reads $BZUI_RATE0, the readout's (int) rft is ${BZ_RFT0%%.*}"
[ "$BZUI_RATE1" = "${BZ_RFT1%%.*}" ] || fail "label gen1 reads $BZUI_RATE1, the readout's (int) rft is ${BZ_RFT1%%.*}"
[ "$BZUI_RATE2" = "${BZ_RFT2%%.*}" ] || fail "label gen2 reads $BZUI_RATE2, the readout's (int) rft is ${BZ_RFT2%%.*}"
[ "$BZUI_RATE3" = "${BZ_RFT3%%.*}" ] || fail "label gen3 reads $BZUI_RATE3, the readout's (int) rft is ${BZ_RFT3%%.*}"
echo "  the four labels read $BZUI_RATE0/$BZUI_RATE1/$BZUI_RATE2/$BZUI_RATE3, the readout's (int) rft values" >&2
# The energy bar's data are the store in 32-FE units (the wire's short): the two readouts
# sandwich it, so a bar that did not follow the store falls outside.
blazeui "$SX" 101 184
U0=$BZUI_ENERGY
blazing "$SX" 101 184
EA=$BZ_ENERGY
ctl wait 20 >/dev/null
blazeui "$SX" 101 184
U1=$BZUI_ENERGY
blazing "$SX" 101 184
EB=$BZ_ENERGY
echo "  the bar: $U0 -> $U1 while the store: $EA -> $EB" >&2
[ "$U1" -gt "$U0" ] || fail "the bar did not follow the store: $U0 -> $U1"
[ $(( U1 % 32 )) = 0 ] || fail "the bar slot is not in 32-FE units: $U1"
[ "$U1" -ge $(( EA / 32 * 32 )) ] || fail "the bar reads $U1, below the earlier store $EA"
[ "$U1" -le "$EB" ] || fail "the bar reads $U1, above the later store $EB"
# The differential: the bar is no control - a click on it changes nothing.
RATE0=$BZ_RFT0; RATE1=$BZ_RFT1
ctl click-at $((FI_OX + 169)) $((FI_OY + 26)) >/dev/null || fail "the bar click failed"
ctl wait 6 >/dev/null
blazing "$SX" 101 184
[ "$BZ_RFT0" = "$RATE0" ] && [ "$BZ_RFT1" = "$RATE1" ] \
    || fail "a click on the bar changed the rates: $RATE0/$RATE1 -> $BZ_RFT0/$BZ_RFT1"
expect_bz_rod 0 "$ROD_ITEM"
expect_bz_rod 1 "$ROD_ITEM"
echo "  a click on the bar left the rates and the two rods alone" >&2

# The redstone widget (at 155,44) cycles Ignored -> Off -> On, and the mode gates the burn
# (`BlazingGeneratorTileEntity.handlePowerGeneration` burns only when `isMachineEnabled()`; the
# push in `handleSendingEnergy` runs regardless). A redstone block beside the generator is the
# powered position.
ctl command "execute in minecraft:the_end run setblock $((SX - 1)) 101 184 minecraft:redstone_block" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$((SX - 1))" 101 184)" = minecraft:redstone_block ] || fail "the redstone block did not place beside the blazing generator"
set_blazing_mode() { # set_blazing_mode ignored|off|on|status
    NONCE=$(( ${NONCE:-0} + 1 ))
    say "rftoolspower redstone-mode $SX 101 184 $1 $NONCE"
    local line
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh redstone-mode reply for '$1': $(ctl messages 8 | jq -c '.chat')"
    echo "  $line" >&2
    RS_LINE=$line
    case "$line" in
        *"unknown '$1'"*) fail "the redstone-mode command refused '$1': $line" ;;
    esac
}
set_blazing_mode off
# The ceiling is zeroed the moment the machine is disabled (updateSlot), but the ramp still
# makes FE while it decays (`produceEnergy` is outside the gate): the store is only flat once
# the rate reads 0, so the window waits for that first.
DECAYED=0
for _ in $(seq 1 25); do
    blazing "$SX" 101 184
    if [ "${BZ_RFT0%%.*}" = 0 ] && [ "${BZ_RFT1%%.*}" = 0 ] && [ "${BZ_RFT2%%.*}" = 0 ] && [ "${BZ_RFT3%%.*}" = 0 ]; then
        DECAYED=1
        break
    fi
    ctl wait 10 >/dev/null
done
[ "$DECAYED" = 1 ] || fail "the rate did not decay to 0 while the machine was off (rft=$BZ_RFT0/$BZ_RFT1/$BZ_RFT2/$BZ_RFT3)"
blazing "$SX" 101 184
BO_T0=$BZ_TICKS0; BO_E0=$BZ_ENERGY; BO_TA=$BZ_T
ctl wait 20 >/dev/null
blazing "$SX" 101 184
echo "  off + powered: ticks $BO_T0 -> $BZ_TICKS0, energy $BO_E0 -> $BZ_ENERGY over $((BZ_T - BO_TA)) ticks" >&2
[ "$BZ_TICKS0" = "$BO_T0" ] || fail "off+powered: the burn moved $((BO_T0 - BZ_TICKS0)) ticks"
[ "$BZ_ENERGY" = "$BO_E0" ] || fail "off+powered: the store moved $((BZ_ENERGY - BO_E0)) FE"
if [ "$SELFTEST_BLAZINGREDSTONE" = 1 ]; then
    echo "(selftest: must fail) asserting the burn falls while the off-mode blazing generator is powered"
    [ "$BZ_TICKS0" -lt "$BO_T0" ] || fail "selftest: the off-mode blazing generator under power moved its burn by $((BO_T0 - BZ_TICKS0)) ticks (the artefact refuses), so asserting it burns fails - the assertion is alive"
fi
set_blazing_mode on
ctl wait 6 >/dev/null
blazing "$SX" 101 184
BN_T0=$BZ_TICKS0; BN_E0=$BZ_ENERGY; BN_TA=$BZ_T
ctl wait 20 >/dev/null
blazing "$SX" 101 184
BN_DT=$((BZ_T - BN_TA)); BN_DB=$((BN_T0 - BZ_TICKS0))
echo "  on + powered: ticks $BN_T0 -> $BZ_TICKS0 over $BN_DT ticks, energy $BN_E0 -> $BZ_ENERGY" >&2
[ "$BN_DT" -ge 20 ] || fail "only $BN_DT ticks passed; the window is too small to assert"
[ "$BN_DB" = "$BN_DT" ] || fail "on+powered: the burn fell $BN_DB over $BN_DT ticks, expected one a tick"
[ "$BZ_ENERGY" -gt "$BN_E0" ] || fail "on+powered: the store did not rise ($BN_E0 -> $BZ_ENERGY)"
# The widget on the screen is the mode's setter: a press cycles it, the saved mode (read back by
# the command) follows, and a click between the widgets is no button (the differential).
blazeui "$SX" 101 184
[ "$BZUI_RS" = on ] || fail "the menu's redstone widget reads $BZUI_RS before the press, expected on"
ctl click-at $((FI_OX + 163)) $((FI_OY + 52)) >/dev/null || fail "the redstone widget click failed"
ctl wait 6 >/dev/null
set_blazing_mode status
case "$RS_LINE" in *": ignored "*) ;; *) fail "after one press the saved mode reads '$RS_LINE', expected ignored" ;; esac
blazeui "$SX" 101 184
[ "$BZUI_RS" = ignored ] || fail "the menu's redstone widget reads $BZUI_RS after one press, expected ignored"
ctl click-at $((FI_OX + 163)) $((FI_OY + 52)) >/dev/null || fail "the second redstone widget click failed"
ctl wait 6 >/dev/null
set_blazing_mode status
case "$RS_LINE" in *": off "*) ;; *) fail "after two presses the saved mode reads '$RS_LINE', expected off" ;; esac
ctl click-at $((FI_OX + 150)) $((FI_OY + 30)) >/dev/null || fail "the between-widgets click failed"
ctl wait 6 >/dev/null
set_blazing_mode status
case "$RS_LINE" in *": off "*) ;; *) fail "a click between the widgets changed the mode: '$RS_LINE'" ;; esac
echo "  the widget cycled the mode, the command read it back, and a click between widgets changed nothing (the differential)" >&2
set_blazing_mode ignored
ctl command "execute in minecraft:the_end run setblock $((SX - 1)) 101 184 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fi-blazing-gui.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fi-blazing-gui.png" ] || fail "no screenshot at $SHOT_DIR/fi-blazing-gui.png"
echo "  screenshot: $SHOT_DIR/fi-blazing-gui.png ($(stat -c%s "$SHOT_DIR/fi-blazing-gui.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fi-blazing-gui.png" | cut -d' ' -f1))"
ctl close >/dev/null
ctl wait 4 >/dev/null
if [ "$SELFTEST_BLAZINGGUI" = 1 ]; then
    echo "(selftest: must fail) asserting gen0 reads one more than the readout"
    [ "$BZUI_RATE0" = "$(( ${BZ_RFT0%%.*} + 1 ))" ] || fail "selftest: the label reads $BZUI_RATE0 (readout ${BZ_RFT0%%.*}), so asserting $(( ${BZ_RFT0%%.*} + 1 )) fails - the assertion is alive"
fi
}

# --- the blazing generator's rod swap with the mode Off (slice 45) ------
# The machine's `updateSlot` runs on every slot change and on a mode change: a rod in a
# disabled machine keeps the slot but gets no ceiling and no burn, the rate (and so the
# label, `(int) rfPerTick`) decays to 0, and the on edge re-reads the rod.
blazing_rodswap_phases() {
echo "== FN: a rod swapped in while the blazing generator's mode is Off keeps its labels at 0 until the mode is On =="
local RZ=184
local attempt
# The band is FI's, so the player stays in the shared blazing area the next phases fill in
# (a far band left their chunks unloaded). Put the player there first (creative, above the
# floor line) so its chunks are loaded before the fill, then fill the floor and clear the air.
ctl command "gamemode creative" >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run tp @s $((SX + 1)).5 115 $((RZ + 1)).5" >/dev/null
    ctl wait 2 >/dev/null
    ctl command "execute in minecraft:the_end run fill $((SX - 6)) 100 $((RZ - 6)) $((SX + 8)) 100 $((RZ + 6)) minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 "$RZ")" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 "$RZ")" = minecraft:stone ] || fail "no floor under the rod-swap arena"
ctl command "execute in minecraft:the_end run fill $((SX - 6)) 101 $((RZ - 6)) $((SX + 8)) 108 $((RZ + 6)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((SX + 1)).5 101 $((RZ + 1)).5" >/dev/null
ctl wait 20 >/dev/null
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
place_blazing "$SX" 101 "$RZ"
# Hotbar 0: rod A (ceiling 60); hotbar 1: rod B (ceiling 10); hotbar 3 stays empty for the menu.
hold_rod 20000 60000
ctl command "item replace entity @s hotbar.1 with $ROD_ITEM[rftoolspower:blazing_rod_data={steps:64,time:600,quality:10000,duration:20000}] 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 3 >/dev/null
ctl wait 2 >/dev/null
ctl interact "$SX" 101 "$RZ" >/dev/null || fail "the interact on the blazing generator failed"
ctl wait 10 >/dev/null
GUI_SCREEN=$(ctl screen)
echo "$GUI_SCREEN" | jq -e '.screen == "container"' >/dev/null || fail "no container screen opened: $GUI_SCREEN"
echo "$GUI_SCREEN" | jq -e '.title[0].text | startswith("Blazing Generator")' >/dev/null \
    || fail "the opened screen is not the blazing generator's: $(echo "$GUI_SCREEN" | jq -c '.title')"
# Rod A into menu slot 300 in the fresh Ignored mode (enabled): its label climbs from 0.
ctl click-slot 0 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 300 >/dev/null
ctl wait 6 >/dev/null
ROSE=0
for _ in $(seq 1 30); do
    blazeui "$SX" 101 "$RZ"
    [ "$BZUI_RATE0" -gt 0 ] && { ROSE=1; break; }
    ctl wait 10 >/dev/null
done
[ "$ROSE" = 1 ] || fail "rod A's label never rose from 0"
echo "  rod A's label rose to $BZUI_RATE0 before the mode went Off" >&2
# Mode Off beside a redstone block disables the machine: the ceiling is zeroed, the rate decays.
ctl command "execute in minecraft:the_end run setblock $((SX - 1)) 101 $RZ minecraft:redstone_block" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$((SX - 1))" 101 "$RZ")" = minecraft:redstone_block ] || fail "the redstone block did not place beside the rod-swap generator"
set_blaze_rs "$SX" "$RZ" off
DECAYED=0
for _ in $(seq 1 25); do
    blazeui "$SX" 101 "$RZ"
    if [ "$BZUI_RATE0" = 0 ] && [ "$BZUI_RATE1" = 0 ] && [ "$BZUI_RATE2" = 0 ] && [ "$BZUI_RATE3" = 0 ]; then
        DECAYED=1
        break
    fi
    ctl wait 10 >/dev/null
done
[ "$DECAYED" = 1 ] || fail "the labels did not decay to 0 while the mode was Off ($BZUI_RATE0/$BZUI_RATE1/$BZUI_RATE2/$BZUI_RATE3)"
# Rod B into slot 301 while disabled: updateSlot writes 0/0 and leaves the rod, so the four
# labels stay 0 while the slot state still names it.
ctl click-slot 1 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 301 >/dev/null
ctl wait 10 >/dev/null
blazeui "$SX" 101 "$RZ"
[ "$BZUI_RATE0" = 0 ] && [ "$BZUI_RATE1" = 0 ] && [ "$BZUI_RATE2" = 0 ] && [ "$BZUI_RATE3" = 0 ] \
    || fail "a rod swapped in while Off moved a label: $BZUI_RATE0/$BZUI_RATE1/$BZUI_RATE2/$BZUI_RATE3"
blazing "$SX" 101 "$RZ"
expect_bz_rod 1 "$ROD_ITEM"
[ "$BZ_RFTMAX1" = 0 ] && [ "$BZ_TICKS1" = 0 ] \
    || fail "the Off-mode slot kept a ceiling or a burn: rftmax=$BZ_RFTMAX1 ticks=$BZ_TICKS1"
echo "  rod B sits in slot 1 with no ceiling or burn while Off; the four labels read 0" >&2
# Mode On re-runs updateSlot: both rods get their ceilings back and the labels rise.
set_blaze_rs "$SX" "$RZ" on
ROSE=0
for _ in $(seq 1 30); do
    blazeui "$SX" 101 "$RZ"
    [ "$BZUI_RATE0" -gt 0 ] && [ "$BZUI_RATE1" -gt 0 ] && { ROSE=1; break; }
    ctl wait 10 >/dev/null
done
[ "$ROSE" = 1 ] || fail "the labels did not rise after the mode went On ($BZUI_RATE0/$BZUI_RATE1)"
# Both settle on their own ceilings: the labels must be the readout's (int) rft.
SETTLED=0
for _ in $(seq 1 45); do
    blazing "$SX" 101 "$RZ"
    [ "${BZ_RFT0%%.*}" = 60 ] && [ "${BZ_RFT1%%.*}" = 10 ] && { SETTLED=1; break; }
    ctl wait 20 >/dev/null
done
[ "$SETTLED" = 1 ] || fail "the swapped rods did not settle on their ceilings (rft=$BZ_RFT0/$BZ_RFT1)"
blazeui "$SX" 101 "$RZ"
[ "$BZUI_RATE0" = "${BZ_RFT0%%.*}" ] || fail "label gen0 reads $BZUI_RATE0, the readout's (int) rft is ${BZ_RFT0%%.*}"
[ "$BZUI_RATE1" = "${BZ_RFT1%%.*}" ] || fail "label gen1 reads $BZUI_RATE1, the readout's (int) rft is ${BZ_RFT1%%.*}"
echo "  On: the labels rose with the rates ($BZUI_RATE0/$BZUI_RATE1)" >&2
SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fn-blazing-rodswap.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fn-blazing-rodswap.png" ] || fail "no screenshot at $SHOT_DIR/fn-blazing-rodswap.png"
echo "  screenshot: $SHOT_DIR/fn-blazing-rodswap.png ($(stat -c%s "$SHOT_DIR/fn-blazing-rodswap.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fn-blazing-rodswap.png" | cut -d' ' -f1))"
ctl close >/dev/null
ctl wait 4 >/dev/null
if [ "$SELFTEST_BLAZINGRODSWAP" = 1 ]; then
    echo "(selftest: must fail) asserting gen1 reads one more than the readout"
    [ "$BZUI_RATE1" = "$(( ${BZ_RFT1%%.*} + 1 ))" ] || fail "selftest: the label reads $BZUI_RATE1 (readout ${BZ_RFT1%%.*}), so asserting $(( ${BZ_RFT1%%.*} + 1 )) fails - the assertion is alive"
fi
}

# --- the blazing generator's infusable factor (slice 46) ----------------
# `updateSlot` scales a rod's ceiling by `(factor * 0.1f + 1.0f)` from the block's own
# `DefaultInfusable` level, which the item's component applies at placement. Two generators
# side by side hold the same 60,000-quality rod: the infused one's ceiling is 62 (the artifact's
# (int)(60 x 1.05f): f32 1.05 is 1.04999995, so the product is 62.999996 and truncates), the plain
# one's 60, and the infused label climbs to 62.
blazing_infusable_phases() {
echo "== FO: an infused blazing generator reads 62 where a plain one beside it reads 60 =="
local RZ=184
local attempt
ctl command "gamemode creative" >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run tp @s $((SX + 1)).5 115 $((RZ + 1)).5" >/dev/null
    ctl wait 2 >/dev/null
    ctl command "execute in minecraft:the_end run fill $((SX - 6)) 100 $((RZ - 6)) $((SX + 8)) 100 $((RZ + 6)) minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 "$RZ")" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 "$RZ")" = minecraft:stone ] || fail "no floor under the infusable arena"
ctl command "execute in minecraft:the_end run fill $((SX - 6)) 101 $((RZ - 6)) $((SX + 8)) 108 $((RZ + 6)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((SX + 1)).5 101 $((RZ + 1)).5" >/dev/null
ctl wait 20 >/dev/null
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
# The infused generator: the item carries level 128 (factor 0.5) and placement applies it.
place_blazing "$SX" 101 "$RZ" "$BLAZING[rftoolspower:infusable_data={infused:128}]"
# The plain neighbour is the differential: same rod, no component.
place_blazing "$((SX + 4))" 101 "$RZ"
# The same 60,000-quality rod into each (a click puts it in the first free slot).
hold_rod 20000 60000
ctl interact "$SX" 101 "$RZ" >/dev/null || fail "the interact on the infused blazing generator failed"
ctl wait 10 >/dev/null
close_any_screen
hold_rod 20000 60000
ctl interact "$((SX + 4))" 101 "$RZ" >/dev/null || fail "the interact on the plain blazing generator failed"
ctl wait 10 >/dev/null
close_any_screen
blazing "$SX" 101 "$RZ"
local INFUSED_MAX=$BZ_RFTMAX0
[ "$INFUSED_MAX" = 62 ] || fail "the infused generator's ceiling is $INFUSED_MAX, expected (int)(60 x (0.5 x 0.1 + 1)) = 62 (f32 truncation)"
blazing "$((SX + 4))" 101 "$RZ"
[ "$BZ_RFTMAX0" = 60 ] || fail "the plain generator's ceiling is $BZ_RFTMAX0, expected 60 (the differential)"
echo "  ceilings: infused=$INFUSED_MAX plain=60 from the same rod" >&2
# Open the infused machine's panel (an empty hand) so its menu data is live and the frame is its.
ctl select 3 >/dev/null
ctl wait 2 >/dev/null
ctl interact "$SX" 101 "$RZ" >/dev/null || fail "the empty-hand interact on the infused blazing generator failed"
ctl wait 10 >/dev/null
ctl screen | jq -e '.screen == "container"' >/dev/null || fail "no container screen opened: $(ctl screen)"
local ROSE=0
for _ in $(seq 1 80); do
    blazeui "$SX" 101 "$RZ"
    [ "$BZUI_RATE0" = 62 ] && { ROSE=1; break; }
    ctl wait 20 >/dev/null
done
[ "$ROSE" = 1 ] || fail "the infused label did not climb to 62 (reads $BZUI_RATE0)"
echo "  the infused label climbed to $BZUI_RATE0" >&2
SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fo-blazing-infusable.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fo-blazing-infusable.png" ] || fail "no screenshot at $SHOT_DIR/fo-blazing-infusable.png"
echo "  screenshot: $SHOT_DIR/fo-blazing-infusable.png ($(stat -c%s "$SHOT_DIR/fo-blazing-infusable.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fo-blazing-infusable.png" | cut -d' ' -f1))"
ctl close >/dev/null
ctl wait 4 >/dev/null
if [ "$SELFTEST_BLAZINGINFUSABLE" = 1 ]; then
    echo "(selftest: must fail) asserting the infused label reads one more than its ceiling"
    [ "$BZUI_RATE0" = "$(( INFUSED_MAX + 1 ))" ] || fail "selftest: the label reads $BZUI_RATE0 (ceiling $INFUSED_MAX), so asserting $(( INFUSED_MAX + 1 )) fails - the assertion is alive"
fi
}

# `/rftoolspower agitateui X Y Z <nonce>`: the agitator's menu data slots (what its screen
# draws), parsed into AGUI_ENERGY/AGUI_CAPACITY/AGUI_LOCKS/AGUI_RS/AGUI_T.
agitateui() { # agitateui X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower agitateui $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower agitateui reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_agitateui.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the agitateui line did not parse: $line"
    echo "  $line" >&2
}

# `/rftoolspower infuserui X Y Z <nonce>`: the infuser's menu data slots (what its screen
# draws), parsed into INUI_ENERGY/INUI_CAPACITY/INUI_T.
infuserui() { # infuserui X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line
    say "rftoolspower infuserui $1 $2 $3 $NONCE"
    line=$(await_line "nonce=$NONCE")
    [ -n "$line" ] || fail "no fresh /rftoolspower infuserui reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_infuserui.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the infuserui line did not parse: $line"
    echo "  $line" >&2
}

# --- the agitator's infusable factor (slice 47) -------------------------
# `/rftoolspower agitator X Y Z <nonce>` while the tick is frozen: as `agitator`, but its wait is
# a wall-clock sleep (a `ctl wait` never returns with the tick frozen).
agitator_frozen() { # agitator_frozen X Y Z
    NONCE=$(( ${NONCE:-0} + 1 ))
    local line="" tries
    say "rftoolspower agitator $1 $2 $3 $NONCE"
    for tries in $(seq 1 50); do
        line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 "nonce=$NONCE" || true)
        [ -n "$line" ] && break
        sleep 0.2
    done
    [ -n "$line" ] || fail "no fresh frozen /rftoolspower agitator reply for nonce $NONCE: $(ctl messages 8 | jq -c '.chat')"
    eval "$(python3 "$PORT/tools/parse_agitator.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the frozen agitator line did not parse: $line"
    echo "  $line" >&2
}

# An agitator placed from an item carrying `FE` in its store *and* an infusable level: the
# item's `rftoolspower:infusable_data` component is applied at placement, as the blazing
# generator's is.
energised_infused_agitator() { # energised_infused_agitator X Y Z FE INFUSED
    ctl command "give @s $AGITATOR[minecraft:block_entity_data={id:\"rftoolspower:blazing_agitator_block_entity\",energy:$4},rftoolspower:infusable_data={infused:$5}]" >/dev/null
    ctl wait 6 >/dev/null
    place_agitator_kept "$1" "$2" "$3"
}

agitator_infusable_phases() {
echo "== FP: an infused blazing agitator gains 1.05x what a plain one gains from the same rod =="
local RZ=192
local attempt
ctl command "gamemode creative" >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run tp @s $((SX + 1)).5 115 $((RZ + 1)).5" >/dev/null
    ctl wait 2 >/dev/null
    ctl command "execute in minecraft:the_end run fill $((SX - 6)) 100 $((RZ - 6)) $((SX + 8)) 100 $((RZ + 6)) minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$SX" 100 "$RZ")" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$SX" 100 "$RZ")" = minecraft:stone ] || fail "no floor under the agitator-infusable arena"
ctl command "execute in minecraft:the_end run fill $((SX - 6)) 101 $((RZ - 6)) $((SX + 8)) 108 $((RZ + 6)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((SX + 1)).5 101 $((RZ + 1)).5" >/dev/null
ctl wait 20 >/dev/null
ctl command "gamemode survival" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 6 >/dev/null
energised_infused_agitator "$SX" 101 "$RZ" 40000 128
energised_agitator "$((SX + 4))" 101 "$RZ" 40000
[ "$(block_name "$SX" 101 "$RZ")" = "$AGITATOR" ] || fail "the infused agitator did not place"
[ "$(block_name "$((SX + 4))" 101 "$RZ")" = "$AGITATOR" ] || fail "the plain agitator did not place"
# The same 60,000-quality rod into each box (the first input slot).
hold_rod 20000 60000
click_agitator "$SX" 101 "$RZ"
hold_rod 20000 60000
click_agitator "$((SX + 4))" 101 "$RZ"
# One frozen window: every stepped tick runs on both machines, so the two gains are comparable.
ctl command "tick freeze" >/dev/null
sleep 1
agitator_frozen "$SX" 101 "$RZ"
local I_T0=$AG_T I_Q0=$AG_QUALITY0
agitator_frozen "$((SX + 4))" 101 "$RZ"
local P_T0=$AG_T P_Q0=$AG_QUALITY0
local STEPS=${AGITATOR_INFUSABLE_STEPS:-60}
# `tick step` returns once the command is queued: the step runs at 20 TPS, so wait it out
# (60 ticks = 3 s) before reading the final tick.
ctl command "tick step $STEPS" >/dev/null
sleep 5
agitator_frozen "$SX" 101 "$RZ"
local I_T1=$AG_T I_Q1=$AG_QUALITY0
agitator_frozen "$((SX + 4))" 101 "$RZ"
local P_T1=$AG_T P_Q1=$AG_QUALITY0
ctl command "tick unfreeze" >/dev/null
sleep 0.5
local I_DT=$((I_T1 - I_T0)) P_DT=$((P_T1 - P_T0))
[ "$I_DT" = "$P_DT" ] || fail "the two agitators stepped $I_DT and $P_DT ticks; the window must be the same"
[ "$I_DT" = "$STEPS" ] || fail "the window stepped $I_DT ticks, expected the $STEPS asked for"
local I_GAIN P_GAIN GAIN_RATIO VERDICT
read -r I_GAIN P_GAIN GAIN_RATIO <<< "$(python3 - "$I_Q0" "$I_Q1" "$P_Q0" "$P_Q1" <<'PY'
import sys
i0, i1, p0, p1 = (float(v) for v in sys.argv[1:5])
gi, gp = i1 - i0, p1 - p0
print(f"{gi:.6f} {gp:.6f} {gi / gp if gp else float('nan'):.6f}")
PY
)"
echo "  gains over $I_DT frozen ticks: infused $I_GAIN, plain $P_GAIN, ratio $GAIN_RATIO (the f32 accumulation at 60,000 quantises 1.05 to 1.048387)" >&2
VERDICT=$(python3 - "$P_GAIN" "$GAIN_RATIO" "$SELFTEST_AGITATORINFUSABLE" <<'PY'
import sys
plain, ratio, selftest = float(sys.argv[1]), float(sys.argv[2]), sys.argv[3] == "1"
want = 1.0 if selftest else 1.05
print("ok" if plain > 0 and abs(ratio - want) <= 0.01 else f"bad want={want}")
PY
)
if [ "$SELFTEST_AGITATORINFUSABLE" = 1 ]; then
    echo "(selftest: must fail) asserting the infused rod gains the same as the plain one"
    [ "$VERDICT" = ok ] || fail "selftest: the infused gain is ${GAIN_RATIO}x the plain one (infused $I_GAIN vs plain $P_GAIN), so asserting 1.0x fails - the assertion is alive"
else
    [ "$VERDICT" = ok ] || fail "the infused gain is ${GAIN_RATIO}x the plain one (infused $I_GAIN vs plain $P_GAIN), expected 1.05x ($VERDICT)"
fi
# The infused machine's panel is the frame: an empty hand opens it.
ctl select 3 >/dev/null
ctl wait 2 >/dev/null
for attempt in 1 2 3; do
    ctl look-at "$SX.5" 101.25 "$RZ.5" >/dev/null || fail "cannot aim at the agitator at $SX,101,$RZ"
    ctl interact "$SX" 101 "$RZ" up >/dev/null 2>&1 || true
    ctl wait 10 >/dev/null
    [ "$(ctl screen | jq -r '.screen')" = container ] && break
    ctl wait 20 >/dev/null
done
[ "$(ctl screen | jq -r '.screen')" = container ] || fail "the infused agitator's menu did not open"
SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fp-agitator-infusable.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fp-agitator-infusable.png" ] || fail "no screenshot at $SHOT_DIR/fp-agitator-infusable.png"
echo "  screenshot: $SHOT_DIR/fp-agitator-infusable.png ($(stat -c%s "$SHOT_DIR/fp-agitator-infusable.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fp-agitator-infusable.png" | cut -d' ' -f1))"
ctl close >/dev/null
ctl wait 4 >/dev/null
}

# --- the blazing agitator's GUI (slice 39) -------------------------------
agitator_gui_phases() {
echo "== FJ: the blazing agitator's GUI opens with its eighteen slots, its energy bar, its nine lock toggles and its redstone widget =="
GJX=$SX; GJZ=176
local attempt
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((GJX - 6)) 100 170 $((GJX + 8)) 100 182 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$GJX" 100 "$GJZ")" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$GJX" 100 "$GJZ")" = minecraft:stone ] || fail "no floor under the agitator's GUI arena"
ctl command "execute in minecraft:the_end run fill $((GJX - 6)) 101 170 $((GJX + 8)) 108 182 minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((GJX + 1)).5 101 $GJZ.5" >/dev/null
ctl wait 20 >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
energised_agitator "$GJX" 101 "$GJZ" 40000
# The rod waits in hotbar 0 while an empty hand opens the menu (upstream's useWithoutItem); the
# slab's upper face is the aim. Selecting a hotbar slot while a menu is open is not done: the
# rod is given first, then the empty hotbar slot 2 is selected.
hold_rod 600
ctl command "item replace entity @s hotbar.1 with minecraft:air" >/dev/null
ctl wait 2 >/dev/null
ctl select 2 >/dev/null
ctl wait 2 >/dev/null
# The empty-hand use is retried: a run once read `screen=playing` right after the interaction
# (the click had been delivered, the menu had not), and a retry costs a second where a whole
# hosted run costs an hour. An interact while a menu is already open is tolerated.
for attempt in 1 2 3; do
    ctl look-at "$GJX.5" 101.25 "$GJZ.5" >/dev/null || fail "cannot aim at the agitator at $GJX,101,$GJZ"
    ctl interact "$GJX" 101 "$GJZ" up >/dev/null 2>&1 || true
    ctl wait 10 >/dev/null
    GUI_SCREEN=$(ctl screen)
    [ "$(echo "$GUI_SCREEN" | jq -r '.screen')" = container ] && break
    echo "  the agitator's menu did not open on attempt $attempt ($GUI_SCREEN); retrying" >&2
    ctl wait 20 >/dev/null
done
echo "$GUI_SCREEN" | jq -e '.screen == "container"' >/dev/null || fail "no container screen opened: $GUI_SCREEN"
echo "$GUI_SCREEN" | jq -e '.title[0].text | startswith("Blazing Agitator")' >/dev/null \
    || fail "the opened screen is not the agitator's: $(echo "$GUI_SCREEN" | jq -c '.title')"
FJ_SLOTS=$(echo "$GUI_SCREEN" | jq '[.slots[]? | select(.slot >= 300 and .slot <= 317)] | length')
[ "$FJ_SLOTS" = 18 ] || fail "the agitator menu shows $FJ_SLOTS of its eighteen slots: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot >= 300)]')"
echo "  the screen opened with slots 300-317 and $(echo "$GUI_SCREEN" | jq '.slots | length') slots in all" >&2
FJ_UI=$(ctl ui)
FJ_RECT=$(jq -c '[.widgets[] | select(.id == "slot-9") | .bounds][0]' <<<"$FJ_UI")
[ "$FJ_RECT" != null ] || { echo "$FJ_UI" >&2; fail "the agitator screen has no slot-9 widget"; }
FJ_OX=$(jq -r '.[0] - 10 | floor' <<<"$FJ_RECT")
FJ_OY=$(jq -r '.[1] - 70 | floor' <<<"$FJ_RECT")
echo "  screen origin $FJ_OX,$FJ_OY" >&2

# The nine lock toggles: lock00 (at 88,34) toggles box slot 0, and the readout and the menu's
# data slots agree because both read the same saved locks.
agitator "$GJX" 101 "$GJZ"
expect_ag_lock 0 0
agitateui "$GJX" 101 "$GJZ"
[ "$AGUI_LOCKS" = 000000000 ] || fail "the menu's locks read $AGUI_LOCKS before any press"
ctl click-at $((FJ_OX + 88)) $((FJ_OY + 34)) >/dev/null || fail "the lock00 click failed"
ctl wait 6 >/dev/null
agitator "$GJX" 101 "$GJZ"
expect_ag_lock 0 1
agitateui "$GJX" 101 "$GJZ"
[ "$AGUI_LOCKS" = 100000000 ] || fail "the menu's locks read $AGUI_LOCKS after pressing lock00, expected 100000000"
echo "  a press on lock00 set lock 0: the readout and the menu data agree" >&2
ctl click-at $((FJ_OX + 88)) $((FJ_OY + 34)) >/dev/null || fail "the second lock00 click failed"
ctl wait 6 >/dev/null
agitator "$GJX" 101 "$GJZ"
expect_ag_lock 0 0
# The differential: a click between two toggles is no button and changes nothing.
ctl click-at $((FJ_OX + 93)) $((FJ_OY + 34)) >/dev/null || fail "the between-toggles click failed"
ctl wait 6 >/dev/null
agitator "$GJX" 101 "$GJZ"
expect_ag_lock 0 0
agitateui "$GJX" 101 "$GJZ"
[ "$AGUI_LOCKS" = 000000000 ] || fail "a click between the toggles changed the locks: $AGUI_LOCKS"
echo "  a press between two toggles changed nothing (the differential)" >&2

# The redstone widget (at 14,52) cycles Ignored -> Off -> On, and the mode gates the tick: a
# redstone block beside a powered agitator in Off freezes the store, in On it spends 10 a tick.
ctl command "execute in minecraft:the_end run setblock $((GJX - 1)) 101 $GJZ minecraft:redstone_block" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$((GJX - 1))" 101 "$GJZ")" = minecraft:redstone_block ] || fail "the redstone block did not place"
agitateui "$GJX" 101 "$GJZ"
[ "$AGUI_RS" = ignored ] || fail "the agitator's redstone mode is $AGUI_RS, expected ignored"
ctl click-at $((FJ_OX + 14)) $((FJ_OY + 52)) >/dev/null || fail "the redstone widget click failed"
ctl wait 6 >/dev/null
agitateui "$GJX" 101 "$GJZ"
[ "$AGUI_RS" = off ] || fail "the redstone widget reads $AGUI_RS after one press, expected off"
agitator "$GJX" 101 "$GJZ"
O_E0=$AG_ENERGY; O_T0=$AG_T
ctl wait 30 >/dev/null
agitator "$GJX" 101 "$GJZ"
[ "$AG_ENERGY" = "$O_E0" ] || fail "an Off-mode agitator beside a redstone block spent FE: $O_E0 -> $AG_ENERGY"
echo "  Off + powered: the store held $O_E0 FE over $((AG_T - O_T0)) ticks" >&2
ctl click-at $((FJ_OX + 14)) $((FJ_OY + 52)) >/dev/null || fail "the second redstone widget click failed"
ctl wait 6 >/dev/null
agitateui "$GJX" 101 "$GJZ"
[ "$AGUI_RS" = on ] || fail "the redstone widget reads $AGUI_RS after two presses, expected on"
agitator "$GJX" 101 "$GJZ"
N_E0=$AG_ENERGY; N_T0=$AG_T
ctl wait 30 >/dev/null
agitator "$GJX" 101 "$GJZ"
N_DT=$((AG_T - N_T0)); N_DE=$((N_E0 - AG_ENERGY))
[ "$N_DT" -ge 20 ] || fail "only $N_DT ticks passed; the window is too small to assert"
[ "$N_DE" = $((10 * N_DT)) ] || fail "an On-mode powered agitator spent $N_DE over $N_DT ticks, expected $((10 * N_DT))"
echo "  On + powered: the store fell $N_DE over $N_DT ticks (10 a tick)" >&2
ctl click-at $((FJ_OX + 14)) $((FJ_OY + 52)) >/dev/null || fail "the third redstone widget click failed"
ctl wait 6 >/dev/null
agitateui "$GJX" 101 "$GJZ"
[ "$AGUI_RS" = ignored ] || fail "the redstone widget reads $AGUI_RS after three presses, expected ignored"
ctl command "execute in minecraft:the_end run setblock $((GJX - 1)) 101 $GJZ minecraft:air" >/dev/null
ctl wait 4 >/dev/null

# The menu's own rod rule: a rod goes into slot 300, a stone is refused by slot 301.
ctl click-slot 0 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 300 >/dev/null
ctl wait 6 >/dev/null
GUI_SCREEN=$(ctl screen)
[ "$(echo "$GUI_SCREEN" | jq -r '[.slots[]? | select(.slot == 300) | .item] | first // "empty"')" = "$ROD_ITEM" ] \
    || fail "the rod did not land in menu slot 300: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot == 300)]')"
echo "  a rod went into the menu's slot 300" >&2
ctl command "item replace entity @s hotbar.3 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 301 >/dev/null
ctl wait 4 >/dev/null
GUI_SCREEN=$(ctl screen)
[ "$(echo "$GUI_SCREEN" | jq -r '[.slots[]? | select(.slot == 301) | .item] | first // "empty"')" = "empty" ] \
    || fail "a stone went into rod slot 1: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot == 301)]')"
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
echo "  a stone is refused: rod slot 1 stayed empty" >&2

# The energy bar's data are the store in 32-FE units (the wire's short): the two readouts
# sandwich it, so a bar that did not follow the store falls outside.
agitateui "$GJX" 101 "$GJZ"
U0=$AGUI_ENERGY
agitator "$GJX" 101 "$GJZ"
EA=$AG_ENERGY
ctl wait 20 >/dev/null
agitateui "$GJX" 101 "$GJZ"
U1=$AGUI_ENERGY
agitator "$GJX" 101 "$GJZ"
EB=$AG_ENERGY
echo "  the bar: $U0 -> $U1 while the store: $EA -> $EB" >&2
[ "$U1" -lt "$U0" ] || fail "the bar did not follow the falling store: $U0 -> $U1"
[ $(( U1 % 32 )) = 0 ] || fail "the bar slot is not in 32-FE units: $U1"
[ "$U1" -le "$EA" ] || fail "the bar reads $U1, above the earlier store $EA"
[ "$U1" -ge $(( EB / 32 * 32 )) ] || fail "the bar reads $U1, below the later store $EB"

SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fj-agitator-gui.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fj-agitator-gui.png" ] || fail "no screenshot at $SHOT_DIR/fj-agitator-gui.png"
echo "  screenshot: $SHOT_DIR/fj-agitator-gui.png ($(stat -c%s "$SHOT_DIR/fj-agitator-gui.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fj-agitator-gui.png" | cut -d' ' -f1))"
ctl close >/dev/null
ctl wait 4 >/dev/null
if [ "$SELFTEST_AGITATORGUI" = 1 ]; then
    echo "(selftest: must fail) asserting lock00 is 1 after it was pressed off"
    [ "${AGUI_LOCKS:0:1}" = 1 ] || fail "selftest: lock00 reads ${AGUI_LOCKS:0:1} (artefact: pressed off, locks=$AGUI_LOCKS), so asserting 1 fails - the assertion is alive"
fi
}

# --- the blazing infuser's GUI (slice 40) --------------------------------
infuser_gui_phases() {
echo "== FK: the blazing infuser's GUI opens with its three slots, its energy bar and the rod/catalyst slot rules =="
GJX=$SX; GJZ=190
local attempt
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((GJX - 6)) 100 184 $((GJX + 8)) 100 196 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$GJX" 100 "$GJZ")" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$GJX" 100 "$GJZ")" = minecraft:stone ] || fail "no floor under the infuser's GUI arena"
ctl command "execute in minecraft:the_end run fill $((GJX - 6)) 101 184 $((GJX + 8)) 108 196 minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((GJX + 1)).5 101 $GJZ.5" >/dev/null
ctl wait 20 >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
energised_infuser "$GJX" 101 "$GJZ" 40000
# The rod waits in hotbar 0 while an empty hand opens the menu (upstream's useWithoutItem).
hold_rod 20
ctl command "item replace entity @s hotbar.1 with minecraft:air" >/dev/null
ctl wait 2 >/dev/null
ctl select 2 >/dev/null
ctl wait 2 >/dev/null
# Retried for the reason FJ's is: the menu-open packet can lag the interaction.
for attempt in 1 2 3; do
    ctl look-at "$GJX.5" 101.5 "$GJZ.5" >/dev/null || fail "cannot aim at the infuser at $GJX,101,$GJZ"
    ctl interact "$GJX" 101 "$GJZ" >/dev/null 2>&1 || true
    ctl wait 10 >/dev/null
    GUI_SCREEN=$(ctl screen)
    [ "$(echo "$GUI_SCREEN" | jq -r '.screen')" = container ] && break
    echo "  the infuser's menu did not open on attempt $attempt ($GUI_SCREEN); retrying" >&2
    ctl wait 20 >/dev/null
done
echo "$GUI_SCREEN" | jq -e '.screen == "container"' >/dev/null || fail "no container screen opened: $GUI_SCREEN"
echo "$GUI_SCREEN" | jq -e '.title[0].text | startswith("Blazing Infuser")' >/dev/null \
    || fail "the opened screen is not the infuser's: $(echo "$GUI_SCREEN" | jq -c '.title')"
FK_SLOTS=$(echo "$GUI_SCREEN" | jq '[.slots[]? | select(.slot >= 300 and .slot <= 302)] | length')
[ "$FK_SLOTS" = 3 ] || fail "the infuser menu shows $FK_SLOTS of its three slots: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot >= 300)]')"
FK_PLAYER=$(echo "$GUI_SCREEN" | jq '[.slots[]? | select(.slot < 300)] | length')
[ "$FK_PLAYER" = 36 ] || fail "the infuser menu shows $FK_PLAYER player slots, expected 36"
echo "  the screen opened with slots 300-302 and $(echo "$GUI_SCREEN" | jq '.slots | length') slots in all" >&2
FK_UI=$(ctl ui)
FK_RECT=$(jq -c '[.widgets[] | select(.id == "slot-9") | .bounds][0]' <<<"$FK_UI")
[ "$FK_RECT" != null ] || { echo "$FK_UI" >&2; fail "the infuser screen has no slot-9 widget"; }
FK_OX=$(jq -r '.[0] - 10 | floor' <<<"$FK_RECT")
FK_OY=$(jq -r '.[1] - 70 | floor' <<<"$FK_RECT")
echo "  screen origin $FK_OX,$FK_OY" >&2

# A stone is refused by all three slots: the rod input, the take-only output and the catalyst.
ctl command "item replace entity @s hotbar.3 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
for slot in 300 301 302; do
    ctl click-slot "$slot" >/dev/null
    ctl wait 4 >/dev/null
done
GUI_SCREEN=$(ctl screen)
for slot in 300 301 302; do
    [ "$(echo "$GUI_SCREEN" | jq -r "[.slots[]? | select(.slot == $slot) | .item] | first // \"empty\"")" = "empty" ] \
        || fail "a stone went into menu slot $slot: $(echo "$GUI_SCREEN" | jq -c "[.slots[]? | select(.slot == $slot)]")"
done
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
echo "  a stone is refused by the rod slot, the output and the catalyst (nothing accepts it)" >&2

# The input rod: a fresh 60,000-quality rod clicked through menu slot 300.
ctl click-slot 0 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 300 >/dev/null
ctl wait 6 >/dev/null
GUI_SCREEN=$(ctl screen)
[ "$(echo "$GUI_SCREEN" | jq -r '[.slots[]? | select(.slot == 300) | .item] | first // "empty"')" = "$ROD_ITEM" ] \
    || fail "the rod did not land in menu slot 300: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot == 300)]')"
# One nether star through the catalyst slot: exactly one run can happen.
ctl command "item replace entity @s hotbar.3 with minecraft:nether_star 1" >/dev/null
ctl wait 4 >/dev/null
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 302 >/dev/null
ctl wait 30 >/dev/null
infuser "$GJX" 101 "$GJZ"
expect_in_steps 63
expect_in_quality 61125.000000
expect_in_duration 20.375000
expect_in_catalyst empty
echo "  one star, one run through the menu: steps 64 -> $IN_STEPS, quality 60,000 -> $IN_QUALITY" >&2

# The bar's data are the store in 32-FE units (the wire's short): a catalyst stack keeps the
# machine running so the two `infuser` readouts sandwich the bar while the store falls.
ctl command "item replace entity @s hotbar.3 with minecraft:nether_star 32" >/dev/null
ctl wait 4 >/dev/null
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 302 >/dev/null
ctl wait 4 >/dev/null
infuserui "$GJX" 101 "$GJZ"
FK_U0=$INUI_ENERGY
infuser "$GJX" 101 "$GJZ"
FK_EA=$IN_ENERGY
ctl wait 120 >/dev/null
infuserui "$GJX" 101 "$GJZ"
FK_U1=$INUI_ENERGY
infuser "$GJX" 101 "$GJZ"
FK_EB=$IN_ENERGY
echo "  the bar: $FK_U0 -> $FK_U1 while the store: $FK_EA -> $FK_EB" >&2
[ "$FK_U1" -lt "$FK_U0" ] || fail "the bar did not follow the falling store: $FK_U0 -> $FK_U1"
[ $(( FK_U1 % 32 )) = 0 ] || fail "the bar slot is not in 32-FE units: $FK_U1"
[ "$FK_U1" -le "$FK_EA" ] || fail "the bar reads $FK_U1, above the earlier store $FK_EA"
[ "$FK_U1" -ge $(( FK_EB / 32 * 32 )) ] || fail "the bar reads $FK_U1, below the later store $FK_EB"

SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fk-infuser-gui.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fk-infuser-gui.png" ] || fail "no screenshot at $SHOT_DIR/fk-infuser-gui.png"
echo "  screenshot: $SHOT_DIR/fk-infuser-gui.png ($(stat -c%s "$SHOT_DIR/fk-infuser-gui.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fk-infuser-gui.png" | cut -d' ' -f1))"
ctl close >/dev/null
ctl wait 4 >/dev/null
if [ "$SELFTEST_INFUSERGUI" = 1 ]; then
    echo "(selftest: must fail) asserting the bar rose after the store fell"
    [ "$FK_U1" -ge "$FK_U0" ] || fail "selftest: the bar reads $FK_U1 after $FK_U0 (artefact: the store fell), so asserting it rose fails - the assertion is alive"
fi
}

endergenic_gui_phases() {
echo "== FL: the endergenic's GUI opens with its energy bar and the four 5-second statistics =="
EJX=$SX; EJZ=300
local attempt
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((EJX - 6)) 100 296 $((EJX + 8)) 100 308 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$EJX" 100 "$EJZ")" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$EJX" 100 "$EJZ")" = minecraft:stone ] || fail "no floor under the endergenic's GUI arena"
ctl command "execute in minecraft:the_end run fill $((EJX - 6)) 101 296 $((EJX + 8)) 108 308 minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((EJX + 1)).5 101 $((EJZ + 6)).5" >/dev/null
ctl wait 20 >/dev/null
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
# A (the source) at EJX,EJZ, the injector beside it, B (the destination) three south: a 2-tick link.
give_injector
place_injector "$((EJX + 1))" 101 "$EJZ" east
give_ender
place_held "$EJX" 101 "$EJZ" "$ENDER"
give_ender
place_held "$EJX" 101 $((EJZ + 3)) "$ENDER"
link "$EJX" 101 "$EJZ" "$EJX" 101 $((EJZ + 3))
# Wait until B's 5-second window has just started, so the whole shot (the gain, the failed hold
# and the drop) lands inside one window: a split would put the four lines in two.
for attempt in 1 2 3 4 5 6 7 8 9 10; do
    ender_state "$EJX" 101 $((EJZ + 3))
    [ "$WIN_TICKS" -ge 80 ] && break
    ctl wait 10 >/dev/null
done
[ "$WIN_TICKS" -ge 80 ] || fail "B's statistics window never came round (win_ticks=$WIN_TICKS)"
pearl_into_injector "$((EJX + 1))" 101 "$EJZ"
pulse_fill $EJX 102 "$EJZ" $((EJX + 1)) 102 $((EJZ + 3))
for attempt in 1 2 3 4 5 6 7 8 9 10 11 12; do
    ctl wait 20 >/dev/null
    ender_state "$EJX" 101 $((EJZ + 3))
    [ "$LOST5" = 1 ] && break
done
[ "$LOST5" = 1 ] || fail "the destination's Lost line never showed the one pearl it lost (lost=$LOST5)"
FL_B_GAINED=$GAINED; FL_B_ARRIVED=$ARRIVED; FL_B_DROPPED=$DROPPED; FL_B_ENERGY=$ENERGY
FL_CMD_RFPT=$RFPT; FL_CMD_LOST=$LOST5; FL_CMD_LAUNCHED=$LAUNCHED5; FL_CMD_CHANCES=$CHANCES5
[ "$FL_B_GAINED" -gt 0 ] || fail "the destination gained nothing: the shot did not land in the window"
[ "$FL_B_ARRIVED" -ge 1 ] && [ "$FL_B_ARRIVED" -le 15 ] \
    || fail "the pearl arrived at mode $FL_B_ARRIVED, outside the 1..15 window"
[ "$FL_B_DROPPED" = 1 ] || fail "the destination dropped $FL_B_DROPPED pearls, expected the one it could not hold"
# The source's own window: it closed with the destination's (same shot), so its launched line is
# read while the window that carries it is still the last one. The destination's GUI is the
# screen proof; the source is read through its command reply (a second menu open would be
# another window-length of delay against the same 101-tick snapshot).
ender_state "$EJX" 101 "$EJZ"
[ "$LAUNCHED5" = 1 ] || fail "the source's Launched line is $LAUNCHED5, expected the one pearl it fired"
[ "$CHANCES5" = 1 ] || fail "the source's Chances line is $CHANCES5, expected the one charge it started"
open_endergenic_gui "$EJX" 101 $((EJZ + 3))
endergenicui "$EJX" 101 $((EJZ + 3))
[ "$EUI_RFPT" = "$FL_CMD_RFPT" ] || fail "the Gain line reads $EUI_RFPT but the generator's window says $FL_CMD_RFPT"
[ "$EUI_LOST" = "$FL_CMD_LOST" ] || fail "the Lost line reads $EUI_LOST but the generator's window says $FL_CMD_LOST"
[ "$EUI_LAUNCHED" = "$FL_CMD_LAUNCHED" ] || fail "the Launched line reads $EUI_LAUNCHED but the generator's window says $FL_CMD_LAUNCHED"
[ "$EUI_CHANCES" = "$FL_CMD_CHANCES" ] || fail "the Chances line reads $EUI_CHANCES but the generator's window says $FL_CMD_CHANCES"
[ "$EUI_LOST" = 1 ] || fail "the Lost line reads $EUI_LOST, expected the one pearl the destination could not hold"
[ "$EUI_CHANCES" = 1 ] || fail "the Chances line reads $EUI_CHANCES, expected the one charging start"
[ "$EUI_LAUNCHED" = 0 ] || fail "the destination's Launched line reads $EUI_LAUNCHED, expected 0"
[ "$EUI_ENERGY" = "$(( FL_B_ENERGY / 160 * 160 ))" ] || fail "the bar reads $EUI_ENERGY, not the store $FL_B_ENERGY in its 160-FE units"
[ "$EUI_CAPACITY" = 5000000 ] || fail "the bar's capacity is $EUI_CAPACITY, expected the whole 5,000,000 buffer"
FL_B_UI_LOST=$EUI_LOST
# The frame is taken now, while the four lines still show the window the assertions read (the
# window rolls every 101 ticks; a later capture would show the next one's zeroes).
SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fl-endergenic-gui.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fl-endergenic-gui.png" ] || fail "no screenshot at $SHOT_DIR/fl-endergenic-gui.png"
echo "  screenshot: $SHOT_DIR/fl-endergenic-gui.png ($(stat -c%s "$SHOT_DIR/fl-endergenic-gui.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fl-endergenic-gui.png" | cut -d' ' -f1))"
# The differential: a click on a statistics line is no widget, so nothing changes - while the
# carrier click below does change its slot on the same screen. The window is waited to be fresh
# first: it rolls every 101 ticks, and a rollover between the two reads is not the click's doing.
for attempt in 1 2 3 4 5 6 7 8 9 10; do
    ender_state "$EJX" 101 $((EJZ + 3))
    [ "$WIN_TICKS" -ge 60 ] && break
    ctl wait 10 >/dev/null
done
[ "$WIN_TICKS" -ge 60 ] || fail "B's statistics window never came round before the differential"
endergenicui "$EJX" 101 $((EJZ + 3))
FL_DIFF_UI="$EUI_RFPT/$EUI_LOST/$EUI_LAUNCHED/$EUI_CHANCES"
ender_state "$EJX" 101 $((EJZ + 3))
FL_DIFF_CMD="$RFPT/$LOST5/$LAUNCHED5/$CHANCES5/$GAINED/$SPENT/$FIRED/$DROPPED/$ENERGY"
ctl click-at $((FL_OX + 80)) $((FL_OY + 45)) >/dev/null || fail "the click on the Lost line failed"
ctl wait 6 >/dev/null
ender_state "$EJX" 101 $((EJZ + 3))
[ "$RFPT/$LOST5/$LAUNCHED5/$CHANCES5/$GAINED/$SPENT/$FIRED/$DROPPED/$ENERGY" = "$FL_DIFF_CMD" ] \
    || fail "the click on a statistics line changed the generator from $FL_DIFF_CMD to $RFPT/$LOST5/$LAUNCHED5/$CHANCES5/$GAINED/$SPENT/$FIRED/$DROPPED/$ENERGY"
endergenicui "$EJX" 101 $((EJZ + 3))
[ "$EUI_RFPT/$EUI_LOST/$EUI_LAUNCHED/$EUI_CHANCES" = "$FL_DIFF_UI" ] \
    || fail "the click on a statistics line changed the GUI from $FL_DIFF_UI to $EUI_RFPT/$EUI_LOST/$EUI_LAUNCHED/$EUI_CHANCES"
echo "  a click on the Lost line changed nothing (the differential); the carrier click below changes its slot"
# The menu's one slot: a stone is refused, an infusion carrier is accepted.
ctl command "item replace entity @s hotbar.3 with $STONE 1" >/dev/null
ctl wait 4 >/dev/null
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 300 >/dev/null
ctl wait 4 >/dev/null
GUI_SCREEN=$(ctl screen)
[ "$(echo "$GUI_SCREEN" | jq -r '[.slots[]? | select(.slot == 300) | .item] | first // "empty"')" = "empty" ] \
    || fail "a stone went into the carrier slot: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot == 300)]')"
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
ctl command "item replace entity @s hotbar.3 with $CORE[rftoolspower:infusable_data={infused:128}] 1" >/dev/null
ctl wait 4 >/dev/null
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 300 >/dev/null
ctl wait 6 >/dev/null
GUI_SCREEN=$(ctl screen)
[ "$(echo "$GUI_SCREEN" | jq -r '[.slots[]? | select(.slot == 300) | .item] | first // "empty"')" = "$CORE" ] \
    || fail "the carrier did not go into menu slot 300: $(echo "$GUI_SCREEN" | jq -c '[.slots[]? | select(.slot == 300)]')"
echo "  a stone is refused by the carrier slot; an infusion carrier goes in"

ctl close >/dev/null
ctl wait 4 >/dev/null
if [ "$SELFTEST_ENDERGENICGUI" = 1 ]; then
    echo "(selftest: must fail) asserting the Lost line stayed 0 after the lost pearl"
    [ "$FL_B_UI_LOST" = 0 ] || fail "selftest: the Lost line reads $FL_B_UI_LOST (artefact: 1), so asserting 0 fails - the assertion is alive"
fi
}

wait_slot() { # wait_slot SLOT ITEM -> wait until the open screen's slot shows ITEM (client copy)
    local slot=$1 want=$2 attempt got
    for attempt in 1 2 3 4 5 6 7 8 9 10; do
        got=$(ctl screen | jq -r --argjson s "$slot" '[.slots[]? | select(.slot == $s) | .item] | first // "empty"')
        [ "$got" = "$want" ] && return 0
        ctl wait 4 >/dev/null
    done
    return 1
}

injector_gui_phases() {
echo "== FM: the pearl injector's GUI opens with its eighteen pearl slots =="
FWX=$SX; FWZ=340
local attempt
# The arena's chunks must be loaded before a fill can touch them: a single-family selftest leg
# starts at spawn, far from z=340, and an unloaded fill silently changes nothing. Stand in the
# band first, high up, so the floor is filled under the player and the player is put down on it.
ctl command "execute in minecraft:the_end run tp @s $((FWX + 1)).5 140 $((FWZ + 6)).5" >/dev/null
ctl wait 10 >/dev/null
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run fill $((FWX - 6)) 100 336 $((FWX + 8)) 100 348 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    [ "$(block_name "$FWX" 100 "$FWZ")" = minecraft:stone ] && break
    ctl wait 40 >/dev/null
done
[ "$(block_name "$FWX" 100 "$FWZ")" = minecraft:stone ] || fail "no floor under the injector's GUI arena"
ctl command "execute in minecraft:the_end run fill $((FWX - 6)) 101 336 $((FWX + 8)) 108 348 minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((FWX + 1)).5 101 $((FWZ + 6)).5" >/dev/null
ctl wait 20 >/dev/null
ctl command "gamemode creative" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
give_injector
place_injector "$FWX" 101 "$FWZ" east
give_ender
place_held "$((FWX - 1))" 101 "$FWZ" "$ENDER"
open_injector_gui "$FWX" 101 "$FWZ"
# One ender pearl clicked through the menu into the first pearl slot: the screen shows it there
# and `/rftoolspower injector` counts it. The screen's own copy is waited for before each click
# (the client copy can lag a server-side item change, and the click reads exactly that copy).
ctl command "item replace entity @s hotbar.3 with minecraft:ender_pearl 1" >/dev/null
wait_slot 3 minecraft:ender_pearl || fail "the pearl never showed in hotbar slot 3: $(ctl screen | jq -c '[.slots[]? | select(.slot <= 8)]')"
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 300 >/dev/null
FM_SLOT_PEARL=empty
for attempt in 1 2 3 4 5 6 7 8 9 10; do
    FM_SLOT_PEARL=$(ctl screen | jq -r '[.slots[]? | select(.slot == 300) | .item] | first // "empty"')
    [ "$FM_SLOT_PEARL" = minecraft:ender_pearl ] && break
    ctl wait 4 >/dev/null
done
[ "$FM_SLOT_PEARL" = minecraft:ender_pearl ] \
    || fail "the pearl click left slot 300 '$FM_SLOT_PEARL': $(ctl screen | jq -c '[.slots[]? | select(.slot >= 300 and .item != null)]')"
injector_state "$FWX" 101 "$FWZ"
[ "$PEARLS" = 1 ] || fail "the injector reads $PEARLS pearls after one went into its menu"
echo "  a pearl clicked into menu slot 300: the screen shows it and the injector reads 1"
# The differential: a stone is refused by the pearl slot's menu rule (slot 301 stays empty and
# the stone comes back to the hand).
ctl command "item replace entity @s hotbar.3 with $STONE 1" >/dev/null
wait_slot 3 "$STONE" || fail "the stone never showed in hotbar slot 3"
ctl click-slot 3 >/dev/null
ctl wait 2 >/dev/null
ctl click-slot 301 >/dev/null
ctl wait 4 >/dev/null
[ "$(ctl screen | jq -r '[.slots[]? | select(.slot == 301) | .item] | first // "empty"')" = empty ] \
    || fail "a stone went into a pearl slot: $(ctl screen | jq -c '[.slots[]? | select(.slot >= 300 and .item != null)]')"
ctl click-slot 3 >/dev/null
wait_slot 3 "$STONE" || fail "the refused stone did not come back to hotbar slot 3"
echo "  a stone is refused by the pearl slot (it stayed in the hand)"
SHOT_DIR=${SHOT_DIR:-$TMP/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fm-injector-gui.png" >/dev/null || fail "ctl screenshot failed"
ctl wait 4 >/dev/null
[ -f "$SHOT_DIR/fm-injector-gui.png" ] || fail "no screenshot at $SHOT_DIR/fm-injector-gui.png"
echo "  screenshot: $SHOT_DIR/fm-injector-gui.png ($(stat -c%s "$SHOT_DIR/fm-injector-gui.png") bytes, sha256 $(sha256sum "$SHOT_DIR/fm-injector-gui.png" | cut -d' ' -f1))"
ctl close >/dev/null
ctl wait 4 >/dev/null
if [ "$SELFTEST_INJECTORGUI" = 1 ]; then
    echo "(selftest: must fail) asserting the pearl slot stayed empty after the pearl click"
    [ "$FM_SLOT_PEARL" = empty ] || fail "selftest: the pearl slot reads $FM_SLOT_PEARL (artefact: minecraft:ender_pearl), so asserting empty fails - the assertion is alive"
fi
}

if [ "${FUELPAYLOAD_ONLY:-0}" = 1 ]; then
    fuel_payload_phases
elif [ "$SELFTEST_FUELPAYLOAD" = 1 ]; then
    fuel_payload_phases
    fail "selftest: the fuel-payload inversion did not fail"
elif [ "${ITEMPAYLOAD_ONLY:-0}" = 1 ]; then
    payload_phases
elif [ "$SELFTEST_ITEMPAYLOAD" = 1 ]; then
    payload_phases
    fail "selftest: the item-payload inversion did not fail"
elif [ "${REDSTONEMODE_ONLY:-0}" = 1 ]; then
    redstone_mode_phases
elif [ "$SELFTEST_REDSTONEMODE" = 1 ]; then
    redstone_mode_phases
    fail "selftest: the redstone-mode inversion did not fail"
elif [ "${COMPARATOR_ONLY:-0}" = 1 ]; then
    comparator_phases
elif [ "$SELFTEST_COMPARATOR" = 1 ]; then
    comparator_phases
    fail "selftest: the comparator inversion did not fail"
elif [ "${GENERATORGUI_ONLY:-0}" = 1 ]; then
    generator_gui_phases
elif [ "$SELFTEST_GENERATORGUI" = 1 ]; then
    generator_gui_phases
    fail "selftest: the generator-gui inversion did not fail"
elif [ "${GENERATORREDSTONEWIDGET_ONLY:-0}" = 1 ]; then
    generator_redstone_widget_phases
elif [ "$SELFTEST_GENERATORREDSTONEWIDGET" = 1 ]; then
    generator_redstone_widget_phases
    fail "selftest: the generator-redstone-widget inversion did not fail"
elif [ "${MONITORGUI_ONLY:-0}" = 1 ]; then
    power_monitor_gui_phases
elif [ "$SELFTEST_MONITORGUI" = 1 ]; then
    power_monitor_gui_phases
    fail "selftest: the monitor-gui inversion did not fail"
elif [ "${DIMCELLGUI_ONLY:-0}" = 1 ]; then
    dimcell_gui_phases
elif [ "$SELFTEST_DIMCELLGUI" = 1 ]; then
    dimcell_gui_phases
    fail "selftest: the dimcell-gui inversion did not fail"
elif [ "${BLAZINGGUI_ONLY:-0}" = 1 ]; then
    blazing_gui_phases
elif [ "$SELFTEST_BLAZINGGUI" = 1 ]; then
    blazing_gui_phases
    fail "selftest: the blazing-gui inversion did not fail"
elif [ "${BLAZINGREDSTONE_ONLY:-0}" = 1 ]; then
    blazing_gui_phases
elif [ "$SELFTEST_BLAZINGREDSTONE" = 1 ]; then
    blazing_gui_phases
    fail "selftest: the blazing-redstone inversion did not fail"
elif [ "${BLAZINGRODSWAP_ONLY:-0}" = 1 ]; then
    blazing_rodswap_phases
elif [ "$SELFTEST_BLAZINGRODSWAP" = 1 ]; then
    blazing_rodswap_phases
    fail "selftest: the blazing-rodswap inversion did not fail"
elif [ "${BLAZINGINFUSABLE_ONLY:-0}" = 1 ]; then
    blazing_infusable_phases
elif [ "$SELFTEST_BLAZINGINFUSABLE" = 1 ]; then
    blazing_infusable_phases
    fail "selftest: the blazing-infusable inversion did not fail"
elif [ "${AGITATORINFUSABLE_ONLY:-0}" = 1 ]; then
    agitator_infusable_phases
elif [ "$SELFTEST_AGITATORINFUSABLE" = 1 ]; then
    agitator_infusable_phases
    fail "selftest: the agitator-infusable inversion did not fail"
elif [ "${AGITATORGUI_ONLY:-0}" = 1 ]; then
    agitator_gui_phases
elif [ "$SELFTEST_AGITATORGUI" = 1 ]; then
    agitator_gui_phases
    fail "selftest: the agitator-gui inversion did not fail"
elif [ "${INFUSERGUI_ONLY:-0}" = 1 ]; then
    infuser_gui_phases
elif [ "$SELFTEST_INFUSERGUI" = 1 ]; then
    infuser_gui_phases
    fail "selftest: the infuser-gui inversion did not fail"
elif [ "${ENDERGENICGUI_ONLY:-0}" = 1 ]; then
    endergenic_gui_phases
elif [ "$SELFTEST_ENDERGENICGUI" = 1 ]; then
    endergenic_gui_phases
    fail "selftest: the endergenic-gui inversion did not fail"
elif [ "${INJECTORGUI_ONLY:-0}" = 1 ]; then
    injector_gui_phases
elif [ "$SELFTEST_INJECTORGUI" = 1 ]; then
    injector_gui_phases
    fail "selftest: the injector-gui inversion did not fail"
elif [ "${CELL3RECIPE_ONLY:-0}" = 1 ]; then
    cell3_recipe_phases
elif [ "$SELFTEST_CELL3RECIPE" = 1 ]; then
    cell3_recipe_phases
    fail "selftest: the cell3-recipe inversion did not fail"
elif [ "${CELL2RECIPE_ONLY:-0}" = 1 ]; then
    cell2_recipe_phases
elif [ "$SELFTEST_CELL2RECIPE" = 1 ]; then
    cell2_recipe_phases
    fail "selftest: the cell2-recipe inversion did not fail"
elif [ "${POWERCORE2RECIPE_ONLY:-0}" = 1 ]; then
    powercore2_recipe_phases
elif [ "$SELFTEST_POWERCORE2RECIPE" = 1 ]; then
    powercore2_recipe_phases
    fail "selftest: the powercore2-recipe inversion did not fail"
elif [ "${POWERLEVELRECIPE_ONLY:-0}" = 1 ]; then
    powerlevel_recipe_phases
elif [ "$SELFTEST_POWERLEVELRECIPE" = 1 ]; then
    powerlevel_recipe_phases
    fail "selftest: the powerlevel-recipe inversion did not fail"
elif [ "${ENDERGENICRECIPE_ONLY:-0}" = 1 ]; then
    endergenic_recipe_phases
elif [ "$SELFTEST_ENDERGENICRECIPE" = 1 ]; then
    endergenic_recipe_phases
    fail "selftest: the endergenic-recipe inversion did not fail"
elif [ "${CELL1RECIPE_ONLY:-0}" = 1 ]; then
    cell1_recipe_phases
elif [ "$SELFTEST_CELL1RECIPE" = 1 ]; then
    cell1_recipe_phases
    fail "selftest: the cell1-recipe inversion did not fail"
elif [ "${DIMCELLADVANCED_ONLY:-0}" = 1 ]; then
    dimcell_advanced_recipe_phases
elif [ "$SELFTEST_DIMCELLADVANCED" = 1 ]; then
    dimcell_advanced_recipe_phases
    fail "selftest: the dimcell-advanced inversion did not fail"
elif [ "${ENDERMONITORRECIPE_ONLY:-0}" = 1 ]; then
    ender_monitor_recipe_phases
elif [ "$SELFTEST_ENDERMONITORRECIPE" = 1 ]; then
    ender_monitor_recipe_phases
    fail "selftest: the ender-monitor inversion did not fail"
elif [ "${MONITORRECIPE_ONLY:-0}" = 1 ]; then
    monitor_recipe_phases
elif [ "$SELFTEST_MONITORRECIPE" = 1 ]; then
    monitor_recipe_phases
    fail "selftest: the monitor-recipe inversion did not fail"
elif [ "${GENERATORRECIPE_ONLY:-0}" = 1 ]; then
    generator_recipe_phases
elif [ "$SELFTEST_GENERATORRECIPE" = 1 ]; then
    generator_recipe_phases
    fail "selftest: the generator-recipe inversion did not fail"
elif [ "${DIMRECIPES_ONLY:-0}" = 1 ]; then
    dimcell_recipes_phases
elif [ "$SELFTEST_DIMRECIPES" = 1 ]; then
    dimcell_recipes_phases
    fail "selftest: the dimcell-recipes inversion did not fail"
elif [ "${DIMCHARGE_ONLY:-0}" = 1 ]; then
    dimcell_charge_phases
elif [ "${DIMDROP_ONLY:-0}" = 1 ]; then
    dimcell_drop_phases
elif [ "${DIMCOPY_ONLY:-0}" = 1 ]; then
    dimcell_copy_phases
elif [ "$SELFTEST_DIMCOPY" = 1 ]; then
    dimcell_copy_phases
    fail "selftest: the dimcell-copy inversion did not fail"
elif [ "$SELFTEST_DIMDROP" = 1 ]; then
    dimcell_drop_phases
    fail "selftest: the dimcell-drop inversion did not fail"
elif [ "$SELFTEST_DIMCHARGE" = 1 ]; then
    dimcell_charge_phases
    fail "selftest: the dimcell-charge inversion did not fail"
elif [ "$SELFTEST_DIM" = 1 ]; then
    dimensionalcell_phases
    fail "selftest: the dimensionalcell inversion did not fail"
elif [ "$SELFTEST_ENDERFACTOR" = 1 ]; then
    enderfactor_phases
    fail "selftest: the enderfactor inversion did not fail"
else
    redstone_mode_phases
    cell3_phases
    chargeitem_phases
    infusable_phases
    enderfactor_phases
    dimensionalcell_phases
    comparator_phases
    payload_phases
    generator_gui_phases
    generator_redstone_widget_phases
    power_monitor_gui_phases
    dimcell_gui_phases
    blazing_gui_phases
    blazing_rodswap_phases
    blazing_infusable_phases
    agitator_infusable_phases
    agitator_gui_phases
    infuser_gui_phases
    endergenic_gui_phases
    injector_gui_phases
fi

echo "PASS: the coal generator's GUI redstone widget at (154,46,16,16) cycled its saved mode Ignored -> Off (read back by /rftoolspower redstone-mode <pos> status and the menu's third data slot) while a powered generator in Off held lit=false with 0 burn and 0 store, a second press Off -> On burned again (delta E = 60 x delta burn, lit true), a click between the widgets changed nothing, and the inverted SELFTEST of the first press's parsed mode exits 1. Earlier: an infused blazing generator (its item's infusable_data 128) read a 62 ceiling and climbed its label to 62 while a plain generator beside it, holding the same 60,000-quality rod, read 60 - and the inverted SELFTEST of that ceiling exits 1. Earlier: a rod swapped into a blazing generator whose mode was Off left the four labels at 0 and the slot's rod in place - the mode On restored both ceilings and the labels rose to the rates, and the inverted SELFTEST of one label exits 1. Earlier: a pearl injector's GUI opened on an empty-hand right click with its eighteen pearl slots and the 36 player slots - a pearl clicked through menu slot 300 showed there and /rftoolspower injector read one pearl, a stone was refused by the pearl slot's rule, and the inverted SELFTEST of that slot read exits 1. Earlier: an endergenic's GUI opened with its energy bar and the four 5-second statistics - the Gain/Lost/Launched/Chances lines matched the generator's own window (a landed pearl paid, the hold it could not pay for dropped the pearl), a click on the Lost line changed nothing while the carrier slot refused a stone and took a carrier, and the source's window showed the one pearl it launched and the one charge it started. Earlier: a blazing infuser's GUI opened with its three slots and its energy bar - a stone was refused by the rod slot, the take-only output and the catalyst, a rod went into menu slot 300 and one nether star into 302 raised the quality by exactly 1,125 on the one run it allowed, and the bar's 32-FE data sat between two infuser reads of the falling store. Earlier: a blazing agitator's GUI opened with its eighteen slots, its nine lock toggles, its redstone widget and its energy bar - a press on lock00 set lock 0 on the server (the readout and the menu data agree), a second press cleared it, a click between two toggles changed nothing (the differential), the redstone widget cycled ignored/off/on while an Off-mode powered agitator held its store and an On-mode one spent 10 FE a tick, a rod clicked through menu slot 300 landed while a stone was refused by the slot rule, and the bar followed the falling store in its 32-FE units. Earlier: the dimensional cell's GUI opened on a right click with its three container slots, its energy bar read 500 per mille at 125,000 of 250,000 FE and fell to 0 as the charge slot drained the pool, its None/In/Out buttons set all six faces on the server (read back by dimcell) while a click between them changed nothing (the differential), its Stats button cleared the seeded 5k/9k counters, and a card clicked into the link slot bound the cell to channel 41 while a stone was refused. Earlier: the power monitor's GUI opened with its two band sliders over the menu's data slots (level 3 at 250,000 FE), a click at 60 % of the maximum track wrote 0..60 and one at 20 % of the minimum track 20..60, a click between the rows changed nothing (the differential), and a click at the maximum track's edge wrote 100. Earlier: the coal generator's menu opened on a right click with its three container slots and its energy bar - a 250,000 FE store displays 249,984 FE ((250,000/32)*32, the wire's short data value) and fills 26 of the bar's 54 px, a coal, a cell and an infusion carrier clicked into slots 300-302 showed there, and a stone was refused by the fuel slot's menu rule. Earlier: a broken generator's item carries its full charge cell (500,000 FE, the whole payload) and its infusion carrier (infused 128) beside the store, placing it back restores both slots and the store, empty slots carry neither key, a merged payload restores its cell exactly and an unknown id restores nothing, and the container no longer scatters on break. Earlier: the endergenic generator's infusion carrier was accepted in its own slot (infused=256 factor=1.000), a mode-1 pearl paid the artefact's 300 FE (rfPerHit[1] x 2 x (1+2)/2, not the prose's 600), a held pearl spent 333 FE a tick ((long)(500 x (3-1)/3)) from two replies' own game-time stamps, and a stone in the slot was refused and kept server-side. Earlier: the coal generator's infusion carrier raised its burn to 750 ticks (600 + (int)(600*0.5/2)) and its rate to 90 FE a tick (60 + (long)(60*0.5)), the two info replies' own t=/energy=/burn= closing ΔE == 90 × Δburn, while the un-infused generator gave 60 × Δburn and a 600-tick burn and a stone in the infusion slot was refused and stayed server-side. Earlier: the coal generator's charge slot inserted exactly 1,000 FE a tick into a powercell item's own energy component, the two info replies' t= closing the rate, and the store fell by exactly what the item gained; a stone in that slot was refused and kept on the server. Earlier: a blazing infuser spends one catalyst and 10 FE a run on the 11th tick after its counter resets (the field is 10, the period 11 - two replies' counters close it exactly), raising the rod's quality by the catalyst's percentage of a whole 64-step stack (a nether star +1,125 on a 60,000-quality rod, redstone +375 quality and no duration), moving it to the output slot on its last step, costing exactly one catalyst and 10 of its 50,000 FE a run (a hopper-fed window proved one run every 11 ticks over several runs), infusing nothing without a catalyst, and refusing a stone; its recipe needs the parent's dimensional shard and machine frame. Earlier: a blazing agitator is a 3x3 box of blazing rods whose quality and duration climb by the square of a factor built from the neighbouring rods and whose clocks run down - three rods in a row rose 0.5176/0.5523/0.5176 a tick (the artefact's 0.2275/0.235/0.2275 adjacency factors, not a factor of 1), matched the single-precision fold of the whole box to four decimals over the window the two replies named, spent exactly 10 FE a tick of the 50,000 buffer, took exactly 100 FE a tick from a neighbour, moved finished rods to one of nine output slots unless their slot was locked, converted a plain blaze rod, refused an already-infused one and a stone, carried an agitated rod's component out through a hopper, and kept its store, locks and rods across a relaunch; its recipe needs the parent's machine frame and the absent #c:rods/blaze tag. Earlier: a blazing generator is four rod slots whose rates each climb the artefact's 1/150th-of-the-gap curve onto a 60 FE a tick ceiling over a 1,000,000 FE store - the rate over the window two replies named matched the single-precision fold to six decimals, a rod at its ceiling raised the store by exactly 60 FE per game tick, the 400-tick rod emptied its slot at its 400th tick and the rate decayed a 30th of the gap a tick until working fell and the store stopped, a doctored 999,995 FE generator clamped at 1,000,000 while still burning, the store pushed its whole 100,000 FE into a neighbour with no reserve, the rod's rftoolspower:blazing_rod_data component survived the give and the game read it back, the store and the rods survived a relaunch, a stone was refused as a rod, and the carried recipe needs the parent's machine frame. Earlier: a power level is a 0..9 redstone reading of the block it faces - at 250,000 of 500,000 FE its display face's wire read power=5 (stored * 10 / capacity, not the brief's 4), at 0 FE it read 0, at a full store it clamped to 9, the mirror state and the readout agreed, and a wire on another face stayed 0; the powerlevel refusal and the recipe's missing parent are parsed. Earlier: an ender monitor is a one-tick redstone pulse for the one generator event its mode names - the pearl's arrival lit its display face's output and a lamp beside it for exactly one sampled tick and cleared, the same shot left it silent once its mode was set to 'lost', a pearl lost at an idle destination pulsed both the 'arrived' and the 'lost' monitors, a monitor whose display points at the generator never pulsed, the modes and counters survive a relaunch, the endermonitor refusals parse, and its recipe needs the parent's machine base. Earlier: the endergenic pair fires a pearl across a 2-tick link and the destination pays rfPerHit[mode] x 2 when it lands inside the 15-tick charging window and nothing when it lands at idle; a charge with no injector makes no FE; the generator pushes all but its 2,000 FE reserve; a broken endergenic carries its store; both endergenic recipes need the parent machine frame; the enderlink refusals parse; the store and the link survive a relaunch. Earlier: a fresh cell1 is empty with six NONE faces; against a 100,000 FE generator it refuses the push until its west face is set INPUT, then takes exactly 250 FE a tick (tier1MaxRFPerTick) until the generator is empty, with the two stores adding up to the 100,000 seeded; a second cell1 beside it shares one network (3,000/1,000,000 in both), and a cell with a gap does not; a cell2 beside a cell1 joins the same network (5,000/4,500,000) while one with a gap stays alone (4,000,000) - the network is adjacency, not tier; an OUTPUT face pushes 250 FE a tick into a neighbour with nothing created or lost; the store and the face modes survive save and relaunch; a broken cell carries its own store and placing it gives it back; the power core's recipe crafts once and consumes its diamond, redstone block and three redstones, while cell1's recipe crafts nothing without the parent's machine frame; and the side command's bad face, bad mode and no-cell refusals parse as replies. Earlier still: a dimensional cell's charge slot (slot 2) charged a powercell item at exactly 30,000 FE a tick (powercellChargePerTick) out of a card-linked 100,000 FE pool over a frozen stepped window between two dimcell replies, the item holding the whole seed at rest while both linked cells read the drained pool, and a stone in that slot was refused and kept server-side; a dimensional cell's card-copy slot (slot 1) wrote its channel 23 onto a blank card clicked into it (onUpdateSlot(1) writes getNetworkId()), the copied card came back out through a hopper under the cell and linked a fresh cell into the same 50,000 FE pool, and a stone in that slot was refused and kept server-side. Earlier: in a two-package game (rftoolsbase's content loaded as a second --dev-mod) the dimensionalcell_simple recipe crafted 1x from exactly 4 redstone blocks, 2 diamonds, 2 quartz and the parent's machine frame, and the normal recipe likewise, every ingredient consumed; a stone in the frame's cell crafted nothing, and the advanced pattern with a plain diamond for the absent rftoolsbase:infused_diamond crafted nothing either. Earlier still: in the same two-package game the coal generator recipe crafted 1x rftoolspower:coalgenerator from exactly 6 coals, 2 redstone torches and 1 machine frame, every ingredient consumed; the stone-centre pattern crafted nothing. Earlier still: in the same two-package game the power monitor recipe crafted 1x rftoolspower:power_monitor from exactly 1 comparator, 2 redstone, 1 machine base and 1 redstone block, every ingredient consumed; the stone-centre pattern (phase T) crafted nothing. Earlier still: in the same two-package game the ender monitor recipe crafted 1x rftoolspower:ender_monitor from exactly 1 ender pearl (#c:ender_pearls), 3 redstone, 1 machine base and 2 redstone torches, every ingredient consumed; the stone-centre pattern crafted nothing. Earlier still: in the same two-package game the advanced dimensional-cell recipe crafted 1x rftoolspower:dimensionalcell_advanced from exactly 4 redstone blocks, 4 rftoolsbase:infused_diamond and 1 normal rftoolspower:dimensionalcell, every ingredient consumed; the plain-diamond pattern (DN) crafted nothing. Earlier still: in the same two-package game the cell1 recipe crafted 1x rftoolspower:cell1 from exactly 4 redstone, 4 rftoolspower:power_core1 and 1 rftoolsbase:machine_frame, every ingredient consumed; the stone-centre pattern (AC) crafted nothing. Earlier still: in the same two-package game the endergenic recipe crafted 1x rftoolspower:endergenic from exactly 4 diamonds, 2 ender pearls (#c:ender_pearls), 2 rftoolsbase:infused_enderpearl and 1 rftoolsbase:machine_frame, every ingredient consumed; the stone-centre pattern (AK) crafted nothing, and the pearl injector's recipe stays blocked(#c:chests-absent); the power level recipe crafted 1x rftoolspower:power_level from exactly 1 glass pane (#c:glass_panes), 2 redstone, 1 rftoolsbase:machine_base and 1 redstone block, every ingredient consumed; the stone-centre pattern (AW) crafted nothing; the power core 2 item gives held x1 and its recipe crafts 1x rftoolspower:power_core2 from exactly 4 rftoolsbase:dimensionalshard, 1 emerald, 3 redstone and 1 redstone block, every ingredient consumed; the diamond-for-shard pattern crafted nothing; the cell2 recipe copied the centre cell1's seeded 12345 FE onto the result cell2 (block_entity_data retagged to cell2_block_entity, parsed exact), consumed every ingredient, and an unseeded centre crafted a plain cell2 with no copied component; the cell3 recipe copied the centre cell2's seeded 23456 FE onto the result cell3 (retagged to cell3_block_entity, parsed exact), consumed every ingredient, and an unseeded centre crafted a plain cell3 with no copied component; a broken fuelled generator's item carries its fuel slot (coal x1, id+count parsed exact) beside its store and placing it restores slot and store, while an empty slot carries no fuel keys"
