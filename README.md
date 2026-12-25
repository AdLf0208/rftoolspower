# RFTools Power for Horizon — the Coal Generator, the Power Monitor, the Power Level, the
# Powercell, the Endergenic, the Ender Monitor, the Blazing Generator, Agitator and Infuser, and
# the Dimensional Cell

A Horizon port of [RFTools Power](https://github.com/McJtyMods/RFToolsPower) 1.21-7.0.6
(Minecraft Java 1.21.1 NeoForge), rewritten for Horizon 26.3 at the campaign pin
`c666da0ce8ba97d5542e9d321d40f9df10455e29` / horizon-mixins `4b21053b…`. Package **0.1.42**.

Ten families so far (slice 14 added the dimensional cell; slice 15 its own item payload):

**The Coal Generator** (slice 1)

- burns `minecraft:coal` or `minecraft:charcoal` for **600 ticks** each — a **coal block** for
  5,400 — at **60 FE a tick** (36,000 FE a coal) into a **500,000 FE** buffer;
- lights its own front (`lit`) while it burns and goes dark the moment the fuel runs out;
- takes fuel from its input slot (a hopper feeds it, or a right click puts the held fuel in);
- charges an **energy item in its second slot at 1,000 FE a tick** out of its own store (upstream's
  `handleChargingItem`); a powercell item is such an energy item, carrying its FE in the same
  `minecraft:block_entity_data` store the block reads;
- takes an **infusion carrier in its third slot**: an int 0–256 component (`rftoolspower:infusable_data`,
  this port's stand-in for McJtyLib's `ITEM_INFUSABLE`) raises the rate to `60 + (long)(60 × factor)`
  FE a tick and the burn to `600 + (int)(600 × factor / 2)` ticks, exactly upstream's float rules;
- gives up to **2,000 FE an extract** through the energy capability on every face, and **pushes
  2,000 FE a tick into each adjacent energy block** (upstream's `handleSendingEnergy`);
- honours McJtyLib's **redstone mode** (`Ignored`/`Off`/`On`, the GUI's three buttons): `Ignored`
  always runs, `Off` burns only while unpowered and `On` only while powered, read from the
  generator's neighbours; the mode gates the burn, not the push (upstream's tick order). Set and
  read through `/rftoolspower redstone-mode <pos> ignored|off|on`;
- opens its **own menu on a right click** (`rftoolspower:coal_generator_menu`, three container
  slots and three data slots): the screen is upstream's 180 × 152 window with the fuel and charge
  slots at their own pixels, the infusion carrier beside them and the player inventory below, its
  **energy bar** (8 × 54, at upstream's hint) drawn from the menu's data slots in short-sized
  units (`energy/32`, `capacity/32`), so a 250,000 FE store displays 249,984 FE, and its
  **redstone widget** at upstream's `(154,46,16,16)` cycling Ignored/Off/On as a menu button the
  server applies to the saved mode (read back by `/rftoolspower redstone-mode <pos> status` and
  the menu's third data slot). The menu rules keep the fuel slot to a valid fuel and the infusion
  slot to the carrier;
- keeps its store, its fuel and the charge and infusion slots' items (with their own components)
  on its own item when broken, and clamps a doctored item back to the capacity;
- keeps its container's contents with the block entity instead of scattering them on break, as
  upstream's `item_inventory` component keeps them in the item;
- reads out through `/rftoolspower info <pos>` for the harness.

**The Power Monitor** (slice 2)

- reads the block **behind its display front** every **20 ticks** through the energy capability;
- shows the charge as the `level` state 0–5 (upstream's `1 + stored*5/capacity`, 0 when the block
  is not an energy block);
- gives a **redstone alarm** (15) on its display face while the charge is inside a percentage
  band, and mirrors it into `lit`;
- keeps its band on its own item when broken;
- opens its own GUI on a right click (slice 36): upstream's 256 x 50 window with a
  **Min** and a **Max** slider (0–100 %), drawn from the menu's data slots (level, minimum,
  maximum); a press on a track is a menu button the server applies to the band, so the sliders
  are the real control;
- reads the band back through `/rftoolspower monitor <pos>` and
  `/rftoolspower monitorui <pos>`, and sets it from the console with
  `/rftoolspower band <pos> <min> <max>`.

The monitor's menu carries one hidden, take-only slot: upstream's container has none, and
Horizon's menu format requires at least one, so the slot exists but nothing can fill it
(no face reaches it, and the screen hides it).

**The Powercell** (slice 3 `cell1`/`cell2`, slice 10 `cell3`)

- stores **500,000 FE** (tier 1) / **4,000,000 FE** (tier 2) / **20,000,000 FE** (tier 3) per cell;
- has six face modes — `NONE` (a fresh cell, all six), `INPUT`, `OUTPUT` — and moves at most
  **250 / 1,000 / 4,000 FE a tick a side**, plus 25 % of that per extra cell in its network
  (a pair of tier-3 cells moves 5,000 a side);
- shares one store and one capacity with **every adjacent powercell, of any tier** (upstream's
  `PowerCellNetwork` has no tier test): the capability answers the network's total, an insert fills
  the cell asked first, and a cell with an `OUTPUT` face pushes the network's FE out;
- keeps its own store on its item when broken;
- reads out through `/rftoolspower cell <pos>` and sets a face with
  `/rftoolspower side <pos> <face> NONE|INPUT|OUTPUT` — the harness's stand-in for the smart wrench
  the parent port does not carry.

**The Endergenic Generator and the Pearl Injector** (slice 4)

- two linked generators: a **rising redstone edge** starts a 15-mode charge on one, and the pearl
  injector fires a pearl from the other into it;
- a pearl that lands **inside the charging window** pays `rfPerHit[mode] × 2` — **200 FE** at mode 1
  up to **25,600 FE** at mode 10 — plus up to a **doubling** for its age; one that lands while the
  generator is idle is **lost** and pays nothing;
- a landed pearl is held for **500 FE a tick** and fired again on the next pulse (slice 13 adds an
  **infusion carrier** in the generator's own slot: a factor 0…1 scales the gain by `(factor+2)/2`
  — **300 FE** at mode 1 at full infusion — and the hold by `(3−factor)/3` — **333 FE a tick**);
- the buffer is **5,000,000 FE** and pushes out up to **20,000 FE a tick**, keeping a **2,000 FE**
  reserve to hold pearls with;
- a link is a **2-tick flight** for a three-block gap, the injector holds **18 pearls**, and the
  smart wrench's link is `/rftoolspower enderlink <pos> <dest>`;
- opens its **own 190 × 110 menu** on a right click (slice 42): a horizontal energy bar drawn from
  the menu's data slots in 160-FE units (the wire's value is a short, and 32 overflows the
  5,000,000 buffer) and the four **5-second statistics** upstream's `GuiEndergenic` shows —
  `Gain: N RF/tick` (the window's net `(gained − spent) / 100`), `Lost: N pearls`,
  `Launched: N pearls` and `Chances: N times` (the charging starts); the menu's one slot is this
  port's infusion carrier and takes only a carrier;
- reads the menu's data slots through `/rftoolspower endergenicui <pos> [nonce]`.

**The Pearl Injector's GUI** (slice 43)

- opens its **own 180 × 152 menu** on an empty-hand right click: upstream's 9×2 pearl buffer as
  **eighteen slots** whose menu rule takes only ender pearls, and the **36 player slots** below;
- a pearl clicked in through the menu is the injector's buffer (it fires one on a redstone edge,
  as before), and `/rftoolspower injector <pos> [nonce]` reads the pearl count back.

**The Ender Monitor** (slice 5)

- watches **one** of the generator's three events — a lost pearl, a launch, an arrival — chosen by
  its mode (the item carries it; the command sets it);
- answers the event it watches with **15 on its display face for exactly one tick**, and its `lit`
  state mirrors that tick;
- keeps its mode on its own item when broken;
- reads and sets the mode through
  `/rftoolspower endermonitor <pos> status|MODE [nonce]` — the harness's stand-in for upstream's
  GUI picker.

**The Power Level** (slice 6)

- reads the block **behind its display front** 20 ticks after placement and then every **10
  ticks** through the energy capability;
- shows the charge as its **redstone output**, `stored * 10 / capacity` clamped to **0–9** (so
  250,000 of 500,000 FE is **5** and a full store clamps to 9), on its display face only;
- mirrors the ratio into its `power` state (the output's carrier at this pin) and reads out through
  `/rftoolspower powerlevel <pos> [nonce]` — the harness's stand-in for upstream's renderer.

**The Blazing Generator and the Blazing Rod** (slice 7)

- four rod slots; each rod **climbs** to its own ceiling — a 60,000-quality rod is **60 FE a tick**
  — by **a 150th of the gap plus 0.01 a tick**, and its burn counts down from the rod's `duration`;
- the buffer is **1,000,000 FE** and the generator **pushes 20,000 FE a tick into each neighbour**
  with no reserve;
- the rod's whole state — `quality`, `duration`, the agitator's `time` and the infuser's `steps` —
  is the mod's own **`rftoolspower:blazing_rod_data` item component**, written back as the rod
  burns and read by the generator;
- `working` mirrors the tick's own total into the block state, and the block's front faces its
  placer;
- a click puts a rod in the first free slot, anything else is refused, and the held item never
  acts on the machine (upstream opens its GUI there);
- opens its **own menu on a right click** (slice 38: `rftoolspower:blazing_generator_menu`, the
  four rod slots and a player inventory): upstream's 180 × 152 window with its **energy bar**
  (8 × 38, at upstream's hint) drawn from the menu's data slots in short-sized units, the four
  **rate labels** reading each slot's `(int) rft`, and the **redstone choice widget** (slice 44:
  a press cycles `Ignored`/`Off`/`On`; the mode gates the rods' burn, not the push);
- a **rod slot change re-reads the rod** (slice 45): `updateSlot` runs on every slot change and on
  a mode or power change, so a swapped rod re-reads its own ceiling and burn instead of keeping the
  old ones, and a rod in a machine the mode gates **off** keeps its slot with ceiling 0 and burn 0
  while its label decays to 0 (the `On` edge restores both);
- an **infused generator scales every rod ceiling** (slice 46): the block is infusable and its
  item's `rftoolspower:infusable_data` component (0–256) is applied at placement, so the
  multiplier is `1 + infused/2560` — a level-128 generator reads `rftmax=62` from a
  60,000-quality rod where a plain one reads 60 (the artefact's `(int)` cast: f32 1.05 is
  1.04999995, so 60 × it is 62.999996 and truncates) — and a broken generator puts the level back
  on its item;
- reads out through `/rftoolspower blazing <pos> [nonce]`, and the menu's data slots through
  `/rftoolspower blazeui <pos> [nonce]`.

**The Blazing Agitator** (slice 8)

- a **3×3 box** of rods plus **nine output slots**; a click puts a rod in the first empty input slot
  and a plain blaze rod is converted to a blazing rod on the next tick;
- each rod's **quality and duration climb by the square of a factor built from its neighbours** —
  `quality += adjacency² × 10`, `duration += adjacency²`, `time -= adjacency/5` — with `−0.03` for
  every neighbour that is empty or outside the box, so a lone rod's factor is **0.22** and a full
  box's centre is **0.25** (never 1);
- a finished rod moves to the first free output slot unless its slot is **locked**
  (`/rftoolspower agitatelock <pos> <slot> on|off`, and the menu's nine toggles in slice 39);
- its **infusable level** (0…256 saved under upstream's `infusable` key) scales both rod gains by
  `1 + factor/10` with `factor = level/256`, applied from its item's
  `rftoolspower:infusable_data` component at placement: at 128 each gain is **1.05×** the plain
  one;
- the buffer is **50,000 FE**, takes **100 FE a tick** through the energy capability and spends
  **10 a tick** while it runs;
- its **redstone mode** gates the tick exactly as McJtyLib's `isMachineEnabled` does (`Ignored`
  always runs; `Off` refuses while powered, `On` while unpowered), set by the menu's redstone widget
  or read from the saved `rs_mode`;
- opens its own **180 × 152 menu** on a right click (slice 39): the energy bar at (10,7,8,38), the
  nine lock toggles at (83,29)…(105,51), the redstone widget at (6,44) and the 18 slots, every press
  a menu button the server applies;
- reads out through `/rftoolspower agitator <pos> [nonce]`, and the menu's data slots through
  `/rftoolspower agitateui <pos> [nonce]`.

**The Blazing Infuser** (slice 9)

- three slots — the rod in, the rod out, one catalyst — and a **50,000 FE** buffer that takes
  **100 FE a tick**;
- a run happens on the **11th tick and then every 11** (the `counter` field is 10, but the tick
  decrements it first and compares with zero) and costs **10 FE** plus **one catalyst item**;
- the catalyst raises the rod's **quality and duration** by its percentage of a whole **64-step
  stack**: nether star **+120 %** (`quality = 60,000 → 61,125`), redstone **+40 % quality only**,
  glowstone dust 10/30, quartz 0/40, dimensional shard 60/60, ghast tear 80/80;
- each run spends one **`steps`** and the last one moves the rod to the output slot (a busy output
  keeps it until there is room);
- a click puts a rod in the input slot or a catalyst in its slot, anything else is refused, and the
  held item never acts on the machine; an empty hand opens its menu;
- opens its own **180 × 152 menu** on a right click (slice 40): the energy bar at (165,7,8,38) drawn
  from the menu's data slots in short-sized units, upstream's three slot pixels and the player
  inventory; the menu's slot rules are the rod input, the take-only output and the catalyst filter;
- reads out through `/rftoolspower infuser <pos> [nonce]`, and the menu's data slots through
  `/rftoolspower infuserui <pos> [nonce]`.

**The Dimensional Cell** (slice 14)

- four tiers: **250,000 / 1,000,000 / 4,000,000 FE** (simple / normal / advanced, creative shares
  the advanced numbers) and **1,250 / 5,000 / 20,000 FE a side a tick** — the artefact's
  `rfPerNormalCell`, `simpleFactor` and `advancedFactor`, not the powercell's numbers;
- six faces default to `NONE`, take FE only through an `INPUT` face and push through an `OUTPUT`
  face (`/rftoolspower dimside <pos> <face> NONE|INPUT|OUTPUT`);
- a **powercell card** carries the channel as this package's typed
  `rftoolspower:powercard_data={id:N}` component; clicking a linked card into a cell joins it to
  every other cell with the same id, near or far, so they read **one store and one summed capacity**;
- a broken cell keeps its **store and card channel** on its own item (`minecraft:block_entity_data`,
  the artefact's `DimensionalCellData.energy` and `networkId`); placing it four blocks from its
  partner restores the shared pool, and a doctored store above the tier's capacity clamps on
  placement;
- charges an **energy item in its third slot at 30,000 FE a tick** out of the shared pool
  (upstream's `powercellChargePerTick`); a powercell item is such an energy item;
- opens its **own menu on a right click** (slice 37: `rftoolspower:dimensional_cell_menu`, the card,
  card-copy and charge slots plus three data slots): the screen is upstream's 180 × 152 window with
  an **energy bar** (8 × 54 at its hint) drawn from the bar's per-mille share of the pool, the
  **None/In/Out** buttons that set all six faces (a press is a menu button the server applies), the
  **Stats** button that clears the lifetime counters, and the `Link:` label. A card that arrives
  through the link slot binds the cell and a card in the copy slot receives its channel, as
  upstream's `onUpdateSlot` does;
- reads out through `/rftoolspower dimcell <pos> [nonce]` and the screen's data slots through
  `/rftoolspower dimui <pos> [nonce]`; the card's own id is read with
  `/rftoolspower card [nonce]`. The three cell recipes need the parent's machine frame or infused
  diamond and craft nothing in this build; the card's purely vanilla recipe does craft.

## Build

```sh
horizon-launcher native-build ports/rftoolspower --instance <instance> --trust-native-code
```

The package is one flat `.hmod` (mod API `0.2`): `horizon-mod.toml`, `Cargo.toml`, `src/`,
`assets/`, `data/`. `horizon-mod-api` comes from the pinned SDK in `.horizon/sdk/` and is never
packed.

## Layout

| Path | What |
|---|---|
| `src/runtime.rs` | the pure rules (fuel, burn, FE, clamps, restore, the monitor's ratio/band/counter, the power level's 0–9 ratio/cadence, the cell's tiers/faces/network/budgets, the endergenic's window/table/flight/hold, the ender monitor's mode gate and one-tick pulse, the blazing generator's rod/ramp/burn and its 1,000,000 FE clamp, the agitator's adjacency algorithm and locks, the infuser's 11-tick counter/catalyst table/steps) with their unit tests |
| `src/support.rs` | the glue: every block entity Part, the container and buffer declarations, the ticks, the clicks, the drops, the redstone, the `fireMonitors` notice, the blazing rod's item component and the commands |
| `src/lib.rs` | the one `impl mod_api::Hooks` |
| `assets/`, `data/` | the carried content, built by `tools/assemble_content.py` |
| `tools/e2e.sh` | the in-game leg (phases A–BS, BT–BW, DA–DE, DF–DH, DI–DJ and FF–FL) |
| `tools/build-e2e-game.sh`, `tools/harness-receiver/` | the e2e-only energy receiver the push is proven against (never in the `.hmod`) |
| `notes.md` | the slices, the evidence, the gaps |
| `FINDINGS.md` | the upstream behaviour extracted (analysis only) |
| `CONTENT.md` | what is carried, and what 26.3 forces to change |
| `VALIDATION.md` | the ladder and in-game record |

## Licence

MIT, from the mod's own `neoforge.mods.toml`; `LICENSE` carries three blocks verbatim-labelled:
upstream RFTools Power's own 2018 MIT text, upstream RFToolsBase's 2019 MIT text (the three
machine base textures carried in this package come from the RFToolsBase jar), and this port's
2026 line — see `LICENSE-NOTICE.md` for the URL and commit each upstream text was fetched at. This is a clean-room rewrite from observed behaviour: no Java was copied or
translated and no jar was decompiled.
