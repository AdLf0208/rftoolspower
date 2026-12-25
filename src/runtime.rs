//! RFTools Power — the coal generator's rules, as plain Rust with no `mod_api` types.
//!
//! Every number is upstream's own default from `CoalGeneratorConfig` (1.21-7.0.6): 60 FE a tick,
//! 600 ticks a coal (a coal block burns nine times as long), a 500,000 FE buffer, and 2,000 FE a
//! tick the block will give out through its energy capability. The rules that decide what a tick
//! does live here so `cargo test` alone proves them; [`crate::support`] only reads the game, calls
//! these and writes the result back.
//!
//! Behaviour extracted from `CoalGeneratorTileEntity.tickServer`/`handlePowerGeneration` (analysis
//! only; the port is a clean-room rewrite — see `FINDINGS.md`).

/// The buffer's capacity (`CoalGeneratorConfig.MAXENERGY`, `generatorMaxRF`).
pub const CAPACITY: i32 = 500_000;
/// FE made per burning tick (`CoalGeneratorConfig.RFPERTICK`, `generatePerTick`).
pub const FE_PER_TICK: i32 = 60;
/// Ticks one coal burns (`CoalGeneratorConfig.TICKSPERCOAL`, `ticksPerCoal`).
pub const TICKS_PER_COAL: u32 = 600;
/// A coal block multiplies the burn by nine (`handlePowerGeneration`'s `burning *= 9`).
pub const COAL_BLOCK_TICKS: u32 = TICKS_PER_COAL * 9;
/// The most FE one extract moves (`CoalGeneratorConfig.SENDPERTICK`, `generatorRFPerTick`).
pub const EXTRACT_PER_TICK: i32 = 2_000;
/// The most FE a tick the generator gives an energy item in its charge slot
/// (`CoalGeneratorConfig.CHARGEITEMPERTICK`, `chargeItemPerTick`).
pub const CHARGE_PER_TICK: i32 = 1_000;
/// McJtyLib `GeneralConfig.maxInfuse` (default 256): `infused` is an int 0…256 and
/// `IInfusable.getInfusedFactor()` is `infused / 256.0f`.
pub const MAX_INFUSE: i32 = 256;
/// The longest burn a coal block gets at full infusion: `5400 + (int)(5400 * 1 / 2)`.
pub const MAX_BURN: u32 = COAL_BLOCK_TICKS + COAL_BLOCK_TICKS / 2;

/// The factor upstream's `IInfusable.getInfusedFactor()` answers for a stored `infused` int:
/// `(float) infused / GeneralConfig.maxInfuse`, clamped to the documented 0…256 range.
#[expect(
    clippy::cast_precision_loss,
    reason = "McJtyLib's factor is a float division of an int 0..256"
)]
#[must_use]
pub fn infused_factor(infused: i32) -> f32 {
    infused.clamp(0, MAX_INFUSE) as f32 / MAX_INFUSE as f32
}

/// The generator's `getRfPerTick`: `long rf = 60; rf += (long)(rf * factor);`. The product is
/// taken in single precision and truncated to a long before it is added to the base — the same
/// float arithmetic upstream's `float factor` forces.
#[expect(
    clippy::cast_precision_loss,
    reason = "the base rate is 60 FE, exactly representable as a float"
)]
#[must_use]
pub fn generator_rf_per_tick(infused: i32) -> i32 {
    let bonus = FE_PER_TICK as f32 * infused_factor(infused);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "upstream casts (long)(rf * factor) with factor in 0..1"
    )]
    let bonus = bonus as i64;
    FE_PER_TICK.saturating_add(i32::try_from(bonus).unwrap_or(i32::MAX))
}

/// The burn `handlePowerGeneration` starts: `burning += (int)(burning * factor / 2.0f)`, after the
/// coal block's `×9`. Single precision and a truncating cast, as upstream's `float factor` forces.
#[expect(
    clippy::cast_precision_loss,
    reason = "a burn is at most 5,400 ticks, exactly representable as a float"
)]
#[must_use]
pub fn infused_burn_ticks(fuel: Fuel, infused: i32) -> u32 {
    let base = fuel.burn_ticks();
    let bonus = (base as f32) * infused_factor(infused) / 2.0f32;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "factor is in 0..1, so the bonus is at most 2,700 ticks"
    )]
    let bonus = bonus as u32;
    base.saturating_add(bonus)
}

/// The unit a menu data slot carries the generator's numbers in. The wire's
/// `ClientboundContainerSetDataPacket` value is a short (`horizon-protocol`
/// `ContainerSetData { value: i16 }`), and the buffer is 500,000 FE, so the menu sends
/// `energy / 32` and `capacity / 32` (the `rftoolsbase` machine-menu precedent).
pub const MENU_SCALE: i32 = 32;

/// The menu data `[energy / 32, capacity / 32]` the coal generator's screen draws its energy bar
/// from. Upstream's `GuiCoalGenerator` feeds its `EnergyBar` from the block entity's synced
/// storage; this pin has no block-entity data sync, so the menu's data slots carry the same
/// numbers (the `rftoolsbase` machine does the same).
#[must_use]
pub fn energy_menu_data(energy: i32, capacity: i32) -> [i32; 2] {
    [energy.max(0) / MENU_SCALE, capacity.max(0) / MENU_SCALE]
}

/// The FE a menu data slot displays: the slot's `i16` unit scaled back by [`MENU_SCALE`], never
/// negative and never past the buffer.
#[must_use]
pub fn displayed_energy(slot: i32, capacity: i32) -> i32 {
    slot.max(0).saturating_mul(MENU_SCALE).min(capacity.max(0))
}

/// The filled height of an `height`-pixel vertical energy bar: McJtyLib's `EnergyBar` fills
/// `energy * height / maxEnergy` from the bottom in integer arithmetic, 0 for no capacity or no
/// bar, clamped to the bar's height.
#[must_use]
pub fn energy_bar_height(displayed: i32, capacity: i32, height: i32) -> i32 {
    if capacity <= 0 || height <= 0 {
        return 0;
    }
    let filled = i64::from(displayed.max(0)) * i64::from(height) / i64::from(capacity);
    i32::try_from(filled.clamp(0, i64::from(height))).unwrap_or(height)
}

/// The FE one tick of holding an endergenic pearl costs at a given infusion
/// (`EndergenicTileEntity.java:353`, `1.21_neo` @ `e44463ca`):
/// `rf = (long)(rf * (3.0f - factor) / 3.0f)` with `rf = rfToHoldPearl` (500).
/// Single precision and a truncating cast, as upstream's `float factor` forces.
#[expect(
    clippy::cast_precision_loss,
    reason = "upstream's rfToHoldPearl is 500, exactly representable as a float"
)]
#[must_use]
pub fn endergenic_hold_cost(infused: i32) -> i32 {
    let cost = RF_TO_HOLD as f32 * (3.0f32 - infused_factor(infused)) / 3.0f32;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "upstream casts (long)(rf * (3 - factor) / 3) with factor in 0..1"
    )]
    let cost = cost as i64;
    i32::try_from(cost).unwrap_or(i32::MAX)
}

/// The FE a pearl arriving at `mode`/`age` pays at a given infusion
/// (`EndergenicTileEntity.java:578-579`, the same commit): two truncations,
/// `(long)(rfPerHit[mode] * powergenFactor)` then `(long)(rf * (factor + 2.0f) / 2.0f)`,
/// before the age bonus. Factor 1 at mode 1 is **300**, not 600: the `x2` is
/// powergenFactor, applied once.
#[expect(
    clippy::cast_precision_loss,
    reason = "the table's biggest value times powergenFactor is 25,600, exact as a float"
)]
#[must_use]
pub fn endergenic_pearl_gain(mode: i32, age: i32, infused: i32) -> i32 {
    if mode <= IDLE || mode > MAX_CHARGE {
        return 0;
    }
    let index = usize::try_from(mode).unwrap_or(0);
    let table = RF_PER_HIT.get(index).copied().unwrap_or(0);
    // :578 - `long rf = (long)(rfPerHit[chargingMode] * powergenFactor.get());`
    let base = table * POWERGEN_FACTOR;
    // :579 - `rf = (long)(rf * (infusable.getInfusedFactor() + 2.0f) / 2.0f);`
    let scaled = base as f32 * (infused_factor(infused) + 2.0f32) / 2.0f32;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "upstream casts (long)(rf * (factor + 2) / 2) with factor in 0..1"
    )]
    let scaled = scaled as i64;
    let mut rf = i32::try_from(scaled).unwrap_or(i32::MAX);
    // The age bonus is applied after the infusion step, exactly as upstream's lines 581-586.
    let bonus = (age.max(0) * AGE_STEP).min(AGE_CAP);
    rf += rf * bonus / 100;
    rf
}

/// What the generator offers the charge-slot item this tick (upstream
/// `handleChargingItem`: `min(CHARGEITEMPERTICK, storedPower)`, then the item's
/// own handler caps it at its remaining room).
#[must_use]
pub fn charge_step(stored: i32, room: i32) -> i32 {
    stored.min(CHARGE_PER_TICK).min(room.max(0)).max(0)
}

/// Coal (`Items.COAL`).
pub const COAL: &str = "minecraft:coal";
/// Charcoal (`Items.CHARCOAL`).
pub const CHARCOAL: &str = "minecraft:charcoal";
/// A coal block (`Items.COAL_BLOCK`) — one item, nine coals' worth of burn.
pub const COAL_BLOCK: &str = "minecraft:coal_block";

/// The three items `CoalGeneratorTileEntity.isValidFuel` accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fuel {
    /// One coal.
    Coal,
    /// One charcoal — the same burn as coal.
    Charcoal,
    /// One coal block: nine times a coal's burn.
    CoalBlock,
}

impl Fuel {
    /// The fuel `item` is, or `None` for anything the generator refuses.
    ///
    /// Upstream's test is the item, not the `minecraft:coals` tag: a modded coal-named thing is
    /// not fuel unless it *is* one of the three items.
    #[must_use]
    pub fn of(item: &str) -> Option<Self> {
        match item {
            COAL => Some(Self::Coal),
            CHARCOAL => Some(Self::Charcoal),
            COAL_BLOCK => Some(Self::CoalBlock),
            _ => None,
        }
    }

    /// How many ticks one item of this fuel burns for.
    #[must_use]
    pub fn burn_ticks(self) -> u32 {
        match self {
            Self::Coal | Self::Charcoal => TICKS_PER_COAL,
            Self::CoalBlock => COAL_BLOCK_TICKS,
        }
    }

    /// The item id this fuel is, for the readout and the tests.
    #[must_use]
    pub const fn item(self) -> &'static str {
        match self {
            Self::Coal => COAL,
            Self::Charcoal => CHARCOAL,
            Self::CoalBlock => COAL_BLOCK,
        }
    }
}

/// The redstone mode McJtyLib's `BaseBEData` carries as `rsMode`: whether a redstone signal is
/// ignored, stops the machine, or starts it. The coal generator declares
/// `needsRedstoneMode() = true` (`CoalGeneratorTileEntity.java:109`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RedstoneMode {
    /// `REDSTONE_IGNORED`: the machine always runs (upstream's default).
    #[default]
    Ignored,
    /// `REDSTONE_OFFREQUIRED`: the machine runs only while unpowered.
    Off,
    /// `REDSTONE_ONREQUIRED`: the machine runs only while powered.
    On,
}

impl RedstoneMode {
    /// The three modes, in upstream's declaration order.
    pub const ALL: [Self; 3] = [Self::Ignored, Self::Off, Self::On];

    /// The name upstream's `StringRepresentable` codec writes (`BaseBEData.rsMode`).
    #[must_use]
    pub const fn saved(self) -> &'static str {
        match self {
            Self::Ignored => "Ignored",
            Self::Off => "Off",
            Self::On => "On",
        }
    }

    /// The word `/rftoolspower redstone-mode` accepts.
    #[must_use]
    pub const fn command_name(self) -> &'static str {
        match self {
            Self::Ignored => "ignored",
            Self::Off => "off",
            Self::On => "on",
        }
    }

    /// The mode a saved string names (exact, as the codec writes it).
    #[must_use]
    pub fn parse_saved(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.saved() == text)
    }

    /// The mode a command word names (case-insensitive).
    #[must_use]
    pub fn parse_command(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|mode| mode.command_name().eq_ignore_ascii_case(text))
    }

    /// Whether the machine may run with this redstone input: McJtyLib's `isMachineEnabled`
    /// (`GenericTileEntity.java:149-160`) - ignored always runs; `Off` refuses while powered,
    /// `On` while unpowered.
    #[must_use]
    pub const fn enabled(self, powered: bool) -> bool {
        match self {
            Self::Ignored => true,
            Self::Off => !powered,
            Self::On => powered,
        }
    }

    /// The mode's index in [`Self::ALL`], the value a menu data slot carries.
    #[must_use]
    pub const fn ordinal(self) -> i32 {
        match self {
            Self::Ignored => 0,
            Self::Off => 1,
            Self::On => 2,
        }
    }

    /// The mode a menu data slot names, `None` for a foreign value.
    #[must_use]
    pub fn from_ordinal(id: i32) -> Option<Self> {
        usize::try_from(id)
            .ok()
            .and_then(|index| Self::ALL.get(index).copied())
    }

    /// The mode a press on the GUI's redstone widget brings next (upstream's choice widget
    /// cycles its choices in declaration order).
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Ignored => Self::Off,
            Self::Off => Self::On,
            Self::On => Self::Ignored,
        }
    }

    /// The two-letter caption the redstone widget draws.
    #[must_use]
    pub const fn short(self) -> &'static str {
        match self {
            Self::Ignored => "IG",
            Self::Off => "OF",
            Self::On => "ON",
        }
    }
}

/// What the generator's saved compound holds: `energy`, `burn` and `burn_max`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Generator {
    /// Stored FE, 0…[`CAPACITY`].
    pub energy: i32,
    /// Ticks of burn left.
    pub burn: u32,
    /// The burn the current fuel started with (the burn bar's denominator).
    pub burn_max: u32,
}

impl Generator {
    /// An empty generator.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            energy: 0,
            burn: 0,
            burn_max: 0,
        }
    }

    /// Whether it is burning right now.
    #[must_use]
    pub const fn burning(&self) -> bool {
        self.burn > 0
    }

    /// The block's `lit` state: burning, and enabled (upstream's `isWorking`:
    /// `burning > 0 && isMachineEnabled()`, `CoalGeneratorTileEntity.java:167-169`).
    #[must_use]
    pub const fn lit(&self, enabled: bool) -> bool {
        self.burning() && enabled
    }

    /// One server tick of generation, only while the machine is enabled: upstream's `tickServer`
    /// returns before `handlePowerGeneration` when `isMachineEnabled()` is false
    /// (`CoalGeneratorTileEntity.java:123-133`), so a disabled generator neither spends burn nor
    /// makes FE.
    pub fn tick_enabled(&mut self, enabled: bool, infused: i32) -> i32 {
        if enabled {
            self.tick_infused(infused)
        } else {
            0
        }
    }

    /// Light one fuel item, only while the machine is enabled: the load lives inside the gated
    /// `handlePowerGeneration`, so a disabled generator never eats coal.
    pub fn load_enabled(&mut self, enabled: bool, fuel: Fuel, infused: i32) -> bool {
        enabled && self.load_infused(fuel, infused)
    }

    /// Whether the tick should take one item from the fuel slot: upstream loads fuel only when
    /// nothing is burning, and does not consult the buffer (a full generator still eats coal).
    #[must_use]
    pub const fn wants_fuel(&self) -> bool {
        !self.burning()
    }

    /// Light one item of fuel with no infusion. False when it is already burning (one item at a time).
    pub fn load(&mut self, fuel: Fuel) -> bool {
        self.load_infused(fuel, 0)
    }

    /// Light one item of fuel at a given infusion level (upstream's `burning +=
    /// (int)(burning * factor / 2.0f)` on the `else if` branch that loads fuel).
    pub fn load_infused(&mut self, fuel: Fuel, infused: i32) -> bool {
        if self.burning() {
            return false;
        }
        self.burn = infused_burn_ticks(fuel, infused);
        self.burn_max = self.burn;
        true
    }

    /// One server tick with no infusion: spend a tick of burn and store [`FE_PER_TICK`], never past
    /// the capacity. Returns the FE actually stored (0 when nothing burned or the buffer was full).
    pub fn tick(&mut self) -> i32 {
        self.tick_infused(0)
    }

    /// One server tick at a given infusion level, storing `getRfPerTick()` FE.
    pub fn tick_infused(&mut self, infused: i32) -> i32 {
        if self.burn == 0 {
            return 0;
        }
        self.burn -= 1;
        let before = self.energy;
        self.energy = clamp_energy(self.energy.saturating_add(generator_rf_per_tick(infused)));
        self.energy - before
    }
}

/// An amount clamped into the buffer's range.
#[must_use]
pub fn clamp_energy(energy: i32) -> i32 {
    energy.clamp(0, CAPACITY)
}

/// The fuel-slot contents a broken generator's item carries beside its
/// store (slice 31, Gaps item 8): the slot's item id and count, encoded
/// only for a real fuel in a nonempty stack of at most one slotful (64).
#[must_use]
pub fn fuel_payload(item: &str, count: u32) -> Option<(&str, u32)> {
    (Fuel::of(item).is_some() && (1..=64).contains(&count)).then_some((item, count))
}

/// The fuel a placed generator restores into its empty fuel slot from the
/// payload its item carried: a real fuel with a positive count, clamped
/// to one slotful; anything else (absent, zero, doctored) restores nothing.
#[must_use]
pub fn fuel_restored(item: &str, count: i32) -> Option<(&str, u32)> {
    let count = u32::try_from(count).ok()?;
    fuel_payload(item, count.min(64))
}

/// The most items one generator container slot carries (vanilla's stack size).
pub const SLOT_MAX: u32 = 64;

/// The count a broken generator's item carries for one container slot
/// (slice 34, Gaps item 8's remainder): the slot's nonempty stack count,
/// capped at one slotful. An empty slot carries nothing.
#[must_use]
pub fn slot_payload(count: u32) -> Option<u32> {
    (1..=SLOT_MAX).contains(&count).then_some(count)
}

/// The count a placed generator restores into an empty slot from the payload
/// its item carried: a positive count clamped to one slotful; zero or an
/// absent payload restores nothing.
#[must_use]
pub fn slot_restored(count: u32) -> Option<u32> {
    slot_payload(count.min(SLOT_MAX))
}

/// The generator a saved compound describes, with a doctored value clamped the way upstream's
/// `GenericEnergyStorage.load` and the burn counter's own range do.
#[must_use]
pub fn restored(energy: i32, burn: i32, burn_max: i32) -> Generator {
    let burn = u32::try_from(burn).unwrap_or(0).min(MAX_BURN);
    let burn_max = if burn == 0 {
        0
    } else {
        u32::try_from(burn_max).unwrap_or(0).clamp(burn, MAX_BURN)
    };
    Generator {
        energy: clamp_energy(energy),
        burn,
        burn_max,
    }
}

/// Whether a broken generator's item must carry the store: anything held is worth keeping
/// (upstream's loot table copies its energy and burn components unconditionally; the port moves
/// them only when there is something to move, so an idle generator drops a plain item).
#[must_use]
pub const fn carried(state: &Generator) -> bool {
    state.energy > 0 || state.burn > 0
}

/// The coal generator's menu data slots, in the menu's order: the energy bar's
/// `[energy / 32, capacity / 32]` and the redstone widget's mode ordinal (upstream's
/// `GuiCoalGenerator` reads `getRSMode().ordinal()` for its `ImageChoiceLabel`).
pub const GENERATOR_MENU_DATA: usize = 3;
/// Where the redstone mode rides in the generator menu's data slots (the last one).
pub const GENERATOR_DATA_REDSTONE: usize = GENERATOR_MENU_DATA - 1;

/// The coal generator's menu data slots from its saved state (the tick writes them, the screen
/// draws them and `info` prints them).
#[must_use]
pub fn generator_menu_data(state: &Generator, mode: RedstoneMode) -> [i32; GENERATOR_MENU_DATA] {
    let [energy, capacity] = energy_menu_data(state.energy, CAPACITY);
    let mut data = [0; GENERATOR_MENU_DATA];
    data[0] = energy;
    data[1] = capacity;
    data[GENERATOR_DATA_REDSTONE] = mode.ordinal();
    data
}

/// The redstone mode a generator menu's data slots carry; an absent or foreign slot reads
/// `Ignored` (a fresh machine).
#[must_use]
pub fn generator_redstone(data: &[i32]) -> RedstoneMode {
    data.get(GENERATOR_DATA_REDSTONE)
        .copied()
        .and_then(RedstoneMode::from_ordinal)
        .unwrap_or_default()
}

/// One pressable control of the coal generator's screen (`GuiCoalGenerator.init`): the
/// `redstone` choice widget at `(154, 46, 16, 16)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeneratorGuiButton {
    /// `redstone`: cycles the machine's redstone mode.
    Redstone,
}

impl GeneratorGuiButton {
    /// Every control, in id order.
    pub const ALL: [Self; 1] = [Self::Redstone];

    /// The menu button id the screen sends for this control.
    #[must_use]
    pub const fn id(self) -> i32 {
        match self {
            Self::Redstone => 0,
        }
    }

    /// The control a menu button id names, `None` for a foreign id.
    #[must_use]
    pub fn from_id(id: i32) -> Option<Self> {
        usize::try_from(id)
            .ok()
            .and_then(|index| Self::ALL.get(index).copied())
    }

    /// The control's rectangle in the screen, window-relative (`coalgenerator.gui`).
    #[must_use]
    pub const fn rect(self) -> [f32; 4] {
        match self {
            Self::Redstone => [154.0, 46.0, 16.0, 16.0],
        }
    }

    /// The control under a window-relative point, `None` outside every rectangle.
    #[must_use]
    pub fn at(point: [f32; 2]) -> Option<Self> {
        Self::ALL.into_iter().find(|button| {
            let [x, y, w, h] = button.rect();
            point[0] >= x && point[0] < x + w && point[1] >= y && point[1] < y + h
        })
    }
}

/// Apply a press on one of the coal generator screen's controls: the redstone widget cycles
/// the mode (`Ignored -> Off -> On -> Ignored`).
pub fn generator_press(mode: &mut RedstoneMode, button: GeneratorGuiButton) {
    match button {
        GeneratorGuiButton::Redstone => *mode = mode.next(),
    }
}

// ---------------------------------------------------------------------------
// The power monitor (`PowerMonitorTileEntity`)
// ---------------------------------------------------------------------------

/// The steps the monitor's level adds above an empty store (upstream's `stored * 5 / max`).
pub const LEVEL_STEPS: u32 = 5;
/// The highest level a monitor shows; upstream clamps the ratio to 1..=5.
pub const MAX_LEVEL: i32 = 5;
/// Ticks between two observations (upstream's `counter = 20`).
pub const OBSERVE_TICKS: u32 = 20;
/// The band's scale: percentages, as upstream's GUI reads them (`stored * 100 / max`).
pub const PERCENT: u32 = 100;

/// The monitor's saved state: the level it shows, its alarm band and the tick counter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Monitor {
    /// The level the `level` block state mirrors, 0…[`MAX_LEVEL`].
    pub level: i32,
    /// The band's lower percentage; both 0 is upstream's unconfigured default.
    pub minimum: i32,
    /// The band's upper percentage.
    pub maximum: i32,
    /// Whether the band held at the last observation (the `lit` state and the signal).
    pub alarm: bool,
    /// Ticks left until the next observation.
    pub counter: u32,
}

impl Monitor {
    /// A fresh monitor: level 0, band 0..0 (unset), no alarm, an observation due in 20 ticks.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            level: 0,
            minimum: 0,
            maximum: 0,
            alarm: false,
            counter: OBSERVE_TICKS,
        }
    }

    /// The level upstream's tick sets: `1 + stored * 5 / capacity`, clamped to 1…=5, and 0 when
    /// the target has no capacity (upstream leaves the ratio at 0 when `maxEnergy <= 0`).
    #[must_use]
    pub fn ratio(stored: u32, capacity: u32) -> i32 {
        if capacity == 0 {
            return 0;
        }
        // u64: `stored * 5` overflows a u32 for a doctored store above ~859 million FE.
        let steps = u64::from(stored) * u64::from(LEVEL_STEPS) / u64::from(capacity);
        i32::try_from(1 + steps)
            .unwrap_or(MAX_LEVEL)
            .clamp(1, MAX_LEVEL)
    }

    /// The percentage upstream's alarm compares: `stored * 100 / capacity`, 0 with no capacity.
    #[must_use]
    pub fn percentage(stored: u32, capacity: u32) -> i32 {
        if capacity == 0 {
            return 0;
        }
        i32::try_from(u64::from(stored) * u64::from(PERCENT) / u64::from(capacity))
            .unwrap_or(i32::MAX)
    }

    /// Whether a band is configured. A band of 0..0 is upstream's unconfigured default; with no
    /// GUI in this slice the port reads it as "no alarm" rather than "alarm at exactly 0 %".
    #[must_use]
    pub const fn band_set(minimum: i32, maximum: i32) -> bool {
        !(minimum == 0 && maximum == 0)
    }

    /// Whether `stored` of `capacity` is inside the band.
    #[must_use]
    pub fn alarm(stored: u32, capacity: u32, minimum: i32, maximum: i32) -> bool {
        if capacity == 0 || !Self::band_set(minimum, maximum) {
            return false;
        }
        let percentage = Self::percentage(stored, capacity);
        percentage >= minimum && percentage <= maximum
    }

    /// A monitor a saved compound describes, with every doctored value clamped.
    #[must_use]
    pub fn restored(level: i32, minimum: i32, maximum: i32, alarm: bool, counter: u32) -> Self {
        let level = level.clamp(0, MAX_LEVEL);
        let minimum = minimum.clamp(0, PERCENT as i32);
        let maximum = maximum.clamp(0, PERCENT as i32);
        let (minimum, maximum) = if minimum <= maximum {
            (minimum, maximum)
        } else {
            (maximum, minimum)
        };
        Self {
            // A saved alarm flag under no level describes nothing; the next observation sets it.
            alarm: alarm && level > 0,
            level,
            minimum,
            maximum,
            counter: counter.clamp(1, OBSERVE_TICKS),
        }
    }

    /// One server tick: count down; true when this tick is an observation and the counter reset.
    pub fn tick(&mut self) -> bool {
        self.counter = self.counter.saturating_sub(1);
        if self.counter == 0 {
            self.counter = OBSERVE_TICKS;
            true
        } else {
            false
        }
    }

    /// Apply one observation: `None` when the facing block has no energy capability (upstream's
    /// `setInvalid`), else its store and capacity. Returns whether the level or the alarm changed.
    pub fn observe(&mut self, target: Option<(u32, u32)>) -> bool {
        let before = (self.level, self.alarm);
        match target {
            None => {
                self.level = 0;
                self.alarm = false;
            }
            Some((stored, capacity)) => {
                self.level = Self::ratio(stored, capacity);
                self.alarm = Self::alarm(stored, capacity, self.minimum, self.maximum);
            }
        }
        (self.level, self.alarm) != before
    }
}

// ---------------------------------------------------------------------------
// The power monitor's GUI (`GuiPowerMonitor`)
// ---------------------------------------------------------------------------

/// The monitor screen's window, upstream's `imageWidth`/`imageHeight` (256 x 50).
pub const MONITOR_SCREEN: [f32; 2] = [256.0, 50.0];

/// Each band slider's track in the monitor window, `[x, y, width, height]` in GUI pixels, in
/// [`Band::ALL`] order. Upstream lays the widgets out at runtime (McJtyLib panels, not a `.gui`
/// file), so the exact rectangles are this port's reading of that layout: the window is
/// 256 x 50, the `Min:`/`Max:` labels 30 wide at x 8, the track from x 40 to 212, and the value
/// label at 216 (upstream's 30-wide scrollable label).
pub const MONITOR_TRACKS: [[f32; 4]; 2] = [[40.0, 14.0, 172.0, 10.0], [40.0, 28.0, 172.0, 10.0]];

/// The highest band percentage: upstream's slider `realMaximum(100)`.
pub const BAND_MAX: i32 = PERCENT as i32;
/// Where the maximum slider's button ids start: the minimum's are its value, 0…[`BAND_MAX`].
const MAXIMUM_BUTTON: i32 = 1000;
/// The highest maximum-slider button id.
const MAXIMUM_BUTTON_END: i32 = MAXIMUM_BUTTON + BAND_MAX;

/// A band slider: the alarm band's lower or upper percentage (`PowerMonitorData.minimum` /
/// `maximum`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    /// The band's lower edge.
    Minimum,
    /// The band's upper edge.
    Maximum,
}

impl Band {
    /// Both sliders, in the order upstream's GUI builds them.
    pub const ALL: [Band; 2] = [Band::Minimum, Band::Maximum];

    /// This slider's index in [`Monitor::menu_data`]: the level is 0, then the band.
    #[must_use]
    pub const fn data_index(self) -> usize {
        match self {
            Band::Minimum => 1,
            Band::Maximum => 2,
        }
    }

    /// The label the screen prints before the track.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Band::Minimum => "Min:",
            Band::Maximum => "Max:",
        }
    }
}

impl Monitor {
    /// The menu's data slots as the screen reads them: the level, then the band
    /// (upstream's `PowerMonitorData(rflevel, minimum, maximum)`).
    #[must_use]
    pub fn menu_data(&self) -> [i32; 3] {
        [self.level, self.minimum, self.maximum]
    }

    /// This monitor with one band slider at `value`: clamped to 0…=[`BAND_MAX`] and kept
    /// ordered (`restored`'s rule, so the saved band and the read-back agree).
    #[must_use]
    pub fn with_band(self, band: Band, value: i32) -> Self {
        let value = value.clamp(0, BAND_MAX);
        let (minimum, maximum) = match band {
            Band::Minimum => (value, self.maximum),
            Band::Maximum => (self.minimum, value),
        };
        let (minimum, maximum) = if minimum <= maximum {
            (minimum, maximum)
        } else {
            (maximum, minimum)
        };
        Self {
            minimum,
            maximum,
            ..self
        }
    }
}

/// The band slider a click at `at` (GUI pixels in the monitor window) names, and the value its
/// x position sets: a press anywhere on a track moves the knob there, as vanilla's slider does.
#[must_use]
pub fn band_at(at: [f32; 2]) -> Option<(Band, i32)> {
    if !(0.0..MONITOR_SCREEN[0]).contains(&at[0]) || !(0.0..MONITOR_SCREEN[1]).contains(&at[1]) {
        return None;
    }
    for (index, track) in MONITOR_TRACKS.iter().enumerate() {
        let [x, y, width, height] = *track;
        if (x..=x + width).contains(&at[0]) && (y..=y + height).contains(&at[1]) {
            let fraction = (at[0] - x) / width;
            let value = (fraction * BAND_MAX as f32).round() as i32;
            return Some((Band::ALL[index], value.clamp(0, BAND_MAX)));
        }
    }
    None
}

/// The menu button id a band slider press sends: the slider's index in the thousands and the
/// value under it, so the server can tell the two apart.
#[must_use]
pub fn band_button(band: Band, value: i32) -> i32 {
    let base = match band {
        Band::Minimum => 0,
        Band::Maximum => MAXIMUM_BUTTON,
    };
    base + value.clamp(0, BAND_MAX)
}

/// Decode a band button id; `None` for any other button.
#[must_use]
pub fn band_button_value(id: i32) -> Option<(Band, i32)> {
    match id {
        0..=BAND_MAX => Some((Band::Minimum, id)),
        MAXIMUM_BUTTON..=MAXIMUM_BUTTON_END => Some((Band::Maximum, id - MAXIMUM_BUTTON)),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// The power level (`PowerLevelTileEntity`)
// ---------------------------------------------------------------------------

/// The steps the power level's reading takes across the whole store (upstream's `stored * 10`).
pub const POWER_LEVEL_STEPS: u32 = 10;
/// The highest a power level shows; upstream clamps the ratio to 0..=9.
pub const MAX_POWER_LEVEL: i32 = 9;
/// Ticks before a fresh power level's first observation (upstream's `counter = 20` field).
pub const FIRST_POWER_OBSERVE_TICKS: u32 = 20;
/// Ticks between two observations after the first (upstream resets `counter = 10`).
pub const POWER_OBSERVE_TICKS: u32 = 10;

/// The power level's saved state: the ratio it shows and the tick counter (upstream keeps both
/// in the tile entity; the counter is saved here because the tick reply discards payload edits
/// that are not reported as changed).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PowerLevel {
    /// The ratio the `power` block state mirrors and the redstone output answers, 0…=9.
    pub power: i32,
    /// Ticks left until the next observation.
    pub counter: u32,
}

impl PowerLevel {
    /// A fresh power level: ratio 0, and its first observation due in 20 ticks.
    #[must_use]
    pub fn new() -> Self {
        Self {
            power: 0,
            counter: FIRST_POWER_OBSERVE_TICKS,
        }
    }

    /// The ratio upstream's tick sets: `stored * 10 / capacity` in integer arithmetic, clamped
    /// to 0…=9, and 0 when the target has no capacity (upstream leaves the ratio at 0 when
    /// `maxEnergy <= 0`). At 250,000 of 500,000 FE this is **5**, not 4.
    #[must_use]
    pub fn ratio(stored: u32, capacity: u32) -> i32 {
        if capacity == 0 {
            return 0;
        }
        // u64: `stored * 10` overflows a u32 for a doctored store above ~429 million FE.
        let steps = u64::from(stored) * u64::from(POWER_LEVEL_STEPS) / u64::from(capacity);
        i32::try_from(steps)
            .unwrap_or(MAX_POWER_LEVEL)
            .clamp(0, MAX_POWER_LEVEL)
    }

    /// A power level a saved compound describes, with every doctored value clamped.
    #[must_use]
    pub fn restored(power: i32, counter: u32) -> Self {
        Self {
            power: power.clamp(0, MAX_POWER_LEVEL),
            counter: counter.clamp(1, FIRST_POWER_OBSERVE_TICKS),
        }
    }

    /// One server tick: count down; true when this tick is an observation and the counter reset.
    /// The first observation lands at [`FIRST_POWER_OBSERVE_TICKS`], later ones every
    /// [`POWER_OBSERVE_TICKS`] (upstream's field starts at 20 and is reset to 10).
    pub fn tick(&mut self) -> bool {
        self.counter = self.counter.saturating_sub(1);
        if self.counter == 0 {
            self.counter = POWER_OBSERVE_TICKS;
            true
        } else {
            false
        }
    }

    /// Apply one observation: `None` when the facing block has no energy capability (upstream's
    /// `setRedstoneState(this, 0)`), else its store and capacity. Returns whether the ratio
    /// changed.
    pub fn observe(&mut self, target: Option<(u32, u32)>) -> bool {
        let before = self.power;
        self.power = target.map_or(0, |(stored, capacity)| Self::ratio(stored, capacity));
        self.power != before
    }
}

/// What one neighbour of the generator is offered this tick: `min(stored, send)`.
#[must_use]
pub fn send_amount(stored: i32, send_per_tick: i32) -> u32 {
    u32::try_from(stored.max(0).min(send_per_tick.max(0))).unwrap_or(0)
}

// ---------------------------------------------------------------------------
// The powercell (`PowerCellTileEntity`, `PowerCellBlock`, `PowerCellConfig`)
// ---------------------------------------------------------------------------

/// The most blocks upstream lets one powercell network hold (`networkMax`, `9*9*9`); a larger
/// network is `!isValid()` and takes nothing in and gives nothing out.
pub const NETWORK_MAX: usize = 9 * 9 * 9;
/// The extra a network's throughput gains per extra cell, in percent (`rfPerTickScale`, `0.25`).
pub const SCALE_PERCENT: u32 = 25;

/// A powercell's tier (`data/Tier.java`), read from the block's own id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// `rftoolspower:cell1`.
    One,
    /// `rftoolspower:cell2`.
    Two,
    /// `rftoolspower:cell3`.
    Three,
}

impl Tier {
    /// The tier a cell block is, or `None` for a block that is not a powercell.
    #[must_use]
    pub fn of_block(block: &str) -> Option<Self> {
        match block {
            "rftoolspower:cell1" => Some(Self::One),
            "rftoolspower:cell2" => Some(Self::Two),
            "rftoolspower:cell3" => Some(Self::Three),
            _ => None,
        }
    }

    /// The tier's saved digit (`Tier.getSuffix`: 1, 2, 3), also the readout's `tier=`.
    #[must_use]
    pub const fn suffix(self) -> u8 {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
        }
    }

    /// One cell's capacity: `tierNMaxRF` (500,000 / 4,000,000 / 20,000,000).
    #[must_use]
    pub const fn capacity(self) -> i32 {
        match self {
            Self::One => 500_000,
            Self::Two => 4_000_000,
            Self::Three => 20_000_000,
        }
    }

    /// The most one side of one cell moves a tick: `tierNMaxRFPerTick` (250 / 1,000 / 4,000).
    #[must_use]
    pub const fn per_side(self) -> i32 {
        match self {
            Self::One => 250,
            Self::Two => 1_000,
            Self::Three => 4_000,
        }
    }
}

/// A cell face's mode (`data/SideType.java`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideMode {
    /// Takes nothing in and gives nothing out (`NONE`, upstream's default on every fresh face).
    None,
    /// Takes FE in from the block on that face (`INPUT`).
    Input,
    /// Gives FE out to the block on that face (`OUTPUT`).
    Output,
}

impl SideMode {
    /// The mode as a command and the readout spell it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Input => "input",
            Self::Output => "output",
        }
    }

    /// The mode a word spells (`none`/`input`/`output`, case-insensitive).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.to_ascii_lowercase().as_str() {
            "none" => Some(Self::None),
            "input" => Some(Self::Input),
            "output" => Some(Self::Output),
            _ => None,
        }
    }

    /// Upstream's saved digit for the mode (`SideType.ordinal()`: NONE 0, OUTPUT 1, INPUT 2).
    #[must_use]
    const fn digit(self) -> char {
        match self {
            Self::None => '0',
            Self::Output => '1',
            Self::Input => '2',
        }
    }

    /// The mode a saved digit spells.
    #[must_use]
    fn of_digit(digit: char) -> Option<Self> {
        match digit {
            '0' => Some(Self::None),
            '1' => Some(Self::Output),
            '2' => Some(Self::Input),
            _ => None,
        }
    }

    /// What the smart wrench's right click makes of this mode (`PowerCellTileEntity.toggleMode`:
    /// NONE → INPUT → OUTPUT → NONE).
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::None => Self::Input,
            Self::Input => Self::Output,
            Self::Output => Self::None,
        }
    }
}

/// A cell's six face modes, by `Direction` number: 0 down, 1 up, 2 north, 3 south, 4 west,
/// 5 east — vanilla's enum order, which upstream indexes with `side.ordinal()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sides([SideMode; 6]);

impl Sides {
    /// A fresh cell: every face `NONE`, upstream's `modes` initialiser.
    #[must_use]
    pub const fn fresh() -> Self {
        Self([SideMode::None; 6])
    }

    /// The mode of one face; a face number out of range reads `NONE`.
    #[must_use]
    pub fn get(self, face: usize) -> SideMode {
        self.0.get(face).copied().unwrap_or(SideMode::None)
    }

    /// Set one face's mode. False (and nothing changed) for a face number out of range.
    pub fn set(&mut self, face: usize, mode: SideMode) -> bool {
        let Some(slot) = self.0.get_mut(face) else {
            return false;
        };
        *slot = mode;
        true
    }

    /// Whether any face gives FE out — upstream's `outputCount > 0`, which is what makes the
    /// block tick a send at all.
    #[must_use]
    pub fn any_output(self) -> bool {
        self.0.contains(&SideMode::Output)
    }

    /// How many faces give FE out.
    #[must_use]
    pub fn output_count(self) -> usize {
        self.0
            .iter()
            .filter(|mode| **mode == SideMode::Output)
            .count()
    }

    /// The modes a saved compound's `mode` string holds: upstream writes one digit per face in
    /// `Direction` order (`saveClientDataToNBT`) and needs six of them; anything else is a fresh
    /// cell's six `NONE`s.
    #[must_use]
    pub fn from_saved(text: &str) -> Self {
        let mut sides = Self::fresh();
        let digits: Vec<char> = text.chars().collect();
        if digits.len() != 6 {
            return sides;
        }
        for (face, digit) in digits.into_iter().enumerate() {
            // One unreadable digit is a doctored string; do not half-apply it.
            let Some(mode) = SideMode::of_digit(digit) else {
                return Self::fresh();
            };
            sides.0[face] = mode;
        }
        sides
    }

    /// The saved form: one digit per face, upstream's own six-character string.
    #[must_use]
    pub fn to_saved(self) -> String {
        self.0.into_iter().map(SideMode::digit).collect()
    }

    /// The modes as the readout prints them, in face order.
    #[must_use]
    pub fn names(self) -> String {
        self.0
            .into_iter()
            .map(SideMode::name)
            .collect::<Vec<_>>()
            .join(",")
    }
}

/// One cell of a network, as the rules need it: its tier and its own stored FE.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    /// The cell's tier.
    pub tier: Tier,
    /// The cell's own store, 0…[`Tier::capacity`].
    pub energy: i32,
}

/// An amount clamped into one cell's range.
#[must_use]
pub fn clamped_energy(tier: Tier, energy: i32) -> i32 {
    energy.clamp(0, tier.capacity())
}

/// Whether a network of `cells` blocks is one upstream would use: `networkMax`.
#[must_use]
pub fn network_valid(cells: usize) -> bool {
    cells <= NETWORK_MAX
}

/// The most one side of a network of `cells` moves a tick: upstream's `getRfPerTickReal`,
/// `per_side + (cells - 1) * per_side * rfPerTickScale`, truncated to an integer by its `(long)`
/// cast — so a lone tier-1 cell moves 250 and a pair moves 312 (312.5 cut down).
#[must_use]
pub fn rf_per_tick(tier: Tier, cells: usize) -> u32 {
    let per_side = f64::from(tier.per_side());
    let extra = u32::try_from(cells.saturating_sub(1)).map_or(0.0, f64::from);
    let scaled = per_side + extra * per_side * f64::from(SCALE_PERCENT) / 100.0;
    // `as u64` truncates toward zero, as upstream's `(long)` cast does.
    u32::try_from(scaled as u64).unwrap_or(u32::MAX)
}

/// What the network holds, as upstream's `PowerCellNetwork.getEnergy` sums its cells' locals.
#[must_use]
pub fn stored(cells: &[Cell]) -> u64 {
    cells
        .iter()
        .map(|cell| u64::try_from(cell.energy.max(0)).unwrap_or(0))
        .sum()
}

/// What the network can hold: the sum of its cells' capacities, which is why a mixed-tier
/// network's total is the sum of each tier's own capacity.
#[must_use]
pub fn capacity(cells: &[Cell]) -> u64 {
    cells
        .iter()
        .map(|cell| u64::try_from(cell.tier.capacity()).unwrap_or(0))
        .sum()
}

/// A network total as the energy capability answers it: upstream's `getStoredPower`/
/// `getCapacity` cast to `int` with `Math.min(Integer.MAX_VALUE, …)`, so a network past 2.1
/// billion FE reads as 2,147,483,647 rather than wrapping.
#[must_use]
pub fn as_capability(total: u64) -> u32 {
    u32::try_from(total.min(i32::MAX as u64)).unwrap_or(i32::MAX as u32)
}

/// Take up to `request` into a network, the cell asked first and then the rest of the network,
/// as upstream's `receiveEnergyFacing` fills its own block and then walks the network. Capped by
/// [`rf_per_tick`] (the budget is per side, not shared between the cell's faces) and by the
/// network's free room; returns how much actually went in.
///
/// `cells[0]` is the cell that was asked, and its tier decides the budget.
pub fn receive(cells: &mut [Cell], request: u32) -> u32 {
    let Some(asked) = cells.first() else {
        return 0;
    };
    // Upstream's `network == null || !network.isValid()` guard: nothing moves at all.
    if !network_valid(cells.len()) || request == 0 {
        return 0;
    }
    let mut left = request.min(rf_per_tick(asked.tier, cells.len()));
    let mut taken = 0;
    for cell in cells.iter_mut() {
        if left == 0 {
            break;
        }
        let room = u32::try_from(cell.tier.capacity().saturating_sub(cell.energy)).unwrap_or(0);
        let put = left.min(room);
        cell.energy = cell.energy.saturating_add(i32::try_from(put).unwrap_or(0));
        left -= put;
        taken += put;
    }
    taken
}

/// Take up to `amount` out of a network, the cell asked first and then the rest, as upstream's
/// `extractEnergyFromNetwork` drains its own block before its neighbours. Returns how much came.
pub fn take(cells: &mut [Cell], amount: u32) -> u32 {
    let mut left = amount;
    let mut taken = 0;
    for cell in cells.iter_mut() {
        if left == 0 {
            break;
        }
        let got = left.min(u32::try_from(cell.energy.max(0)).unwrap_or(0));
        cell.energy -= i32::try_from(got).unwrap_or(0);
        left -= got;
        taken += got;
    }
    taken
}

// ---------------------------------------------------------------------------
// The endergenic generator (`EndergenicTileEntity`, `EndergenicConfiguration`)
// ---------------------------------------------------------------------------

/// `EndergenicConfiguration.MAXENERGY` (`endergenicMaxPower`).
pub const ENDERGENIC_CAPACITY: i32 = 5_000_000;
/// `rfToHoldPearl` (`endergenicRfHolding`): the FE one held pearl costs every tick.
pub const RF_TO_HOLD: i32 = 500;
/// `ENDERGENIC_KEEPRF` (`endergenicKeepRf`): the reserve the generator never sends out.
pub const KEEP_RF: i32 = 2_000;
/// `ENDERGENIC_SENDPERTICK` (`endergenicSendPerTick`): the most one tick offers its neighbours.
pub const SEND_PER_TICK: i32 = 20_000;
/// `powergenFactor` (default 2.0), as an integer multiplier: every hit is worth twice its table.
pub const POWERGEN_FACTOR: i32 = 2;
/// `chanceLost` (`endergenicChanceLost`): in thousandths, so 5 is upstream's 0.6 %.
pub const CHANCE_LOST: u32 = 5;
/// `EndergenicTileEntity.rfPerHit`: what a pearl that arrives at each charging mode is worth,
/// before `powergenFactor` and the age bonus. Index 0 (idle) pays nothing.
pub const RF_PER_HIT: [i32; 16] = [
    0, 100, 150, 200, 400, 800, 1_600, 3_200, 6_400, 8_000, 12_800, 8_000, 6_400, 2_500, 1_000, 100,
];
/// The last charging mode a pearl can arrive at: a generator charges 1…=15 and then goes idle
/// (`chargingMode >= 16`). This window is the mechanic — an arrival outside it is a lost pearl.
pub const MAX_CHARGE: i32 = 15;
/// `CHARGE_IDLE`: nothing is happening.
pub const IDLE: i32 = 0;
/// `CHARGE_HOLDING`: a pearl is held and paid for every tick.
pub const HOLDING: i32 = -1;
/// The longest link upstream accepts: `distance >= 5` is refused ("maximum 4").
pub const MAX_DISTANCE: i32 = 4;
/// The age bonus per pearl age step, in percent (`age * 5`).
pub const AGE_STEP: i32 = 5;
/// The age bonus's ceiling, in percent (200 % at most: `a` is clamped to 100).
pub const AGE_CAP: i32 = 100;
/// The only item a pearl injector loads (`Items.ENDER_PEARL`).
pub const PEARL: &str = "minecraft:ender_pearl";
/// The injector's buffer (`PearlInjectorTileEntity.BUFFER_SIZE`, a 9×2 grid of pearls).
pub const INJECTOR_SLOTS: usize = 9 * 2;

/// Whether a pearl injector's slot takes `item`: upstream's
/// `specific(Items.ENDER_PEARL).in()` on its whole 9×2 buffer, and the same test its
/// `takePearl` makes before firing one.
#[must_use]
pub fn injector_slot_accepts(item: &str) -> bool {
    item == PEARL
}
/// A doctored saved pearl list is clamped to this many travelling pearls (upstream's list is
/// unbounded; a broken item must not make the tick loop unbounded).
pub const MAX_PEARLS: usize = 64;
/// The statistics window's length: upstream's `ticks` starts at 100 and the averages it shows are
/// `(gained - lost) / 100` over the window that just closed (5 seconds at 20 ticks a second).
pub const WINDOW_TICKS: i32 = 100;
/// The unit the endergenic's menu data slots carry its store in: the wire's data value is an i16
/// and [`MENU_SCALE`]'s 32 overflows the 5,000,000 FE buffer (156,250), so its bar uses 160
/// (31,250 at full).
pub const ENDERGENIC_MENU_SCALE: i32 = 160;

/// One pearl in flight (`data/EndergenicPearl.java`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pearl {
    /// Ticks left before it arrives; the pearl arrives on the tick it reaches 0.
    pub ticks_left: i32,
    /// The generator it was fired at.
    pub destination: [i32; 3],
    /// How many generators it has already powered (upstream's age bonus).
    pub age: i32,
}

impl Pearl {
    /// A pearl `distance` ticks from `destination`, aged `age`.
    #[must_use]
    pub const fn new(distance: i32, destination: [i32; 3], age: i32) -> Self {
        Self {
            ticks_left: distance,
            destination,
            age,
        }
    }

    /// One tick of flight; true when it arrived.
    #[must_use]
    pub fn tick(mut self) -> (Self, bool) {
        self.ticks_left -= 1;
        (self, self.ticks_left <= 0)
    }
}

/// Why a pearl was dropped (`discardPearl`'s reasons).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loss {
    /// Fired from a generator with no destination (`"Missing destination"`).
    MissingDestination,
    /// `"Pearl arrived while holding"`.
    WhileHolding,
    /// `"Pearl arrived while idle"`.
    WhileIdle,
    /// `"Not enough energy to hold pearl"`.
    NotEnoughEnergy,
    /// `"Random pearl discard"` — the configured chance.
    Chance,
}

impl Loss {
    /// The reason as the readout spells it.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::MissingDestination => "Missing destination",
            Self::WhileHolding => "Pearl arrived while holding",
            Self::WhileIdle => "Pearl arrived while idle",
            Self::NotEnoughEnergy => "Not enough energy to hold pearl",
            Self::Chance => "Random pearl discard",
        }
    }

    /// The reason a saved string spells, for the readout of a generator that was saved after a drop.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        [
            Self::MissingDestination,
            Self::WhileHolding,
            Self::WhileIdle,
            Self::NotEnoughEnergy,
            Self::Chance,
        ]
        .into_iter()
        .find(|loss| loss.text() == text)
    }
}

/// What a tick's redstone edge asks the generator to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pulse {
    /// No rising edge.
    None,
    /// A rising edge while idle: begin charging.
    Start,
    /// A rising edge while holding: fire the held pearl.
    Fire,
}

/// Whether a tick is a rising edge, and the input state to keep (`prevIn`).
///
/// Upstream reads `powerLevel > 0 && !prevIn`; the signal is `Level.getBestNeighborSignal`.
#[must_use]
pub const fn rising_edge(prev: bool, power: i32) -> (bool, bool) {
    (power > 0 && !prev, power > 0)
}

/// The 5-second statistics window (`EndergenicTileEntity`'s `ticks`, `rfGained`, `rfLost`,
/// `pearlsLaunched`, `pearlsLost` and `chargeCounter`) and the last completed window's values its
/// GUI shows (`lastRfPerTick`, `lastPearlsLost`, `lastPearlsLaunched`, `lastChargeCounter`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndergenicStats {
    /// Ticks left in the window; upstream starts at 100 and snapshots when it goes below 0.
    pub ticks: i32,
    /// FE paid by arriving pearls this window (upstream's `rfGained`).
    pub gained: i64,
    /// FE spent holding pearls this window (upstream's `rfLost`).
    pub spent: i64,
    /// Pearls launched this window.
    pub launched: u32,
    /// Pearls lost this window.
    pub lost: u32,
    /// Charging starts this window (upstream's `chargeCounter`, the GUI's "Chances").
    pub chances: u32,
    /// The last completed window's net FE a tick: `(gained - spent) / 100`.
    pub last_rf_per_tick: i64,
    /// The last completed window's lost pearls.
    pub last_lost: i32,
    /// The last completed window's launched pearls.
    pub last_launched: i32,
    /// The last completed window's charging starts.
    pub last_chances: i32,
}

impl Default for EndergenicStats {
    fn default() -> Self {
        Self::new()
    }
}

impl EndergenicStats {
    /// A fresh window: [`WINDOW_TICKS`] to run, nothing counted yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ticks: WINDOW_TICKS,
            gained: 0,
            spent: 0,
            launched: 0,
            lost: 0,
            chances: 0,
            last_rf_per_tick: 0,
            last_lost: 0,
            last_launched: 0,
            last_chances: 0,
        }
    }

    /// One tick's countdown, `tickOnServer`'s first block: when the window closes the totals become
    /// the `last*` values the GUI shows and the accumulators reset.
    pub fn countdown(&mut self) {
        self.ticks -= 1;
        if self.ticks >= 0 {
            return;
        }
        self.last_rf_per_tick = (self.gained - self.spent) / i64::from(WINDOW_TICKS);
        self.last_lost = i32::try_from(self.lost).unwrap_or(i32::MAX);
        self.last_launched = i32::try_from(self.launched).unwrap_or(i32::MAX);
        self.last_chances = i32::try_from(self.chances).unwrap_or(i32::MAX);
        self.ticks = WINDOW_TICKS;
        self.gained = 0;
        self.spent = 0;
        self.launched = 0;
        self.lost = 0;
        self.chances = 0;
    }
}

/// The saved state of one endergenic generator (`EndergenicTileEntity`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Endergenic {
    /// Stored FE, 0…[`ENDERGENIC_CAPACITY`].
    pub energy: i32,
    /// [`IDLE`], [`HOLDING`], or a charging mode 1…=[`MAX_CHARGE`].
    pub charging: i32,
    /// The age the held pearl arrived with (upstream's `currentAge`).
    pub age: i32,
    /// Where the next fired pearl goes (upstream's `destination`; a wrench link).
    pub destination: Option<[i32; 3]>,
    /// The link's flight time in ticks (upstream's `distance`).
    pub distance: i32,
    /// The redstone input at the last tick (`prevIn`).
    pub prev_in: bool,
    /// Pearls in flight.
    pub pearls: Vec<Pearl>,
    /// Every FE a pearl has ever paid this generator.
    pub gained: i64,
    /// Every FE spent holding pearls.
    pub spent: i64,
    /// Pearls fired.
    pub launched: u32,
    /// Pearls dropped.
    pub dropped: u32,
    /// The charging mode the last pearl arrived at (upstream's `pearlArrivedAt`; −2 = none).
    pub arrived_at: i32,
    /// Why the last pearl was dropped.
    pub last_loss: Option<Loss>,
    /// The 5-second statistics window the GUI shows.
    pub stats: EndergenicStats,
}

impl Endergenic {
    /// A fresh generator: idle, empty, no link, no pearls.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            energy: 0,
            charging: IDLE,
            age: 0,
            destination: None,
            distance: 0,
            prev_in: false,
            pearls: Vec::new(),
            gained: 0,
            spent: 0,
            launched: 0,
            dropped: 0,
            arrived_at: -2,
            last_loss: None,
            stats: EndergenicStats::new(),
        }
    }

    /// Whether it is in the charging window right now.
    #[must_use]
    pub const fn charging_window(&self) -> bool {
        self.charging >= 1 && self.charging <= MAX_CHARGE
    }

    /// Whether it holds a pearl.
    #[must_use]
    pub const fn holding(&self) -> bool {
        self.charging == HOLDING
    }

    /// One tick's redstone edge, keeping `prev_in`.
    pub fn pulse(&mut self, power: i32) -> Pulse {
        let (edge, prev) = rising_edge(self.prev_in, power);
        self.prev_in = prev;
        if !edge {
            return Pulse::None;
        }
        match self.charging {
            IDLE => Pulse::Start,
            HOLDING => Pulse::Fire,
            _ => Pulse::None,
        }
    }

    /// `startCharging`: enter the window at mode 1, counting the opportunity.
    pub fn start_charging(&mut self) {
        self.charging = 1;
        self.stats.chances = self.stats.chances.saturating_add(1);
    }

    /// One tick of charging: mode + 1, idle once past the window.
    pub fn charge_step(&mut self) {
        self.charging += 1;
        if self.charging > MAX_CHARGE {
            self.charging = IDLE;
        }
    }

    /// Pay [`RF_TO_HOLD`] with no infusion; false when the store cannot.
    pub fn hold(&mut self) -> bool {
        self.hold_infused(0)
    }

    /// Pay one tick's [`endergenic_hold_cost`]; false when the store cannot, which loses the pearl.
    pub fn hold_infused(&mut self, infused: i32) -> bool {
        let cost = endergenic_hold_cost(infused);
        if self.energy < cost {
            return false;
        }
        self.energy -= cost;
        self.spent += i64::from(cost);
        self.stats.spent += i64::from(cost);
        true
    }

    /// Drop the held pearl, counting it and keeping the reason.
    pub fn discard(&mut self, why: Loss) {
        self.charging = IDLE;
        self.dropped += 1;
        self.stats.lost = self.stats.lost.saturating_add(1);
        self.last_loss = Some(why);
    }

    /// Fire the held pearl (or an injected one) at the destination.
    ///
    /// A generator with no destination loses the pearl (`"Missing destination"`). `from_injector`
    /// launches an age-0 pearl and does not need a held one, as upstream's
    /// `firePearlFromInjector` does; a held pearl keeps its age + 1.
    pub fn fire(&mut self, from_injector: bool) -> bool {
        let Some(destination) = self.destination else {
            self.charging = IDLE;
            self.discard(Loss::MissingDestination);
            return false;
        };
        let age = if from_injector { 0 } else { self.age + 1 };
        self.charging = IDLE;
        self.launched += 1;
        self.stats.launched = self.stats.launched.saturating_add(1);
        self.pearls
            .push(Pearl::new(self.distance.max(1), destination, age));
        true
    }

    /// The FE a pearl arriving at `mode` with `age` is worth, with no infusion.
    #[must_use]
    pub fn gain(mode: i32, age: i32) -> i32 {
        endergenic_pearl_gain(mode, age, 0)
    }

    /// A pearl arrives with no infusion (`receivePearl`).
    pub fn receive(&mut self, age: i32) -> Option<i32> {
        self.receive_infused(age, 0)
    }

    /// A pearl arrives at a given infusion: inside the window it pays the artefact's two-step
    /// float gain and the generator starts holding; at idle or while already holding both pearls
    /// are lost and nothing is paid.
    pub fn receive_infused(&mut self, age: i32, infused: i32) -> Option<i32> {
        match self.charging {
            HOLDING => {
                self.discard(Loss::WhileHolding);
                None
            }
            IDLE => {
                self.discard(Loss::WhileIdle);
                None
            }
            mode => {
                self.arrived_at = mode;
                let gained = endergenic_pearl_gain(mode, age, infused);
                self.gained += i64::from(gained);
                self.stats.gained += i64::from(gained);
                self.energy = clamp_endergenic(self.energy.saturating_add(gained));
                self.charging = HOLDING;
                self.age = age;
                Some(gained)
            }
        }
    }

    /// One tick of flight for every pearl in the air; the arrivals as `(destination, age)`.
    pub fn tick_pearls(&mut self) -> Vec<([i32; 3], i32)> {
        let mut arrivals = Vec::new();
        self.pearls.retain_mut(|pearl| {
            let (next, arrived) = pearl.tick();
            *pearl = next;
            if arrived {
                arrivals.push((pearl.destination, pearl.age));
                false
            } else {
                true
            }
        });
        arrivals
    }

    /// `calculateDistance`: the flight time between two blocks, `(int)(distance / 3) + 1`.
    #[must_use]
    pub fn distance_between(from: [i32; 3], to: [i32; 3]) -> i32 {
        let square: f64 = (0..3)
            .map(|axis| {
                let delta = f64::from(to[axis] - from[axis]);
                delta * delta
            })
            .sum();
        (square.sqrt() / 3.0) as i32 + 1
    }

    /// What one tick may offer each neighbour: the store above [`KEEP_RF`], at most
    /// [`SEND_PER_TICK`] (upstream's `storedPower = energy - ENDERGENIC_KEEPRF`).
    #[must_use]
    pub fn send_amount(&self) -> u32 {
        u32::try_from((self.energy - KEEP_RF).clamp(0, SEND_PER_TICK)).unwrap_or(0)
    }

    /// The state a saved compound describes, with every doctored value clamped the way upstream's
    /// `GenericEnergyStorage.load` and the field ranges do.
    #[must_use]
    #[expect(
        clippy::too_many_arguments,
        reason = "one saved field per argument: the compound's own shape"
    )]
    pub fn restored(
        energy: i32,
        charging: i32,
        age: i32,
        destination: Option<[i32; 3]>,
        distance: i32,
        prev_in: bool,
        pearls: Vec<Pearl>,
        gained: i64,
        spent: i64,
        launched: i32,
        dropped: i32,
        arrived_at: i32,
    ) -> Self {
        let charging = if charging == HOLDING {
            HOLDING
        } else {
            charging.clamp(IDLE, MAX_CHARGE)
        };
        let mut pearls: Vec<Pearl> = pearls
            .into_iter()
            .filter(|pearl| pearl.ticks_left >= 1)
            .map(|pearl| Pearl {
                ticks_left: pearl.ticks_left.min(MAX_DISTANCE * 8),
                destination: pearl.destination,
                age: pearl.age.max(0),
            })
            .take(MAX_PEARLS)
            .collect();
        pearls.shrink_to_fit();
        Self {
            energy: clamp_endergenic(energy),
            charging,
            age: age.max(0),
            destination,
            distance: destination.map_or(0, |_| distance.clamp(0, MAX_DISTANCE)),
            prev_in,
            pearls,
            gained: gained.max(0),
            spent: spent.max(0),
            launched: u32::try_from(launched).unwrap_or(0),
            dropped: u32::try_from(dropped).unwrap_or(0),
            arrived_at: arrived_at.clamp(-2, MAX_CHARGE),
            // The reason is a readout of the last drop, not saved state; a fresh load has none.
            last_loss: None,
            stats: EndergenicStats::new(),
        }
    }
}

/// The endergenic's menu data, in the order its screen reads it: the energy bar's
/// `[energy/160, capacity/160]` and the four 5-second statistics it prints (net FE a tick, lost,
/// launched, chances).
#[must_use]
pub fn endergenic_menu_data(state: &Endergenic) -> [i32; 6] {
    let rfpt = state.stats.last_rf_per_tick;
    [
        state.energy.max(0) / ENDERGENIC_MENU_SCALE,
        ENDERGENIC_CAPACITY / ENDERGENIC_MENU_SCALE,
        // The wire's value is an int here; a doctored window value saturates with its sign kept.
        i32::try_from(rfpt).unwrap_or(if rfpt < 0 { i32::MIN } else { i32::MAX }),
        state.stats.last_lost,
        state.stats.last_launched,
        state.stats.last_chances,
    ]
}

/// The filled width of a horizontal energy bar: [`energy_bar_height`]'s integer arithmetic with
/// the axis renamed (McJtyLib's `EnergyBar` fills `energy * length / maxEnergy` along its axis).
#[must_use]
pub fn energy_bar_width(displayed: i32, capacity: i32, width: i32) -> i32 {
    energy_bar_height(displayed, capacity, width)
}

/// The FE an endergenic menu data slot displays: the slot's unit scaled back, never negative and
/// never past the buffer.
#[must_use]
pub fn displayed_endergenic_energy(slot: i32) -> i32 {
    slot.max(0)
        .saturating_mul(ENDERGENIC_MENU_SCALE)
        .min(ENDERGENIC_CAPACITY)
}

/// An amount clamped into the endergenic buffer.
#[must_use]
pub fn clamp_endergenic(energy: i32) -> i32 {
    energy.clamp(0, ENDERGENIC_CAPACITY)
}

/// A deterministic draw in 0…999 for the pearl-loss chance (splitmix64).
///
/// Upstream uses `java.util.Random`; a fixed hash of the generator's position and the world time
/// is the same 6-in-1000 chance and makes a run reproducible, so a lost pearl can be replayed
/// instead of appearing once in a test run.
#[must_use]
pub const fn chance_roll(seed: u64) -> u32 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z % 1000) as u32
}

/// Whether this draw loses the held pearl: upstream's `random.nextInt(1000) <= chanceLost`.
#[must_use]
pub const fn pearl_lost(seed: u64) -> bool {
    chance_roll(seed) <= CHANCE_LOST
}

// ---------------------------------------------------------------------------
// The ender monitor (`EnderMonitorTileEntity`, `EnderMonitorMode`, `EnderMonitorData`)
// ---------------------------------------------------------------------------

/// The strongest signal the monitor's one-tick output gives (`support.setRedstoneState(this, 15)`).
pub const MONITOR_SIGNAL: i32 = 15;

/// What an ender monitor watches: one of upstream's three `EnderMonitorMode`s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MonitorMode {
    /// A pearl was dropped (`MODE_LOSTPEARL`).
    #[default]
    LostPearl,
    /// A pearl left a generator (`MODE_PEARLFIRED`).
    PearlFired,
    /// A pearl landed on a generator, inside or outside its window (`MODE_PEARLARRIVED`).
    PearlArrived,
}

impl MonitorMode {
    /// The three modes, in upstream's declaration order.
    pub const ALL: [Self; 3] = [Self::LostPearl, Self::PearlFired, Self::PearlArrived];

    /// The mode's serialised name, which is what upstream's `StringRepresentable` codec writes.
    #[must_use]
    pub const fn saved(self) -> &'static str {
        match self {
            Self::LostPearl => "MODE_LOSTPEARL",
            Self::PearlFired => "MODE_PEARLFIRED",
            Self::PearlArrived => "MODE_PEARLARRIVED",
        }
    }

    /// The mode a saved string names.
    #[must_use]
    pub fn parse_saved(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.saved() == text)
    }

    /// The word `/rftoolspower endermonitor` accepts: `lost`, `fired`, `arrived`.
    #[must_use]
    pub const fn command_name(self) -> &'static str {
        match self {
            Self::LostPearl => "lost",
            Self::PearlFired => "fired",
            Self::PearlArrived => "arrived",
        }
    }

    /// The mode a command word names.
    #[must_use]
    pub fn parse_command(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|mode| mode.command_name() == text)
    }
}

/// The ender monitor's saved state: the mode it watches, the pulse it owes and the readout's
/// counters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnderMonitor {
    /// The mode it watches.
    pub mode: MonitorMode,
    /// Upstream's saved `needPulse`: an event it watches happened and this tick owes 15.
    pub need_pulse: bool,
    /// How many one-tick outputs it has given (the readout's counter).
    pub pulses: u32,
    /// The mode of the last event it armed for.
    pub last: Option<MonitorMode>,
}

impl EnderMonitor {
    /// A fresh monitor: watches lost pearls, owes no pulse (upstream's attachment default).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            mode: MonitorMode::LostPearl,
            need_pulse: false,
            pulses: 0,
            last: None,
        }
    }

    /// `fireFromEndergenic(mode)`: arm the next tick only when this is the mode it watches.
    ///
    /// True when it armed.
    pub fn notice(&mut self, mode: MonitorMode) -> bool {
        if self.mode != mode {
            return false;
        }
        self.need_pulse = true;
        self.last = Some(mode);
        true
    }

    /// One server tick: spend an owed pulse as [`MONITOR_SIGNAL`] for this tick, else 0.
    pub fn tick(&mut self) -> i32 {
        if !self.need_pulse {
            return 0;
        }
        self.need_pulse = false;
        self.pulses += 1;
        MONITOR_SIGNAL
    }

    /// The state a saved compound describes.
    ///
    /// A "last" mode is kept while it still describes something: a pulse already given, or the one
    /// the next tick owes (a notice is written a tick before the tick spends it). A saved "last"
    /// with neither is a doctored save and is dropped — in game this rule was written the wrong way
    /// round first, and the e2e caught it: the notice wrote `last=arrived` with `pulses=0`, the
    /// tick's own read dropped it, and the monitor then read `pulses=1 last=none`.
    #[must_use]
    pub fn restored(
        mode: MonitorMode,
        need_pulse: bool,
        pulses: u32,
        last: Option<MonitorMode>,
    ) -> Self {
        Self {
            mode,
            need_pulse,
            pulses,
            last: if pulses == 0 && !need_pulse {
                None
            } else {
                last
            },
        }
    }
}

// ---------------------------------------------------------------------------
// The blazing generator (`BlazingGeneratorTileEntity`, `BlazingRod`, `BlazingRodData`)
// ---------------------------------------------------------------------------

/// The rod slots a generator has (`BlazingGeneratorTileEntity.BUFFER_SIZE`).
pub const BLAZING_SLOTS: usize = 4;
/// The buffer's capacity (`blazingGeneratorMaxPower`).
pub const BLAZING_CAPACITY: i32 = 1_000_000;
/// FE one neighbour is offered a tick (`blazingGeneratorSendPerTick`, `GENERATOR_SENDPERTICK`).
pub const BLAZING_SEND_PER_TICK: i32 = 20_000;
/// A rod's starting quality, in RF per 1,000 ticks (`BlazingRod.START_QUALITY`).
pub const ROD_START_QUALITY: f32 = 60_000.0;
/// A rod's starting duration, in ticks (`BlazingRod.START_DURATION`).
pub const ROD_START_DURATION: f32 = 20.0;
/// A rod's starting agitation time (`BlazingRod.MAXTIME`, `20 * 30`).
pub const ROD_START_TIME: f32 = 600.0;
/// The infusing steps a fresh rod has left (`BlazingRod.MAX_INFUSION_STEPS`).
pub const ROD_START_STEPS: i32 = 64;
/// Quality is RF per this many ticks (`BlazingRod.getRfPerTick` divides by it).
pub const ROD_QUALITY_TICKS: f32 = 1_000.0;
/// A rate below its ceiling climbs a 150th of the gap a tick (`handlePowerGeneration`).
pub const ROD_RAMP_UP: f32 = 150.0;
/// The +0.01 that makes the climb reach the ceiling instead of stalling just below it.
pub const ROD_RAMP_BIAS: f32 = 0.01;
/// A rate above its ceiling falls a 30th of the gap a tick (`handlePowerGeneration`).
pub const ROD_RAMP_DOWN: f32 = 30.0;

/// One blazing rod's saved data (`BlazingRodData`): its whole mechanic rides on these four
/// numbers, which live in the item's own `rftoolspower:blazing_rod_data` component.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rod {
    /// Infusing steps left (`steps`); the infuser is not carried, so it only travels.
    pub steps: i32,
    /// Agitation time left (`time`); the agitator is not carried, so it only travels.
    pub time: f32,
    /// Quality, in RF per [`ROD_QUALITY_TICKS`] ticks (`quality`).
    pub quality: f32,
    /// Duration, in ticks (`duration`) — this is what the generator spends.
    pub duration: f32,
}

impl Default for Rod {
    /// `BlazingRodData.DEFAULT`: `(MAX_INFUSION_STEPS, MAXTIME, START_QUALITY, START_DURATION)`.
    fn default() -> Self {
        Self {
            steps: ROD_START_STEPS,
            time: ROD_START_TIME,
            quality: ROD_START_QUALITY,
            duration: ROD_START_DURATION,
        }
    }
}

impl Rod {
    /// `BlazingRod.getRfPerTick`: `(int) (quality / 1000)` — the rod's own RF a tick, before
    /// the generator scales it by its infusion level in [`blazing_ceiling`].
    #[must_use]
    pub fn rf_per_tick(self) -> i32 {
        (self.quality / ROD_QUALITY_TICKS) as i32
    }

    /// `BlazingRod.getTotalTicks`: `(int) duration` — how long the slot burns.
    #[must_use]
    pub fn total_ticks(self) -> i32 {
        self.duration as i32
    }
}

/// One rod slot's live numbers: the ceiling it is climbing to, the rate it is at, and the ticks
/// its rod has left (upstream's `rfPerTickMax[i]`, `rfPerTick[i]`, `ticksRemaining[i]`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlazingSlot {
    /// The ceiling this slot's rate climbs to; 0 with no rod.
    pub max: i32,
    /// The rate the slot is at this tick, as upstream's `f32`.
    pub rft: f32,
    /// Ticks the slot's rod has left; 0 with no rod.
    pub ticks: i32,
}

/// A blazing generator's saved state: its store, its four slots and its redstone mode.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Blazing {
    /// The store, an int in the saved compound (`energyStorage`).
    pub energy: i32,
    /// The four rod slots.
    pub slots: [BlazingSlot; BLAZING_SLOTS],
    /// McJtyLib's `BaseBEData.rsMode`: `Ignored` on a fresh machine
    /// (`BlazingGeneratorTileEntity.needsRedstoneMode() = true`).
    pub rs_mode: RedstoneMode,
    /// McJtyLib's `DefaultInfusable` level: the int 0…256 the block carries (its item's
    /// `rftoolspower:infusable_data` component applied at placement), saved under `infusable`.
    pub infused: i32,
}

/// `updateSlot`'s ceiling for a rod at an infusion level: `(int) (rfPerTick * (factor * 0.1f +
/// 1.0f))`, the float product and truncating cast upstream's `BlazingGeneratorTileEntity`
/// writes with `infusable.getInfusedFactor()`.
#[expect(
    clippy::cast_precision_loss,
    reason = "a rod's RF a tick is a small int, exactly representable as a float"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "upstream casts the float product to int with (int)"
)]
#[must_use]
pub fn blazing_ceiling(rod: Rod, infused: i32) -> i32 {
    (rod.rf_per_tick() as f32 * (infused_factor(infused) * 0.1_f32 + 1.0_f32)) as i32
}

impl Blazing {
    /// `updateSlot`: a rod put in a slot sets the ceiling it ramps to and the burn it gets.
    ///
    /// The ceiling carries this machine's infusion level ([`blazing_ceiling`]). The rate itself
    /// is **not** reset — upstream leaves `rfPerTick[i]` where the last rod left it, so a swapped
    /// rod climbs or falls from there.
    pub fn load(&mut self, slot: usize, rod: Rod) {
        let ceiling = blazing_ceiling(rod, self.infused);
        let ticks = rod.total_ticks();
        let Some(state) = self.slots.get_mut(slot) else {
            return;
        };
        state.max = ceiling;
        state.ticks = ticks;
    }

    /// `updateSlot` with no rod (`stack.isEmpty()`): the ceiling and the burn go to 0, the rate
    /// decays from where it was.
    pub fn clear(&mut self, slot: usize) {
        let Some(state) = self.slots.get_mut(slot) else {
            return;
        };
        state.max = 0;
        state.ticks = 0;
    }

    /// `updateSlot` for every slot, with the machine's redstone gate: upstream runs it on every
    /// slot change (the container's `onUpdate`) and on every mode or power change, so a rod that
    /// arrived through the container (a hopper, a menu, a payload) is read exactly as a burning
    /// one is, a slot emptied behind the tick's back loses its ceiling, and a rod swapped for
    /// another re-reads both numbers instead of being compared with the burn left.
    ///
    /// While the machine is disabled (`!isMachineEnabled`) it writes `rfPerTickMax = 0;
    /// ticksRemaining = 0` and leaves the rod in the slot; the rate itself is not touched and
    /// decays toward the zeroed ceiling. The on edge re-runs it and the rod's ceiling and burn
    /// come back. True when a slot changed.
    pub fn reconcile(&mut self, enabled: bool, rods: &[Option<Rod>; BLAZING_SLOTS]) -> bool {
        let infused = self.infused;
        let mut changed = false;
        for (state, rod) in self.slots.iter_mut().zip(rods.iter()) {
            let (max, ticks) = match *rod {
                Some(rod) if enabled => (blazing_ceiling(rod, infused), rod.total_ticks()),
                _ => (0, 0),
            };
            if state.max != max || state.ticks != ticks {
                state.max = max;
                state.ticks = ticks;
                changed = true;
            }
        }
        changed
    }

    /// What one neighbour is offered this tick (`handleSendingEnergy`'s `SENDPERTICK`).
    #[must_use]
    pub fn send_amount(&self) -> u32 {
        send_amount(self.energy, BLAZING_SEND_PER_TICK)
    }
    /// Take what a neighbour accepted out of the store.
    pub fn take(&mut self, moved: u32) {
        self.energy = clamp_blazing(self.energy - i32::try_from(moved).unwrap_or(i32::MAX));
    }

    /// One server tick (`handlePowerGeneration`): ramp every slot, add its whole rate to the
    /// store, and — when the machine runs — spend a tick of every rod and write its remaining
    /// duration back onto the rod.
    ///
    /// A disabled tick still ramps and still stores what the ramp makes (upstream's
    /// `produceEnergy(totalRfGenerated)` is outside its `isMachineEnabled()` gate), but it is the
    /// `updateSlot` state of a disabled machine: the ceiling and the burn are zeroed and the rod is
    /// never touched. The rate is left to decay towards the zeroed ceiling.
    ///
    /// Answers the FE this tick made (`totalRfGenerated`), which is what `working` mirrors.
    pub fn tick(&mut self, enabled: bool, rods: &mut [Option<Rod>; BLAZING_SLOTS]) -> i32 {
        let mut total = 0_i32;
        for (state, rod) in self.slots.iter_mut().zip(rods.iter_mut()) {
            if !enabled {
                // `updateSlot` while `!isMachineEnabled()`: `rfPerTickMax = 0; ticksRemaining = 0`.
                state.max = 0;
                state.ticks = 0;
            }
            let ceiling = state.max as f32;
            if state.rft > ceiling {
                state.rft += (ceiling - state.rft) / ROD_RAMP_DOWN;
                if state.rft < ceiling {
                    state.rft = ceiling;
                }
            } else if state.rft < ceiling {
                state.rft += (ceiling - state.rft) / ROD_RAMP_UP + ROD_RAMP_BIAS;
                if state.rft > ceiling {
                    state.rft = ceiling;
                }
            }
            total += state.rft as i32;
            if !enabled {
                continue;
            }
            state.ticks -= 1;
            if state.ticks <= 0 {
                // `ticksRemaining[i] <= 0`: the rod is spent and the slot emptied.
                state.ticks = 0;
                state.max = 0;
                *rod = None;
            } else if let Some(held) = rod {
                held.duration = state.ticks as f32;
            }
        }
        self.energy = clamp_blazing(self.energy.saturating_add(total));
        total
    }
}

/// A store read back from a saved compound, clamped to the buffer (`GenericEnergyStorage`).
#[must_use]
pub fn clamp_blazing(energy: i32) -> i32 {
    energy.clamp(0, BLAZING_CAPACITY)
}

/// The blazing generator's menu data slots, in the menu's order (`BlazingGeneratorTileEntity`'s
/// `DefaultContainerProvider`: the energy handler, then one short listener per rod slot): the
/// energy bar's `[energy / 32, capacity / 32]`, each slot's rate as the int its label shows
/// (`(int) rfPerTick[i]`) and the redstone mode's ordinal (the screen's widget draws it).
pub const BLAZING_MENU_DATA: usize = BLAZING_SLOTS + 3;
/// Where the redstone mode rides in the menu's data slots (the last one).
pub const BLAZING_DATA_REDSTONE: usize = BLAZING_MENU_DATA - 1;

/// The blazing generator's menu data slots from its saved state (the tick writes them, the screen
/// draws them and `blazeui` prints them).
#[must_use]
pub fn blazing_menu_data(state: &Blazing) -> [i32; BLAZING_MENU_DATA] {
    let [energy, capacity] = energy_menu_data(state.energy, BLAZING_CAPACITY);
    let mut data = [0; BLAZING_MENU_DATA];
    data[0] = energy;
    data[1] = capacity;
    for (slot, out) in state.slots.iter().zip(data[2..].iter_mut()) {
        *out = slot.rft as i32;
    }
    data[BLAZING_DATA_REDSTONE] = state.rs_mode.ordinal();
    data
}

/// The four rate labels a screen draws from the menu's data slots (2..6): `(int) rfPerTick[i]`.
/// A slot the menu has not sent yet reads 0.
#[must_use]
pub fn blazing_rates(data: &[i32]) -> [i32; BLAZING_SLOTS] {
    std::array::from_fn(|slot| data.get(slot + 2).copied().unwrap_or(0))
}

/// The redstone mode a menu's data slots carry; a slot the menu has not sent reads `Ignored`.
#[must_use]
pub fn blazing_redstone(data: &[i32]) -> RedstoneMode {
    data.get(BLAZING_DATA_REDSTONE)
        .copied()
        .and_then(RedstoneMode::from_ordinal)
        .unwrap_or_default()
}

/// One pressable control of the blazing generator's screen (`GuiBlazingGenerator.init`): the
/// `redstone` choice widget at `(155, 44, 16, 16)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlazingGuiButton {
    /// `redstone`: cycles the machine's redstone mode.
    Redstone,
}

impl BlazingGuiButton {
    /// Every control, in id order.
    pub const ALL: [Self; 1] = [Self::Redstone];

    /// The menu button id the screen sends for this control.
    #[must_use]
    pub const fn id(self) -> i32 {
        match self {
            Self::Redstone => 0,
        }
    }

    /// The control a menu button id names, `None` for a foreign id.
    #[must_use]
    pub fn from_id(id: i32) -> Option<Self> {
        usize::try_from(id)
            .ok()
            .and_then(|index| Self::ALL.get(index).copied())
    }

    /// The control's rectangle in the screen, window-relative (`blazing_generator.gui`).
    #[must_use]
    pub const fn rect(self) -> [f32; 4] {
        match self {
            Self::Redstone => [155.0, 44.0, 16.0, 16.0],
        }
    }

    /// The control under a window-relative point, `None` outside every rectangle.
    #[must_use]
    pub fn at(point: [f32; 2]) -> Option<Self> {
        Self::ALL.into_iter().find(|button| {
            let [x, y, w, h] = button.rect();
            point[0] >= x && point[0] < x + w && point[1] >= y && point[1] < y + h
        })
    }
}

/// Apply a press on one of the screen's controls to the generator's state: the redstone widget
/// cycles the mode (`Ignored -> Off -> On -> Ignored`).
pub fn blazing_press(state: &mut Blazing, button: BlazingGuiButton) {
    match button {
        BlazingGuiButton::Redstone => state.rs_mode = state.rs_mode.next(),
    }
}

// ---------------------------------------------------------------------------
// The blazing agitator (`BlazingAgitatorTileEntity`, `BlazingAgitatorAlgorithm`, `AgitatorData`)
// ---------------------------------------------------------------------------

/// The rod slots of an agitator's 3×3 box (`BlazingAgitatorTileEntity.BUFFER_SIZE`).
pub const AGITATOR_SLOTS: usize = 9;
/// The box's width: slot `i` sits at `i % 3, i / 3` (`calculateAdjacencyFactor`).
pub const AGITATOR_COLUMNS: usize = 3;
/// The output box's size — the second `BUFFER_SIZE` slots (`moveToOutput`).
pub const AGITATOR_OUTPUTS: usize = AGITATOR_SLOTS;
/// The agitator's buffer (`BlazingConfiguration.AGITATOR_MAXENERGY`, `blazingAgitatorMaxPower`).
pub const AGITATOR_CAPACITY: i32 = 50_000;
/// FE one face takes in a tick (`AGITATOR_ENERGY_INPUT_PERTICK`, `blazingAgitatorRFPerTick`).
pub const AGITATOR_INSERT_PER_TICK: i32 = 100;
/// FE the machine spends a tick while it runs (`AGITATOR_USE_PER_TICK`, `blazingAgitatorUsePerTick`).
pub const AGITATOR_USE_PER_TICK: i32 = 10;
/// What a neighbour that is empty, outside the box, or no rod adds (`-.03f`).
pub const ADJACENCY_PENALTY: f32 = -0.03;
/// `calculateAdjacencyFactor`'s floor before the quarter is taken (`if (factor < 0.01f)`).
pub const ADJACENCY_FLOOR: f32 = 0.01;
/// The factor is a quarter of the sum (`return factor / 4`).
pub const ADJACENCY_DIVISOR: f32 = 4.0;
/// The quality factor's ceiling (`Math.min(…, 40.0f)`).
pub const QUALITY_FACTOR_CAP: f32 = 40.0;
/// The quality factor's duration divisor (`duration * START_DURATION / 10000.0f`).
pub const QUALITY_FACTOR_DURATION_DIVISOR: f32 = 10_000.0;
/// The quality factor's quality divisor (`quality * START_QUALITY / 150000000.0f`).
pub const QUALITY_FACTOR_QUALITY_DIVISOR: f32 = 150_000_000.0;
/// Agitation lasts `adjacency / 5` ticks a tick (`timeLeft -= adjacencyFactor / 5`).
pub const AGITATION_PER_TICK: f32 = 5.0;
/// Quality rises by this much a tick at factor 1 (`quality += adjacency² × 10 × …`).
pub const QUALITY_GAIN: f32 = 10.0;
/// The infusable factor's divisor (`1 + infuseFactor/10.0f`).
pub const INFUSION_DIVISOR: f32 = 10.0;

/// What one slot of an agitator's box holds (`IBlazingRod.isValid` plus the blaze-rod branch).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RodSlot {
    /// Nothing in the slot.
    Empty,
    /// An item that is not a rod. It occupies its slot — so its neighbours get the empty-slot
    /// penalty, exactly as upstream's invalid `BlazingRodStack` does — and the tick never touches
    /// it.
    Foreign,
    /// A `minecraft:blaze_rod`: the tick turns it into a fresh blazing rod and does not agitate it
    /// that tick (`tickRods`'s first branch).
    BlazeRod,
    /// A blazing rod and its own data (`BlazingRodData`).
    Rod(Rod),
}

impl RodSlot {
    /// `IBlazingRod.isValid`: only a blazing rod takes part in the adjacency algorithm.
    #[must_use]
    pub const fn is_rod(self) -> bool {
        matches!(self, Self::Rod(_))
    }

    /// The rod's data, or `None` for a slot the algorithm treats as empty.
    #[must_use]
    pub const fn rod(self) -> Option<Rod> {
        match self {
            Self::Rod(rod) => Some(rod),
            _ => None,
        }
    }
}

/// An agitator's saved state: its store, its nine `AgitatorData` locks and its redstone mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Agitator {
    /// The store, an int in the saved compound (`energyStorage`).
    pub energy: i32,
    /// Which input slots keep their finished rod (`locked[y*3 + x]`, all false on a fresh one).
    pub locks: [bool; AGITATOR_SLOTS],
    /// McJtyLib's `BaseBEData.rsMode`: `Ignored` on a fresh machine (`needsRedstoneMode() = true`).
    pub rs_mode: RedstoneMode,
    /// The infusable level (`DefaultInfusable`, 0…256): `1 + factor/10` scales the quality and
    /// duration a tick adds to each rod, upstream's `tickBlazingRod(…, infusable.getInfusedFactor())`.
    pub infused: i32,
}

impl Default for Agitator {
    fn default() -> Self {
        Self {
            energy: 0,
            locks: [false; AGITATOR_SLOTS],
            rs_mode: RedstoneMode::default(),
            infused: 0,
        }
    }
}

/// What one tick moved out of the box and whether the machine ran.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Agitation {
    /// `true` when the store paid the 10 FE and the rods were agitated.
    pub active: bool,
    /// True when a slot's model changed (a conversion, an agitation, or a move).
    pub changed: bool,
    /// The rods that left their slot for an output slot this tick, with their slot index.
    pub moved: Vec<(usize, Rod)>,
}

impl Agitator {
    /// `calculateQualityFactor`: a rod's own contribution, in the algorithm's units.
    ///
    /// `min((duration * START_DURATION / 10000 + quality * START_QUALITY / 150000000) / 2, 40)`,
    /// and `0` for a slot without a blazing rod (`if (stack.isValid())`).
    #[must_use]
    pub fn quality_factor(slot: RodSlot) -> f32 {
        let Some(rod) = slot.rod() else {
            return 0.0;
        };
        // Upstream's literal order, one rounding per operation: `a * START / 10000.0f`.
        let duration = rod.duration * ROD_START_DURATION / QUALITY_FACTOR_DURATION_DIVISOR;
        let quality = rod.quality * ROD_START_QUALITY / QUALITY_FACTOR_QUALITY_DIVISOR;
        ((duration + quality) / 2.0).min(QUALITY_FACTOR_CAP)
    }

    /// `calculateAdjacencyFactor`: a quarter of one plus the neighbours' differences.
    ///
    /// Each of the four neighbours adds `-0.03` when it is outside the 3×3 or holds no blazing
    /// rod, else `max(-0.03, its quality factor - this one's)`; the sum is floored at `0.01` and
    /// divided by four.
    ///
    /// The floor is upstream's own and the arithmetic cannot reach it (four penalties still sum
    /// to 0.88), so it is kept for fidelity rather than dropped as dead code.
    #[must_use]
    pub fn adjacency_factor(box_rods: &[RodSlot; AGITATOR_SLOTS], index: usize) -> f32 {
        let this = Self::quality_factor(box_rods[index]);
        let x = (index % AGITATOR_COLUMNS) as i32;
        let y = (index / AGITATOR_COLUMNS) as i32;
        let slot = index as i32;
        let columns = AGITATOR_COLUMNS as i32;
        let neighbours = [
            (slot - 1, x - 1, y),
            (slot + 1, x + 1, y),
            (slot - columns, x, y - 1),
            (slot + columns, x, y + 1),
        ];
        let mut factor = 1.0_f32;
        for (neighbour, nx, ny) in neighbours {
            factor += neighbour_difference(box_rods, this, neighbour, nx, ny);
        }
        if factor < ADJACENCY_FLOOR {
            factor = ADJACENCY_FLOOR;
        }
        factor / ADJACENCY_DIVISOR
    }

    /// `moveToOutput`: the first free output slot takes the rod; `false` when the box is full.
    pub fn move_to_output(rod: Rod, outputs: &mut [RodSlot; AGITATOR_OUTPUTS]) -> bool {
        let Some(free) = outputs.iter().position(|slot| *slot == RodSlot::Empty) else {
            return false;
        };
        outputs[free] = RodSlot::Rod(rod);
        true
    }

    /// One server tick (`tickServer` → `tickRods`): pay the 10 FE, convert a blaze rod, agitate a
    /// rod that still has time, and move a finished, unlocked one to the output box.
    ///
    /// The rods are visited in slot order and the slot is written back before the next one is
    /// worked on, so a rod agitated early in the tick is the *newer* neighbour the later slots'
    /// factors see — upstream mutates the stacks in the same order.
    pub fn tick(
        &mut self,
        enabled: bool,
        box_rods: &mut [RodSlot; AGITATOR_SLOTS],
        outputs: &mut [RodSlot; AGITATOR_OUTPUTS],
    ) -> Agitation {
        let mut agitation = Agitation::default();
        if !enabled || self.energy < AGITATOR_USE_PER_TICK {
            return agitation;
        }
        // `energyStorage.consumeEnergy(AGITATOR_USE_PER_TICK)` — paid before the slots are read,
        // so an empty box runs the machine as well.
        self.energy -= AGITATOR_USE_PER_TICK;
        agitation.active = true;
        for index in 0..AGITATOR_SLOTS {
            match box_rods[index] {
                RodSlot::BlazeRod => {
                    // `new ItemStack(BLAZING_ROD)`: the default row, and not agitated this tick.
                    box_rods[index] = RodSlot::Rod(Rod::default());
                    agitation.changed = true;
                }
                RodSlot::Rod(mut rod) => {
                    if rod.time > 0.0 {
                        let factor = Self::adjacency_factor(box_rods, index);
                        agitate(&mut rod, factor, infused_factor(self.infused));
                        box_rods[index] = RodSlot::Rod(rod);
                        agitation.changed = true;
                    } else if !self.locks[index] && Self::move_to_output(rod, outputs) {
                        box_rods[index] = RodSlot::Empty;
                        agitation.moved.push((index, rod));
                        agitation.changed = true;
                    }
                }
                RodSlot::Empty | RodSlot::Foreign => {}
            }
        }
        agitation
    }
}

/// `calculateQualityFactorDiff`: how much a neighbour adds to a slot's factor.
///
/// `-0.03` when the neighbour is outside the 3×3 box or holds no blazing rod; otherwise its
/// quality factor's distance from this slot's, floored at the same penalty.
fn neighbour_difference(
    box_rods: &[RodSlot; AGITATOR_SLOTS],
    this: f32,
    neighbour: i32,
    x: i32,
    y: i32,
) -> f32 {
    let column = AGITATOR_COLUMNS as i32;
    if x < 0 || y < 0 || x >= column || y >= column {
        return ADJACENCY_PENALTY;
    }
    let Ok(neighbour) = usize::try_from(neighbour) else {
        return ADJACENCY_PENALTY;
    };
    let Some(slot) = box_rods.get(neighbour) else {
        return ADJACENCY_PENALTY;
    };
    if !slot.is_rod() {
        return ADJACENCY_PENALTY;
    }
    (Agitator::quality_factor(*slot) - this).max(ADJACENCY_PENALTY)
}

/// `tickBlazingRod`'s three writes: the clock runs down, quality climbs, duration grows.
///
/// `time -= factor/5`, `quality += factor² × 10 × (1 + infuse/10)`,
/// `duration += factor² × (1 + infuse/10)`, where `infuse` is the machine's infusable factor
/// (`Agitator::infused` read through [`infused_factor`]).
fn agitate(rod: &mut Rod, factor: f32, infuse: f32) {
    let improvement = 1.0 + infuse / INFUSION_DIVISOR;
    rod.time -= factor / AGITATION_PER_TICK;
    rod.quality += factor * factor * QUALITY_GAIN * improvement;
    rod.duration += factor * factor * improvement;
}

/// A store read back from a saved compound, clamped to the agitator's buffer.
#[must_use]
pub fn clamp_agitator(energy: i32) -> i32 {
    energy.clamp(0, AGITATOR_CAPACITY)
}

/// The blazing agitator's menu data slots, in the menu's order: the energy bar's
/// `[energy / 32, capacity / 32]`, the nine lock bits and the redstone mode's ordinal.
pub const AGITATOR_MENU_DATA: usize = AGITATOR_SLOTS + 3;
/// Where the redstone mode rides in the menu's data slots (the last one).
pub const AGITATOR_DATA_REDSTONE: usize = AGITATOR_MENU_DATA - 1;

/// One pressable control of the blazing agitator's screen (`GuiBlazingAgitator.init`): the nine
/// `lockXY` toggle buttons and the `redstone` choice widget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgitatorGuiButton {
    /// `lockXY` at `(83 + 11x, 29 + 11y, 10, 10)`: the lock of box slot `y*3 + x`.
    Lock(usize),
    /// `redstone` at `(6, 44, 16, 16)`: cycles the machine's redstone mode.
    Redstone,
}

impl AgitatorGuiButton {
    /// Every control, in id order.
    pub const ALL: [Self; AGITATOR_SLOTS + 1] = [
        Self::Lock(0),
        Self::Lock(1),
        Self::Lock(2),
        Self::Lock(3),
        Self::Lock(4),
        Self::Lock(5),
        Self::Lock(6),
        Self::Lock(7),
        Self::Lock(8),
        Self::Redstone,
    ];

    /// The menu button id the screen sends for this control.
    #[must_use]
    pub const fn id(self) -> i32 {
        match self {
            Self::Lock(slot) => slot as i32,
            Self::Redstone => AGITATOR_SLOTS as i32,
        }
    }

    /// The control a menu button id names, `None` for a foreign id.
    #[must_use]
    pub fn from_id(id: i32) -> Option<Self> {
        usize::try_from(id)
            .ok()
            .and_then(|index| Self::ALL.get(index).copied())
    }

    /// The control's rectangle in the screen, window-relative (`blazing_agitator.gui`).
    #[must_use]
    pub const fn rect(self) -> [f32; 4] {
        match self {
            Self::Lock(slot) => [
                83.0 + 11.0 * (slot % AGITATOR_COLUMNS) as f32,
                29.0 + 11.0 * (slot / AGITATOR_COLUMNS) as f32,
                10.0,
                10.0,
            ],
            Self::Redstone => [6.0, 44.0, 16.0, 16.0],
        }
    }

    /// The control under a window-relative point, `None` outside every rectangle.
    #[must_use]
    pub fn at(point: [f32; 2]) -> Option<Self> {
        Self::ALL.into_iter().find(|button| {
            let [x, y, w, h] = button.rect();
            point[0] >= x && point[0] < x + w && point[1] >= y && point[1] < y + h
        })
    }
}

/// The agitator's menu data slots from its saved state (the tick writes them, the screen draws
/// them and `agitateui` prints them).
#[must_use]
pub fn agitator_menu_data(state: &Agitator) -> [i32; AGITATOR_MENU_DATA] {
    let [energy, capacity] = energy_menu_data(state.energy, AGITATOR_CAPACITY);
    let mut data = [0; AGITATOR_MENU_DATA];
    data[0] = energy;
    data[1] = capacity;
    for (slot, locked) in state.locks.iter().enumerate() {
        data[2 + slot] = i32::from(*locked);
    }
    data[AGITATOR_DATA_REDSTONE] = state.rs_mode.ordinal();
    data
}

/// The nine lock bits a menu's data slots carry; a slot the menu has not sent reads unlocked.
#[must_use]
pub fn agitator_locks(data: &[i32]) -> [bool; AGITATOR_SLOTS] {
    std::array::from_fn(|slot| data.get(2 + slot).is_some_and(|value| *value != 0))
}

/// The redstone mode a menu's data slots carry; a slot the menu has not sent reads `Ignored`.
#[must_use]
pub fn agitator_redstone(data: &[i32]) -> RedstoneMode {
    data.get(AGITATOR_DATA_REDSTONE)
        .copied()
        .and_then(RedstoneMode::from_ordinal)
        .unwrap_or_default()
}

/// Apply a press on one of the screen's controls to the agitator's state: a lock toggles its
/// bit, the redstone widget cycles the mode.
pub fn agitator_press(state: &mut Agitator, button: AgitatorGuiButton) {
    match button {
        AgitatorGuiButton::Lock(slot) => {
            if let Some(locked) = state.locks.get_mut(slot) {
                *locked = !*locked;
            }
        }
        AgitatorGuiButton::Redstone => state.rs_mode = state.rs_mode.next(),
    }
}

// ---------------------------------------------------------------------------
// The blazing infuser (`BlazingInfuserTileEntity`)
// ---------------------------------------------------------------------------

/// The infuser's slots: input 0, output 1, catalyst 2 (`SLOT_INPUT`/`SLOT_OUTPUT`/`SLOT_CATALYST`).
pub const INFUSER_SLOTS: usize = 3;
/// The slot the rod being infused sits in.
pub const INFUSER_INPUT: usize = 0;
/// The slot a finished rod is moved to.
pub const INFUSER_OUTPUT: usize = 1;
/// The slot one catalyst item sits in.
pub const INFUSER_CATALYST: usize = 2;
/// The infuser's buffer (`BlazingConfiguration.INFUSER_MAXENERGY`, `blazingInfuserMaxPower`).
pub const INFUSER_CAPACITY: i32 = 50_000;
/// FE one face takes in a tick (`INFUSER_ENERGY_INPUT_PERTICK`, `blazingInfuserRFPerTick`).
pub const INFUSER_INSERT_PER_TICK: i32 = 100;
/// FE one **run** costs (`INFUSER_USE_PER_TICK`, `blazingInfuserUsePerTick`) — a run, not a tick.
pub const INFUSER_USE_PER_RUN: i32 = 10;
/// The counter's reset value (`private int counter = 10`).
pub const INFUSER_COUNTER_START: i32 = 10;
/// The field is 10, the **period** is 11: `counter--` first, then `if (counter < 0) { counter = 10; … }`,
/// so the first operation lands on the 11th tick and then every 11 (not every 10).
pub const INFUSER_PERIOD: i32 = INFUSER_COUNTER_START + 1;
/// The percentage base of the catalyst factors (`100 * MAX_INFUSION_STEPS`).
pub const INFUSER_PERCENT: f32 = 100.0;
/// A catalyst's factor is a percentage of a **whole stack** of rods (`MAX_INFUSION_STEPS` = 64).
pub const INFUSER_STACK_STEPS: f32 = ROD_START_STEPS as f32;

/// One of the six catalysts `getCatalystImprovement` knows, with its `(quality, duration)` factors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Catalyst {
    /// `Items.REDSTONE`: `(40, 0)`.
    Redstone,
    /// `Items.GLOWSTONE_DUST`: `(10, 30)`.
    GlowstoneDust,
    /// `Items.QUARTZ`: `(0, 40)`.
    Quartz,
    /// `VariousModule.DIMENSIONALSHARD`: `(60, 60)`.
    DimensionalShard,
    /// `Items.NETHER_STAR`: `(120, 120)`.
    NetherStar,
    /// `Items.GHAST_TEAR`: `(80, 80)`.
    GhastTear,
}

impl Catalyst {
    /// `getCatalystImprovement(stack)`: the catalyst an item id names, `None` for anything else.
    #[must_use]
    pub fn of(item: &str) -> Option<Self> {
        match item {
            "minecraft:redstone" => Some(Self::Redstone),
            "minecraft:glowstone_dust" => Some(Self::GlowstoneDust),
            "minecraft:quartz" => Some(Self::Quartz),
            "rftoolsbase:dimensionalshard" => Some(Self::DimensionalShard),
            "minecraft:nether_star" => Some(Self::NetherStar),
            "minecraft:ghast_tear" => Some(Self::GhastTear),
            _ => None,
        }
    }

    /// The catalyst's quality percentage (`Pair.getLeft`).
    #[must_use]
    pub fn quality(self) -> f32 {
        match self {
            Self::Redstone => 40.0,
            Self::GlowstoneDust => 10.0,
            Self::Quartz => 0.0,
            Self::DimensionalShard => 60.0,
            Self::NetherStar => 120.0,
            Self::GhastTear => 80.0,
        }
    }

    /// The catalyst's duration percentage (`Pair.getRight`).
    #[must_use]
    pub fn duration(self) -> f32 {
        match self {
            Self::Redstone => 0.0,
            Self::GlowstoneDust => 30.0,
            Self::Quartz => 40.0,
            Self::DimensionalShard => 60.0,
            Self::NetherStar => 120.0,
            Self::GhastTear => 80.0,
        }
    }
}

/// An infuser's saved state: its store and the countdown that decides when a run happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Infuser {
    /// The store, an int in the saved compound (`energyStorage`).
    pub energy: i32,
    /// The countdown (`private int counter = 10`), tenths of a tick from a run's reset.
    pub counter: i32,
}

impl Default for Infuser {
    fn default() -> Self {
        Self {
            energy: 0,
            counter: INFUSER_COUNTER_START,
        }
    }
}

impl Infuser {
    /// One server tick (`tickServer`): count down, and at a counter tick infuse the input rod with
    /// one catalyst item — or move a finished rod to the output slot.
    ///
    /// The counter is decremented first and compared with **0**: from its reset value of 10 the
    /// first run is on the 11th tick, then every 11. A run needs a blazing rod with steps left, a
    /// catalyst in its slot and [`INFUSER_USE_PER_RUN`] FE; a rod already at zero steps leaves at a
    /// counter tick without either.
    pub fn tick(
        &mut self,
        enabled: bool,
        input: Option<Rod>,
        catalyst: Option<Catalyst>,
        output_free: bool,
    ) -> Infusion {
        if !enabled {
            return Infusion::default();
        }
        self.counter -= 1;
        if self.counter >= 0 {
            // The counter counts down even with nothing to do; only its wrap is a run's moment.
            return Infusion {
                changed: true,
                rod: input,
                ..Infusion::default()
            };
        }
        self.counter = INFUSER_COUNTER_START;
        let Some(rod) = input else {
            return Infusion {
                changed: true,
                ..Infusion::default()
            };
        };
        if rod.steps <= 0 {
            // A rod that is already finished (its last run could not move it) leaves the input slot
            // at a counter tick with no catalyst and no energy.
            return Infusion {
                changed: true,
                rod: Some(rod),
                moved: output_free,
                ..Infusion::default()
            };
        }
        let Some(catalyst) = catalyst else {
            return Infusion {
                changed: true,
                rod: Some(rod),
                ..Infusion::default()
            };
        };
        if self.energy < INFUSER_USE_PER_RUN {
            return Infusion {
                changed: true,
                rod: Some(rod),
                ..Infusion::default()
            };
        }
        // `energyStorage.consumeEnergy(INFUSER_USE_PER_TICK)`, then `steps--` and the two writes.
        self.energy -= INFUSER_USE_PER_RUN;
        let mut rod = rod;
        rod.steps -= 1;
        rod.quality += rod.quality * catalyst.quality() / (INFUSER_PERCENT * INFUSER_STACK_STEPS);
        rod.duration +=
            rod.duration * catalyst.duration() / (INFUSER_PERCENT * INFUSER_STACK_STEPS);
        Infusion {
            ran: true,
            rod: Some(rod),
            moved: rod.steps <= 0 && output_free,
            catalyst_used: true,
            changed: true,
        }
    }
}

/// What one infuser tick did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Infusion {
    /// `true` when a catalyst was consumed and the rod infused this tick.
    pub ran: bool,
    /// The rod as it stands after the tick (`None` when the input slot holds no rod).
    pub rod: Option<Rod>,
    /// `true` when the rod left the input slot for the output slot.
    pub moved: bool,
    /// `true` when one catalyst item was consumed.
    pub catalyst_used: bool,
    /// `true` when anything changed (the counter alone is enough).
    pub changed: bool,
}

/// A store read back from a saved compound, clamped to the infuser's buffer.
#[must_use]
pub fn clamp_infuser(energy: i32) -> i32 {
    energy.clamp(0, INFUSER_CAPACITY)
}

/// The blazing infuser's menu data slots, in the menu's order: the energy bar's
/// `[energy / 32, capacity / 32]` (`GuiBlazingInfuser`'s single `energybar`).
pub const INFUSER_MENU_DATA: usize = 2;

/// The infuser's menu data slots from its saved state (the tick writes them, the screen draws
/// them and `infuserui` prints them).
#[must_use]
pub fn infuser_menu_data(state: &Infuser) -> [i32; INFUSER_MENU_DATA] {
    energy_menu_data(state.energy, INFUSER_CAPACITY)
}

// ---------------------------------------------------------------------------
// The dimensional cell (`modules/dimensionalcell`, artefact @ e44463ca)
// ---------------------------------------------------------------------------

/// `DimensionalCellConfiguration.rfPerTick` (5000 FE a side a tick at the normal tier).
pub const DIM_RF_PER_TICK: i32 = 5_000;
/// `DimensionalCellConfiguration.rfPerNormalCell` (1,000,000 FE).
pub const DIM_RF_PER_NORMAL_CELL: i32 = 1_000_000;
/// `DimensionalCellConfiguration.simpleFactor` (4).
pub const DIM_SIMPLE_FACTOR: i32 = 4;
/// `DimensionalCellConfiguration.advancedFactor` (4).
pub const DIM_ADVANCED_FACTOR: i32 = 4;
/// FE a tick the cell gives an energy item in its charge slot
/// (`DimensionalCellConfiguration.CHARGEITEMPERTICK`, `powercellChargePerTick`, default 30,000).
pub const DIM_CHARGE_PER_TICK: i32 = 30_000;

/// A dimensional cell's tier (`blocks/DimensionalCellType.java`), read from the block's id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimTier {
    /// `rftoolspower:dimensionalcell_simple` (250,000 FE, 1,250 a side).
    Simple,
    /// `rftoolspower:dimensionalcell` (1,000,000 FE, 5,000 a side).
    Normal,
    /// `rftoolspower:dimensionalcell_advanced` (4,000,000 FE, 20,000 a side).
    Advanced,
    /// `rftoolspower:dimensionalcell_creative` (advanced numbers, generates FE every tick).
    Creative,
}

impl DimTier {
    /// The tier a dimensional cell block is, or `None` for any other block.
    #[must_use]
    pub fn of_block(id: &str) -> Option<Self> {
        match id {
            "rftoolspower:dimensionalcell" => Some(Self::Normal),
            "rftoolspower:dimensionalcell_simple" => Some(Self::Simple),
            "rftoolspower:dimensionalcell_advanced" => Some(Self::Advanced),
            "rftoolspower:dimensionalcell_creative" => Some(Self::Creative),
            _ => None,
        }
    }

    /// Upstream's `getPowerFactor`: 1 simple, 4 normal, 16 advanced/creative.
    #[must_use]
    pub const fn power_factor(self) -> i32 {
        match self {
            Self::Simple => 1,
            Self::Normal => DIM_SIMPLE_FACTOR,
            Self::Advanced | Self::Creative => DIM_ADVANCED_FACTOR * DIM_SIMPLE_FACTOR,
        }
    }

    /// One cell's capacity: `rfPerNormalCell × factor / simpleFactor`
    /// (`receiveEnergyLocal`:480 and `getMaxEnergyStored`:558).
    #[must_use]
    pub fn capacity(self) -> i32 {
        // Upstream multiplies in `long`, then clamps to `int` (our factors are small enough
        // that the product is exact in `i32`).
        DIM_RF_PER_NORMAL_CELL * self.power_factor() / DIM_SIMPLE_FACTOR
    }

    /// The most one face moves a tick: `(int)(rfPerTick × factor / simpleFactor ×
    /// (infusedFactor * 0.5 + 1))` at infusion zero (`getRfPerTickPerSide`:364).
    #[must_use]
    pub fn per_side(self) -> i32 {
        // The `(infusedFactor * .5 + 1)` term is 1 here: this family has no infusion carrier.
        DIM_RF_PER_TICK * self.power_factor() / DIM_SIMPLE_FACTOR
    }

    /// The readout's tier name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Simple => "simple",
            Self::Normal => "normal",
            Self::Advanced => "advanced",
            Self::Creative => "creative",
        }
    }
}

/// One dimensional cell: its tier, its own stored FE and the channel its card names (-1 unlinked).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DimCell {
    /// The cell's tier.
    pub tier: DimTier,
    /// The cell's own store, 0…[`DimTier::capacity`].
    pub energy: i32,
    /// The network id from the card's typed component; -1 when there is no card.
    pub network: i32,
}

/// The channel a card's int names: upstream's `PowerCardData.EMPTY` id -1 is unlinked.
#[must_use]
pub fn dim_card_network(card_id: i32) -> Option<i32> {
    (card_id >= 0).then_some(card_id)
}

/// Where a card click on a dimensional cell goes (this port's no-GUI stand-in for upstream's
/// two card slots: slot 0 links, slot 1 copies — `onUpdateSlot(1, stack)` writes the cell's
/// current `networkId` onto any non-empty card inserted there).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimCardRoute {
    /// Insert into slot 0 and bind the cell to the card's channel (`handleCardInsertion`).
    Link,
    /// Insert into slot 1 and write the cell's channel onto the card (`onUpdateSlot(1, …)`).
    Copy,
    /// Refuse: nothing is inserted and the card stays in the hand.
    Refuse,
}

/// The route for a card click: a linked card links an empty card slot, a blank card (or a
/// linked card when the card slot is taken) copies a linked cell's channel into the empty
/// copy slot, and everything else is refused.
#[must_use]
pub fn dim_card_route(
    cell_network: i32,
    card_id: i32,
    card_slot_taken: bool,
    copy_slot_taken: bool,
) -> DimCardRoute {
    if dim_card_network(card_id).is_some() && !card_slot_taken {
        return DimCardRoute::Link;
    }
    if !copy_slot_taken && dim_card_network(cell_network).is_some() {
        return DimCardRoute::Copy;
    }
    DimCardRoute::Refuse
}

/// What a linked pool can hold: the sum of its member cells' capacities
/// (`DimensionalCellNetwork.calculateMaximumEnergy`:117-125).
#[must_use]
pub fn dim_capacity(cells: &[DimCell]) -> i64 {
    cells
        .iter()
        .map(|cell| i64::from(cell.tier.capacity()))
        .sum()
}

/// What a linked pool holds: the sum of its member cells' stores (the network's one `energy` int).
#[must_use]
pub fn dim_stored(cells: &[DimCell]) -> i64 {
    cells.iter().map(|cell| i64::from(cell.energy.max(0))).sum()
}

/// Insert up to `request` into a pool, the asked cell first: capped by that cell's per-side rate
/// (`receiveEnergyFacing`:442-460) and by the pool's free room (`receiveEnergyMulti`:462-477).
pub fn dim_receive(cells: &mut [DimCell], request: u32) -> u32 {
    let Some(asked) = cells.first() else {
        return 0;
    };
    let mut left = request.min(u32::try_from(asked.tier.per_side()).unwrap_or(0));
    let mut taken = 0;
    for cell in cells.iter_mut() {
        if left == 0 {
            break;
        }
        let room = u32::try_from(cell.tier.capacity().saturating_sub(cell.energy)).unwrap_or(0);
        let put = left.min(room);
        cell.energy = cell.energy.saturating_add(i32::try_from(put).unwrap_or(0));
        left -= put;
        taken += put;
    }
    taken
}

/// What the dimensional cell offers its charge-slot item this tick (upstream
/// `handleChargingItem`: `min(CHARGEITEMPERTICK, getEnergyStored())`, then the item's own handler
/// caps it at its remaining room). `stored` is the pool's store — the local store when unlinked.
#[must_use]
pub fn dim_charge_step(stored: i64, room: i32) -> i32 {
    let stored = i32::try_from(stored.min(i64::from(i32::MAX))).unwrap_or(i32::MAX);
    stored.min(DIM_CHARGE_PER_TICK).min(room.max(0)).max(0)
}

/// Drain up to `request` FE from a pool, the asked cell first (upstream's network extract and this
/// port's OUTPUT drain): returns what actually moved.
pub fn dim_extract(cells: &mut [DimCell], request: u32) -> u32 {
    let mut left = request;
    let mut taken = 0;
    for cell in cells.iter_mut() {
        if left == 0 {
            break;
        }
        let take = left.min(u32::try_from(cell.energy.max(0)).unwrap_or(0));
        cell.energy -= i32::try_from(take).unwrap_or(0);
        left -= take;
        taken += take;
    }
    taken
}

/// The menu's energy bar is a per-mille ratio: the wire's data slot is an `i16`, so the store
/// itself does not fit for an advanced cell or a network. Upstream's `EnergyBar` carries
/// `value(energy)` / `maxValue(capacity)` as ints; the menu carries the ratio.
pub const DIM_BAR_MAX: i32 = 1000;

/// The bar's fill in per-mille of capacity: upstream's `EnergyBar.value(energy).maxValue(capacity)`
/// as the menu can carry it. 0 for an empty store or an absent capacity.
#[must_use]
pub fn dim_bar_value(stored: i64, capacity: i64) -> i32 {
    if capacity <= 0 {
        return 0;
    }
    let value = stored.max(0).saturating_mul(i64::from(DIM_BAR_MAX)) / capacity;
    i32::try_from(value.clamp(0, i64::from(DIM_BAR_MAX))).unwrap_or(DIM_BAR_MAX)
}

/// The bar's filled height in pixels for a per-mille value, clamped to the bar's own height.
#[must_use]
pub fn dim_bar_height(value: i32, height: i32) -> i32 {
    let value = value.clamp(0, DIM_BAR_MAX);
    value.saturating_mul(height.max(0)) / DIM_BAR_MAX
}

/// The lifetime counters ride the menu's data slots in kFE units (the wire is a short).
pub const DIM_STATS_SCALE: i64 = 1000;

/// A lifetime counter as a menu data slot: kFE, clamped to what the short can carry.
#[must_use]
pub fn dim_stats_slot(total: i64) -> i32 {
    let kfe = total.max(0) / DIM_STATS_SCALE;
    i32::try_from(kfe.min(i64::from(i16::MAX))).unwrap_or(i32::from(i16::MAX))
}

/// One button of the dimensional cell's screen (`GuiDimensionalCell.init`): the three
/// all-faces buttons and the stats clear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimGuiButton {
    /// `allnone` at (140,10,32,15): every face `NONE` (`ACTION_SETNONE`).
    AllNone,
    /// `allinput` at (140,27,32,15): every face `INPUT` (`ACTION_SETINPUT`).
    AllInput,
    /// `alloutput` at (140,44,32,15): every face `OUTPUT` (`ACTION_SETOUTPUT`).
    AllOutput,
    /// `clearstats` at (100,10,32,15): zero the lifetime counters (`ACTION_CLEARSTATS`).
    Stats,
}

impl DimGuiButton {
    /// Every button, in id order.
    pub const ALL: [Self; 4] = [Self::AllNone, Self::AllInput, Self::AllOutput, Self::Stats];

    /// The menu button id the screen sends for this button.
    #[must_use]
    pub const fn id(self) -> i32 {
        match self {
            Self::AllNone => 0,
            Self::AllInput => 1,
            Self::AllOutput => 2,
            Self::Stats => 3,
        }
    }

    /// The button a menu button id names, `None` for a foreign id.
    #[must_use]
    pub fn from_id(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|button| button.id() == id)
    }

    /// The button's rectangle in the screen, window-relative (`GuiDimensionalCell.init`).
    #[must_use]
    pub const fn rect(self) -> [f32; 4] {
        match self {
            Self::AllNone => [140.0, 10.0, 32.0, 15.0],
            Self::AllInput => [140.0, 27.0, 32.0, 15.0],
            Self::AllOutput => [140.0, 44.0, 32.0, 15.0],
            Self::Stats => [100.0, 10.0, 32.0, 15.0],
        }
    }

    /// The button's caption, as the artefact draws it.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::AllNone => "None",
            Self::AllInput => "In",
            Self::AllOutput => "Out",
            Self::Stats => "Stats",
        }
    }

    /// The button under a window-relative point, `None` outside every rectangle.
    #[must_use]
    pub fn at(point: [f32; 2]) -> Option<Self> {
        Self::ALL.into_iter().find(|button| {
            let [x, y, w, h] = button.rect();
            point[0] >= x && point[0] < x + w && point[1] >= y && point[1] < y + h
        })
    }
}

/// Every face set to one mode: upstream's `setAllNone`/`setAllInput`/`setAllOutput`.
#[must_use]
pub fn dim_all_sides(mode: SideMode) -> Sides {
    let mut sides = Sides::fresh();
    for face in 0..6 {
        sides.set(face, mode);
    }
    sides
}

/// The two observable fields a broken dimensional cell writes onto its dropped item.
///
/// The artefact's `DimensionalCellData` record (`data/DimensionalCellData.java` @ `e44463ca`) is
/// `{energy, totalInserted, totalExtracted, networkId}` and its loot copies
/// `rftoolspower:dimensional_cell_data` (`mcjtylib:item_energy` carries the store). This port keeps
/// the two fields that change behaviour — the store and the channel — on the item's
/// `minecraft:block_entity_data`; the two lifetime counters are statistics upstream does not read
/// back on placement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DimCellPayload {
    /// The cell's own store (`DimensionalCellData.energy`).
    pub energy: i32,
    /// The channel from the card (`DimensionalCellData.networkId`, -1 when unlinked).
    pub network_id: i32,
}

/// The payload a broken cell carries: its store and channel, verbatim.
#[must_use]
pub fn dim_drop_payload(cell: &DimCell) -> DimCellPayload {
    DimCellPayload {
        energy: cell.energy,
        network_id: cell.network,
    }
}

/// A placed item's payload restored: the channel is kept and the store is clamped to the tier
/// (`DimensionalCellBlock.setPlacedBy` plus `receiveEnergyLocal`'s `capacity - energy` insert
/// clamp at `e44463ca`).
#[must_use]
pub fn dim_restore_payload(payload: DimCellPayload, capacity: i32) -> DimCellPayload {
    DimCellPayload {
        energy: payload.energy.clamp(0, capacity),
        network_id: payload.network_id,
    }
}

/// The parent item at the centre of the simple and normal dimensional-cell recipes
/// (jar `data/rftoolspower/recipe/dimensionalcell_simple.json`: the `qFq` row, `F` =
/// `rftoolsbase:machine_frame`). It is carried by the `rftoolsbase` package, so the two
/// recipes craft only in a game that also loads that package.
pub const DIM_CELL_PARENT_FRAME: &str = "rftoolsbase:machine_frame";

/// The `*` ingredient of the advanced dimensional-cell recipe (jar
/// `data/rftoolspower/recipe/dimensionalcell_advanced.json`: the `*K*` row, `*` =
/// `rftoolsbase:infused_diamond`). It is carried by the `rftoolsbase` package
/// (present in its 0.2.5 package census, slice 22 gate), so the recipe crafts
/// only in a game that also loads that package.
pub const DIM_CELL_ADVANCED_INFUSED_DIAMOND: &str = "rftoolsbase:infused_diamond";

/// The centre item of the advanced dimensional-cell recipe (jar
/// `data/rftoolspower/recipe/dimensionalcell_advanced.json`: `K` =
/// `rftoolspower:dimensionalcell`, this port's own normal tier).
pub const DIM_CELL_ADVANCED_CENTRE: &str = "rftoolspower:dimensionalcell";

/// One carried dimensional-cell recipe: its result and the exact ingredient counts its
/// shaped pattern consumes (jar `data/rftoolspower/recipe/dimensionalcell*.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DimCellRecipe {
    /// The cell tier the recipe makes.
    pub tier: DimTier,
    /// The result item id (`result.id`).
    pub result_id: &'static str,
    /// How many cells one craft makes (`result.count`, 1 in the jar).
    pub result_count: u32,
    /// `(item, count)` consumed per craft, aggregated per item.
    pub ingredients: &'static [(&'static str, u32)],
}

/// The recipe for a cell tier, or `None` for the creative tier, which has no
/// recipe upstream. The advanced tier's `*` cells are
/// [`DIM_CELL_ADVANCED_INFUSED_DIAMOND`] and its centre is
/// [`DIM_CELL_ADVANCED_CENTRE`].
#[must_use]
pub fn dimcell_recipe(tier: DimTier) -> Option<DimCellRecipe> {
    match tier {
        DimTier::Simple => Some(DimCellRecipe {
            tier,
            result_id: "rftoolspower:dimensionalcell_simple",
            result_count: 1,
            // RdR / qFq / RdR in the jar's recipe.
            ingredients: &[
                ("minecraft:redstone_block", 4),
                ("minecraft:diamond", 2),
                ("minecraft:quartz", 2),
                (DIM_CELL_PARENT_FRAME, 1),
            ],
        }),
        DimTier::Normal => Some(DimCellRecipe {
            tier,
            result_id: "rftoolspower:dimensionalcell",
            result_count: 1,
            // RdR / PFP / ReR in the jar's recipe.
            ingredients: &[
                ("minecraft:redstone_block", 4),
                ("minecraft:diamond", 1),
                ("minecraft:prismarine_shard", 2),
                (DIM_CELL_PARENT_FRAME, 1),
                ("minecraft:emerald", 1),
            ],
        }),
        DimTier::Advanced => Some(DimCellRecipe {
            tier,
            result_id: "rftoolspower:dimensionalcell_advanced",
            result_count: 1,
            // R*R / *K* / R*R in the jar's recipe.
            ingredients: &[
                ("minecraft:redstone_block", 4),
                (DIM_CELL_ADVANCED_INFUSED_DIAMOND, 4),
                (DIM_CELL_ADVANCED_CENTRE, 1),
            ],
        }),
        // Creative has no recipe upstream.
        DimTier::Creative => None,
    }
}

/// Whether `centre_item` in the pattern's centre cell completes this tier's recipe: the
/// simple and normal patterns centre on [`DIM_CELL_PARENT_FRAME`], the advanced
/// pattern on [`DIM_CELL_ADVANCED_CENTRE`], so any other item (the stone
/// differential) crafts nothing. The creative tier has no recipe upstream.
#[must_use]
pub fn dimcell_recipe_crafts(tier: DimTier, centre_item: &str) -> bool {
    match tier {
        DimTier::Simple | DimTier::Normal => centre_item == DIM_CELL_PARENT_FRAME,
        DimTier::Advanced => centre_item == DIM_CELL_ADVANCED_CENTRE,
        DimTier::Creative => false,
    }
}

/// The parent item at the centre of the coal generator recipe (jar
/// `data/rftoolspower/recipe/coalgenerator.json`: the `cFc` row, `F` =
/// `rftoolsbase:machine_frame`). It is carried by the `rftoolsbase` package, so the
/// recipe crafts only in a game that also loads that package.
pub const GENERATOR_PARENT_FRAME: &str = "rftoolsbase:machine_frame";

/// The coal ingredient of the coal generator recipe, as the tag the jar declares
/// (`#minecraft:coals`, six cells of the `cTc`/`cFc`/`cTc` pattern).
pub const GENERATOR_COAL_TAG: &str = "#minecraft:coals";

/// Why recipes naming `rftoolsbase:infused_enderpearl` stay blocked: the parent
/// package does not carry it (0 hits, re-verified for slice 19).
pub const INFUSED_ENDERPEARL_BLOCKER: &str = "rftoolsbase:infused_enderpearl-absent";

/// Why recipes naming `#c:rods/blaze` stay blocked: no tag file defines it in
/// either tree (0 hits, re-verified for slice 19).
pub const BLAZE_RODS_BLOCKER: &str = "#c:rods/blaze-absent";

/// The carried coal generator recipe: its result and the exact ingredient counts
/// its shaped pattern consumes (jar `data/rftoolspower/recipe/coalgenerator.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeneratorRecipe {
    /// The result item id (`result.id`).
    pub result_id: &'static str,
    /// How many generators one craft makes (`result.count`, 1 in the jar).
    pub result_count: u32,
    /// `(item, count)` consumed per craft, aggregated per ingredient.
    pub ingredients: &'static [(&'static str, u32)],
}

/// The coal generator recipe, centred on [`GENERATOR_PARENT_FRAME`].
#[must_use]
pub fn generator_recipe() -> GeneratorRecipe {
    GeneratorRecipe {
        result_id: "rftoolspower:coalgenerator",
        result_count: 1,
        // cTc / cFc / cTc in the jar's recipe.
        ingredients: &[
            (GENERATOR_COAL_TAG, 6),
            ("minecraft:redstone_torch", 2),
            (GENERATOR_PARENT_FRAME, 1),
        ],
    }
}

/// Whether `centre_item` in the pattern's centre cell completes the generator
/// recipe: it centres on [`GENERATOR_PARENT_FRAME`], so any other item (the stone
/// differential) crafts nothing.
#[must_use]
pub fn generator_recipe_crafts(centre_item: &str) -> bool {
    centre_item == GENERATOR_PARENT_FRAME
}

/// The parent item at the centre of the power monitor recipe (jar
/// `data/rftoolspower/recipe/power_monitor.json`: the `rAr` row, `A` =
/// `rftoolsbase:machine_base`). It is carried by the `rftoolsbase` package, so the
/// recipe crafts only in a game that also loads that package.
pub const MONITOR_PARENT_BASE: &str = "rftoolsbase:machine_base";

/// The carried power monitor recipe: its result and the exact ingredient counts
/// its shaped pattern consumes (jar `data/rftoolspower/recipe/power_monitor.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonitorRecipe {
    /// The result item id (`result.id`).
    pub result_id: &'static str,
    /// How many monitors one craft makes (`result.count`, 1 in the jar).
    pub result_count: u32,
    /// `(item, count)` consumed per craft, aggregated per ingredient.
    pub ingredients: &'static [(&'static str, u32)],
}

/// The power monitor recipe, centred on [`MONITOR_PARENT_BASE`].
#[must_use]
pub fn monitor_recipe() -> MonitorRecipe {
    MonitorRecipe {
        result_id: "rftoolspower:power_monitor",
        result_count: 1,
        // " P " / "rAr" / " R " in the jar's recipe.
        ingredients: &[
            ("minecraft:comparator", 1),
            ("minecraft:redstone", 2),
            (MONITOR_PARENT_BASE, 1),
            ("minecraft:redstone_block", 1),
        ],
    }
}

/// Whether `centre_item` in the pattern's centre cell completes the monitor
/// recipe: it centres on [`MONITOR_PARENT_BASE`], so any other item (the stone
/// differential of phase T) crafts nothing.
#[must_use]
pub fn monitor_recipe_crafts(centre_item: &str) -> bool {
    centre_item == MONITOR_PARENT_BASE
}

/// The parent item at the centre of the ender monitor recipe (jar
/// `data/rftoolspower/recipe/ender_monitor.json`: the `rAr` row, `A` =
/// `rftoolsbase:machine_base`).
pub const ENDER_MONITOR_PARENT_BASE: &str = "rftoolsbase:machine_base";

/// The ender-pearl ingredient of the ender monitor recipe, as the tag the jar
/// declares (`#c:ender_pearls`, one cell of the `" o "/"rAr"/"TrT"` pattern).
pub const ENDER_MONITOR_PEARL_TAG: &str = "#c:ender_pearls";

/// The carried ender monitor recipe: its result and the exact ingredient counts
/// its shaped pattern consumes (jar `data/rftoolspower/recipe/ender_monitor.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnderMonitorRecipe {
    /// The result item id (`result.id`).
    pub result_id: &'static str,
    /// How many ender monitors one craft makes (`result.count`, 1 in the jar).
    pub result_count: u32,
    /// `(item, count)` consumed per craft, aggregated per ingredient.
    pub ingredients: &'static [(&'static str, u32)],
}

/// The ender monitor recipe, centred on [`ENDER_MONITOR_PARENT_BASE`].
#[must_use]
pub fn ender_monitor_recipe() -> EnderMonitorRecipe {
    EnderMonitorRecipe {
        result_id: "rftoolspower:ender_monitor",
        result_count: 1,
        // " o " / "rAr" / "TrT" in the jar's recipe.
        ingredients: &[
            (ENDER_MONITOR_PEARL_TAG, 1),
            ("minecraft:redstone", 3),
            (ENDER_MONITOR_PARENT_BASE, 1),
            ("minecraft:redstone_torch", 2),
        ],
    }
}

/// Whether `centre_item` in the pattern's centre cell completes the ender
/// monitor recipe: it centres on [`ENDER_MONITOR_PARENT_BASE`], so any other
/// item (the stone differential) crafts nothing.
#[must_use]
pub fn ender_monitor_recipe_crafts(centre_item: &str) -> bool {
    centre_item == ENDER_MONITOR_PARENT_BASE
}

/// The parent item at the centre of the cell1 recipe (jar
/// `data/rftoolspower/recipe/cell1.json`: the `KFK` row, `F` =
/// `rftoolsbase:machine_frame`). It is carried by the `rftoolsbase` package, so
/// the recipe crafts only in a game that also loads that package.
pub const CELL1_PARENT_FRAME: &str = "rftoolsbase:machine_frame";

/// This port's own edge-mid ingredient of the cell1 recipe (jar
/// `data/rftoolspower/recipe/cell1.json`: the `K` cells of the `rKr`/`KFK`/`rKr`
/// pattern).
pub const CELL1_POWER_CORE: &str = "rftoolspower:power_core1";

/// The carried cell1 recipe: its result and the exact ingredient counts its
/// shaped pattern consumes (jar `data/rftoolspower/recipe/cell1.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell1Recipe {
    /// The result item id (`result.id`).
    pub result_id: &'static str,
    /// How many cells one craft makes (`result.count`, 1 in the jar).
    pub result_count: u32,
    /// `(item, count)` consumed per craft, aggregated per ingredient.
    pub ingredients: &'static [(&'static str, u32)],
}

/// The cell1 recipe, centred on [`CELL1_PARENT_FRAME`] with
/// [`CELL1_POWER_CORE`] in the four edge-mid cells.
#[must_use]
pub fn cell1_recipe() -> Cell1Recipe {
    Cell1Recipe {
        result_id: "rftoolspower:cell1",
        result_count: 1,
        // rKr / KFK / rKr in the jar's recipe.
        ingredients: &[
            ("minecraft:redstone", 4),
            (CELL1_POWER_CORE, 4),
            (CELL1_PARENT_FRAME, 1),
        ],
    }
}

/// Whether `centre_item` in the pattern's centre cell completes the cell1
/// recipe: it centres on [`CELL1_PARENT_FRAME`], so any other item (the stone
/// differential of phase AC) crafts nothing.
#[must_use]
pub fn cell1_recipe_crafts(centre_item: &str) -> bool {
    centre_item == CELL1_PARENT_FRAME
}

/// The parent item at the centre of the endergenic recipe (jar
/// `data/rftoolspower/recipe/endergenic.json`: the `ZFZ` row, `F` =
/// `rftoolsbase:machine_frame`).
pub const ENDERGENIC_PARENT_FRAME: &str = "rftoolsbase:machine_frame";

/// The parent's infused pearl in the endergenic recipe's two edge-mid cells
/// (jar `Z` cells; owner tree is the `rftoolsbase` package).
pub const ENDERGENIC_INFUSED_PEARL: &str = "rftoolsbase:infused_enderpearl";

/// The endergenic recipe's pearl tag (`o` cells; the parent package ships
/// `data/c/tags/item/ender_pearls.json` = `minecraft:ender_pearl`).
pub const ENDERGENIC_PEARL_TAG: &str = "#c:ender_pearls";

/// The carried endergenic recipe: its result and the exact ingredient counts
/// its shaped pattern consumes (jar `data/rftoolspower/recipe/endergenic.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndergenicRecipe {
    /// The result item id (`result.id`).
    pub result_id: &'static str,
    /// How many cells one craft makes (`result.count`, 1 in the jar).
    pub result_count: u32,
    /// `(item, count)` consumed per craft, aggregated per ingredient.
    pub ingredients: &'static [(&'static str, u32)],
}

/// The pearl injector's recipe stays `blocked(#c:chests-absent)`: no package
/// loaded beside this one defines `data/c/tags/item/chests.json` at the pin
/// (gate log `endergenic-recipe-gate.log`), so its `C` cell can never match.
pub const INJECTOR_CHEST_TAG_BLOCKER: &str = "#c:chests-absent";

/// The endergenic recipe, centred on [`ENDERGENIC_PARENT_FRAME`].
#[must_use]
pub fn endergenic_recipe() -> EndergenicRecipe {
    EndergenicRecipe {
        result_id: "rftoolspower:endergenic",
        result_count: 1,
        // "dod"/"ZFZ"/"dod" in the jar's recipe.
        ingredients: &[
            ("minecraft:diamond", 4),
            (ENDERGENIC_PEARL_TAG, 2),
            (ENDERGENIC_INFUSED_PEARL, 2),
            (ENDERGENIC_PARENT_FRAME, 1),
        ],
    }
}

/// Whether `centre_item` in the pattern's centre cell completes the
/// endergenic recipe: it centres on [`ENDERGENIC_PARENT_FRAME`], so any other
/// item (the stone differential of phase AK) crafts nothing.
#[must_use]
pub fn endergenic_recipe_crafts(centre_item: &str) -> bool {
    centre_item == ENDERGENIC_PARENT_FRAME
}

/// The parent item at the centre of the power level recipe (jar
/// `data/rftoolspower/recipe/power_level.json`: the `rAr` row, `A` =
/// `rftoolsbase:machine_base`).
pub const POWERLEVEL_PARENT_BASE: &str = "rftoolsbase:machine_base";

/// The glass-pane tag in the power level recipe's top-centre cell (jar `P`
/// cell; the parent package ships `data/c/tags/item/glass_panes.json`).
pub const POWERLEVEL_GLASS_TAG: &str = "#c:glass_panes";

/// The carried power level recipe: its result and the exact ingredient
/// counts its shaped pattern consumes (jar
/// `data/rftoolspower/recipe/power_level.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerLevelRecipe {
    /// The result item id (`result.id`).
    pub result_id: &'static str,
    /// How many cells one craft makes (`result.count`, 1 in the jar).
    pub result_count: u32,
    /// `(item, count)` consumed per craft, aggregated per ingredient.
    pub ingredients: &'static [(&'static str, u32)],
}

/// The power level recipe, centred on [`POWERLEVEL_PARENT_BASE`].
#[must_use]
pub fn powerlevel_recipe() -> PowerLevelRecipe {
    PowerLevelRecipe {
        result_id: "rftoolspower:power_level",
        result_count: 1,
        // " P "/"rAr"/" R " in the jar's recipe.
        ingredients: &[
            (POWERLEVEL_GLASS_TAG, 1),
            ("minecraft:redstone", 2),
            (POWERLEVEL_PARENT_BASE, 1),
            ("minecraft:redstone_block", 1),
        ],
    }
}

/// Whether `centre_item` in the pattern's centre cell completes the power
/// level recipe: it centres on [`POWERLEVEL_PARENT_BASE`], so any other
/// item (the stone differential of phase AW) crafts nothing.
#[must_use]
pub fn powerlevel_recipe_crafts(centre_item: &str) -> bool {
    centre_item == POWERLEVEL_PARENT_BASE
}

/// The parent item in the power core 2 recipe's four corner cells (jar
/// `data/rftoolspower/recipe/power_core2.json`: the `s` cells;
/// `rftoolsbase:dimensionalshard`).
pub const POWERCORE2_SHARD: &str = "rftoolsbase:dimensionalshard";

/// The carried power core 2 recipe: its result and the exact ingredient
/// counts its shaped pattern consumes (jar
/// `data/rftoolspower/recipe/power_core2.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerCore2Recipe {
    /// The result item id (`result.id`).
    pub result_id: &'static str,
    /// How many cells one craft makes (`result.count`, 1 in the jar).
    pub result_count: u32,
    /// `(item, count)` consumed per craft, aggregated per ingredient.
    pub ingredients: &'static [(&'static str, u32)],
}

/// The power core 2 recipe, cornered on [`POWERCORE2_SHARD`].
#[must_use]
pub fn powercore2_recipe() -> PowerCore2Recipe {
    PowerCore2Recipe {
        result_id: "rftoolspower:power_core2",
        result_count: 1,
        // "ses"/"rRr"/"srs" in the jar's recipe.
        ingredients: &[
            (POWERCORE2_SHARD, 4),
            ("minecraft:emerald", 1),
            ("minecraft:redstone", 3),
            ("minecraft:redstone_block", 1),
        ],
    }
}

/// Whether `corner_item` in the pattern's corner cells completes the
/// power core 2 recipe: the corners are the parent shard, so any other
/// item (the diamond differential) crafts nothing.
#[must_use]
pub fn powercore2_recipe_crafts(corner_item: &str) -> bool {
    corner_item == POWERCORE2_SHARD
}

/// The carried cell2 recipe: its result and the exact ingredient counts
/// its shaped pattern consumes (jar
/// `data/rftoolspower/recipe/cell2.json`, the inner shaped recipe of the
/// `copy_components` wrapper).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell2Recipe {
    /// The result item id (`result.id`).
    pub result_id: &'static str,
    /// How many cells one craft makes (`result.count`, 1 in the jar).
    pub result_count: u32,
    /// `(item, count)` consumed per craft, aggregated per ingredient.
    pub ingredients: &'static [(&'static str, u32)],
}

/// The cell2 recipe, centred on a `cell1` whose stored energy the
/// `copy_components` kind copies onto the result.
#[must_use]
pub fn cell2_recipe() -> Cell2Recipe {
    Cell2Recipe {
        result_id: "rftoolspower:cell2",
        result_count: 1,
        // "rKr"/"KPK"/"rKr" in the jar's inner shaped recipe.
        ingredients: &[
            ("rftoolspower:power_core2", 4),
            ("rftoolspower:cell1", 1),
            ("minecraft:redstone", 4),
        ],
    }
}

/// The energy the cell2 result carries: the centre cell1's stored energy,
/// copied verbatim (`Some(0)` stays a present zero; `None` — an unseeded
/// centre with no stored-energy payload — copies nothing).
#[must_use]
pub fn cell2_copied_energy(centre_energy: Option<i64>) -> Option<i64> {
    centre_energy
}

/// The carried cell3 recipe: its result and the exact ingredient counts
/// its shaped pattern consumes (jar
/// `data/rftoolspower/recipe/cell3.json`, the inner shaped recipe of the
/// `copy_components` wrapper).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell3Recipe {
    /// The result item id (`result.id`).
    pub result_id: &'static str,
    /// How many cells one craft makes (`result.count`, 1 in the jar).
    pub result_count: u32,
    /// `(item, count)` consumed per craft, aggregated per ingredient.
    pub ingredients: &'static [(&'static str, u32)],
}

/// The cell3 recipe, centred on a `cell2` whose stored energy the
/// `copy_components` kind copies onto the result.
#[must_use]
pub fn cell3_recipe() -> Cell3Recipe {
    Cell3Recipe {
        result_id: "rftoolspower:cell3",
        result_count: 1,
        // "rKr"/"KPK"/"rKr" in the jar's inner shaped recipe.
        ingredients: &[
            ("rftoolspower:power_core3", 4),
            ("rftoolspower:cell2", 1),
            ("minecraft:redstone", 4),
        ],
    }
}

/// The energy the cell3 result carries: the centre cell2's stored energy,
/// copied verbatim (`Some(0)` stays a present zero; `None` — an unseeded
/// centre with no stored-energy payload — copies nothing).
#[must_use]
pub fn cell3_copied_energy(centre_energy: Option<i64>) -> Option<i64> {
    centre_energy
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A generator burning one coal, filled to `energy`.
    fn burning(energy: i32) -> Generator {
        let mut generator = Generator {
            energy,
            ..Generator::new()
        };
        assert!(generator.load(Fuel::Coal));
        generator
    }

    #[test]
    fn a_coal_burns_600_ticks_for_36_000_fe() {
        let mut generator = Generator::new();
        assert!(generator.load(Fuel::Coal));
        assert_eq!(generator.burn_max, 600, "the burn bar's denominator");
        let mut made = 0;
        for _ in 0..600 {
            made += generator.tick();
        }
        assert_eq!(made, 36_000, "600 ticks x 60 FE");
        assert_eq!(generator.energy, 36_000);
        assert!(!generator.burning(), "the coal is spent");
        assert_eq!(generator.tick(), 0, "and now it makes nothing");
    }

    #[test]
    fn a_coal_block_burns_nine_times_as_long() {
        let mut generator = Generator::new();
        assert!(generator.load(Fuel::CoalBlock));
        assert_eq!(generator.burn_max, 5_400);
        let mut made = 0;
        for _ in 0..5_400 {
            made += generator.tick();
        }
        assert_eq!(made, 324_000, "5,400 ticks x 60 FE");
        assert_eq!(generator.energy, 324_000);
    }

    // Slice 31 — the fuel-slot payload a broken generator carries (Gaps 8).

    #[test]
    fn a_fuelled_slot_rides_on_the_broken_item() {
        assert_eq!(
            fuel_payload("minecraft:coal", 3),
            Some(("minecraft:coal", 3)),
            "a coal stack in the fuel slot rides beside the store"
        );
        assert_eq!(
            fuel_payload("minecraft:coal_block", 1),
            Some(("minecraft:coal_block", 1))
        );
        assert_eq!(
            fuel_payload("minecraft:coal", 0),
            None,
            "empty carries nothing"
        );
        assert_eq!(
            fuel_payload("minecraft:stone", 5),
            None,
            "a non-fuel never encodes (the slot only ever holds fuel)"
        );
        assert_eq!(
            fuel_payload("minecraft:coal", 65),
            None,
            "more than one slotful cannot have been in the slot"
        );
    }

    #[test]
    fn a_restored_fuel_payload_clamps_to_the_slot() {
        assert_eq!(
            fuel_restored("minecraft:charcoal", 2),
            Some(("minecraft:charcoal", 2))
        );
        assert_eq!(
            fuel_restored("minecraft:coal", 999),
            Some(("minecraft:coal", 64)),
            "a doctored count clamps to one slotful"
        );
        assert_eq!(fuel_restored("minecraft:coal", 0), None);
        assert_eq!(fuel_restored("minecraft:coal", -3), None);
        assert_eq!(
            fuel_restored("minecraft:diamond", 4),
            None,
            "a non-fuel payload restores nothing into the fuel slot"
        );
    }

    // Slice 34 - the charge and infusion slots' payloads (Gaps 8's remainder).

    #[test]
    fn a_filled_slot_rides_on_the_broken_item() {
        assert_eq!(slot_payload(1), Some(1), "one item rides");
        assert_eq!(slot_payload(64), Some(64), "a whole slotful rides");
        assert_eq!(slot_payload(0), None, "an empty slot carries nothing");
        assert_eq!(
            slot_payload(65),
            None,
            "more than one slotful cannot have been in the slot"
        );
    }

    #[test]
    fn a_restored_slot_payload_clamps_to_the_slot() {
        assert_eq!(slot_restored(3), Some(3));
        assert_eq!(
            slot_restored(999),
            Some(64),
            "a doctored count clamps to one slotful"
        );
        assert_eq!(slot_restored(0), None, "zero restores nothing");
    }

    #[test]
    fn charcoal_burns_like_coal_and_stone_is_no_fuel() {
        assert_eq!(Fuel::of("minecraft:charcoal"), Some(Fuel::Charcoal));
        assert_eq!(
            Fuel::Charcoal.burn_ticks(),
            Fuel::Coal.burn_ticks(),
            "charcoal is the same 600 ticks"
        );
        assert_eq!(Fuel::of("minecraft:coal_block"), Some(Fuel::CoalBlock));
        for other in [
            "minecraft:stone",
            "minecraft:stick",
            "minecraft:charcoal_block",
            "rftoolspower:coalgenerator",
        ] {
            assert_eq!(Fuel::of(other), None, "{other} is not fuel");
        }
    }

    #[test]
    fn an_unfuelled_generator_makes_nothing() {
        let mut generator = Generator::new();
        for _ in 0..100 {
            assert_eq!(generator.tick(), 0);
        }
        assert_eq!(generator.energy, 0, "no fuel, no FE — the differential");
        assert!(!generator.lit(true));
        assert!(generator.wants_fuel(), "an idle generator wants fuel");
    }

    // Slice 49 - the coal generator GUI's redstone widget (Gaps 4's last line).

    #[test]
    fn the_generator_menu_data_is_the_bar_and_the_redstone() {
        let mut state = Generator::new();
        state.energy = 250_000;
        let data = generator_menu_data(&state, RedstoneMode::Off);
        assert_eq!(data[0], 250_000 / MENU_SCALE, "the bar is the store / 32");
        assert_eq!(data[1], CAPACITY / MENU_SCALE);
        assert_eq!(
            data[GENERATOR_DATA_REDSTONE],
            RedstoneMode::Off.ordinal(),
            "the widget's slot is the mode's ordinal"
        );
        assert_eq!(generator_redstone(&data), RedstoneMode::Off);
        assert_eq!(
            generator_redstone(&[]),
            RedstoneMode::Ignored,
            "before the first tick the menu has sent no mode, so the widget reads a fresh machine"
        );
        assert_eq!(
            generator_redstone(&[0, 0, 9]),
            RedstoneMode::Ignored,
            "a doctored ordinal reads the default"
        );
    }

    #[test]
    fn a_generator_gui_button_hit_tests_the_artefact_rectangle() {
        let button = GeneratorGuiButton::Redstone;
        assert_eq!(button.rect(), [154.0, 46.0, 16.0, 16.0], "the .gui hint");
        assert_eq!(GeneratorGuiButton::at([154.0, 46.0]), Some(button));
        assert_eq!(GeneratorGuiButton::at([169.9, 61.9]), Some(button));
        assert_eq!(
            GeneratorGuiButton::at([170.0, 46.0]),
            None,
            "the right edge is exclusive"
        );
        assert_eq!(GeneratorGuiButton::at([153.9, 46.0]), None);
        assert_eq!(GeneratorGuiButton::at([154.0, 62.0]), None);
        assert_eq!(GeneratorGuiButton::from_id(0), Some(button));
        assert_eq!(button.id(), 0);
        assert_eq!(
            GeneratorGuiButton::from_id(1),
            None,
            "the coal generator has one control, not the agitator's ten"
        );
    }

    #[test]
    fn a_redstone_press_cycles_the_generator_mode() {
        let mut mode = RedstoneMode::Ignored;
        for expected in [RedstoneMode::Off, RedstoneMode::On, RedstoneMode::Ignored] {
            generator_press(&mut mode, GeneratorGuiButton::Redstone);
            assert_eq!(mode, expected, "the widget cycles all three modes");
        }
    }

    #[test]
    fn redstone_mode_parses_and_names_its_upstream_modes() {
        assert_eq!(
            RedstoneMode::default(),
            RedstoneMode::Ignored,
            "McJtyLib's BaseBEData default is REDSTONE_IGNORED"
        );
        for mode in RedstoneMode::ALL {
            assert_eq!(
                RedstoneMode::parse_saved(mode.saved()),
                Some(mode),
                "saved roundtrip"
            );
            assert_eq!(
                RedstoneMode::parse_command(mode.command_name()),
                Some(mode),
                "command roundtrip"
            );
        }
        assert_eq!(
            RedstoneMode::parse_command("Off"),
            Some(RedstoneMode::Off),
            "the command word is read case-insensitively"
        );
        assert_eq!(RedstoneMode::parse_command("maybe"), None);
        assert_eq!(
            RedstoneMode::parse_saved("ignored"),
            None,
            "saved names are exact"
        );
        assert_eq!(
            RedstoneMode::ALL.map(RedstoneMode::saved),
            ["Ignored", "Off", "On"],
            "upstream's declaration order and descriptions"
        );
    }

    #[test]
    fn redstone_mode_gates_the_machine_like_is_machine_enabled() {
        // GenericTileEntity.isMachineEnabled(): IGNORED always runs, OFF refuses while powered,
        // ON refuses while unpowered.
        assert!(RedstoneMode::Ignored.enabled(false));
        assert!(RedstoneMode::Ignored.enabled(true));
        assert!(RedstoneMode::Off.enabled(false));
        assert!(!RedstoneMode::Off.enabled(true));
        assert!(!RedstoneMode::On.enabled(false));
        assert!(RedstoneMode::On.enabled(true));
    }

    #[test]
    fn a_disabled_generator_neither_burns_nor_eats_fuel() {
        let mut generator = burning(0);
        let burn = generator.burn;
        assert_eq!(
            generator.tick_enabled(false, 0),
            0,
            "a disabled machine makes nothing"
        );
        assert_eq!(generator.burn, burn, "and spends no burn");
        assert!(
            !generator.lit(false),
            "a disabled machine is not lit, even while burning"
        );
        assert!(generator.lit(true));
        assert!(
            !generator.load_enabled(false, Fuel::Coal, 0),
            "and loads no fuel: the load lives inside the gated generation"
        );
        assert_eq!(
            generator.tick_enabled(true, 0),
            60,
            "enabled, it burns again"
        );
    }

    #[test]
    fn the_buffer_clamps_at_the_capacity_and_still_burns() {
        let mut generator = burning(CAPACITY - 5);
        assert_eq!(generator.tick(), 5, "five FE of room");
        assert_eq!(generator.energy, CAPACITY);
        assert_eq!(generator.tick(), 0, "a full buffer stores nothing more");
        assert_eq!(generator.energy, CAPACITY);
        assert!(
            generator.burning(),
            "upstream keeps burning — the fuel is spent anyway"
        );
    }

    #[test]
    fn one_fuel_item_at_a_time() {
        let mut generator = Generator::new();
        assert!(generator.wants_fuel());
        assert!(generator.load(Fuel::Coal));
        assert!(!generator.wants_fuel(), "still burning");
        assert!(
            !generator.load(Fuel::Charcoal),
            "no second item while burning"
        );
        assert_eq!(
            generator.burn, TICKS_PER_COAL,
            "the second load changed nothing"
        );
        for _ in 0..TICKS_PER_COAL {
            generator.tick();
        }
        assert!(
            generator.wants_fuel(),
            "spent: the next tick loads the next item"
        );
    }

    #[test]
    fn the_burn_bar_keeps_its_denominator() {
        let mut generator = burning(0);
        for _ in 0..100 {
            generator.tick();
        }
        assert_eq!(generator.burn, 500);
        assert_eq!(
            generator.burn_max, 600,
            "the bar shrinks, the denominator does not"
        );
    }

    #[test]
    fn a_doctored_item_is_clamped_on_restore() {
        assert_eq!(
            restored(999_999, 0, 0).energy,
            CAPACITY,
            "an edited amount is clamped"
        );
        assert_eq!(restored(-5, 0, 0).energy, 0, "a negative amount is empty");
        let huge = restored(0, 999_999, 999_999);
        assert_eq!(
            huge.burn, MAX_BURN,
            "no burn longer than a fully infused coal block's"
        );
        let short = restored(0, 300, 999_999);
        assert_eq!(
            short.burn_max, MAX_BURN,
            "a doctored denominator is clamped too"
        );
        let odd = restored(0, 0, 600);
        assert_eq!(odd.burn_max, 0, "no denominator over an empty bar");
        let burned = restored(0, 400, 600);
        assert_eq!(burned.burn_max, 600, "a real state is untouched");
    }

    #[test]
    fn only_a_generator_holding_something_carries_it_on_its_item() {
        assert!(
            !carried(&Generator::new()),
            "an idle generator drops a plain item"
        );
        assert!(carried(&burning(0)), "burn left is worth keeping");
        assert!(
            carried(&Generator {
                energy: 1,
                ..Generator::new()
            }),
            "one FE is worth keeping"
        );
    }

    #[test]
    fn a_coal_block_is_one_item_and_nine_coals_of_burn() {
        assert_eq!(Fuel::CoalBlock.burn_ticks(), Fuel::Coal.burn_ticks() * 9);
        assert_eq!(Fuel::CoalBlock.item(), "minecraft:coal_block");
        assert_eq!(
            Fuel::CoalBlock.burn_ticks() * u32::try_from(FE_PER_TICK).unwrap(),
            324_000
        );
    }

    #[test]
    fn the_infusion_factor_is_mcjtylibs_int_over_256() {
        assert_eq!(infused_factor(0), 0.0);
        assert_eq!(infused_factor(128), 0.5);
        assert_eq!(infused_factor(MAX_INFUSE), 1.0);
        assert_eq!(
            infused_factor(9999),
            1.0,
            "a doctored value is clamped to the javadoc's 0..256"
        );
        assert_eq!(infused_factor(-5), 0.0);
    }

    #[test]
    fn the_rate_and_burn_follow_upstreams_float_truncation() {
        // getRfPerTick: `long rf = 60; rf += (long)(rf * factor);`
        assert_eq!(generator_rf_per_tick(0), 60);
        assert_eq!(generator_rf_per_tick(128), 90, "factor 0.5: 60 + 30");
        assert_eq!(generator_rf_per_tick(MAX_INFUSE), 120, "factor 1: 60 + 60");
        assert_eq!(
            generator_rf_per_tick(1),
            60,
            "60 * (1/256) = 0.234375 truncates to 0"
        );
        // handlePowerGeneration: `burning += (int)(burning * factor / 2.0f);`
        assert_eq!(infused_burn_ticks(Fuel::Coal, 0), 600);
        assert_eq!(infused_burn_ticks(Fuel::Coal, 128), 750, "600 + 150");
        assert_eq!(infused_burn_ticks(Fuel::Coal, MAX_INFUSE), 900, "600 + 300");
        assert_eq!(
            infused_burn_ticks(Fuel::Coal, 1),
            601,
            "600 * (1/256) / 2 = 1.17 truncates to 1"
        );
        assert_eq!(
            infused_burn_ticks(Fuel::CoalBlock, 128),
            6750,
            "the x9 comes first, then + 1350"
        );
        assert_eq!(infused_burn_ticks(Fuel::CoalBlock, MAX_INFUSE), MAX_BURN);
    }

    #[test]
    fn an_infused_burn_makes_the_infused_rate_every_tick() {
        let mut generator = Generator::new();
        assert!(generator.load_infused(Fuel::Coal, 128));
        assert_eq!(
            generator.burn_max, 750,
            "the burn bar starts at the infused burn"
        );
        let mut made = 0;
        for _ in 0..100 {
            made += generator.tick_infused(128);
        }
        assert_eq!(made, 9_000, "100 ticks x 90 FE");
        assert_eq!(generator.burn, 650);
        assert_eq!(generator.energy, 9_000);
    }

    // --- the power monitor -------------------------------------------------

    #[test]
    fn the_ratio_is_one_plus_five_steps_of_charge() {
        assert_eq!(Monitor::ratio(0, 500_000), 1, "an empty battery is level 1");
        assert_eq!(Monitor::ratio(100_000, 500_000), 2, "a fifth is level 2");
        assert_eq!(
            Monitor::ratio(250_000, 500_000),
            3,
            "half is level 3 — the leg's 250,000 FE"
        );
        assert_eq!(
            Monitor::ratio(400_000, 500_000),
            5,
            "four fifths is level 5"
        );
        assert_eq!(
            Monitor::ratio(500_000, 500_000),
            5,
            "a full battery clamps at 5, never 6"
        );
        assert_eq!(
            Monitor::ratio(900_000, 500_000),
            5,
            "a doctored store above the capacity still clamps"
        );
        assert_eq!(
            Monitor::ratio(0, 0),
            0,
            "no capacity is no reading — upstream's maxEnergy > 0 guard"
        );
        assert_eq!(Monitor::ratio(5, 0), 0);
    }

    #[test]
    fn the_percentage_is_upstreams_integer_percentage() {
        assert_eq!(Monitor::percentage(250_000, 500_000), 50);
        assert_eq!(Monitor::percentage(100_000, 500_000), 20);
        assert_eq!(
            Monitor::percentage(1, 3),
            33,
            "integer division, as upstream"
        );
        assert_eq!(Monitor::percentage(0, 500_000), 0);
        assert_eq!(Monitor::percentage(5, 0), 0, "no capacity is no percentage");
    }

    #[test]
    fn an_unconfigured_band_never_alarms() {
        assert!(!Monitor::band_set(0, 0), "upstream's default is 0..0");
        assert!(Monitor::band_set(0, 100));
        assert!(Monitor::band_set(40, 60));
        for stored in [0, 1, 250_000, 500_000] {
            assert!(
                !Monitor::alarm(stored, 500_000, 0, 0),
                "{stored} FE: the unset band is silent"
            );
        }
    }

    #[test]
    fn a_configured_band_alarms_inside_it_and_not_at_its_edges_outside() {
        assert!(
            Monitor::alarm(250_000, 500_000, 40, 60),
            "50 % is inside 40..60"
        );
        assert!(
            !Monitor::alarm(100_000, 500_000, 40, 60),
            "20 % is below the band"
        );
        assert!(
            !Monitor::alarm(400_000, 500_000, 40, 60),
            "80 % is above the band"
        );
        assert!(
            Monitor::alarm(200_000, 500_000, 40, 60),
            "40 % is inclusive, as upstream's >= minimum"
        );
        assert!(
            Monitor::alarm(300_000, 500_000, 40, 60),
            "60 % is inclusive, as upstream's <= maximum"
        );
        assert!(
            !Monitor::alarm(0, 0, 40, 60),
            "a capacity of 0 has no percentage"
        );
    }

    #[test]
    fn the_observation_runs_every_twenty_ticks() {
        let mut monitor = Monitor::new();
        assert_eq!(monitor.counter, OBSERVE_TICKS);
        for tick in 1..OBSERVE_TICKS {
            assert!(!monitor.tick(), "tick {tick} is not the observation");
        }
        assert!(monitor.tick(), "the twentieth tick observes");
        assert_eq!(monitor.counter, OBSERVE_TICKS, "the counter resets");
        for _ in 1..OBSERVE_TICKS {
            assert!(!monitor.tick());
        }
        assert!(monitor.tick(), "and the next window observes again");
    }

    #[test]
    fn an_observation_only_says_changed_when_the_state_moved() {
        let mut monitor = Monitor::new();
        assert!(
            monitor.observe(Some((250_000, 500_000))),
            "level 0 -> 3 is a change"
        );
        assert_eq!(monitor.level, 3);
        assert!(!monitor.alarm, "an unset band stays silent");
        assert!(
            !monitor.observe(Some((250_000, 500_000))),
            "the same store changes nothing"
        );
        assert!(
            monitor.observe(None),
            "a target that is not an energy block is a change"
        );
        assert_eq!(monitor.level, 0, "upstream's setInvalid sets level 0");
        assert!(!monitor.alarm);
        assert!(
            !monitor.observe(None),
            "and staying invalid changes nothing"
        );
        assert!(monitor.observe(Some((0, 500_000))));
        assert_eq!(monitor.level, 1, "an empty battery is level 1");
    }

    #[test]
    fn a_band_reaches_the_alarm_on_the_next_observation() {
        let mut monitor = Monitor::restored(3, 40, 60, false, 1);
        assert!(
            monitor.observe(Some((250_000, 500_000))),
            "50 % is in the band"
        );
        assert!(monitor.alarm);
        assert!(
            monitor.observe(Some((100_000, 500_000))),
            "leaving the band is a change"
        );
        assert!(!monitor.alarm, "20 % is out of the band");
        assert_eq!(monitor.level, 2, "and the level followed the store");
    }

    #[test]
    fn a_doctored_monitor_is_clamped() {
        let high = Monitor::restored(9, -10, 500, true, 0);
        assert_eq!(high.level, MAX_LEVEL, "no level above 5");
        assert_eq!(high.minimum, 0, "no percentage below 0");
        assert_eq!(high.maximum, PERCENT as i32, "no percentage above 100");
        assert_eq!(high.counter, 1, "a zero counter is due on the next tick");
        let low = Monitor::restored(-4, 0, 0, false, 999);
        assert_eq!(low.level, 0);
        assert_eq!(low.counter, OBSERVE_TICKS, "no counter beyond one window");
        let swapped = Monitor::restored(3, 80, 20, false, 5);
        assert!(
            swapped.minimum <= swapped.maximum,
            "a reversed band is ordered, not left impossible"
        );
    }

    // --- the power monitor's GUI -------------------------------------------

    #[test]
    fn the_monitor_menu_data_is_the_level_and_the_band() {
        let monitor = Monitor::restored(3, 40, 60, false, 5);
        assert_eq!(
            monitor.menu_data(),
            [3, 40, 60],
            "upstream's PowerMonitorData(rflevel, minimum, maximum)"
        );
        assert_eq!(Band::Minimum.data_index(), 1, "the level is the first slot");
        assert_eq!(Band::Maximum.data_index(), 2);
        assert_eq!(
            (Band::Minimum.label(), Band::Maximum.label()),
            ("Min:", "Max:")
        );
    }

    #[test]
    fn a_slider_press_names_its_band_and_value() {
        // x 40 is the track's left edge (0 %), x 212 its right (100 %); y 19 is the first row.
        assert_eq!(band_at([40.0, 19.0]), Some((Band::Minimum, 0)));
        assert_eq!(band_at([212.0, 19.0]), Some((Band::Minimum, 100)));
        assert_eq!(
            band_at([126.0, 19.0]),
            Some((Band::Minimum, 50)),
            "the middle of the track is half way"
        );
        assert_eq!(band_at([126.0, 33.0]), Some((Band::Maximum, 50)));
        assert_eq!(band_at([10.0, 19.0]), None, "left of the track: the label");
        assert_eq!(band_at([126.0, 26.0]), None, "between the two rows");
        assert_eq!(band_at([300.0, 19.0]), None, "outside the window");
        assert_eq!(band_at([126.0, -1.0]), None);
    }

    #[test]
    fn a_band_button_round_trips_and_refuses_foreign_ids() {
        for band in Band::ALL {
            for value in [0, 1, 40, 99, 100] {
                assert_eq!(
                    band_button_value(band_button(band, value)),
                    Some((band, value)),
                    "{band:?} {value}%"
                );
            }
        }
        assert_ne!(
            band_button(Band::Minimum, 50),
            band_button(Band::Maximum, 50),
            "the two sliders never collide"
        );
        for foreign in [101, 500, 999, 1101, 2000, -1] {
            assert_eq!(
                band_button_value(foreign),
                None,
                "button {foreign} is not ours"
            );
        }
    }

    #[test]
    fn a_band_value_clamps_and_stays_ordered() {
        let monitor = Monitor::restored(3, 20, 80, false, 5);
        assert_eq!(
            monitor.clone().with_band(Band::Minimum, 40).menu_data(),
            [3, 40, 80]
        );
        assert_eq!(
            monitor.clone().with_band(Band::Maximum, 60).menu_data(),
            [3, 20, 60]
        );
        assert_eq!(
            monitor.clone().with_band(Band::Minimum, 250).menu_data(),
            [3, 80, 100],
            "a value above 100 clamps, and the band stays ordered"
        );
        assert_eq!(monitor.with_band(Band::Maximum, -5).menu_data(), [3, 0, 20]);
    }

    // --- the power level ---------------------------------------------------

    #[test]
    fn the_power_level_ratio_is_ten_steps_of_charge() {
        assert_eq!(PowerLevel::ratio(0, 500_000), 0, "an empty store is 0");
        assert_eq!(
            PowerLevel::ratio(250_000, 500_000),
            5,
            "half of 500,000 FE is 5 — the artefact's stored * 10 / max, not the brief's 4"
        );
        assert_eq!(PowerLevel::ratio(50_000, 500_000), 1, "a tenth is 1");
        assert_eq!(
            PowerLevel::ratio(500_000, 500_000),
            9,
            "a full store is 10 clamped to 9, never 10"
        );
        assert_eq!(
            PowerLevel::ratio(900_000, 500_000),
            9,
            "a doctored store above the capacity still clamps"
        );
        assert_eq!(
            PowerLevel::ratio(1, 3),
            3,
            "integer arithmetic, as upstream's (int) cast"
        );
        assert_eq!(
            PowerLevel::ratio(0, 0),
            0,
            "no capacity is no reading — upstream's maxEnergy > 0 guard"
        );
        assert_eq!(PowerLevel::ratio(5, 0), 0);
    }

    #[test]
    fn a_fresh_power_level_observes_at_twenty_ticks_then_every_ten() {
        let mut level = PowerLevel::new();
        assert_eq!(level.counter, FIRST_POWER_OBSERVE_TICKS);
        for tick in 1..FIRST_POWER_OBSERVE_TICKS {
            assert!(!level.tick(), "tick {tick} is not the first observation");
        }
        assert!(level.tick(), "the twentieth tick observes");
        assert_eq!(
            level.counter, POWER_OBSERVE_TICKS,
            "the counter resets to 10"
        );
        for tick in 1..POWER_OBSERVE_TICKS {
            assert!(!level.tick(), "tick {tick} of the second window");
        }
        assert!(level.tick(), "the tenth tick of the second window observes");
        assert_eq!(level.counter, POWER_OBSERVE_TICKS);
    }

    #[test]
    fn a_power_level_observation_only_says_changed_when_the_ratio_moved() {
        let mut level = PowerLevel::new();
        assert!(
            level.observe(Some((250_000, 500_000))),
            "0 -> 5 is a change"
        );
        assert_eq!(level.power, 5);
        assert!(
            !level.observe(Some((250_000, 500_000))),
            "the same store changes nothing"
        );
        assert!(
            level.observe(None),
            "a target that is not an energy block is a change"
        );
        assert_eq!(level.power, 0, "upstream's no-capability branch sets 0");
        assert!(!level.observe(None), "and staying invalid changes nothing");
        assert!(
            !level.observe(Some((0, 500_000))),
            "an empty store is still 0, not a change"
        );
        assert!(
            level.observe(Some((500_000, 500_000))),
            "0 -> 9 is a change"
        );
        assert_eq!(level.power, MAX_POWER_LEVEL);
    }

    #[test]
    fn a_doctored_power_level_is_clamped() {
        let low = PowerLevel::restored(-4, 0);
        assert_eq!(low.power, 0, "no ratio below 0");
        assert_eq!(low.counter, 1, "a zero counter is due on the next tick");
        let high = PowerLevel::restored(99, 999);
        assert_eq!(high.power, MAX_POWER_LEVEL, "no ratio above 9");
        assert_eq!(
            high.counter, FIRST_POWER_OBSERVE_TICKS,
            "no counter beyond one window"
        );
    }

    #[test]
    fn the_generator_offers_at_most_its_send_and_never_more_than_it_holds() {
        assert_eq!(send_amount(10_000, EXTRACT_PER_TICK), 2_000);
        assert_eq!(send_amount(500, EXTRACT_PER_TICK), 500);
        assert_eq!(send_amount(0, EXTRACT_PER_TICK), 0);
        assert_eq!(
            send_amount(-5, EXTRACT_PER_TICK),
            0,
            "a negative store is empty"
        );
    }

    // --- the powercell -----------------------------------------------------

    fn cell(tier: Tier, energy: i32) -> Cell {
        Cell { tier, energy }
    }

    #[test]
    fn a_fresh_cell_has_six_none_faces() {
        let fresh = Sides::fresh();
        for face in 0..6 {
            assert_eq!(fresh.get(face), SideMode::None, "face {face}");
        }
        assert!(!fresh.any_output(), "a fresh cell gives nothing out");
        assert_eq!(fresh.output_count(), 0);
        assert_eq!(fresh.to_saved(), "000000", "upstream's six digits");
        assert_eq!(fresh.names(), "none,none,none,none,none,none");
        assert_eq!(Sides::fresh().get(9), SideMode::None, "no tenth face");
    }

    #[test]
    fn a_side_mode_is_set_one_face_at_a_time_and_reads_back_from_the_saved_string() {
        let mut sides = Sides::fresh();
        assert!(sides.set(4, SideMode::Input), "west");
        assert!(sides.set(0, SideMode::Output), "down");
        assert_eq!(sides.get(4), SideMode::Input);
        assert_eq!(sides.get(0), SideMode::Output);
        assert_eq!(sides.get(5), SideMode::None, "east untouched");
        assert_eq!(
            sides.to_saved(),
            "100020",
            "one digit per face, Direction order"
        );
        assert_eq!(sides.names(), "output,none,none,none,input,none");
        assert_eq!(Sides::from_saved("100020"), sides);
        assert_eq!(sides.output_count(), 1);
        assert!(sides.any_output());
        assert!(!sides.set(6, SideMode::Input), "there is no seventh face");
        assert_eq!(
            sides.to_saved(),
            "100020",
            "an out-of-range face changes nothing"
        );
    }

    #[test]
    fn a_saved_mode_string_is_upstreams_and_a_broken_one_is_a_fresh_cell() {
        assert_eq!(Sides::from_saved(""), Sides::fresh());
        assert_eq!(
            Sides::from_saved("0021"),
            Sides::fresh(),
            "four digits is not six"
        );
        assert_eq!(
            Sides::from_saved("2222221"),
            Sides::fresh(),
            "seven digits is not six"
        );
        assert_eq!(
            Sides::from_saved("999999"),
            Sides::fresh(),
            "9 is not a SideType ordinal"
        );
        let mixed = Sides::from_saved("012012");
        assert_eq!(mixed.get(0), SideMode::None);
        assert_eq!(mixed.get(1), SideMode::Output);
        assert_eq!(mixed.get(2), SideMode::Input);
        assert_eq!(mixed.get(3), SideMode::None);
        assert_eq!(mixed.get(4), SideMode::Output);
        assert_eq!(mixed.get(5), SideMode::Input);
        assert_eq!(mixed.names(), "none,output,input,none,output,input");
    }

    #[test]
    fn the_wrench_cycles_none_input_output() {
        assert_eq!(SideMode::None.next(), SideMode::Input);
        assert_eq!(SideMode::Input.next(), SideMode::Output);
        assert_eq!(SideMode::Output.next(), SideMode::None);
        assert_eq!(SideMode::parse("NONE"), Some(SideMode::None));
        assert_eq!(SideMode::parse("input"), Some(SideMode::Input));
        assert_eq!(SideMode::parse("Output"), Some(SideMode::Output));
        assert_eq!(SideMode::parse("in"), None);
        assert_eq!(
            SideMode::parse("0"),
            None,
            "the saved digit is not a mode word"
        );
        assert_eq!(SideMode::None.name(), "none");
        assert_eq!(SideMode::Input.name(), "input");
        assert_eq!(SideMode::Output.name(), "output");
    }

    #[test]
    fn the_three_tiers_are_upstreams_config_numbers() {
        assert_eq!(Tier::of_block("rftoolspower:cell1"), Some(Tier::One));
        assert_eq!(Tier::of_block("rftoolspower:cell2"), Some(Tier::Two));
        assert_eq!(Tier::of_block("rftoolspower:cell3"), Some(Tier::Three));
        assert_eq!(Tier::of_block("rftoolspower:coalgenerator"), None);
        assert_eq!(Tier::of_block("minecraft:stone"), None);
        assert_eq!(Tier::of_block("rftoolspower:cell10"), None);
        assert_eq!(
            [Tier::One, Tier::Two, Tier::Three].map(Tier::capacity),
            [500_000, 4_000_000, 20_000_000],
            "tier1MaxRF / tier2MaxRF / tier3MaxRF"
        );
        assert_eq!(
            [Tier::One, Tier::Two, Tier::Three].map(Tier::per_side),
            [250, 1_000, 4_000],
            "tierNMaxRFPerTick"
        );
        assert_eq!(
            [Tier::One, Tier::Two, Tier::Three].map(Tier::suffix),
            [1, 2, 3]
        );
    }

    #[test]
    fn a_tier_one_cell_takes_two_hundred_and_fifty_of_a_two_thousand_push() {
        let mut network = [cell(Tier::One, 0)];
        assert_eq!(
            receive(&mut network, 2_000),
            250,
            "the per-side number caps the take, not the generator's 2,000"
        );
        assert_eq!(network[0].energy, 250);
        assert_eq!(
            receive(&mut network, 100),
            100,
            "a smaller request is taken whole"
        );
        assert_eq!(network[0].energy, 350);
        assert_eq!(receive(&mut network, 0), 0, "nothing asked, nothing taken");
    }

    #[test]
    fn the_network_budget_grows_a_quarter_of_the_per_side_number_per_extra_cell() {
        assert_eq!(rf_per_tick(Tier::One, 1), 250);
        assert_eq!(
            rf_per_tick(Tier::One, 2),
            312,
            "250 + 62.5, truncated as upstream's (long) cast"
        );
        assert_eq!(rf_per_tick(Tier::One, 9), 750, "250 + 8 * 62.5");
        assert_eq!(rf_per_tick(Tier::Two, 1), 1_000);
        assert_eq!(rf_per_tick(Tier::Two, 2), 1_250);
        assert_eq!(rf_per_tick(Tier::Three, 3), 6_000, "4,000 + 2 * 1,000");
        let mut pair = [cell(Tier::One, 0), cell(Tier::One, 0)];
        assert_eq!(receive(&mut pair, 2_000), 312, "the pair's own budget");
        let mut mixed = [cell(Tier::One, 0), cell(Tier::Two, 0)];
        assert_eq!(
            receive(&mut mixed, 2_000),
            312,
            "the asking cell's tier sets the budget, not the biggest cell's"
        );
    }

    #[test]
    fn a_tier_three_cell_moves_four_thousand_a_side_and_five_in_a_pair() {
        assert_eq!(rf_per_tick(Tier::Three, 1), 4_000, "tier3MaxRFPerTick");
        assert_eq!(
            rf_per_tick(Tier::Three, 2),
            5_000,
            "4,000 + 25 % of 4,000 for the extra cell"
        );
        let mut lone = [cell(Tier::Three, 0)];
        assert_eq!(receive(&mut lone, 100_000), 4_000);
        let mut pair = [cell(Tier::Three, 0), cell(Tier::One, 0)];
        assert_eq!(receive(&mut pair, 100_000), 5_000);
    }

    #[test]
    fn a_full_cell_passes_the_rest_of_its_budget_to_the_network() {
        let mut network = [cell(Tier::One, 500_000), cell(Tier::One, 499_000)];
        assert_eq!(
            receive(&mut network, 2_000),
            312,
            "the asking cell is full, the neighbour has room"
        );
        assert_eq!(network[0].energy, 500_000);
        assert_eq!(network[1].energy, 499_312);
        let mut full = [cell(Tier::One, 500_000), cell(Tier::One, 500_000)];
        assert_eq!(receive(&mut full, 2_000), 0, "no room anywhere");
        let mut nearly = [cell(Tier::One, 500_000 - 40), cell(Tier::One, 500_000)];
        assert_eq!(
            receive(&mut nearly, 2_000),
            40,
            "room decides the take, not the budget"
        );
    }

    #[test]
    fn a_network_is_the_sum_of_its_cells_whatever_their_tier() {
        let network = [
            cell(Tier::One, 1_000),
            cell(Tier::One, 2_000),
            cell(Tier::Two, 4_000),
        ];
        assert_eq!(stored(&network), 7_000);
        assert_eq!(
            capacity(&network),
            5_000_000,
            "500,000 + 500,000 + 4,000,000 — tiers share one network"
        );
        assert_eq!(as_capability(stored(&network)), 7_000);
        assert_eq!(
            as_capability(u64::from(u32::MAX)),
            i32::MAX as u32,
            "upstream's Math.min(Integer.MAX_VALUE, …)"
        );
    }

    #[test]
    fn a_network_past_upstreams_limit_takes_nothing() {
        let mut big = vec![cell(Tier::One, 0); NETWORK_MAX + 1];
        assert!(!network_valid(big.len()));
        assert_eq!(receive(&mut big, 2_000), 0, "!isValid(): no insert at all");
        assert!(big.iter().all(|cell| cell.energy == 0));
        let mut limit = vec![cell(Tier::One, 0); NETWORK_MAX];
        assert!(network_valid(limit.len()));
        assert_eq!(
            receive(&mut limit, 2_000),
            2_000,
            "the request caps the take, not the network's 45,750 budget"
        );
        assert_eq!(receive(&mut [], 2_000), 0, "no cell, no take");
    }

    #[test]
    fn the_cell_asked_drains_first_and_then_the_network() {
        let mut network = [
            cell(Tier::One, 100),
            cell(Tier::One, 1_000),
            cell(Tier::One, 1_000),
        ];
        assert_eq!(take(&mut network, 450), 450);
        assert_eq!(network[0].energy, 0, "the asking cell is drained first");
        assert_eq!(network[1].energy, 650);
        assert_eq!(network[2].energy, 1_000);
        assert_eq!(
            take(&mut network, 10_000),
            1_650,
            "never more than it holds"
        );
        assert_eq!(stored(&network), 0);
        assert_eq!(take(&mut network, 10), 0, "an empty network gives nothing");
    }

    #[test]
    fn a_doctored_cell_energy_is_clamped_to_its_own_tier() {
        assert_eq!(clamped_energy(Tier::One, 999_999), 500_000);
        assert_eq!(clamped_energy(Tier::One, -5), 0);
        assert_eq!(
            clamped_energy(Tier::Two, 999_999),
            999_999,
            "a tier-2 cell holds more than a tier-1 one"
        );
        assert_eq!(clamped_energy(Tier::Three, 25_000_000), 20_000_000);
    }

    // --- the endergenic generator -------------------------------------------------------------

    #[test]
    fn an_infused_hold_costs_333_a_tick_not_500() {
        // EndergenicTileEntity.java:353: rf = (long)(500 * (3 - factor) / 3).
        assert_eq!(endergenic_hold_cost(0), 500, "un-infused is upstream's 500");
        assert_eq!(
            endergenic_hold_cost(MAX_INFUSE),
            333,
            "factor 1: (long)(500*2/3)"
        );
        assert_eq!(
            endergenic_hold_cost(128),
            416,
            "factor 0.5: (long)(500*2.5/3)"
        );
    }

    #[test]
    fn an_infused_pearl_pays_the_artefacts_two_step_float_gain() {
        // EndergenicTileEntity.java:578-579: (long)(rfPerHit[mode]*2), then
        // (long)(rf*(factor+2)/2). The dispatch prose's 600 double-counts powergenFactor.
        assert_eq!(endergenic_pearl_gain(1, 0, 0), 200, "mode 1: 100*2");
        assert_eq!(
            endergenic_pearl_gain(1, 0, MAX_INFUSE),
            300,
            "factor 1: (long)(200*3/2) = 300, NOT 600"
        );
        assert_eq!(
            endergenic_pearl_gain(1, 0, 128),
            250,
            "factor 0.5: (long)(200*2.5/2)"
        );
        assert_eq!(
            endergenic_pearl_gain(10, 0, MAX_INFUSE),
            38_400,
            "mode 10: (long)(25,600*3/2)"
        );
        assert_eq!(
            endergenic_pearl_gain(0, 0, MAX_INFUSE),
            0,
            "idle pays nothing"
        );
        assert_eq!(
            endergenic_pearl_gain(1, 20, MAX_INFUSE),
            600,
            "age 20 doubles the 300"
        );
    }

    #[test]
    fn the_hit_table_is_upstreams_own() {
        assert_eq!(RF_PER_HIT[0], 0, "an idle generator pays nothing");
        assert_eq!(RF_PER_HIT[1], 100);
        assert_eq!(RF_PER_HIT[10], 12_800, "the peak is the eleventh mode");
        assert_eq!(
            RF_PER_HIT[15], 100,
            "the window's last mode is the weakest again"
        );
        // The table times the powergen factor: a pearl at mode 1 is 200 FE, at mode 10 25,600.
        assert_eq!(Endergenic::gain(1, 0), 200);
        assert_eq!(Endergenic::gain(10, 0), 25_600);
        assert_eq!(Endergenic::gain(15, 0), 200);
        for outside in [IDLE, HOLDING, 16, 100] {
            assert_eq!(
                Endergenic::gain(outside, 0),
                0,
                "mode {outside} is outside the window"
            );
        }
    }

    #[test]
    fn a_pearl_that_arrives_inside_the_window_is_worth_its_table_slot() {
        let mut generator = Endergenic::new();
        generator.start_charging();
        generator.charge_step();
        generator.charge_step();
        generator.charge_step();
        generator.charge_step();
        assert_eq!(generator.charging, 5, "five ticks into the window");
        let gained = generator.receive(0);
        assert_eq!(gained, Some(1_600), "mode 5's 800 FE times two");
        assert_eq!(
            generator.energy, 1_600,
            "the store rose by the per-pearl amount"
        );
        assert_eq!(generator.gained, 1_600);
        assert_eq!(generator.arrived_at, 5);
        assert!(generator.holding(), "the generator now holds the pearl");
        assert_eq!(generator.dropped, 0);
    }

    #[test]
    fn the_age_bonus_caps_at_doubling() {
        assert_eq!(Endergenic::gain(10, 0), 25_600, "age 0: no bonus");
        assert_eq!(Endergenic::gain(10, 10), 38_400, "age 10: +50 %");
        assert_eq!(Endergenic::gain(10, 20), 51_200, "age 20: +100 %");
        assert_eq!(
            Endergenic::gain(10, 100),
            51_200,
            "the bonus stops at 200 %"
        );
        assert_eq!(
            Endergenic::gain(10, -5),
            25_600,
            "a doctored age is no bonus"
        );
    }

    #[test]
    fn a_pearl_arriving_at_idle_or_while_holding_pays_nothing_and_is_lost() {
        let mut idle = Endergenic::new();
        assert_eq!(idle.receive(0), None, "an idle generator loses the pearl");
        assert_eq!(idle.energy, 0, "and pays nothing — the differential");
        assert_eq!(idle.dropped, 1);
        assert_eq!(idle.last_loss, Some(Loss::WhileIdle));
        assert_eq!(idle.charging, IDLE);

        let mut holding = Endergenic::new();
        holding.start_charging();
        holding.receive(0);
        let energy = holding.energy;
        assert_eq!(holding.receive(0), None, "a held pearl means both are lost");
        assert_eq!(holding.energy, energy, "the second pearl pays nothing");
        assert_eq!(holding.dropped, 1);
        assert_eq!(holding.last_loss, Some(Loss::WhileHolding));
        assert_eq!(holding.charging, IDLE);
    }

    #[test]
    fn charging_runs_fifteen_modes_and_then_goes_idle() {
        let mut generator = Endergenic::new();
        generator.start_charging();
        assert_eq!(generator.charging, 1);
        for _ in 0..14 {
            generator.charge_step();
        }
        assert_eq!(
            generator.charging, MAX_CHARGE,
            "fifteen ticks in the window"
        );
        generator.charge_step();
        assert_eq!(
            generator.charging, IDLE,
            "past the window the generator is idle"
        );
        assert!(!generator.charging_window());
    }

    #[test]
    fn a_rising_edge_starts_charging_and_another_fires_the_held_pearl() {
        let mut generator = Endergenic::new();
        assert_eq!(generator.pulse(0), Pulse::None);
        assert_eq!(generator.pulse(15), Pulse::Start, "0 -> 15 starts a charge");
        generator.start_charging();
        assert_eq!(
            generator.pulse(15),
            Pulse::None,
            "a held signal is not an edge"
        );
        assert_eq!(generator.pulse(0), Pulse::None, "falling is not an edge");
        generator.charging = HOLDING;
        assert_eq!(generator.pulse(15), Pulse::Fire, "a new edge fires");
    }

    #[test]
    fn holding_costs_500_a_tick_and_an_empty_buffer_drops_the_pearl() {
        let mut generator = Endergenic::new();
        generator.energy = 1_200;
        generator.charging = HOLDING;
        assert!(generator.hold());
        assert_eq!(generator.energy, 700);
        assert_eq!(generator.spent, 500);
        assert!(generator.hold());
        assert_eq!(generator.energy, 200);
        assert!(!generator.hold(), "200 FE cannot pay the 500 a tick");
        assert_eq!(generator.energy, 200, "a failed hold spends nothing");
        assert_eq!(generator.spent, 1_000);
    }

    #[test]
    fn an_infused_hold_takes_333_a_tick_from_the_store() {
        let mut generator = Endergenic::new();
        generator.energy = 1_000;
        generator.charging = HOLDING;
        assert!(generator.hold_infused(MAX_INFUSE));
        assert_eq!(generator.energy, 667);
        assert_eq!(
            generator.spent, 333,
            "the artefact truncates 500*2/3 to 333"
        );
        assert!(generator.hold_infused(MAX_INFUSE));
        assert_eq!(generator.energy, 334);
        assert_eq!(generator.spent, 666);
    }

    #[test]
    fn a_pearl_arriving_at_an_infused_generator_pays_300_not_600() {
        let mut generator = Endergenic::new();
        generator.start_charging();
        assert_eq!(generator.receive_infused(0, MAX_INFUSE), Some(300));
        assert_eq!(generator.gained, 300);
        assert_eq!(generator.energy, 300);
        assert_eq!(generator.arrived_at, 1, "the first charging mode");
        assert_eq!(
            Endergenic::gain(1, 0),
            200,
            "the un-infused path is unchanged"
        );
    }

    #[test]
    fn a_pearl_flies_for_the_links_distance_and_arrives_at_its_destination() {
        assert_eq!(Endergenic::distance_between([0, 0, 0], [1, 0, 0]), 1);
        assert_eq!(Endergenic::distance_between([0, 0, 0], [3, 0, 0]), 2);
        assert_eq!(Endergenic::distance_between([0, 0, 0], [9, 0, 0]), 4);
        assert_eq!(
            Endergenic::distance_between([0, 0, 0], [12, 0, 0]),
            5,
            "twelve blocks is the first distance upstream refuses"
        );

        let mut generator = Endergenic::new();
        generator.destination = Some([3, 0, 0]);
        generator.distance = 2;
        assert!(generator.fire(true));
        assert_eq!(generator.pearls.len(), 1);
        let mut arrivals = generator.tick_pearls();
        assert!(
            arrivals.is_empty(),
            "the first tick of a two-tick flight is in the air"
        );
        assert_eq!(generator.pearls.len(), 1);
        arrivals = generator.tick_pearls();
        assert_eq!(arrivals, vec![([3, 0, 0], 0)]);
        assert!(
            generator.pearls.is_empty(),
            "an arrived pearl leaves the list"
        );
        assert_eq!(generator.launched, 1);
    }

    #[test]
    fn a_loss_reason_survives_its_text() {
        for loss in [
            Loss::MissingDestination,
            Loss::WhileHolding,
            Loss::WhileIdle,
            Loss::NotEnoughEnergy,
            Loss::Chance,
        ] {
            assert_eq!(Loss::parse(loss.text()), Some(loss), "{}", loss.text());
        }
        assert_eq!(Loss::parse("none"), None);
        assert_eq!(Loss::parse("Pearl arrived"), None);
    }

    #[test]
    fn a_pearl_fired_with_no_destination_is_dropped() {
        let mut generator = Endergenic::new();
        generator.charging = HOLDING;
        assert!(!generator.fire(false));
        assert_eq!(generator.dropped, 1);
        assert_eq!(generator.last_loss, Some(Loss::MissingDestination));
        assert_eq!(generator.charging, IDLE);
        assert!(generator.pearls.is_empty(), "nothing is launched");
        assert_eq!(generator.launched, 0);
    }

    #[test]
    fn a_held_pearl_is_fired_aged_and_an_injected_one_at_age_zero() {
        let mut generator = Endergenic::new();
        generator.destination = Some([0, 0, 1]);
        generator.distance = 1;
        generator.age = 3;
        generator.charging = HOLDING;
        assert!(generator.fire(false));
        assert_eq!(
            generator.pearls[0].age, 4,
            "a held pearl is fired aged one more"
        );
        generator.age = 7;
        assert!(generator.fire(true));
        assert_eq!(
            generator.pearls[1].age, 0,
            "an injected pearl starts at age 0"
        );
    }

    #[test]
    fn the_loss_chance_is_six_in_a_thousand_and_reproducible() {
        assert_eq!(chance_roll(7), chance_roll(7), "the draw is deterministic");
        let lost = (0..100_000).filter(|seed| pearl_lost(*seed)).count();
        // 6 draws in 1000 (roll <= 5) is 0.6 %; a hash may drift a little over 100,000 seeds.
        assert!(
            (450..=750).contains(&lost),
            "the loss chance over 100,000 ticks was {lost}, expected about 600"
        );
    }

    #[test]
    fn the_injector_slot_takes_only_ender_pearls() {
        assert!(
            injector_slot_accepts("minecraft:ender_pearl"),
            "upstream's specific(Items.ENDER_PEARL)"
        );
        assert!(!injector_slot_accepts("minecraft:stone"));
        assert!(
            !injector_slot_accepts("minecraft:diamond"),
            "another item is not a pearl"
        );
        assert!(!injector_slot_accepts(""), "an empty id is no pearl");
    }

    #[test]
    fn the_buffer_clamps_at_five_million_and_the_send_keeps_two_thousand() {
        assert_eq!(clamp_endergenic(9_000_000), ENDERGENIC_CAPACITY);
        assert_eq!(clamp_endergenic(-1), 0);
        let mut generator = Endergenic::new();
        generator.energy = 2_000;
        assert_eq!(generator.send_amount(), 0, "the reserve is never sent");
        generator.energy = 2_001;
        assert_eq!(generator.send_amount(), 1);
        generator.energy = 100_000;
        assert_eq!(
            generator.send_amount(),
            SEND_PER_TICK as u32,
            "at most 20,000 a tick"
        );
    }

    #[test]
    fn a_doctored_generator_reads_back_clamped() {
        let state = Endergenic::restored(
            9_999_999,
            40,
            -3,
            Some([1, 2, 3]),
            9,
            true,
            vec![Pearl::new(0, [1, 2, 3], -4), Pearl::new(3, [1, 2, 3], 2)],
            -5,
            -5,
            -1,
            -1,
            99,
        );
        assert_eq!(state.energy, ENDERGENIC_CAPACITY, "the store is clamped");
        assert_eq!(state.charging, MAX_CHARGE, "40 is past the window");
        assert_eq!(state.age, 0);
        assert_eq!(
            state.distance, MAX_DISTANCE,
            "a doctored distance is clamped"
        );
        assert_eq!(
            state.pearls.len(),
            1,
            "a pearl with no flight left is dropped"
        );
        assert_eq!(state.pearls[0].age, 2);
        assert_eq!(state.gained, 0);
        assert_eq!(state.launched, 0);
        assert_eq!(state.dropped, 0);
        assert_eq!(state.arrived_at, MAX_CHARGE);
    }

    #[test]
    fn a_window_pearl_pays_and_the_store_can_then_hold_it() {
        // The whole mechanic in one place: pulse -> charge -> a pearl lands at mode 4 (400 x 2),
        // and the generator then pays 500 a tick to keep it.
        let mut generator = Endergenic::new();
        generator.destination = Some([0, 0, 1]);
        generator.distance = 1;
        assert_eq!(generator.pulse(15), Pulse::Start);
        generator.start_charging();
        for _ in 0..3 {
            generator.charge_step();
        }
        assert_eq!(generator.charging, 4);
        assert_eq!(generator.receive(0), Some(800));
        assert!(generator.hold());
        assert_eq!(generator.energy, 300, "800 gained, 500 spent holding");
        assert_eq!(
            generator.gained - generator.spent,
            i64::from(generator.energy)
        );
    }

    #[test]
    fn the_stats_window_snapshots_at_a_hundred_ticks_and_resets() {
        let mut stats = EndergenicStats::default();
        assert_eq!(
            stats.ticks, WINDOW_TICKS,
            "upstream's `ticks` starts at 100"
        );
        stats.gained = 3_000;
        stats.spent = 1_000;
        stats.launched = 2;
        stats.lost = 1;
        stats.chances = 4;
        for _ in 0..WINDOW_TICKS {
            stats.countdown();
        }
        assert_eq!(
            stats.last_rf_per_tick, 0,
            "the window is not averaged before it closes"
        );
        stats.countdown();
        assert_eq!(stats.last_rf_per_tick, 20, "(3,000 - 1,000) / 100");
        assert_eq!(stats.last_lost, 1);
        assert_eq!(stats.last_launched, 2);
        assert_eq!(stats.last_chances, 4);
        assert_eq!(stats.ticks, WINDOW_TICKS, "the next window starts");
        assert_eq!(
            (
                stats.gained,
                stats.spent,
                stats.launched,
                stats.lost,
                stats.chances
            ),
            (0, 0, 0, 0, 0),
            "the accumulators reset"
        );
        // Java's long division truncates toward zero, and so does Rust's: -250 / 100 is -2.
        let mut negative = EndergenicStats {
            spent: 250,
            ..EndergenicStats::default()
        };
        for _ in 0..=WINDOW_TICKS {
            negative.countdown();
        }
        assert_eq!(negative.last_rf_per_tick, -2);
    }

    #[test]
    fn the_stats_window_counts_a_charge_a_gain_a_hold_a_launch_and_a_loss() {
        let mut generator = Endergenic::new();
        generator.start_charging();
        assert_eq!(
            generator.stats.chances, 1,
            "startCharging's chargeCounter++"
        );
        for _ in 0..4 {
            generator.charge_step();
        }
        let gained = generator.receive(0).expect("mode 5 pays");
        assert_eq!(generator.stats.gained, i64::from(gained));
        assert!(generator.hold(), "mode 5's 1,600 pays the 500 a tick");
        assert_eq!(generator.stats.spent, 500);
        generator.destination = Some([0, 0, 1]);
        generator.distance = 1;
        assert!(generator.fire(false));
        assert_eq!(generator.stats.launched, 1);
        generator.discard(Loss::WhileIdle);
        assert_eq!(generator.stats.lost, 1);
    }

    #[test]
    fn the_endergenic_menu_data_is_the_bar_and_the_four_statistics() {
        let mut generator = Endergenic::new();
        generator.energy = 160_000;
        generator.stats.last_rf_per_tick = -3;
        generator.stats.last_lost = 2;
        generator.stats.last_launched = 5;
        generator.stats.last_chances = 7;
        assert_eq!(
            endergenic_menu_data(&generator),
            [1_000, 31_250, -3, 2, 5, 7],
            "the bar in 160-FE units and the four window values, in the screen's order"
        );
        assert!(
            31_250 <= i32::from(i16::MAX),
            "the full buffer fits the wire's short at 160 a unit"
        );
        assert_eq!(displayed_endergenic_energy(1_000), 160_000);
        assert_eq!(
            displayed_endergenic_energy(31_250),
            ENDERGENIC_CAPACITY,
            "the capacity slot is the whole buffer"
        );
        assert_eq!(displayed_endergenic_energy(-5), 0);
        // The horizontal bar fills in integer arithmetic, as the vertical one does.
        assert_eq!(energy_bar_width(160_000, ENDERGENIC_CAPACITY, 180), 5);
        assert_eq!(
            energy_bar_width(ENDERGENIC_CAPACITY, ENDERGENIC_CAPACITY, 180),
            180
        );
        assert_eq!(energy_bar_width(0, ENDERGENIC_CAPACITY, 180), 0);
    }

    // --- the ender monitor ---------------------------------------------------

    #[test]
    fn a_fresh_ender_monitor_watches_the_lost_pearl() {
        let monitor = EnderMonitor::new();
        assert_eq!(
            monitor.mode,
            MonitorMode::LostPearl,
            "upstream's attachment default is MODE_LOSTPEARL"
        );
        assert!(!monitor.need_pulse);
        assert_eq!(monitor.pulses, 0);
        assert_eq!(monitor.last, None);
    }

    #[test]
    fn the_monitor_mode_parses_the_command_words_and_the_saved_names() {
        assert_eq!(
            MonitorMode::parse_command("lost"),
            Some(MonitorMode::LostPearl)
        );
        assert_eq!(
            MonitorMode::parse_command("fired"),
            Some(MonitorMode::PearlFired)
        );
        assert_eq!(
            MonitorMode::parse_command("arrived"),
            Some(MonitorMode::PearlArrived)
        );
        assert_eq!(
            MonitorMode::parse_command("Lost Pearl"),
            None,
            "upstream's GUI label is not a command word"
        );
        assert_eq!(MonitorMode::PearlArrived.command_name(), "arrived");
        assert_eq!(
            MonitorMode::parse_saved("MODE_PEARLARRIVED"),
            Some(MonitorMode::PearlArrived)
        );
        assert_eq!(
            MonitorMode::parse_saved("arrived"),
            None,
            "the saved name is the enum's, not the command's"
        );
    }

    #[test]
    fn a_notice_arms_only_the_mode_the_monitor_watches() {
        let mut monitor = EnderMonitor::new();
        assert!(
            !monitor.notice(MonitorMode::PearlArrived),
            "it watches lost pearls"
        );
        assert!(!monitor.need_pulse);
        assert_eq!(monitor.last, None);
        assert!(monitor.notice(MonitorMode::LostPearl));
        assert!(monitor.need_pulse);
        assert_eq!(monitor.last, Some(MonitorMode::LostPearl));
    }

    #[test]
    fn the_pulse_is_fifteen_for_exactly_one_tick() {
        let mut monitor = EnderMonitor::new();
        monitor.mode = MonitorMode::PearlArrived;
        assert_eq!(monitor.tick(), 0, "nothing has happened yet");
        assert!(monitor.notice(MonitorMode::PearlArrived));
        assert_eq!(monitor.tick(), MONITOR_SIGNAL);
        assert!(!monitor.need_pulse, "the tick spent it");
        assert_eq!(monitor.tick(), 0, "the next tick is silent");
        assert_eq!(monitor.tick(), 0);
        assert_eq!(monitor.pulses, 1);
    }

    #[test]
    fn two_notices_before_a_tick_make_one_pulse() {
        let mut monitor = EnderMonitor::new();
        monitor.mode = MonitorMode::LostPearl;
        assert!(monitor.notice(MonitorMode::LostPearl));
        assert!(monitor.notice(MonitorMode::LostPearl));
        assert_eq!(monitor.tick(), MONITOR_SIGNAL);
        assert_eq!(monitor.tick(), 0);
        assert_eq!(monitor.pulses, 1, "one owed pulse, one output");
    }

    #[test]
    fn a_monitor_watching_another_mode_never_pulses() {
        let mut monitor = EnderMonitor::new();
        for _ in 0..5 {
            assert!(!monitor.notice(MonitorMode::PearlFired));
            assert_eq!(monitor.tick(), 0);
        }
        assert_eq!(monitor.pulses, 0);
        assert_eq!(monitor.last, None);
    }

    #[test]
    fn a_doctored_monitor_reads_back_without_a_phantom_last_mode() {
        // The armed-but-not-yet-pulsed state keeps its `last`: the notice is written a tick before
        // the tick spends it, and dropping it there loses the event's name (the e2e caught this).
        let armed = EnderMonitor::restored(
            MonitorMode::PearlFired,
            true,
            0,
            Some(MonitorMode::PearlArrived),
        );
        assert_eq!(armed.mode, MonitorMode::PearlFired);
        assert!(armed.need_pulse);
        assert_eq!(armed.pulses, 0);
        assert_eq!(
            armed.last,
            Some(MonitorMode::PearlArrived),
            "an owed pulse still names its event"
        );
        // A saved "last" with neither a pulse given nor one owed describes nothing.
        let doctored = EnderMonitor::restored(
            MonitorMode::PearlFired,
            false,
            0,
            Some(MonitorMode::PearlArrived),
        );
        assert_eq!(doctored.last, None);
        let kept = EnderMonitor::restored(
            MonitorMode::PearlFired,
            false,
            3,
            Some(MonitorMode::PearlFired),
        );
        assert_eq!(kept.pulses, 3);
        assert_eq!(kept.last, Some(MonitorMode::PearlFired));
    }

    // -- the blazing generator ------------------------------------------------

    /// A rod with this duration at the default quality.
    fn rod(ticks: f32) -> Rod {
        Rod {
            duration: ticks,
            ..Rod::default()
        }
    }

    /// A generator with `slot 0` loaded with a rod of `ticks`.
    fn loaded(ticks: f32) -> Blazing {
        let mut blazing = Blazing::default();
        blazing.load(0, rod(ticks));
        blazing
    }

    #[test]
    fn a_default_rod_is_sixty_fe_a_tick_for_twenty_ticks() {
        let fresh = Rod::default();
        assert_eq!(fresh.rf_per_tick(), 60, "60,000 quality is 60 RF a tick");
        assert_eq!(fresh.total_ticks(), 20);
        assert_eq!(fresh.steps, ROD_START_STEPS);
        assert_eq!(fresh.time, ROD_START_TIME);
        // The `(int)` cast truncates, as upstream's does: a rod one RF short is a whole RF short.
        let weak = Rod {
            quality: 59_999.0,
            ..Rod::default()
        };
        assert_eq!(weak.rf_per_tick(), 59);
        let half = Rod {
            quality: 30_500.0,
            ..Rod::default()
        };
        assert_eq!(half.rf_per_tick(), 30);
    }

    #[test]
    fn a_slot_takes_its_ceiling_and_its_burn_from_the_rod() {
        let blazing = loaded(400.0);
        assert_eq!(
            blazing.slots[0].max, 60,
            "the ceiling is the rod's RF a tick"
        );
        assert_eq!(
            blazing.slots[0].ticks, 400,
            "the burn is the rod's duration"
        );
        assert_eq!(blazing.slots[0].rft, 0.0, "a fresh slot starts at rest");
        assert_eq!(
            blazing.slots[1],
            BlazingSlot::default(),
            "the other slots stay empty"
        );
    }

    #[test]
    fn an_infusion_raises_a_rods_ceiling_by_a_tenth_of_its_factor() {
        // `updateSlot`: `(int) (BlazingRod.getRfPerTick(stack) * (factor * 0.1f + 1.0f))`.
        let mut blazing = Blazing::default();
        blazing.load(0, Rod::default());
        assert_eq!(blazing.slots[0].max, 60, "a fresh machine has no infusion");
        blazing.infused = 128;
        blazing.load(0, Rod::default());
        assert_eq!(
            blazing.slots[0].max, 62,
            "f32 1.05 is 1.04999995, so 60 x it is 62.999996: the (int) cast truncates to 62"
        );
        blazing.infused = MAX_INFUSE;
        blazing.load(0, Rod::default());
        assert_eq!(blazing.slots[0].max, 66, "60 x (1 x 0.1 + 1) = 66");
        // The cast truncates after the multiply, as upstream's `(int)` does: 59 x 1.05 = 61.95.
        blazing.infused = 128;
        blazing.load(
            0,
            Rod {
                quality: 59_999.0,
                ..Rod::default()
            },
        );
        assert_eq!(blazing.slots[0].max, 61);
        // A doctored level is clamped to the javadoc's 0..256 before the factor is taken.
        blazing.infused = 9_999;
        blazing.load(0, Rod::default());
        assert_eq!(blazing.slots[0].max, 66);
    }

    #[test]
    fn a_ceiling_re_reads_when_the_infusion_changes() {
        // `updateSlot` reads `infusable.getInfusedFactor()` live: a changed level re-writes
        // the ceiling of every occupied slot, which `reconcile` sees as a change.
        let mut blazing = Blazing::default();
        let rods = [Some(Rod::default()), None, None, None];
        blazing.reconcile(true, &rods);
        assert_eq!(blazing.slots[0].max, 60);
        blazing.infused = 128;
        assert!(
            blazing.reconcile(true, &rods),
            "the changed factor is a changed ceiling"
        );
        assert_eq!(blazing.slots[0].max, 62);
        assert!(
            !blazing.reconcile(true, &rods),
            "the same factor is settled"
        );
    }

    #[test]
    fn the_ramp_climbs_the_hundred_and_fiftieth_of_the_gap() {
        let mut blazing = loaded(10_000.0);
        let mut rods = [Some(rod(10_000.0)), None, None, None];
        blazing.tick(true, &mut rods);
        let first = blazing.slots[0].rft;
        assert!(
            (first - 0.41).abs() < 1e-6,
            "one tick from rest is (60 - 0)/150 + 0.01, got {first}"
        );
        let mut previous = first;
        for _ in 0..99 {
            blazing.tick(true, &mut rods);
            let now = blazing.slots[0].rft;
            assert!(now > previous, "the climb is monotone");
            previous = now;
        }
        assert!(
            (25.0..31.0).contains(&previous),
            "after 100 ticks the 150-tick curve is around 30, got {previous}"
        );
    }

    #[test]
    fn the_ramp_reaches_its_ceiling_and_never_passes_it() {
        let mut blazing = loaded(10_000.0);
        let mut rods = [Some(rod(10_000.0)), None, None, None];
        for tick in 0..1_000 {
            blazing.tick(true, &mut rods);
            assert!(
                blazing.slots[0].rft <= 60.0,
                "the rate passed its ceiling at tick {tick}"
            );
        }
        assert_eq!(
            blazing.slots[0].rft, 60.0,
            "the +0.01 bias carries it onto the ceiling instead of stalling below it"
        );
    }

    #[test]
    fn the_rate_falls_thirty_times_faster_than_it_climbs() {
        let mut blazing = loaded(10_000.0);
        let mut rods = [Some(rod(10_000.0)), None, None, None];
        for _ in 0..700 {
            blazing.tick(true, &mut rods);
        }
        assert_eq!(blazing.slots[0].rft, 60.0);
        // The rod comes out: `updateSlot` zeroes the ceiling and leaves the rate to decay.
        blazing.clear(0);
        rods[0] = None;
        blazing.tick(true, &mut rods);
        assert_eq!(blazing.slots[0].rft, 58.0, "60 + (0 - 60)/30");
        let mut ticks = 0;
        while blazing.slots[0].rft as i32 > 0 {
            blazing.tick(true, &mut rods);
            ticks += 1;
            assert!(ticks < 300, "a 1/30th-a-tick decay reaches 0 in ~120 ticks");
        }
        assert!(
            ticks > 50,
            "the decay is a curve, not a step: it took {ticks} ticks"
        );
    }

    #[test]
    fn a_spent_rod_clears_its_slot_and_leaves_the_rate_decaying() {
        let mut blazing = loaded(3.0);
        let mut rods = [Some(rod(3.0)), None, None, None];
        blazing.tick(true, &mut rods);
        assert_eq!(
            rods[0].map(|held| held.duration),
            Some(2.0),
            "the rod's own duration counts down"
        );
        assert_eq!(blazing.slots[0].ticks, 2);
        blazing.tick(true, &mut rods);
        blazing.tick(true, &mut rods);
        assert_eq!(rods[0], None, "the spent rod leaves the slot");
        assert_eq!(blazing.slots[0].ticks, 0);
        assert_eq!(blazing.slots[0].max, 0);
        assert!(
            blazing.slots[0].rft > 0.0,
            "the rate decays from where the rod left it"
        );
    }

    #[test]
    fn four_rods_add_four_rates() {
        let mut blazing = Blazing::default();
        for slot in 0..BLAZING_SLOTS {
            blazing.load(slot, rod(10_000.0));
        }
        let mut rods = [Some(rod(10_000.0)); BLAZING_SLOTS];
        for _ in 0..700 {
            blazing.tick(true, &mut rods);
        }
        let before = blazing.energy;
        let made = blazing.tick(true, &mut rods);
        assert_eq!(made, 240, "four ceilings of 60 FE a tick");
        assert_eq!(blazing.energy, before + 240);
    }

    #[test]
    fn the_store_clamps_at_a_million() {
        let mut blazing = Blazing {
            energy: BLAZING_CAPACITY - 10,
            ..Blazing::default()
        };
        blazing.load(0, rod(10_000.0));
        let mut rods = [Some(rod(10_000.0)), None, None, None];
        for _ in 0..700 {
            blazing.tick(true, &mut rods);
        }
        assert_eq!(blazing.energy, BLAZING_CAPACITY);
        blazing.tick(true, &mut rods);
        assert_eq!(
            blazing.energy, BLAZING_CAPACITY,
            "a full buffer takes no more FE"
        );
        assert_eq!(clamp_blazing(2_000_000), BLAZING_CAPACITY);
        assert_eq!(clamp_blazing(-5), 0);
    }

    #[test]
    fn a_disabled_generator_spends_no_rod() {
        // `updateSlot` with the machine disabled zeroes the ceiling (upstream's own guard), so a
        // disabled generator makes nothing; the tick's `isMachineEnabled` gate only stops the rods
        // being spent.
        let mut blazing = loaded(400.0);
        blazing.clear(0);
        let mut rods = [Some(rod(400.0)), None, None, None];
        let made = blazing.tick(false, &mut rods);
        assert_eq!(made, 0, "a zeroed ceiling makes nothing");
        assert_eq!(blazing.energy, 0);
        assert_eq!(blazing.slots[0].ticks, 0);
        assert_eq!(
            rods[0].map(|held| held.duration),
            Some(400.0),
            "a disabled tick spends no rod"
        );
    }

    #[test]
    fn a_neighbour_is_offered_twenty_thousand_a_tick() {
        let mut blazing = Blazing {
            energy: BLAZING_CAPACITY,
            ..Blazing::default()
        };
        assert_eq!(blazing.send_amount(), 20_000);
        blazing.take(20_000);
        assert_eq!(blazing.energy, BLAZING_CAPACITY - 20_000);
        blazing.energy = 1_000;
        assert_eq!(
            blazing.send_amount(),
            1_000,
            "a nearly empty store offers what it has"
        );
        blazing.energy = 0;
        assert_eq!(blazing.send_amount(), 0);
    }

    #[test]
    fn a_rod_that_arrives_without_its_ceiling_gets_one() {
        let mut blazing = Blazing::default();
        let arrived = [Some(rod(400.0)), None, None, None];
        assert!(
            blazing.reconcile(true, &arrived),
            "a rod that never saw updateSlot is settled"
        );
        assert_eq!(blazing.slots[0].max, 60);
        assert_eq!(blazing.slots[0].ticks, 400);
        assert!(
            !blazing.reconcile(true, &arrived),
            "a settled slot is left alone"
        );
    }

    #[test]
    fn a_slot_emptied_behind_the_ticks_back_loses_its_ceiling() {
        let mut blazing = loaded(400.0);
        assert!(
            blazing.reconcile(true, &[None; BLAZING_SLOTS]),
            "the slot was emptied"
        );
        assert_eq!(blazing.slots[0].max, 0);
        assert_eq!(blazing.slots[0].ticks, 0);
        assert!(!blazing.reconcile(true, &[None; BLAZING_SLOTS]));
    }

    #[test]
    fn a_burning_rod_is_not_reloaded_every_tick() {
        let mut blazing = Blazing::default();
        let mut rods = [Some(rod(400.0)), None, None, None];
        blazing.reconcile(true, &rods);
        for _ in 0..10 {
            blazing.tick(true, &mut rods);
        }
        assert_eq!(blazing.slots[0].ticks, 390);
        assert!(
            !blazing.reconcile(true, &rods),
            "the rod's own duration matches the burn it has left"
        );
        assert_eq!(
            blazing.slots[0].ticks, 390,
            "a reload would restart the 400"
        );
    }

    #[test]
    fn a_rod_in_a_disabled_generator_gets_no_ceiling_until_the_mode_is_on() {
        // `updateSlot`: a stack in a slot of a machine `!isMachineEnabled()` writes
        // `rfPerTickMax = 0; ticksRemaining = 0` and leaves the rod in the slot.
        let mut blazing = Blazing::default();
        let rods = [Some(rod(400.0)), None, None, None];
        assert!(
            !blazing.reconcile(false, &rods),
            "the slot already reads no ceiling and no burn"
        );
        assert_eq!(
            blazing.slots[0].max, 0,
            "a disabled updateSlot zeroes the ceiling"
        );
        assert_eq!(blazing.slots[0].ticks, 0, "and the burn");
        // `setRSMode`: the on edge re-runs updateSlot for every slot.
        assert!(blazing.reconcile(true, &rods));
        assert_eq!(blazing.slots[0].max, 60);
        assert_eq!(blazing.slots[0].ticks, 400);
    }

    #[test]
    fn a_swapped_rod_re_reads_its_ceiling_at_the_same_duration() {
        // `onUpdate(slot, stack)` runs updateSlot on every slot change: it re-reads the rod, it
        // does not compare the burn left (a rod swapped for another of the same duration would
        // keep the old ceiling otherwise).
        let mut blazing = loaded(100.0);
        let mut rods = [Some(rod(100.0)), None, None, None];
        for _ in 0..3 {
            blazing.tick(true, &mut rods);
        }
        let burning = blazing.slots[0].ticks;
        assert_eq!(rods[0].map(|held| held.duration), Some(burning as f32));
        let swapped = Rod {
            quality: 120_000.0,
            duration: burning as f32,
            ..Rod::default()
        };
        let rods = [Some(swapped), None, None, None];
        assert!(
            blazing.reconcile(true, &rods),
            "the same duration is not the same rod"
        );
        assert_eq!(blazing.slots[0].max, 120, "the swapped rod's own ceiling");
        assert_eq!(blazing.slots[0].ticks, burning, "the burn it has left");
    }

    #[test]
    fn the_blazing_menu_data_is_the_bar_the_four_rates_and_the_redstone() {
        let mut blazing = Blazing {
            energy: 750_000,
            ..Blazing::default()
        };
        blazing.slots[0].rft = 60.0;
        blazing.slots[1].rft = 12.9;
        blazing.slots[2].rft = 5.7;
        blazing.rs_mode = RedstoneMode::Off;
        let data = blazing_menu_data(&blazing);
        // The bar is the store in the menu's short units.
        assert_eq!(data[0], 750_000 / MENU_SCALE);
        assert_eq!(data[1], BLAZING_CAPACITY / MENU_SCALE);
        assert_eq!(
            &data[2..BLAZING_DATA_REDSTONE],
            &[60, 12, 5, 0],
            "each label is (int) rft - truncated, as upstream's String.valueOf((int) ...)"
        );
        assert_eq!(data[BLAZING_DATA_REDSTONE], RedstoneMode::Off.ordinal());
        assert_eq!(blazing_redstone(&data), RedstoneMode::Off);
        assert_eq!(
            blazing_redstone(&[]),
            RedstoneMode::Ignored,
            "before the first tick the menu has sent no mode, so the widget reads a fresh machine"
        );
        assert_eq!(
            blazing_redstone(&[0, 0, 0, 0, 0, 0, 9]),
            RedstoneMode::Ignored,
            "a doctored ordinal reads the default"
        );
    }

    #[test]
    fn a_blazing_gui_button_hit_tests_the_artefact_rectangles() {
        let button = BlazingGuiButton::Redstone;
        assert_eq!(button.rect(), [155.0, 44.0, 16.0, 16.0], "the .gui hint");
        assert_eq!(BlazingGuiButton::at([155.0, 44.0]), Some(button));
        assert_eq!(BlazingGuiButton::at([170.9, 59.9]), Some(button));
        assert_eq!(
            BlazingGuiButton::at([171.0, 44.0]),
            None,
            "the right edge is exclusive"
        );
        assert_eq!(BlazingGuiButton::at([154.9, 44.0]), None);
        assert_eq!(BlazingGuiButton::at([155.0, 60.0]), None);
        assert_eq!(BlazingGuiButton::from_id(0), Some(button));
        assert_eq!(button.id(), 0);
        assert_eq!(
            BlazingGuiButton::from_id(1),
            None,
            "the blazing generator has one control, not the agitator's ten"
        );
    }

    #[test]
    fn a_redstone_press_cycles_the_blazing_mode() {
        let mut blazing = Blazing::default();
        assert_eq!(blazing.rs_mode, RedstoneMode::Ignored);
        for mode in [RedstoneMode::Off, RedstoneMode::On, RedstoneMode::Ignored] {
            blazing_press(&mut blazing, BlazingGuiButton::Redstone);
            assert_eq!(blazing.rs_mode, mode, "the widget cycles all three modes");
        }
    }

    #[test]
    fn a_disabled_blazing_generator_freezes_the_burn_and_keeps_producing_its_decay() {
        let mut blazing = loaded(400.0);
        let mut rods = [Some(rod(400.0)), None, None, None];
        for _ in 0..20 {
            blazing.tick(true, &mut rods);
        }
        let ticks = blazing.slots[0].ticks;
        let duration = rods[0].map(|held| held.duration);
        let energy = blazing.energy;
        assert!(ticks < 400 && blazing.slots[0].rft > 1.0);
        let made = blazing.tick(false, &mut rods);
        assert_eq!(blazing.slots[0].ticks, 0, "updateSlot: ticksRemaining = 0");
        assert_eq!(blazing.slots[0].max, 0, "updateSlot: rfPerTickMax = 0");
        assert_eq!(
            rods[0].map(|held| held.duration),
            duration,
            "a disabled tick never spends or writes the rod"
        );
        assert!(
            made > 0,
            "the ramp still makes FE while it decays (produceEnergy is outside the gate)"
        );
        assert_eq!(
            blazing.energy,
            energy + made,
            "the store keeps the decay's FE - what the in-game window must wait out"
        );
        // The on edge: `updateSlot` restores the ceiling and the burn from the rod.
        assert!(blazing.reconcile(true, &rods));
        assert_eq!(blazing.slots[0].max, 60);
        assert_eq!(blazing.slots[0].ticks, ticks);
    }

    #[test]
    fn the_blazing_labels_read_the_data_slots() {
        assert_eq!(blazing_rates(&[100, 1000, 60, 10, 0, 0]), [60, 10, 0, 0]);
        assert_eq!(
            blazing_rates(&[]),
            [0; BLAZING_SLOTS],
            "before the first tick the menu has sent no data, so every label reads zero"
        );
        assert_eq!(
            blazing_rates(&[100, 1000, 7]),
            [7, 0, 0, 0],
            "a short data vector keeps its slots and pads the rest with zeroes"
        );
    }

    // -- the blazing agitator -------------------------------------------------

    /// A 3×3 box with default rods at the given slots.
    fn box_with(slots: &[usize]) -> [RodSlot; AGITATOR_SLOTS] {
        let mut box_rods = [RodSlot::Empty; AGITATOR_SLOTS];
        for &slot in slots {
            box_rods[slot] = RodSlot::Rod(Rod::default());
        }
        box_rods
    }

    /// An agitator that can pay for a few ticks.
    fn paid() -> Agitator {
        Agitator {
            energy: 1_000,
            ..Agitator::default()
        }
    }

    #[test]
    fn a_rods_quality_factor_is_its_duration_and_quality_folded() {
        // (20 × 20 / 10000 + 60000 × 60000 / 150000000) / 2 = (0.04 + 24)/2.
        let factor = Agitator::quality_factor(RodSlot::Rod(Rod::default()));
        assert!(
            (factor - 12.02).abs() < 1e-4,
            "a default rod's quality factor is 12.02, got {factor}"
        );
        for slot in [RodSlot::Empty, RodSlot::Foreign, RodSlot::BlazeRod] {
            assert_eq!(
                Agitator::quality_factor(slot),
                0.0,
                "only a blazing rod has a quality factor: {slot:?}"
            );
        }
        let better = Agitator::quality_factor(RodSlot::Rod(Rod {
            quality: 120_000.0,
            ..Rod::default()
        }));
        assert!(
            (better - 24.02).abs() < 1e-3,
            "120,000 quality is (0.04 + 48)/2 = 24.02, got {better}"
        );
        let capped = Agitator::quality_factor(RodSlot::Rod(Rod {
            quality: 300_000.0,
            duration: 10_000.0,
            ..Rod::default()
        }));
        assert_eq!(
            capped, QUALITY_FACTOR_CAP,
            "Math.min(…, 40.0f) caps a 70 factor at 40"
        );
    }

    #[test]
    fn the_adjacency_factor_penalises_empty_and_out_of_box_neighbours() {
        // A lone rod is 1 − 4 × 0.03 = 0.88 before the quarter, wherever it sits.
        for slot in [0, 1, 4, 8] {
            let factor = Agitator::adjacency_factor(&box_with(&[slot]), slot);
            assert!(
                (factor - 0.22).abs() < 1e-6,
                "a lone rod at slot {slot} has a factor of 0.22, got {factor}"
            );
        }
        // Three in a row: the middle has two rods (difference 0) and two empty slots.
        let row = box_with(&[0, 1, 2]);
        let left = Agitator::adjacency_factor(&row, 0);
        let middle = Agitator::adjacency_factor(&row, 1);
        let right = Agitator::adjacency_factor(&row, 2);
        assert!(
            (left - 0.2275).abs() < 1e-6,
            "the row's left end is 0.2275, got {left}"
        );
        assert!(
            (middle - 0.235).abs() < 1e-6,
            "the row's middle is 0.235, got {middle}"
        );
        assert!(
            (right - 0.2275).abs() < 1e-6,
            "the row's right end is 0.2275, got {right}"
        );
        assert!(middle > left, "two neighbours beat one");
        // A full box: the centre sees four equal rods, a quarter of 1.
        let full = [RodSlot::Rod(Rod::default()); AGITATOR_SLOTS];
        assert!((Agitator::adjacency_factor(&full, 4) - 0.25).abs() < 1e-6);
        assert!((Agitator::adjacency_factor(&full, 1) - 0.2425).abs() < 1e-6);
        assert!((Agitator::adjacency_factor(&full, 0) - 0.235).abs() < 1e-6);
    }

    #[test]
    fn a_better_neighbour_raises_the_factor_and_a_worse_one_is_only_penalised() {
        let weak = RodSlot::Rod(Rod::default());
        let strong = RodSlot::Rod(Rod {
            quality: 120_000.0,
            ..Rod::default()
        });
        let mut box_rods = [RodSlot::Empty; AGITATOR_SLOTS];
        box_rods[0] = weak;
        box_rods[1] = strong;
        // 1 + (24.02 − 12.02) − 3 × 0.03 = 12.91, a quarter of it.
        let raised = Agitator::adjacency_factor(&box_rods, 0);
        assert!(
            (raised - 3.2275).abs() < 1e-4,
            "a rod beside a better one gets 3.2275, got {raised}"
        );
        box_rods[1] = weak;
        let equal = Agitator::adjacency_factor(&box_rods, 0);
        assert!(
            (equal - 0.2275).abs() < 1e-6,
            "an equal neighbour adds nothing, got {equal}"
        );
        // The strong rod's own factor cannot go below the empty-slot penalty.
        box_rods[1] = strong;
        let worse = Agitator::adjacency_factor(&box_rods, 1);
        assert!(
            (worse - 0.22).abs() < 1e-6,
            "a worse neighbour is floored at −0.03, so 0.88/4 = 0.22, got {worse}"
        );
    }

    #[test]
    fn a_tick_spends_ten_fe_and_agitates_at_the_adjacency_square() {
        let mut agitator = paid();
        let mut box_rods = box_with(&[0, 1, 2]);
        let mut outputs = [RodSlot::Empty; AGITATOR_OUTPUTS];
        let tick = agitator.tick(true, &mut box_rods, &mut outputs);
        assert!(tick.active, "a store that can pay 10 FE runs the machine");
        assert!(tick.changed);
        assert!(tick.moved.is_empty());
        assert_eq!(agitator.energy, 990, "a tick costs exactly 10 FE");
        let left = box_rods[0].rod().expect("the left rod stays");
        // 0.2275² × 10 = 0.5175625, 0.2275² = 0.05175625, 0.2275/5 = 0.0455.
        assert!(
            (left.quality - (ROD_START_QUALITY + 0.517_562_6)).abs() < 1e-4,
            "the end's quality gains adjacency² × 10: {left:?}"
        );
        assert!(
            (left.duration - (ROD_START_DURATION + 0.051_756_3)).abs() < 1e-3,
            "the end's duration gains adjacency²: {left:?}"
        );
        assert!(
            (left.time - (ROD_START_TIME - 0.0455)).abs() < 1e-3,
            "the end's time falls by adjacency/5: {left:?}"
        );
        let middle = box_rods[1].rod().expect("the middle rod stays");
        assert!(
            (middle.quality - (ROD_START_QUALITY + 0.552_250_1)).abs() < 1e-3,
            "the middle gains adjacency² × 10 = 0.55225: {middle:?}"
        );
        assert!(
            middle.quality > left.quality,
            "two neighbours agitate harder than one"
        );
        let right = box_rods[2].rod().expect("the right rod stays");
        assert!(
            right.quality > left.quality,
            "the right end sees the agitated middle and gains a little more than the left"
        );
        assert!(right.time < ROD_START_TIME, "every rod's clock runs");
    }

    #[test]
    fn an_infusion_raises_a_rods_agitation_by_a_tenth_of_its_factor() {
        let mut plain = paid();
        let mut infused = Agitator {
            infused: 128,
            ..paid()
        };
        let mut plain_box = box_with(&[0]);
        let mut infused_box = box_with(&[0]);
        let mut outputs = [RodSlot::Empty; AGITATOR_OUTPUTS];
        assert!(plain.tick(true, &mut plain_box, &mut outputs).active);
        assert!(infused.tick(true, &mut infused_box, &mut outputs).active);
        let plain_rod = plain_box[0].rod().expect("the plain rod stays");
        let infused_rod = infused_box[0].rod().expect("the infused rod stays");
        let plain_gain = plain_rod.quality - ROD_START_QUALITY;
        let infused_gain = infused_rod.quality - ROD_START_QUALITY;
        // `1 + (128/256)/10 = 1.05`: the factor multiplies the quality gain. The f32 grid at
        // 60,000 quantises the gain (130/124 ULPs = 1.048387), so the band is 1 %.
        let expected = plain_gain * 1.05_f32;
        assert!(
            (infused_gain - expected).abs() <= expected * 0.01,
            "the infused rod gains 1.05x: {infused_gain} vs {expected} (plain {plain_gain})"
        );
        let plain_duration = plain_rod.duration - ROD_START_DURATION;
        let infused_duration = infused_rod.duration - ROD_START_DURATION;
        assert!(
            (infused_duration - plain_duration * 1.05_f32).abs() < 1e-5,
            "the duration gain scales too: {infused_duration} vs {}",
            plain_duration * 1.05_f32
        );
        // The clock is upstream's own and is not scaled by the infusion.
        assert!((plain_rod.time - infused_rod.time).abs() < 1e-6);
    }

    #[test]
    fn a_store_that_cannot_pay_ten_fe_stops_the_machine() {
        let mut agitator = Agitator {
            energy: AGITATOR_USE_PER_TICK - 1,
            ..Agitator::default()
        };
        let mut box_rods = box_with(&[0]);
        let mut outputs = [RodSlot::Empty; AGITATOR_OUTPUTS];
        let tick = agitator.tick(true, &mut box_rods, &mut outputs);
        assert!(!tick.active);
        assert_eq!(agitator.energy, 9, "no FE is taken without ten to pay");
        assert_eq!(
            box_rods[0],
            RodSlot::Rod(Rod::default()),
            "the rod is untouched"
        );
        // A disabled machine (upstream's redstone mode, `IGNORED` here) spends nothing.
        agitator.energy = 1_000;
        assert!(!agitator.tick(false, &mut box_rods, &mut outputs).active);
        assert_eq!(agitator.energy, 1_000);
        assert_eq!(box_rods[0], RodSlot::Rod(Rod::default()));
        // An empty box still pays: upstream spends the FE before visiting the slots.
        let mut empty = [RodSlot::Empty; AGITATOR_SLOTS];
        assert!(agitator.tick(true, &mut empty, &mut outputs).active);
        assert_eq!(agitator.energy, 990);
    }

    #[test]
    fn a_blaze_rod_becomes_a_fresh_blazing_rod_and_is_not_agitated_that_tick() {
        let mut agitator = paid();
        let mut box_rods = [RodSlot::Empty; AGITATOR_SLOTS];
        box_rods[4] = RodSlot::BlazeRod;
        let mut outputs = [RodSlot::Empty; AGITATOR_OUTPUTS];
        let tick = agitator.tick(true, &mut box_rods, &mut outputs);
        assert!(tick.changed);
        assert_eq!(
            box_rods[4],
            RodSlot::Rod(Rod::default()),
            "a blaze rod becomes a default blazing rod, unagitated"
        );
    }

    #[test]
    fn a_finished_rod_moves_to_the_first_free_output_slot() {
        let mut agitator = paid();
        let spent = Rod {
            time: 0.0,
            ..Rod::default()
        };
        let mut box_rods = box_with(&[0]);
        box_rods[0] = RodSlot::Rod(spent);
        let mut outputs = [RodSlot::Empty; AGITATOR_OUTPUTS];
        outputs[0] = RodSlot::Foreign;
        let tick = agitator.tick(true, &mut box_rods, &mut outputs);
        assert_eq!(box_rods[0], RodSlot::Empty, "the input slot is emptied");
        assert_eq!(
            outputs[1],
            RodSlot::Rod(spent),
            "the first free output slot takes it, past the foreign item"
        );
        assert_eq!(tick.moved, vec![(0, spent)]);
    }

    #[test]
    fn a_full_output_box_keeps_its_finished_rod_in_the_slot() {
        let mut agitator = paid();
        let spent = Rod {
            time: 0.0,
            ..Rod::default()
        };
        let mut box_rods = box_with(&[0]);
        box_rods[0] = RodSlot::Rod(spent);
        let mut outputs = [RodSlot::Rod(spent); AGITATOR_OUTPUTS];
        let tick = agitator.tick(true, &mut box_rods, &mut outputs);
        assert_eq!(
            box_rods[0],
            RodSlot::Rod(spent),
            "with no room the rod waits in its slot"
        );
        assert!(tick.moved.is_empty());
    }

    #[test]
    fn a_locked_slot_keeps_its_finished_rod() {
        let spent = Rod {
            time: 0.0,
            ..Rod::default()
        };
        let mut agitator = paid();
        agitator.locks[0] = true;
        let mut box_rods = box_with(&[0, 1]);
        box_rods[0] = RodSlot::Rod(spent);
        box_rods[1] = RodSlot::Rod(spent);
        let mut outputs = [RodSlot::Empty; AGITATOR_OUTPUTS];
        let tick = agitator.tick(true, &mut box_rods, &mut outputs);
        assert_eq!(
            box_rods[0],
            RodSlot::Rod(spent),
            "a locked slot keeps its rod"
        );
        assert_eq!(box_rods[1], RodSlot::Empty, "an unlocked one moves");
        assert_eq!(outputs[0], RodSlot::Rod(spent));
        assert_eq!(tick.moved, vec![(1, spent)]);
    }

    #[test]
    fn a_rod_whose_time_runs_out_this_tick_waits_for_the_next_one() {
        let mut agitator = paid();
        let almost = Rod {
            time: 0.02,
            ..Rod::default()
        };
        let mut box_rods = [RodSlot::Empty; AGITATOR_SLOTS];
        box_rods[0] = RodSlot::Rod(almost);
        let mut outputs = [RodSlot::Empty; AGITATOR_OUTPUTS];
        let tick = agitator.tick(true, &mut box_rods, &mut outputs);
        let held = box_rods[0].rod().expect("the rod is still in its slot");
        assert!(
            held.time < 0.0,
            "the tick agitated it past its end: {}",
            held.time
        );
        assert!(tick.moved.is_empty(), "the move happens on the next tick");
        let tick = agitator.tick(true, &mut box_rods, &mut outputs);
        assert_eq!(box_rods[0], RodSlot::Empty);
        assert_eq!(outputs[0], RodSlot::Rod(held));
        assert_eq!(tick.moved, vec![(0, held)]);
    }

    #[test]
    fn a_foreign_item_is_left_alone_and_penalised_like_an_empty_slot() {
        let mut box_rods = [RodSlot::Empty; AGITATOR_SLOTS];
        box_rods[0] = RodSlot::Foreign;
        box_rods[1] = RodSlot::Rod(Rod::default());
        let with_stone = Agitator::adjacency_factor(&box_rods, 1);
        let alone = Agitator::adjacency_factor(&box_with(&[1]), 1);
        assert_eq!(
            with_stone, alone,
            "an occupied slot that is no rod costs the same as an empty one"
        );
        let mut agitator = paid();
        let mut outputs = [RodSlot::Empty; AGITATOR_OUTPUTS];
        agitator.tick(true, &mut box_rods, &mut outputs);
        assert_eq!(
            box_rods[0],
            RodSlot::Foreign,
            "the tick never touches another item"
        );
    }

    #[test]
    fn the_agitators_store_clamps_at_fifty_thousand() {
        assert_eq!(clamp_agitator(999_999), AGITATOR_CAPACITY);
        assert_eq!(clamp_agitator(-5), 0);
        assert_eq!(clamp_agitator(12_345), 12_345);
    }

    #[test]
    fn the_agitator_menu_data_is_the_bar_the_locks_and_the_redstone() {
        let mut state = Agitator {
            energy: 30_000,
            ..Agitator::default()
        };
        state.locks[0] = true;
        state.locks[4] = true;
        state.rs_mode = RedstoneMode::On;
        let data = agitator_menu_data(&state);
        assert_eq!(data.len(), AGITATOR_MENU_DATA, "bar 2 + locks 9 + rs 1");
        assert_eq!(data[0], 30_000 / MENU_SCALE, "the bar is the store / 32");
        assert_eq!(data[1], AGITATOR_CAPACITY / MENU_SCALE);
        assert_eq!(
            &data[2..11],
            &[1, 0, 0, 0, 1, 0, 0, 0, 0],
            "one int per lock, slot order"
        );
        assert_eq!(data[AGITATOR_DATA_REDSTONE], RedstoneMode::On.ordinal());
        assert_eq!(agitator_locks(&data), state.locks);
        assert_eq!(agitator_redstone(&data), RedstoneMode::On);
        assert_eq!(
            agitator_locks(&[]),
            [false; AGITATOR_SLOTS],
            "before the first tick the menu has sent no data, so nothing is locked"
        );
        assert_eq!(
            agitator_redstone(&[]),
            RedstoneMode::Ignored,
            "and a fresh machine is redstone-ignored"
        );
        assert_eq!(
            agitator_redstone(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9]),
            RedstoneMode::Ignored,
            "a foreign ordinal is the default, not a panic"
        );
    }

    #[test]
    fn an_agitator_gui_button_hit_tests_the_artefact_rectangles() {
        for button in AgitatorGuiButton::ALL {
            let [x, y, w, h] = button.rect();
            assert_eq!(
                AgitatorGuiButton::at([x + w / 2.0, y + h / 2.0]),
                Some(button),
                "the centre of {button:?} at {x},{y} {w}x{h}"
            );
            assert_eq!(AgitatorGuiButton::from_id(button.id()), Some(button));
        }
        assert_eq!(
            AgitatorGuiButton::Lock(0).rect(),
            [83.0, 29.0, 10.0, 10.0],
            "lock00"
        );
        assert_eq!(
            AgitatorGuiButton::Lock(1).rect(),
            [94.0, 29.0, 10.0, 10.0],
            "lock10 is the second column of the first row"
        );
        assert_eq!(
            AgitatorGuiButton::Lock(3).rect(),
            [83.0, 40.0, 10.0, 10.0],
            "lock01 is the second row"
        );
        assert_eq!(
            AgitatorGuiButton::Lock(8).rect(),
            [105.0, 51.0, 10.0, 10.0],
            "lock22 is the bottom right"
        );
        assert_eq!(
            AgitatorGuiButton::Redstone.rect(),
            [6.0, 44.0, 16.0, 16.0],
            "the redstone widget"
        );
        assert_eq!(
            AgitatorGuiButton::at([93.0, 34.0]),
            None,
            "between two columns of toggles"
        );
        assert_eq!(
            AgitatorGuiButton::at([88.0, 39.5]),
            None,
            "between two rows of toggles"
        );
        assert_eq!(AgitatorGuiButton::at([0.0, 0.0]), None);
        assert_eq!(AgitatorGuiButton::from_id(10), None, "no eleventh control");
        assert_eq!(
            AgitatorGuiButton::ALL.map(AgitatorGuiButton::id),
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
            "the ids are the toggles' slots then the redstone widget"
        );
    }

    #[test]
    fn a_lock_press_toggles_its_slot_and_the_redstone_press_cycles() {
        let mut state = Agitator::default();
        agitator_press(&mut state, AgitatorGuiButton::Lock(4));
        assert!(state.locks[4], "a press locks slot 4");
        agitator_press(&mut state, AgitatorGuiButton::Lock(4));
        assert!(!state.locks[4], "the next press unlocks it");
        assert!(!state.locks[0], "and touches no other slot");
        agitator_press(&mut state, AgitatorGuiButton::Lock(AGITATOR_SLOTS));
        assert_eq!(
            state.locks, [false; AGITATOR_SLOTS],
            "a slot outside the box is no lock"
        );
        assert_eq!(state.rs_mode, RedstoneMode::Ignored);
        for mode in [RedstoneMode::Off, RedstoneMode::On, RedstoneMode::Ignored] {
            agitator_press(&mut state, AgitatorGuiButton::Redstone);
            assert_eq!(state.rs_mode, mode, "the widget cycles all three modes");
        }
        assert_eq!(
            [RedstoneMode::Ignored, RedstoneMode::Off, RedstoneMode::On].map(RedstoneMode::short),
            ["IG", "OF", "ON"],
            "the widget's captions"
        );
        assert_eq!(
            [RedstoneMode::Ignored, RedstoneMode::Off, RedstoneMode::On].map(RedstoneMode::ordinal),
            [0, 1, 2]
        );
        assert_eq!(RedstoneMode::from_ordinal(3), None);
    }

    /// An infuser that can pay for a run.
    fn fed(energy: i32) -> Infuser {
        Infuser {
            energy,
            ..Infuser::default()
        }
    }

    /// The first tick that infused anything, out of the next counter period.
    fn run_once(infuser: &mut Infuser, rod: Rod, catalyst: Catalyst) -> Infusion {
        for _ in 0..INFUSER_PERIOD {
            let tick = infuser.tick(true, Some(rod), Some(catalyst), true);
            if tick.ran {
                return tick;
            }
        }
        panic!("no infusion in a whole counter period");
    }

    #[test]
    fn the_first_infusion_is_on_the_eleventh_tick_and_then_every_eleventh() {
        let mut infuser = fed(INFUSER_CAPACITY);
        let mut infused_at = Vec::new();
        for tick_number in 1..=45 {
            let tick = infuser.tick(true, Some(Rod::default()), Some(Catalyst::NetherStar), true);
            if tick.ran {
                infused_at.push(tick_number);
            }
        }
        assert_eq!(
            infused_at,
            vec![11, 22, 33, 44],
            "the counter field is 10, the period is 11 (counter-- then compare with 0)"
        );
        assert_eq!(
            infuser.counter, 9,
            "45 ticks from 10 is four wraps (44) and one"
        );
    }

    #[test]
    fn the_counter_period_is_eleven_not_ten() {
        // The period is what the field does, not what it is called: a fresh infuser with no rod
        // still counts down and wraps, so the period is observable without a catalyst.
        let mut infuser = Infuser::default();
        let mut wraps = 0;
        for _ in 0..INFUSER_PERIOD * 4 {
            let before = infuser.counter;
            infuser.tick(true, None, None, true);
            if infuser.counter > before {
                wraps += 1;
            }
        }
        assert_eq!(wraps, 4, "four wraps in four periods of 11 ticks");
        assert_eq!(infuser.counter, INFUSER_COUNTER_START);
    }

    #[test]
    fn the_infuser_menu_data_is_the_bar() {
        let state = Infuser {
            energy: 12_345,
            ..Infuser::default()
        };
        let data = infuser_menu_data(&state);
        assert_eq!(data.len(), INFUSER_MENU_DATA, "the bar's two slots");
        assert_eq!(data[0], 12_345 / MENU_SCALE, "the bar is the store / 32");
        assert_eq!(data[1], INFUSER_CAPACITY / MENU_SCALE);
        assert_eq!(
            infuser_menu_data(&Infuser::default()),
            [0, INFUSER_CAPACITY / MENU_SCALE],
            "a fresh machine is empty"
        );
        assert_eq!(
            displayed_energy(data[0], INFUSER_CAPACITY),
            12_320,
            "the wire's unit is exact to 32 FE"
        );
        assert_eq!(
            energy_bar_height(12_320, INFUSER_CAPACITY, 38),
            9,
            "12,320 x 38 / 50,000 in integer arithmetic"
        );
    }

    #[test]
    fn a_nether_star_adds_120_percent_of_a_whole_stack() {
        let mut infuser = fed(5_000);
        let tick = run_once(&mut infuser, Rod::default(), Catalyst::NetherStar);
        let rod = tick.rod.expect("the rod stays in the input slot");
        assert_eq!(rod.steps, 63, "one step a run");
        // 60,000 + 60,000 × 120 / (100 × 64) = 60,000 + 1,125 (the brief's +112.5 is a factor 10).
        assert_eq!(rod.quality, 61_125.0, "quality is 120 % of a 64-step stack");
        assert_eq!(
            rod.duration, 20.375,
            "duration is the same 120 %: 20 + 20 × 120 / 6,400"
        );
        assert_eq!(infuser.energy, 4_990, "a run spends 10 FE, not 10 a tick");
        assert!(tick.catalyst_used, "one catalyst a run");
        assert!(tick.ran && tick.changed);
        assert!(!tick.moved, "the rod has 63 steps left");
    }

    #[test]
    fn every_catalyst_is_the_jars_percentage_of_a_whole_stack() {
        let table = [
            ("minecraft:redstone", Catalyst::Redstone, 40.0, 0.0),
            (
                "minecraft:glowstone_dust",
                Catalyst::GlowstoneDust,
                10.0,
                30.0,
            ),
            ("minecraft:quartz", Catalyst::Quartz, 0.0, 40.0),
            (
                "rftoolsbase:dimensionalshard",
                Catalyst::DimensionalShard,
                60.0,
                60.0,
            ),
            ("minecraft:nether_star", Catalyst::NetherStar, 120.0, 120.0),
            ("minecraft:ghast_tear", Catalyst::GhastTear, 80.0, 80.0),
        ];
        for (id, catalyst, quality, duration) in table {
            assert_eq!(Catalyst::of(id), Some(catalyst), "{id}");
            assert_eq!(catalyst.quality(), quality, "{id} quality");
            assert_eq!(catalyst.duration(), duration, "{id} duration");
            let mut infuser = fed(5_000);
            let tick = run_once(&mut infuser, Rod::default(), catalyst);
            let rod = tick.rod.expect("the rod stays");
            assert_eq!(rod.quality, 60_000.0 + 60_000.0 * quality / 6_400.0, "{id}");
            assert_eq!(rod.duration, 20.0 + 20.0 * duration / 6_400.0, "{id}");
        }
        for other in [
            "minecraft:stone",
            "minecraft:glowstone",
            "rftoolspower:blazing_rod",
        ] {
            assert_eq!(Catalyst::of(other), None, "{other} is no catalyst");
        }
    }

    #[test]
    fn redstone_raises_quality_only_and_quartz_duration_only() {
        let mut infuser = fed(5_000);
        let tick = run_once(&mut infuser, Rod::default(), Catalyst::Redstone);
        let rod = tick.rod.expect("the rod stays");
        assert_eq!(rod.quality, 60_375.0, "60,000 × 40 / 6,400 = 375");
        assert_eq!(rod.duration, 20.0, "redstone's duration factor is 0");

        let mut infuser = fed(5_000);
        let tick = run_once(&mut infuser, Rod::default(), Catalyst::Quartz);
        let rod = tick.rod.expect("the rod stays");
        assert_eq!(rod.quality, 60_000.0, "quartz's quality factor is 0");
        assert_eq!(rod.duration, 20.125, "20 × 40 / 6,400 = 0.125");
    }

    #[test]
    fn without_a_catalyst_nothing_is_infused_but_the_counter_still_runs() {
        let mut infuser = fed(5_000);
        let rod = Rod::default();
        let mut ran = false;
        for _ in 0..INFUSER_PERIOD {
            let tick = infuser.tick(true, Some(rod), None, true);
            assert_eq!(tick.rod, Some(rod), "the rod is untouched");
            ran |= tick.ran;
        }
        assert!(!ran, "no catalyst, no infusion");
        assert_eq!(infuser.energy, 5_000);
        assert_eq!(
            infuser.counter, INFUSER_COUNTER_START,
            "the counter wraps anyway"
        );
    }

    #[test]
    fn a_run_needs_the_ten_fe() {
        let mut infuser = fed(INFUSER_USE_PER_RUN - 1);
        for _ in 0..INFUSER_PERIOD {
            let tick = infuser.tick(true, Some(Rod::default()), Some(Catalyst::NetherStar), true);
            assert!(!tick.ran, "9 FE cannot pay a run");
            assert!(!tick.catalyst_used);
        }
        assert_eq!(infuser.energy, INFUSER_USE_PER_RUN - 1);
        let tick = infuser.tick(true, Some(Rod::default()), Some(Catalyst::NetherStar), true);
        assert!(!tick.ran);
    }

    #[test]
    fn two_runs_need_two_catalysts() {
        let mut infuser = fed(5_000);
        let first = run_once(&mut infuser, Rod::default(), Catalyst::GhastTear);
        let rod = first.rod.expect("the rod stays");
        assert_eq!(rod.steps, 63);
        // Eleven more ticks with the catalyst gone: the counter wraps, nothing is infused.
        for _ in 0..INFUSER_PERIOD {
            let tick = infuser.tick(true, Some(rod), None, true);
            assert!(!tick.ran, "the catalyst was consumed");
        }
        let second = run_once(&mut infuser, rod, Catalyst::GhastTear);
        assert_eq!(second.rod.expect("the rod stays").steps, 62);
        assert_eq!(
            infuser.energy,
            5_000 - 2 * INFUSER_USE_PER_RUN,
            "ten FE a run, twice"
        );
    }

    #[test]
    fn the_last_step_moves_the_rod_to_the_output() {
        let mut infuser = fed(5_000);
        let almost = Rod {
            steps: 1,
            ..Rod::default()
        };
        let tick = run_once(&mut infuser, almost, Catalyst::NetherStar);
        assert!(tick.ran && tick.moved, "the last run moves the rod");
        let rod = tick.rod.expect("the finished rod is still described");
        assert_eq!(rod.steps, 0);
        assert_eq!(
            rod.quality, 61_125.0,
            "the last run still infuses before the move"
        );
    }

    #[test]
    fn a_busy_output_keeps_the_finished_rod() {
        let mut infuser = fed(5_000);
        let almost = Rod {
            steps: 1,
            ..Rod::default()
        };
        for _ in 0..INFUSER_PERIOD {
            let tick = infuser.tick(true, Some(almost), Some(Catalyst::NetherStar), false);
            if tick.ran {
                assert!(!tick.moved, "the output slot is taken");
                assert_eq!(tick.rod.expect("kept").steps, 0);
                return;
            }
        }
        panic!("no infusion in a whole counter period");
    }

    #[test]
    fn a_finished_rod_leaves_without_a_catalyst_or_energy() {
        let mut infuser = Infuser::default();
        let spent = Rod {
            steps: 0,
            ..Rod::default()
        };
        for _ in 0..INFUSER_PERIOD {
            let tick = infuser.tick(true, Some(spent), None, true);
            if tick.moved {
                assert!(!tick.ran, "nothing was infused");
                assert!(!tick.catalyst_used);
                assert_eq!(infuser.energy, 0);
                return;
            }
        }
        panic!("a spent rod never left its slot");
    }

    #[test]
    fn a_disabled_infuser_does_not_count() {
        let mut infuser = fed(5_000);
        for _ in 0..INFUSER_PERIOD * 2 {
            let tick = infuser.tick(
                false,
                Some(Rod::default()),
                Some(Catalyst::NetherStar),
                true,
            );
            assert!(!tick.ran && !tick.changed);
        }
        assert_eq!(infuser.counter, INFUSER_COUNTER_START);
        assert_eq!(infuser.energy, 5_000);
    }

    #[test]
    fn the_infusers_store_clamps_at_fifty_thousand() {
        assert_eq!(clamp_infuser(999_999), INFUSER_CAPACITY);
        assert_eq!(clamp_infuser(-5), 0);
        assert_eq!(clamp_infuser(12_345), 12_345);
    }

    // Slice 11 — the charge-item slot (`CoalGeneratorTileEntity.handleChargingItem`).

    #[test]
    fn a_charge_item_takes_1000_fe_a_tick() {
        assert_eq!(charge_step(100_000, 500_000), 1_000);
        assert_eq!(charge_step(CAPACITY, 500_000), 1_000);
    }

    #[test]
    fn a_charge_item_takes_no_more_than_the_generator_holds() {
        assert_eq!(
            charge_step(400, 500_000),
            400,
            "a nearly empty store gives its last 400"
        );
        assert_eq!(charge_step(0, 500_000), 0);
    }

    #[test]
    fn a_charge_item_takes_no_more_than_its_own_room() {
        assert_eq!(
            charge_step(100_000, 250),
            250,
            "the item's handler caps the insert"
        );
        assert_eq!(charge_step(100_000, 0), 0, "a full item takes nothing");
        assert_eq!(
            charge_step(100_000, -5),
            0,
            "a corrupted room is clamped to zero"
        );
    }

    #[test]
    fn a_charge_item_over_many_ticks_takes_exactly_rate_times_the_window() {
        let mut generator = burning(100_000);
        let mut held = 0;
        for _ in 0..40 {
            let asked = charge_step(generator.energy, 500_000 - held);
            held += asked;
            generator.energy -= asked;
        }
        assert_eq!(held, 40_000, "40 x 1,000 FE into the item");
        assert_eq!(
            generator.energy, 60_000,
            "and the same 40,000 off the generator"
        );
    }

    // Slice 14 — the dimensional cell (`DimensionalCellConfiguration` at e44463ca).

    #[test]
    fn a_dim_cell_tier_carries_the_artefact_capacity() {
        assert_eq!(DimTier::Simple.capacity(), 250_000);
        assert_eq!(DimTier::Normal.capacity(), 1_000_000);
        assert_eq!(DimTier::Advanced.capacity(), 4_000_000);
        assert_eq!(DimTier::Creative.capacity(), 4_000_000);
    }

    #[test]
    fn a_dim_cell_tier_carries_the_artefact_per_side_rate() {
        assert_eq!(DimTier::Simple.per_side(), 1_250);
        assert_eq!(DimTier::Normal.per_side(), 5_000);
        assert_eq!(DimTier::Advanced.per_side(), 20_000);
        assert_eq!(DimTier::Creative.per_side(), 20_000);
    }

    #[test]
    fn a_card_id_binds_a_cell_to_a_network() {
        assert_eq!(
            dim_card_network(-1),
            None,
            "the unlinked card names no channel"
        );
        assert_eq!(dim_card_network(7), Some(7));
        assert_eq!(dim_card_network(0), Some(0));
    }

    #[test]
    fn a_linked_pair_shares_one_pool_and_one_capacity() {
        let cells = [
            DimCell {
                tier: DimTier::Simple,
                energy: 10_000,
                network: 7,
            },
            DimCell {
                tier: DimTier::Simple,
                energy: 20_000,
                network: 7,
            },
        ];
        assert_eq!(dim_stored(&cells), 30_000);
        assert_eq!(dim_capacity(&cells), 500_000);
    }

    #[test]
    fn an_insert_is_capped_by_the_asked_cells_per_side_rate() {
        let mut cells = [
            DimCell {
                tier: DimTier::Simple,
                energy: 0,
                network: 7,
            },
            DimCell {
                tier: DimTier::Simple,
                energy: 0,
                network: 7,
            },
        ];
        assert_eq!(dim_receive(&mut cells, 100_000), 1_250);
        assert_eq!(cells[0].energy, 1_250, "the asked cell fills first");
        assert_eq!(cells[1].energy, 0);
        assert_eq!(dim_receive(&mut cells, 100_000), 1_250);
        assert_eq!(
            dim_stored(&cells),
            2_500,
            "1,250 a side a tick, not 100,000"
        );
    }

    // Slice 16 — the dimensional cell's charge-item slot (`handleChargingItem`, slot 2).

    #[test]
    fn a_dim_charge_item_takes_30_000_fe_a_tick() {
        assert_eq!(DIM_CHARGE_PER_TICK, 30_000, "powercellChargePerTick");
        assert_eq!(dim_charge_step(100_000, 500_000), 30_000);
        assert_eq!(dim_charge_step(10_000_000, 500_000), 30_000);
    }

    #[test]
    fn a_dim_charge_item_takes_no_more_than_the_pool_holds() {
        assert_eq!(dim_charge_step(10_000, 500_000), 10_000);
        assert_eq!(dim_charge_step(0, 500_000), 0);
        assert_eq!(dim_charge_step(-1, 500_000), 0);
    }

    #[test]
    fn a_dim_charge_item_takes_no_more_than_its_own_room() {
        assert_eq!(dim_charge_step(100_000, 250), 250);
        assert_eq!(dim_charge_step(100_000, 0), 0, "a full item takes nothing");
        assert_eq!(dim_charge_step(100_000, -5), 0);
    }

    #[test]
    fn a_dim_charge_drains_the_asked_cell_first() {
        let mut cells = [
            DimCell {
                tier: DimTier::Simple,
                energy: 100_000,
                network: 7,
            },
            DimCell {
                tier: DimTier::Simple,
                energy: 0,
                network: 7,
            },
            DimCell {
                tier: DimTier::Simple,
                energy: 50_000,
                network: 7,
            },
        ];
        assert_eq!(dim_extract(&mut cells, 30_000), 30_000);
        assert_eq!(cells[0].energy, 70_000, "the asked cell pays first");
        assert_eq!(cells[2].energy, 50_000, "later cells are untouched");
        assert_eq!(dim_extract(&mut cells, 120_000), 120_000);
        assert_eq!(cells[0].energy, 0);
        assert_eq!(cells[2].energy, 0);
        assert_eq!(dim_stored(&cells), 0);
        assert_eq!(dim_extract(&mut cells, 1), 0, "an empty pool moves nothing");
        let mut none: [DimCell; 0] = [];
        assert_eq!(dim_extract(&mut none, 30_000), 0);
    }

    // Slice 15 — the dimensional cell's own item payload (the data-copy path at e44463ca).

    #[test]
    fn a_broken_dim_cell_carries_its_store_and_channel() {
        let cell = DimCell {
            tier: DimTier::Simple,
            energy: 100_000,
            network: 7,
        };
        assert_eq!(
            dim_drop_payload(&cell),
            DimCellPayload {
                energy: 100_000,
                network_id: 7,
            }
        );
    }

    #[test]
    fn an_unlinked_dim_cell_carries_its_store_with_no_channel() {
        let cell = DimCell {
            tier: DimTier::Simple,
            energy: 5,
            network: -1,
        };
        assert_eq!(
            dim_drop_payload(&cell),
            DimCellPayload {
                energy: 5,
                network_id: -1,
            }
        );
    }

    #[test]
    fn a_placed_dim_cell_clamps_a_doctored_store_but_keeps_the_channel() {
        let payload = DimCellPayload {
            energy: 999_999,
            network_id: 7,
        };
        assert_eq!(
            dim_restore_payload(payload, DimTier::Simple.capacity()),
            DimCellPayload {
                energy: 250_000,
                network_id: 7,
            },
            "a store above the tier's 250,000 clamps on placement"
        );
    }

    #[test]
    fn a_dim_cell_payload_round_trips_within_the_tiers_capacity() {
        let cell = DimCell {
            tier: DimTier::Simple,
            energy: 100_000,
            network: 7,
        };
        let restored = dim_restore_payload(dim_drop_payload(&cell), cell.tier.capacity());
        assert_eq!(restored.energy, cell.energy);
        assert_eq!(restored.network_id, cell.network);
    }

    // Slice 17 — the dimensional cell's card-copy slot (`onUpdateSlot(1, stack)`, slot 1).

    #[test]
    fn a_linked_card_links_an_empty_card_slot() {
        assert_eq!(dim_card_route(-1, 7, false, false), DimCardRoute::Link);
        assert_eq!(
            dim_card_route(23, 7, false, false),
            DimCardRoute::Link,
            "a cell restored with a channel but no card still takes the card"
        );
    }

    #[test]
    fn a_blank_card_copies_a_linked_cells_channel() {
        assert_eq!(
            dim_card_route(23, -1, true, false),
            DimCardRoute::Copy,
            "onUpdateSlot(1, blank) writes the cell's networkId (23) onto the card"
        );
        assert_eq!(dim_card_route(23, -1, false, false), DimCardRoute::Copy);
    }

    #[test]
    fn a_linked_card_copies_when_the_card_slot_is_taken() {
        assert_eq!(
            dim_card_route(23, 7, true, false),
            DimCardRoute::Copy,
            "the copy slot overwrites any card id with the cell's current channel"
        );
    }

    #[test]
    fn a_card_click_is_refused_with_nothing_to_copy_or_nowhere_to_put_it() {
        assert_eq!(
            dim_card_route(-1, -1, false, false),
            DimCardRoute::Refuse,
            "an unlinked cell has no channel to copy (upstream would write -1)"
        );
        assert_eq!(dim_card_route(23, -1, true, true), DimCardRoute::Refuse);
        assert_eq!(dim_card_route(23, 7, true, true), DimCardRoute::Refuse);
        assert_eq!(
            dim_card_route(-1, 7, true, false),
            DimCardRoute::Refuse,
            "no copy without a linked cell, even with a linked card in hand"
        );
    }

    // Slice 37 - the dimensional cell's GUI: the bar's data, the stats slots and the buttons
    // (`GuiDimensionalCell.init`, `DimensionalCellData` at e44463ca).

    #[test]
    fn the_dim_bar_carries_the_store_as_per_mille_of_capacity() {
        assert_eq!(dim_bar_value(0, 250_000), 0);
        assert_eq!(dim_bar_value(125_000, 250_000), 500);
        assert_eq!(dim_bar_value(250_000, 250_000), 1000);
        assert_eq!(
            dim_bar_value(300_000, 250_000),
            DIM_BAR_MAX,
            "an over-capacity store clamps to the top"
        );
        assert_eq!(dim_bar_value(100, 0), 0, "no capacity, no bar");
        assert_eq!(dim_bar_value(-5, 250_000), 0);
        assert_eq!(
            dim_bar_value(125_000, 500_000),
            250,
            "a network's sums: 125,000 of 500,000 is a quarter"
        );
    }

    #[test]
    fn the_dim_bar_height_is_the_filled_pixels_of_its_frame() {
        assert_eq!(dim_bar_height(0, 54), 0);
        assert_eq!(dim_bar_height(500, 54), 27);
        assert_eq!(dim_bar_height(1000, 54), 54);
        assert_eq!(dim_bar_height(1001, 54), 54, "clamped to the frame");
        assert_eq!(dim_bar_height(-1, 54), 0);
        assert_eq!(dim_bar_height(500, 0), 0);
    }

    #[test]
    fn the_dim_stats_slot_is_kfe_clamped_to_the_short() {
        assert_eq!(DIM_STATS_SCALE, 1000);
        assert_eq!(dim_stats_slot(0), 0);
        assert_eq!(dim_stats_slot(5_000), 5);
        assert_eq!(dim_stats_slot(9_999), 9, "truncated, as the display's kFE");
        assert_eq!(dim_stats_slot(-5), 0);
        assert_eq!(
            dim_stats_slot(i64::MAX),
            i32::from(i16::MAX),
            "the wire's data slot is a short"
        );
    }

    #[test]
    fn a_dim_gui_button_hit_tests_the_artefact_rectangles() {
        for button in DimGuiButton::ALL {
            let [x, y, w, h] = button.rect();
            assert_eq!(
                DimGuiButton::at([x + w / 2.0, y + h / 2.0]),
                Some(button),
                "the centre of {button:?} at {x},{y} {w}x{h}"
            );
            assert_eq!(DimGuiButton::from_id(button.id()), Some(button));
        }
        assert_eq!(
            DimGuiButton::at([140.0, 10.0]),
            Some(DimGuiButton::AllNone),
            "the rectangle's top left is inside"
        );
        assert_eq!(
            DimGuiButton::at([172.0, 10.0]),
            None,
            "its right edge is outside"
        );
        assert_eq!(DimGuiButton::at([0.0, 0.0]), None);
        assert_eq!(
            DimGuiButton::at([139.0, 10.0]),
            None,
            "between the stats and the none buttons"
        );
        assert_eq!(
            DimGuiButton::at([100.0, 26.0]),
            None,
            "below the stats button, above the input one's column"
        );
        assert_eq!(DimGuiButton::from_id(9), None);
        assert_eq!(
            DimGuiButton::ALL.map(DimGuiButton::rect),
            [
                [140.0, 10.0, 32.0, 15.0],
                [140.0, 27.0, 32.0, 15.0],
                [140.0, 44.0, 32.0, 15.0],
                [100.0, 10.0, 32.0, 15.0],
            ]
        );
        assert_eq!(
            DimGuiButton::ALL.map(DimGuiButton::label),
            ["None", "In", "Out", "Stats"]
        );
    }

    #[test]
    fn the_artefact_all_buttons_set_every_face() {
        for (mode, name) in [
            (SideMode::None, "none"),
            (SideMode::Input, "input"),
            (SideMode::Output, "output"),
        ] {
            let sides = dim_all_sides(mode);
            for face in 0..6 {
                assert_eq!(sides.get(face).name(), name, "face {face}");
            }
        }
        assert_eq!(dim_all_sides(SideMode::None), Sides::fresh());
    }

    // Slice 18 — the dimensional-cell recipes in a two-package game (jar
    // `data/rftoolspower/recipe/dimensionalcell_simple.json` at 259ebd61…).

    #[test]
    fn the_simple_cell_recipe_centres_on_the_parent_frame() {
        let recipe = dimcell_recipe(DimTier::Simple).expect("the simple recipe is carried");
        assert_eq!(recipe.result_id, "rftoolspower:dimensionalcell_simple");
        assert_eq!(recipe.result_count, 1, "one simple cell per craft");
        assert_eq!(
            recipe.ingredients,
            [
                ("minecraft:redstone_block", 4),
                ("minecraft:diamond", 2),
                ("minecraft:quartz", 2),
                ("rftoolsbase:machine_frame", 1),
            ],
            "RdR/qFq/RdR: 4 redstone blocks, 2 diamonds, 2 quartz, 1 machine frame"
        );
    }

    #[test]
    fn the_normal_cell_recipe_centres_on_the_parent_frame() {
        let recipe = dimcell_recipe(DimTier::Normal).expect("the normal recipe is carried");
        assert_eq!(recipe.result_id, "rftoolspower:dimensionalcell");
        assert_eq!(recipe.result_count, 1);
        assert_eq!(
            recipe.ingredients,
            [
                ("minecraft:redstone_block", 4),
                ("minecraft:diamond", 1),
                ("minecraft:prismarine_shard", 2),
                ("rftoolsbase:machine_frame", 1),
                ("minecraft:emerald", 1),
            ],
            "RdR/PFP/ReR: 4 redstone blocks, 1 diamond, 2 prismarine shards, 1 frame, 1 emerald"
        );
    }

    // Slice 22 — the advanced cell recipe in a two-package game (jar
    // `data/rftoolspower/recipe/dimensionalcell_advanced.json` at 259ebd61…):
    // R*R/*K*/R*R, R = minecraft:redstone_block (4 corners), * =
    // rftoolsbase:infused_diamond (4 edge-mid cells), K =
    // rftoolspower:dimensionalcell (centre) -> dimensionalcell_advanced x1.
    #[test]
    fn the_advanced_cell_recipe_centres_on_the_normal_cell() {
        let recipe = dimcell_recipe(DimTier::Advanced).expect("the advanced recipe is carried");
        assert_eq!(recipe.result_id, "rftoolspower:dimensionalcell_advanced");
        assert_eq!(recipe.result_count, 1, "one advanced cell per craft");
        assert_eq!(
            recipe.ingredients,
            [
                ("minecraft:redstone_block", 4),
                ("rftoolsbase:infused_diamond", 4),
                ("rftoolspower:dimensionalcell", 1),
            ],
            "R*R/*K*/R*R: 4 redstone blocks, 4 infused diamonds, 1 normal cell"
        );
        assert_eq!(dimcell_recipe(DimTier::Creative), None);
    }

    #[test]
    fn a_wrong_centre_crafts_no_advanced_cell() {
        assert!(
            dimcell_recipe_crafts(DimTier::Advanced, "rftoolspower:dimensionalcell"),
            "the advanced cell crafts with the normal cell in the centre"
        );
        assert!(
            !dimcell_recipe_crafts(DimTier::Advanced, "minecraft:stone"),
            "a stone centre is the differential: nothing crafts"
        );
        assert!(
            !dimcell_recipe_crafts(DimTier::Advanced, DIM_CELL_PARENT_FRAME),
            "the parent frame (the simple/normal centre) is not the advanced centre"
        );
    }

    #[test]
    fn a_stone_centre_crafts_no_dimensional_cell() {
        for tier in [DimTier::Simple, DimTier::Normal] {
            assert!(
                dimcell_recipe_crafts(tier, DIM_CELL_PARENT_FRAME),
                "{tier:?} crafts with the parent frame in the centre"
            );
            assert!(
                !dimcell_recipe_crafts(tier, "minecraft:stone"),
                "{tier:?} with a stone centre is the differential: nothing crafts"
            );
        }
    }

    // Slice 19 — the coal generator recipe in a two-package game (jar
    // `data/rftoolspower/recipe/coalgenerator.json` at 259ebd61…).

    #[test]
    fn the_coal_generator_recipe_centres_on_the_parent_frame() {
        let recipe = generator_recipe();
        assert_eq!(recipe.result_id, "rftoolspower:coalgenerator");
        assert_eq!(recipe.result_count, 1, "one generator per craft");
        assert_eq!(
            recipe.ingredients,
            [
                ("#minecraft:coals", 6),
                ("minecraft:redstone_torch", 2),
                ("rftoolsbase:machine_frame", 1),
            ],
            "cTc/cFc/cTc: 6 coals (tag), 2 redstone torches, 1 machine frame"
        );
    }

    #[test]
    fn a_stone_centre_crafts_no_coal_generator() {
        assert!(
            generator_recipe_crafts(GENERATOR_PARENT_FRAME),
            "the generator crafts with the parent frame in the centre"
        );
        assert!(
            !generator_recipe_crafts("minecraft:stone"),
            "a stone centre is the differential: nothing crafts"
        );
    }

    #[test]
    fn the_absent_parent_parts_stay_blocked_per_part() {
        assert_eq!(
            INFUSED_ENDERPEARL_BLOCKER, "rftoolsbase:infused_enderpearl-absent",
            "the carved verdict the endergenic coverage row carries"
        );
        assert_eq!(
            BLAZE_RODS_BLOCKER, "#c:rods/blaze-absent",
            "the carved verdict for the #c:rods/blaze ingredient"
        );
    }

    // Slice 20 — the power monitor recipe in a two-package game (jar
    // `data/rftoolspower/recipe/power_monitor.json` at 259ebd61…).

    #[test]
    fn the_power_monitor_recipe_centres_on_the_parent_base() {
        let recipe = monitor_recipe();
        assert_eq!(recipe.result_id, "rftoolspower:power_monitor");
        assert_eq!(recipe.result_count, 1, "one monitor per craft");
        assert_eq!(
            recipe.ingredients,
            [
                ("minecraft:comparator", 1),
                ("minecraft:redstone", 2),
                ("rftoolsbase:machine_base", 1),
                ("minecraft:redstone_block", 1),
            ],
            "\" P \"/\"rAr\"/\" R \": 1 comparator, 2 redstone, 1 machine base, 1 redstone block"
        );
    }

    #[test]
    fn a_stone_centre_crafts_no_power_monitor() {
        assert!(
            monitor_recipe_crafts(MONITOR_PARENT_BASE),
            "the monitor crafts with the parent base in the centre"
        );
        assert!(
            !monitor_recipe_crafts("minecraft:stone"),
            "a stone centre is phase T's differential: nothing crafts"
        );
    }

    // Slice 21 — the ender monitor recipe in a two-package game (jar
    // `data/rftoolspower/recipe/ender_monitor.json` at 259ebd61…).

    #[test]
    fn the_ender_monitor_recipe_centres_on_the_parent_base() {
        let recipe = ender_monitor_recipe();
        assert_eq!(recipe.result_id, "rftoolspower:ender_monitor");
        assert_eq!(recipe.result_count, 1, "one ender monitor per craft");
        assert_eq!(
            recipe.ingredients,
            [
                ("#c:ender_pearls", 1),
                ("minecraft:redstone", 3),
                ("rftoolsbase:machine_base", 1),
                ("minecraft:redstone_torch", 2),
            ],
            "\" o \"/\"rAr\"/\"TrT\": 1 ender pearl (tag), 3 redstone, 1 machine base, 2 redstone torches"
        );
    }

    #[test]
    fn a_stone_centre_crafts_no_ender_monitor() {
        assert!(
            ender_monitor_recipe_crafts(ENDER_MONITOR_PARENT_BASE),
            "the ender monitor crafts with the parent base in the centre"
        );
        assert!(
            !ender_monitor_recipe_crafts("minecraft:stone"),
            "a stone centre is the differential: nothing crafts"
        );
    }

    // Slice 23 — the cell1 recipe in a two-package game (jar
    // `data/rftoolspower/recipe/cell1.json` at 259ebd61…).

    #[test]
    fn the_cell1_recipe_centres_on_the_parent_frame_with_own_cores() {
        let recipe = cell1_recipe();
        assert_eq!(recipe.result_id, "rftoolspower:cell1");
        assert_eq!(recipe.result_count, 1, "one cell1 per craft");
        assert_eq!(
            recipe.ingredients,
            [
                ("minecraft:redstone", 4),
                ("rftoolspower:power_core1", 4),
                ("rftoolsbase:machine_frame", 1),
            ],
            "\"rKr\"/\"KFK\"/\"rKr\": 4 redstone corners, 4 own power_core1 edge-mid, 1 parent machine frame centre"
        );
    }

    #[test]
    fn a_stone_centre_crafts_no_cell1() {
        assert!(
            cell1_recipe_crafts(CELL1_PARENT_FRAME),
            "cell1 crafts with the parent frame in the centre"
        );
        assert!(
            !cell1_recipe_crafts("minecraft:stone"),
            "a stone centre is phase AC's differential: nothing crafts"
        );
        assert!(
            !cell1_recipe_crafts(CELL1_POWER_CORE),
            "the own core in the centre is not the frame: nothing crafts"
        );
    }

    // Slice 24 — the endergenic recipe in a two-package game (jar
    // `data/rftoolspower/recipe/endergenic.json` at 259ebd61…).

    #[test]
    fn the_endergenic_recipe_centres_on_the_parent_frame_with_infused_pearls() {
        let recipe = endergenic_recipe();
        assert_eq!(recipe.result_id, "rftoolspower:endergenic");
        assert_eq!(recipe.result_count, 1, "one endergenic per craft");
        assert_eq!(
            recipe.ingredients,
            [
                ("minecraft:diamond", 4),
                (ENDERGENIC_PEARL_TAG, 2),
                (ENDERGENIC_INFUSED_PEARL, 2),
                (ENDERGENIC_PARENT_FRAME, 1),
            ],
            "\"dod\"/\"ZFZ\"/\"dod\": 4 diamond corners, 2 ender pearls (tag), 2 infused enderpearls, 1 parent machine frame centre"
        );
        assert_eq!(ENDERGENIC_PEARL_TAG, "#c:ender_pearls");
        assert_eq!(
            INJECTOR_CHEST_TAG_BLOCKER, "#c:chests-absent",
            "the injector stays blocked on the absent c:chests tag (gate)"
        );
    }

    #[test]
    fn a_stone_centre_crafts_no_endergenic() {
        assert!(
            endergenic_recipe_crafts(ENDERGENIC_PARENT_FRAME),
            "the endergenic crafts with the parent frame in the centre"
        );
        assert!(
            !endergenic_recipe_crafts("minecraft:stone"),
            "a stone centre is phase AK's differential: nothing crafts"
        );
        assert!(
            !endergenic_recipe_crafts(ENDERGENIC_INFUSED_PEARL),
            "an infused pearl in the centre is not the frame: nothing crafts"
        );
    }

    // Slice 25 — the power level recipe in a two-package game (jar
    // `data/rftoolspower/recipe/power_level.json` at 259ebd61…).

    #[test]
    fn the_powerlevel_recipe_centres_on_the_parent_base_with_glass_panes() {
        let recipe = powerlevel_recipe();
        assert_eq!(recipe.result_id, "rftoolspower:power_level");
        assert_eq!(recipe.result_count, 1, "one power level per craft");
        assert_eq!(
            recipe.ingredients,
            [
                (POWERLEVEL_GLASS_TAG, 1),
                ("minecraft:redstone", 2),
                (POWERLEVEL_PARENT_BASE, 1),
                ("minecraft:redstone_block", 1),
            ],
            "\" P \"/\"rAr\"/\" R \": 1 glass pane (tag), 2 redstone, 1 parent machine base centre, 1 redstone block"
        );
        assert_eq!(POWERLEVEL_GLASS_TAG, "#c:glass_panes");
    }

    #[test]
    fn a_stone_centre_crafts_no_powerlevel() {
        assert!(
            powerlevel_recipe_crafts(POWERLEVEL_PARENT_BASE),
            "the power level crafts with the parent base in the centre"
        );
        assert!(
            !powerlevel_recipe_crafts("minecraft:stone"),
            "a stone centre is phase AW's differential: nothing crafts"
        );
        assert!(
            !powerlevel_recipe_crafts("minecraft:glass_pane"),
            "a glass pane in the centre is not the base: nothing crafts"
        );
    }

    // Slice 27 — the power core 2 recipe in a two-package game (jar
    // `data/rftoolspower/recipe/power_core2.json` at 259ebd61…).

    #[test]
    fn the_powercore2_recipe_corners_on_the_parent_shard() {
        let recipe = powercore2_recipe();
        assert_eq!(recipe.result_id, "rftoolspower:power_core2");
        assert_eq!(recipe.result_count, 1, "one power core 2 per craft");
        assert_eq!(
            recipe.ingredients,
            [
                (POWERCORE2_SHARD, 4),
                ("minecraft:emerald", 1),
                ("minecraft:redstone", 3),
                ("minecraft:redstone_block", 1),
            ],
            "\"ses\"/\"rRr\"/\"srs\": 4 parent dimensional shards (corners), 1 emerald (top-mid), 3 redstone (mid + bottom-mid), 1 redstone block centre"
        );
    }

    #[test]
    fn a_diamond_corner_crafts_no_powercore2() {
        assert!(
            powercore2_recipe_crafts(POWERCORE2_SHARD),
            "the power core 2 crafts with the parent shard in the corners"
        );
        assert!(
            !powercore2_recipe_crafts("minecraft:diamond"),
            "a diamond corner is the differential: nothing crafts"
        );
        assert!(
            !powercore2_recipe_crafts("minecraft:emerald"),
            "an emerald corner is not the shard: nothing crafts"
        );
    }

    // Slice 28 — the cell2 copy_components recipe (jar
    // `data/rftoolspower/recipe/cell2.json` at 259ebd61…).

    #[test]
    fn the_cell2_recipe_centres_on_a_cell1_with_power_cores() {
        let recipe = cell2_recipe();
        assert_eq!(recipe.result_id, "rftoolspower:cell2");
        assert_eq!(recipe.result_count, 1, "one cell2 per craft");
        assert_eq!(
            recipe.ingredients,
            [
                ("rftoolspower:power_core2", 4),
                ("rftoolspower:cell1", 1),
                ("minecraft:redstone", 4),
            ],
            "\"rKr\"/\"KPK\"/\"rKr\": 4 power cores, 1 centre cell1, 4 redstone corners"
        );
    }

    #[test]
    fn the_cell2_result_copies_the_centre_energy_verbatim() {
        assert_eq!(
            cell2_copied_energy(Some(12345)),
            Some(12345),
            "a seeded centre's energy rides onto the result"
        );
        assert_eq!(
            cell2_copied_energy(Some(0)),
            Some(0),
            "a present zero stays a present zero, distinct from absent"
        );
        assert_eq!(
            cell2_copied_energy(None),
            None,
            "an unseeded centre copies nothing"
        );
    }

    // Slice 29 — the cell3 copy_components recipe (jar
    // `data/rftoolspower/recipe/cell3.json` at 259ebd61…).

    #[test]
    fn the_cell3_recipe_centres_on_a_cell2_with_power_cores() {
        let recipe = cell3_recipe();
        assert_eq!(recipe.result_id, "rftoolspower:cell3");
        assert_eq!(recipe.result_count, 1, "one cell3 per craft");
        assert_eq!(
            recipe.ingredients,
            [
                ("rftoolspower:power_core3", 4),
                ("rftoolspower:cell2", 1),
                ("minecraft:redstone", 4),
            ],
            "\"rKr\"/\"KPK\"/\"rKr\": 4 power core 3s, 1 centre cell2, 4 redstone corners"
        );
    }

    #[test]
    fn the_cell3_result_copies_the_centre_energy_verbatim() {
        assert_eq!(cell3_copied_energy(Some(23_456)), Some(23_456));
        assert_eq!(cell3_copied_energy(Some(0)), Some(0));
        assert_eq!(cell3_copied_energy(None), None);
    }

    // Slice 35 - the coal generator's GUI data (the menu's two data slots and the energy bar).

    #[test]
    fn the_menu_data_carries_the_store_in_short_sized_units() {
        assert_eq!(energy_menu_data(0, 500_000), [0, 15_625]);
        assert_eq!(
            energy_menu_data(250_000, 500_000),
            [7_812, 15_625],
            "the wire's data value is a short, so 250,000 FE rides as 7,812 (249,984)"
        );
        assert_eq!(energy_menu_data(500_000, 500_000), [15_625, 15_625]);
        assert_eq!(
            energy_menu_data(-5, -5),
            [0, 0],
            "a doctored negative clamps to 0"
        );
    }

    #[test]
    fn a_displayed_slot_is_scaled_back_and_clamped() {
        assert_eq!(
            displayed_energy(7_812, 500_000),
            249_984,
            "7,812 x 32: a short slot shows 31 FE granularity"
        );
        assert_eq!(displayed_energy(0, 500_000), 0);
        assert_eq!(displayed_energy(15_625, 500_000), 500_000);
        assert_eq!(
            displayed_energy(99_999, 500_000),
            500_000,
            "a doctored slot never displays past the buffer"
        );
        assert_eq!(displayed_energy(-3, 500_000), 0);
    }

    #[test]
    fn the_energy_bar_fills_from_the_bottom() {
        assert_eq!(energy_bar_height(0, 500_000, 54), 0, "empty, dark");
        assert_eq!(energy_bar_height(250_000, 500_000, 54), 27, "half full");
        assert_eq!(energy_bar_height(500_000, 500_000, 54), 54, "full");
        assert_eq!(
            energy_bar_height(249_984, 500_000, 54),
            26,
            "truncated, as the bar's integer arithmetic is"
        );
        assert_eq!(energy_bar_height(100, 0, 54), 0, "no capacity, no bar");
        assert_eq!(energy_bar_height(100, 500_000, 0), 0, "no height, no bar");
        assert_eq!(
            energy_bar_height(999_999, 500_000, 54),
            54,
            "clamped to the bar"
        );
    }
}
