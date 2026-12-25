//! The coal generator's glue: its Part, the block's container and buffer declarations, the saved
//! state, the tick, the `lit` mirror, the click, the drop and the `/rftoolspower info` command.
//!
//! Every rule lives in [`crate::runtime`]; this file reads the game, calls it and writes the result
//! back. Its tests pin what it *declares* (one insert-only fuel slot, a store that gives out 2,000
//! FE a tick and takes nothing in), that the state written to the saved compound reads back, and the
//! exact line `/rftoolspower info` prints.
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::{Arc, LazyLock, Mutex};

use mod_api::{
    self, BlockClick, BlockDropsEvent, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, BlockSide, BlockSignalEvent,
    BlockState, BreakBlockEvent, ClientHost, Command, CommandArgumentValue, Component, ComponentId,
    Compound, CraftingGrid, CraftingRecipeCodec, CraftingRecipeKind, Direction, DrawContext,
    ENERGY, EnergyHandler, Flow, Host, HostSide, HostTransaction, Identifier, InteractionResult,
    IsSignalSourceEvent, ItemComponentHandler, ItemDrop, ItemKey, ItemPart, ItemPlace,
    ItemResource, ItemStack, LevelHost, LevelRef, LevelSide, LevelTickPostEvent, MenuButtonEvent,
    MenuContainer, MenuPart, MenuSlotRulesEvent, ModContainer, ModEnergyBuffer, NeighbourUpdate,
    OnBlockPlacedByEvent, PlacementContext, PlacementSource, Registrar, RegistrationContext,
    RightClickBlockEvent, RunModCommandEvent, Screen, ScreenClickEvent, ScreenDrawEvent,
    ScreenEvent, ServerHost, StateForPlacementEvent, Tag, Text, Transaction, UseItemOnEvent,
    UseWithoutItemEvent,
};

use crate::runtime::{
    AGITATOR_CAPACITY, AGITATOR_COLUMNS, AGITATOR_INSERT_PER_TICK, AGITATOR_OUTPUTS,
    AGITATOR_SLOTS, AGITATOR_USE_PER_TICK, Agitator, AgitatorGuiButton, BAND_MAX, BLAZING_CAPACITY,
    BLAZING_SLOTS, Band, Blazing, BlazingGuiButton, BlazingSlot, CAPACITY, Catalyst, Cell,
    DIM_BAR_MAX, DimCardRoute, DimCell, DimCellPayload, DimGuiButton, DimTier, ENDERGENIC_CAPACITY,
    EXTRACT_PER_TICK, EnderMonitor, Endergenic, FIRST_POWER_OBSERVE_TICKS, Fuel, Generator,
    GeneratorGuiButton, HOLDING, IDLE, INFUSER_CAPACITY, INFUSER_CATALYST, INFUSER_COUNTER_START,
    INFUSER_INPUT, INFUSER_INSERT_PER_TICK, INFUSER_OUTPUT, INFUSER_SLOTS, INJECTOR_SLOTS, Infuser,
    Loss, MAX_DISTANCE, MAX_INFUSE, MENU_SCALE, MONITOR_SCREEN, MONITOR_SIGNAL, MONITOR_TRACKS,
    Monitor, MonitorMode, NETWORK_MAX, OBSERVE_TICKS, PEARL, PowerLevel, Pulse, ROD_START_STEPS,
    RedstoneMode, Rod, RodSlot, SideMode, Sides, Tier, agitator_locks, agitator_menu_data,
    agitator_press, agitator_redstone, as_capability, band_at, band_button, band_button_value,
    blazing_menu_data, blazing_press, blazing_rates, blazing_redstone,
    capacity as network_capacity, charge_step, clamp_agitator, clamp_blazing, clamp_endergenic,
    clamp_energy, clamp_infuser, clamped_energy, dim_all_sides, dim_bar_height, dim_bar_value,
    dim_capacity, dim_card_network, dim_card_route, dim_charge_step, dim_drop_payload, dim_extract,
    dim_receive, dim_restore_payload, dim_stats_slot, dim_stored, displayed_energy,
    energy_bar_height, generator_menu_data, generator_press, generator_redstone,
    generator_rf_per_tick, infused_factor, infuser_menu_data, injector_slot_accepts, network_valid,
    pearl_lost, receive as network_receive, restored, rf_per_tick, rising_edge, send_amount,
    stored as network_stored, take as network_take,
};

/// The coal generator's redstone widget rectangle (`coalgenerator.gui`'s
/// `imagechoicelabel('redstone') { hint(154,46,16,16) }`).
const GENERATOR_REDSTONE: [f32; 4] = [154.0, 46.0, 16.0, 16.0];

/// The generator block; the block entity type carries its own path.
pub(crate) const GENERATOR: &str = "rftoolspower:coalgenerator";
/// The block entity type's path: a type whose id equals its block's id makes the host skip the
/// block entity it should create, so the type is named apart from the block (`actuallyadditions`
/// measured this at the pin).
const GENERATOR_TYPE: &str = "coalgenerator_block_entity";
/// That type's registry id, which `minecraft:block_entity_data` tags its payload with
/// (`TypedEntityData.loadInto` only loads data whose `id` names the block entity it is placed as).
const GENERATOR_TYPE_ID: &str = "rftoolspower:coalgenerator_block_entity";
/// The fuel slot (`CoalGeneratorTileEntity.SLOT_COALINPUT`).
const FUEL_SLOT: usize = 0;
/// The charge slot (`CoalGeneratorTileEntity.SLOT_CHARGEITEM`): an energy item is charged here,
/// 1,000 FE a tick, out of the generator's store (upstream's `handleChargingItem`).
const CHARGE_SLOT: usize = 1;
/// The infusion carrier slot (gap 3). Upstream's infusion level is McJtyLib's `ITEM_INFUSABLE`
/// component on the machine item, not a container slot; this port carries the same int on an
/// existing carried item in a third slot so the factor is reachable without the upgrade family.
const UPGRADE_SLOT: usize = 2;
/// Three slots: fuel, the charge item and the infusion carrier.
const SLOTS: usize = 3;
/// The generator's menu type (`data/rftoolspower/horizon/menu/coal_generator_menu.json`): three
/// container slots and two data slots carrying the energy bar's numbers.
pub(crate) const GENERATOR_MENU: &str = "rftoolspower:coal_generator_menu";
/// The endergenic's infusion carrier slot. Upstream's endergenic container is `empty(...)` — the
/// factor is McJtyLib's `ITEM_INFUSABLE` implicit component on the block's item, applied at
/// placement — so this port carries the same int on an existing item in this one slot. The
/// generator has no other slots, so it is slot 0 here.
const ENDERGENIC_INFUSE_SLOT: usize = 0;
/// The endergenic's single carrier slot.
const ENDERGENIC_SLOTS: usize = 1;
/// The block's `lit` property, which the `minecraft:furnace` template already declares.
const KEY_LIT: &str = "lit";
/// The saved store, under the key the energy capability reads (`ModEnergyBuffer`'s amount).
const KEY_ENERGY: &str = "energy";
/// Ticks of burn left (upstream's `CoalGeneratorData.burning`).
const KEY_BURN: &str = "burn";
/// The burn bar's denominator; not upstream's saved state, but the readout needs it.
const KEY_BURN_MAX: &str = "burn_max";
/// The component's int field, McJtyLib's `ItemInfusable.infused()`.
const KEY_INFUSED: &str = "infused";
/// The block-NBT key, McJtyLib's `DefaultInfusable.save(tag, "infusable")`.
const KEY_INFUSABLE_SAVED: &str = "infusable";
/// The saved redstone mode, McJtyLib's `BaseBEData.rsMode` field.
const KEY_RS_MODE: &str = "rs_mode";
/// This port's own int component, the analogue of McJtyLib's `ITEM_INFUSABLE`: the int 0…256 whose
/// quotient by `maxInfuse` is the factor both generator rules use.
const INFUSABLE_DATA: &str = "rftoolspower:infusable_data";
/// The vanilla component that carries a block entity's saved data on its item
/// (`BlockEntity.applyComponentsFromItemStack`).
const BLOCK_ENTITY_DATA: &str = "minecraft:block_entity_data";
/// The level `/rftoolspower info` is registered at: 2, the game master level, because it names
/// another player's machine and its contents from anywhere in the level.
const OPERATOR_LEVEL: u8 = 2;
/// What a read where no generator stands answers.
const NO_GENERATOR: &str = "No RFTools Power coal generator there.";
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// The power monitor (`MonitorModule.POWER_MONITOR`).
pub(crate) const MONITOR: &str = "rftoolspower:power_monitor";
/// The monitor's block entity type, named apart from its block for the reason
/// [`GENERATOR_TYPE`] is (`actuallyadditions` measured the host skipping a same-id entity).
const MONITOR_TYPE: &str = "power_monitor_block_entity";
/// That type's registry id, which the monitor item's `block_entity_data` names.
const MONITOR_TYPE_ID: &str = "rftoolspower:power_monitor_block_entity";
/// The monitor's `level` state: upstream's `IntegerProperty.create("level", 0, 5)`.
const KEY_LEVEL: &str = "level";
/// The monitor's alarm band and flag (upstream's `PowerMonitorData` plus its `inAlarm` field).
const KEY_MINIMUM: &str = "minimum";
const KEY_MAXIMUM: &str = "maximum";
const KEY_ALARM: &str = "alarm";
/// The 20-tick observation counter (upstream's `counter` field, kept saved here because the tick
/// reply discards payload edits that are not reported as changed).
const KEY_COUNTER: &str = "counter";
/// The monitor's read side (upstream's `LogicSupport.getFacing(state).getInputSide()`).
const KEY_FACING: &str = "facing";
/// What a read where no monitor stands answers.
const NO_MONITOR: &str = "No RFTools Power power monitor there.";
/// The strongest signal a monitor's alarm gives.
const ALARM_SIGNAL: i32 = 15;

/// The power level display (`MonitorModule.POWER_LEVEL`). Its block entity type is named apart
/// from its block for the reason [`GENERATOR_TYPE`] is.
pub(crate) const POWER_LEVEL: &str = "rftoolspower:power_level";
const POWER_LEVEL_TYPE: &str = "power_level_block_entity";
/// The ratio the display mirrors into its `power` state (upstream's tile-entity field).
const KEY_POWER: &str = "power";
/// What a read where no power level stands answers.
const NO_POWER_LEVEL: &str = "No RFTools Power power level there.";

// The powercell (`PowerCellModule.CELL1`/`CELL2`). Its block entity type is named apart from its
// block for the reason [`GENERATOR_TYPE`] is; the type id is what a broken cell's payload names.
/// `rftoolspower:cell1`, the tier-1 cell (500,000 FE, 250 a side a tick).
pub(crate) const CELL1: &str = "rftoolspower:cell1";
const CELL1_TYPE: &str = "cell1_block_entity";
const CELL1_TYPE_ID: &str = "rftoolspower:cell1_block_entity";
/// `rftoolspower:cell2`, the tier-2 cell (4,000,000 FE, 1,000 a side a tick).
pub(crate) const CELL2: &str = "rftoolspower:cell2";
const CELL2_TYPE: &str = "cell2_block_entity";
const CELL2_TYPE_ID: &str = "rftoolspower:cell2_block_entity";
/// `rftoolspower:cell3`, the tier-3 cell (20,000,000 FE, 4,000 a side a tick).
pub(crate) const CELL3: &str = "rftoolspower:cell3";
const CELL3_TYPE: &str = "cell3_block_entity";
const CELL3_TYPE_ID: &str = "rftoolspower:cell3_block_entity";
/// The six face modes, saved as upstream's own six-digit string (`saveClientDataToNBT`).
const KEY_MODE: &str = "mode";
/// What a read where no cell stands answers.
const NO_CELL: &str = "No RFTools Power power cell there.";

// ---------------------------------------------------------------------------
// What the mod declares for its block
// ---------------------------------------------------------------------------

/// The generators whose charge slot ticked this tick, per level, drained at the level tick's end.
/// A block entity is out of the world during its own tick, so its item capability answers nothing
/// there; the charge runs where every block entity is back in the world (`powah`'s queue pattern).
#[derive(Default)]
pub(crate) struct ChargeQueue {
    pending: HashMap<LevelRef, BTreeSet<[i32; 3]>>,
}

impl ChargeQueue {
    /// Queue a generator's position for the level its tick ran in.
    fn push(&mut self, level: LevelRef, pos: [i32; 3]) {
        self.pending.entry(level).or_default().insert(pos);
    }

    /// Everything queued for `level`, in position order (empty afterwards).
    fn take(&mut self, level: LevelRef) -> BTreeSet<[i32; 3]> {
        self.pending.remove(&level).unwrap_or_default()
    }
}

/// Declare the generator: its block entity type and Part, its two slots and its store
/// (upstream's `EntityBlock.newBlockEntity`, the items capability and the energy capability).
pub(crate) fn declare(
    r: &mut dyn Registrar,
    context: &RegistrationContext,
    queue: Arc<Mutex<ChargeQueue>>,
) {
    // The type is declared first, then every per-block capability, then the Part: that is the
    // order the pin's registrar expects (the block's declaration is what a container or a buffer
    // hangs off).
    let kind = r
        .block_entity_type(GENERATOR_TYPE)
        .blocks(&["coalgenerator"])
        .build();
    let block = r.block_key(GENERATOR);
    r.block_container(&block, generator_container());
    // A generator is a Java block entity, not a `Container`: upstream keeps its
    // slots in the item (the loot's `item_inventory`) instead of scattering
    // them. Without this the engine spills the container on break
    // (`Containers.dropContents`) beside the payload that carries it (slice 34,
    // measured: the charge cell dropped as its own item while the broken
    // generator's item carried it too).
    r.block_container_keeps_contents(&block);
    r.block_energy(&block, generator_battery());
    // A broken generator's item carries its store (`block_drops`) and clamps it back when placed
    // again (this Part on the block item).
    let item = r.item_key(GENERATOR);
    r.item_part(item, GeneratorItemPart);
    // `block_entity_part` attaches the Part to the type's blocks as well, so registering it with
    // `block_part` first would attach it twice and the game refuses a duplicate.
    if let Err(error) = r.block_entity_part(
        &kind,
        GeneratorPart {
            queue: Arc::clone(&queue),
        },
    ) {
        context.refuse(&format!(
            "rftoolspower: the coal generator part was refused: {error}"
        ));
    }
    // The menu Part: the screen's slot rules for the three container slots.
    r.menu_part(GENERATOR_MENU, GeneratorMenuPart);

    // The monitor: a block entity type, a Part and its item's Part. It has no energy buffer -
    // it reads the block it faces, it is not a battery - and its one-slot menu exists only to
    // carry the GUI (the pin's menu format has no zero-slot menu).
    let kind = r
        .block_entity_type(MONITOR_TYPE)
        .blocks(&["power_monitor"])
        .build();
    let block = r.block_key(MONITOR);
    r.block_container(&block, monitor_container());
    let item = r.item_key(MONITOR);
    r.item_part(item, MonitorItemPart);
    if let Err(error) = r.block_entity_part(&kind, MonitorPart) {
        context.refuse(&format!(
            "rftoolspower: the power monitor part was refused: {error}"
        ));
    }
    r.menu_part(POWER_MONITOR_MENU, MonitorMenuPart);

    // The power level: a type and a Part. Like the monitor it has no container and no buffer —
    // it reads the block it faces and mirrors the ratio into its redstone output. It carries no
    // item data (upstream keeps no component on the block's item).
    let kind = r
        .block_entity_type(POWER_LEVEL_TYPE)
        .blocks(&["power_level"])
        .build();
    if let Err(error) = r.block_entity_part(&kind, PowerLevelPart) {
        context.refuse(&format!(
            "rftoolspower: the power level part was refused: {error}"
        ));
    }

    // The powercells: tier 1 and tier 2 (`cell1`/`cell2`). Each has its own block entity type and
    // its own energy capability — the faces' modes and the shared network are not the game's
    // plain buffer, so the handler is this port's.
    declare_cell(r, context, CELL1_TYPE, "cell1", CELL1, Tier::One);
    declare_cell(r, context, CELL2_TYPE, "cell2", CELL2, Tier::Two);
    declare_cell(r, context, CELL3_TYPE, "cell3", CELL3, Tier::Three);
    // The cell2 recipe is the jar's `copy_components` wrapper: a registered
    // crafting kind (slice 28) whose assemble copies the centre cell1's
    // stored-energy payload onto the cell2 result, retagged to the cell2
    // block entity type so placing it restores the copied store.
    let cell2_result = r.item_key(CELL2);
    let cell1_centre = r.item_key(CELL1);
    let power_core2 = r.item_key("rftoolspower:power_core2");
    let cell3_result = r.item_key(CELL3);
    let cell2_centre = r.item_key(CELL2);
    let power_core3 = r.item_key("rftoolspower:power_core3");
    let redstone = r.item_key("minecraft:redstone");
    r.register_crafting_recipe_serializer(
        "copy_components",
        CopyComponentsKind {
            result2: cell2_result,
            centre2: cell1_centre,
            core2: power_core2,
            result3: cell3_result,
            centre3: cell2_centre,
            core3: power_core3,
            redstone,
        },
    );

    // The dimensional cell: one block entity type for all four tiers, each with the pool's own
    // energy capability and a card slot. The link comes from the card's typed component.
    let kind = r
        .block_entity_type(DIM_TYPE)
        .blocks(&[
            "dimensionalcell",
            "dimensionalcell_simple",
            "dimensionalcell_advanced",
            "dimensionalcell_creative",
        ])
        .build();
    for block in [DIM_CELL, DIM_SIMPLE, DIM_ADVANCED, DIM_CREATIVE] {
        declare_dim_cell(r, block);
    }
    if let Err(error) = r.block_entity_part(
        &kind,
        DimCellPart {
            queue: Arc::clone(&queue),
        },
    ) {
        context.refuse(&format!(
            "rftoolspower: the dimensional cell part was refused: {error}"
        ));
    }
    // The cell's menu Part: the three GUI slots' admission rules (upstream's itemValid).
    r.menu_part(DIM_MENU, DimMenuPart);

    // The endergenic generator: a type, the buffer the monitor reads (5,000,000 FE, nothing in or
    // out through the capability — it pushes on its own tick), its Part and its item's Part.
    let kind = r
        .block_entity_type(ENDERGENIC_TYPE)
        .blocks(&["endergenic"])
        .build();
    let block = r.block_key(ENDERGENIC);
    r.block_container(&block, endergenic_container());
    r.block_energy(&block, endergenic_battery());
    let item = r.item_key(ENDERGENIC);
    r.item_part(item, EndergenicItemPart);
    // The menu Part: the carrier slot's admission rule for the screen.
    r.menu_part(ENDERGENIC_MENU, EndergenicMenuPart);
    if let Err(error) = r.block_entity_part(&kind, EndergenicPart) {
        context.refuse(&format!(
            "rftoolspower: the endergenic generator part was refused: {error}"
        ));
    }

    // The pearl injector: a type, its eighteen pearl slots, its Part and its item's Part (the
    // placed item's saved pearls are not carried — recorded in notes.md).
    let kind = r
        .block_entity_type(INJECTOR_TYPE)
        .blocks(&["pearl_injector"])
        .build();
    let block = r.block_key(INJECTOR);
    r.block_container(&block, injector_container());
    if let Err(error) = r.block_entity_part(&kind, InjectorPart) {
        context.refuse(&format!(
            "rftoolspower: the pearl injector part was refused: {error}"
        ));
    }
    // The menu Part: the eighteen pearl slots' admission rule for the screen.
    r.menu_part(INJECTOR_MENU, InjectorMenuPart);

    // The ender monitor: a type and a Part. It has no container and no buffer — it watches one
    // event mode of the generator it is mounted on and gives 15 for the one tick it fires.
    let kind = r
        .block_entity_type(ENDER_MONITOR_TYPE)
        .blocks(&["ender_monitor"])
        .build();
    if let Err(error) = r.block_entity_part(&kind, EnderMonitorPart) {
        context.refuse(&format!(
            "rftoolspower: the ender monitor part was refused: {error}"
        ));
    }

    // The blazing generator: a type, its four rod slots, its 1,000,000 FE buffer and its Part.
    // Its item carries nothing (upstream's loot copies only the infusable factor, which this port
    // does not carry), so there is no ItemPart. The rod is a pure item of its own.
    let kind = r
        .block_entity_type(BLAZING_TYPE)
        .blocks(&["blazing_generator"])
        .build();
    let block = r.block_key(BLAZING);
    r.block_container(&block, blazing_container());
    r.block_energy(&block, blazing_battery());
    let item = r.item_key(BLAZING);
    r.item_part(item, BlazingItemPart);
    if let Err(error) = r.block_entity_part(&kind, BlazingPart) {
        context.refuse(&format!(
            "rftoolspower: the blazing generator part was refused: {error}"
        ));
    }
    // The menu Part: the four rod slots' admission rule for the screen.
    r.menu_part(BLAZING_MENU, BlazingMenuPart);

    // The blazing agitator: a type, its eighteen slots (nine in, nine out), its 50,000 FE buffer
    // and its Part. Its item carries the store and the locks through `block_entity_data`.
    let kind = r
        .block_entity_type(AGITATOR_TYPE)
        .blocks(&["blazing_agitator"])
        .build();
    let block = r.block_key(AGITATOR);
    r.block_container(&block, agitator_container());
    r.block_energy(&block, agitator_battery());
    let item = r.item_key(AGITATOR);
    r.item_part(item, AgitatorItemPart);
    r.menu_part(AGITATOR_MENU, AgitatorMenuPart);
    if let Err(error) = r.block_entity_part(&kind, AgitatorPart) {
        context.refuse(&format!(
            "rftoolspower: the blazing agitator part was refused: {error}"
        ));
    }

    // The blazing infuser: a type, its three slots (rod in, rod out, catalyst), its 50,000 FE
    // buffer and its Part. Its item carries the store through `block_entity_data`.
    let kind = r
        .block_entity_type(INFUSER_TYPE)
        .blocks(&["blazing_infuser"])
        .build();
    let block = r.block_key(INFUSER);
    r.block_container(&block, infuser_container());
    r.block_energy(&block, infuser_battery());
    let item = r.item_key(INFUSER);
    r.item_part(item, InfuserItemPart);
    // The menu Part: the rod input, the take-only output and the catalyst predicate.
    r.menu_part(INFUSER_MENU, InfuserMenuPart);
    if let Err(error) = r.block_entity_part(&kind, InfuserPart) {
        context.refuse(&format!(
            "rftoolspower: the blazing infuser part was refused: {error}"
        ));
    }
}

/// Declare one powercell: its block entity type, its energy capability and its Part.
/// The registered `rftoolspower:copy_components` kind (slice 28, generalised
/// to cell3 in slice 29): the jar's McJtyLib wrapper around the cells'
/// shaped recipes. `matches` is the inner `"rKr"/"KPK"/"rKr"` pattern by
/// item id for the tier the decoded value carries (its result id);
/// `assemble` copies the centre stack's component patch onto the result,
/// retagged to the result tier's block entity type
/// (`cell_result_patch`), so a seeded centre's stored energy rides to the
/// result and an unseeded centre yields a plain cell. The decoded value
/// is the recipe object with `type` removed, as the pin hands it to
/// `decode`.
struct CopyComponentsKind {
    result2: ItemKey,
    centre2: ItemKey,
    core2: ItemKey,
    result3: ItemKey,
    centre3: ItemKey,
    core3: ItemKey,
    redstone: ItemKey,
}

impl CopyComponentsKind {
    /// The tier a decoded value carries: its inner recipe's result id
    /// (`cell2` → tier 2 centred on a cell1, `cell3` → tier 3 centred on
    /// a cell2). One serializer name serves both recipes, so the tier
    /// rides in the decoded value, never in a second registration.
    fn tier_of(value: &str) -> Option<Tier> {
        let parsed: mod_api::serde_json::Value = mod_api::serde_json::from_str(value).ok()?;
        match parsed
            .get("recipe")
            .and_then(|recipe| recipe.get("result"))
            .and_then(|result| result.get("id"))
            .and_then(mod_api::serde_json::Value::as_str)
        {
            Some(CELL2) => Some(Tier::Two),
            Some(CELL3) => Some(Tier::Three),
            _ => None,
        }
    }

    /// `(result, centre, core)` item keys for a tier.
    fn keys(&self, tier: Tier) -> (ItemKey, ItemKey, ItemKey) {
        match tier {
            Tier::Two => (self.result2, self.centre2, self.core2),
            Tier::Three => (self.result3, self.centre3, self.core3),
            Tier::One => (self.result2, self.centre2, self.core2),
        }
    }
}

impl CraftingRecipeKind for CopyComponentsKind {
    type Value = String;

    fn codec(&self) -> Option<CraftingRecipeCodec<Self::Value>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, json: &str) -> Result<Self::Value, String> {
        let value: mod_api::serde_json::Value =
            mod_api::serde_json::from_str(json).map_err(|error| error.to_string())?;
        let result = value
            .get("recipe")
            .and_then(|recipe| recipe.get("result"))
            .and_then(|result| result.get("id"))
            .and_then(mod_api::serde_json::Value::as_str);
        if result == Some(CELL2) || result == Some(CELL3) {
            Ok(json.to_string())
        } else {
            Err(format!(
                "copy_components recipes craft {CELL2} or {CELL3}, not {result:?}"
            ))
        }
    }

    fn write(&self, value: &Self::Value) -> Result<String, String> {
        let mut object: mod_api::serde_json::Value =
            mod_api::serde_json::from_str(value).map_err(|error| error.to_string())?;
        if let Some(map) = object.as_object_mut() {
            map.insert(
                "type".into(),
                mod_api::serde_json::Value::String("rftoolspower:copy_components".into()),
            );
        }
        Ok(object.to_string())
    }

    fn matches(&self, value: &Self::Value, grid: CraftingGrid) -> bool {
        if grid.width != 3 || grid.height != 3 || grid.cells.len() != 9 {
            return false;
        }
        let Some(tier) = Self::tier_of(value) else {
            return false;
        };
        let (_, centre, core) = self.keys(tier);
        let expected = [
            self.redstone,
            core,
            self.redstone,
            core,
            centre,
            core,
            self.redstone,
            core,
            self.redstone,
        ];
        grid.cells
            .iter()
            .zip(expected)
            .all(|(cell, item)| cell.as_ref().is_some_and(|stack| stack.item() == item))
    }

    fn assemble(&self, value: &Self::Value, grid: CraftingGrid) -> Option<ItemStack> {
        let tier = Self::tier_of(value)?;
        let (result_key, _, _) = self.keys(tier);
        let centre = grid.cells.get(4)?.as_ref()?;
        let mut result = ItemStack::of(result_key);
        if let Some(patch) = centre.components() {
            let copied = match tier {
                Tier::Two => cell2_result_patch(patch.as_nbt()),
                _ => cell_result_patch(patch.as_nbt(), cell_type_id(tier)),
            };
            if Tag::Compound(copied.clone())
                .get(BLOCK_ENTITY_DATA)
                .is_some()
            {
                result.set_components(copied).ok()?;
            }
        }
        Some(result)
    }
}

fn declare_cell(
    r: &mut dyn Registrar,
    context: &RegistrationContext,
    type_name: &str,
    block_path: &str,
    block_id: &str,
    tier: Tier,
) {
    let kind = r.block_entity_type(type_name).blocks(&[block_path]).build();
    let block = r.block_key(block_id);
    // `PowerCellTileEntity.SidedHandler`: the amount and capacity are the *network's*, and only a
    // face whose mode is INPUT takes anything in. Asked with no side (upstream's NullHandler) it
    // still reads, and takes nothing.
    r.block_capability(&ENERGY, &block, |_host, side, _state, entity| {
        if entity.is_some() {
            Some(Box::new(CellEnergy { at: side }) as Box<dyn EnergyHandler>)
        } else {
            None
        }
    });
    let item = r.item_key(block_id);
    r.item_part(item, CellItemPart);
    // Upstream's cell item carries `mcjtylib:item_energy`; this port answers it from the same
    // `block_entity_data` store the placed block reads, so a cell charged in the generator's slot
    // is a real energy item (and the charge slot has something to charge).
    r.item_capability(&mod_api::ITEM_ENERGY, block_id, move |_, place| {
        Some(Box::new(CellItemEnergy {
            place: place.clone(),
            tier,
        }) as Box<dyn EnergyHandler>)
    });
    if let Err(error) = r.block_entity_part(&kind, CellPart { tier }) {
        context.refuse(&format!(
            "rftoolspower: the {block_path} part was refused: {error}"
        ));
    }
}

/// The generator's container: the fuel slot, the charge slot and the infusion carrier, all
/// reachable from every face. The fuel and infusion slots are insert-only (upstream `.in()`);
/// only the charge slot can be taken back (upstream `.in().out()`). The infusion level lives on
/// the carrier's own component, so removing it would remove the upgrade — upstream's implicit
/// component is likewise a property of the machine, not a loose item.
pub(crate) fn generator_container() -> ModContainer {
    ModContainer {
        slots: SLOTS,
        faces: std::array::from_fn(|_| vec![FUEL_SLOT, CHARGE_SLOT, UPGRADE_SLOT]),
        inputs: vec![FUEL_SLOT, CHARGE_SLOT, UPGRADE_SLOT],
        outputs: vec![CHARGE_SLOT],
        menu: Some(GENERATOR_MENU.to_owned()),
    }
}

/// The generator's buffer: upstream's `GenericEnergyStorage(this, false, 500000, 0)` — it stores,
/// takes no FE in (it is the producer), and gives [`EXTRACT_PER_TICK`] an extract.
pub(crate) fn generator_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: CAPACITY,
        max_insert: 0,
        max_extract: EXTRACT_PER_TICK,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
    }
}

// ---------------------------------------------------------------------------
// The saved state
// ---------------------------------------------------------------------------

/// A saved int, 0 when absent or of another type.
fn int(saved: &Tag, key: &str) -> i32 {
    match saved.get(key) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

/// A saved int, `default` when absent or of another type.
fn int_or(saved: &Tag, key: &str, default: i32) -> i32 {
    match saved.get(key) {
        Some(Tag::Int(value)) => *value,
        _ => default,
    }
}

/// Write one int into a saved compound, as the energy capability and the tick read it.
fn set_int(saved: &mut Tag, key: &str, value: i32) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::Int(value));
    }
}

/// The generator a saved compound holds, clamped (`read` of `energy`/`burn`/`burn_max`).
pub(crate) fn read_generator(saved: &Tag) -> Generator {
    restored(
        int(saved, KEY_ENERGY),
        int(saved, KEY_BURN),
        int(saved, KEY_BURN_MAX),
    )
}

/// Write the generator back into a saved compound.
pub(crate) fn write_generator(saved: &mut Tag, state: &Generator) {
    set_int(saved, KEY_ENERGY, state.energy);
    set_int(saved, KEY_BURN, state.burn as i32);
    set_int(saved, KEY_BURN_MAX, state.burn_max as i32);
}

/// The generator's redstone mode from its saved compound (McJtyLib's `BaseBEData.rsMode`; an
/// absent or doctored name is the `Ignored` default, which is also a fresh machine's).
pub(crate) fn read_redstone_mode(saved: &Tag) -> RedstoneMode {
    match saved.get(KEY_RS_MODE) {
        Some(Tag::String(text)) => {
            RedstoneMode::parse_saved(&text.to_string_lossy()).unwrap_or_default()
        }
        _ => RedstoneMode::default(),
    }
}

/// Write the redstone mode into a saved compound as upstream's serialised name.
fn write_redstone_mode(saved: &mut Tag, mode: RedstoneMode) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(KEY_RS_MODE.into(), Tag::String(mode.saved().into()));
    }
}

/// A saved flag, false when absent or of another type (vanilla's NBT boolean is a byte).
fn flag(saved: &Tag, key: &str) -> bool {
    match saved.get(key) {
        Some(Tag::Byte(value)) => *value != 0,
        _ => false,
    }
}

/// Write one boolean into a saved compound as vanilla's byte.
fn set_flag(saved: &mut Tag, key: &str, value: bool) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::Byte(i8::from(value)));
    }
}

/// The monitor a saved compound holds, with every value clamped (`Monitor::restored`).
pub(crate) fn read_monitor(saved: &Tag) -> Monitor {
    let counter = match saved.get(KEY_COUNTER) {
        Some(Tag::Int(value)) => u32::try_from(*value).unwrap_or(0),
        // A fresh block entity observes 20 ticks after placement, as upstream's field does.
        _ => OBSERVE_TICKS,
    };
    Monitor::restored(
        int(saved, KEY_LEVEL),
        int(saved, KEY_MINIMUM),
        int(saved, KEY_MAXIMUM),
        flag(saved, KEY_ALARM),
        counter,
    )
}

/// Write the monitor back into a saved compound.
pub(crate) fn write_monitor(saved: &mut Tag, state: &Monitor) {
    set_int(saved, KEY_LEVEL, state.level);
    set_int(saved, KEY_MINIMUM, state.minimum);
    set_int(saved, KEY_MAXIMUM, state.maximum);
    set_flag(saved, KEY_ALARM, state.alarm);
    set_int(saved, KEY_COUNTER, state.counter as i32);
}

/// The power level a saved compound holds, with every value clamped (`PowerLevel::restored`).
pub(crate) fn read_power_level(saved: &Tag) -> PowerLevel {
    let counter = match saved.get(KEY_COUNTER) {
        Some(Tag::Int(value)) => u32::try_from(*value).unwrap_or(0),
        // A fresh block entity observes 20 ticks after placement, as upstream's field does.
        _ => FIRST_POWER_OBSERVE_TICKS,
    };
    PowerLevel::restored(int(saved, KEY_POWER), counter)
}

/// Write the power level back into a saved compound.
pub(crate) fn write_power_level(saved: &mut Tag, state: &PowerLevel) {
    set_int(saved, KEY_POWER, state.power);
    set_int(saved, KEY_COUNTER, state.counter as i32);
}

// ---------------------------------------------------------------------------
// The readout `/rftoolspower info` prints
// ---------------------------------------------------------------------------

/// What `/rftoolspower info` prints beside the generator's own saved state: the three slots'
/// contents and the redstone input the mode gates.
pub(crate) struct GeneratorReport<'a> {
    /// The fuel slot's item and count.
    pub fuel: Option<(&'a str, u32)>,
    /// The charge slot's item, count, FE and whether it has an energy handler.
    pub charge: Option<(&'a str, u32, u32, bool)>,
    /// The infusion carrier's item id and infusion level.
    pub carrier: Option<(&'a str, i32)>,
    /// The redstone mode and the signal the generator sees (`getBestNeighborSignal`).
    pub redstone: (RedstoneMode, i32),
    /// The menu's data slots `[energy/32, capacity/32, mode ordinal]` as the screen receives
    /// them (the bar and the redstone widget).
    pub menu: [i32; 3],
}

/// The generator's report line as `/rftoolspower info` prints it, `t` being the world time (the
/// in-game check uses it, and the nonce, to prove a reply is fresh).
pub(crate) fn generator_line(
    pos: [i32; 3],
    state: &Generator,
    report: GeneratorReport<'_>,
    t: i64,
    nonce: Option<&str>,
) -> String {
    let fuel = match report.fuel {
        Some((item, count)) => format!("{item} x{count}"),
        None => "empty".to_owned(),
    };
    let charge = match report.charge {
        Some((item, count, fe, cap)) => format!(
            "{item} x{count} ({fe} FE, cap={})",
            if cap { "yes" } else { "no" }
        ),
        None => "empty".to_owned(),
    };
    let (carrier, infused) = report.carrier.unwrap_or(("empty", 0));
    let (mode, power) = report.redstone;
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    let menu_energy = displayed_energy(report.menu[0], CAPACITY);
    let menu_capacity = displayed_energy(report.menu[1], CAPACITY);
    format!(
        "Coal Generator at {},{},{}: {}/{} FE (burning {}/{} ticks, lit {}, redstone {} power {}, \
         fuel {fuel}, charge {charge}, carrier {carrier}, infused {infused} factor {:.3} rf {}, \
         menu {menu_energy}/{menu_capacity} slots {},{},{}, t={t}{suffix})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        CAPACITY,
        state.burn,
        state.burn_max,
        state.lit(mode.enabled(power > 0)),
        mode.command_name(),
        power,
        infused_factor(infused),
        generator_rf_per_tick(infused),
        report.menu[0],
        report.menu[1],
        report.menu[2],
    )
}

// ---------------------------------------------------------------------------
// Reading the world
// ---------------------------------------------------------------------------

/// The level a block-entity tick is in: a tick is not told its level, so the one in place answers.
pub(crate) fn in_place_level(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
}

/// The block id at a position, `None` for an unknown block.
fn block_id(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    level.block(host, pos).map(|key| key.id(host))
}

/// The item id a stack holds.
fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// The block's `lit` state follows the burn. `set_block_property` writes only when it differs, so
/// the tick does not dirty a chunk that did not change.
pub(crate) fn mirror_lit(host: &mut dyn ServerHost, pos: [i32; 3], lit: bool) {
    let _ = host.set_block_property(pos, KEY_LIT, if lit { "true" } else { "false" });
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// One server tick (`CoalGeneratorTileEntity.handlePowerGeneration`): take one fuel item when
/// nothing is burning, spend a tick of burn and make 60 FE, then mirror `lit`.
///
/// True when the saved state or the fuel slot changed (the tick's `BlockEntityTickReply` decides
/// whether this Part's payload edits are applied at all, so a change must say so).
pub(crate) fn tick_generator(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let before = read_generator(saved);
    let mut state = before.clone();
    let mut changed = false;
    // A fuel payload carried from the broken item (slice 31, Gaps item 8):
    // restore it into the empty fuel slot once, then clear the keys so a
    // doctored payload cannot resurrect fuel after the slot empties again.
    if items.get(FUEL_SLOT).is_some_and(|slot| slot.is_none()) {
        let carried_fuel = match saved.get(KEY_FUEL_ID) {
            Some(Tag::String(id)) => {
                let id = id.to_string_lossy();
                crate::runtime::fuel_restored(&id, int(saved, KEY_FUEL_COUNT))
                    .map(|(item, count)| (item.to_string(), count))
            }
            _ => None,
        };
        if let Some((id, count)) = carried_fuel
            && let Ok(identifier) = Identifier::parse(&id)
            && let Some(key) = host.item_key(&identifier)
            && let Some(stack) = ItemStack::new(key, count)
        {
            items[FUEL_SLOT] = Some(stack);
            changed = true;
        }
        if let Tag::Compound(nbt) = saved {
            nbt.remove(&KEY_FUEL_ID.into());
            nbt.remove(&KEY_FUEL_COUNT.into());
        }
    }
    // The charge and infusion slots ride the same way (slice 34, Gaps item 8's
    // remainder): their whole stacks are mirrored through the engine's own item
    // codec, so the cell's FE and the carrier's infused level travel too. A
    // doctored payload is validated by the codec on the way back and cleared.
    for (slot, key) in [
        (CHARGE_SLOT, KEY_CHARGE_ITEM),
        (UPGRADE_SLOT, KEY_CARRIER_ITEM),
    ] {
        if items.get(slot).is_some_and(Option::is_none) {
            let restored = match saved.get(key) {
                Some(Tag::Compound(nbt)) => {
                    ItemStack::from_saved_nbt(&*host, nbt).and_then(|mut stack| {
                        let count = crate::runtime::slot_restored(stack.count())?;
                        stack.set_count(count).ok()?;
                        Some(stack)
                    })
                }
                _ => None,
            };
            if let Some(stack) = restored {
                items[slot] = Some(stack);
                changed = true;
            }
            if let Tag::Compound(nbt) = saved {
                nbt.remove(&key.into());
            }
        }
    }
    // The infusion level is read from the carrier's own component every tick, as upstream reads
    // `DefaultInfusable` from its `ITEM_INFUSABLE` component, and saved under McJtyLib's own key.
    let infused = items
        .get(UPGRADE_SLOT)
        .and_then(Option::as_ref)
        .map_or(0, infused_of);
    let infused_before = int_or(saved, KEY_INFUSABLE_SAVED, 0);
    // The redstone input: upstream caches `getBestNeighborSignal` in `powerLevel` on a neighbour
    // change and placement (BaseBlock/checkRedstone); reading it live each tick is the same
    // answer between changes, and the pin exposes it on the level (LevelRef::best_neighbor_signal,
    // the injector's `power_at` precedent).
    let mode = read_redstone_mode(saved);
    let powered = power_at(&*host, level, pos) > 0;
    let enabled = mode.enabled(powered);
    // The charge slot is filled at the level tick's end, not here: a block entity is out of the
    // world during its own tick, so `ItemPlace::capability` answers nothing for its items.
    // The push is NOT gated: upstream calls handleSendingEnergy() before the isMachineEnabled()
    // return (CoalGeneratorTileEntity.java:126-131).
    push_energy(host, level, pos, &mut state);
    if state.wants_fuel()
        && let Some(stack) = items.get(FUEL_SLOT).and_then(Option::clone)
        && let Some(fuel) = Fuel::of(&item_id(&*host, &stack))
        && state.load_enabled(enabled, fuel, infused)
    {
        // One item is spent; `shrink` answers `None` when that empties the stack.
        items[FUEL_SLOT] = stack.shrink(1);
        changed = true;
    }
    state.tick_enabled(enabled, infused);
    changed |= state != before || infused_before != infused;
    write_generator(saved, &state);
    set_int(saved, KEY_INFUSABLE_SAVED, infused);
    // Mirror the fuel slot beside the store every tick (slice 31, the
    // infusable key's pattern): the saved compound is what a break
    // carries, so the slot's contents ride on the dropped item and the
    // restore above reads them back on placement. An empty slot clears
    // the keys, so a spent fuel never resurrects.
    let mirrored_fuel = items
        .get(FUEL_SLOT)
        .and_then(Option::as_ref)
        .and_then(|stack| {
            let id = item_id(&*host, stack);
            crate::runtime::fuel_payload(&id, stack.count())
                .map(|(item, count)| (item.to_string(), count))
        });
    let fuel_before = match saved.get(KEY_FUEL_ID) {
        Some(Tag::String(id)) => {
            let id = id.to_string_lossy();
            crate::runtime::fuel_restored(&id, int(saved, KEY_FUEL_COUNT))
                .map(|(item, count)| (item.to_string(), count))
        }
        _ => None,
    };
    changed |= mirrored_fuel.clone() != fuel_before;
    if let Tag::Compound(nbt) = saved {
        match mirrored_fuel {
            Some((id, count)) => {
                nbt.insert(KEY_FUEL_ID.into(), Tag::String(id.as_str().into()));
                nbt.insert(KEY_FUEL_COUNT.into(), Tag::Int(count as i32));
            }
            None => {
                nbt.remove(&KEY_FUEL_ID.into());
                nbt.remove(&KEY_FUEL_COUNT.into());
            }
        }
    }
    // Mirror the charge and infusion slots beside the store too (slice 34, the
    // same rule): the whole stack through the engine's item codec, so its own
    // components travel with it. An emptied slot clears its key.
    for (slot, key) in [
        (CHARGE_SLOT, KEY_CHARGE_ITEM),
        (UPGRADE_SLOT, KEY_CARRIER_ITEM),
    ] {
        let current = match items.get(slot).and_then(Option::as_ref) {
            Some(stack) if crate::runtime::slot_payload(stack.count()).is_some() => {
                stack.to_saved_nbt(&*host)
            }
            _ => None,
        };
        let before = match saved.get(key) {
            Some(Tag::Compound(nbt)) => Some(nbt.clone()),
            _ => None,
        };
        changed |= current != before;
        if let Tag::Compound(nbt) = saved {
            match current {
                Some(compound) => {
                    nbt.insert(key.into(), Tag::Compound(compound));
                }
                None => {
                    nbt.remove(&key.into());
                }
            }
        }
    }
    if level.is_some() {
        mirror_lit(host, pos, state.lit(enabled));
    }
    changed
}

/// The level-tick half of the generator's charge slot. `ItemPlace::capability` answers for a block
/// entity's items only when it is back in the world, so `handleChargingItem` runs here, not in the
/// block entity's own tick. The FE put into the item is taken out of the generator's saved store.
pub(crate) fn on_level_tick_post(
    queue: &Arc<Mutex<ChargeQueue>>,
    host: HostSide,
    event: &mut LevelTickPostEvent,
) {
    let HostSide::Server(host) = host else {
        return;
    };
    // The queue is only drained where this level is the one being ticked; otherwise leave it for
    // the next tick so no generator's charge is dropped.
    if !event.level.in_place(host) {
        return;
    }
    let queued = queue
        .lock()
        .expect("the rftoolspower charge queue lock is held for one drain")
        .take(event.level);
    charge_queued(host, event.level, queued.clone());
    dim_charge_queued(host, event.level, queued);
}

/// Charge the item in each queued generator's slot, taking exactly what moved out of its store.
/// Also rewrites the menu's data slots after every post: they are transient (a reload starts
/// with an empty vector) and the charge's `merge_data` reloads the block entity, so the screen
/// must be given this tick's store again.
fn charge_queued(host: &mut dyn ServerHost, level: LevelRef, queued: BTreeSet<[i32; 3]>) {
    for pos in queued {
        if block_id(&*host, level, pos).as_deref() != Some(GENERATOR) {
            continue;
        }
        charge_one(host, level, pos);
        // The menu's data slots in the level-tick's post phase, after the charge's write.
        if let Some(entity) = host.block_entity(level, pos)
            && let Some(saved) = entity.data(&*host)
        {
            let saved = Tag::Compound(saved);
            let data = generator_menu_data(&read_generator(&saved), read_redstone_mode(&saved));
            let _ = entity.set_data_slots(host, data.to_vec());
        }
    }
}

/// One generator's charge at the level tick's end.
fn charge_one(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let Some(saved) = entity.data(&*host) else {
        return;
    };
    let stored = clamp_energy(int(&Tag::Compound(saved), KEY_ENERGY));
    if stored == 0 {
        return;
    }
    let place = ItemPlace::BlockEntity {
        level,
        pos,
        side: None,
        slot: CHARGE_SLOT,
    };
    let Some(item) = place.capability(host, &mod_api::ITEM_ENERGY) else {
        return;
    };
    let room = item.capacity(host).saturating_sub(item.amount(host));
    let asked = charge_step(stored, i32::try_from(room).unwrap_or(i32::MAX));
    if asked == 0 {
        return;
    }
    let moved = host
        .transaction(|host, tx| -> Result<u32, ()> {
            Ok(item.insert(host, tx, u32::try_from(asked).unwrap_or(0)))
        })
        .unwrap_or(0);
    let moved = asked.min(i32::try_from(moved).unwrap_or(i32::MAX));
    if moved > 0 {
        let mut patch = Compound::new();
        patch.insert(KEY_ENERGY.into(), Tag::Int(stored - moved));
        let _ = entity.merge_data(host, patch);
    }
}

/// The level-tick half of the dimensional cell's charge slot (`handleChargingItem`, slot 2):
/// offer `min(30,000, the pool's store)` to the item's own `ITEM_ENERGY` handler and drain exactly
/// what it took from the pool, the asked cell first (an unlinked cell's pool is itself, upstream's
/// `getEnergyStored`/`extractEnergyInternal` local branch). Runs at the level tick's end for the
/// same reason the generator's charge does.
fn dim_charge_queued(host: &mut dyn ServerHost, level: LevelRef, queued: BTreeSet<[i32; 3]>) {
    for pos in queued {
        if DimTier::of_block(&block_id(&*host, level, pos).unwrap_or_default()).is_none() {
            continue;
        }
        let mut cells = dim_pool(host, level, pos, None);
        if cells.is_empty() {
            continue;
        }
        let stored = dim_stored(&cells);
        if stored == 0 {
            continue;
        }
        let place = ItemPlace::BlockEntity {
            level,
            pos,
            side: None,
            slot: DIM_CHARGE_SLOT,
        };
        let Some(item) = place.capability(host, &mod_api::ITEM_ENERGY) else {
            continue;
        };
        let room = item.capacity(host).saturating_sub(item.amount(host));
        let asked = dim_charge_step(stored, i32::try_from(room).unwrap_or(i32::MAX));
        if asked == 0 {
            continue;
        }
        let moved = host
            .transaction(|host, tx| -> Result<u32, ()> {
                Ok(item.insert(host, tx, u32::try_from(asked).unwrap_or(0)))
            })
            .unwrap_or(0);
        let moved = asked.min(i32::try_from(moved).unwrap_or(i32::MAX));
        if moved <= 0 {
            continue;
        }
        let before: Vec<i32> = cells.iter().map(|cell| cell.energy).collect();
        let taken = dim_extract(&mut cells, u32::try_from(moved).unwrap_or(0));
        if taken == 0 {
            continue;
        }
        let positions = dim_members(level, pos, cells[0].network);
        for (index, cell) in cells.iter().enumerate() {
            if before[index] == cell.energy {
                continue;
            }
            if let Some(at) = positions.get(index).copied() {
                let _ = write_dim_cell(host, level, at, cell.energy, cell.network);
            }
        }
        add_dim_stat(host, level, pos, KEY_EXTRACTED, i64::from(taken));
        // The menu's data slots are transient: the writes above reloaded the block entity, so the
        // screen is given this tick's state again (slice 35's trap).
        refresh_dim_menu(host, level, pos);
    }
}

/// `CoalGeneratorTileEntity.handleSendingEnergy`: offer up to [`EXTRACT_PER_TICK`] to each of the
/// six neighbours that answers the energy capability, and take what it accepted out of the store.
///
/// Upstream offers `SENDPERTICK` to *each* neighbour (the budget is per face, not shared) and
/// runs this before generation, from the store the tick started with; [`tick_generator`] does the
/// same. A target's own insert limit and room decide what actually moves.
pub(crate) fn push_energy(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    state: &mut Generator,
) {
    let Some(level) = level else {
        return;
    };
    for direction in Direction::ALL {
        let offer = send_amount(state.energy, EXTRACT_PER_TICK);
        if offer == 0 {
            break;
        }
        let normal = direction.normal();
        let target = [pos[0] + normal[0], pos[1] + normal[1], pos[2] + normal[2]];
        // The neighbour's face toward this generator (`facing.getOpposite()` upstream).
        let Some(handler) = level.capability(host, &ENERGY, target, Some(direction.opposite()))
        else {
            continue;
        };
        let moved = host
            .transaction(|host, tx| -> Result<u32, ()> { Ok(handler.insert(host, tx, offer)) })
            .unwrap_or(0);
        state.energy -= i32::try_from(moved).unwrap_or(0);
    }
}

// ---------------------------------------------------------------------------
// The power monitor
// ---------------------------------------------------------------------------

/// A direction's vanilla name (`facing=north`).
fn dir_name(direction: Direction) -> &'static str {
    match direction {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

/// The direction a vanilla name spells.
fn dir_from_name(name: &str) -> Option<Direction> {
    Direction::ALL
        .into_iter()
        .find(|direction| dir_name(*direction) == name)
}

/// The horizontal direction a placer's yaw faces: 0° south, 90° west, 180° north, −90° east.
///
/// The monitor's `facing` is its **display front**, set facing the placer as a furnace's is; the
/// block it monitors is the one behind it, which is upstream's logic-slab input side (a monitor
/// mounts on the machine and its screen points away from it).
pub(crate) fn facing_from_yaw(yaw: f32) -> Direction {
    match (yaw / 90.0).round().rem_euclid(4.0) as i32 {
        0 => Direction::South,
        1 => Direction::West,
        2 => Direction::North,
        _ => Direction::East,
    }
}

/// The horizontal look a placement carries: a player's yaw, or a directional placer's own
/// direction (vanilla's `BlockPlaceContext.getHorizontalDirection` /
/// `DirectionalPlaceContext.getHorizontalDirection`, which answers north for up and down).
///
/// The placement context tells the two apart through [`PlacementSource`] (hook version 2 at the
/// `c666da0` pin): a dispenser places without a player and must not be read as yaw 0 (south).
pub(crate) fn placement_look(context: &PlacementContext) -> Direction {
    match context.source {
        PlacementSource::Player { yaw, .. } => facing_from_yaw(yaw),
        PlacementSource::Directional { direction } => match direction {
            Direction::Up | Direction::Down => Direction::North,
            horizontal => horizontal,
        },
        // The enum is non-exhaustive: a source this port does not know yet falls back to the
        // horizontal look vanilla gives a placeless placer.
        _ => Direction::North,
    }
}

/// The face a monitor gives its alarm on: the display side, opposite the read side.
pub(crate) fn output_face(read: Direction) -> Direction {
    read.opposite()
}

/// The block a monitor reads (behind its display front) and the read direction.
pub(crate) fn read_target(
    host: &dyn Host,
    level: LevelRef,
    pos: [i32; 3],
) -> Option<([i32; 3], Direction)> {
    let name = level.block_property(host, pos, KEY_FACING)?;
    let read = dir_from_name(name.as_str())?.opposite();
    let normal = read.normal();
    Some((
        [pos[0] + normal[0], pos[1] + normal[1], pos[2] + normal[2]],
        read,
    ))
}

/// The store and capacity of the block at `target`, if it answers the energy capability.
pub(crate) fn energy_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: [i32; 3],
) -> Option<(u32, u32)> {
    let handler = level.capability(host, &ENERGY, target, None)?;
    Some((handler.amount(&mut *host), handler.capacity(&mut *host)))
}

/// Mirror the monitor's level and alarm into its block state, and let the neighbours re-read the
/// redstone output when it changed (a lamp on the display side must light at once).
pub(crate) fn mirror_monitor(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &Monitor,
) {
    let _ = host.set_block_property(pos, KEY_LEVEL, &state.level.to_string());
    let _ = host.set_block_property(pos, KEY_LIT, if state.alarm { "true" } else { "false" });
    if let Some(source) = level.block_state(&*host, pos) {
        let _ = level.update_neighbors(host, pos, source, NeighbourUpdate::Neighbours);
    }
}

/// One monitor tick (`PowerMonitorTileEntity.tickServer`): count the 20 ticks down, then read the
/// block it faces and set its level and alarm. True when the saved state moved.
pub(crate) fn tick_monitor(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
) -> bool {
    let before = read_monitor(saved);
    let mut state = before.clone();
    let due = state.tick();
    if due {
        // A tick is only asked in the level in place; if none answers (shutdown), keep the last
        // reading rather than treating the monitor as facing nothing.
        if let Some(level) = level {
            let observed = read_target(&*host, level, pos)
                .and_then(|(target, _read)| energy_at(host, level, target));
            state.observe(observed);
        }
    }
    let changed = state != before;
    if changed {
        write_monitor(saved, &state);
        if let Some(level) = level {
            mirror_monitor(host, level, pos, &state);
        }
    }
    changed
}

/// The monitor's menu type
/// (`data/rftoolspower/horizon/menu/power_monitor_menu.json`): one inert hidden slot -
/// upstream's monitor container has no slots at all, and the pin refuses a menu with fewer than
/// one (`horizon-mod-package/src/content.rs:1608`) - and the three data slots the screen reads
/// (upstream's `PowerMonitorData`: level, minimum, maximum).
pub(crate) const POWER_MONITOR_MENU: &str = "rftoolspower:power_monitor_menu";

/// The monitor's container: one slot nothing reaches - every face's list is empty, and it is
/// neither an input nor an output. The screen hides it and the menu marks it a result, so no
/// click can fill it; it exists only because the pin's menu format demands a slot.
pub(crate) fn monitor_container() -> ModContainer {
    ModContainer {
        slots: 1,
        faces: std::array::from_fn(|_| Vec::new()),
        inputs: Vec::new(),
        outputs: Vec::new(),
        menu: Some(POWER_MONITOR_MENU.to_owned()),
    }
}

/// The monitor's screen: upstream's 256 x 50 window with its one container slot hidden, the
/// player inventory at vanilla's own position below the panel (`GenericGuiContainer` draws it at
/// 84 as any container screen does), and no stock labels (the screen draws `Min:`/`Max:` itself).
/// One visible menu slot at `(x, y)`: the pin's `Screen.slots` is one position per menu slot,
/// `None` hiding a slot.
fn screen_slot(position: [f32; 2]) -> Option<[f32; 2]> {
    Some(position)
}

pub(crate) fn monitor_screen() -> Screen {
    Screen {
        width: MONITOR_SCREEN[0],
        height: MONITOR_SCREEN[1],
        slots: vec![None],
        inventory_x: 8.0,
        inventory_y: 84.0,
        own_labels: true,
        own_background: false,
        ..Screen::default()
    }
}

/// The slider's groove, its filled part, its knob and its text (`0xAARRGGBB`).
const TRACK_GROOVE: u32 = 0xFF_30_30_30;
const TRACK_FILL: u32 = 0xFF_3C_C0_3C;
const KNOB: u32 = 0xFF_D0_D0_D0;
const LABEL: u32 = 0xFF_E0_E0_E0;

/// Draw one band slider at `track` (window-relative, offset by `origin`): the groove, the
/// filled part up to `value`, the knob, the `Min:`/`Max:` label and the value with its `%`.
fn draw_band(
    draw: &mut dyn DrawContext,
    origin: [f32; 2],
    track: [f32; 4],
    band: Band,
    value: i32,
) {
    let rect = [
        origin[0] + track[0],
        origin[1] + track[1],
        track[2],
        track[3],
    ];
    draw.fill(rect, TRACK_GROOVE);
    let knob = rect[0] + rect[2] * (value as f32 / BAND_MAX as f32).clamp(0.0, 1.0);
    if knob > rect[0] {
        draw.fill([rect[0], rect[1], knob - rect[0], rect[3]], TRACK_FILL);
    }
    draw.fill([knob - 2.0, rect[1] - 1.0, 4.0, rect[3] + 2.0], KNOB);
    draw.text(band.label(), [origin[0] + 8.0, rect[1] + 1.0], LABEL, false);
    draw.text(
        &format!("{value}%"),
        [origin[0] + 216.0, rect[1] + 1.0],
        LABEL,
        false,
    );
}

/// The monitor's line for `/rftoolspower monitorui` from the menu's data slots: the level, the
/// band and the game time, with the harness nonce when the command carried one.
pub(crate) fn monitor_ui_text(pos: [i32; 3], data: &[i32], t: i64, nonce: Option<&str>) -> String {
    let shown_level = data.first().copied().unwrap_or(0);
    let minimum = data.get(1).copied().unwrap_or(0);
    let maximum = data.get(2).copied().unwrap_or(0);
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Power Monitor GUI at {},{},{}: level={shown_level} min={minimum} max={maximum} t={t}{suffix}",
        pos[0], pos[1], pos[2],
    )
}

/// The monitor's line for `/rftoolspower monitorui`: the data slots the screen draws from, as
/// the block entity holds them.
pub(crate) fn monitor_ui_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(MONITOR) {
        return NO_MONITOR.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_MONITOR.to_owned();
    };
    let data = entity.data_slots(&*host).unwrap_or_default();
    let t = level.game_time(&*host).unwrap_or(0);
    monitor_ui_text(pos, &data, t, nonce)
}

/// A state decoded for `block_signal`, cached by ordinal: a state's properties never change.
#[derive(Clone, Copy)]
struct MonitorFace {
    read: Direction,
    alarm: bool,
}

static MONITOR_FACES: LazyLock<Mutex<HashMap<BlockState, MonitorFace>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Decode a serialized monitor state into its display face and alarm
/// (`rftoolspower:power_monitor[facing=east,level=3,lit=true]`).
pub(crate) fn parse_monitor_state(text: &str) -> Option<(Direction, bool)> {
    let (block, rest) = text.split_once('[')?;
    if block != MONITOR {
        return None;
    }
    let mut read = None;
    let mut alarm = false;
    for property in rest.strip_suffix(']')?.split(',') {
        let (key, value) = property.split_once('=')?;
        match key {
            KEY_FACING => read = Some(dir_from_name(value)?),
            KEY_LIT => alarm = value == "true",
            _ => {}
        }
    }
    Some((read?, alarm))
}

/// The decoded state, through the cache `block_signal` (asked very often) reads.
fn monitor_face(level: &dyn LevelHost, state: BlockState) -> Option<MonitorFace> {
    if let Some(hit) = MONITOR_FACES
        .lock()
        .expect("the monitor state cache is never held across a panic")
        .get(&state)
    {
        return Some(*hit);
    }
    // The state's `facing` is the display front; the block read is behind it, and the alarm
    // leaves through the display, so the read side is its opposite.
    let (display, alarm) = parse_monitor_state(&level.state_string(state)?)?;
    let face = MonitorFace {
        read: display.opposite(),
        alarm,
    };
    MONITOR_FACES
        .lock()
        .expect("the monitor state cache is never held across a panic")
        .insert(state, face);
    Some(face)
}

/// `block_signal`: the alarm's 15 on the display side while it holds, nothing anywhere else.
///
/// Upstream answers only `getSignal` (weak) and leaves `getDirectSignal` at 0; so does this.
pub(crate) fn monitor_signal(level: &dyn LevelHost, event: &mut BlockSignalEvent) {
    if event.direct {
        return;
    }
    let Some(face) = monitor_face(level, event.state) else {
        return;
    };
    if face.alarm && event.face == output_face(face.read) {
        event.signal = ALARM_SIGNAL;
    }
}

/// `is_signal_source`: a monitor answers the signal query, so redstone wire connects to it.
pub(crate) fn monitor_signal_source(level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
    if level.state_block(event.state) == Some(MONITOR) {
        event.source = true;
    }
}

/// `LogicSlabBlock.getStateForPlacement`: the placer's look is the monitor's read side.
pub(crate) fn monitor_placement(
    level: &dyn LevelHost,
    event: &StateForPlacementEvent<'_>,
) -> Option<Option<BlockState>> {
    if level.state_block(event.state) != Some(MONITOR) {
        return None;
    }
    let read = placement_look(event.context);
    Some(level.state_with_property(event.state, KEY_FACING, dir_name(read)))
}

/// The monitor's report line, as `/rftoolspower monitor` and a click print it.
pub(crate) fn monitor_line(
    pos: [i32; 3],
    state: &Monitor,
    target: Option<(&str, Option<(u32, u32)>)>,
    t: i64,
    nonce: Option<&str>,
) -> String {
    let band = if Monitor::band_set(state.minimum, state.maximum) {
        format!("{}..{}", state.minimum, state.maximum)
    } else {
        format!("{}..{} (unset)", state.minimum, state.maximum)
    };
    let target = match target {
        Some((id, Some((stored, max)))) => format!("target={id} stored={stored} max={max}"),
        Some((id, None)) => format!("target={id} (not an energy block) stored=- max=-"),
        None => "target=none stored=- max=-".to_owned(),
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Power Monitor at {},{},{}: level={} band={band} {target} alarm={} t={t}{suffix}",
        pos[0], pos[1], pos[2], state.level, state.alarm,
    )
}

/// The monitor's line for the block at `pos`, or [`NO_MONITOR`].
pub(crate) fn monitor_status_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(MONITOR) {
        return NO_MONITOR.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_MONITOR.to_owned();
    };
    let Some(saved) = entity.data(&*host) else {
        return NO_MONITOR.to_owned();
    };
    let state = read_monitor(&Tag::Compound(saved));
    let target = read_target(&*host, level, pos).map(|(target, _read)| target);
    let report = target.map(|target| {
        let id = block_id(&*host, level, target);
        let energy = energy_at(host, level, target);
        (id.unwrap_or_else(|| "none".to_owned()), energy)
    });
    let t = level.game_time(&*host).unwrap_or(0);
    let report = report.as_ref().map(|(id, energy)| (id.as_str(), *energy));
    monitor_line(pos, &state, report, t, nonce)
}

/// Set a monitor's alarm band (`PowerMonitorData.withMinimum`/`withMaximum`); the next
/// observation applies it. Answers the line a player reads.
pub(crate) fn set_band(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    minimum: i32,
    maximum: i32,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(MONITOR) {
        return NO_MONITOR.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_MONITOR.to_owned();
    };
    let Some(saved) = entity.data(&*host) else {
        return NO_MONITOR.to_owned();
    };
    let mut saved = Tag::Compound(saved);
    let current = read_monitor(&saved);
    let banded = Monitor::restored(
        current.level,
        minimum,
        maximum,
        current.alarm,
        current.counter,
    );
    write_monitor(&mut saved, &banded);
    if let Tag::Compound(data) = saved {
        let _ = entity.replace_data(host, data);
    }
    let _ = entity.set_changed(&mut *host);
    format!(
        "Power Monitor band at {},{},{}: {}..{} (alarm at the next observation)",
        pos[0], pos[1], pos[2], banded.minimum, banded.maximum
    )
}

/// The machine a `/rftoolspower redstone-mode` position names, as its readout spells it: the coal
/// generator and the blazing generator both carry McJtyLib's mode (`needsRedstoneMode() = true`).
fn redstone_machine(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<&'static str> {
    match block_id(host, level, pos).as_deref() {
        Some(GENERATOR) => Some("Coal Generator"),
        Some(BLAZING) => Some("Blazing Generator"),
        _ => None,
    }
}

/// Set a machine's redstone mode (upstream's `setRSMode`, the GUI's Ignored/Off/On buttons), or
/// read it back with the `status` word; the next tick gates on it. Answers the line a player
/// reads, with the signal the machine currently sees so the mode and the input are both in the
/// reply.
pub(crate) fn set_redstone_mode(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    word: &str,
    nonce: Option<&str>,
) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    let Some(machine) = redstone_machine(&*host, level, pos) else {
        return NO_GENERATOR.to_owned();
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_GENERATOR.to_owned();
    };
    let Some(saved) = entity.data(&*host) else {
        return NO_GENERATOR.to_owned();
    };
    let mut saved = Tag::Compound(saved);
    let mode = if word.eq_ignore_ascii_case("status") {
        // A read-only readback for the widget: the mode the block saved, nothing written.
        read_redstone_mode(&saved)
    } else {
        let Some(mode) = RedstoneMode::parse_command(word) else {
            return format!(
                "{machine} redstone mode at {},{},{}: unknown '{word}' (ignored|off|on){suffix}",
                pos[0], pos[1], pos[2]
            );
        };
        write_redstone_mode(&mut saved, mode);
        if let Tag::Compound(data) = saved {
            let _ = entity.replace_data(host, data);
        }
        let _ = entity.set_changed(&mut *host);
        mode
    };
    let power = power_at(&*host, Some(level), pos);
    format!(
        "{machine} redstone mode at {},{},{}: {} (power {power}, machine {}){suffix}",
        pos[0],
        pos[1],
        pos[2],
        mode.command_name(),
        if mode.enabled(power > 0) {
            "enabled"
        } else {
            "disabled"
        }
    )
}

// ---------------------------------------------------------------------------
// The power level
// ---------------------------------------------------------------------------

/// Mirror the power level's ratio into its `power` block state, and let the neighbours re-read the
/// redstone output when it changed (a wire on the display face must see the new signal at once).
///
/// Upstream keeps the ratio in the tile entity, but the pin's `block_signal` gets only a state and
/// must answer from it (`BlockPart::block_signal`: "don't read or change the world here"), so the
/// state is this port's carrier for the output — the same mirror the monitor's `lit` gives its
/// alarm.
pub(crate) fn mirror_power_level(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    power: i32,
) {
    let _ = host.set_block_property(pos, KEY_POWER, &power.to_string());
    if let Some(source) = level.block_state(&*host, pos) {
        let _ = level.update_neighbors(host, pos, source, NeighbourUpdate::Neighbours);
    }
}

/// One power level tick (`PowerLevelTileEntity.tickServer`): count the ticks down, then read the
/// block it faces and set its ratio. True when the saved state moved.
pub(crate) fn tick_power_level(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
) -> bool {
    let before = read_power_level(saved);
    let mut state = before.clone();
    let due = state.tick();
    if due {
        // A tick is only asked in the level in place; if none answers (shutdown), keep the last
        // reading rather than treating the target as absent.
        if let Some(level) = level {
            let observed = read_target(&*host, level, pos)
                .and_then(|(target, _read)| energy_at(host, level, target));
            state.observe(observed);
        }
    }
    let changed = state != before;
    if changed {
        write_power_level(saved, &state);
        if let Some(level) = level {
            mirror_power_level(host, level, pos, state.power);
        }
    }
    changed
}

/// A state decoded for `block_signal`, cached by ordinal: a state's properties never change.
#[derive(Clone, Copy)]
struct PowerLevelFace {
    display: Direction,
    power: i32,
}

static POWER_LEVEL_FACES: LazyLock<Mutex<HashMap<BlockState, PowerLevelFace>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Decode a serialized power level state into its display face and ratio
/// (`rftoolspower:power_level[facing=east,power=5]`).
pub(crate) fn parse_power_level_state(text: &str) -> Option<(Direction, i32)> {
    let (block, rest) = text.split_once('[')?;
    if block != POWER_LEVEL {
        return None;
    }
    let mut facing = None;
    let mut power = 0;
    for property in rest.strip_suffix(']')?.split(',') {
        let (key, value) = property.split_once('=')?;
        match key {
            KEY_FACING => facing = Some(dir_from_name(value)?),
            KEY_POWER => power = value.parse().ok()?,
            _ => {}
        }
    }
    Some((facing?, power))
}

/// The decoded state, through the cache `block_signal` (asked very often) reads.
fn power_level_face(level: &dyn LevelHost, state: BlockState) -> Option<PowerLevelFace> {
    if let Some(hit) = POWER_LEVEL_FACES
        .lock()
        .expect("the power level state cache is never held across a panic")
        .get(&state)
    {
        return Some(*hit);
    }
    // The state's `facing` is the display front; the block read is behind it, and the output
    // leaves through the display (upstream's notify side, the same fix slice 2 recorded).
    let (display, power) = parse_power_level_state(&level.state_string(state)?)?;
    let face = PowerLevelFace { display, power };
    POWER_LEVEL_FACES
        .lock()
        .expect("the power level state cache is never held across a panic")
        .insert(state, face);
    Some(face)
}

/// `block_signal`: the ratio on the display side, nothing anywhere else.
///
/// Upstream answers only `getSignal` (weak) and leaves `getDirectSignal` at 0; so does this.
pub(crate) fn power_level_signal(level: &dyn LevelHost, event: &mut BlockSignalEvent) {
    if event.direct {
        return;
    }
    let Some(face) = power_level_face(level, event.state) else {
        return;
    };
    if event.face == face.display {
        event.signal = face.power;
    }
}

/// `is_signal_source`: a power level answers the signal query, so redstone wire connects to it.
pub(crate) fn power_level_signal_source(level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
    if level.state_block(event.state) == Some(POWER_LEVEL) {
        event.source = true;
    }
}

/// `LogicSlabBlock.getStateForPlacement`: the placer's look sets the display face.
pub(crate) fn power_level_placement(
    level: &dyn LevelHost,
    event: &StateForPlacementEvent<'_>,
) -> Option<Option<BlockState>> {
    if level.state_block(event.state) != Some(POWER_LEVEL) {
        return None;
    }
    let display = placement_look(event.context);
    Some(level.state_with_property(event.state, KEY_FACING, dir_name(display)))
}

/// The power level's report line, as `/rftoolspower powerlevel` prints it.
pub(crate) fn power_level_line(
    pos: [i32; 3],
    state: &PowerLevel,
    display: Option<Direction>,
    target: Option<(&str, Option<(u32, u32)>)>,
    t: i64,
    nonce: Option<&str>,
) -> String {
    let facing = display.map_or_else(|| "none".to_owned(), |face| dir_name(face).to_owned());
    let target = match target {
        Some((id, Some((stored, max)))) => format!("target={id} stored={stored} max={max}"),
        Some((id, None)) => format!("target={id} (not an energy block) stored=- max=-"),
        None => "target=none stored=- max=-".to_owned(),
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Power Level at {},{},{}: power={} facing={facing} {target} t={t}{suffix}",
        pos[0], pos[1], pos[2], state.power,
    )
}

/// The power level's line for the block at `pos`, or [`NO_POWER_LEVEL`].
pub(crate) fn power_level_status_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(POWER_LEVEL) {
        return NO_POWER_LEVEL.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_POWER_LEVEL.to_owned();
    };
    let Some(saved) = entity.data(&*host) else {
        return NO_POWER_LEVEL.to_owned();
    };
    let state = read_power_level(&Tag::Compound(saved));
    let display = level
        .block_property(&*host, pos, KEY_FACING)
        .and_then(|name| dir_from_name(name.as_str()));
    let target = read_target(&*host, level, pos).map(|(target, _read)| target);
    let report = target.map(|target| {
        let id = block_id(&*host, level, target);
        let energy = energy_at(host, level, target);
        (id.unwrap_or_else(|| "none".to_owned()), energy)
    });
    let t = level.game_time(&*host).unwrap_or(0);
    let report = report.as_ref().map(|(id, energy)| (id.as_str(), *energy));
    power_level_line(pos, &state, display, report, t, nonce)
}

// ---------------------------------------------------------------------------
// The powercell
// ---------------------------------------------------------------------------

/// A direction's face number: vanilla's `Direction.ordinal()`, which upstream indexes its saved
/// `modes` with.
fn face_index(direction: Direction) -> usize {
    match direction {
        Direction::Down => 0,
        Direction::Up => 1,
        Direction::North => 2,
        Direction::South => 3,
        Direction::West => 4,
        Direction::East => 5,
    }
}

/// A saved string, `None` when absent or of another type.
fn text(saved: &Tag, key: &str) -> Option<String> {
    match saved.get(key) {
        Some(Tag::String(value)) => Some(value.to_string_lossy()),
        _ => None,
    }
}

/// Write one string into a saved compound.
fn set_text(saved: &mut Tag, key: &str, value: &str) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::String(value.into()));
    }
}

/// The cell a saved compound holds for `tier`, clamped to that tier's capacity.
fn read_cell(saved: &Tag, tier: Tier) -> Cell {
    Cell {
        tier,
        energy: clamped_energy(tier, int(saved, KEY_ENERGY)),
    }
}

/// Write a cell's own store back into a saved compound.
fn write_cell(saved: &mut Tag, cell: &Cell) {
    set_int(saved, KEY_ENERGY, cell.energy);
}

/// The six face modes a saved compound holds (`PowerCellTileEntity.loadClientDataFromNBT`); a
/// fresh or unreadable compound is six `NONE`s.
fn read_sides_from(saved: &Tag) -> Sides {
    text(saved, KEY_MODE).map_or_else(Sides::fresh, |saved| Sides::from_saved(&saved))
}

/// Write the six face modes in upstream's own six-digit form.
fn write_sides(saved: &mut Tag, sides: Sides) {
    set_text(saved, KEY_MODE, &sides.to_saved());
}

/// One cell of a network and where it stands.
struct Network {
    positions: Vec<[i32; 3]>,
    cells: Vec<Cell>,
}

impl Network {
    /// What the network holds.
    fn stored(&self) -> u64 {
        network_stored(&self.cells)
    }

    /// What the network can hold.
    fn capacity(&self) -> u64 {
        network_capacity(&self.cells)
    }

    /// How many cells are in it.
    fn len(&self) -> usize {
        self.cells.len()
    }

    /// How many cells are in it.
    fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Take up to `request` in, the cell asked first (see [`crate::runtime::receive`]).
    fn receive(&mut self, request: u32) -> u32 {
        network_receive(&mut self.cells, request)
    }

    /// Drain up to `amount`, the cell asked first (see [`crate::runtime::take`]).
    fn take(&mut self, amount: u32) -> u32 {
        network_take(&mut self.cells, amount)
    }

    /// The stores the cells held before a move, to write back only what changed.
    fn energies(&self) -> Vec<i32> {
        self.cells.iter().map(|cell| cell.energy).collect()
    }

    /// Write every cell whose store moved back to its saved compound, except the one at `skip`
    /// (a cell out for its own tick writes its own payload instead). True when anything was
    /// written.
    fn write(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        skip: [i32; 3],
        before: &[i32],
    ) -> bool {
        let mut changed = false;
        for (index, cell) in self.cells.iter().enumerate() {
            if before.get(index).copied() == Some(cell.energy) || self.positions[index] == skip {
                continue;
            }
            let Some(entity) = host.block_entity(level, self.positions[index]) else {
                continue;
            };
            let Some(saved) = entity.data(&*host) else {
                continue;
            };
            let mut saved = Tag::Compound(saved);
            write_cell(&mut saved, cell);
            if let Tag::Compound(data) = saved {
                let _ = entity.replace_data(host, data);
            }
            changed = true;
        }
        changed
    }
}

/// The cell at `pos`, if the block there is a powercell and its block entity reads.
fn cell_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Cell> {
    let tier = Tier::of_block(block_id(&*host, level, pos)?.as_str())?;
    let entity = host.block_entity(level, pos)?;
    let saved = entity.data(&*host)?;
    Some(read_cell(&Tag::Compound(saved), tier))
}

/// The network the cell at `pos` belongs to (`PowerCellTileEntity.buildNetwork`): every powercell
/// reachable through a shared face, of **any** tier — upstream walks from one
/// `PowerCellTileEntity` to the next and only the per-tier redistribution and the capacities
/// differ by tier. The cell asked comes first, then its neighbours breadth-first.
///
/// `self_state` answers for a cell that is out for its own tick: its handle cannot be read then,
/// so the caller hands in what it already knows and that becomes the first entry.
fn network_of(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    self_state: Option<(Tier, i32)>,
) -> Option<Network> {
    let level = level?;
    let mut positions = Vec::new();
    let mut cells = Vec::new();
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    match self_state {
        Some((tier, energy)) => cells.push(Cell {
            tier,
            energy: clamped_energy(tier, energy),
        }),
        None => cells.push(cell_at(host, level, pos)?),
    }
    positions.push(pos);
    seen.insert(pos);
    queue.push_back(pos);
    while let Some(at) = queue.pop_front() {
        for direction in Direction::ALL {
            let normal = direction.normal();
            let next = [at[0] + normal[0], at[1] + normal[1], at[2] + normal[2]];
            if !seen.insert(next) {
                continue;
            }
            let Some(cell) = cell_at(host, level, next) else {
                continue;
            };
            cells.push(cell);
            positions.push(next);
            queue.push_back(next);
            if cells.len() > NETWORK_MAX {
                // Upstream's `networkMax`: a bigger network is `!isValid()` and moves nothing.
                // Stop the walk so a doctored world cannot make this unbounded.
                return Some(Network { positions, cells });
            }
        }
    }
    Some(Network { positions, cells })
}

/// The six modes of the cell at `pos`, or a fresh cell's when there is none.
fn read_sides(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Sides {
    let Some(entity) = host.block_entity(level, pos) else {
        return Sides::fresh();
    };
    let Some(saved) = entity.data(&*host) else {
        return Sides::fresh();
    };
    read_sides_from(&Tag::Compound(saved))
}

/// `PowerCellTileEntity.SidedHandler`: the network's store behind the cell's energy capability,
/// taking FE in only through a face whose mode is `INPUT`, and never giving any out (the cell
/// pushes on its own tick, exactly as upstream's `extractEnergy` answers 0).
struct CellEnergy {
    at: BlockSide,
}

impl CellEnergy {
    /// The network this face belongs to, or `None` when the block is no longer a cell.
    fn network(&self, host: &mut dyn ServerHost) -> Option<Network> {
        network_of(host, Some(self.at.level), self.at.pos, None)
    }
}

impl EnergyHandler for CellEnergy {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        self.network(host)
            .map_or(0, |network| as_capability(network.stored()))
    }

    fn capacity(&self, host: &mut dyn ServerHost) -> u32 {
        self.network(host)
            .map_or(0, |network| as_capability(network.capacity()))
    }

    fn insert(&self, host: &mut dyn ServerHost, _tx: &Transaction, amount: u32) -> u32 {
        if amount == 0 {
            return 0;
        }
        // Upstream's `getEnergyStorage(null)` is the NullHandler: no side, nothing taken.
        let Some(face) = self.at.side else {
            return 0;
        };
        // `receiveEnergyFacing` checks the mode of the face the FE arrives through.
        if read_sides(host, self.at.level, self.at.pos).get(face_index(face)) != SideMode::Input {
            return 0;
        }
        let Some(mut network) = self.network(host) else {
            return 0;
        };
        if network.is_empty() || !network_valid(network.len()) {
            return 0;
        }
        let before = network.energies();
        let received = network.receive(amount);
        if received > 0 {
            network.write(host, self.at.level, [i32::MIN; 3], &before);
        }
        received
    }

    fn extract(&self, _host: &mut dyn ServerHost, _tx: &Transaction, _amount: u32) -> u32 {
        0
    }
}

/// A powercell's own item as `Capabilities.Energy.ITEM` (upstream's `mcjtylib:item_energy`):
/// the store in its `minecraft:block_entity_data` payload — the very same store placement reads —
/// so a cell charged in the generator's slot carries that FE when it is later placed.
struct CellItemEnergy {
    place: ItemPlace,
    tier: Tier,
}

impl CellItemEnergy {
    /// The item's `block_entity_data` component handler.
    fn handler(&self) -> ItemComponentHandler {
        ItemComponentHandler::new(
            self.place.clone(),
            ComponentId::new(BLOCK_ENTITY_DATA)
                .expect("minecraft:block_entity_data is a namespaced component id"),
        )
    }

    /// The store the payload holds, clamped to this tier's capacity.
    fn held(&self, host: &mut dyn ServerHost) -> i32 {
        match self.handler().read(host) {
            Some(Tag::Compound(payload)) => {
                clamped_energy(self.tier, int(&Tag::Compound(payload), KEY_ENERGY))
            }
            _ => 0,
        }
    }

    /// Rewrite only the `energy` int, keeping the payload's block-entity type id.
    fn rewrite(&self, host: &mut dyn ServerHost, tx: &Transaction, energy: i32) -> bool {
        let mut payload = match self.handler().read(host) {
            Some(Tag::Compound(payload)) => payload,
            _ => Compound::new(),
        };
        payload.insert("id".into(), Tag::String(cell_type_id(self.tier).into()));
        payload.insert(KEY_ENERGY.into(), Tag::Int(energy));
        self.handler().write(host, tx, Some(Tag::Compound(payload)))
    }
}

impl EnergyHandler for CellItemEnergy {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        u32::try_from(self.held(host)).unwrap_or(0)
    }

    fn capacity(&self, _host: &mut dyn ServerHost) -> u32 {
        u32::try_from(self.tier.capacity()).unwrap_or(0)
    }

    fn insert(&self, host: &mut dyn ServerHost, tx: &Transaction, amount: u32) -> u32 {
        let held = self.held(host);
        let room = self.tier.capacity() - held;
        let moved = i32::try_from(amount).unwrap_or(i32::MAX).min(room).max(0);
        if moved > 0 && self.rewrite(host, tx, held + moved) {
            u32::try_from(moved).unwrap_or(0)
        } else {
            0
        }
    }

    fn extract(&self, host: &mut dyn ServerHost, tx: &Transaction, amount: u32) -> u32 {
        let held = self.held(host);
        let moved = i32::try_from(amount).unwrap_or(i32::MAX).min(held).max(0);
        if moved > 0 && self.rewrite(host, tx, held - moved) {
            u32::try_from(moved).unwrap_or(0)
        } else {
            0
        }
    }
}

/// One powercell tick (`PowerCellTileEntity.tickServer` → `sendOutEnergy`): for every face whose
/// mode is `OUTPUT`, offer up to the network's per-side budget to the block there, skipping
/// another powercell (cells share through the network, never by pushing into each other), and
/// drain what the neighbours accepted from the network, this cell first.
///
/// Returns whether the saved payload moved (the engine discards a tick's payload edits unless
/// the tick answers `Changed`).
pub(crate) fn tick_cell(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    tier: Tier,
    saved: &mut Tag,
) -> bool {
    let sides = read_sides_from(saved);
    if !sides.any_output() {
        return false;
    }
    let Some(level) = level else {
        return false;
    };
    let own = read_cell(saved, tier);
    let Some(mut network) = network_of(host, Some(level), pos, Some((tier, own.energy))) else {
        return false;
    };
    if !network_valid(network.len()) {
        return false;
    }
    let before = network.energies();
    let mut budget = network.stored();
    let per_face = u64::from(rf_per_tick(tier, network.len()));
    let mut moved = 0;
    for (face, direction) in Direction::ALL.into_iter().enumerate() {
        if sides.get(face) != SideMode::Output {
            continue;
        }
        if budget == 0 {
            break;
        }
        let normal = direction.normal();
        let target = [pos[0] + normal[0], pos[1] + normal[1], pos[2] + normal[2]];
        // Upstream: `if (!(te instanceof PowerCellTileEntity))` — a cell is never a push target.
        if cell_at(host, level, target).is_some() {
            continue;
        }
        let offer = u32::try_from(budget.min(per_face)).unwrap_or(0);
        if offer == 0 {
            continue;
        }
        let Some(handler) = level.capability(host, &ENERGY, target, Some(direction.opposite()))
        else {
            continue;
        };
        let received = host
            .transaction(|host, tx| -> Result<u32, ()> { Ok(handler.insert(host, tx, offer)) })
            .unwrap_or(0);
        let received = received.min(offer);
        budget -= u64::from(received);
        moved += received;
    }
    if moved == 0 {
        return false;
    }
    network.take(moved);
    let self_energy = network.cells[0].energy;
    let written = network.write(host, level, pos, &before);
    let self_changed = self_energy != own.energy;
    if self_changed {
        write_cell(saved, &network.cells[0]);
    }
    self_changed || written
}

/// A powercell's report line, as `/rftoolspower cell` and a click print it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn cell_line(
    pos: [i32; 3],
    tier: Tier,
    cell: &Cell,
    stored: u64,
    capacity: u64,
    cells: usize,
    sides: Sides,
    t: i64,
    nonce: Option<&str>,
) -> String {
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Power Cell at {},{},{}: tier={} local={}/{} network={}/{} cells={} sides={} t={t}{suffix}",
        pos[0],
        pos[1],
        pos[2],
        tier.suffix(),
        cell.energy,
        tier.capacity(),
        as_capability(stored),
        as_capability(capacity),
        cells,
        sides.names(),
    )
}

/// The powercell at `pos`, or [`NO_CELL`].
pub(crate) fn cell_status_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    let Some(tier) = block_id(&*host, level, pos).and_then(|id| Tier::of_block(&id)) else {
        return NO_CELL.to_owned();
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_CELL.to_owned();
    };
    let Some(saved) = entity.data(&*host) else {
        return NO_CELL.to_owned();
    };
    let saved = Tag::Compound(saved);
    let cell = read_cell(&saved, tier);
    let sides = read_sides_from(&saved);
    let (stored, capacity, cells) = network_of(host, Some(level), pos, None).map_or(
        (
            u64::try_from(cell.energy.max(0)).unwrap_or(0),
            u64::try_from(tier.capacity()).unwrap_or(0),
            1,
        ),
        |network| (network.stored(), network.capacity(), network.len()),
    );
    let t = level.game_time(&*host).unwrap_or(0);
    cell_line(pos, tier, &cell, stored, capacity, cells, sides, t, nonce)
}

/// Set one face of a cell (`PowerCellTileEntity.toggleMode`'s absolute form — the harness's
/// stand-in for the smart wrench the parent port does not carry). Answers the line a player
/// reads, including the refusal when the face or the mode is not one.
pub(crate) fn set_side(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    face_name: &str,
    mode_name: &str,
) -> String {
    if block_id(&*host, level, pos)
        .and_then(|id| Tier::of_block(&id))
        .is_none()
    {
        return NO_CELL.to_owned();
    }
    let Some(face) = dir_from_name(&face_name.to_ascii_lowercase()) else {
        return format!(
            "Power Cell at {},{},{}: unknown face '{face_name}' (down|up|north|south|west|east)",
            pos[0], pos[1], pos[2]
        );
    };
    let Some(mode) = SideMode::parse(mode_name) else {
        return format!(
            "Power Cell at {},{},{}: unknown mode '{mode_name}' (none|input|output)",
            pos[0], pos[1], pos[2]
        );
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_CELL.to_owned();
    };
    let Some(saved) = entity.data(&*host) else {
        return NO_CELL.to_owned();
    };
    let mut saved = Tag::Compound(saved);
    let mut sides = read_sides_from(&saved);
    if !sides.set(face_index(face), mode) {
        return format!(
            "Power Cell at {},{},{}: unknown face '{face_name}' (down|up|north|south|west|east)",
            pos[0], pos[1], pos[2]
        );
    }
    write_sides(&mut saved, sides);
    if let Tag::Compound(data) = saved {
        let _ = entity.replace_data(host, data);
    }
    let _ = entity.set_changed(&mut *host);
    format!(
        "Power Cell side at {},{},{}: {} {} (sides={})",
        pos[0],
        pos[1],
        pos[2],
        dir_name(face),
        mode.name(),
        sides.names()
    )
}

/// A click on a cell reads its status in the action bar (there is no GUI in this slice), so the
/// block's own menu never opens.
pub(crate) fn cell_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    Tier::of_block(&block_id(&*host, level, click.pos)?)?;
    let line = cell_status_line(host, level, click.pos, None);
    if let Some(player) = host.player(click.player) {
        let _ = player.action_bar(host, Text::literal(line));
    }
    Some(InteractionResult::Success)
}

/// A powercell: it ticks to push out of its OUTPUT faces, and a click reads it.
pub(crate) struct CellPart {
    tier: Tier,
}

#[mod_api::horizon_part]
impl BlockPart for CellPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        cell_click(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        cell_click(host, event.click)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CellPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound — no FE, every face `NONE`
    /// (`PowerCellTileEntity.modes`), which is why a fresh cell takes nothing in.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: the cell ticks its OUTPUT faces. Never clear a value an earlier
    /// mod set.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: push out of every OUTPUT face, the network paying for it.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = in_place_level(host);
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_cell(host, level, pos, self.tier, &mut saved);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// A powercell item's Part: clamp what a placed item's `block_entity_data` restored to the
/// block's own tier (`PowerCellBlock.setPlacedBy` reads the item's energy; a doctored one is
/// clamped here).
pub(crate) struct CellItemPart;

#[mod_api::horizon_part]
impl ItemPart for CellItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(level) = event
            .placer
            .and_then(|player| player.level(&*host))
            .or_else(|| in_place_level(host))
        else {
            return;
        };
        let Some(tier) = block_id(&*host, level, event.pos).and_then(|id| Tier::of_block(&id))
        else {
            return;
        };
        let Some(entity) = host.block_entity(level, event.pos) else {
            return;
        };
        let Some(saved) = entity.data(&*host) else {
            return;
        };
        let mut saved = Tag::Compound(saved);
        let cell = read_cell(&saved, tier);
        if cell.energy == int(&saved, KEY_ENERGY) {
            return;
        }
        write_cell(&mut saved, &cell);
        if let Tag::Compound(data) = saved {
            let _ = entity.replace_data(host, data);
        }
    }
}

// ---------------------------------------------------------------------------
// The click
// ---------------------------------------------------------------------------

/// A right click on the generator: there is no GUI in this slice, so the click inserts one fuel
/// item (upstream's fuel slot) and an empty hand reads the status. The click is always claimed, so
/// the furnace template never opens its own menu and a refused item is never placed.
pub(crate) fn generator_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    if block_id(&*host, level, click.pos).as_deref() != Some(GENERATOR) {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        // An empty hand opens the generator's menu (upstream's `useWithoutItem` opens its GUI).
        // When there is no menu to open (no block entity, no connection, a cancelled open) the
        // click still reads the machine out.
        if let Some(entity) = host.block_entity(level, click.pos)
            && let Some(player) = host.player(click.player)
            && player.open_menu(&mut *host, entity).unwrap_or(false)
        {
            return Some(InteractionResult::Success);
        }
        let line = status_line(host, level, click.pos, None);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    let held_id = item_id(&*host, held);
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    // Upstream's container accepts only a valid fuel in slot 0 and only an energy item in slot 1
    // (`EnergyTools.isEnergyItem`); this port asks the item's own capability, plus its own infusion
    // component for slot 2 (the gap-3 carrier). A stone answers none of the three, so the click
    // changes nothing and the stone stays in the hand.
    let slot = if Fuel::of(&held_id).is_some() {
        FUEL_SLOT
    } else if held.get(&Infusable).is_some() {
        UPGRADE_SLOT
    } else if hand.capability(host, &mod_api::ITEM_ENERGY).is_some() {
        CHARGE_SLOT
    } else {
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(format!("{held_id} is not a fuel")));
        }
        return Some(InteractionResult::Success);
    };
    insert_from_hand(host, level, click.pos, held, &hand, slot);
    Some(InteractionResult::Success)
}

/// Insert as much of the held fuel as the slot takes, and take exactly that from the hand, in one
/// transaction (a creative player's hand gives without losing any).
pub(crate) fn insert_from_hand(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
    slot: usize,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        let key = held.item();
        let limit = host.max_stack_size(key).unwrap_or(DEFAULT_STACK);
        let existing = entity.item_slot(&*host, slot as u32).ok().flatten();
        // The slot keeps the stack it already holds; an inserted stack is the caller's own stack
        // (components and damage included), never rebuilt from an id and a count.
        let (inserted, after) = match existing {
            None => {
                let count = held.count().min(limit);
                let mut after = held.clone();
                after.set_count(count).map_err(|_| ())?;
                (count, after)
            }
            Some(existing) if existing.is_stackable_with(held) => {
                let room = limit.saturating_sub(existing.count());
                let count = held.count().min(room);
                let mut after = existing;
                let merged = after.count().saturating_add(count);
                after.set_count(merged).map_err(|_| ())?;
                (count, after)
            }
            // A different item, or the same item with a different component patch, is not a
            // compatible merge: a plain coal must not swallow a component-bearing one.
            Some(_) => (0, held.clone()),
        };
        if inserted == 0 {
            return Ok(0);
        }
        // Take from the hand first and require the full amount: a hand that cannot supply what
        // the slot would take aborts the transaction, so the slot never gains items the player
        // did not pay for.
        let taken = hand.extract(&mut *host, tx, &ItemResource::of(held), inserted);
        if taken != inserted {
            return Err(());
        }
        entity
            .set_item_slot(&mut *host, tx, slot as u32, Some(after))
            .map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(inserted)
    })
    .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// A broken generator keeps its store
// ---------------------------------------------------------------------------

/// `saved` tagged as the block entity type's data, under the vanilla component's name: the patch
/// a broken block's drop carries (upstream's loot table copies its components; this is the
/// vanilla carrier, and `TypedEntityData.loadInto` only loads a payload whose `id` names the type).
pub(crate) fn entity_data_patch(saved: &Compound, type_id: &str) -> Compound {
    let mut payload = saved.clone();
    payload.insert("id".into(), Tag::String(type_id.into()));
    let mut patch = Compound::new();
    patch.insert(BLOCK_ENTITY_DATA.into(), Tag::Compound(payload));
    patch
}

/// The cell2 result's component patch: the centre cell1 item's patch with
/// its block-entity payload retagged to the cell2 type, so placing the
/// result restores the copied store (and a payload of another type is
/// ignored, as at every placement). A centre with no payloadcopies an
/// empty patch — the result is a plain, unseeded cell2.
pub(crate) fn cell2_result_patch(centre_patch: &Compound) -> Compound {
    cell_result_patch(centre_patch, CELL2_TYPE_ID)
}

/// [`cell2_result_patch`] generalised by target type: the centre patch with
/// its block-entity payload retagged to `type_id` (the result tier's own
/// type, so placing the result restores the copied store). A centre with
/// no payload copies an empty patch — a plain result.
pub(crate) fn cell_result_patch(centre_patch: &Compound, type_id: &str) -> Compound {
    let mut patch = centre_patch.clone();
    if let Some(Tag::Compound(payload)) = Tag::Compound(patch.clone()).get(BLOCK_ENTITY_DATA) {
        let mut payload = payload.clone();
        payload.insert("id".into(), Tag::String(type_id.into()));
        patch.insert(BLOCK_ENTITY_DATA.into(), Tag::Compound(payload));
    }
    patch
}

/// The fuel keys a broken generator's payload carries beside its store
/// (slice 31, Gaps item 8): the fuel slot's contents, when it held any.
const KEY_FUEL_ID: &str = "fuel_id";
const KEY_FUEL_COUNT: &str = "fuel_count";

/// The charge and infusion slots' keys (slice 34, Gaps item 8's remainder):
/// each slot's whole stack, encoded by the engine's own item-storage codec
/// (`ItemStack::to_saved_nbt`), so the cell's FE and the carrier's infused
/// level travel beside the store.
const KEY_CHARGE_ITEM: &str = "charge_item";
const KEY_CARRIER_ITEM: &str = "carrier_item";

/// The patch a broken generator's drop carries: its saved compound (the
/// store) plus, when the fuel slot held fuel, the fuel payload keys —
/// tagged with the generator's block entity type, as every carrier here.
pub(crate) fn generator_drop_patch(saved: &Compound, fuel: Option<(&str, u32)>) -> Compound {
    let mut payload = saved.clone();
    if let Some((id, count)) = fuel {
        payload.insert(KEY_FUEL_ID.into(), Tag::String(id.into()));
        payload.insert(KEY_FUEL_COUNT.into(), Tag::Int(count as i32));
    }
    entity_data_patch(&payload, GENERATOR_TYPE_ID)
}

/// The components a broken blazing generator's item carries: upstream's loot
/// `copy_components` of `mcjtylib:item_energy` and `mcjtylib:infusable`. The store rides as
/// `block_entity_data` (the carrier the pin applies at placement) and the infusion as this
/// port's own `rftoolspower:infusable_data`, which `apply_placed_infusion` reads back. None when
/// the machine carries neither.
pub(crate) fn blazing_drop_patch(saved: &Compound) -> Option<Compound> {
    let saved = Tag::Compound(saved.clone());
    let energy = int(&saved, KEY_ENERGY);
    let infused = int_or(&saved, KEY_INFUSABLE_SAVED, 0).clamp(0, MAX_INFUSE);
    if energy == 0 && infused == 0 {
        return None;
    }
    let mut patch = Compound::new();
    if energy != 0 {
        let mut payload = Compound::new();
        payload.insert(KEY_ENERGY.into(), Tag::Int(energy));
        patch = entity_data_patch(&payload, BLAZING_TYPE_ID);
    }
    if infused != 0 {
        patch.insert(INFUSABLE_DATA.into(), Infusable.encode(infused));
    }
    Some(patch)
}

/// The components a broken blazing agitator's item carries: upstream's loot `copy_components`
/// of `mcjtylib:item_energy`, `rftoolspower:agitator_data` and `mcjtylib:infusable`. The store
/// and the nine locks ride as the block entity payload (the carrier the pin applies at
/// placement), the rods in the box do not (the engine keeps container items apart from it), and
/// the infusion rides as this port's own `rftoolspower:infusable_data`, which
/// [`apply_placed_infusion`] reads back. None when the machine carries none of them.
pub(crate) fn agitator_drop_patch(saved: &Compound) -> Option<Compound> {
    let state = read_agitator(&Tag::Compound(saved.clone()));
    let infused = state.infused.clamp(0, MAX_INFUSE);
    let carries_data = state.energy != 0 || state.locks.iter().any(|locked| *locked);
    if !carries_data && infused == 0 {
        return None;
    }
    let mut patch = if carries_data {
        entity_data_patch(saved, AGITATOR_TYPE_ID)
    } else {
        Compound::new()
    };
    if infused != 0 {
        patch.insert(INFUSABLE_DATA.into(), Infusable.encode(infused));
    }
    Some(patch)
}

/// The saved block-entity type a broken cell's item names, by tier (`PowerCellModule`'s per-tier
/// block entity registration, which the vanilla `block_entity_data` carrier must match).
fn cell_type_id(tier: Tier) -> &'static str {
    match tier {
        Tier::One => CELL1_TYPE_ID,
        Tier::Two => CELL2_TYPE_ID,
        Tier::Three => CELL3_TYPE_ID,
    }
}

/// `Hooks::block_drops`: a broken generator keeps its store on its own item, so a player who breaks
/// a burning or charged generator and places it again does not lose the FE or the burn; a monitor
/// keeps its configured alarm band the same way (upstream's `ITEM_POWER_MONITOR_DATA`), and a
/// powercell keeps its own local store (upstream's `copy_components` of `item_energy` — the face
/// modes are client data and do not travel).
pub(crate) fn on_block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
    let Some(block) = level.state_block(event.state) else {
        return Flow::Continue;
    };
    let Some(entity) = event.block_entity else {
        return Flow::Continue;
    };
    let Some(saved) = level.block_entity_data(entity) else {
        return Flow::Continue;
    };
    let patch = if let Some(tier) = Tier::of_block(block) {
        let cell = read_cell(&Tag::Compound(saved), tier);
        if cell.energy == 0 {
            return Flow::Continue;
        }
        let mut payload = Compound::new();
        payload.insert(KEY_ENERGY.into(), Tag::Int(cell.energy));
        entity_data_patch(&payload, cell_type_id(tier))
    } else if let Some(tier) = DimTier::of_block(block) {
        // Upstream's `DimensionalCellModule` loot copies `ITEM_DIMENSIONAL_CELL_DATA` (the
        // `DimensionalCellData` record `{energy, totalInserted, totalExtracted, networkId}`) and
        // `getDrops` writes the store into it. The two lifetime counters are statistics; the two
        // fields that change behaviour are the store and the channel, so this port carries those on
        // `minecraft:block_entity_data`, tagged with the cell's own block entity type.
        let Some(patch) = dim_drop_compound(tier, &Tag::Compound(saved.clone())) else {
            return Flow::Continue;
        };
        // At this pin a broken dimensional cell's loot table is not applied: a fresh cell breaks
        // with only its card's container drop and no cell item, while `/loot spawn` of the same
        // table produces one (measured 2026-11-24). Restore the missing block drop here — the hook
        // contract explicitly allows adding drops — so the item its store rides on really drops.
        if let Some(key) = DIM_ITEM_KEYS
            .lock()
            .expect("dimensional cell item keys lock poisoned")
            .get(block)
            .copied()
            && !event.drops.iter().any(|drop| drop.stack.item() == key)
        {
            let mut stack = ItemStack::of(key);
            let _ = stack.apply_components(&patch);
            event.drops.push(ItemDrop::new(
                stack,
                [
                    event.pos.x as f64 + 0.5,
                    event.pos.y as f64 + 0.5,
                    event.pos.z as f64 + 0.5,
                ],
                [0.0, 0.0, 0.0],
                0,
            ));
        }
        patch
    } else if block == GENERATOR {
        // The fuel slot rides too (slice 31, Gaps item 8): the tick mirrors
        // slot 0's id+count into the saved compound, so it is already here
        // beside the store. An idle generator with no fuel still drops
        // plain, as before.
        let fuel = match Tag::Compound(saved.clone()).get(KEY_FUEL_ID) {
            Some(Tag::String(id)) => {
                let id = id.to_string_lossy();
                crate::runtime::fuel_restored(
                    &id,
                    int(&Tag::Compound(saved.clone()), KEY_FUEL_COUNT),
                )
                .map(|(item, count)| (item.to_string(), count))
            }
            _ => None,
        };
        let carried_payload = Tag::Compound(saved.clone());
        if !crate::runtime::carried(&read_generator(&carried_payload))
            && fuel.is_none()
            && carried_payload.get(KEY_CHARGE_ITEM).is_none()
            && carried_payload.get(KEY_CARRIER_ITEM).is_none()
        {
            return Flow::Continue;
        }
        generator_drop_patch(
            &saved,
            fuel.as_ref().map(|(item, count)| (item.as_str(), *count)),
        )
    } else if block == MONITOR {
        // An unconfigured monitor has nothing worth carrying; a configured band does.
        let state = read_monitor(&Tag::Compound(saved.clone()));
        if !Monitor::band_set(state.minimum, state.maximum) {
            return Flow::Continue;
        }
        entity_data_patch(&saved, MONITOR_TYPE_ID)
    } else if block == ENDERGENIC {
        // Upstream's loot copies `mcjtylib:item_energy` only: the store travels, the charging
        // state and the link do not.
        let energy = int(&Tag::Compound(saved.clone()), KEY_ENERGY);
        if energy == 0 {
            return Flow::Continue;
        }
        let mut payload = Compound::new();
        payload.insert(KEY_ENERGY.into(), Tag::Int(energy));
        entity_data_patch(&payload, ENDERGENIC_TYPE_ID)
    } else if block == BLAZING {
        let Some(patch) = blazing_drop_patch(&saved) else {
            return Flow::Continue;
        };
        patch
    } else if block == AGITATOR {
        let Some(patch) = agitator_drop_patch(&saved) else {
            return Flow::Continue;
        };
        patch
    } else if block == INFUSER {
        // Upstream's loot copies `mcjtylib:item_energy` and `mcjtylib:item_inventory`: only the
        // store travels here (the counter is a live field upstream and the slots' items are the
        // engine's container, not this payload).
        let energy = int(&Tag::Compound(saved.clone()), KEY_ENERGY);
        if energy == 0 {
            return Flow::Continue;
        }
        let mut payload = Compound::new();
        payload.insert(KEY_ENERGY.into(), Tag::Int(energy));
        entity_data_patch(&payload, INFUSER_TYPE_ID)
    } else if block == ENDER_MONITOR {
        // Upstream's mode rides on the block's item (`EnderMonitorData` on the dropped stack):
        // the configured mode travels, the default one has nothing worth carrying, and the
        // readout's counters are this port's own so they stay on the block.
        let mode = read_ender_monitor(&Tag::Compound(saved)).mode;
        if mode == MonitorMode::LostPearl {
            return Flow::Continue;
        }
        let mut payload = Compound::new();
        payload.insert(KEY_MONITOR_MODE.into(), Tag::String(mode.saved().into()));
        entity_data_patch(&payload, ENDER_MONITOR_TYPE_ID)
    } else {
        return Flow::Continue;
    };
    // The block's loot is the block itself, so its data goes on every drop the table made.
    for drop in event.drops.iter_mut() {
        let _ = drop.stack.apply_components(&patch);
    }
    Flow::Continue
}

/// `Hooks::break_block`: empty the coal generator's live container slots before the engine
/// removes it.
///
/// At Horizon ee172b7 the removal fallback (`horizon-world` `removal::pre_remove`) reads the
/// block's template class: the generator rides the `minecraft:furnace` template
/// (`Class::AbstractFurnace`), so despite the registered `block_container_keeps_contents` the
/// fallback still spills the first three block-entity slots on break. The tick already mirrors
/// the fuel, charge and carrier stacks into the saved compound that [`on_block_drops`] puts on
/// the dropped item, so the live slots are cleared here and the removal finds nothing to scatter
/// (the `functionalstorage` ee172b7 precedent).
pub(crate) fn on_break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
    if event.cancelled {
        return Flow::Continue;
    }
    let block = event.state.block().id(&*host);
    if block != GENERATOR {
        return Flow::Continue;
    }
    let dimension = host.dimension().to_owned();
    let Some(level) = host.level(&dimension) else {
        return Flow::Continue;
    };
    let Some(entity) = host.block_entity(level, event.pos) else {
        return Flow::Continue;
    };
    let outcome: Result<(), ()> = host.transaction(|host, tx| {
        for slot in 0..SLOTS {
            let _ = entity.set_item_slot(host, tx, slot as u32, None);
        }
        Ok(())
    });
    let _ = outcome;
    Flow::Continue
}

/// The generator item's Part: clamp what a placed item's `block_entity_data` restored. The engine
/// applies the whole saved compound, including values a stale or edited item could carry.
pub(crate) struct GeneratorItemPart;

#[mod_api::horizon_part]
impl ItemPart for GeneratorItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(level) = event
            .placer
            .and_then(|player| player.level(&*host))
            .or_else(|| in_place_level(host))
        else {
            return;
        };
        if block_id(&*host, level, event.pos).as_deref() != Some(GENERATOR) {
            return;
        }
        let Some(entity) = host.block_entity(level, event.pos) else {
            return;
        };
        let Some(saved) = entity.data(&*host) else {
            return;
        };
        let mut saved = Tag::Compound(saved);
        let current = read_generator(&saved);
        let clamped = restored(current.energy, current.burn as i32, current.burn_max as i32);
        if clamped == current {
            return;
        }
        // The same isWorking() the tick mirrors: burning AND enabled by the mode and signal.
        let enabled =
            read_redstone_mode(&saved).enabled(power_at(&*host, Some(level), event.pos) > 0);
        write_generator(&mut saved, &clamped);
        if let Tag::Compound(data) = saved {
            let _ = entity.replace_data(host, data);
        }
        mirror_lit(host, event.pos, clamped.lit(enabled));
    }
}

/// The monitor item's Part: clamp what a placed item's `block_entity_data` restored.
pub(crate) struct MonitorItemPart;

#[mod_api::horizon_part]
impl ItemPart for MonitorItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(level) = event
            .placer
            .and_then(|player| player.level(&*host))
            .or_else(|| in_place_level(host))
        else {
            return;
        };
        if block_id(&*host, level, event.pos).as_deref() != Some(MONITOR) {
            return;
        }
        let Some(entity) = host.block_entity(level, event.pos) else {
            return;
        };
        let Some(saved) = entity.data(&*host) else {
            return;
        };
        let mut saved = Tag::Compound(saved);
        let current = read_monitor(&saved);
        let clamped = Monitor::restored(
            current.level,
            current.minimum,
            current.maximum,
            current.alarm,
            current.counter,
        );
        if clamped == current {
            return;
        }
        write_monitor(&mut saved, &clamped);
        if let Tag::Compound(data) = saved {
            let _ = entity.replace_data(host, data);
        }
        mirror_monitor(host, level, event.pos, &clamped);
    }
}

/// A click on a monitor reads its status in the action bar (there is no GUI in this slice), so
/// the furnace template's own menu never opens.
pub(crate) fn monitor_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    if block_id(&*host, level, click.pos).as_deref() != Some(MONITOR) {
        return None;
    }
    // An empty-handed right click opens the monitor's GUI (upstream's `useWithoutItem`); when
    // there is no menu to open (no block entity, no connection, a cancelled open) the click
    // still reads the machine out in the action bar.
    if let Some(entity) = host.block_entity(level, click.pos)
        && let Some(player) = host.player(click.player)
        && player.open_menu(&mut *host, entity).unwrap_or(false)
    {
        return Some(InteractionResult::Success);
    }
    let line = monitor_status_line(host, level, click.pos, None);
    if let Some(player) = host.player(click.player) {
        let _ = player.action_bar(host, Text::literal(line));
    }
    Some(InteractionResult::Success)
}

/// The Power Monitor: it ticks every 20 ticks against the block it faces and answers redstone on
/// its display side.
pub(crate) struct MonitorPart;

#[mod_api::horizon_part]
impl BlockPart for MonitorPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        monitor_click(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        monitor_click(host, event.click)
    }

    /// The placer's look sets the read side; the display is opposite it.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        monitor_placement(level, event)
    }

    /// The alarm's 15 on the display side.
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        monitor_signal(level, event);
    }

    /// A monitor answers the signal query, so wire connects to it.
    fn is_signal_source(&self, level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        monitor_signal_source(level, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for MonitorPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound; the tick fills it.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: it ticks. Never clear a value an earlier mod set.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: count the observation window down, then read the block it faces.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = in_place_level(host);
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let mut changed = tick_monitor(host, level, pos, &mut saved);
        let state = read_monitor(&saved);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        // The menu's data slots: the screen's sliders draw them and `monitorui` prints them.
        // The wire's values are shorts, so the band is sent as its percentages (0..100).
        let data = state.menu_data().to_vec();
        if event.entity.data != data {
            event.entity.data = data;
            changed = true;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    /// The monitor's 256 x 50 screen with its two band sliders.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(monitor_screen())
    }

    /// The two sliders and their `%` labels, drawn from the menu's data slots.
    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let origin = event.origin;
        let values = event.data;
        event.draw.text(
            "Power Monitor",
            [origin[0] + 8.0, origin[1] + 3.0],
            LABEL,
            false,
        );
        for (index, track) in MONITOR_TRACKS.iter().enumerate() {
            let band = Band::ALL[index];
            let shown = values.get(band.data_index()).copied().unwrap_or(0);
            draw_band(event.draw, origin, *track, band, shown.clamp(0, BAND_MAX));
        }
        let shown_level = event.data.first().copied().unwrap_or(0);
        event.draw.text(
            &format!("Level: {shown_level}"),
            [origin[0] + 8.0, origin[1] + 41.0],
            LABEL,
            false,
        );
    }

    /// A press on a slider track becomes its menu button id.
    fn screen_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.right {
            return None;
        }
        band_at(event.at).map(|(band, value)| band_button(band, value))
    }

    /// The server side of a slider press: the band is written from the button id.
    fn menu_button(&self, _host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some((band, value)) = band_button_value(event.context.id) else {
            return;
        };
        let before = read_monitor(&Tag::Compound(event.entity.nbt.clone()));
        let after = before.clone().with_band(band, value);
        if after == before {
            return;
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        write_monitor(&mut saved, &after);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        // The screen redraws from the data slots: write them with the band, not a tick later.
        event.entity.data = after.menu_data().to_vec();
    }
}

/// The monitor's menu Part: its one slot is inert (nothing may go in).
pub(crate) struct MonitorMenuPart;

#[mod_api::horizon_part]
impl MenuPart for MonitorMenuPart {
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != POWER_MONITOR_MENU || event.container != MenuContainer::Main {
            return;
        }
        if event.slot == 0 {
            // The one slot exists only because the menu format demands one: nothing goes in.
            event.may_place = false;
        }
    }
}

/// The Power Level: it ticks, reads the block it faces and answers its ratio on the display face.
pub(crate) struct PowerLevelPart;

#[mod_api::horizon_part]
impl BlockPart for PowerLevelPart {
    /// The placer's look sets the display face.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        power_level_placement(level, event)
    }

    /// The ratio on the display side.
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        power_level_signal(level, event);
    }

    /// A power level answers the signal query, so wire connects to it.
    fn is_signal_source(&self, level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        power_level_signal_source(level, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PowerLevelPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound; the tick fills it.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: it ticks. Never clear a value an earlier mod set.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: count the window down, then read the block it faces.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = in_place_level(host);
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_power_level(host, level, pos, &mut saved);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

// ---------------------------------------------------------------------------
// The blazing generator (`BlazingGeneratorTileEntity`, `BlazingRod`, `BlazingRodData`)
// ---------------------------------------------------------------------------

/// `rftoolspower:blazing_generator` (`BlazingModule.BLAZING_GENERATOR`).
pub(crate) const BLAZING: &str = "rftoolspower:blazing_generator";
/// Its block entity type, named apart from its block for the reason [`GENERATOR_TYPE`] is.
const BLAZING_TYPE: &str = "blazing_generator_block_entity";
/// That type's registry id, which a broken generator's payload names.
const BLAZING_TYPE_ID: &str = "rftoolspower:blazing_generator_block_entity";
/// `rftoolspower:blazing_rod` (`BlazingModule.BLAZING_ROD`) — a pure item, carried as content.
pub(crate) const BLAZING_ROD: &str = "rftoolspower:blazing_rod";
/// The blazing generator's menu type
/// (`data/rftoolspower/horizon/menu/blazing_generator_menu.json`): the four rod slots upstream's
/// `ContainerFactory` declares plus the six data slots the screen draws (the bar's
/// `[energy/32, capacity/32]` and the four rate labels).
pub(crate) const BLAZING_MENU: &str = "rftoolspower:blazing_generator_menu";
/// Upstream's `GuiBlazingGenerator` window (`blazing_generator.gui`'s `size(180, 152)`).
const BLAZING_SCREEN: [f32; 2] = [180.0, 152.0];
/// The energy bar's frame in the screen (`energybar { hint(165,7,8,38) }`).
const BLAZING_BAR: [f32; 4] = [165.0, 7.0, 8.0, 38.0];
/// The bar's filled height in GUI pixels.
const BLAZING_BAR_HEIGHT: i32 = 38;
/// The redstone widget's rectangle (`redstone { hint(155, 44, 16, 16) }`).
const BLAZING_REDSTONE: [f32; 4] = [155.0, 44.0, 16.0, 16.0];
/// The four rate labels' top-left corners, in slot order: `gen0` (30,7), `gen1` (102,7),
/// `gen2` (30,43), `gen3` (102,43) from `blazing_generator.gui`.
const BLAZING_GEN0: [f32; 2] = [30.0, 7.0];
const BLAZING_GEN1: [f32; 2] = [102.0, 7.0];
const BLAZING_GEN2: [f32; 2] = [30.0, 43.0];
const BLAZING_GEN3: [f32; 2] = [102.0, 43.0];
/// The mod's own item component (`BlazingModule.ITEM_BLAZING_ROD_DATA`), the rod's whole data.
const ROD_DATA: &str = "rftoolspower:blazing_rod_data";
/// The block's `working` state (`BlazingGeneratorTileEntity.WORKING`), mirrored from the tick.
const KEY_WORKING: &str = "working";
/// The per-slot saved fields, under upstream's own keys (`rftMax{i}`, `rft{i}`, `ticks{i}`).
const KEY_RFT_MAX: &str = "rftMax";
const KEY_RFT: &str = "rft";
const KEY_ROD_TICKS: &str = "ticks";
/// What a read where no blazing generator stands answers.
const NO_BLAZING: &str = "No RFTools Power blazing generator there.";
/// The rod slot the readout and the click name first.
const ROD_SLOT_FIRST: usize = 0;

/// `rftoolspower:infusable_data`: this port's own int component, the analogue of McJtyLib's
/// `ITEM_INFUSABLE` record. A bare int and a compound `{infused: N}` are both accepted so a
/// `/give` can carry either spelling; an out-of-range value is clamped to the javadoc's 0…256.
struct Infusable;

impl Component for Infusable {
    type Value = i32;

    fn id(&self) -> &str {
        INFUSABLE_DATA
    }

    fn decode(&self, value: &Tag) -> Option<i32> {
        let raw = match value {
            Tag::Int(n) => *n,
            Tag::Long(n) => i32::try_from(*n).unwrap_or(0),
            Tag::Compound(_) => int_or(value, KEY_INFUSED, 0),
            _ => return None,
        };
        Some(raw.clamp(0, MAX_INFUSE))
    }

    fn encode(&self, value: i32) -> Tag {
        Tag::compound([(KEY_INFUSED, Tag::Int(value.clamp(0, MAX_INFUSE)))])
    }
}

/// The infusion level a carrier stack holds; 0 when it carries no component.
fn infused_of(stack: &ItemStack) -> i32 {
    stack.get(&Infusable).unwrap_or(0)
}

/// `rftoolspower:blazing_rod_data`: the rod's `{steps, time, quality, duration}`, the component
/// `BlazingRodData`'s own codec writes.
struct RodData;

impl Component for RodData {
    type Value = Rod;

    fn id(&self) -> &str {
        ROD_DATA
    }

    /// A field that is absent or of another type keeps the default row's value, which is what
    /// upstream's `getOrDefault(…, BlazingRodData.DEFAULT)` answers for a stack without data.
    fn decode(&self, value: &Tag) -> Option<Rod> {
        if !matches!(value, Tag::Compound(_)) {
            return None;
        }
        let default = Rod::default();
        Some(Rod {
            steps: number(value, "steps").map_or(default.steps, |steps| steps as i32),
            time: number(value, "time").unwrap_or(default.time),
            quality: number(value, "quality").unwrap_or(default.quality),
            duration: number(value, "duration").unwrap_or(default.duration),
        })
    }

    /// Upstream's codec: an int `steps` and three floats.
    fn encode(&self, rod: Rod) -> Tag {
        Tag::compound([
            ("steps", Tag::Int(rod.steps)),
            ("time", Tag::Float(rod.time.to_bits())),
            ("quality", Tag::Float(rod.quality.to_bits())),
            ("duration", Tag::Float(rod.duration.to_bits())),
        ])
    }
}

/// A numeric component field, whatever numeric NBT type the item carries (`60000` is an int in
/// SNBT, `60000.0f` a float; upstream's codec takes both).
#[expect(
    clippy::cast_precision_loss,
    reason = "upstream's BlazingRodData fields are floats; a rod's numbers are small"
)]
fn number(saved: &Tag, key: &str) -> Option<f32> {
    match saved.get(key)? {
        Tag::Float(bits) => Some(f32::from_bits(*bits)),
        // A `Double` carries f64 *bits*, not a value (the slice-8 leg read a 0.05 clock as
        // 4.58e18 ticks when this arm cast the raw bits).
        Tag::Double(bits) => Some(f64::from_bits(*bits) as f32),
        Tag::Int(value) => Some(*value as f32),
        Tag::Long(value) => Some(*value as f32),
        _ => None,
    }
}

/// The rod a stack carries, its default row when it carries none.
fn rod_of(stack: &ItemStack) -> Rod {
    stack.get(&RodData).unwrap_or_default()
}

/// Write the rod back onto its stack; false when the game refused the patch.
fn set_rod(stack: &mut ItemStack, rod: Rod) -> bool {
    stack.set(&RodData, rod).is_ok()
}

/// Register the mod's own item component with the game before content loads
/// (`BlazingModule.ITEM_BLAZING_ROD_DATA`): the game installs the name, so a rod's patch survives
/// a `/give`, a save and a reload instead of being dropped as an unknown component.
pub(crate) fn declare_component(types: &mut Vec<String>) {
    if !types.iter().any(|known| known == ROD_DATA) {
        types.push(ROD_DATA.to_owned());
    }
    if !types.iter().any(|known| known == INFUSABLE_DATA) {
        types.push(INFUSABLE_DATA.to_owned());
    }
    if !types.iter().any(|known| known == POWERCARD_DATA) {
        types.push(POWERCARD_DATA.to_owned());
    }
}

/// A saved float, 0 when absent or of another type.
fn float(saved: &Tag, key: &str) -> f32 {
    number(saved, key).unwrap_or(0.0)
}

/// Write one float into a saved compound.
fn set_float(saved: &mut Tag, key: &str, value: f32) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::Float(value.to_bits()));
    }
}

/// The generator's saved state: its store, its four slots and its redstone mode (upstream's
/// `loadAdditional` plus McJtyLib's `BaseBEData.rsMode`).
pub(crate) fn read_blazing(saved: &Tag) -> Blazing {
    let mut blazing = Blazing {
        energy: clamp_blazing(int(saved, KEY_ENERGY)),
        rs_mode: read_redstone_mode(saved),
        // `DefaultInfusable.load(tag, "infusable")`: the level is an int 0..maxInfuse.
        infused: int_or(saved, KEY_INFUSABLE_SAVED, 0).clamp(0, MAX_INFUSE),
        ..Blazing::default()
    };
    for slot in 0..BLAZING_SLOTS {
        blazing.slots[slot] = BlazingSlot {
            max: int(saved, &format!("{KEY_RFT_MAX}{slot}")),
            rft: float(saved, &format!("{KEY_RFT}{slot}")),
            ticks: int(saved, &format!("{KEY_ROD_TICKS}{slot}")),
        };
    }
    blazing
}

/// Write the generator's state back (`saveAdditional`).
pub(crate) fn write_blazing(saved: &mut Tag, state: &Blazing) {
    set_int(saved, KEY_ENERGY, state.energy);
    write_redstone_mode(saved, state.rs_mode);
    // `DefaultInfusable.save(tag, "infusable")`.
    set_int(saved, KEY_INFUSABLE_SAVED, state.infused);
    for (slot, slot_state) in state.slots.iter().enumerate() {
        set_int(saved, &format!("{KEY_RFT_MAX}{slot}"), slot_state.max);
        set_float(saved, &format!("{KEY_RFT}{slot}"), slot_state.rft);
        set_int(saved, &format!("{KEY_ROD_TICKS}{slot}"), slot_state.ticks);
    }
}

/// The generator's container: four rod slots every face reaches, insert-only, one item each, and
/// the menu upstream's `DefaultContainerProvider` opens.
pub(crate) fn blazing_container() -> ModContainer {
    ModContainer {
        slots: BLAZING_SLOTS,
        faces: std::array::from_fn(|_| (0..BLAZING_SLOTS).collect()),
        inputs: (0..BLAZING_SLOTS).collect(),
        outputs: vec![],
        menu: Some(BLAZING_MENU.to_owned()),
    }
}

/// The generator's buffer: upstream's `GenericEnergyStorage(this, false, 1000000, 0)` — it
/// stores, takes nothing in and gives nothing out through the capability (`extractEnergy` is 0
/// upstream too; the generator pushes on its own tick).
pub(crate) fn blazing_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: BLAZING_CAPACITY,
        max_insert: 0,
        max_extract: 0,
        insert_faces: [false; 6],
        extract_faces: [false; 6],
    }
}

/// The blazing generator's screen: upstream's `GuiBlazingGenerator` window, its four rod slots at
/// the `ContainerFactory` pixels and the player inventory at (10, 70).
pub(crate) fn blazing_screen() -> Screen {
    Screen {
        width: BLAZING_SCREEN[0],
        height: BLAZING_SCREEN[1],
        slots: vec![
            screen_slot([10.0, 7.0]),
            screen_slot([82.0, 7.0]),
            screen_slot([10.0, 43.0]),
            screen_slot([82.0, 43.0]),
        ],
        inventory_x: 10.0,
        inventory_y: 70.0,
        own_labels: false,
        own_background: false,
        ..Screen::default()
    }
}

/// The GUI line for `/rftoolspower blazeui`: the menu's data slots as the screen draws them (the
/// bar in short units scaled back to FE, the four rate labels and the redstone widget's mode).
pub(crate) fn blaze_ui_text(pos: [i32; 3], data: &[i32], t: i64, nonce: Option<&str>) -> String {
    let energy = data.first().copied().unwrap_or(0).max(0) * MENU_SCALE;
    let capacity = data.get(1).copied().unwrap_or(0).max(0) * MENU_SCALE;
    let rates = blazing_rates(data);
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Blazing Generator GUI at {},{},{}: energy={energy} capacity={capacity} \
         rates={},{},{},{} rs={} t={t}{suffix}",
        pos[0],
        pos[1],
        pos[2],
        rates[0],
        rates[1],
        rates[2],
        rates[3],
        blazing_redstone(data).command_name(),
    )
}

/// The GUI line for the blazing generator at `pos`, or [`NO_BLAZING`].
pub(crate) fn blaze_ui_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(BLAZING) {
        return NO_BLAZING.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_BLAZING.to_owned();
    };
    let data = entity.data_slots(&*host).unwrap_or_default();
    let t = level.game_time(&*host).unwrap_or(0);
    blaze_ui_text(pos, &data, t, nonce)
}

/// `BlazingGeneratorTileEntity.handleSendingEnergy`: up to 20,000 FE a tick to every neighbour
/// that answers the energy capability, with no reserve.
pub(crate) fn push_blazing_energy(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    state: &mut Blazing,
) {
    let Some(level) = level else {
        return;
    };
    for direction in Direction::ALL {
        let offer = state.send_amount();
        if offer == 0 {
            break;
        }
        let normal = direction.normal();
        let target = [pos[0] + normal[0], pos[1] + normal[1], pos[2] + normal[2]];
        let Some(handler) = level.capability(host, &ENERGY, target, Some(direction.opposite()))
        else {
            continue;
        };
        let moved = host
            .transaction(|host, tx| -> Result<u32, ()> { Ok(handler.insert(host, tx, offer)) })
            .unwrap_or(0);
        state.take(moved);
    }
}

/// One blazing-generator tick (`BlazingGeneratorTileEntity.tickServer`): the push, then the ramp,
/// the store and the rods' burn. True when the saved payload or a rod moved (the tick's reply
/// decides whether this Part's edits are applied at all).
pub(crate) fn tick_blazing(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let before = read_blazing(saved);
    let mut state = before.clone();
    let mut rods = [None; BLAZING_SLOTS];
    for (slot, rod) in rods.iter_mut().enumerate() {
        *rod = items.get(slot).and_then(Option::as_ref).map(rod_of);
    }
    // A rod a hopper (or a menu) put there never saw `updateSlot`; a slot emptied behind the
    // tick's back still carries its ceiling; and a rod swapped for another re-reads both its
    // ceiling and its burn. Upstream's `updateSlot` runs on every slot change (and on a mode or
    // power change), writes 0/0 while the machine is disabled and leaves the rod in place.
    //
    // `isMachineEnabled`: the saved mode against the redstone signal at the block (a fresh
    // machine's mode is `Ignored`, so nothing changes until a widget press or a command sets one).
    let enabled = state.rs_mode.enabled(power_at(&*host, level, pos) > 0);
    let mut changed = state.reconcile(enabled, &rods);
    push_blazing_energy(host, level, pos, &mut state);
    let made = state.tick(enabled, &mut rods);
    for slot in 0..BLAZING_SLOTS {
        match rods[slot] {
            None => {
                if items.get(slot).is_some_and(Option::is_some) {
                    // The rod is spent: the slot is emptied (upstream's `setStackInSlot(EMPTY)`).
                    items[slot] = None;
                    changed = true;
                }
            }
            Some(rod) => {
                // The rod's own duration counts down with the burn (`setPowerDuration`).
                if let Some(stack) = items.get_mut(slot).and_then(Option::as_mut)
                    && rod_of(stack) != rod
                    && set_rod(stack, rod)
                {
                    changed = true;
                }
            }
        }
    }
    changed |= state != before;
    write_blazing(saved, &state);
    if level.is_some() {
        mirror_working(host, pos, made > 0);
    }
    changed
}

/// The block's `working` state follows the tick's own total (`BlockStateProperties`-style mirror;
/// upstream sets its `WORKING` property only when it moved).
pub(crate) fn mirror_working(host: &mut dyn ServerHost, pos: [i32; 3], working: bool) {
    let _ = host.set_block_property(pos, KEY_WORKING, if working { "true" } else { "false" });
}

/// The blazing generator's line, as `/rftoolspower blazing` and a click print it.
pub(crate) fn blazing_line(
    pos: [i32; 3],
    state: &Blazing,
    rods: &[Option<String>; BLAZING_SLOTS],
    working: bool,
    t: i64,
    nonce: Option<&str>,
) -> String {
    let rates: Vec<String> = state
        .slots
        .iter()
        .map(|slot| format!("{:.6}", slot.rft))
        .collect();
    let ceilings: Vec<String> = state
        .slots
        .iter()
        .map(|slot| slot.max.to_string())
        .collect();
    let ticks: Vec<String> = state
        .slots
        .iter()
        .map(|slot| slot.ticks.to_string())
        .collect();
    let names: Vec<&str> = rods
        .iter()
        .map(|rod| rod.as_deref().unwrap_or("empty"))
        .collect();
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Blazing Generator at {},{},{}: {}/{} FE (working {}, rft={}, rftmax={}, ticks={}, \
         rods={}, t={t}{suffix})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        BLAZING_CAPACITY,
        working,
        rates.join(","),
        ceilings.join(","),
        ticks.join(","),
        names.join(","),
    )
}

/// The line `/rftoolspower blazing <pos>` prints for the block at `pos`.
pub(crate) fn blazing_status_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(BLAZING) {
        return NO_BLAZING.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_BLAZING.to_owned();
    };
    let Some(saved) = entity.data(&*host) else {
        return NO_BLAZING.to_owned();
    };
    let rods: [Option<String>; BLAZING_SLOTS] = std::array::from_fn(|slot| {
        entity
            .item_slot(&*host, slot as u32)
            .ok()
            .flatten()
            .map(|stack| stack.item().id(&*host))
    });
    let working = level
        .block_property(&*host, pos, KEY_WORKING)
        .is_some_and(|value| value == "true");
    let t = level.game_time(&*host).unwrap_or(0);
    blazing_line(
        pos,
        &read_blazing(&Tag::Compound(saved)),
        &rods,
        working,
        t,
        nonce,
    )
}

/// Draw the blazing generator's screen: the energy bar at (165,7) 8 x 38 from the menu's
/// `[energy/32, capacity/32]`, and the four rate labels at their `hint` corners.
fn draw_blazing_screen(draw: &mut dyn DrawContext, origin: [f32; 2], data: &[i32]) {
    let capacity = data.get(1).copied().unwrap_or(0).max(0) * MENU_SCALE;
    let displayed = displayed_energy(data.first().copied().unwrap_or(0), capacity);
    let frame = [
        origin[0] + BLAZING_BAR[0],
        origin[1] + BLAZING_BAR[1],
        BLAZING_BAR[2],
        BLAZING_BAR[3],
    ];
    draw.fill(frame, BAR_FRAME);
    let filled_px = energy_bar_height(displayed, capacity, BLAZING_BAR_HEIGHT);
    if filled_px > 0 {
        let filled = f32::from(u16::try_from(filled_px).unwrap_or(0));
        draw.fill(
            [
                frame[0] + 1.0,
                frame[1] + frame[3] - filled,
                frame[2] - 2.0,
                filled,
            ],
            BAR_FILL,
        );
    }
    let rates = blazing_rates(data);
    let corners = [BLAZING_GEN0, BLAZING_GEN1, BLAZING_GEN2, BLAZING_GEN3];
    for (rate, at) in rates.iter().zip(corners) {
        draw.text(
            &rate.to_string(),
            [origin[0] + at[0], origin[1] + at[1]],
            LABEL,
            false,
        );
    }
    // The redstone choice widget at (155,44): a 16 x 16 face captioned with its mode.
    let mode = blazing_redstone(data);
    let at = [
        origin[0] + BLAZING_REDSTONE[0],
        origin[1] + BLAZING_REDSTONE[1],
    ];
    draw.fill(
        [at[0], at[1], BLAZING_REDSTONE[2], BLAZING_REDSTONE[3]],
        BUTTON_FACE,
    );
    draw.fill([at[0], at[1], BLAZING_REDSTONE[2], 1.0], BUTTON_EDGE);
    draw.text(mode.short(), [at[0] + 2.0, at[1] + 4.0], LABEL, false);
}

/// Draw the infuser's screen: the energy bar at (165,7) 8 x 38 from the menu's
/// `[energy/32, capacity/32]` (upstream's `EnergyBar`, `showtext(false)`).
fn draw_infuser_screen(draw: &mut dyn DrawContext, origin: [f32; 2], data: &[i32]) {
    let capacity = data.get(1).copied().unwrap_or(0).max(0) * MENU_SCALE;
    let displayed = displayed_energy(data.first().copied().unwrap_or(0), capacity);
    let frame = [
        origin[0] + INFUSER_BAR[0],
        origin[1] + INFUSER_BAR[1],
        INFUSER_BAR[2],
        INFUSER_BAR[3],
    ];
    draw.fill(frame, BAR_FRAME);
    let filled_px = energy_bar_height(displayed, capacity, INFUSER_BAR_HEIGHT);
    if filled_px > 0 {
        let filled = f32::from(u16::try_from(filled_px).unwrap_or(0));
        draw.fill(
            [
                frame[0] + 1.0,
                frame[1] + frame[3] - filled,
                frame[2] - 2.0,
                filled,
            ],
            BAR_FILL,
        );
    }
}

/// Draw the agitator's screen: the energy bar at (10,7) 8 x 38 from the menu's
/// `[energy/32, capacity/32]`, the nine lock toggles (their inner face filled when locked) and the
/// redstone widget at (6,44) with its mode's two-letter caption.
fn draw_agitator_screen(draw: &mut dyn DrawContext, origin: [f32; 2], data: &[i32]) {
    let capacity = data.get(1).copied().unwrap_or(0).max(0) * MENU_SCALE;
    let displayed = displayed_energy(data.first().copied().unwrap_or(0), capacity);
    let frame = [
        origin[0] + AGITATOR_BAR[0],
        origin[1] + AGITATOR_BAR[1],
        AGITATOR_BAR[2],
        AGITATOR_BAR[3],
    ];
    draw.fill(frame, BAR_FRAME);
    let filled_px = energy_bar_height(displayed, capacity, AGITATOR_BAR_HEIGHT);
    if filled_px > 0 {
        let filled = f32::from(u16::try_from(filled_px).unwrap_or(0));
        draw.fill(
            [
                frame[0] + 1.0,
                frame[1] + frame[3] - filled,
                frame[2] - 2.0,
                filled,
            ],
            BAR_FILL,
        );
    }
    let locks = agitator_locks(data);
    let mode = agitator_redstone(data);
    for button in AgitatorGuiButton::ALL {
        let [x, y, w, h] = button.rect();
        let at = [origin[0] + x, origin[1] + y];
        draw.fill([at[0], at[1], w, h], BUTTON_FACE);
        draw.fill([at[0], at[1], w, 1.0], BUTTON_EDGE);
        match button {
            AgitatorGuiButton::Lock(slot) => {
                if locks[slot] {
                    draw.fill([at[0] + 2.0, at[1] + 2.0, w - 4.0, h - 4.0], LOCK_FILL);
                }
            }
            AgitatorGuiButton::Redstone => {
                draw.text(mode.short(), [at[0] + 2.0, at[1] + 4.0], LABEL, false);
            }
        }
    }
}

/// `BaseBlock.getStateForPlacement` with `RotationType.ROTATION`: the front faces the placer.
/// The event carries the placer's view angles, not its height, so upstream's vertical branches
/// (placer above → UP, block above the eye → DOWN) are not expressible here and the front is
/// horizontal — recorded in `notes.md`, the same limit the pearl injector has.
pub(crate) fn blazing_placement(
    level: &dyn LevelHost,
    event: &StateForPlacementEvent<'_>,
) -> Option<Option<BlockState>> {
    if level.state_block(event.state) != Some(BLAZING) {
        return None;
    }
    let front = placement_look(event.context).opposite();
    Some(level.state_with_property(event.state, KEY_FACING, dir_name(front)))
}

/// `PlayerInteractEvent.RightClickBlock`: the blazing generator takes every click as its own —
/// a rod goes into the first empty slot, anything else is refused with a line, an empty hand reads
/// the machine out — and **nothing else acts**. Upstream opens its GUI here, so the held item never
/// runs either: without this a **block** held in the hand was placed against the machine, because
/// this pin dispatches `BlockPart::use_item_on` for a click with an item only where the block's own
/// template has a `useItemOn` to replace (measured: the furnace-template generator refused the
/// stone, the `iron_block`-template blazing generator had it placed on its top face).
///
/// One owner per click: the Part answers only `state_for_placement`, so a click is never handled
/// twice. The client is left to predict as it does; the server refuses before anything acts.
pub(crate) fn on_right_click_block(
    host: HostSide<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Flow {
    if event.cancelled {
        return Flow::Continue;
    }
    let HostSide::Server(host) = host else {
        return Flow::Continue;
    };
    let click = event.click;
    let Some(level) = host.level(click.dimension.key().id()) else {
        return Flow::Continue;
    };
    let block = block_id(&*host, level, click.pos);
    let handled = match block.as_deref() {
        Some(DIM_CELL | DIM_SIMPLE | DIM_ADVANCED | DIM_CREATIVE) => {
            dim_cell_click(host, click, click.stack)
        }
        Some(ENDERGENIC) => endergenic_carrier_click(host, click, click.stack),
        Some(BLAZING) => blazing_click(host, click, click.stack),
        Some(AGITATOR) => agitator_click(host, click, click.stack),
        Some(INFUSER) => infuser_click(host, click, click.stack),
        _ => return Flow::Continue,
    };
    if handled.is_none() {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Success;
    event.cancelled = true;
    Flow::Cancel
}

/// A right click on the blazing generator: a rod goes into the first empty slot, anything else is
/// refused with a line; a click with an empty hand prints the readout (the GUI stand-in).
pub(crate) fn blazing_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    if block_id(&*host, level, click.pos).as_deref() != Some(BLAZING) {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        // An empty hand opens the generator's menu (upstream's `useWithoutItem` opens its GUI);
        // when there is no menu to open the click still reads the machine out.
        if let Some(entity) = host.block_entity(level, click.pos)
            && let Some(player) = host.player(click.player)
            && player.open_menu(&mut *host, entity).unwrap_or(false)
        {
            return Some(InteractionResult::Success);
        }
        let line = blazing_status_line(host, level, click.pos, None);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    let refused = item_id(&*host, held);
    if refused != BLAZING_ROD {
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(
                host,
                Text::literal(format!("{refused} is not a blazing rod")),
            );
        }
        return Some(InteractionResult::Success);
    }
    let free = free_rod_slot(host, level, click.pos, BLAZING_SLOTS);
    let Some(slot) = free else {
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal("all four blazing rod slots are full"));
        }
        return Some(InteractionResult::Success);
    };
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    if insert_rod_from_hand(host, level, click.pos, held, &hand, slot) == 0
        && let Some(player) = host.player(click.player)
    {
        let _ = player.action_bar(host, Text::literal("the rod did not go in"));
    }
    Some(InteractionResult::Success)
}

/// The first rod slot with nothing in it, `slots` slots wide.
fn free_rod_slot(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    slots: usize,
) -> Option<usize> {
    let entity = host.block_entity(level, pos)?;
    (ROD_SLOT_FIRST..slots).find(|slot| {
        entity
            .item_slot(&*host, *slot as u32)
            .ok()
            .flatten()
            .is_none()
    })
}

/// Put one held rod in `slot` and take exactly that from the hand, in one transaction (a creative
/// player's hand gives without losing any, which is the game's rule and not this port's).
pub(crate) fn insert_rod_from_hand(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
    slot: usize,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        if entity
            .item_slot(&*host, slot as u32)
            .ok()
            .flatten()
            .is_some()
        {
            return Ok(0);
        }
        // One item a slot (`slotLimit(1)`): the stack's own components travel with it.
        let mut after = held.clone();
        after.set_count(1).map_err(|_| ())?;
        let taken = hand.extract(&mut *host, tx, &ItemResource::of(held), 1);
        if taken != 1 {
            return Err(());
        }
        entity
            .set_item_slot(&mut *host, tx, slot as u32, Some(after))
            .map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(1)
    })
    .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// The blazing agitator (`BlazingAgitatorTileEntity`, `BlazingAgitatorAlgorithm`, `AgitatorData`)
// ---------------------------------------------------------------------------

/// `rftoolspower:blazing_agitator` (`BlazingModule.BLAZING_AGITATOR`).
pub(crate) const AGITATOR: &str = "rftoolspower:blazing_agitator";
/// The blazing agitator's menu type (`data/rftoolspower/horizon/menu/blazing_agitator_menu.json`):
/// upstream's eighteen container slots plus the twelve data slots its screen draws (the bar's
/// `[energy/32, capacity/32]`, the nine locks and the redstone mode).
pub(crate) const AGITATOR_MENU: &str = "rftoolspower:blazing_agitator_menu";
/// Its block entity type, named apart from its block for the reason [`GENERATOR_TYPE`] is.
const AGITATOR_TYPE: &str = "blazing_agitator_block_entity";
/// That type's registry id, which a broken agitator's payload names.
const AGITATOR_TYPE_ID: &str = "rftoolspower:blazing_agitator_block_entity";
/// A plain blaze rod: the box takes it and turns it into a blazing rod (`isValidBlazingRod`).
const BLAZE_ROD: &str = "minecraft:blaze_rod";
/// One saved lock per input slot (`AgitatorData.locked`).
const KEY_LOCK: &str = "lock";
/// What a read where no agitator stands answers.
const NO_AGITATOR: &str = "No RFTools Power blazing agitator there.";

/// The agitator's container: nine rod slots and nine output slots (upstream's two 3×3 boxes), and
/// the menu upstream's `DefaultContainerProvider` opens.
pub(crate) fn agitator_container() -> ModContainer {
    let all: Vec<usize> = (0..AGITATOR_SLOTS + AGITATOR_OUTPUTS).collect();
    ModContainer {
        slots: all.len(),
        faces: std::array::from_fn(|_| all.clone()),
        inputs: (0..AGITATOR_SLOTS).collect(),
        outputs: (AGITATOR_SLOTS..AGITATOR_SLOTS + AGITATOR_OUTPUTS).collect(),
        menu: Some(AGITATOR_MENU.to_owned()),
    }
}

/// The agitator's buffer: upstream's `GenericEnergyStorage(this, true, 50000, 100)` — it takes
/// [`AGITATOR_INSERT_PER_TICK`] an insert on any face and gives nothing out (it has no output).
pub(crate) fn agitator_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: AGITATOR_CAPACITY,
        max_insert: AGITATOR_INSERT_PER_TICK,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// Upstream's `GuiBlazingAgitator` window (`blazing_agitator.gui`'s `size(180, 152)`).
const AGITATOR_SCREEN: [f32; 2] = [180.0, 152.0];
/// The energy bar's frame in the screen (`energybar { hint(10,7,8,38) }`).
const AGITATOR_BAR: [f32; 4] = [10.0, 7.0, 8.0, 38.0];
/// The bar's filled height in GUI pixels.
const AGITATOR_BAR_HEIGHT: i32 = 38;
/// A locked toggle's inner face.
const LOCK_FILL: u32 = 0xFF_80_C0_60;

/// The agitator's screen: upstream's window, its two 3×3 boxes at the `ContainerFactory` pixels
/// (`box(…, 0, 28, 7, 3, 3)` and `box(…, 9, 117, 7, 3, 3)`) and the player inventory at (10, 70).
pub(crate) fn agitator_screen() -> Screen {
    let slots = (0..AGITATOR_SLOTS + AGITATOR_OUTPUTS)
        .map(|slot| {
            let (x, y) = if slot < AGITATOR_SLOTS {
                (28.0, 7.0)
            } else {
                (117.0, 7.0)
            };
            let index = slot % AGITATOR_SLOTS;
            screen_slot([
                x + 18.0 * (index % AGITATOR_COLUMNS) as f32,
                y + 18.0 * (index / AGITATOR_COLUMNS) as f32,
            ])
        })
        .collect();
    Screen {
        width: AGITATOR_SCREEN[0],
        height: AGITATOR_SCREEN[1],
        slots,
        inventory_x: 10.0,
        inventory_y: 70.0,
        own_labels: false,
        own_background: false,
        ..Screen::default()
    }
}

/// The agitator's saved state: its store, the nine locks and the redstone mode
/// (`saveAdditional` + `AgitatorData` + `BaseBEData.rsMode`).
pub(crate) fn read_agitator(saved: &Tag) -> Agitator {
    let mut agitator = Agitator {
        energy: clamp_agitator(int(saved, KEY_ENERGY)),
        rs_mode: read_redstone_mode(saved),
        // `DefaultInfusable.load(tag, "infusable")`: the level is an int 0..maxInfuse.
        infused: int_or(saved, KEY_INFUSABLE_SAVED, 0).clamp(0, MAX_INFUSE),
        ..Agitator::default()
    };
    for (slot, locked) in agitator.locks.iter_mut().enumerate() {
        *locked = flag(saved, &format!("{KEY_LOCK}{slot}"));
    }
    agitator
}

/// Write the agitator back into a saved compound.
pub(crate) fn write_agitator(saved: &mut Tag, state: &Agitator) {
    set_int(saved, KEY_ENERGY, state.energy);
    write_redstone_mode(saved, state.rs_mode);
    // `DefaultInfusable.save(tag, "infusable")`.
    set_int(saved, KEY_INFUSABLE_SAVED, state.infused);
    for (slot, locked) in state.locks.iter().enumerate() {
        set_flag(saved, &format!("{KEY_LOCK}{slot}"), *locked);
    }
}

/// A blazing-rod stack carrying `rod`, built from the item registry (`new ItemStack(BLAZING_ROD)`
/// then `setPowerQuality`-style writes). `None` when the item is not registered here.
fn rod_stack(host: &dyn Host, rod: Rod) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(BLAZING_ROD).ok()?)?;
    let mut stack = ItemStack::of(key);
    stack.set(&RodData, rod).ok()?;
    Some(stack)
}

/// What one slot of the agitator's box holds, read from its item.
fn rod_slot(host: &dyn Host, stack: Option<&ItemStack>) -> RodSlot {
    let Some(stack) = stack else {
        return RodSlot::Empty;
    };
    match item_id(host, stack).as_str() {
        BLAZING_ROD => RodSlot::Rod(rod_of(stack)),
        BLAZE_ROD => RodSlot::BlazeRod,
        _ => RodSlot::Foreign,
    }
}

/// What the tick wants the container to do with one slot.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SlotWrite {
    /// Nothing: the item stays, the rod's data is already what the tick left it.
    Leave,
    /// The slot loses its rod (the tick moved it to an output slot).
    Clear,
    /// The slot's rod, with the data the tick wrote.
    Rod(Rod),
}

/// Compare a slot's model after the tick with what it held before.
///
/// A slot whose model is unchanged is left alone (no stack is rebuilt every tick), a rod that
/// went to the output box clears its slot, and an agitated rod's new data goes back onto a fresh
/// blazing-rod stack. An item that is no rod is never touched: the tick's model for such a slot
/// is always [`RodSlot::Foreign`], so the last arm cannot fire for it.
fn slot_write(current: RodSlot, model: RodSlot) -> SlotWrite {
    if current == model {
        return SlotWrite::Leave;
    }
    match model {
        RodSlot::Rod(rod) => SlotWrite::Rod(rod),
        RodSlot::Empty if current.is_rod() => SlotWrite::Clear,
        _ => SlotWrite::Leave,
    }
}

/// One agitator tick (`tickServer` → `tickRods`): pay the 10 FE, convert, agitate and move.
///
/// `enabled` is the machine's redstone decision (`isMachineEnabled`); `Ignored` (the default)
/// always runs. True when the saved payload or a slot moved (the tick's reply decides whether
/// this Part's edits are applied at all).
pub(crate) fn tick_agitator(
    host: &mut dyn ServerHost,
    enabled: bool,
    saved: &mut Tag,
    items: &mut Vec<Option<ItemStack>>,
) -> bool {
    let before = read_agitator(saved);
    let mut state = before;
    let total = AGITATOR_SLOTS + AGITATOR_OUTPUTS;
    if items.len() != total {
        items.resize(total, None);
    }
    let mut box_rods: [RodSlot; AGITATOR_SLOTS] =
        std::array::from_fn(|slot| rod_slot(&*host, items[slot].as_ref()));
    let mut outputs: [RodSlot; AGITATOR_OUTPUTS] =
        std::array::from_fn(|slot| rod_slot(&*host, items[AGITATOR_SLOTS + slot].as_ref()));
    let agitation = state.tick(enabled, &mut box_rods, &mut outputs);
    let mut changed = agitation.changed || state != before;
    for (slot, model) in box_rods.iter().enumerate() {
        let current = rod_slot(&*host, items[slot].as_ref());
        match slot_write(current, *model) {
            SlotWrite::Leave => {}
            SlotWrite::Clear => {
                items[slot] = None;
                changed = true;
            }
            SlotWrite::Rod(rod) => {
                if let Some(stack) = rod_stack(&*host, rod) {
                    items[slot] = Some(stack);
                    changed = true;
                }
            }
        }
    }
    for (slot, model) in outputs.iter().enumerate() {
        let index = AGITATOR_SLOTS + slot;
        let current = rod_slot(&*host, items[index].as_ref());
        match slot_write(current, *model) {
            SlotWrite::Leave => {}
            SlotWrite::Clear => {
                items[index] = None;
                changed = true;
            }
            SlotWrite::Rod(rod) => {
                if let Some(stack) = rod_stack(&*host, rod) {
                    items[index] = Some(stack);
                    changed = true;
                }
            }
        }
    }
    write_agitator(saved, &state);
    changed
}

/// The agitator's line, as `/rftoolspower agitator` and a click print it.
pub(crate) fn agitator_line(
    pos: [i32; 3],
    state: &Agitator,
    slots: &[Option<Rod>; AGITATOR_SLOTS],
    rods: &[Option<String>; AGITATOR_SLOTS],
    outputs: &[Option<String>; AGITATOR_OUTPUTS],
    t: i64,
    nonce: Option<&str>,
) -> String {
    let list = |pick: fn(&Rod) -> f32| -> String {
        slots
            .iter()
            .map(|slot| slot.map_or("-".to_owned(), |rod| format!("{:.6}", pick(&rod))))
            .collect::<Vec<String>>()
            .join(",")
    };
    let locks: String = state
        .locks
        .iter()
        .map(|locked| if *locked { '1' } else { '0' })
        .collect();
    let names = |slots: &[Option<String>]| -> String {
        slots
            .iter()
            .map(|slot| slot.as_deref().unwrap_or("empty"))
            .collect::<Vec<&str>>()
            .join(",")
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Blazing Agitator at {},{},{}: {}/{} FE (ready {}, time={}, quality={}, duration={}, \
         locks={locks}, rods={}, out={}, t={t}{suffix})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        AGITATOR_CAPACITY,
        state.energy >= AGITATOR_USE_PER_TICK,
        list(|rod| rod.time),
        list(|rod| rod.quality),
        list(|rod| rod.duration),
        names(rods),
        names(outputs),
    )
}

/// The slots an agitator block entity holds, as [`agitator_line`] wants them.
type AgitatorSlots = (
    [Option<Rod>; AGITATOR_SLOTS],
    [Option<String>; AGITATOR_SLOTS],
    [Option<String>; AGITATOR_OUTPUTS],
);

/// Read the nine input rods and the nine output items off a block entity.
fn agitator_slots(host: &mut dyn ServerHost, entity: mod_api::BlockEntityRef) -> AgitatorSlots {
    let stack = |host: &mut dyn ServerHost, slot: usize| -> Option<ItemStack> {
        entity.item_slot(&*host, slot as u32).ok().flatten()
    };
    let rods: [Option<String>; AGITATOR_SLOTS] =
        std::array::from_fn(|slot| stack(host, slot).map(|held| item_id(&*host, &held)));
    let outputs: [Option<String>; AGITATOR_OUTPUTS] = std::array::from_fn(|slot| {
        stack(host, AGITATOR_SLOTS + slot).map(|held| item_id(&*host, &held))
    });
    let slots: [Option<Rod>; AGITATOR_SLOTS] = std::array::from_fn(|slot| {
        stack(host, slot)
            .filter(|held| item_id(&*host, held) == BLAZING_ROD)
            .map(|held| rod_of(&held))
    });
    (slots, rods, outputs)
}

/// The line `/rftoolspower agitator <pos>` prints for the block at `pos`.
pub(crate) fn agitator_status_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(AGITATOR) {
        return NO_AGITATOR.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_AGITATOR.to_owned();
    };
    let Some(saved) = entity.data(&*host) else {
        return NO_AGITATOR.to_owned();
    };
    let (slots, rods, outputs) = agitator_slots(host, entity);
    let t = level.game_time(&*host).unwrap_or(0);
    agitator_line(
        pos,
        &read_agitator(&Tag::Compound(saved)),
        &slots,
        &rods,
        &outputs,
        t,
        nonce,
    )
}

/// The GUI line for `/rftoolspower agitateui`: the menu's data slots as the screen draws them
/// (the bar in short units scaled back to FE, the nine locks and the redstone mode).
pub(crate) fn agitate_ui_text(pos: [i32; 3], data: &[i32], t: i64, nonce: Option<&str>) -> String {
    let energy = data.first().copied().unwrap_or(0).max(0) * MENU_SCALE;
    let capacity = data.get(1).copied().unwrap_or(0).max(0) * MENU_SCALE;
    let locks: String = agitator_locks(data)
        .iter()
        .map(|locked| if *locked { '1' } else { '0' })
        .collect();
    let mode = agitator_redstone(data);
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Blazing Agitator GUI at {},{},{}: energy={energy} capacity={capacity} locks={locks} \
         rs={} t={t}{suffix}",
        pos[0],
        pos[1],
        pos[2],
        mode.command_name(),
    )
}

/// The GUI line for the agitator at `pos`, or [`NO_AGITATOR`].
pub(crate) fn agitate_ui_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(AGITATOR) {
        return NO_AGITATOR.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_AGITATOR.to_owned();
    };
    let data = entity.data_slots(&*host).unwrap_or_default();
    let t = level.game_time(&*host).unwrap_or(0);
    agitate_ui_text(pos, &data, t, nonce)
}

/// Apply a menu button press to the agitator: a lock toggles or the redstone mode cycles, and the
/// menu's data slots are rewritten from the new state (the screen redraws from them at once).
fn apply_agitator_button(_host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
    let Some(button) = AgitatorGuiButton::from_id(event.context.id) else {
        return;
    };
    let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
    let mut state = read_agitator(&saved);
    agitator_press(&mut state, button);
    write_agitator(&mut saved, &state);
    event.entity.data = agitator_menu_data(&state).to_vec();
    if let Tag::Compound(nbt) = saved {
        event.entity.nbt = nbt;
    }
}

/// The agitator's menu Part: upstream's `itemValid(isValidBlazingRod)` on the box and take-only
/// output slots.
pub(crate) struct AgitatorMenuPart;

#[mod_api::horizon_part]
impl MenuPart for AgitatorMenuPart {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != AGITATOR_MENU || event.container != MenuContainer::Main {
            return;
        }
        if event.slot >= AGITATOR_SLOTS {
            event.may_place = false;
            return;
        }
        // `isValidBlazingRod`: a blaze rod, or a blazing rod that has not been infused yet.
        let id = event.stack.item().id(host);
        let fresh_rod = id == BLAZING_ROD && rod_of(event.stack).steps >= ROD_START_STEPS;
        event.may_place = id == BLAZE_ROD || fresh_rod;
    }
}

/// `/rftoolspower agitatelock <pos> <slot> <on|off>`: the GUI's lock checkbox, and the echo.
pub(crate) fn set_agitator_lock(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    slot: i32,
    word: &str,
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(AGITATOR) {
        return NO_AGITATOR.to_owned();
    }
    let Some(index) = usize::try_from(slot)
        .ok()
        .filter(|slot| *slot < AGITATOR_SLOTS)
    else {
        return format!(
            "Blazing Agitator at {},{},{}: slot {slot} is not one of 0..{}",
            pos[0],
            pos[1],
            pos[2],
            AGITATOR_SLOTS - 1
        );
    };
    let locked = match word {
        "on" => true,
        "off" => false,
        other => {
            return format!(
                "Blazing Agitator at {},{},{}: unknown lock '{other}' (on|off)",
                pos[0], pos[1], pos[2]
            );
        }
    };
    let Some(mut state) = agitator_at(host, level, pos) else {
        return NO_AGITATOR.to_owned();
    };
    state.locks[index] = locked;
    write_agitator_at(host, level, pos, &state);
    agitator_status_line(host, level, pos, nonce)
}

/// The agitator's saved state at `pos`, if that block is one.
fn agitator_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Agitator> {
    if block_id(&*host, level, pos).as_deref() != Some(AGITATOR) {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let saved = entity.data(&*host)?;
    Some(read_agitator(&Tag::Compound(saved)))
}

/// Write the agitator's state back; false when it did not change.
fn write_agitator_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &Agitator,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let Some(saved) = entity.data(&*host) else {
        return false;
    };
    let mut saved = Tag::Compound(saved);
    if read_agitator(&saved) == *state {
        return false;
    }
    write_agitator(&mut saved, state);
    if let Tag::Compound(data) = saved {
        let _ = entity.replace_data(host, data);
    }
    let _ = entity.set_changed(&mut *host);
    true
}

/// `PlayerInteractEvent.RightClickBlock`: an agitator takes every click as its own — a valid rod
/// goes into the first empty slot of the 3×3 box, anything else is refused with a line, an empty
/// hand reads the machine out — and nothing else acts (upstream opens its GUI).
pub(crate) fn agitator_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    if block_id(&*host, level, click.pos).as_deref() != Some(AGITATOR) {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        // An empty hand opens the agitator's menu (upstream's `useWithoutItem` opens its GUI);
        // when there is no menu to open the click still reads the machine out.
        if let Some(entity) = host.block_entity(level, click.pos)
            && let Some(player) = host.player(click.player)
            && player.open_menu(&mut *host, entity).unwrap_or(false)
        {
            return Some(InteractionResult::Success);
        }
        let line = agitator_status_line(host, level, click.pos, None);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    // `isValidBlazingRod`: a blaze rod, or a blazing rod that has not been infused yet.
    let valid = {
        let id = item_id(&*host, held);
        id == BLAZE_ROD || (id == BLAZING_ROD && rod_of(held).steps >= ROD_START_STEPS)
    };
    if !valid {
        let refused = item_id(&*host, held);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(
                host,
                Text::literal(format!(
                    "{refused} is not a blazing rod with infusion steps left"
                )),
            );
        }
        return Some(InteractionResult::Success);
    }
    let Some(slot) = free_rod_slot(host, level, click.pos, AGITATOR_SLOTS) else {
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal("all nine blazing rod slots are full"));
        }
        return Some(InteractionResult::Success);
    };
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    if insert_rod_from_hand(host, level, click.pos, held, &hand, slot) == 0
        && let Some(player) = host.player(click.player)
    {
        let _ = player.action_bar(host, Text::literal("the rod did not go in"));
    }
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The blazing infuser (`BlazingInfuserTileEntity`)
// ---------------------------------------------------------------------------

/// `rftoolspower:blazing_infuser` (`BlazingModule.BLAZING_INFUSER`).
pub(crate) const INFUSER: &str = "rftoolspower:blazing_infuser";
/// Its block entity type, named apart from its block for the reason [`GENERATOR_TYPE`] is.
const INFUSER_TYPE: &str = "blazing_infuser_block_entity";
/// That type's registry id, which a broken infuser's payload names.
const INFUSER_TYPE_ID: &str = "rftoolspower:blazing_infuser_block_entity";
/// What a read where no infuser stands answers.
const NO_INFUSER: &str = "No RFTools Power blazing infuser there.";

/// The blazing infuser's menu type (`data/rftoolspower/horizon/menu/blazing_infuser_menu.json`):
/// upstream's three container slots plus the two data slots its screen draws (the bar's
/// `[energy/32, capacity/32]`).
pub(crate) const INFUSER_MENU: &str = "rftoolspower:blazing_infuser_menu";

/// The infuser's container: an input rod slot, an output rod slot and a catalyst slot (upstream's
/// `specific(BLAZING_ROD).in()`, `.out()` and `getCatalystImprovement != null` — the pin has no
/// per-slot item predicate, so the menu Part and the tick are what refuse a foreign item).
pub(crate) fn infuser_container() -> ModContainer {
    let all: Vec<usize> = (0..INFUSER_SLOTS).collect();
    ModContainer {
        slots: INFUSER_SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        // Rod in and catalyst in; only the output slot gives an item back to automation.
        inputs: vec![INFUSER_INPUT, INFUSER_CATALYST],
        outputs: vec![INFUSER_OUTPUT],
        menu: Some(INFUSER_MENU.to_owned()),
    }
}

/// The infuser's buffer: upstream's `GenericEnergyStorage(this, true, 50000, 100)` — it takes
/// [`INFUSER_INSERT_PER_TICK`] an insert on any face and gives nothing out.
pub(crate) fn infuser_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: INFUSER_CAPACITY,
        max_insert: INFUSER_INSERT_PER_TICK,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// Upstream's `GuiBlazingInfuser` window (`blazing_infuser.gui`'s `size(180, 152)`).
const INFUSER_SCREEN: [f32; 2] = [180.0, 152.0];
/// The energy bar's frame in the screen (`energybar { hint(165,7,8,38) }`).
const INFUSER_BAR: [f32; 4] = [165.0, 7.0, 8.0, 38.0];
/// The bar's filled height in GUI pixels.
const INFUSER_BAR_HEIGHT: i32 = 38;

/// The infuser's screen: upstream's window, its three slot pixels (`slot(…, 46, 7)`,
/// `slot(…, 100, 7)` and the catalyst at `46, 25`) and the player inventory at (10, 70).
pub(crate) fn infuser_screen() -> Screen {
    Screen {
        width: INFUSER_SCREEN[0],
        height: INFUSER_SCREEN[1],
        slots: vec![
            screen_slot([46.0, 7.0]),
            screen_slot([100.0, 7.0]),
            screen_slot([46.0, 25.0]),
        ],
        inventory_x: 10.0,
        inventory_y: 70.0,
        own_labels: false,
        own_background: false,
        ..Screen::default()
    }
}

/// The infuser's saved state: its store and its counter (`saveAdditional`; the counter is a live
/// field upstream, saved here because the tick reply discards payload edits it is not told about).
pub(crate) fn read_infuser(saved: &Tag) -> Infuser {
    Infuser {
        energy: clamp_infuser(int(saved, KEY_ENERGY)),
        counter: int_or(saved, KEY_COUNTER, INFUSER_COUNTER_START).clamp(0, INFUSER_COUNTER_START),
    }
}

/// Write the infuser back into a saved compound.
pub(crate) fn write_infuser(saved: &mut Tag, state: &Infuser) {
    set_int(saved, KEY_ENERGY, state.energy);
    set_int(saved, KEY_COUNTER, state.counter);
}

/// One infuser tick (`tickServer`): the counter, then the run, the catalyst and the move.
///
/// True when this Part's edits must be applied: upstream marks the block dirty every tick, and the
/// counter moves every tick, so the payload is written every tick.
pub(crate) fn tick_infuser(
    host: &mut dyn ServerHost,
    saved: &mut Tag,
    items: &mut Vec<Option<ItemStack>>,
) -> bool {
    let before = read_infuser(saved);
    let mut state = before;
    if items.len() != INFUSER_SLOTS {
        items.resize(INFUSER_SLOTS, None);
    }
    let input = items[INFUSER_INPUT]
        .as_ref()
        .filter(|held| item_id(&*host, held) == BLAZING_ROD)
        .map(rod_of);
    let catalyst = items[INFUSER_CATALYST]
        .as_ref()
        .and_then(|held| Catalyst::of(&item_id(&*host, held)));
    let output_free = items[INFUSER_OUTPUT].is_none();
    let infusion = state.tick(true, input, catalyst, output_free);
    if infusion.moved {
        // The rod leaves the input slot for the output slot with the data this tick wrote (an
        // already-finished rod keeps the stack it came in with, components and all).
        let stack = match infusion.rod {
            Some(rod) if infusion.ran => rod_stack(&*host, rod),
            _ => items[INFUSER_INPUT].clone(),
        };
        if output_free && let Some(stack) = stack {
            items[INFUSER_OUTPUT] = Some(stack);
            items[INFUSER_INPUT] = None;
        }
    } else if infusion.ran
        && let Some(rod) = infusion.rod
        && let Some(stack) = rod_stack(&*host, rod)
    {
        items[INFUSER_INPUT] = Some(stack);
    }
    if infusion.catalyst_used
        && let Some(held) = items[INFUSER_CATALYST].as_mut()
    {
        // `extractItem(SLOT_CATALYST, 1, false)`: one item a run, the stack is `slotLimit(1)`.
        let count = held.count();
        if count <= 1 {
            items[INFUSER_CATALYST] = None;
        } else {
            let _ = held.set_count(count - 1);
        }
    }
    write_infuser(saved, &state);
    infusion.changed || state != before
}

/// What an infuser's three slots hold, for [`infuser_line`].
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct InfuserStacks<'a> {
    /// The input slot's rod, when it is a blazing rod.
    pub rod: Option<Rod>,
    /// The input slot's item id.
    pub input: Option<&'a str>,
    /// The catalyst slot's item id.
    pub catalyst: Option<&'a str>,
    /// The output slot's item id.
    pub output: Option<&'a str>,
}

/// The infuser's line, as `/rftoolspower infuser` and a click print it.
pub(crate) fn infuser_line(
    pos: [i32; 3],
    state: &Infuser,
    stacks: &InfuserStacks<'_>,
    t: i64,
    nonce: Option<&str>,
) -> String {
    let rod = stacks.rod;
    let value = |pick: fn(&Rod) -> f32| -> String {
        rod.map_or("-".to_owned(), |rod| format!("{:.6}", pick(&rod)))
    };
    let name = |slot: Option<&str>| slot.unwrap_or("empty").to_owned();
    let steps = rod.map_or("-".to_owned(), |rod| rod.steps.to_string());
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Blazing Infuser at {},{},{}: {}/{} FE (counter {}, steps={steps}, quality={}, \
         duration={}, input={}, catalyst={}, output={}, t={t}{suffix})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        INFUSER_CAPACITY,
        state.counter,
        value(|rod| rod.quality),
        value(|rod| rod.duration),
        name(stacks.input),
        name(stacks.catalyst),
        name(stacks.output),
    )
}

/// The three slots an infuser block entity holds, as [`infuser_line`] prints them (`"<id> x<count>"`):
/// the catalyst's count is what proves one catalyst a run, because this pin has no per-slot stack
/// limit and a hopper may leave more than one there.
type InfuserIds = (Option<String>, Option<String>, Option<String>);

/// Read the input rod and the three stacks off a block entity.
fn infuser_slots(
    host: &mut dyn ServerHost,
    entity: mod_api::BlockEntityRef,
) -> (Option<Rod>, InfuserIds) {
    let stack = |host: &mut dyn ServerHost, slot: usize| -> Option<ItemStack> {
        entity.item_slot(&*host, slot as u32).ok().flatten()
    };
    let input = stack(host, INFUSER_INPUT);
    let catalyst = stack(host, INFUSER_CATALYST);
    let output = stack(host, INFUSER_OUTPUT);
    let rod = input
        .as_ref()
        .filter(|held| item_id(&*host, held) == BLAZING_ROD)
        .map(rod_of);
    let describe = |held: Option<&ItemStack>| -> Option<String> {
        held.map(|stack| slot_description(&item_id(&*host, stack), stack.count()))
    };
    (
        rod,
        (
            describe(input.as_ref()),
            describe(catalyst.as_ref()),
            describe(output.as_ref()),
        ),
    )
}

/// How the infuser's readout names one slot: `"<id> x<count>"`.
fn slot_description(id: &str, count: u32) -> String {
    format!("{id} x{count}")
}

/// The line `/rftoolspower infuser <pos>` prints for the block at `pos`.
pub(crate) fn infuser_status_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(INFUSER) {
        return NO_INFUSER.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_INFUSER.to_owned();
    };
    let Some(saved) = entity.data(&*host) else {
        return NO_INFUSER.to_owned();
    };
    let (rod, (input, catalyst, output)) = infuser_slots(host, entity);
    let t = level.game_time(&*host).unwrap_or(0);
    infuser_line(
        pos,
        &read_infuser(&Tag::Compound(saved)),
        &InfuserStacks {
            rod,
            input: input.as_deref(),
            catalyst: catalyst.as_deref(),
            output: output.as_deref(),
        },
        t,
        nonce,
    )
}

/// The GUI line for `/rftoolspower infuserui`: the menu's data slots as the screen draws them
/// (the bar in short units scaled back to FE).
pub(crate) fn infuser_ui_text(pos: [i32; 3], data: &[i32], t: i64, nonce: Option<&str>) -> String {
    let energy = data.first().copied().unwrap_or(0).max(0) * MENU_SCALE;
    let capacity = data.get(1).copied().unwrap_or(0).max(0) * MENU_SCALE;
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Blazing Infuser GUI at {},{},{}: energy={energy} capacity={capacity} t={t}{suffix}",
        pos[0], pos[1], pos[2],
    )
}

/// The GUI line for the infuser at `pos`, or [`NO_INFUSER`].
pub(crate) fn infuser_ui_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(INFUSER) {
        return NO_INFUSER.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_INFUSER.to_owned();
    };
    let data = entity.data_slots(&*host).unwrap_or_default();
    let t = level.game_time(&*host).unwrap_or(0);
    infuser_ui_text(pos, &data, t, nonce)
}

/// `PlayerInteractEvent.RightClickBlock`: an infuser takes every click as its own — a blazing rod
/// goes into the input slot, a catalyst into the catalyst slot, anything else is refused with a
/// line, and an empty hand opens its menu (upstream's `useWithoutItem`) or reads the machine out
/// when there is no menu to open.
///
/// Owned by the global hook for the reason the blazing generator's click is: on an
/// `iron_block`-template block this pin does not run `BlockPart::use_item_on` for a click carrying
/// a block item, so a stone would be placed on the machine's face.
pub(crate) fn infuser_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    if block_id(&*host, level, click.pos).as_deref() != Some(INFUSER) {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        // An empty hand opens the infuser's menu (upstream's `useWithoutItem` opens its GUI).
        if let Some(entity) = host.block_entity(level, click.pos)
            && let Some(player) = host.player(click.player)
            && player.open_menu(&mut *host, entity).unwrap_or(false)
        {
            return Some(InteractionResult::Success);
        }
        let line = infuser_status_line(host, level, click.pos, None);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    let id = item_id(&*host, held);
    let (slot, what) = if id == BLAZING_ROD {
        (INFUSER_INPUT, "a blazing rod is already in the input slot")
    } else if Catalyst::of(&id).is_some() {
        (INFUSER_CATALYST, "a catalyst is already in its slot")
    } else {
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(
                host,
                Text::literal(format!("{id} is not a blazing rod or a catalyst")),
            );
        }
        return Some(InteractionResult::Success);
    };
    let busy = host
        .block_entity(level, click.pos)
        .and_then(|entity| entity.item_slot(&*host, slot as u32).ok().flatten())
        .is_some();
    if busy {
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(what));
        }
        return Some(InteractionResult::Success);
    }
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    if insert_rod_from_hand(host, level, click.pos, held, &hand, slot) == 0
        && let Some(player) = host.player(click.player)
    {
        let _ = player.action_bar(host, Text::literal("the item did not go in"));
    }
    Some(InteractionResult::Success)
}

/// The infuser's menu Part: upstream's `specific(BLAZING_ROD)` on the input, `.out()` on the
/// output and `getCatalystImprovement != null` on the catalyst.
pub(crate) struct InfuserMenuPart;

#[mod_api::horizon_part]
impl MenuPart for InfuserMenuPart {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != INFUSER_MENU || event.container != MenuContainer::Main {
            return;
        }
        match event.slot {
            INFUSER_INPUT => event.may_place = event.stack.item().id(host) == BLAZING_ROD,
            INFUSER_OUTPUT => event.may_place = false,
            INFUSER_CATALYST => {
                event.may_place = Catalyst::of(&event.stack.item().id(host)).is_some();
            }
            _ => event.may_place = false,
        }
    }
}

// ---------------------------------------------------------------------------
// The command
// ---------------------------------------------------------------------------

/// The mod's commands. `info`, `monitor`, `cell`, `endergenic`, `injector` and `endermonitor` are
/// the harness's readouts (there is no GUI in this slice); `band` sets the monitor's alarm band,
/// `side` sets a powercell face's mode, `enderlink` is the smart wrench's link and `endermonitor`
/// (with a mode word) is the ender monitor's GUI picker — the stand-ins for what the port does
/// not carry.
/// The mod's command usages: the one list both the declaration and the runner's gate read, so a
/// declared usage can never be one the runner declines.
const DECLARED_USAGES: &[&str] = &[
    "rftoolspower info <pos:block_pos> [nonce:word]",
    "rftoolspower monitor <pos:block_pos> [nonce:word]",
    "rftoolspower monitorui <pos:block_pos> [nonce:word]",
    "rftoolspower powerlevel <pos:block_pos> [nonce:word]",
    "rftoolspower band <pos:block_pos> <minimum:integer> <maximum:integer>",
    "rftoolspower cell <pos:block_pos> [nonce:word]",
    "rftoolspower side <pos:block_pos> <face:word> <mode:word>",
    "rftoolspower endergenic <pos:block_pos> [nonce:word]",
    "rftoolspower injector <pos:block_pos> [nonce:word]",
    "rftoolspower enderlink <pos:block_pos> <destination:block_pos>",
    "rftoolspower endermonitor <pos:block_pos> <action:word> [nonce:word]",
    "rftoolspower blazing <pos:block_pos> [nonce:word]",
    "rftoolspower agitator <pos:block_pos> [nonce:word]",
    "rftoolspower agitatelock <pos:block_pos> <slot:integer> <lock:word> [nonce:word]",
    "rftoolspower agitateui <pos:block_pos> [nonce:word]",
    "rftoolspower infuser <pos:block_pos> [nonce:word]",
    "rftoolspower dimcell <pos:block_pos> [nonce:word]",
    "rftoolspower dimui <pos:block_pos> [nonce:word]",
    "rftoolspower dimside <pos:block_pos> <face:word> <mode:word>",
    "rftoolspower card [nonce:word]",
    "rftoolspower redstone-mode <pos:block_pos> <mode:word> [nonce:word]",
    "rftoolspower blazeui <pos:block_pos> [nonce:word]",
    "rftoolspower infuserui <pos:block_pos> [nonce:word]",
    "rftoolspower endergenicui <pos:block_pos> [nonce:word]",
];

/// The subcommand word of a usage: the second word of `rftoolspower <name> …`.
fn subcommand_of(usage: &str) -> &str {
    usage.split_whitespace().nth(1).unwrap_or("")
}

/// Whether the runner answers a subcommand word: exactly the declared usages.
fn known_subcommand(name: &str) -> bool {
    DECLARED_USAGES
        .iter()
        .any(|usage| subcommand_of(usage) == name)
}

/// Declare the mod's commands from [`DECLARED_USAGES`]: one operator-level command per usage.
pub(crate) fn declare_commands(commands: &mut Vec<Command>) {
    for usage in DECLARED_USAGES {
        commands.push(Command::op(usage, OPERATOR_LEVEL));
    }
}

/// Whether a command source may read a generator: an operator, or the console (level 4).
fn may_read(permission: mod_api::PermissionLevel) -> bool {
    permission.level() >= OPERATOR_LEVEL
}

/// The one line the command prints for the block at `pos`.
pub(crate) fn status_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(GENERATOR) {
        return NO_GENERATOR.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_GENERATOR.to_owned();
    };
    let Some(saved) = entity.data(&*host) else {
        return NO_GENERATOR.to_owned();
    };
    let fuel = entity
        .item_slot(&*host, FUEL_SLOT as u32)
        .ok()
        .flatten()
        .map(|stack| (stack.item().id(&*host), stack.count()));
    // The charge-slot item's FE is read through its own `ITEM_ENERGY` capability — the same
    // handler the generator's tick inserts into, so the readout is the item's component value.
    let charge = entity
        .item_slot(&*host, CHARGE_SLOT as u32)
        .ok()
        .flatten()
        .map(|stack| {
            let item = stack.item().id(&*host).to_owned();
            let count = stack.count();
            let place = ItemPlace::BlockEntity {
                level,
                pos,
                side: None,
                slot: CHARGE_SLOT,
            };
            let handler = place.capability(&mut *host, &mod_api::ITEM_ENERGY);
            let cap = handler.is_some();
            let fe = handler.map_or(0, |handler| handler.amount(&mut *host));
            (item, count, fe, cap)
        });
    // The infusion lives on the carrier stack's own component, so read it there rather than from
    // the saved copy the tick writes (which can be a tick behind a just-clicked carrier).
    let carrier = entity.item_slot(&*host, UPGRADE_SLOT as u32).ok().flatten();
    let carrier_report = carrier
        .as_ref()
        .map(|stack| (stack.item().id(&*host).to_owned(), infused_of(stack)));
    let t = level.game_time(&*host).unwrap_or(0);
    let saved = Tag::Compound(saved);
    // The menu's data slots are what the screen's energy bar and redstone widget draw from; the
    // readout prints the same numbers so the leg can assert the display against the store.
    let menu = entity
        .data_slots(&*host)
        .map(|slots| {
            [
                slots.first().copied().unwrap_or(0),
                slots.get(1).copied().unwrap_or(0),
                slots.get(2).copied().unwrap_or(0),
            ]
        })
        .unwrap_or([0, 0, 0]);
    generator_line(
        pos,
        &read_generator(&saved),
        GeneratorReport {
            fuel: fuel.as_ref().map(|(item, count)| (item.as_str(), *count)),
            charge: charge
                .as_ref()
                .map(|(item, count, fe, cap)| (item.as_str(), *count, *fe, *cap)),
            carrier: carrier_report
                .as_ref()
                .map(|(id, infused)| (id.as_str(), *infused)),
            redstone: (
                read_redstone_mode(&saved),
                power_at(&*host, Some(level), pos),
            ),
            menu,
        },
        t,
        nonce,
    )
}

/// The running level the command was run in.
fn command_level(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.dimension() == event.command.dimension)
}

/// The harness's nonce, which proves a reply is fresh.
fn nonce_of<'a>(event: &'a RunModCommandEvent<'_>) -> Option<&'a str> {
    match event.command.argument("nonce") {
        Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
        _ => None,
    }
}

/// A required integer argument, 0 when it is absent or another kind.
fn integer_of(event: &RunModCommandEvent<'_>, name: &str) -> i32 {
    match event.command.argument(name) {
        Some(CommandArgumentValue::Integer(value)) => *value,
        _ => 0,
    }
}

/// A plain `word` argument, as typed.
fn word_of<'a>(event: &'a RunModCommandEvent<'_>, name: &str) -> Option<&'a str> {
    match event.command.argument(name) {
        Some(CommandArgumentValue::String(word)) => Some(word.as_str()),
        _ => None,
    }
}

/// Run `/rftoolspower info|monitor|band|cell|side|endergenic|injector|enderlink …`;
/// `Flow::Cancel` when it was ours.
pub(crate) fn run_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let literals: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
    let subcommand = match literals.as_slice() {
        ["rftoolspower", name] => *name,
        _ => return Flow::Continue,
    };
    if !known_subcommand(subcommand) {
        return Flow::Continue;
    }
    if !may_read(event.source.permission()) {
        let _ = host.commands().feedback(Text::literal(format!(
            "rftoolspower {subcommand} needs an operator (permission level {OPERATOR_LEVEL})"
        )));
        return Flow::Cancel;
    }
    // `card` names no block: it reads the channel off the player's held card component, which is
    // the carrier gate's parsed assertion. It never writes a link.
    if subcommand == "card" {
        let player = match event.source {
            mod_api::CommandSource::Player { player, .. } => *player,
            _ => {
                let _ = host.commands().feedback(Text::literal("Card: no player"));
                return Flow::Cancel;
            }
        };
        let line = format!(
            "{}{}",
            card_status_line(host, player),
            nonce_of(event).map_or(String::new(), |nonce| format!(" nonce={nonce}"))
        );
        let _ = host.commands().feedback(Text::literal(line));
        return Flow::Cancel;
    }
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return Flow::Continue;
    };
    let level = command_level(host, event);
    if level.is_none() {
        let _ = host.commands().feedback(Text::literal(match subcommand {
            "monitor" | "monitorui" | "band" => NO_MONITOR,
            "powerlevel" => NO_POWER_LEVEL,
            "cell" | "side" => NO_CELL,
            "dimcell" | "dimside" | "dimui" => NO_DIM_CELL,
            "endergenic" | "endergenicui" | "enderlink" => NO_ENDERGENIC,
            "injector" => NO_INJECTOR,
            "endermonitor" => NO_ENDER_MONITOR,
            "blazing" => NO_BLAZING,
            "blazeui" => NO_BLAZING,
            "agitator" | "agitatelock" | "agitateui" => NO_AGITATOR,
            "infuser" | "infuserui" => NO_INFUSER,
            _ => NO_GENERATOR,
        }));
        return Flow::Cancel;
    }
    let Some(level) = level else {
        return Flow::Cancel;
    };
    let line = match subcommand {
        "info" => status_line(host, level, *pos, nonce_of(event)),
        "monitor" => monitor_status_line(host, level, *pos, nonce_of(event)),
        "monitorui" => monitor_ui_line(host, level, *pos, nonce_of(event)),
        "powerlevel" => power_level_status_line(host, level, *pos, nonce_of(event)),
        "cell" => cell_status_line(host, level, *pos, nonce_of(event)),
        "side" => set_side(
            host,
            level,
            *pos,
            word_of(event, "face").unwrap_or_default(),
            word_of(event, "mode").unwrap_or_default(),
        ),
        "dimcell" => dim_cell_status_line(host, level, *pos, nonce_of(event)),
        "dimui" => dim_ui_line(host, level, *pos, nonce_of(event)),
        "dimside" => set_dim_side(
            host,
            level,
            *pos,
            word_of(event, "face").unwrap_or_default(),
            word_of(event, "mode").unwrap_or_default(),
        ),
        "endergenic" => endergenic_status_line(host, level, *pos, nonce_of(event)),
        "endergenicui" => endergenic_ui_line(host, level, *pos, nonce_of(event)),
        "injector" => injector_status_line(host, level, *pos, nonce_of(event)),
        "blazing" => blazing_status_line(host, level, *pos, nonce_of(event)),
        "blazeui" => blaze_ui_line(host, level, *pos, nonce_of(event)),
        "agitator" => agitator_status_line(host, level, *pos, nonce_of(event)),
        "agitateui" => agitate_ui_line(host, level, *pos, nonce_of(event)),
        "infuser" => infuser_status_line(host, level, *pos, nonce_of(event)),
        "infuserui" => infuser_ui_line(host, level, *pos, nonce_of(event)),
        "agitatelock" => set_agitator_lock(
            host,
            level,
            *pos,
            integer_of(event, "slot"),
            word_of(event, "lock").unwrap_or_default(),
            nonce_of(event),
        ),
        "endermonitor" => match word_of(event, "action") {
            None | Some("status") => ender_monitor_status_line(host, level, *pos, nonce_of(event)),
            Some(word) => set_monitor_mode(host, level, *pos, word, nonce_of(event)),
        },
        "redstone-mode" => set_redstone_mode(
            host,
            level,
            *pos,
            word_of(event, "mode").unwrap_or_default(),
            nonce_of(event),
        ),
        "enderlink" => match event.command.argument("destination") {
            Some(CommandArgumentValue::BlockPos(destination)) => {
                set_link(host, level, *pos, *destination)
            }
            _ => format!(
                "Endergenic at {},{},{}: no destination given",
                pos[0], pos[1], pos[2]
            ),
        },
        _ => set_band(
            host,
            level,
            *pos,
            integer_of(event, "minimum"),
            integer_of(event, "maximum"),
        ),
    };
    let _ = host.commands().feedback(Text::literal(line));
    Flow::Cancel
}

// ---------------------------------------------------------------------------
// The dimensional cell (`modules/dimensionalcell`, artefact @ e44463ca)
// ---------------------------------------------------------------------------

/// The normal tier (`DimensionalCellModule.DIMENSIONAL_CELL`: 1,000,000 FE, 5,000 a side).
pub(crate) const DIM_CELL: &str = "rftoolspower:dimensionalcell";
/// The simple tier (`DIMENSIONAL_CELL_SIMPLE`: 250,000 FE, 1,250 a side).
const DIM_SIMPLE: &str = "rftoolspower:dimensionalcell_simple";
/// The advanced tier (`DIMENSIONAL_CELL_ADVANCED`: 4,000,000 FE, 20,000 a side).
const DIM_ADVANCED: &str = "rftoolspower:dimensionalcell_advanced";
/// The creative tier (`DIMENSIONAL_CELL_CREATIVE`: advanced numbers, free FE every tick).
const DIM_CREATIVE: &str = "rftoolspower:dimensionalcell_creative";
/// One block entity type serves all four blocks: the tier is read from the block's id.
const DIM_TYPE: &str = "dimensionalcell_block_entity";
/// The four cell items, resolved once at registration. `block_drops` runs with a read-only
/// [`LevelHost`], which cannot name an item, so the item key is kept from registration — the same
/// pattern `actuallyadditions` uses. At this pin a broken dimensional cell's loot table is not
/// applied (measured 2026-11-24: a fresh cell breaks with no cell-item drop, while `/loot spawn`
/// of the same table produces one), so this branch also restores the missing drop itself.
static DIM_ITEM_KEYS: LazyLock<Mutex<HashMap<String, ItemKey>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
/// The type's registry id: `minecraft:block_entity_data` on a broken cell's item names it, exactly
/// as the other machines' drop payloads name theirs.
const DIM_TYPE_ID: &str = "rftoolspower:dimensionalcell_block_entity";
/// The card's own item (`DimensionalCellModule.POWERCELL_CARD`), carried as content.
const POWERCELL_CARD: &str = "rftoolspower:powercell_card";
/// The card's typed component (`DimensionalCellModule.ITEM_POWERCARD_DATA`, `PowerCardData`).
const POWERCARD_DATA: &str = "rftoolspower:powercard_data";
/// The saved channel id; -1 means "no card" (upstream's `PowerCardData.EMPTY`).
const KEY_NETWORK: &str = "network";
/// What a read where no dimensional cell stands answers.
const NO_DIM_CELL: &str = "No RFTools Power dimensional cell there.";
/// The card slot of the cell's container (upstream's `SLOT_CARD`).
const DIM_CARD_SLOT: usize = 0;
/// The card-copy slot (`DimensionalCellTileEntity.SLOT_CARDCOPY`): a card clicked in here has the
/// cell's current channel written onto its own typed component (`onUpdateSlot(1, stack)` →
/// `PowerCellCardItem.setId(stack, getNetworkId())`).
const DIM_COPY_SLOT: usize = 1;
/// The charge-item slot (`DimensionalCellTileEntity.SLOT_CHARGEITEM`): an energy item is charged
/// here at 30,000 FE a tick out of the pool (upstream's `handleChargingItem`).
const DIM_CHARGE_SLOT: usize = 2;
/// Three slots: the card, the card-copy slot and the charge item.
const DIM_SLOTS: usize = 3;
/// The dimensional cell's menu type
/// (`data/rftoolspower/horizon/menu/dimensional_cell_menu.json`): the three container slots
/// upstream's `ContainerFactory` declares plus the three data slots the screen draws.
pub(crate) const DIM_MENU: &str = "rftoolspower:dimensional_cell_menu";
/// The saved lifetime counters the Stats button clears (upstream keeps `totalInserted` /
/// `totalExtracted` in memory; a port must save what a button clears).
const KEY_INSERTED: &str = "inserted";
const KEY_EXTRACTED: &str = "extracted";
/// The channel of the card last seen in the link slot, so a card *removal* can unbind while a
/// restored cell (whose card did not travel) keeps its channel. -2 = never seen.
const KEY_CARD_SEEN: &str = "card_seen";
/// The data slots the screen draws, in the menu's order: the bar's per-mille fill, then the two
/// lifetime counters in kFE.
const DIM_DATA_BAR: usize = 0;
const DIM_DATA_INSERTED: usize = 1;
const DIM_DATA_EXTRACTED: usize = 2;
/// Upstream's `GuiDimensionalCell.POWERCELL_WIDTH` / `POWERCELL_HEIGHT`.
const DIM_SCREEN: [f32; 2] = [180.0, 152.0];
/// The energy bar's frame in the screen (`energyBar.hint(10, 7, 8, 54)`).
const DIM_BAR: [f32; 4] = [10.0, 7.0, 8.0, 54.0];
const DIM_BAR_HEIGHT: i32 = 54;
/// A drawn button's face and its top edge (`0xAARRGGBB`).
const BUTTON_FACE: u32 = 0xFF_50_50_50;
const BUTTON_EDGE: u32 = 0xFF_10_10_10;

/// The card's channel id: upstream's `PowerCardData` record with its single int `id`.
struct PowerCard;

impl Component for PowerCard {
    type Value = i32;

    fn id(&self) -> &str {
        POWERCARD_DATA
    }

    fn decode(&self, value: &Tag) -> Option<i32> {
        match value {
            Tag::Int(id) => Some(*id),
            Tag::Long(id) => Some(i32::try_from(*id).unwrap_or(-1)),
            Tag::Compound(_) => Some(int_or(value, "id", -1)),
            _ => None,
        }
    }

    fn encode(&self, id: i32) -> Tag {
        Tag::compound([("id", Tag::Int(id))])
    }
}

/// The channel a card stack names, -1 when it carries no link.
fn card_network(stack: &ItemStack) -> i32 {
    stack.get(&PowerCard).unwrap_or(-1)
}

/// The channel registry. The pin has no world-data attachment and no way to enumerate block
/// entities, so each cell registers `(dimension, pos)` under its card's channel on its tick;
/// members are re-validated against their own saved id on every read, so a broken or unlinked
/// cell cannot inflate a pool. Upstream's `DimensionalCellNetwork` is a saved world-data map;
/// this in-memory index is rebuilt from the world over the first tick after a load (a documented
/// deviation).
type DimMembers = HashSet<(mod_api::DimensionKey, [i32; 3])>;

static DIM_CHANNELS: LazyLock<Mutex<HashMap<i32, DimMembers>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Register a linked cell's position under its channel.
fn dim_register(level: LevelRef, pos: [i32; 3], network: i32) {
    let Some(channel) = dim_card_network(network) else {
        return;
    };
    if let Ok(mut channels) = DIM_CHANNELS.lock() {
        channels
            .entry(channel)
            .or_default()
            .insert((level.dimension(), pos));
    }
}

/// The members of a channel, positions ordered so the pool is deterministic, asked cell first.
fn dim_members(level: LevelRef, pos: [i32; 3], network: i32) -> Vec<[i32; 3]> {
    let mut others = {
        let Ok(channels) = DIM_CHANNELS.lock() else {
            return Vec::new();
        };
        channels
            .get(&network)
            .map(|set| {
                let mut positions: Vec<[i32; 3]> = set
                    .iter()
                    .filter(|(dimension, at)| *dimension == level.dimension() && *at != pos)
                    .map(|(_, at)| *at)
                    .collect();
                positions.sort_unstable();
                positions
            })
            .unwrap_or_default()
    };
    others.insert(0, pos);
    others
}

/// The cell at `pos`: its tier, clamped store and saved channel (-1 unlinked).
fn dim_cell_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<DimCell> {
    let tier = DimTier::of_block(&block_id(&*host, level, pos)?)?;
    let entity = host.block_entity(level, pos)?;
    let saved = Tag::Compound(entity.data(&*host)?);
    Some(DimCell {
        tier,
        energy: clamped_dim_energy(tier, int(&saved, KEY_ENERGY)),
        network: int_or(&saved, KEY_NETWORK, -1),
    })
}

/// One cell's store clamped to its own tier's capacity.
fn clamped_dim_energy(tier: DimTier, energy: i32) -> i32 {
    energy.clamp(0, tier.capacity())
}

/// The `minecraft:block_entity_data` compound a broken dimensional cell writes onto its item:
/// the artefact's `energy` and `networkId` fields (this port's `network` saved key), tagged with
/// the cell's block entity type. A fresh, unlinked cell has nothing to carry.
fn dim_drop_compound(tier: DimTier, saved: &Tag) -> Option<Compound> {
    let payload = dim_drop_payload(&DimCell {
        tier,
        energy: int(saved, KEY_ENERGY),
        network: int_or(saved, KEY_NETWORK, -1),
    });
    if payload.energy == 0 && payload.network_id == -1 {
        return None;
    }
    let mut compound = Compound::new();
    compound.insert(KEY_ENERGY.into(), Tag::Int(payload.energy));
    compound.insert(KEY_NETWORK.into(), Tag::Int(payload.network_id));
    Some(entity_data_patch(&compound, DIM_TYPE_ID))
}

/// Write a cell's store and channel back, keeping the block entity type's id.
fn write_dim_cell(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    energy: i32,
    network: i32,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let Some(mut saved) = entity.data(&*host) else {
        return false;
    };
    saved.insert(KEY_ENERGY.into(), Tag::Int(energy));
    saved.insert(KEY_NETWORK.into(), Tag::Int(network));
    entity.replace_data(host, saved).unwrap_or(false)
}

/// The pool the cell at `pos` belongs to, the asked cell first. An unlinked cell is its own pool.
fn dim_pool(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    self_state: Option<DimCell>,
) -> Vec<DimCell> {
    let Some(asked) = self_state.or_else(|| dim_cell_at(host, level, pos)) else {
        return Vec::new();
    };
    let mut cells = vec![asked];
    let Some(network) = dim_card_network(asked.network) else {
        return cells;
    };
    for at in dim_members(level, pos, network) {
        if at == pos {
            continue;
        }
        let Some(cell) = dim_cell_at(host, level, at) else {
            continue;
        };
        if cell.network == network {
            cells.push(cell);
        }
    }
    cells
}

/// The six face modes of a dimensional cell, saved in the powercell's own six-digit string.
fn dim_sides(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Sides {
    let Some(entity) = host.block_entity(level, pos) else {
        return Sides::fresh();
    };
    let Some(saved) = entity.data(host) else {
        return Sides::fresh();
    };
    read_sides_from(&Tag::Compound(saved))
}

/// `DimensionalCellTileEntity.SidedHandler`: the pool's store and capacity, taking FE only
/// through an `INPUT` face and never giving any out through the capability (it pushes on tick).
struct DimEnergy {
    at: BlockSide,
}

impl DimEnergy {
    fn pool(&self, host: &mut dyn ServerHost) -> Vec<DimCell> {
        dim_pool(host, self.at.level, self.at.pos, None)
    }
}

impl EnergyHandler for DimEnergy {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        u32::try_from(dim_stored(&self.pool(host)).min(i64::from(i32::MAX))).unwrap_or(0)
    }

    fn capacity(&self, host: &mut dyn ServerHost) -> u32 {
        u32::try_from(dim_capacity(&self.pool(host)).min(i64::from(i32::MAX))).unwrap_or(0)
    }

    fn insert(&self, host: &mut dyn ServerHost, _tx: &Transaction, amount: u32) -> u32 {
        if amount == 0 {
            return 0;
        }
        let Some(face) = self.at.side else {
            return 0;
        };
        if dim_sides(&*host, self.at.level, self.at.pos).get(face_index(face)) != SideMode::Input {
            return 0;
        }
        let mut cells = self.pool(host);
        if cells.is_empty() {
            return 0;
        }
        let before: Vec<i32> = cells.iter().map(|cell| cell.energy).collect();
        let taken = dim_receive(&mut cells, amount);
        for (index, cell) in cells.iter().enumerate() {
            if before[index] == cell.energy {
                continue;
            }
            let positions = dim_members(self.at.level, self.at.pos, cells[0].network);
            if let Some(at) = positions.get(index).copied() {
                let _ = write_dim_cell(host, self.at.level, at, cell.energy, cell.network);
            }
        }
        add_dim_stat(
            host,
            self.at.level,
            self.at.pos,
            KEY_INSERTED,
            i64::from(taken),
        );
        taken
    }

    fn extract(&self, _host: &mut dyn ServerHost, _tx: &Transaction, _amount: u32) -> u32 {
        0
    }
}

/// Declare one dimensional-cell block: one shared block entity type, a custom energy capability
/// and a Part. Called for each of the four tier ids.
fn declare_dim_cell(r: &mut dyn Registrar, block_id: &str) {
    let block = r.block_key(block_id);
    r.block_container(&block, dim_container());
    r.block_capability(&ENERGY, &block, |_host, side, _state, entity| {
        if entity.is_some() {
            Some(Box::new(DimEnergy { at: side }) as Box<dyn EnergyHandler>)
        } else {
            None
        }
    });
    let item = r.item_key(block_id);
    DIM_ITEM_KEYS
        .lock()
        .expect("dimensional cell item keys lock poisoned")
        .insert(block_id.to_owned(), item);
    r.item_part(item, DimCellItemPart);
}

/// A placed dimensional cell restores the store and channel a `block_entity_data` item carried,
/// clamping the store to its own tier (upstream's `setPlacedBy` plus the network's insert clamp).
pub(crate) struct DimCellItemPart;

#[mod_api::horizon_part]
impl ItemPart for DimCellItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(level) = event
            .placer
            .and_then(|player| player.level(&*host))
            .or_else(|| in_place_level(host))
        else {
            return;
        };
        let Some(tier) = DimTier::of_block(&block_id(&*host, level, event.pos).unwrap_or_default())
        else {
            return;
        };
        let Some(cell) = dim_cell_at(host, level, event.pos) else {
            return;
        };
        let restored = dim_restore_payload(
            DimCellPayload {
                energy: cell.energy,
                network_id: cell.network,
            },
            tier.capacity(),
        );
        if restored.energy == cell.energy && restored.network_id == cell.network {
            return;
        }
        let _ = write_dim_cell(host, level, event.pos, restored.energy, restored.network_id);
    }
}

/// A dimensional cell: it ticks to push out of its `OUTPUT` faces, registers its channel and a
/// click reads it (or inserts a card or a charge item).
pub(crate) struct DimCellPart {
    queue: Arc<Mutex<ChargeQueue>>,
}

#[mod_api::horizon_part]
impl BlockPart for DimCellPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        dim_cell_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        dim_cell_click(host, event.click, None)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for DimCellPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = in_place_level(host);
        if event.entity.items.len() != DIM_SLOTS {
            event.entity.items.resize(DIM_SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let Some(tier) = level
            .and_then(|level| DimTier::of_block(&block_id(&*host, level, pos).unwrap_or_default()))
        else {
            if let Tag::Compound(nbt) = saved {
                event.entity.nbt = nbt;
            }
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        // The GUI's slots are the container's other writer (the click is the first): a card that
        // arrived through the menu links or unbinds the cell and a card in the copy slot receives
        // the cell's channel, exactly upstream's `onUpdateSlot`.
        let mut changed = {
            let items = event.entity.items.as_mut_slice();
            reconcile_dim_card_slots(items, &mut saved)
        };
        let own = DimCell {
            tier,
            energy: clamped_dim_energy(tier, int(&saved, KEY_ENERGY)),
            network: int_or(&saved, KEY_NETWORK, -1),
        };
        if let Some(level) = level {
            dim_register(level, pos, own.network);
        }
        changed |= tick_dim_cell(host, level, pos, own, &mut saved);
        // The menu's data slots: the screen's bar and stats draw them and `dimui` prints them.
        if let Some(level) = level {
            let data = dim_menu_values(host, level, pos, own, &saved);
            if event.entity.data != data {
                event.entity.data = data;
                changed = true;
            }
        }
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        // An item in the charge slot needs the level tick's end, where the block entity is back in
        // the world and its item capability answers — queued regardless of any OUTPUT face, exactly
        // as upstream calls handleChargingItem before sendOutEnergy.
        if let Some(level) = level
            && event
                .entity
                .items
                .get(DIM_CHARGE_SLOT)
                .is_some_and(Option::is_some)
            && let Ok(mut queue) = self.queue.lock()
        {
            queue.push(level, pos);
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    /// The cell's 180 x 152 screen, upstream's `GuiDimensionalCell` window.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(dim_screen())
    }

    /// The energy bar, the four buttons, the `Link:` label and the counters, from the data slots.
    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        draw_dim_screen(event.draw, event.origin, event.data);
    }

    /// A press on a button becomes its menu button id; a press elsewhere is no button.
    fn screen_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.right {
            return None;
        }
        DimGuiButton::at(event.at).map(DimGuiButton::id)
    }

    /// The server side of a button press: every face set, or the stats cleared.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        apply_dim_button(host, event);
    }
}

/// Keep the GUI's two card slots in step with the cell the way upstream's `onUpdateSlot` does on
/// every slot change: a linked card in the link slot binds the cell, a card *removed* from it
/// unbinds (only when one was seen there, so a restored cell keeps the channel its item
/// carried), and a card in the copy slot receives the cell's channel.
fn reconcile_dim_card_slots(items: &mut [Option<ItemStack>], saved: &mut Tag) -> bool {
    let mut changed = false;
    let network = int_or(saved, KEY_NETWORK, -1);
    let seen = int_or(saved, KEY_CARD_SEEN, -2);
    match items.get(DIM_CARD_SLOT).and_then(Option::as_ref) {
        Some(card) => {
            let id = card_network(card);
            if id >= 0 {
                if id != network {
                    set_int(saved, KEY_NETWORK, id);
                    changed = true;
                }
                if seen != id {
                    set_int(saved, KEY_CARD_SEEN, id);
                    changed = true;
                }
            }
        }
        None => {
            if seen != -2 {
                if network != -1 {
                    set_int(saved, KEY_NETWORK, -1);
                }
                set_int(saved, KEY_CARD_SEEN, -2);
                changed = true;
            }
        }
    }
    let network = int_or(saved, KEY_NETWORK, -1);
    if let Some(card) = items.get_mut(DIM_COPY_SLOT).and_then(Option::as_mut)
        && card_network(card) != network
        && card.set(&PowerCard, network).is_ok()
    {
        changed = true;
    }
    changed
}

/// The menu's data slots for a cell: the bar's per-mille fill and the two lifetime counters.
fn dim_menu_values(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    own: DimCell,
    saved: &Tag,
) -> Vec<i32> {
    let cells = dim_pool(host, level, pos, Some(own));
    vec![
        dim_bar_value(dim_stored(&cells), dim_capacity(&cells)),
        dim_stats_slot(long(saved, KEY_INSERTED)),
        dim_stats_slot(long(saved, KEY_EXTRACTED)),
    ]
}

/// Rewrite the menu's data slots from the block entity's saved state, at the level tick's post
/// where a container write has just reloaded the block entity and emptied the transient vector.
fn refresh_dim_menu(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(tier) = DimTier::of_block(&block_id(&*host, level, pos).unwrap_or_default()) else {
        return;
    };
    let saved = {
        let Some(entity) = host.block_entity(level, pos) else {
            return;
        };
        let Some(saved) = entity.data(&*host) else {
            return;
        };
        Tag::Compound(saved)
    };
    let own = DimCell {
        tier,
        energy: clamped_dim_energy(tier, int(&saved, KEY_ENERGY)),
        network: int_or(&saved, KEY_NETWORK, -1),
    };
    let data = dim_menu_values(host, level, pos, own, &saved);
    if let Some(entity) = host.block_entity(level, pos) {
        let _ = entity.set_data_slots(host, data);
    }
}

/// Add to one of a cell's lifetime counters (the Stats button's data), keeping the compound.
fn add_dim_stat(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], key: &str, amount: i64) {
    if amount <= 0 {
        return;
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let Some(saved) = entity.data(&*host) else {
        return;
    };
    let mut saved = Tag::Compound(saved);
    let total = long(&saved, key).saturating_add(amount);
    set_long(&mut saved, key, total);
    if let Tag::Compound(data) = saved {
        let _ = entity.replace_data(host, data);
    }
}

/// Apply a menu button press to the cell: the three all-faces buttons and the stats clear
/// (upstream's `ACTION_SETNONE`/`SETINPUT`/`SETOUTPUT`/`CLEARSTATS`).
fn apply_dim_button(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
    let Some(button) = DimGuiButton::from_id(event.context.id) else {
        return;
    };
    let pos = event.context.pos;
    let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
    match button {
        DimGuiButton::AllNone => write_sides(&mut saved, dim_all_sides(SideMode::None)),
        DimGuiButton::AllInput => write_sides(&mut saved, dim_all_sides(SideMode::Input)),
        DimGuiButton::AllOutput => write_sides(&mut saved, dim_all_sides(SideMode::Output)),
        DimGuiButton::Stats => {
            set_long(&mut saved, KEY_INSERTED, 0);
            set_long(&mut saved, KEY_EXTRACTED, 0);
        }
    }
    // The screen redraws from the data slots: write them with the new state, not a tick later.
    let data = match in_place_level(host).and_then(|level| {
        Some((
            level,
            DimTier::of_block(&block_id(&*host, level, pos).unwrap_or_default())?,
        ))
    }) {
        Some((level, tier)) => {
            let own = DimCell {
                tier,
                energy: clamped_dim_energy(tier, int(&saved, KEY_ENERGY)),
                network: int_or(&saved, KEY_NETWORK, -1),
            };
            dim_menu_values(host, level, pos, own, &saved)
        }
        None => Vec::new(),
    };
    event.entity.data = data;
    if let Tag::Compound(nbt) = saved {
        event.entity.nbt = nbt;
    }
}

/// The cell's menu Part: upstream's `ContainerFactory` item predicates. The two card slots take
/// a powercell card; the charge slot is generic (the click is what asks for an energy item, as
/// the menu rule's host is read-only).
pub(crate) struct DimMenuPart;

#[mod_api::horizon_part]
impl MenuPart for DimMenuPart {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != DIM_MENU || event.container != MenuContainer::Main {
            return;
        }
        if event.slot == DIM_CARD_SLOT || event.slot == DIM_COPY_SLOT {
            event.may_place = event.stack.item().id(host) == POWERCELL_CARD;
        }
    }
}

/// Draw the cell's screen: the energy bar at `(10,7)` 8 x 54 from data slot 0 (per-mille), the
/// four buttons, the `Link:` label and the two kFE counters.
fn draw_dim_screen(draw: &mut dyn DrawContext, origin: [f32; 2], data: &[i32]) {
    let frame = [
        origin[0] + DIM_BAR[0],
        origin[1] + DIM_BAR[1],
        DIM_BAR[2],
        DIM_BAR[3],
    ];
    draw.fill(frame, BAR_FRAME);
    let value = data.get(DIM_DATA_BAR).copied().unwrap_or(0);
    let filled = dim_bar_height(value, DIM_BAR_HEIGHT);
    if filled > 0 {
        let filled = f32::from(u16::try_from(filled).unwrap_or(0));
        draw.fill(
            [
                frame[0] + 1.0,
                frame[1] + frame[3] - filled,
                frame[2] - 2.0,
                filled,
            ],
            BAR_FILL,
        );
    }
    for button in DimGuiButton::ALL {
        let [x, y, w, h] = button.rect();
        draw.fill([origin[0] + x, origin[1] + y, w, h], BUTTON_FACE);
        draw.fill([origin[0] + x, origin[1] + y, w, 1.0], BUTTON_EDGE);
        draw.text(
            button.label(),
            [origin[0] + x + 2.0, origin[1] + y + 3.0],
            LABEL,
            false,
        );
    }
    draw.text("Link:", [origin[0] + 26.0, origin[1] + 30.0], LABEL, false);
    let inserted = data.get(DIM_DATA_INSERTED).copied().unwrap_or(0);
    let extracted = data.get(DIM_DATA_EXTRACTED).copied().unwrap_or(0);
    draw.text(
        &format!("+{inserted}k"),
        [origin[0] + 100.0, origin[1] + 27.0],
        LABEL,
        false,
    );
    draw.text(
        &format!("-{extracted}k"),
        [origin[0] + 100.0, origin[1] + 37.0],
        LABEL,
        false,
    );
}

/// One dimensional-cell tick: push each `OUTPUT` face's per-side budget into its neighbour,
/// spending it from the pool (upstream's `sendOutEnergy`:319-344). Cells never push into one
/// another — linked cells share a pool, they do not feed each other.
fn tick_dim_cell(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    own: DimCell,
    saved: &mut Tag,
) -> bool {
    let Some(level) = level else {
        return false;
    };
    // A block entity is out of the world during its own tick, so a host read of this cell's
    // saved compound can be stale (the powercell's tick has the same rule): read `saved`.
    let sides = read_sides_from(saved);
    if !sides.any_output() {
        return false;
    }
    let mut cells = dim_pool(host, level, pos, Some(own));
    if cells.is_empty() {
        return false;
    }
    let mut budget = dim_stored(&cells);
    let per_face = i64::from(own.tier.per_side());
    let mut moved = 0_i64;
    for (face, direction) in Direction::ALL.into_iter().enumerate() {
        if sides.get(face) != SideMode::Output || budget == 0 {
            continue;
        }
        let normal = direction.normal();
        let target = [pos[0] + normal[0], pos[1] + normal[1], pos[2] + normal[2]];
        if DimTier::of_block(&block_id(&*host, level, target).unwrap_or_default()).is_some() {
            continue;
        }
        let Some(handler) = level.capability(host, &ENERGY, target, Some(direction.opposite()))
        else {
            continue;
        };
        let offer = u32::try_from(budget.min(per_face)).unwrap_or(0);
        if offer == 0 {
            continue;
        }
        let received = host
            .transaction(|host, tx| -> Result<u32, ()> { Ok(handler.insert(host, tx, offer)) })
            .unwrap_or(0)
            .min(offer);
        budget -= i64::from(received);
        moved += i64::from(received);
    }
    if moved == 0 {
        return false;
    }
    let before: Vec<i32> = cells.iter().map(|cell| cell.energy).collect();
    dim_extract(&mut cells, u32::try_from(moved).unwrap_or(0));
    let positions = dim_members(level, pos, cells[0].network);
    let mut written = false;
    for (index, cell) in cells.iter().enumerate() {
        if before[index] == cell.energy {
            continue;
        }
        if index == 0 {
            set_int(saved, KEY_ENERGY, cell.energy);
            written = true;
        } else if let Some(at) = positions.get(index).copied()
            && write_dim_cell(host, level, at, cell.energy, cell.network)
        {
            written = true;
        }
    }
    // The lifetime counter the GUI's Stats button clears: what this cell gave out.
    if moved > 0 {
        let total = long(saved, KEY_EXTRACTED).saturating_add(moved);
        set_long(saved, KEY_EXTRACTED, total);
        written = true;
    }
    written
}

/// One dimensional cell's readout line, as `/rftoolspower dimcell` and a click print it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn dim_cell_line(
    pos: [i32; 3],
    cell: &DimCell,
    stored: i64,
    capacity: i64,
    cells: usize,
    sides: Sides,
    charge: Option<(&str, u32, u32, bool)>,
    copy: Option<(&str, u32, i32)>,
    t: i64,
    nonce: Option<&str>,
) -> String {
    let charge = match charge {
        Some((item, count, fe, cap)) => format!(
            "{item} x{count} ({fe} FE, cap={})",
            if cap { "yes" } else { "no" }
        ),
        None => "empty".to_owned(),
    };
    let copy = match copy {
        Some((item, count, net)) => format!("{item} x{count} (net={net})"),
        None => "empty".to_owned(),
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Dimensional Cell at {},{},{}: tier={} local={}/{} network={}/{} n={} net={} sides={} \
         charge {charge} copy {copy} t={t}{suffix}",
        pos[0],
        pos[1],
        pos[2],
        cell.tier.name(),
        cell.energy,
        cell.tier.capacity(),
        stored.min(i64::from(i32::MAX)),
        capacity.min(i64::from(i32::MAX)),
        cells,
        cell.network,
        sides.names(),
    )
}

/// The readout for the cell at `pos`, or [`NO_DIM_CELL`].
pub(crate) fn dim_cell_status_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    let Some(cell) = dim_cell_at(host, level, pos) else {
        return NO_DIM_CELL.to_owned();
    };
    let cells = dim_pool(host, level, pos, None);
    // The charge-slot item's FE is read through its own `ITEM_ENERGY` capability — the same handler
    // the level-tick charge inserts into, so the readout is the item's component value.
    let charge = host
        .block_entity(level, pos)
        .and_then(|entity| {
            entity
                .item_slot(&*host, DIM_CHARGE_SLOT as u32)
                .ok()
                .flatten()
        })
        .map(|stack| {
            let item = stack.item().id(&*host).to_owned();
            let count = stack.count();
            let place = ItemPlace::BlockEntity {
                level,
                pos,
                side: None,
                slot: DIM_CHARGE_SLOT,
            };
            let handler = place.capability(&mut *host, &mod_api::ITEM_ENERGY);
            let cap = handler.is_some();
            let fe = handler.map_or(0, |handler| handler.amount(&mut *host));
            (item, count, fe, cap)
        });
    // The copy-slot card's channel, read off the live slot stack's own typed component — the
    // value the click wrote there (`onUpdateSlot(1, stack)`), never a command-set link.
    let copy = host
        .block_entity(level, pos)
        .and_then(|entity| {
            entity
                .item_slot(&*host, DIM_COPY_SLOT as u32)
                .ok()
                .flatten()
        })
        .map(|stack| {
            (
                stack.item().id(&*host).to_owned(),
                stack.count(),
                card_network(&stack),
            )
        });
    let t = level.game_time(&*host).unwrap_or(0);
    dim_cell_line(
        pos,
        &cell,
        dim_stored(&cells),
        dim_capacity(&cells),
        cells.len(),
        dim_sides(&*host, level, pos),
        charge
            .as_ref()
            .map(|(item, count, fe, cap)| (item.as_str(), *count, *fe, *cap)),
        copy.as_ref()
            .map(|(item, count, net)| (item.as_str(), *count, *net)),
        t,
        nonce,
    )
}

/// The GUI's line for `/rftoolspower dimui`: the data slots the screen draws (the bar in
/// per-mille, the two counters in kFE) and the six faces the buttons set.
pub(crate) fn dim_ui_text(
    pos: [i32; 3],
    data: &[i32],
    sides: Sides,
    t: i64,
    nonce: Option<&str>,
) -> String {
    let bar = data.get(DIM_DATA_BAR).copied().unwrap_or(0);
    let inserted = data.get(DIM_DATA_INSERTED).copied().unwrap_or(0);
    let extracted = data.get(DIM_DATA_EXTRACTED).copied().unwrap_or(0);
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Dimensional Cell GUI at {},{},{}: bar={bar}/{DIM_BAR_MAX} inserted={inserted}k \
         extracted={extracted}k sides={} t={t}{suffix}",
        pos[0],
        pos[1],
        pos[2],
        sides.names(),
    )
}

/// The GUI line for the cell at `pos`, or [`NO_DIM_CELL`].
pub(crate) fn dim_ui_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if DimTier::of_block(&block_id(&*host, level, pos).unwrap_or_default()).is_none() {
        return NO_DIM_CELL.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_DIM_CELL.to_owned();
    };
    let data = entity.data_slots(&*host).unwrap_or_default();
    let sides = dim_sides(&*host, level, pos);
    let t = level.game_time(&*host).unwrap_or(0);
    dim_ui_text(pos, &data, sides, t, nonce)
}

/// Set one face of a dimensional cell (the stand-in for upstream's smart wrench).
pub(crate) fn set_dim_side(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    face_name: &str,
    mode_name: &str,
) -> String {
    if DimTier::of_block(&block_id(&*host, level, pos).unwrap_or_default()).is_none() {
        return NO_DIM_CELL.to_owned();
    }
    let Some(face) = dir_from_name(&face_name.to_ascii_lowercase()) else {
        return format!(
            "Dimensional Cell at {},{},{}: unknown face '{face_name}'",
            pos[0], pos[1], pos[2]
        );
    };
    let Some(mode) = SideMode::parse(mode_name) else {
        return format!(
            "Dimensional Cell at {},{},{}: unknown mode '{mode_name}'",
            pos[0], pos[1], pos[2]
        );
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_DIM_CELL.to_owned();
    };
    let Some(saved) = entity.data(&*host) else {
        return NO_DIM_CELL.to_owned();
    };
    let mut saved = Tag::Compound(saved);
    let mut sides = read_sides_from(&saved);
    if !sides.set(face_index(face), mode) {
        return NO_DIM_CELL.to_owned();
    }
    write_sides(&mut saved, sides);
    if let Tag::Compound(data) = saved {
        let _ = entity.replace_data(host, data);
    }
    let _ = entity.set_changed(&mut *host);
    format!(
        "Dimensional Cell side at {},{},{}: {} {} (sides={})",
        pos[0],
        pos[1],
        pos[2],
        dir_name(face),
        mode.name(),
        sides.names()
    )
}

/// A right click on a dimensional cell: a card with a link goes into its card slot and the cell
/// joins that channel, a blank card (or a linked card when the card slot is taken) goes into the
/// card-copy slot (slot 1) and has the cell's current channel written onto its own component
/// (upstream's `onUpdateSlot(1, stack)`), an energy item goes into its charge slot (slot 2,
/// upstream's `SLOT_CHARGEITEM` — asked of the item's own `ITEM_ENERGY` capability, as the
/// generator's charge slot asks), an empty hand opens the cell's menu (upstream's GUI), and
/// anything else is refused. The channel comes only from a card's typed component — never from a
/// chat command. Which card slot a click means is [`dim_card_route`]'s rule.
pub(crate) fn dim_cell_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    DimTier::of_block(&block_id(&*host, level, click.pos).unwrap_or_default())?;
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        // An empty hand opens the cell's menu (upstream's `useWithoutItem` opens its GUI); when
        // there is no menu to open the click still reads the machine out.
        if let Some(entity) = host.block_entity(level, click.pos)
            && let Some(player) = host.player(click.player)
            && player.open_menu(&mut *host, entity).unwrap_or(false)
        {
            return Some(InteractionResult::Success);
        }
        let line = dim_cell_status_line(host, level, click.pos, None);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    let refused = item_id(&*host, held);
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    if refused != POWERCELL_CARD {
        if hand.capability(host, &mod_api::ITEM_ENERGY).is_some() {
            insert_from_hand(host, level, click.pos, held, &hand, DIM_CHARGE_SLOT);
            return Some(InteractionResult::Success);
        }
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(
                host,
                Text::literal(format!("{refused} is not a powercell card or energy item")),
            );
        }
        return Some(InteractionResult::Success);
    }
    let card_id = card_network(held);
    let cell_network = dim_cell_at(host, level, click.pos).map_or(-1, |cell| cell.network);
    let slot_taken = |slot: usize| {
        host.block_entity(level, click.pos)
            .and_then(|entity| entity.item_slot(&*host, slot as u32).ok().flatten())
            .is_some()
    };
    let card_taken = slot_taken(DIM_CARD_SLOT);
    let copy_taken = slot_taken(DIM_COPY_SLOT);
    match dim_card_route(cell_network, card_id, card_taken, copy_taken) {
        DimCardRoute::Refuse => {
            let message = if copy_taken {
                "the card-copy slot already holds a card"
            } else if card_taken {
                "the cell already holds a card"
            } else {
                "the card carries no link and the cell has no channel to copy"
            };
            if let Some(player) = host.player(click.player) {
                let _ = player.action_bar(host, Text::literal(message));
            }
            return Some(InteractionResult::Success);
        }
        DimCardRoute::Copy => {
            // `onUpdateSlot(1, stack)`: the cell's current channel is written onto the card
            // stack itself (`PowerCellCardItem.setId`), whatever id it carried in. The write
            // happens on the clone before the hand is charged, inside the same transaction as
            // the slot insert, so a refused patch leaves the hand untouched.
            let inserted = host.transaction(|host, tx| -> Result<u32, ()> {
                let entity = host.block_entity(level, click.pos).ok_or(())?;
                if entity
                    .item_slot(&*host, DIM_COPY_SLOT as u32)
                    .ok()
                    .flatten()
                    .is_some()
                {
                    return Ok(0);
                }
                let mut card = held.clone();
                card.set_count(1).map_err(|_| ())?;
                card.set(&PowerCard, cell_network).map_err(|_| ())?;
                if hand.extract(&mut *host, tx, &ItemResource::of(held), 1) != 1 {
                    return Err(());
                }
                entity
                    .set_item_slot(&mut *host, tx, DIM_COPY_SLOT as u32, Some(card))
                    .map_err(|_| ())?;
                let _ = entity.set_changed(&mut *host);
                Ok(1)
            });
            if inserted != Ok(1)
                && let Some(player) = host.player(click.player)
            {
                let _ = player.action_bar(
                    host,
                    Text::literal("the card-copy slot already holds a card"),
                );
            }
            if inserted == Ok(1)
                && let Some(player) = host.player(click.player)
            {
                let _ = player.action_bar(
                    host,
                    Text::literal(format!("card copied from channel {cell_network}")),
                );
            }
            return Some(InteractionResult::Success);
        }
        DimCardRoute::Link => {}
    }
    let Some(network) = dim_card_network(card_id) else {
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal("the card carries no link"));
        }
        return Some(InteractionResult::Success);
    };
    let inserted = host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, click.pos).ok_or(())?;
        if entity
            .item_slot(&*host, DIM_CARD_SLOT as u32)
            .ok()
            .flatten()
            .is_some()
        {
            return Ok(0);
        }
        let mut card = held.clone();
        card.set_count(1).map_err(|_| ())?;
        if hand.extract(&mut *host, tx, &ItemResource::of(held), 1) != 1 {
            return Err(());
        }
        entity
            .set_item_slot(&mut *host, tx, DIM_CARD_SLOT as u32, Some(card))
            .map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(1)
    });
    if inserted != Ok(1) {
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal("the cell already holds a card"));
        }
        return Some(InteractionResult::Success);
    }
    let Some(entity) = host.block_entity(level, click.pos) else {
        return Some(InteractionResult::Success);
    };
    let Some(mut saved) = entity.data(&*host) else {
        return Some(InteractionResult::Success);
    };
    saved.insert(KEY_NETWORK.into(), Tag::Int(network));
    let _ = entity.replace_data(host, saved);
    dim_register(level, click.pos, network);
    if let Some(player) = host.player(click.player) {
        let _ = player.action_bar(
            host,
            Text::literal(format!("dimensional cell linked to channel {network}")),
        );
    }
    Some(InteractionResult::Success)
}

/// `/rftoolspower card`: the channel carried by the player's held card, read from its own typed
/// component. This is the carrier gate's parsed assertion; it never sets anything.
pub(crate) fn card_status_line(host: &mut dyn ServerHost, player: mod_api::PlayerRef) -> String {
    let place = ItemPlace::PlayerHand {
        player: player.uuid(),
        hand: mod_api::Hand::Main,
    };
    let Some(stack) = place.stack(host) else {
        return "Card: empty hand".to_owned();
    };
    let id = card_network(&stack);
    let item = stack.item().id(&*host).to_owned();
    format!("Card: item={item} net={id}")
}

/// The dimensional cell's container: the insert-only card slot, the copy slot and the charge slot
/// (in and out, upstream's generic charge slot), all reachable from every face. The copy slot is
/// output-only: a card enters it only by click (so the copy write on insert cannot be bypassed by
/// an automation insert) and leaves it by automation — the no-GUI stand-in for taking the copied
/// card out of upstream's GUI slot.
pub(crate) fn dim_container() -> ModContainer {
    ModContainer {
        slots: DIM_SLOTS,
        faces: std::array::from_fn(|_| vec![DIM_CARD_SLOT, DIM_COPY_SLOT, DIM_CHARGE_SLOT]),
        inputs: vec![DIM_CARD_SLOT, DIM_CHARGE_SLOT],
        outputs: vec![DIM_COPY_SLOT, DIM_CHARGE_SLOT],
        menu: Some(DIM_MENU.to_owned()),
    }
}

/// The dimensional cell's screen: upstream's 180 x 152 window, its three slots at the
/// `ContainerFactory` pixels (card 28,8; copy 64,30; charge 64,8) and the player inventory at
/// (10,70); the engine draws the title and the "Inventory" label as upstream's screen does.
pub(crate) fn dim_screen() -> Screen {
    Screen {
        width: DIM_SCREEN[0],
        height: DIM_SCREEN[1],
        slots: vec![
            screen_slot([28.0, 8.0]),
            screen_slot([64.0, 30.0]),
            screen_slot([64.0, 8.0]),
        ],
        inventory_x: 10.0,
        inventory_y: 70.0,
        own_labels: false,
        own_background: false,
        ..Screen::default()
    }
}

// ---------------------------------------------------------------------------
// The Part
// ---------------------------------------------------------------------------

/// The Coal Generator: it ticks, and a click puts fuel in its slot.
pub(crate) struct GeneratorPart {
    queue: Arc<Mutex<ChargeQueue>>,
}

/// The generator's menu Part: the three slots' admission rules, upstream's `ContainerFactory`
/// predicates (a valid fuel in slot 0, an energy item in slot 1, the infusion component in slot
/// 2). The charge slot's energy-item rule cannot be asked here: the menu rule's host is a
/// read-only `Host` with no item capability, so automation may still put anything there and the
/// click (which has a mutable host) is the routed path - the injector's recorded limit.
pub(crate) struct GeneratorMenuPart;

/// The generator's screen: upstream's `coalgenerator.gui` window (180 x 152), the fuel and
/// charge slots at their `ContainerFactory` pixels (82,24) and (118,24), the infusion carrier one
/// 36-pixel pitch left of the fuel slot (46,24 - the port's own third slot has no upstream
/// position), the player inventory at McJtyLib's (10,70), and the energy bar's frame at (10,7),
/// 8 x 54 (`energybar { hint(10,7,8,54) }`).
pub(crate) fn generator_screen() -> Screen {
    Screen {
        width: 180.0,
        height: 152.0,
        slots: vec![
            screen_slot([82.0, 24.0]),
            screen_slot([118.0, 24.0]),
            screen_slot([46.0, 24.0]),
        ],
        inventory_y: 70.0,
        inventory_x: 10.0,
        own_labels: false,
        own_background: false,
        ..Screen::default()
    }
}

/// The energy bar's frame in the screen: upstream's `hint(10, 7, 8, 54)`.
const ENERGY_BAR: [f32; 4] = [10.0, 7.0, 8.0, 54.0];
/// The bar's filled height in GUI pixels, as the pure rule takes it.
const ENERGY_BAR_HEIGHT: i32 = 54;

/// Draw the coal generator's screen: the energy bar at (10,7) 8 x 54 from the menu's
/// `[energy/32, capacity/32]`, and the redstone choice widget at (154,46) 16 x 16 captioned with
/// its mode.
fn draw_generator_screen(draw: &mut dyn DrawContext, origin: [f32; 2], data: &[i32]) {
    let capacity = data.get(1).copied().unwrap_or(0).max(0) * MENU_SCALE;
    let displayed = displayed_energy(data.first().copied().unwrap_or(0), capacity);
    let frame = [
        origin[0] + ENERGY_BAR[0],
        origin[1] + ENERGY_BAR[1],
        ENERGY_BAR[2],
        ENERGY_BAR[3],
    ];
    draw.fill(frame, BAR_FRAME);
    let filled_px = energy_bar_height(displayed, capacity, ENERGY_BAR_HEIGHT);
    if filled_px > 0 {
        let filled = f32::from(u16::try_from(filled_px).unwrap_or(0));
        draw.fill(
            [
                frame[0] + 1.0,
                frame[1] + frame[3] - filled,
                frame[2] - 2.0,
                filled,
            ],
            BAR_FILL,
        );
    }
    // The redstone choice widget at (154,46): a 16 x 16 face captioned with its mode.
    let mode = generator_redstone(data);
    let at = [
        origin[0] + GENERATOR_REDSTONE[0],
        origin[1] + GENERATOR_REDSTONE[1],
    ];
    draw.fill(
        [at[0], at[1], GENERATOR_REDSTONE[2], GENERATOR_REDSTONE[3]],
        BUTTON_FACE,
    );
    draw.fill([at[0], at[1], GENERATOR_REDSTONE[2], 1.0], BUTTON_EDGE);
    draw.text(mode.short(), [at[0] + 2.0, at[1] + 4.0], LABEL, false);
}

/// The bar's fill colour and frame colour (`0xAARRGGBB`): a green column on a dark well, as
/// McJtyLib's energy bar draws its filled portion.
const BAR_FILL: u32 = 0xFF_3C_C0_3C;
const BAR_FRAME: u32 = 0xFF_20_20_20;

#[mod_api::horizon_part]
impl BlockPart for GeneratorPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        generator_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        generator_click(host, event.click, None)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for GeneratorPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound; the tick fills it.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: it ticks. Never clear a value an earlier mod set.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: fuel, burn, FE and the `lit` mirror.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = in_place_level(host);
        if event.entity.items.len() != SLOTS {
            event.entity.items.resize(SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let items = &mut event.entity.items;
        let mut changed = tick_generator(host, level, pos, &mut saved, items);
        // The menu's data slots: the screen's energy bar and redstone widget draw them and the
        // info readout prints them. The wire's value is a short, so the bar is the store in units
        // of 32 and the widget's slot is the redstone mode's ordinal. The tick's view exposes them
        // as a plain field (`ModBlockEntityView.data`), as rftoolsbase's machine does.
        let data = generator_menu_data(&read_generator(&saved), read_redstone_mode(&saved));
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if event.entity.data != data {
            event.entity.data = data.to_vec();
            changed = true;
        }
        // The level tick's end: an item in the charge slot needs it (the block entity is back in
        // the world and its item capability answers), and the menu's transient data slots are
        // rewritten there after every container write. Every ticking generator queues.
        if let Some(level) = level
            && let Ok(mut queue) = self.queue.lock()
        {
            queue.push(level, pos);
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    /// The generator's 180 x 152 screen with its three slots and inventory.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(generator_screen())
    }

    /// The energy bar and the redstone widget of the screen, drawn from the menu's data slots
    /// `[energy/32, capacity/32, mode ordinal]` (upstream's `EnergyBar` and `ImageChoiceLabel`).
    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        draw_generator_screen(event.draw, event.origin, event.data);
    }

    /// A press on the redstone widget becomes its menu button id; anything else is no button.
    fn screen_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.right {
            return None;
        }
        GeneratorGuiButton::at(event.at).map(GeneratorGuiButton::id)
    }

    /// The server side of a press: the redstone mode cycles, and the menu data is rewritten.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        apply_generator_button(host, event);
    }
}

/// Apply a menu button press to the coal generator: the redstone widget cycles the mode, and
/// the menu's data slots are rewritten from the new state (the screen redraws from them at once).
fn apply_generator_button(_host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
    let Some(button) = GeneratorGuiButton::from_id(event.context.id) else {
        return;
    };
    let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
    let state = read_generator(&saved);
    let mut mode = read_redstone_mode(&saved);
    generator_press(&mut mode, button);
    write_redstone_mode(&mut saved, mode);
    event.entity.data = generator_menu_data(&state, mode).to_vec();
    if let Tag::Compound(nbt) = saved {
        event.entity.nbt = nbt;
    }
}

#[mod_api::horizon_part]
impl MenuPart for GeneratorMenuPart {
    /// The coal generator menu's slot rules: the fuel slot takes a valid fuel, the infusion slot
    /// the carrier component; the charge slot's energy-item rule is the click's (the read host
    /// has no item capability).
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != GENERATOR_MENU || event.container != MenuContainer::Main {
            return;
        }
        match event.slot {
            FUEL_SLOT => event.may_place = Fuel::of(&event.stack.item().id(host)).is_some(),
            UPGRADE_SLOT => event.may_place = event.stack.get(&Infusable).is_some(),
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// The endergenic generator and the pearl injector
// ---------------------------------------------------------------------------

/// `rftoolspower:endergenic` (`EndergenicModule.ENDERGENIC`).
pub(crate) const ENDERGENIC: &str = "rftoolspower:endergenic";
/// Its block entity type, named apart from its block for the reason [`GENERATOR_TYPE`] is.
const ENDERGENIC_TYPE: &str = "endergenic_block_entity";
/// That type's registry id, which the endergenic item's `block_entity_data` names.
const ENDERGENIC_TYPE_ID: &str = "rftoolspower:endergenic_block_entity";
/// `rftoolspower:pearl_injector` (`EndergenicModule.PEARL_INJECTOR`).
pub(crate) const INJECTOR: &str = "rftoolspower:pearl_injector";
const INJECTOR_TYPE: &str = "pearl_injector_block_entity";
/// The injector's menu type (`data/rftoolspower/horizon/menu/pearl_injector_menu.json`):
/// upstream's 9×2 pearl buffer, with no data slots (its GUI is slots and a texture only).
pub(crate) const INJECTOR_MENU: &str = "rftoolspower:pearl_injector_menu";
/// The generator's saved fields (upstream's `charging`, `age`, `dest`, `distance`, `prevIn`,
/// `pearls`, plus the counters the readout prints).
const KEY_CHARGING: &str = "charging";
const KEY_AGE: &str = "age";
const KEY_DEST: &str = "dest";
const KEY_DISTANCE: &str = "distance";
const KEY_PREV: &str = "prev";
const KEY_PEARLS: &str = "pearls";
const KEY_GAINED: &str = "gained";
const KEY_SPENT: &str = "spent";
const KEY_LAUNCHED: &str = "launched";
const KEY_DROPPED: &str = "dropped";
const KEY_ARRIVED: &str = "arrived";
/// Why the last pearl was dropped (upstream's `lastPearlsLostReason`, kept for the readout).
const KEY_LOSS: &str = "loss";
/// The statistics window's saved fields: its countdown, its accumulators (upstream's `ticks`,
/// `rfGained`, `rfLost`, `pearlsLaunched`, `pearlsLost`, `chargeCounter`) and the last completed
/// window's values the GUI shows (upstream's `last*` fields, transient but kept here because the
/// tick reply discards payload edits it is not told about).
const KEY_STATS_TICKS: &str = "stats_ticks";
const KEY_WIN_GAINED: &str = "win_gained";
const KEY_WIN_SPENT: &str = "win_spent";
const KEY_WIN_LAUNCHED: &str = "win_launched";
const KEY_WIN_LOST: &str = "win_lost";
const KEY_WIN_CHANCES: &str = "win_chances";
const KEY_LAST_RFPT: &str = "last_rfpt";
const KEY_LAST_LOST: &str = "last_lost";
const KEY_LAST_LAUNCHED: &str = "last_launched";
const KEY_LAST_CHANCES: &str = "last_chances";
/// What a read where no generator / no injector stands answers.
const NO_ENDERGENIC: &str = "No RFTools Power endergenic generator there.";
const NO_INJECTOR: &str = "No RFTools Power pearl injector there.";

/// The endergenic's menu type (`data/rftoolspower/horizon/menu/endergenic_menu.json`):
/// upstream's container has no slots; this port's one carrier slot plus the six data slots its
/// screen draws (the bar and the four 5-second statistics).
pub(crate) const ENDERGENIC_MENU: &str = "rftoolspower:endergenic_menu";
/// Upstream's `GuiEndergenic` window (`endergenic.gui`'s `size(190,110)`).
const ENDERGENIC_SCREEN: [f32; 2] = [190.0, 110.0];

/// The energy bar's frame: upstream's `energybar { desired(-1,12) }` inside the panel's border.
const ENDERGENIC_BAR: [f32; 4] = [4.0, 4.0, 182.0, 12.0];
/// The bar's filled length in GUI pixels.
const ENDERGENIC_BAR_WIDTH: i32 = 180;
/// The four statistics rows' y in the window, 14 apart (upstream's textfield height), under the
/// "Averages over last 5 seconds:" label.
const ENDERGENIC_ROW_YS: [f32; 4] = [28.0, 42.0, 56.0, 70.0];
/// Where a row's label and its value field start (upstream's 70-wide label, 90-wide textfield).
const ENDERGENIC_LABEL_X: f32 = 4.0;
const ENDERGENIC_VALUE_X: f32 = 74.0;

/// The endergenic's screen: upstream's 190 x 110 window, this port's carrier slot at (170, 28)
/// beside the first statistics row and the player inventory at (8, 84) as `GenericGuiContainer`
/// draws it.
pub(crate) fn endergenic_screen() -> Screen {
    Screen {
        width: ENDERGENIC_SCREEN[0],
        height: ENDERGENIC_SCREEN[1],
        slots: vec![screen_slot([170.0, 28.0])],
        inventory_x: 8.0,
        inventory_y: 84.0,
        own_labels: false,
        own_background: false,
        ..Screen::default()
    }
}

/// Draw the endergenic's screen: the horizontal energy bar from the menu's 160-FE units, the
/// "Averages over last 5 seconds:" label and the four statistics lines, as `GuiEndergenic`'s
/// energy bar and text fields show them.
fn draw_endergenic_screen(draw: &mut dyn DrawContext, origin: [f32; 2], data: &[i32]) {
    let displayed = crate::runtime::displayed_endergenic_energy(data.first().copied().unwrap_or(0));
    let frame = [
        origin[0] + ENDERGENIC_BAR[0],
        origin[1] + ENDERGENIC_BAR[1],
        ENDERGENIC_BAR[2],
        ENDERGENIC_BAR[3],
    ];
    draw.fill(frame, BAR_FRAME);
    let filled_px =
        crate::runtime::energy_bar_width(displayed, ENDERGENIC_CAPACITY, ENDERGENIC_BAR_WIDTH);
    if filled_px > 0 {
        let filled = f32::from(u16::try_from(filled_px).unwrap_or(0));
        draw.fill(
            [frame[0] + 1.0, frame[1] + 1.0, filled, frame[3] - 2.0],
            BAR_FILL,
        );
    }
    draw.text(
        "Averages over last 5 seconds:",
        [origin[0] + ENDERGENIC_LABEL_X, origin[1] + 18.0],
        LABEL,
        false,
    );
    let value = |slot: usize| data.get(slot).copied().unwrap_or(0);
    let rows = [
        ("Gain:", format!("{} RF/tick", value(2))),
        ("Lost:", format!("{} pearls", value(3))),
        ("Launched:", format!("{} pearls", value(4))),
        ("Chances:", format!("{} times", value(5))),
    ];
    for ((label, text), y) in rows.iter().zip(ENDERGENIC_ROW_YS) {
        draw.text(
            label,
            [origin[0] + ENDERGENIC_LABEL_X, origin[1] + y],
            LABEL,
            false,
        );
        draw.text(
            text.as_str(),
            [origin[0] + ENDERGENIC_VALUE_X, origin[1] + y],
            LABEL,
            false,
        );
    }
}

// The ender monitor (`EndergenicModule.ENDER_MONITOR`). Its type is named apart from its block
// for the reason [`GENERATOR_TYPE`] is; it carries no container and no buffer.
/// `rftoolspower:ender_monitor`.
pub(crate) const ENDER_MONITOR: &str = "rftoolspower:ender_monitor";
const ENDER_MONITOR_TYPE: &str = "ender_monitor_block_entity";
/// That type's registry id, which a broken monitor's `block_entity_data` payload names.
const ENDER_MONITOR_TYPE_ID: &str = "rftoolspower:ender_monitor_block_entity";
/// The mode it watches (upstream's `EnderMonitorData.mode`, in its codec's spelling). The
/// powercell's `mode` key is a different value on a different block, so this one is named apart.
const KEY_MONITOR_MODE: &str = "mode";
/// Upstream's saved `needPulse`, which the tick spends as its one-tick output.
const KEY_NEED_PULSE: &str = "needPulse";
/// The readout's pulse counter.
const KEY_PULSES: &str = "pulses";
/// The mode of the last event it armed for.
const KEY_LAST: &str = "last";
/// What a read where no ender monitor stands answers.
const NO_ENDER_MONITOR: &str = "No RFTools Power ender monitor there.";

/// A saved long, 0 when absent or of another type.
fn long(saved: &Tag, key: &str) -> i64 {
    match saved.get(key) {
        Some(Tag::Long(value)) => *value,
        Some(Tag::Int(value)) => i64::from(*value),
        _ => 0,
    }
}

/// Write one long into a saved compound.
fn set_long(saved: &mut Tag, key: &str, value: i64) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::Long(value));
    }
}

/// The endergenic's statistics window, every value clamped to what the live fields can hold.
fn read_endergenic_stats(saved: &Tag) -> crate::runtime::EndergenicStats {
    crate::runtime::EndergenicStats {
        ticks: int_or(saved, KEY_STATS_TICKS, crate::runtime::WINDOW_TICKS)
            .clamp(0, crate::runtime::WINDOW_TICKS),
        gained: long(saved, KEY_WIN_GAINED).max(0),
        spent: long(saved, KEY_WIN_SPENT).max(0),
        launched: u32::try_from(int(saved, KEY_WIN_LAUNCHED)).unwrap_or(0),
        lost: u32::try_from(int(saved, KEY_WIN_LOST)).unwrap_or(0),
        chances: u32::try_from(int(saved, KEY_WIN_CHANCES)).unwrap_or(0),
        last_rf_per_tick: long(saved, KEY_LAST_RFPT),
        last_lost: int(saved, KEY_LAST_LOST),
        last_launched: int(saved, KEY_LAST_LAUNCHED),
        last_chances: int(saved, KEY_LAST_CHANCES),
    }
}

/// Write the statistics window back into a saved compound.
fn write_endergenic_stats(saved: &mut Tag, stats: &crate::runtime::EndergenicStats) {
    set_int(saved, KEY_STATS_TICKS, stats.ticks);
    set_long(saved, KEY_WIN_GAINED, stats.gained);
    set_long(saved, KEY_WIN_SPENT, stats.spent);
    set_int(
        saved,
        KEY_WIN_LAUNCHED,
        i32::try_from(stats.launched).unwrap_or(i32::MAX),
    );
    set_int(
        saved,
        KEY_WIN_LOST,
        i32::try_from(stats.lost).unwrap_or(i32::MAX),
    );
    set_int(
        saved,
        KEY_WIN_CHANCES,
        i32::try_from(stats.chances).unwrap_or(i32::MAX),
    );
    set_long(saved, KEY_LAST_RFPT, stats.last_rf_per_tick);
    set_int(saved, KEY_LAST_LOST, stats.last_lost);
    set_int(saved, KEY_LAST_LAUNCHED, stats.last_launched);
    set_int(saved, KEY_LAST_CHANCES, stats.last_chances);
}

/// A saved position (`BlockPosTools.write`), as three ints under one key.
fn position(saved: &Tag, key: &str) -> Option<[i32; 3]> {
    match saved.get(key) {
        Some(Tag::IntArray(values)) if values.len() == 3 => Some([values[0], values[1], values[2]]),
        _ => None,
    }
}

/// Write one position as three ints under one key.
fn set_position(saved: &mut Tag, key: &str, pos: [i32; 3]) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::IntArray(pos.to_vec()));
    }
}

/// The pearls a saved compound holds (`loadAdditional`'s `pearls` list).
fn read_pearls(saved: &Tag) -> Vec<crate::runtime::Pearl> {
    let Some(Tag::List(list)) = saved.get(KEY_PEARLS) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|entry| {
            let ticks_left = int(entry, "t");
            let age = int(entry, "age");
            let destination = position(entry, KEY_DEST)?;
            Some(crate::runtime::Pearl {
                ticks_left,
                destination,
                age,
            })
        })
        .collect()
}

/// Write the pearls back in the same shape.
fn write_pearls(saved: &mut Tag, pearls: &[crate::runtime::Pearl]) {
    let list: Vec<Tag> = pearls
        .iter()
        .map(|pearl| {
            let mut entry = Compound::new();
            entry.insert("t".into(), Tag::Int(pearl.ticks_left));
            entry.insert("age".into(), Tag::Int(pearl.age));
            entry.insert(KEY_DEST.into(), Tag::IntArray(pearl.destination.to_vec()));
            Tag::Compound(entry)
        })
        .collect();
    if let Tag::Compound(nbt) = saved {
        nbt.insert(KEY_PEARLS.into(), Tag::List(list));
    }
}

/// The generator a saved compound holds, every value clamped.
pub(crate) fn read_endergenic(saved: &Tag) -> Endergenic {
    let mut state = Endergenic::restored(
        int(saved, KEY_ENERGY),
        int(saved, KEY_CHARGING),
        int(saved, KEY_AGE),
        position(saved, KEY_DEST),
        int(saved, KEY_DISTANCE),
        flag(saved, KEY_PREV),
        read_pearls(saved),
        long(saved, KEY_GAINED),
        long(saved, KEY_SPENT),
        int(saved, KEY_LAUNCHED),
        int(saved, KEY_DROPPED),
        int_or(saved, KEY_ARRIVED, -2),
    );
    state.last_loss = text(saved, KEY_LOSS).and_then(|reason| Loss::parse(&reason));
    state.stats = read_endergenic_stats(saved);
    state
}

/// Write the generator back into a saved compound.
pub(crate) fn write_endergenic(saved: &mut Tag, state: &Endergenic) {
    set_int(saved, KEY_ENERGY, state.energy);
    set_int(saved, KEY_CHARGING, state.charging);
    set_int(saved, KEY_AGE, state.age);
    match state.destination {
        Some(position) => {
            set_position(saved, KEY_DEST, position);
            set_int(saved, KEY_DISTANCE, state.distance);
        }
        None => {
            if let Tag::Compound(nbt) = &mut *saved {
                nbt.remove(&KEY_DEST.into());
            }
            set_int(saved, KEY_DISTANCE, 0);
        }
    }
    set_flag(saved, KEY_PREV, state.prev_in);
    write_pearls(saved, &state.pearls);
    write_endergenic_stats(saved, &state.stats);
    set_long(saved, KEY_GAINED, state.gained);
    set_long(saved, KEY_SPENT, state.spent);
    set_int(
        saved,
        KEY_LAUNCHED,
        i32::try_from(state.launched).unwrap_or(i32::MAX),
    );
    set_int(
        saved,
        KEY_DROPPED,
        i32::try_from(state.dropped).unwrap_or(i32::MAX),
    );
    set_int(saved, KEY_ARRIVED, state.arrived_at);
    match state.last_loss {
        Some(loss) => set_text(saved, KEY_LOSS, loss.text()),
        None => {
            if let Tag::Compound(nbt) = &mut *saved {
                nbt.remove(&KEY_LOSS.into());
            }
        }
    }
}

/// The mode a saved string names, or the attachment's default when the key is absent or unknown.
fn saved_mode(saved: &Tag) -> MonitorMode {
    text(saved, KEY_MONITOR_MODE)
        .as_deref()
        .and_then(MonitorMode::parse_saved)
        .unwrap_or_default()
}

/// The ender monitor a saved compound holds (`EnderMonitorData.mode`, `needPulse`, the counters).
pub(crate) fn read_ender_monitor(saved: &Tag) -> EnderMonitor {
    let pulses = u32::try_from(int(saved, KEY_PULSES)).unwrap_or(0);
    let last = text(saved, KEY_LAST)
        .as_deref()
        .and_then(MonitorMode::parse_saved);
    EnderMonitor::restored(saved_mode(saved), flag(saved, KEY_NEED_PULSE), pulses, last)
}

/// Write an ender monitor back into a saved compound.
pub(crate) fn write_ender_monitor(saved: &mut Tag, state: &EnderMonitor) {
    set_text(saved, KEY_MONITOR_MODE, state.mode.saved());
    set_flag(saved, KEY_NEED_PULSE, state.need_pulse);
    set_int(
        saved,
        KEY_PULSES,
        i32::try_from(state.pulses).unwrap_or(i32::MAX),
    );
    match state.last {
        Some(mode) => set_text(saved, KEY_LAST, mode.saved()),
        None => {
            if let Tag::Compound(nbt) = &mut *saved {
                nbt.remove(&KEY_LAST.into());
            }
        }
    }
}

/// The ender monitor at `pos`, if the block there is one.
fn ender_monitor_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Option<EnderMonitor> {
    if block_id(&*host, level, pos).as_deref() != Some(ENDER_MONITOR) {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let saved = entity.data(&*host)?;
    Some(read_ender_monitor(&Tag::Compound(saved)))
}

/// Write a monitor's state back to its block entity. True when it differs from what was there.
fn write_ender_monitor_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &EnderMonitor,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let Some(saved) = entity.data(&*host) else {
        return false;
    };
    let mut saved = Tag::Compound(saved);
    if read_ender_monitor(&saved) == *state {
        return false;
    }
    write_ender_monitor(&mut saved, state);
    if let Tag::Compound(data) = saved {
        let _ = entity.replace_data(host, data);
    }
    let _ = entity.set_changed(&mut *host);
    true
}

/// Something happened at the generator at `pos`: tell every ender monitor that watches it
/// (upstream's `fireMonitors`).
///
/// A monitor watches the generator its **display** faces away from (upstream's
/// `inputSide == dir.getOpposite()`), so the monitor at `pos + direction` fires when its `facing`
/// names `direction`.
pub(crate) fn fire_monitors(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    mode: MonitorMode,
) {
    for direction in Direction::ALL {
        let normal = direction.normal();
        let at = [pos[0] + normal[0], pos[1] + normal[1], pos[2] + normal[2]];
        if block_id(&*host, level, at).as_deref() != Some(ENDER_MONITOR) {
            continue;
        }
        let display = level
            .block_property(&*host, at, KEY_FACING)
            .and_then(|name| dir_from_name(name.as_str()));
        if display != Some(direction) {
            // A monitor mounted on this generator but watching another mode or another block.
            continue;
        }
        let Some(mut state) = ender_monitor_at(host, level, at) else {
            continue;
        };
        if state.notice(mode) {
            write_ender_monitor_at(host, level, at, &state);
        }
    }
}

/// The infusion int on the carrier in the endergenic's one slot, read from the live block entity
/// (the same route `/rftoolspower info` uses for the coal generator). A missing generator, slot or
/// component reads 0 — upstream's un-infused default.
fn endergenic_infused_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> i32 {
    host.block_entity(level, pos)
        .and_then(|entity| {
            entity
                .item_slot(host, ENDERGENIC_INFUSE_SLOT as u32)
                .ok()
                .flatten()
        })
        .map_or(0, |stack| infused_of(&stack))
}

/// The generator at `pos`, if the block there is one.
fn endergenic_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Endergenic> {
    if block_id(&*host, level, pos).as_deref() != Some(ENDERGENIC) {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    let saved = entity.data(&*host)?;
    Some(read_endergenic(&Tag::Compound(saved)))
}

/// Write a generator's state back to its block entity. True when it differs from what was there.
fn write_endergenic_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &Endergenic,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let Some(saved) = entity.data(&*host) else {
        return false;
    };
    let mut saved = Tag::Compound(saved);
    if read_endergenic(&saved) == *state {
        return false;
    }
    write_endergenic(&mut saved, state);
    if let Tag::Compound(data) = saved {
        let _ = entity.replace_data(host, data);
    }
    let _ = entity.set_changed(&mut *host);
    true
}

/// Something happened at the generator at `pos`: fire the monitors around it when there is a
/// level to read them from.
fn notify_monitors(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    mode: MonitorMode,
) {
    if let Some(level) = level {
        fire_monitors(host, level, pos, mode);
    }
}

/// One pearl arrives at the generator at `dest` (`EndergenicPearl.handleTick` →
/// `receivePearl`). A destination that is gone or no longer a generator loses the pearl, as
/// upstream's "where did the destination go?" does.
pub(crate) fn deliver_pearl(host: &mut dyn ServerHost, level: LevelRef, dest: [i32; 3], age: i32) {
    let Some(mut state) = endergenic_at(host, level, dest) else {
        return;
    };
    // Upstream reads `DefaultInfusable` from the *destination's* implicit component when its
    // `receivePearl` runs; here the factor is read from the carrier in that generator's one slot.
    let infused = endergenic_infused_at(&*host, level, dest);
    let gained = state.receive_infused(age, infused);
    write_endergenic_at(host, level, dest, &state);
    // Upstream's `receivePearl` fires `arrived` before it branches, and a miss then also fires
    // `lost` through `discardPearl`: an arrival outside the window pulses both monitor modes.
    fire_monitors(host, level, dest, MonitorMode::PearlArrived);
    if gained.is_none() {
        fire_monitors(host, level, dest, MonitorMode::LostPearl);
    }
}

/// A deterministic draw for the pearl-loss chance: the world time mixed with the position.
fn loss_seed(host: &dyn Host, level: Option<LevelRef>, pos: [i32; 3]) -> u64 {
    let time = level
        .and_then(|level| level.game_time(host))
        .unwrap_or(0)
        .unsigned_abs();
    let place = (u64::from(pos[0].unsigned_abs()) << 32)
        ^ (u64::from(pos[1].unsigned_abs()) << 16)
        ^ u64::from(pos[2].unsigned_abs());
    time.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ place.rotate_left(17)
}

/// The endergenic's energy push (`handleSendingEnergy`): up to 20,000 FE a tick to every
/// neighbour that answers the energy capability, from the store above the 2,000 FE reserve.
pub(crate) fn push_endergenic_energy(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    state: &mut Endergenic,
) {
    let Some(level) = level else {
        return;
    };
    for direction in Direction::ALL {
        let offer = state.send_amount();
        if offer == 0 {
            break;
        }
        let normal = direction.normal();
        let target = [pos[0] + normal[0], pos[1] + normal[1], pos[2] + normal[2]];
        let Some(handler) = level.capability(host, &ENERGY, target, Some(direction.opposite()))
        else {
            continue;
        };
        let moved = host
            .transaction(|host, tx| -> Result<u32, ()> { Ok(handler.insert(host, tx, offer)) })
            .unwrap_or(0);
        state.energy -= i32::try_from(moved).unwrap_or(0);
    }
}

/// One endergenic tick (`EndergenicTileEntity.tickOnServer`), in upstream's order: the pearls in
/// flight, then the push, then the loss chance, then the redstone edge and the state machine.
///
/// True when the saved payload changed (the engine discards a tick's edits unless it says so).
pub(crate) fn tick_endergenic(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let before = read_endergenic(saved);
    let mut state = before.clone();
    // `tickOnServer`'s first block: the 5-second window counts down before the tick's events, and
    // closes (snapshotting the averages the GUI shows) when it passes 0.
    state.stats.countdown();
    // The carrier's own component is read every tick, as upstream reads `DefaultInfusable` from its
    // `ITEM_INFUSABLE` component on the machine item (applied when the machine is placed).
    let infused = items
        .get(ENDERGENIC_INFUSE_SLOT)
        .and_then(Option::as_ref)
        .map_or(0, infused_of);
    let arrivals = state.tick_pearls();
    if let Some(level) = level {
        for (destination, age) in arrivals {
            deliver_pearl(host, level, destination, age);
        }
    }
    push_endergenic_energy(host, level, pos, &mut state);
    if state.holding() && pearl_lost(loss_seed(&*host, level, pos)) {
        state.discard(Loss::Chance);
        notify_monitors(host, level, pos, MonitorMode::LostPearl);
    }
    match state.pulse(power_at(&*host, level, pos)) {
        Pulse::Start => state.start_charging(),
        Pulse::Fire => {
            // Upstream's `firePearl`: a real launch fires `fired`, a generator with no
            // destination drops the pearl and fires `lost`.
            let fired = state.fire(false);
            notify_monitors(
                host,
                level,
                pos,
                if fired {
                    MonitorMode::PearlFired
                } else {
                    MonitorMode::LostPearl
                },
            );
        }
        Pulse::None => match state.charging {
            IDLE => {}
            HOLDING => {
                if !state.hold_infused(infused) {
                    state.discard(Loss::NotEnoughEnergy);
                    notify_monitors(host, level, pos, MonitorMode::LostPearl);
                }
            }
            _ => state.charge_step(),
        },
    }
    let changed = state != before;
    write_endergenic(saved, &state);
    changed
}

/// The redstone input at `pos`: `Level.getBestNeighborSignal`, upstream's `checkRedstone`.
fn power_at(host: &dyn Host, level: Option<LevelRef>, pos: [i32; 3]) -> i32 {
    level
        .and_then(|level| level.best_neighbor_signal(host, pos))
        .unwrap_or(0)
}

/// The generator a pearl injector feeds: upstream's `findEndergenicTileEntity` looks behind the
/// injector's front and then above it.
pub(crate) fn find_generator(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<[i32; 3]> {
    let facing = level
        .block_property(host, pos, KEY_FACING)
        .and_then(|name| dir_from_name(name.as_str()))
        .unwrap_or(Direction::North);
    [facing.opposite(), Direction::Up]
        .into_iter()
        .filter_map(|direction| {
            let normal = direction.normal();
            let at = [pos[0] + normal[0], pos[1] + normal[1], pos[2] + normal[2]];
            (block_id(host, level, at).as_deref() == Some(ENDERGENIC)).then_some(at)
        })
        .next()
}

/// Take one ender pearl from an injector's buffer (`PearlInjectorTileEntity.takePearl`). True
/// when one was taken.
pub(crate) fn take_pearl(host: &dyn Host, items: &mut [Option<ItemStack>]) -> bool {
    for slot in items.iter_mut() {
        let Some(stack) = slot.clone() else {
            continue;
        };
        if stack.count() == 0 || !injector_slot_accepts(&item_id(host, &stack)) {
            continue;
        }
        *slot = stack.shrink(1);
        return true;
    }
    false
}

/// Inject one pearl (`PearlInjectorTileEntity.injectPearl`): the pearl is taken first, and a
/// generator already holding one consumes it without firing (upstream's own order).
fn inject_pearl(
    host: &mut dyn ServerHost,
    level: LevelRef,
    generator: [i32; 3],
    items: &mut [Option<ItemStack>],
) -> bool {
    if !take_pearl(&*host, items) {
        return false;
    }
    let Some(mut state) = endergenic_at(host, level, generator) else {
        return true;
    };
    if state.charging == HOLDING {
        // Upstream's comment: "If the endergenic is already holding a pearl then this one is
        // lost." The pearl is consumed and nothing is fired, and no monitor is told: upstream's
        // holding branch returns without `discardPearl`.
        return true;
    }
    let fired = state.fire(true);
    write_endergenic_at(host, level, generator, &state);
    fire_monitors(
        host,
        level,
        generator,
        if fired {
            MonitorMode::PearlFired
        } else {
            MonitorMode::LostPearl
        },
    );
    true
}

/// One pearl-injector tick (`PearlInjectorTileEntity.tickOnServer`): a redstone rising edge
/// injects one pearl into the generator it points at.
pub(crate) fn tick_injector(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let before = flag(saved, KEY_PREV);
    let (edge, prev) = rising_edge(before, power_at(&*host, level, pos));
    set_flag(saved, KEY_PREV, prev);
    let mut changed = prev != before;
    if edge
        && let Some(level) = level
        && let Some(generator) = find_generator(&*host, level, pos)
    {
        changed |= inject_pearl(host, level, generator, items);
    }
    changed
}

/// An endergenic generator's report line, as `/rftoolspower endergenic` prints it.
pub(crate) fn endergenic_line(
    pos: [i32; 3],
    state: &Endergenic,
    carrier: Option<&str>,
    infused: i32,
    t: i64,
    nonce: Option<&str>,
) -> String {
    let destination = match state.destination {
        Some(dest) => format!("{},{},{}", dest[0], dest[1], dest[2]),
        None => "none".to_owned(),
    };
    let reason = state.last_loss.map_or("none", |loss| loss.text());
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Endergenic at {},{},{}: energy={}/{} charging={} age={} pearls={} fired={} dropped={} \
         gained={} spent={} arrived={} reason=\"{reason}\" dest={destination} distance={} \
         rfpt={} lost5={} launched5={} chances5={} win_ticks={} \
         carrier {} infused {infused} factor {:.3} t={t}{suffix}",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        ENDERGENIC_CAPACITY,
        state.charging,
        state.age,
        state.pearls.len(),
        state.launched,
        state.dropped,
        state.gained,
        state.spent,
        state.arrived_at,
        state.distance,
        state.stats.last_rf_per_tick,
        state.stats.last_lost,
        state.stats.last_launched,
        state.stats.last_chances,
        state.stats.ticks,
        carrier.unwrap_or("empty"),
        infused_factor(infused),
    )
}

/// The GUI line for `/rftoolspower endergenicui`: the menu's data slots as the screen draws them
/// (the bar in 160-FE units scaled back to FE and the four window values).
pub(crate) fn endergenic_ui_text(
    pos: [i32; 3],
    data: &[i32],
    t: i64,
    nonce: Option<&str>,
) -> String {
    let energy = crate::runtime::displayed_endergenic_energy(data.first().copied().unwrap_or(0));
    let capacity = data.get(1).copied().unwrap_or(0).max(0) * crate::runtime::ENDERGENIC_MENU_SCALE;
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Endergenic GUI at {},{},{}: energy={energy} capacity={capacity} rfpt={} lost={} \
         launched={} chances={} t={t}{suffix}",
        pos[0],
        pos[1],
        pos[2],
        data.get(2).copied().unwrap_or(0),
        data.get(3).copied().unwrap_or(0),
        data.get(4).copied().unwrap_or(0),
        data.get(5).copied().unwrap_or(0),
    )
}

/// The GUI line for the endergenic at `pos`, or [`NO_ENDERGENIC`].
pub(crate) fn endergenic_ui_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(ENDERGENIC) {
        return NO_ENDERGENIC.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_ENDERGENIC.to_owned();
    };
    let data = entity.data_slots(&*host).unwrap_or_default();
    let t = level.game_time(&*host).unwrap_or(0);
    endergenic_ui_text(pos, &data, t, nonce)
}

/// The generator at `pos` as `/rftoolspower endergenic` prints it, or [`NO_ENDERGENIC`].
pub(crate) fn endergenic_status_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    let Some(state) = endergenic_at(host, level, pos) else {
        return NO_ENDERGENIC.to_owned();
    };
    // The carrier is read from the live slot, not from the saved copy the tick writes (which can be
    // a tick behind a just-clicked carrier) — the coal generator's `info` uses the same route.
    let carrier = host.block_entity(level, pos).and_then(|entity| {
        entity
            .item_slot(&*host, ENDERGENIC_INFUSE_SLOT as u32)
            .ok()
            .flatten()
    });
    let report = carrier
        .as_ref()
        .map(|stack| (stack.item().id(&*host).to_owned(), infused_of(stack)));
    let t = level.game_time(&*host).unwrap_or(0);
    endergenic_line(
        pos,
        &state,
        report.as_ref().map(|(id, _)| id.as_str()),
        report.as_ref().map_or(0, |(_, infused)| *infused),
        t,
        nonce,
    )
}

/// Link a generator to its destination (`setDestination`, the wrench's link): the pearl it fires
/// flies there in `(int)(distance / 3) + 1` ticks, and a link of 5 ticks or more is refused.
pub(crate) fn set_link(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    destination: [i32; 3],
) -> String {
    let Some(mut state) = endergenic_at(host, level, pos) else {
        return NO_ENDERGENIC.to_owned();
    };
    if block_id(&*host, level, destination).as_deref() != Some(ENDERGENIC) {
        return format!(
            "Endergenic at {},{},{}: destination {},{},{} is not an endergenic generator",
            pos[0], pos[1], pos[2], destination[0], destination[1], destination[2]
        );
    }
    let distance = Endergenic::distance_between(pos, destination);
    if distance > MAX_DISTANCE {
        return format!(
            "Endergenic at {},{},{}: distance {distance} is too far (maximum {MAX_DISTANCE})",
            pos[0], pos[1], pos[2]
        );
    }
    state.destination = Some(destination);
    state.distance = distance;
    write_endergenic_at(host, level, pos, &state);
    let t = level.game_time(&*host).unwrap_or(0);
    format!(
        "Endergenic link at {},{},{}: destination {},{},{} (distance {distance} ticks, t={t})",
        pos[0], pos[1], pos[2], destination[0], destination[1], destination[2]
    )
}

/// A pearl injector's report line, as `/rftoolspower injector` prints it.
pub(crate) fn injector_line(
    pos: [i32; 3],
    pearls: i64,
    attached: Option<[i32; 3]>,
    t: i64,
    nonce: Option<&str>,
) -> String {
    let attached = match attached {
        Some(at) => format!("{},{},{}", at[0], at[1], at[2]),
        None => "none".to_owned(),
    };
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Pearl Injector at {},{},{}: pearls={pearls} generator={attached} t={t}{suffix}",
        pos[0], pos[1], pos[2]
    )
}

/// The injector at `pos` as `/rftoolspower injector` prints it, or [`NO_INJECTOR`].
pub(crate) fn injector_status_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    if block_id(&*host, level, pos).as_deref() != Some(INJECTOR) {
        return NO_INJECTOR.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_INJECTOR.to_owned();
    };
    let mut pearls = 0i64;
    for slot in 0..INJECTOR_SLOTS as u32 {
        let Some(stack) = entity.item_slot(&*host, slot).ok().flatten() else {
            continue;
        };
        if item_id(&*host, &stack) == PEARL {
            pearls += i64::from(stack.count());
        }
    }
    let attached = find_generator(&*host, level, pos);
    let t = level.game_time(&*host).unwrap_or(0);
    injector_line(pos, pearls, attached, t, nonce)
}

/// The endergenic's menu Part: this port's carrier slot takes only an infusion carrier.
/// Upstream's container is empty, so the slot and its rule are the port's own (the same rule the
/// click applies).
pub(crate) struct EndergenicMenuPart;

#[mod_api::horizon_part]
impl MenuPart for EndergenicMenuPart {
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != ENDERGENIC_MENU || event.container != MenuContainer::Main {
            return;
        }
        event.may_place =
            event.slot == ENDERGENIC_INFUSE_SLOT && event.stack.get(&Infusable).is_some();
    }
}

/// The endergenic's container: one insert-only infusion carrier every face reaches. Upstream's
/// container is empty (the factor rides on the block item's implicit component); this port's
/// carrier is a real item in this slot, read by the tick, so it is kept in rather than given back.
pub(crate) fn endergenic_container() -> ModContainer {
    ModContainer {
        slots: ENDERGENIC_SLOTS,
        faces: std::array::from_fn(|_| vec![ENDERGENIC_INFUSE_SLOT]),
        inputs: vec![ENDERGENIC_INFUSE_SLOT],
        outputs: vec![],
        menu: Some(ENDERGENIC_MENU.to_owned()),
    }
}

/// The injector's container: eighteen pearl slots every face reaches, insert-only (upstream's
/// 9×2 `GenericItemHandler`; the per-item filter is recorded in `notes.md` because a container
/// declaration has no slot predicate at this pin).
pub(crate) fn injector_container() -> ModContainer {
    ModContainer {
        slots: INJECTOR_SLOTS,
        faces: std::array::from_fn(|_| (0..INJECTOR_SLOTS).collect()),
        inputs: (0..INJECTOR_SLOTS).collect(),
        outputs: vec![],
        menu: Some(INJECTOR_MENU.to_owned()),
    }
}

/// The injector's screen: upstream's `pearl_injector.gui` window (180 x 152), its 9×2 pearl
/// slots at (10,25) and the player inventory at (10,70).
pub(crate) fn injector_screen() -> Screen {
    Screen {
        width: 180.0,
        height: 152.0,
        slots: (0..INJECTOR_SLOTS)
            .map(|slot| {
                screen_slot([
                    10.0 + 18.0 * (slot % 9) as f32,
                    25.0 + 18.0 * (slot / 9) as f32,
                ])
            })
            .collect(),
        inventory_x: 10.0,
        inventory_y: 70.0,
        own_labels: false,
        own_background: false,
        ..Screen::default()
    }
}

/// The injector's menu Part: upstream's whole 9×2 buffer takes only ender pearls
/// (`specific(Items.ENDER_PEARL).in()`), the rule its `takePearl` and the click share.
pub(crate) struct InjectorMenuPart;

#[mod_api::horizon_part]
impl MenuPart for InjectorMenuPart {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != INJECTOR_MENU || event.container != MenuContainer::Main {
            return;
        }
        event.may_place =
            event.slot < INJECTOR_SLOTS && injector_slot_accepts(&event.stack.item().id(host));
    }
}

/// The endergenic's buffer: upstream's `GenericEnergyStorage(this, false, 5000000, 0)` — it
/// stores, gives nothing out through the capability (it pushes on its own tick) and takes
/// nothing in.
pub(crate) fn endergenic_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: ENDERGENIC_CAPACITY,
        max_insert: 0,
        max_extract: 0,
        insert_faces: [false; 6],
        extract_faces: [false; 6],
    }
}

// ---------------------------------------------------------------------------
// The ender monitor
// ---------------------------------------------------------------------------

/// One ender-monitor tick (`EnderMonitorTileEntity.tickOnServer`): an owed pulse is 15 for this
/// tick, 0 after it. True when the saved state moved (the engine discards a tick's edits unless
/// it says so).
pub(crate) fn tick_ender_monitor(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
) -> bool {
    let before = read_ender_monitor(saved);
    let mut state = before.clone();
    let signal = state.tick();
    let changed = state != before;
    if changed {
        write_ender_monitor(saved, &state);
    }
    if let Some(level) = level {
        mirror_ender_monitor(host, level, pos, signal);
    }
    changed
}

/// Mirror the monitor's one-tick output into its `lit` state, and let the neighbours re-read the
/// redstone when it moved: a lamp on the display side lights on the pulse's tick and goes dark
/// when the next tick clears it.
fn mirror_ender_monitor(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], signal: i32) {
    let lit = signal > 0;
    let current = level
        .block_property(&*host, pos, KEY_LIT)
        .map(|value| value.as_str() == "true");
    if current == Some(lit) {
        return;
    }
    let _ = host.set_block_property(pos, KEY_LIT, if lit { "true" } else { "false" });
    if let Some(source) = level.block_state(&*host, pos) {
        let _ = level.update_neighbors(host, pos, source, NeighbourUpdate::Neighbours);
    }
}

/// A state decoded for `block_signal`, cached by ordinal: a state's properties never change.
#[derive(Clone, Copy)]
struct EnderMonitorFace {
    display: Direction,
    lit: bool,
}

static ENDER_MONITOR_FACES: LazyLock<Mutex<HashMap<BlockState, EnderMonitorFace>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Decode a serialized ender-monitor state into its display face and pulse
/// (`rftoolspower:ender_monitor[facing=east,lit=false]`).
pub(crate) fn parse_ender_monitor_state(text: &str) -> Option<(Direction, bool)> {
    let (block, rest) = text.split_once('[')?;
    if block != ENDER_MONITOR {
        return None;
    }
    let mut display = None;
    let mut lit = false;
    for property in rest.strip_suffix(']')?.split(',') {
        let (key, value) = property.split_once('=')?;
        match key {
            KEY_FACING => display = Some(dir_from_name(value)?),
            KEY_LIT => lit = value == "true",
            _ => {}
        }
    }
    Some((display?, lit))
}

/// The decoded state, through the cache `block_signal` (asked very often) reads.
fn ender_monitor_face(level: &dyn LevelHost, state: BlockState) -> Option<EnderMonitorFace> {
    if let Some(hit) = ENDER_MONITOR_FACES
        .lock()
        .expect("the ender monitor state cache is never held across a panic")
        .get(&state)
    {
        return Some(*hit);
    }
    let (display, lit) = parse_ender_monitor_state(&level.state_string(state)?)?;
    let face = EnderMonitorFace { display, lit };
    ENDER_MONITOR_FACES
        .lock()
        .expect("the ender monitor state cache is never held across a panic")
        .insert(state, face);
    Some(face)
}

/// `block_signal`: the pulse's 15 on the display side for the tick it fires, nothing elsewhere.
///
/// Upstream answers only `getSignal` (weak) and leaves `getDirectSignal` at 0; so does this. The
/// port answers on the display side for the reason slice 2's monitor does: upstream's
/// `getRedstoneOutput` names the input side while `setRedstoneState` notifies the display side,
/// and the two disagree (recorded in `notes.md`).
pub(crate) fn ender_monitor_signal(level: &dyn LevelHost, event: &mut BlockSignalEvent) {
    if event.direct {
        return;
    }
    let Some(face) = ender_monitor_face(level, event.state) else {
        return;
    };
    if face.lit && event.face == face.display {
        event.signal = MONITOR_SIGNAL;
    }
}

/// `is_signal_source`: an ender monitor answers the signal query, so redstone wire connects to it.
pub(crate) fn ender_monitor_signal_source(level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
    if level.state_block(event.state) == Some(ENDER_MONITOR) {
        event.source = true;
    }
}

/// `LogicSlabBlock.getStateForPlacement`: the placer's look is the monitor's display front, so
/// the generator it watches is the block behind it. Upstream also reads the click point for the
/// slab's vertical mountings; at this pin the placement carries the view angles only, so the
/// display is horizontal (recorded in `notes.md`).
pub(crate) fn ender_monitor_placement(
    level: &dyn LevelHost,
    event: &StateForPlacementEvent<'_>,
) -> Option<Option<BlockState>> {
    if level.state_block(event.state) != Some(ENDER_MONITOR) {
        return None;
    }
    let display = placement_look(event.context);
    Some(level.state_with_property(event.state, KEY_FACING, dir_name(display)))
}

/// The ender monitor's report line, as `/rftoolspower endermonitor` and a click print it.
pub(crate) fn ender_monitor_line(
    pos: [i32; 3],
    state: &EnderMonitor,
    facing: Option<Direction>,
    out: i32,
    t: i64,
    nonce: Option<&str>,
) -> String {
    let facing = facing.map_or("none", dir_name);
    let last = state.last.map_or("none", MonitorMode::command_name);
    let suffix = nonce.map_or(String::new(), |nonce| format!(" nonce={nonce}"));
    format!(
        "Ender Monitor at {},{},{}: mode={} facing={facing} pulses={} last={last} needpulse={} \
         out={out} t={t}{suffix}",
        pos[0],
        pos[1],
        pos[2],
        state.mode.command_name(),
        state.pulses,
        state.need_pulse,
    )
}

/// What a monitor's block state says: the display face and whether it is pulsing this tick.
fn monitor_state_of(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> (Option<Direction>, i32) {
    let display = level
        .block_property(host, pos, KEY_FACING)
        .and_then(|name| dir_from_name(name.as_str()));
    let lit = level
        .block_property(host, pos, KEY_LIT)
        .is_some_and(|value| value.as_str() == "true");
    (display, if lit { MONITOR_SIGNAL } else { 0 })
}

/// The monitor at `pos` as `/rftoolspower endermonitor` prints it, or [`NO_ENDER_MONITOR`].
pub(crate) fn ender_monitor_status_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    nonce: Option<&str>,
) -> String {
    let Some(state) = ender_monitor_at(host, level, pos) else {
        return NO_ENDER_MONITOR.to_owned();
    };
    let (facing, out) = monitor_state_of(&*host, level, pos);
    let t = level.game_time(&*host).unwrap_or(0);
    ender_monitor_line(pos, &state, facing, out, t, nonce)
}

/// Set a monitor's mode, the harness's stand-in for upstream's GUI picker (`setMode`). The reply is
/// the status line (with the caller's nonce), so a later read can prove it is fresh.
pub(crate) fn set_monitor_mode(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    word: &str,
    nonce: Option<&str>,
) -> String {
    let Some(mut state) = ender_monitor_at(host, level, pos) else {
        return NO_ENDER_MONITOR.to_owned();
    };
    let Some(mode) = MonitorMode::parse_command(word) else {
        return format!(
            "Ender Monitor at {},{},{}: unknown mode '{word}' (lost|fired|arrived|status)",
            pos[0], pos[1], pos[2]
        );
    };
    state.mode = mode;
    write_ender_monitor_at(host, level, pos, &state);
    ender_monitor_status_line(host, level, pos, nonce)
}

/// A click on an ender monitor reads its status (there is no GUI in this slice).
pub(crate) fn ender_monitor_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    if block_id(&*host, level, click.pos).as_deref() != Some(ENDER_MONITOR) {
        return None;
    }
    let line = ender_monitor_status_line(host, level, click.pos, None);
    if let Some(player) = host.player(click.player) {
        let _ = player.action_bar(host, Text::literal(line));
    }
    Some(InteractionResult::Success)
}

/// A right click on the endergenic: an infusion carrier goes in its one slot, anything else is
/// refused with a line, and an empty hand opens its menu (upstream's `useWithoutItem`) or reads
/// the machine out when there is no menu to open. Owned by the global `right_click_block` (API 21)
/// for the same reason as the blazing generator's: the endergenic's plain `iron_block` template
/// has no `useItemOn` for a Part to replace, so a block item in the hand would otherwise be placed
/// against the machine.
pub(crate) fn endergenic_carrier_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    if block_id(&*host, level, click.pos).as_deref() != Some(ENDERGENIC) {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        // An empty hand opens the endergenic's menu (upstream's `useWithoutItem` opens its GUI);
        // when there is no menu to open the click still reads the machine out.
        if let Some(entity) = host.block_entity(level, click.pos)
            && let Some(player) = host.player(click.player)
            && player.open_menu(&mut *host, entity).unwrap_or(false)
        {
            return Some(InteractionResult::Success);
        }
        let line = endergenic_status_line(host, level, click.pos, None);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    if held.get(&Infusable).is_none() {
        let refused = item_id(&*host, held);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(
                host,
                Text::literal(format!("{refused} is not an infusion carrier")),
            );
        }
        return Some(InteractionResult::Success);
    }
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    insert_from_hand(host, level, click.pos, held, &hand, ENDERGENIC_INFUSE_SLOT);
    Some(InteractionResult::Success)
}

/// A click on a pearl injector with an ender pearl puts it in the first free slot; anything else
/// is refused with a line and an empty hand reads the status.
pub(crate) fn injector_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    if block_id(&*host, level, click.pos).as_deref() != Some(INJECTOR) {
        return None;
    }
    match held.filter(|stack| stack.count() > 0) {
        Some(stack) if injector_slot_accepts(&item_id(&*host, stack)) => {
            let hand = ItemPlace::PlayerHand {
                player: click.player,
                hand: click.hand,
            };
            insert_pearls(host, level, click.pos, stack, &hand);
        }
        Some(stack) => {
            let refused = item_id(&*host, stack);
            if let Some(player) = host.player(click.player) {
                let _ = player.action_bar(
                    host,
                    Text::literal(format!("{refused} is not an ender pearl")),
                );
            }
        }
        None => {
            // An empty hand opens the injector's menu (upstream's `useWithoutItem` opens its
            // GUI); when there is no menu to open the click still reads the machine out.
            if let Some(entity) = host.block_entity(level, click.pos)
                && let Some(player) = host.player(click.player)
                && player.open_menu(&mut *host, entity).unwrap_or(false)
            {
                return Some(InteractionResult::Success);
            }
            let line = injector_status_line(host, level, click.pos, None);
            if let Some(player) = host.player(click.player) {
                let _ = player.action_bar(host, Text::literal(line));
            }
        }
    }
    Some(InteractionResult::Success)
}

/// Insert as much of the held pearls as the buffer takes, and take exactly that from the hand, in
/// one transaction (a creative player's hand gives without losing any).
pub(crate) fn insert_pearls(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        let key = held.item();
        let limit = host.max_stack_size(key).unwrap_or(DEFAULT_STACK);
        let mut inserted = 0u32;
        let mut left = held.count();
        for slot in 0..INJECTOR_SLOTS as u32 {
            if left == 0 {
                break;
            }
            let existing = entity.item_slot(&*host, slot).ok().flatten();
            let (room, after) = match existing {
                None => {
                    let count = left.min(limit);
                    let mut after = held.clone();
                    after.set_count(count).map_err(|_| ())?;
                    (count, Some(after))
                }
                Some(existing) if existing.is_stackable_with(held) => {
                    let room = limit.saturating_sub(existing.count()).min(left);
                    let mut after = existing;
                    after
                        .set_count(after.count().saturating_add(room))
                        .map_err(|_| ())?;
                    (room, Some(after))
                }
                Some(_) => (0, None),
            };
            if room == 0 {
                continue;
            }
            entity
                .set_item_slot(&mut *host, tx, slot, after)
                .map_err(|_| ())?;
            inserted += room;
            left -= room;
        }
        if inserted == 0 {
            return Ok(0);
        }
        let taken = hand.extract(&mut *host, tx, &ItemResource::of(held), inserted);
        if taken != inserted {
            return Err(());
        }
        let _ = entity.set_changed(&mut *host);
        Ok(inserted)
    })
    .unwrap_or(0)
}

/// The endergenic's item Part: clamp what a placed item's `block_entity_data` restored. Upstream's
/// loot carries the store only (`mcjtylib:item_energy`), so only the store is kept and clamped.
pub(crate) struct EndergenicItemPart;

#[mod_api::horizon_part]
impl ItemPart for EndergenicItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(level) = event
            .placer
            .and_then(|player| player.level(&*host))
            .or_else(|| in_place_level(host))
        else {
            return;
        };
        if block_id(&*host, level, event.pos).as_deref() != Some(ENDERGENIC) {
            return;
        }
        let Some(entity) = host.block_entity(level, event.pos) else {
            return;
        };
        let Some(saved) = entity.data(&*host) else {
            return;
        };
        let mut saved = Tag::Compound(saved);
        let clamped = clamp_endergenic(int(&saved, KEY_ENERGY));
        if clamped == int(&saved, KEY_ENERGY) {
            return;
        }
        set_int(&mut saved, KEY_ENERGY, clamped);
        if let Tag::Compound(data) = saved {
            let _ = entity.replace_data(host, data);
        }
    }
}

/// The endergenic generator: it ticks. The click is owned by `on_right_click_block` so a block item
/// is never placed against the machine and the carrier is not handled twice.
pub(crate) struct EndergenicPart;

#[mod_api::horizon_part]
impl BlockPart for EndergenicPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for EndergenicPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound — idle, no FE, no link.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: it ticks. Never clear a value an earlier mod set.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: pearls in flight, the push, the loss chance, the redstone edge.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = in_place_level(host);
        if event.entity.items.len() != ENDERGENIC_SLOTS {
            event.entity.items.resize(ENDERGENIC_SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let items = &mut event.entity.items;
        let mut changed = tick_endergenic(host, level, pos, &mut saved, items);
        // The menu's data slots: the screen draws them and `endergenicui` prints them (upstream's
        // energy handler and its getStats command packet).
        let data = crate::runtime::endergenic_menu_data(&read_endergenic(&saved)).to_vec();
        if event.entity.data != data {
            event.entity.data = data;
            changed = true;
        }
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    /// The endergenic's 190 x 110 screen, upstream's `GuiEndergenic` window.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(endergenic_screen())
    }

    /// The energy bar and the four 5-second statistics, from the menu's data slots.
    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        draw_endergenic_screen(event.draw, event.origin, event.data);
    }
}

/// The pearl injector: a redstone edge injects one pearl, and a click puts pearls in its buffer.
pub(crate) struct InjectorPart;

#[mod_api::horizon_part]
impl BlockPart for InjectorPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        injector_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        injector_click(host, event.click, None)
    }

    /// `BaseBlock.getStateForPlacement` with `RotationType.ROTATION`: `getFacingFromEntity` gives the
    /// front the direction **toward the placer**, so the generator the injector feeds is behind it
    /// (`facing.getOpposite()`). The event carries the placer's view angles, not its height, so
    /// upstream's vertical branches (placer above → UP, block above the eye → DOWN) are not
    /// expressible here and the front is horizontal — recorded in `notes.md`.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        if level.state_block(event.state) != Some(INJECTOR) {
            return None;
        }
        let front = placement_look(event.context).opposite();
        Some(level.state_with_property(event.state, KEY_FACING, dir_name(front)))
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for InjectorPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: a redstone rising edge injects one pearl into the generator it points at.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = in_place_level(host);
        if event.entity.items.len() != INJECTOR_SLOTS {
            event.entity.items.resize(INJECTOR_SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let items = &mut event.entity.items;
        let changed = tick_injector(host, level, pos, &mut saved, items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    /// The injector's 180 x 152 screen, upstream's `GuiPearlInjector` window.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(injector_screen())
    }
}

/// The ender monitor: it ticks out the one-tick pulse the generator fires at it, and a click
/// reads its mode and counters.
pub(crate) struct EnderMonitorPart;

#[mod_api::horizon_part]
impl BlockPart for EnderMonitorPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        ender_monitor_click(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        ender_monitor_click(host, event.click)
    }

    /// The placer's look is the display front; the generator it watches is behind it.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        ender_monitor_placement(level, event)
    }

    /// The pulse's 15 on the display side, for the one tick it fires.
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        ender_monitor_signal(level, event);
    }

    /// A monitor answers the signal query, so wire connects to it.
    fn is_signal_source(&self, level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        ender_monitor_signal_source(level, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for EnderMonitorPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound — watching lost pearls, no pulse.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: it ticks. Never clear a value an earlier mod set.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: spend an owed pulse as 15, and mirror it into `lit`.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = in_place_level(host);
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_ender_monitor(host, level, pos, &mut saved);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The blazing generator: it ticks, a click puts a rod in the first empty slot, and the front
/// faces its placer.
pub(crate) struct BlazingPart;

#[mod_api::horizon_part]
impl BlockPart for BlazingPart {
    /// `BaseBlock.getStateForPlacement` with `RotationType.ROTATION`: the front faces the placer.
    ///
    /// The click is not handled here: `on_right_click_block` takes it, so a click cannot be handled
    /// twice (a rod would land in the next slot as well).
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        blazing_placement(level, event)
    }
}

/// A blazing generator's own item: it carries the store (`BlazingGeneratorTileEntity`'s loot
/// copies `mcjtylib:item_energy`), clamped back to the buffer when it is placed again.
pub(crate) struct BlazingItemPart;

#[mod_api::horizon_part]
impl ItemPart for BlazingItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        clamp_placed_energy(host, event, BLAZING, clamp_blazing);
        apply_placed_infusion(host, event);
    }
}

/// A blazing agitator's own item: it carries its store (upstream's loot copies
/// `mcjtylib:item_energy`), its nine locks (`rftoolspower:agitator_data`) and its infusion
/// (`mcjtylib:infusable`), clamped back to the buffer when it is placed again.
pub(crate) struct AgitatorItemPart;

#[mod_api::horizon_part]
impl ItemPart for AgitatorItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        clamp_placed_energy(host, event, AGITATOR, clamp_agitator);
        apply_placed_infusion(host, event);
    }
}

/// A blazing infuser's own item: it carries its store (upstream's loot copies
/// `mcjtylib:item_energy`), clamped back to the buffer when it is placed again.
pub(crate) struct InfuserItemPart;

#[mod_api::horizon_part]
impl ItemPart for InfuserItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        clamp_placed_energy(host, event, INFUSER, clamp_infuser);
    }
}

/// Apply the placed blazing machine item's `rftoolspower:infusable_data` to the block entity's
/// saved `infusable` level (`DefaultInfusable.applyImplicitComponents`), for the blazing
/// generator and the blazing agitator. The implicit component is applied after
/// `block_entity_data`, so it overrides whatever a restored payload named.
fn apply_placed_infusion(host: &mut dyn ServerHost, event: &OnBlockPlacedByEvent<'_>) {
    let Some(infused) = event.stack.get(&Infusable) else {
        return;
    };
    let Some(level) = event
        .placer
        .and_then(|player| player.level(&*host))
        .or_else(|| in_place_level(host))
    else {
        return;
    };
    let block = block_id(&*host, level, event.pos);
    if !matches!(block.as_deref(), Some(BLAZING) | Some(AGITATOR)) {
        return;
    }
    let Some(entity) = host.block_entity(level, event.pos) else {
        return;
    };
    let Some(saved) = entity.data(&*host) else {
        return;
    };
    let mut saved = Tag::Compound(saved);
    if int_or(&saved, KEY_INFUSABLE_SAVED, 0) == infused {
        return;
    }
    set_int(&mut saved, KEY_INFUSABLE_SAVED, infused);
    if let Tag::Compound(data) = saved {
        let _ = entity.replace_data(host, data);
    }
}

/// Clamp a placed machine's `block_entity_data` store to its own buffer (`applyImplicitComponents`
/// then `GenericEnergyStorage.applyImplicitComponents`).
fn clamp_placed_energy(
    host: &mut dyn ServerHost,
    event: &OnBlockPlacedByEvent<'_>,
    block: &str,
    clamp: impl Fn(i32) -> i32,
) {
    let Some(level) = event
        .placer
        .and_then(|player| player.level(&*host))
        .or_else(|| in_place_level(host))
    else {
        return;
    };
    if block_id(&*host, level, event.pos).as_deref() != Some(block) {
        return;
    }
    let Some(entity) = host.block_entity(level, event.pos) else {
        return;
    };
    let Some(saved) = entity.data(&*host) else {
        return;
    };
    let mut saved = Tag::Compound(saved);
    let stored = int(&saved, KEY_ENERGY);
    let clamped = clamp(stored);
    if clamped == stored {
        return;
    }
    set_int(&mut saved, KEY_ENERGY, clamped);
    if let Tag::Compound(data) = saved {
        let _ = entity.replace_data(host, data);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BlazingPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound; the tick fills it.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: it ticks. Never clear a value an earlier mod set.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: the push, the ramp, the store and the rods' burn.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = in_place_level(host);
        if event.entity.items.len() != BLAZING_SLOTS {
            event.entity.items.resize(BLAZING_SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let items = &mut event.entity.items;
        let mut changed = tick_blazing(host, level, pos, &mut saved, items);
        // The menu's data slots: the screen's bar and four labels draw them and `blazeui` prints
        // them (upstream's energy handler plus one short listener per rod slot).
        let data = blazing_menu_data(&read_blazing(&saved)).to_vec();
        if event.entity.data != data {
            event.entity.data = data;
            changed = true;
        }
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    /// The blazing generator's 180 x 152 screen, upstream's `GuiBlazingGenerator` window.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(blazing_screen())
    }

    /// The energy bar and the four rate labels, from the menu's data slots.
    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        draw_blazing_screen(event.draw, event.origin, event.data);
    }

    /// A press on the redstone widget becomes its menu button id; anything else is no button.
    fn screen_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.right {
            return None;
        }
        BlazingGuiButton::at(event.at).map(BlazingGuiButton::id)
    }

    /// The server side of a press: the redstone mode cycles.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        apply_blazing_button(host, event);
    }
}

/// Apply a menu button press to the blazing generator: the redstone widget cycles the mode, and
/// the menu's data slots are rewritten from the new state (the screen redraws from them at once).
fn apply_blazing_button(_host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
    let Some(button) = BlazingGuiButton::from_id(event.context.id) else {
        return;
    };
    let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
    let mut state = read_blazing(&saved);
    blazing_press(&mut state, button);
    write_blazing(&mut saved, &state);
    event.entity.data = blazing_menu_data(&state).to_vec();
    if let Tag::Compound(nbt) = saved {
        event.entity.nbt = nbt;
    }
}

/// The blazing generator's menu Part: its four rod slots take blazing rods only, upstream's
/// `itemValid(match(BlazingModule.BLAZING_ROD))`.
pub(crate) struct BlazingMenuPart;

#[mod_api::horizon_part]
impl MenuPart for BlazingMenuPart {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != BLAZING_MENU || event.container != MenuContainer::Main {
            return;
        }
        if event.slot < BLAZING_SLOTS {
            event.may_place = event.stack.item().id(host) == BLAZING_ROD;
        }
    }
}

/// The blazing agitator: it ticks, a click puts a rod in the first empty slot of its 3×3 box.
/// Upstream's `RotationType.NONE`: the block has no facing, so there is no placement hook.
pub(crate) struct AgitatorPart;

#[mod_api::horizon_part]
impl BlockPart for AgitatorPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for AgitatorPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound; the tick fills it.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: it ticks.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: the 10 FE, the conversion, the agitation and the output box.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = in_place_level(host);
        if event.entity.items.len() != AGITATOR_SLOTS + AGITATOR_OUTPUTS {
            event
                .entity
                .items
                .resize(AGITATOR_SLOTS + AGITATOR_OUTPUTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        // `isMachineEnabled`: the saved mode against the redstone signal at the block. Ignored (a
        // fresh machine's mode) always runs, so nothing changes until a widget press sets one.
        let power = power_at(&*host, level, pos);
        let enabled = read_agitator(&saved).rs_mode.enabled(power > 0);
        let items = &mut event.entity.items;
        let mut changed = tick_agitator(host, enabled, &mut saved, items);
        // The menu's data slots: the screen's bar, locks and redstone widget draw them and
        // `agitateui` prints them (upstream's energy handler plus its synced values).
        let data = agitator_menu_data(&read_agitator(&saved)).to_vec();
        if event.entity.data != data {
            event.entity.data = data;
            changed = true;
        }
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    /// The agitator's 180 x 152 screen, upstream's `GuiBlazingAgitator` window.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(agitator_screen())
    }

    /// The energy bar, the nine lock toggles and the redstone widget, from the data slots.
    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        draw_agitator_screen(event.draw, event.origin, event.data);
    }

    /// A press on a toggle or the redstone widget becomes its menu button id; anything else is no
    /// button.
    fn screen_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.right {
            return None;
        }
        AgitatorGuiButton::at(event.at).map(AgitatorGuiButton::id)
    }

    /// The server side of a press: the lock toggle or the redstone cycle.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        apply_agitator_button(host, event);
    }
}

/// The blazing infuser: it ticks, and a click puts a rod or a catalyst in its own slot. Upstream's
/// `orientedBlock` blockstate gives it a six-way `facing` the placer sets.
pub(crate) struct InfuserPart;

#[mod_api::horizon_part]
impl BlockPart for InfuserPart {
    /// `BaseBlock.getStateForPlacement` with `RotationType.ROTATION`: the front faces the placer.
    ///
    /// The click is not handled here: `on_right_click_block` takes it, so it cannot be handled
    /// twice (and a block item in the hand is never placed against the machine).
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        if level.state_block(event.state) != Some(INFUSER) {
            return None;
        }
        let front = placement_look(event.context).opposite();
        Some(level.state_with_property(event.state, KEY_FACING, dir_name(front)))
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for InfuserPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound; the tick fills it.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: it ticks.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: the counter, the run, the catalyst and the move to the output slot.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        if event.entity.items.len() != INFUSER_SLOTS {
            event.entity.items.resize(INFUSER_SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let items = &mut event.entity.items;
        let mut changed = tick_infuser(host, &mut saved, items);
        // The menu's data slots: the screen's bar draws them and `infuserui` prints them
        // (upstream's energy handler).
        let data = infuser_menu_data(&read_infuser(&saved)).to_vec();
        if event.entity.data != data {
            event.entity.data = data;
            changed = true;
        }
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    /// The infuser's 180 x 152 screen, upstream's `GuiBlazingInfuser` window.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(infuser_screen())
    }

    /// The energy bar at (165,7) 8 x 38, from the menu's `[energy/32, capacity/32]`.
    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        draw_infuser_screen(event.draw, event.origin, event.data);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{MAX_BURN, MAX_INFUSE, MAX_LEVEL, PERCENT, TICKS_PER_COAL};
    fn compound() -> Tag {
        Tag::Compound(Compound::new())
    }

    #[test]
    fn the_generator_has_a_fuel_slot_a_charge_slot_and_an_infusion_slot() {
        let container = generator_container();
        assert_eq!(
            container.slots, SLOTS,
            "fuel, charge item and infusion carrier"
        );
        assert_eq!(SLOTS, 3);
        assert_eq!(
            UPGRADE_SLOT, 2,
            "the carrier is a third slot; fuel stays 0 and charge 1"
        );
        assert_eq!(
            container.inputs,
            vec![FUEL_SLOT, CHARGE_SLOT, UPGRADE_SLOT],
            "fuel, the charge item and the carrier may be inserted"
        );
        assert_eq!(
            container.outputs,
            vec![CHARGE_SLOT],
            "only the charge slot is .out() upstream"
        );
        assert_eq!(
            container.faces,
            std::array::from_fn(|_| vec![FUEL_SLOT, CHARGE_SLOT, UPGRADE_SLOT]),
            "automation reaches every slot from every face: there is no side configuration"
        );
        assert_eq!(
            container.menu,
            Some(GENERATOR_MENU.to_owned()),
            "the container names its menu type (data/rftoolspower/horizon/menu/coal_generator_menu.json)"
        );
    }

    #[test]
    fn the_generator_screen_is_upstreams_window_with_its_three_slots() {
        let screen = generator_screen();
        assert_eq!(
            (screen.width, screen.height),
            (180.0, 152.0),
            "coalgenerator.gui"
        );
        assert_eq!(
            screen.slots,
            vec![
                screen_slot([82.0, 24.0]),
                screen_slot([118.0, 24.0]),
                screen_slot([46.0, 24.0]),
            ],
            "the fuel and charge slots at their ContainerFactory pixels; the carrier one pitch left"
        );
        assert_eq!((screen.inventory_x, screen.inventory_y), (10.0, 70.0));
        assert!(!screen.own_labels && !screen.own_background);
    }

    #[test]
    fn the_infusion_component_round_trips_and_accepts_a_bare_int() {
        assert_eq!(Infusable.id(), INFUSABLE_DATA);
        assert_eq!(Infusable.decode(&Tag::Int(128)), Some(128));
        assert_eq!(Infusable.decode(&Tag::Int(9999)), Some(MAX_INFUSE));
        assert_eq!(Infusable.decode(&Tag::Int(-4)), Some(0));
        assert_eq!(Infusable.decode(&Tag::Float(0)), None);
        let encoded = Infusable.encode(128);
        assert_eq!(encoded, Tag::compound([(KEY_INFUSED, Tag::Int(128))]));
        assert_eq!(Infusable.decode(&encoded), Some(128));
        assert_eq!(
            Infusable.decode(&Tag::compound([("other", Tag::Int(9))])),
            Some(0)
        );
    }

    #[test]
    fn the_buffer_is_upstreams_generator_max_rf() {
        let battery = generator_battery();
        assert_eq!(battery.capacity, CAPACITY, "generatorMaxRF");
        assert_eq!(battery.max_insert, 0, "the generator takes no FE in");
        assert_eq!(battery.max_extract, EXTRACT_PER_TICK, "generatorRFPerTick");
        assert_eq!(battery.insert_faces, [false; 6]);
        assert_eq!(battery.extract_faces, [true; 6], "every face gives FE out");
    }

    #[test]
    fn the_tick_state_reads_back_from_the_compound_it_wrote() {
        let mut saved = compound();
        assert_eq!(read_generator(&saved), Generator::new());
        let state = Generator {
            energy: 1_940,
            burn: 503,
            burn_max: TICKS_PER_COAL,
        };
        write_generator(&mut saved, &state);
        assert_eq!(read_generator(&saved), state);
        assert_eq!(
            saved.get(KEY_ENERGY),
            Some(&Tag::Int(1_940)),
            "the store is the int `energy` the energy capability reads"
        );
        assert_eq!(saved.get(KEY_BURN), Some(&Tag::Int(503)));
        assert_eq!(
            saved.get(KEY_BURN_MAX),
            Some(&Tag::Int(TICKS_PER_COAL as i32))
        );
    }

    #[test]
    fn a_stale_store_reads_clamped() {
        let mut saved = compound();
        set_int(&mut saved, KEY_ENERGY, CAPACITY + 20_000);
        assert_eq!(read_generator(&saved).energy, CAPACITY);
        set_int(&mut saved, KEY_ENERGY, -5);
        assert_eq!(read_generator(&saved).energy, 0);
        set_int(&mut saved, KEY_BURN, -3);
        assert_eq!(
            read_generator(&saved).burn,
            0,
            "a negative burn is empty, not huge"
        );
        set_int(&mut saved, KEY_BURN, 99_999);
        assert_eq!(read_generator(&saved).burn, MAX_BURN);
    }

    #[test]
    fn the_readout_is_the_line_the_e2e_asserts() {
        let state = Generator {
            energy: 1_940,
            burn: 503,
            burn_max: TICKS_PER_COAL,
        };
        assert_eq!(
            generator_line(
                [0, 100, 0],
                &state,
                GeneratorReport {
                    fuel: Some(("minecraft:coal", 4)),
                    charge: Some(("rftoolspower:cell1", 1, 98_000, true)),
                    carrier: None,
                    redstone: (RedstoneMode::Ignored, 0),
                    menu: [60, 15_625, 0],
                },
                324,
                Some("1")
            ),
            "Coal Generator at 0,100,0: 1940/500000 FE (burning 503/600 ticks, lit true, redstone \
             ignored power 0, fuel minecraft:coal x4, charge rftoolspower:cell1 x1 (98000 FE, \
             cap=yes), carrier empty, infused 0 factor 0.000 rf 60, menu 1920/500000 slots \
             60,15625,0, t=324 nonce=1)"
        );
        assert_eq!(
            generator_line(
                [200, 101, 0],
                &Generator::new(),
                GeneratorReport {
                    fuel: None,
                    charge: None,
                    carrier: None,
                    redstone: (RedstoneMode::Ignored, 0),
                    menu: [0, 15_625, 0],
                },
                7,
                None
            ),
            "Coal Generator at 200,101,0: 0/500000 FE (burning 0/0 ticks, lit false, redstone \
             ignored power 0, fuel empty, charge empty, carrier empty, infused 0 factor 0.000 rf \
             60, menu 0/500000 slots 0,15625,0, t=7)"
        );
        assert_eq!(
            generator_line(
                [201, 101, 0],
                &Generator::new(),
                GeneratorReport {
                    fuel: None,
                    charge: None,
                    carrier: Some(("rftoolspower:power_core1", 128)),
                    redstone: (RedstoneMode::Ignored, 0),
                    menu: [7_812, 15_625, 0],
                },
                9,
                None
            ),
            "Coal Generator at 201,101,0: 0/500000 FE (burning 0/0 ticks, lit false, redstone \
             ignored power 0, fuel empty, charge empty, carrier rftoolspower:power_core1, infused \
             128 factor 0.500 rf 90, menu 249984/500000 slots 7812,15625,0, t=9)"
        );
        // The lit field is upstream's isWorking(): burning AND enabled. An `Off` machine
        // under a 15 signal is burning but not lit.
        assert_eq!(
            generator_line(
                [202, 101, 0],
                &state,
                GeneratorReport {
                    fuel: None,
                    charge: None,
                    carrier: None,
                    redstone: (RedstoneMode::Off, 15),
                    menu: [60, 15_625, 1],
                },
                11,
                None
            ),
            "Coal Generator at 202,101,0: 1940/500000 FE (burning 503/600 ticks, lit false, \
             redstone off power 15, fuel empty, charge empty, carrier empty, infused 0 factor \
             0.000 rf 60, menu 1920/500000 slots 60,15625,1, t=11)"
        );
    }

    #[test]
    fn the_redstone_mode_round_trips_through_the_saved_compound() {
        let mut saved = compound();
        assert_eq!(
            read_redstone_mode(&saved),
            RedstoneMode::Ignored,
            "a fresh machine is ignored"
        );
        write_redstone_mode(&mut saved, RedstoneMode::On);
        assert_eq!(read_redstone_mode(&saved), RedstoneMode::On);
        set_text(&mut saved, KEY_RS_MODE, "maybe");
        assert_eq!(
            read_redstone_mode(&saved),
            RedstoneMode::Ignored,
            "a doctored name is the default"
        );
    }

    #[test]
    fn the_command_is_the_readout_at_the_operator_level() {
        let mut commands = Vec::new();
        declare_commands(&mut commands);
        assert_eq!(
            commands[0].usage, "rftoolspower info <pos:block_pos> [nonce:word]",
            "the harness's spelling, with the three words parsed as one block position"
        );
        assert_eq!(
            commands[0].level, OPERATOR_LEVEL,
            "the readout names another player's machine contents, so it needs an operator"
        );
    }

    #[test]
    fn the_readout_needs_an_operator() {
        use mod_api::PermissionLevel;
        assert!(!may_read(PermissionLevel::All));
        assert!(!may_read(PermissionLevel::Moderators));
        assert!(may_read(PermissionLevel::Gamemasters));
        assert!(may_read(PermissionLevel::Owners));
        assert_eq!(OPERATOR_LEVEL, 2);
    }

    #[test]
    fn a_broken_generators_drop_carries_its_store_tagged_with_the_type() {
        let mut saved = compound();
        let state = Generator {
            energy: 1_940,
            burn: 503,
            burn_max: TICKS_PER_COAL,
        };
        write_generator(&mut saved, &state);
        let Tag::Compound(saved) = saved else {
            panic!("write_generator keeps the compound");
        };
        let patch = Tag::Compound(entity_data_patch(&saved, GENERATOR_TYPE_ID));
        let Some(Tag::Compound(payload)) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        let payload = Tag::Compound(payload.clone());
        assert_eq!(
            payload.get("id"),
            Some(&Tag::String(GENERATOR_TYPE_ID.into())),
            "the payload names the block entity type it is placed as"
        );
        assert_eq!(
            read_generator(&payload),
            state,
            "the item carries exactly the FE and burn the machine held"
        );
    }

    // --- the power monitor -------------------------------------------------

    #[test]
    fn the_monitors_saved_state_reads_back_and_a_doctored_one_is_clamped() {
        let mut saved = compound();
        assert_eq!(read_monitor(&saved), Monitor::new(), "a fresh monitor");
        let state = Monitor::restored(3, 40, 60, true, 7);
        write_monitor(&mut saved, &state);
        assert_eq!(read_monitor(&saved), state);
        assert_eq!(saved.get(KEY_LEVEL), Some(&Tag::Int(3)));
        assert_eq!(saved.get(KEY_MINIMUM), Some(&Tag::Int(40)));
        assert_eq!(saved.get(KEY_MAXIMUM), Some(&Tag::Int(60)));
        assert_eq!(saved.get(KEY_ALARM), Some(&Tag::Byte(1)));
        assert_eq!(saved.get(KEY_COUNTER), Some(&Tag::Int(7)));

        let mut doctored = compound();
        set_int(&mut doctored, KEY_LEVEL, 12);
        set_int(&mut doctored, KEY_MINIMUM, -20);
        set_int(&mut doctored, KEY_MAXIMUM, 900);
        set_int(&mut doctored, KEY_COUNTER, 0);
        let read = read_monitor(&doctored);
        assert_eq!(read.level, MAX_LEVEL);
        assert_eq!((read.minimum, read.maximum), (0, PERCENT as i32));
        assert_eq!(read.counter, 1, "a zero counter is due next tick");
    }

    #[test]
    fn the_monitor_readout_is_the_line_the_e2e_asserts() {
        let state = Monitor::restored(3, 0, 0, false, 20);
        assert_eq!(
            monitor_line(
                [303, 101, 0],
                &state,
                Some((MONITOR_GENERATOR_LINE, Some((250_000, 500_000)))),
                324,
                Some("1")
            ),
            "Power Monitor at 303,101,0: level=3 band=0..0 (unset) \
             target=rftoolspower:coalgenerator stored=250000 max=500000 alarm=false t=324 nonce=1"
        );
        assert_eq!(
            monitor_line(
                [303, 101, -6],
                &Monitor::restored(0, 40, 60, false, 20),
                Some(("minecraft:stone", None)),
                7,
                None
            ),
            "Power Monitor at 303,101,-6: level=0 band=40..60 \
             target=minecraft:stone (not an energy block) stored=- max=- alarm=false t=7"
        );
    }

    /// The test's target id, a constant so the expected line reads as upstream's block.
    const MONITOR_GENERATOR_LINE: &str = "rftoolspower:coalgenerator";

    #[test]
    fn the_display_face_is_set_from_the_placer_and_the_alarm_leaves_through_it() {
        assert_eq!(facing_from_yaw(0.0), Direction::South);
        assert_eq!(facing_from_yaw(90.0), Direction::West);
        assert_eq!(facing_from_yaw(180.0), Direction::North);
        assert_eq!(facing_from_yaw(-90.0), Direction::East);
        assert_eq!(facing_from_yaw(270.0), Direction::East);
        for read in [
            Direction::North,
            Direction::South,
            Direction::West,
            Direction::East,
        ] {
            assert_eq!(
                output_face(read),
                read.opposite(),
                "the alarm leaves through the display face, opposite the block the monitor reads"
            );
        }
        // A placer looking west is the monitor's display side: the watched machine is east.
        assert_eq!(Direction::West.opposite(), Direction::East);
    }

    #[test]
    fn a_placement_look_is_the_players_yaw_or_a_directional_placers_own_direction() {
        // `PlacementContext.source`: a player's look angles, or the direction a dispenser
        // places with (`DirectionalPlaceContext.getHorizontalDirection`, north for up/down).
        let pos = mod_api::BlockPos::new(0, 0, 0);
        assert_eq!(
            placement_look(&PlacementContext::new(pos, Direction::North, None)),
            Direction::South,
            "a player at yaw 0 looks south"
        );
        for (direction, look) in [
            (Direction::West, Direction::West),
            (Direction::Up, Direction::North),
            (Direction::Down, Direction::North),
        ] {
            assert_eq!(
                placement_look(&PlacementContext::directional(
                    pos,
                    direction,
                    Direction::North,
                    None
                )),
                look,
                "a directional placer facing {direction:?}"
            );
        }
    }

    #[test]
    fn a_monitor_state_decodes_its_read_side_and_alarm() {
        assert_eq!(
            parse_monitor_state("rftoolspower:power_monitor[facing=west,level=3,lit=true]"),
            Some((Direction::West, true))
        );
        assert_eq!(
            parse_monitor_state("rftoolspower:power_monitor[facing=east,level=0,lit=false]"),
            Some((Direction::East, false))
        );
        assert_eq!(
            parse_monitor_state("minecraft:furnace[facing=west,lit=true]"),
            None,
            "another block's state is not a monitor"
        );
        assert_eq!(parse_monitor_state("rftoolspower:power_monitor"), None);
    }

    #[test]
    fn the_monitor_menu_is_one_inert_slot_and_three_data_slots() {
        let container = monitor_container();
        assert_eq!(
            container.slots, 1,
            "upstream has no container slot; the pin demands at least one"
        );
        assert_eq!(
            container.faces,
            std::array::from_fn(|_| Vec::<usize>::new()),
            "no face reaches the slot: automation can never fill it"
        );
        assert!(container.inputs.is_empty(), "nothing may be inserted");
        assert!(container.outputs.is_empty(), "nothing may be taken");
        assert_eq!(
            container.menu,
            Some(POWER_MONITOR_MENU.to_owned()),
            "the block names its menu (data/rftoolspower/horizon/menu/power_monitor_menu.json)"
        );
    }

    #[test]
    fn the_monitor_screen_is_upstreams_window_with_a_hidden_slot() {
        let screen = monitor_screen();
        assert_eq!(
            (screen.width, screen.height),
            (256.0, 50.0),
            "GuiPowerMonitor's imageWidth/imageHeight"
        );
        assert_eq!(screen.slots, vec![None], "the one container slot is hidden");
        assert_eq!(
            (screen.inventory_x, screen.inventory_y),
            (8.0, 84.0),
            "GenericGuiContainer draws the player inventory at vanilla's position"
        );
        assert!(screen.own_labels, "the screen draws Min:/Max: itself");
        assert!(
            !screen.own_background,
            "the engine's plain panel is upstream's"
        );
    }

    #[test]
    fn the_monitor_ui_line_is_the_data_slots_the_screen_draws() {
        assert_eq!(
            monitor_ui_text([302, 101, 560], &[3, 40, 60], 1234, Some("7")),
            "Power Monitor GUI at 302,101,560: level=3 min=40 max=60 t=1234 nonce=7"
        );
        assert_eq!(
            monitor_ui_text([302, 101, 560], &[], 5, None),
            "Power Monitor GUI at 302,101,560: level=0 min=0 max=0 t=5",
            "an empty data vector (before the first tick) reads as zeroes"
        );
    }

    // --- the power level ---------------------------------------------------

    #[test]
    fn the_power_levels_saved_state_reads_back_and_a_doctored_one_is_clamped() {
        let mut saved = compound();
        assert_eq!(
            read_power_level(&saved),
            PowerLevel::new(),
            "a fresh power level is ratio 0, first observation in 20 ticks"
        );
        let state = PowerLevel::restored(5, 10);
        write_power_level(&mut saved, &state);
        assert_eq!(read_power_level(&saved), state);
        assert_eq!(saved.get(KEY_POWER), Some(&Tag::Int(5)));
        assert_eq!(saved.get(KEY_COUNTER), Some(&Tag::Int(10)));

        let mut doctored = compound();
        set_int(&mut doctored, KEY_POWER, 99);
        set_int(&mut doctored, KEY_COUNTER, 0);
        let read = read_power_level(&doctored);
        assert_eq!(read.power, 9, "no ratio above 9");
        assert_eq!(read.counter, 1, "a zero counter is due next tick");
    }

    #[test]
    fn the_power_level_readout_is_the_line_the_e2e_asserts() {
        let state = PowerLevel::restored(5, 10);
        assert_eq!(
            power_level_line(
                [303, 101, 140],
                &state,
                Some(Direction::East),
                Some((MONITOR_GENERATOR_LINE, Some((250_000, 500_000)))),
                400,
                Some("1")
            ),
            "Power Level at 303,101,140: power=5 facing=east \
             target=rftoolspower:coalgenerator stored=250000 max=500000 t=400 nonce=1"
        );
        assert_eq!(
            power_level_line([303, 101, 140], &PowerLevel::new(), None, None, 9, None),
            "Power Level at 303,101,140: power=0 facing=none target=none stored=- max=- t=9"
        );
    }

    #[test]
    fn a_power_level_state_decodes_its_display_face_and_ratio() {
        assert_eq!(
            parse_power_level_state("rftoolspower:power_level[facing=east,power=5]"),
            Some((Direction::East, 5))
        );
        assert_eq!(
            parse_power_level_state("rftoolspower:power_level[facing=north,power=0]"),
            Some((Direction::North, 0))
        );
        assert_eq!(
            parse_power_level_state("rftoolspower:power_monitor[facing=east,level=3,lit=true]"),
            None,
            "another block's state is not a power level"
        );
        assert_eq!(parse_power_level_state("rftoolspower:power_level"), None);
    }

    #[test]
    fn the_commands_are_the_twenty_four_the_harness_types() {
        let mut commands = Vec::new();
        declare_commands(&mut commands);
        assert_eq!(commands.len(), 24);
        for usage in DECLARED_USAGES {
            let word = subcommand_of(usage);
            assert!(
                known_subcommand(word),
                "the runner declines the declared subcommand {word}"
            );
            assert!(
                commands.iter().any(|command| command.usage == *usage),
                "the declared usage is missing: {usage}"
            );
        }
        assert_eq!(
            commands[0].usage, "rftoolspower info <pos:block_pos> [nonce:word]",
            "the generator readout stays as it was"
        );
        assert_eq!(
            commands[1].usage,
            "rftoolspower monitor <pos:block_pos> [nonce:word]"
        );
        assert_eq!(
            commands[2].usage, "rftoolspower monitorui <pos:block_pos> [nonce:word]",
            "the monitor's menu data slots, what its screen draws"
        );
        assert_eq!(
            commands[3].usage, "rftoolspower powerlevel <pos:block_pos> [nonce:word]",
            "the power level's readout"
        );
        assert_eq!(
            commands[4].usage,
            "rftoolspower band <pos:block_pos> <minimum:integer> <maximum:integer>",
            "the band is set the way upstream's GUI sliders set it"
        );
        assert_eq!(
            commands[5].usage, "rftoolspower cell <pos:block_pos> [nonce:word]",
            "the cell's readout"
        );
        assert_eq!(
            commands[6].usage, "rftoolspower side <pos:block_pos> <face:word> <mode:word>",
            "the side mode is set the way the smart wrench toggles it"
        );
        assert_eq!(
            commands[7].usage, "rftoolspower endergenic <pos:block_pos> [nonce:word]",
            "the endergenic's readout"
        );
        assert_eq!(
            commands[8].usage, "rftoolspower injector <pos:block_pos> [nonce:word]",
            "the pearl injector's readout"
        );
        assert_eq!(
            commands[9].usage, "rftoolspower enderlink <pos:block_pos> <destination:block_pos>",
            "the wrench's link, as a command"
        );
        assert_eq!(
            commands[10].usage,
            "rftoolspower endermonitor <pos:block_pos> <action:word> [nonce:word]",
            "the monitor's readout is `status <nonce>`; a mode word sets its GUI picker"
        );
        assert_eq!(
            commands[11].usage, "rftoolspower blazing <pos:block_pos> [nonce:word]",
            "the blazing generator's readout"
        );
        assert_eq!(
            commands[12].usage, "rftoolspower agitator <pos:block_pos> [nonce:word]",
            "the agitator's readout"
        );
        assert_eq!(
            commands[13].usage,
            "rftoolspower agitatelock <pos:block_pos> <slot:integer> <lock:word> [nonce:word]",
            "the GUI's lock checkbox, as a command"
        );
        assert_eq!(
            commands[14].usage, "rftoolspower agitateui <pos:block_pos> [nonce:word]",
            "the agitator's GUI data slots, what its screen draws"
        );
        assert_eq!(
            commands[15].usage, "rftoolspower infuser <pos:block_pos> [nonce:word]",
            "the infuser's readout"
        );
        assert_eq!(
            commands[17].usage, "rftoolspower dimui <pos:block_pos> [nonce:word]",
            "the dimensional cell's GUI data slots, what its screen draws"
        );
        assert_eq!(
            commands[21].usage, "rftoolspower blazeui <pos:block_pos> [nonce:word]",
            "the blazing generator's GUI data slots, what its screen draws"
        );
        assert_eq!(
            commands[22].usage, "rftoolspower infuserui <pos:block_pos> [nonce:word]",
            "the infuser's GUI data slots, what its screen draws"
        );
        assert_eq!(
            commands[23].usage, "rftoolspower endergenicui <pos:block_pos> [nonce:word]",
            "the endergenic's GUI data slots, what its screen draws"
        );
        for command in &commands {
            assert_eq!(command.level, OPERATOR_LEVEL);
        }
    }

    // --- the ender monitor ---------------------------------------------------

    #[test]
    fn the_ender_monitor_state_reads_back_from_the_compound_it_wrote() {
        let mut saved = compound();
        assert_eq!(
            read_ender_monitor(&saved),
            EnderMonitor::new(),
            "a fresh monitor watches lost pearls"
        );
        let mut state = EnderMonitor::new();
        state.mode = MonitorMode::PearlArrived;
        state.need_pulse = true;
        state.pulses = 4;
        state.last = Some(MonitorMode::PearlArrived);
        write_ender_monitor(&mut saved, &state);
        assert_eq!(read_ender_monitor(&saved), state);
        assert_eq!(
            saved.get(KEY_MONITOR_MODE),
            Some(&Tag::String("MODE_PEARLARRIVED".into())),
            "the mode is saved under upstream's serialised name"
        );
        assert_eq!(saved.get(KEY_NEED_PULSE), Some(&Tag::Byte(1)));
        assert_eq!(saved.get(KEY_PULSES), Some(&Tag::Int(4)));
    }

    #[test]
    fn a_monitor_with_no_last_mode_carries_no_stale_key() {
        let mut saved = compound();
        let mut state = EnderMonitor::new();
        state.pulses = 1;
        state.last = Some(MonitorMode::PearlFired);
        write_ender_monitor(&mut saved, &state);
        write_ender_monitor(&mut saved, &EnderMonitor::new());
        assert_eq!(
            saved.get(KEY_LAST),
            None,
            "a monitor that never fired carries no last mode"
        );
    }

    #[test]
    fn a_doctored_monitor_save_reads_back_as_the_default_mode() {
        let mut saved = compound();
        set_text(&mut saved, KEY_MONITOR_MODE, "MODE_MADEUP");
        set_int(&mut saved, KEY_PULSES, -3);
        set_text(&mut saved, KEY_LAST, "MODE_PEARLARRIVED");
        let state = read_ender_monitor(&saved);
        assert_eq!(
            state.mode,
            MonitorMode::LostPearl,
            "an unknown mode falls back to upstream's default"
        );
        assert_eq!(state.pulses, 0, "a negative counter is 0");
        assert_eq!(state.last, None, "no pulse, no last mode");
    }

    #[test]
    fn the_ender_monitor_readout_is_the_line_the_e2e_asserts() {
        let mut state = EnderMonitor::new();
        state.mode = MonitorMode::PearlArrived;
        state.pulses = 1;
        state.last = Some(MonitorMode::PearlArrived);
        assert_eq!(
            ender_monitor_line(
                [304, 101, 97],
                &state,
                Some(Direction::East),
                0,
                15,
                Some("3")
            ),
            "Ender Monitor at 304,101,97: mode=arrived facing=east pulses=1 last=arrived \
             needpulse=false out=0 t=15 nonce=3"
        );
        assert_eq!(
            ender_monitor_line([304, 101, 94], &EnderMonitor::new(), None, 0, 0, None),
            "Ender Monitor at 304,101,94: mode=lost facing=none pulses=0 last=none \
             needpulse=false out=0 t=0"
        );
    }

    #[test]
    fn the_ender_monitor_state_string_decodes_its_face_and_pulse() {
        assert_eq!(
            parse_ender_monitor_state("rftoolspower:ender_monitor[facing=east,lit=true]"),
            Some((Direction::East, true)),
            "the display face and the pulse this tick"
        );
        assert_eq!(
            parse_ender_monitor_state("rftoolspower:ender_monitor[facing=north,lit=false]"),
            Some((Direction::North, false))
        );
        assert_eq!(
            parse_ender_monitor_state("rftoolspower:power_monitor[facing=east,level=3,lit=true]"),
            None,
            "another block's state is not an ender monitor"
        );
        assert_eq!(
            parse_ender_monitor_state("rftoolspower:ender_monitor"),
            None
        );
    }

    #[test]
    fn the_cells_store_and_modes_read_back_from_the_compound_they_wrote() {
        let mut saved = compound();
        assert_eq!(read_cell(&saved, Tier::One).energy, 0);
        assert_eq!(
            read_sides_from(&saved),
            Sides::fresh(),
            "a fresh cell is all NONE"
        );
        let cell = Cell {
            tier: Tier::One,
            energy: 12_345,
        };
        write_cell(&mut saved, &cell);
        let mut sides = Sides::fresh();
        assert!(sides.set(4, SideMode::Input), "west");
        assert!(sides.set(5, SideMode::Output), "east");
        write_sides(&mut saved, sides);
        assert_eq!(saved.get(KEY_ENERGY), Some(&Tag::Int(12_345)));
        assert_eq!(
            saved.get(KEY_MODE),
            Some(&Tag::String("000021".into())),
            "upstream's six digits, Direction order (west INPUT=2, east OUTPUT=1)"
        );
        assert_eq!(read_cell(&saved, Tier::One), cell);
        assert_eq!(read_sides_from(&saved), sides);
    }

    #[test]
    fn a_doctored_cell_reads_clamped_to_its_tier() {
        let mut saved = compound();
        set_int(&mut saved, KEY_ENERGY, 9_000_000);
        assert_eq!(read_cell(&saved, Tier::One).energy, 500_000);
        assert_eq!(read_cell(&saved, Tier::Two).energy, 4_000_000);
        set_int(&mut saved, KEY_ENERGY, -40);
        assert_eq!(read_cell(&saved, Tier::One).energy, 0);
        set_text(&mut saved, KEY_MODE, "999999");
        assert_eq!(
            read_sides_from(&saved),
            Sides::fresh(),
            "an unreadable mode string is a fresh cell, not half-applied"
        );
    }

    #[test]
    fn the_cell_readout_is_the_line_the_e2e_asserts() {
        let mut sides = Sides::fresh();
        assert!(sides.set(4, SideMode::Input));
        let cell = Cell {
            tier: Tier::One,
            energy: 12_500,
        };
        assert_eq!(
            cell_line(
                [302, 101, 0],
                Tier::One,
                &cell,
                12_500,
                500_000,
                1,
                sides,
                324,
                Some("7")
            ),
            "Power Cell at 302,101,0: tier=1 local=12500/500000 network=12500/500000 cells=1 \
             sides=none,none,none,none,input,none t=324 nonce=7"
        );
        assert_eq!(
            cell_line(
                [303, 101, 0],
                Tier::Two,
                &Cell {
                    tier: Tier::Two,
                    energy: 0
                },
                12_500,
                4_500_000,
                2,
                Sides::fresh(),
                7,
                None
            ),
            "Power Cell at 303,101,0: tier=2 local=0/4000000 network=12500/4500000 cells=2 \
             sides=none,none,none,none,none,none t=7"
        );
    }

    #[test]
    fn a_cells_store_rides_alone_on_its_item() {
        let mut payload = Compound::new();
        payload.insert(KEY_ENERGY.into(), Tag::Int(3_000));
        let patch = Tag::Compound(entity_data_patch(&payload, CELL1_TYPE_ID));
        let Some(Tag::Compound(data)) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        let data = Tag::Compound(data.clone());
        assert_eq!(
            data.get("id"),
            Some(&Tag::String(CELL1_TYPE_ID.into())),
            "the payload names the cell's block entity type"
        );
        assert_eq!(read_cell(&data, Tier::One).energy, 3_000);
        assert_eq!(
            data.get(KEY_MODE),
            None,
            "the face modes are client data and do not travel on the item"
        );
    }

    #[test]
    fn the_cell2_result_patch_retags_the_centre_payload() {
        // Seeded centre: payload retagged to the cell2 type, energy verbatim.
        let mut payload = Compound::new();
        payload.insert("id".into(), Tag::String(CELL1_TYPE_ID.into()));
        payload.insert(KEY_ENERGY.into(), Tag::Int(12_345));
        let mut centre = Compound::new();
        centre.insert(BLOCK_ENTITY_DATA.into(), Tag::Compound(payload));
        let patch = Tag::Compound(cell2_result_patch(&centre));
        let Some(Tag::Compound(data)) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the copied patch names the vanilla component");
        };
        let data = Tag::Compound(data.clone());
        assert_eq!(
            data.get("id"),
            Some(&Tag::String(CELL2_TYPE_ID.into())),
            "the copied payload names the cell2 block entity type"
        );
        assert_eq!(
            int(&data, KEY_ENERGY),
            12_345,
            "the centre's stored energy rides to the result verbatim"
        );
        assert_eq!(
            crate::runtime::cell2_copied_energy(Some(i64::from(int(&data, KEY_ENERGY)))),
            Some(12_345)
        );
        // Unseeded centre: no payload to copy, the result stays plain.
        let plain = Tag::Compound(cell2_result_patch(&Compound::new()));
        assert_eq!(
            plain.get(BLOCK_ENTITY_DATA),
            None,
            "an unseeded centre carries no payload to the result"
        );
        assert_eq!(crate::runtime::cell2_copied_energy(None), None);
        // Present-zero centre: payload survives retagged, energy stays zero.
        let mut zero = Compound::new();
        zero.insert("id".into(), Tag::String(CELL1_TYPE_ID.into()));
        zero.insert(KEY_ENERGY.into(), Tag::Int(0));
        let mut centre_zero = Compound::new();
        centre_zero.insert(BLOCK_ENTITY_DATA.into(), Tag::Compound(zero));
        let patch_zero = Tag::Compound(cell2_result_patch(&centre_zero));
        let Some(Tag::Compound(data_zero)) = patch_zero.get(BLOCK_ENTITY_DATA) else {
            panic!("a present-zero payload still copies");
        };
        assert_eq!(int(&Tag::Compound(data_zero.clone()), KEY_ENERGY), 0);
    }

    #[test]
    fn the_cell3_result_patch_retags_the_centre_payload() {
        // Seeded cell2 centre: payload retagged to the cell3 type, energy
        // verbatim — the tier is carried by the decoded result, the retag
        // target is the result tier's own type id.
        let mut payload = Compound::new();
        payload.insert("id".into(), Tag::String(CELL2_TYPE_ID.into()));
        payload.insert(KEY_ENERGY.into(), Tag::Int(23_456));
        let mut centre = Compound::new();
        centre.insert(BLOCK_ENTITY_DATA.into(), Tag::Compound(payload));
        let patch = Tag::Compound(cell_result_patch(&centre, CELL3_TYPE_ID));
        let Some(Tag::Compound(data)) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the copied patch names the vanilla component");
        };
        let data = Tag::Compound(data.clone());
        assert_eq!(
            data.get("id"),
            Some(&Tag::String(CELL3_TYPE_ID.into())),
            "the copied payload names the cell3 block entity type"
        );
        assert_eq!(int(&data, KEY_ENERGY), 23_456);
        assert_eq!(
            crate::runtime::cell3_copied_energy(Some(i64::from(int(&data, KEY_ENERGY)))),
            Some(23_456)
        );
        // Unseeded centre: no payload to copy.
        let plain = Tag::Compound(cell_result_patch(&Compound::new(), CELL3_TYPE_ID));
        assert_eq!(plain.get(BLOCK_ENTITY_DATA), None);
        assert_eq!(crate::runtime::cell3_copied_energy(None), None);
    }

    #[test]
    fn a_broken_generators_fuel_rides_beside_its_store() {
        let mut saved = Compound::new();
        saved.insert(KEY_ENERGY.into(), Tag::Int(3_000));
        saved.insert(KEY_BURN.into(), Tag::Int(0));
        saved.insert(KEY_BURN_MAX.into(), Tag::Int(0));
        // Fuelled: the patch carries store + fuel id/count, retagged.
        let patch = Tag::Compound(generator_drop_patch(
            &saved,
            crate::runtime::fuel_payload("minecraft:coal", 3),
        ));
        let Some(Tag::Compound(data)) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        let data = Tag::Compound(data.clone());
        assert_eq!(data.get("id"), Some(&Tag::String(GENERATOR_TYPE_ID.into())));
        assert_eq!(int(&data, KEY_ENERGY), 3_000, "the store rides too");
        assert_eq!(
            data.get(KEY_FUEL_ID),
            Some(&Tag::String("minecraft:coal".into())),
            "the fuel item id rides beside the store"
        );
        assert_eq!(int(&data, KEY_FUEL_COUNT), 3, "the fuel count rides exact");
        // Empty slot: no fuel keys at all (the differential).
        let plain = Tag::Compound(generator_drop_patch(
            &saved,
            crate::runtime::fuel_payload("minecraft:coal", 0),
        ));
        let Some(Tag::Compound(plain_data)) = plain.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        assert_eq!(
            Tag::Compound(plain_data.clone()).get(KEY_FUEL_ID),
            None,
            "an empty fuel slot carries no fuel keys"
        );
    }

    #[test]
    fn a_broken_generators_item_slots_ride_beside_its_store() {
        let charge = Tag::compound([
            ("id", Tag::String("rftoolspower:cell1".into())),
            ("count", Tag::Int(1)),
        ]);
        let carrier = Tag::compound([
            ("id", Tag::String("rftoolspower:power_core1".into())),
            ("count", Tag::Int(1)),
        ]);
        let mut saved = Compound::new();
        saved.insert(KEY_ENERGY.into(), Tag::Int(500_000));
        saved.insert(KEY_CHARGE_ITEM.into(), charge.clone());
        saved.insert(KEY_CARRIER_ITEM.into(), carrier.clone());
        let patch = Tag::Compound(generator_drop_patch(&saved, None));
        let Some(Tag::Compound(data)) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        let data = Tag::Compound(data.clone());
        assert_eq!(data.get("id"), Some(&Tag::String(GENERATOR_TYPE_ID.into())));
        assert_eq!(int(&data, KEY_ENERGY), 500_000, "the store rides too");
        assert_eq!(
            data.get(KEY_CHARGE_ITEM),
            Some(&charge),
            "the charge slot's whole stack rides beside the store"
        );
        assert_eq!(
            data.get(KEY_CARRIER_ITEM),
            Some(&carrier),
            "the infusion slot's whole stack rides beside the store"
        );
        // Empty slots: no item keys at all (the differential).
        let mut plain_saved = Compound::new();
        plain_saved.insert(KEY_ENERGY.into(), Tag::Int(3_000));
        let plain = Tag::Compound(generator_drop_patch(&plain_saved, None));
        let Some(Tag::Compound(plain_data)) = plain.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        assert_eq!(Tag::Compound(plain_data.clone()).get(KEY_CHARGE_ITEM), None);
        assert_eq!(
            Tag::Compound(plain_data.clone()).get(KEY_CARRIER_ITEM),
            None
        );
    }

    #[test]
    fn a_cell3_store_rides_on_its_own_block_entity_type() {
        assert_eq!(cell_type_id(Tier::One), CELL1_TYPE_ID);
        assert_eq!(cell_type_id(Tier::Two), CELL2_TYPE_ID);
        assert_eq!(
            cell_type_id(Tier::Three),
            CELL3_TYPE_ID,
            "a tier-3 cell's item names its own block entity type, not the tier-2 one"
        );
    }

    #[test]
    fn a_broken_dim_cell_carries_its_store_and_channel_on_its_own_type() {
        let mut saved_compound = Compound::new();
        saved_compound.insert(KEY_ENERGY.into(), Tag::Int(100_000));
        saved_compound.insert(KEY_NETWORK.into(), Tag::Int(7));
        let saved = Tag::Compound(saved_compound);
        let patch = dim_drop_compound(DimTier::Simple, &saved)
            .expect("a charged linked cell has a payload to carry");
        let patch = Tag::Compound(patch);
        let Some(Tag::Compound(data)) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        let data = Tag::Compound(data.clone());
        assert_eq!(
            data.get("id"),
            Some(&Tag::String(DIM_TYPE_ID.into())),
            "the payload names the dimensional cell's block entity type"
        );
        assert_eq!(data.get(KEY_ENERGY), Some(&Tag::Int(100_000)));
        assert_eq!(data.get(KEY_NETWORK), Some(&Tag::Int(7)));
        // A fresh, unlinked cell has nothing worth carrying.
        let fresh = Tag::Compound(Compound::new());
        assert!(dim_drop_compound(DimTier::Simple, &fresh).is_none());
        // Placing a doctored item clamps the store to the tier but keeps the channel.
        let restored = dim_restore_payload(
            DimCellPayload {
                energy: 999_999,
                network_id: 7,
            },
            DimTier::Simple.capacity(),
        );
        assert_eq!(restored.energy, 250_000);
        assert_eq!(restored.network_id, 7);
    }

    #[test]
    fn the_dim_cell_has_a_card_slot_a_copy_slot_and_a_charge_slot() {
        let container = dim_container();
        assert_eq!(container.slots, DIM_SLOTS, "card, copy slot, charge item");
        assert_eq!(DIM_SLOTS, 3);
        assert_eq!(DIM_CARD_SLOT, 0, "SLOT_CARD");
        assert_eq!(DIM_COPY_SLOT, 1, "SLOT_CARDCOPY");
        assert_eq!(
            DIM_CHARGE_SLOT, 2,
            "SLOT_CHARGEITEM keeps the artefact index"
        );
        assert_eq!(
            container.inputs,
            vec![DIM_CARD_SLOT, DIM_CHARGE_SLOT],
            "the copy slot takes cards only by click, so its insert always writes the channel"
        );
        assert_eq!(
            container.outputs,
            vec![DIM_COPY_SLOT, DIM_CHARGE_SLOT],
            "the copy slot gives the copied card back to automation (the GUI take-out stand-in); \
             the charge slot can be taken back (upstream's generic slot)"
        );
        assert_eq!(
            container.faces,
            std::array::from_fn(|_| vec![DIM_CARD_SLOT, DIM_COPY_SLOT, DIM_CHARGE_SLOT]),
            "automation reaches all three slots from every face"
        );
        assert_eq!(
            container.menu,
            Some(DIM_MENU.to_owned()),
            "the block names its menu (data/rftoolspower/horizon/menu/dimensional_cell_menu.json)"
        );
    }

    #[test]
    fn the_dim_screen_is_upstreams_window_with_three_slots() {
        let screen = dim_screen();
        assert_eq!(
            (screen.width, screen.height),
            (180.0, 152.0),
            "GuiDimensionalCell's POWERCELL_WIDTH/POWERCELL_HEIGHT"
        );
        assert_eq!(
            screen.slots,
            vec![
                screen_slot([28.0, 8.0]),
                screen_slot([64.0, 30.0]),
                screen_slot([64.0, 8.0])
            ],
            "ContainerFactory's card (28,8), copy (64,30) and charge (64,8)"
        );
        assert_eq!(
            (screen.inventory_x, screen.inventory_y),
            (10.0, 70.0),
            "playerSlots(10, 70)"
        );
        assert!(
            !screen.own_labels,
            "the engine draws the title and the Inventory label, as upstream's screen does"
        );
        assert!(
            !screen.own_background,
            "the engine's plain panel is upstream's"
        );
    }

    #[test]
    fn the_dim_ui_line_is_the_data_slots_the_screen_draws() {
        assert_eq!(
            dim_ui_text(
                [302, 101, 600],
                &[500, 5, 9],
                dim_all_sides(SideMode::Input),
                77,
                Some("3")
            ),
            "Dimensional Cell GUI at 302,101,600: bar=500/1000 inserted=5k extracted=9k \
             sides=input,input,input,input,input,input t=77 nonce=3"
        );
        assert_eq!(
            dim_ui_text([302, 101, 600], &[], Sides::fresh(), 5, None),
            "Dimensional Cell GUI at 302,101,600: bar=0/1000 inserted=0k extracted=0k \
             sides=none,none,none,none,none,none t=5",
            "an empty data vector (before the first tick) reads as zeroes"
        );
    }

    #[test]
    fn the_dim_cell_readout_names_the_charge_item_its_fe_and_the_copied_card() {
        let cell = DimCell {
            tier: DimTier::Simple,
            energy: 100_000,
            network: 7,
        };
        let line = dim_cell_line(
            [302, 101, 220],
            &cell,
            100_000,
            250_000,
            1,
            Sides::fresh(),
            Some(("rftoolspower:cell1", 1, 30_000, true)),
            Some(("rftoolspower:powercell_card", 1, 7)),
            123,
            Some("9"),
        );
        assert_eq!(
            line,
            "Dimensional Cell at 302,101,220: tier=simple local=100000/250000 \
             network=100000/250000 n=1 net=7 sides=none,none,none,none,none,none \
             charge rftoolspower:cell1 x1 (30000 FE, cap=yes) \
             copy rftoolspower:powercell_card x1 (net=7) t=123 nonce=9"
        );
        let empty = dim_cell_line(
            [302, 101, 220],
            &cell,
            100_000,
            250_000,
            1,
            Sides::fresh(),
            None,
            None,
            124,
            None,
        );
        assert!(
            empty.contains(" charge empty copy empty t=124"),
            "no charge or copy item reads as empty: {empty}"
        );
    }

    #[test]
    fn the_face_number_is_vanillas_direction_ordinal() {
        assert_eq!(face_index(Direction::Down), 0);
        assert_eq!(face_index(Direction::Up), 1);
        assert_eq!(face_index(Direction::North), 2);
        assert_eq!(face_index(Direction::South), 3);
        assert_eq!(face_index(Direction::West), 4);
        assert_eq!(face_index(Direction::East), 5);
        for direction in Direction::ALL {
            assert_eq!(
                dir_from_name(dir_name(direction)),
                Some(direction),
                "the command's face words round-trip"
            );
        }
        assert_eq!(dir_from_name("westx"), None);
    }

    #[test]
    fn a_broken_monitors_band_rides_on_its_item_tagged_with_the_monitor_type() {
        let mut saved = compound();
        let state = Monitor::restored(3, 40, 60, false, 11);
        write_monitor(&mut saved, &state);
        let Tag::Compound(saved) = saved else {
            panic!("write_monitor keeps the compound");
        };
        let patch = Tag::Compound(entity_data_patch(&saved, MONITOR_TYPE_ID));
        let Some(Tag::Compound(payload)) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        let payload = Tag::Compound(payload.clone());
        assert_eq!(
            payload.get("id"),
            Some(&Tag::String(MONITOR_TYPE_ID.into()))
        );
        assert_eq!(read_monitor(&payload), state);
    }

    // --- the endergenic generator and the pearl injector --------------------

    fn linked() -> Endergenic {
        let mut state = Endergenic::new();
        state.destination = Some([10, 101, 6]);
        state.distance = 2;
        state
    }

    #[test]
    fn the_endergenic_state_reads_back_from_the_compound_it_wrote() {
        let mut saved = compound();
        assert_eq!(
            read_endergenic(&saved),
            Endergenic::new(),
            "a fresh generator"
        );
        let mut state = linked();
        state.energy = 1_600;
        state.charging = HOLDING;
        state.age = 3;
        state.prev_in = true;
        state.gained = 1_600;
        state.spent = 500;
        state.launched = 2;
        state.dropped = 1;
        state.arrived_at = 4;
        state.stats.gained = 1_600;
        state.stats.spent = 500;
        state.stats.launched = 2;
        state.stats.lost = 1;
        state.stats.chances = 3;
        state.stats.ticks = 42;
        state.stats.last_rf_per_tick = -2;
        state.stats.last_lost = 1;
        state.stats.last_launched = 2;
        state.stats.last_chances = 3;
        state
            .pearls
            .push(crate::runtime::Pearl::new(2, [10, 101, 6], 1));
        write_endergenic(&mut saved, &state);
        assert_eq!(read_endergenic(&saved), state);
        assert_eq!(
            saved.get(KEY_ENERGY),
            Some(&Tag::Int(1_600)),
            "the store is the int `energy` the energy capability reads"
        );
        assert_eq!(
            position(&saved, KEY_DEST),
            Some([10, 101, 6]),
            "the link is saved as three ints"
        );
    }

    #[test]
    fn a_generator_with_no_link_saves_no_destination() {
        let mut saved = compound();
        write_endergenic(&mut saved, &linked());
        assert!(position(&saved, KEY_DEST).is_some());
        write_endergenic(&mut saved, &Endergenic::new());
        assert_eq!(
            position(&saved, KEY_DEST),
            None,
            "an unlinked generator carries no stale destination"
        );
    }

    #[test]
    fn a_doctored_endergenic_reads_back_clamped() {
        let mut saved = compound();
        set_int(&mut saved, KEY_ENERGY, 9_000_000);
        set_int(&mut saved, KEY_CHARGING, 40);
        set_int(&mut saved, KEY_AGE, -5);
        set_int(&mut saved, KEY_DISTANCE, 99);
        set_position(&mut saved, KEY_DEST, [1, 2, 3]);
        let state = read_endergenic(&saved);
        assert_eq!(state.energy, ENDERGENIC_CAPACITY);
        assert_eq!(
            state.charging,
            crate::runtime::MAX_CHARGE,
            "40 is past the window"
        );
        assert_eq!(state.age, 0);
        assert_eq!(state.distance, MAX_DISTANCE);
        assert_eq!(state.pearls.len(), 0);
    }

    #[test]
    fn the_endergenic_readout_is_the_line_the_e2e_asserts() {
        let mut state = linked();
        state.energy = 800;
        state.charging = HOLDING;
        state.gained = 800;
        state.arrived_at = 4;
        assert_eq!(
            endergenic_line(
                [300, 101, 2],
                &state,
                Some("rftoolspower:power_core1"),
                MAX_INFUSE,
                4242,
                Some("9")
            ),
            "Endergenic at 300,101,2: energy=800/5000000 charging=-1 age=0 pearls=0 fired=0 \
             dropped=0 gained=800 spent=0 arrived=4 reason=\"none\" dest=10,101,6 distance=2 \
             rfpt=0 lost5=0 launched5=0 chances5=0 win_ticks=100 \
             carrier rftoolspower:power_core1 infused 256 factor 1.000 t=4242 nonce=9"
        );
        let mut fresh = Endergenic::new();
        fresh.last_loss = Some(Loss::WhileIdle);
        assert_eq!(
            endergenic_line([300, 101, 4], &fresh, None, 0, 7, None),
            "Endergenic at 300,101,4: energy=0/5000000 charging=0 age=0 pearls=0 fired=0 \
             dropped=0 gained=0 spent=0 arrived=-2 reason=\"Pearl arrived while idle\" dest=none \
             distance=0 rfpt=0 lost5=0 launched5=0 chances5=0 win_ticks=100 \
             carrier empty infused 0 factor 0.000 t=7"
        );
    }

    #[test]
    fn the_endergenic_ui_line_is_the_data_slots_the_screen_draws() {
        assert_eq!(
            endergenic_ui_text([302, 101, 303], &[0, 31_250, 4, 1, 0, 1], 9_003, Some("n4")),
            "Endergenic GUI at 302,101,303: energy=0 capacity=5000000 rfpt=4 lost=1 launched=0 \
             chances=1 t=9003 nonce=n4"
        );
        assert_eq!(
            endergenic_ui_text([0, 0, 0], &[], 0, None),
            "Endergenic GUI at 0,0,0: energy=0 capacity=0 rfpt=0 lost=0 launched=0 chances=0 t=0",
            "an empty data vector (before the first tick) reads as zeroes"
        );
    }

    #[test]
    fn the_injector_readout_is_the_line_the_e2e_asserts() {
        assert_eq!(
            injector_line([300, 102, 2], 3, Some([300, 101, 2]), 9, Some("2")),
            "Pearl Injector at 300,102,2: pearls=3 generator=300,101,2 t=9 nonce=2"
        );
        assert_eq!(
            injector_line([300, 102, 4], 0, None, 1, None),
            "Pearl Injector at 300,102,4: pearls=0 generator=none t=1"
        );
    }

    #[test]
    fn the_endergenic_has_one_insert_only_infusion_slot() {
        let container = endergenic_container();
        assert_eq!(container.slots, ENDERGENIC_SLOTS, "one carrier");
        assert_eq!(
            ENDERGENIC_INFUSE_SLOT, 0,
            "the generator has no other slots"
        );
        assert_eq!(
            container.outputs,
            Vec::<usize>::new(),
            "the carrier stays in"
        );
        for face in container.faces {
            assert_eq!(face, vec![ENDERGENIC_INFUSE_SLOT], "every face reaches it");
        }
        assert_eq!(
            container.menu,
            Some(ENDERGENIC_MENU.to_owned()),
            "the container names its menu type (data/rftoolspower/horizon/menu/endergenic_menu.json)"
        );
    }

    #[test]
    fn the_endergenic_screen_is_upstreams_window_with_its_carrier_slot() {
        let screen = endergenic_screen();
        assert_eq!(
            (screen.width, screen.height),
            (190.0, 110.0),
            "endergenic.gui's size(190,110)"
        );
        assert_eq!(
            screen.slots,
            vec![screen_slot([170.0, 28.0])],
            "this port's one carrier slot, beside the statistics rows"
        );
        assert_eq!(
            (screen.inventory_x, screen.inventory_y),
            (8.0, 84.0),
            "GenericGuiContainer draws the player inventory at vanilla's position"
        );
        assert!(
            !screen.own_labels,
            "the engine draws the title and the Inventory label"
        );
        assert!(
            !screen.own_background,
            "the engine's plain panel is upstream's (the jar has no endergenic GUI texture)"
        );
    }

    #[test]
    fn the_injector_has_eighteen_insert_only_pearl_slots() {
        let container = injector_container();
        assert_eq!(container.slots, 18, "upstream's 9x2 buffer");
        assert_eq!(container.inputs.len(), 18, "every slot takes pearls in");
        assert!(container.outputs.is_empty(), "automation takes nothing out");
        for face in &container.faces {
            assert_eq!(face.len(), 18, "every face reaches every slot");
        }
        assert_eq!(
            container.menu,
            Some(INJECTOR_MENU.to_owned()),
            "the container names its menu type \
             (data/rftoolspower/horizon/menu/pearl_injector_menu.json)"
        );
    }

    #[test]
    fn the_injector_screen_is_upstreams_window_with_eighteen_slots() {
        let screen = injector_screen();
        assert_eq!(
            (screen.width, screen.height),
            (180.0, 152.0),
            "pearl_injector.gui's size(180, 152)"
        );
        let expected: Vec<Option<[f32; 2]>> = (0..18)
            .map(|slot| {
                screen_slot([
                    10.0 + 18.0 * (slot % 9) as f32,
                    25.0 + 18.0 * (slot / 9) as f32,
                ])
            })
            .collect();
        assert_eq!(
            screen.slots, expected,
            "box(specific(ENDER_PEARL).in(), 0, 10, 25, 9, 2)"
        );
        assert_eq!(
            (screen.inventory_x, screen.inventory_y),
            (10.0, 70.0),
            "playerSlots(10, 70)"
        );
        assert!(
            !screen.own_labels,
            "the engine draws the title and the Inventory label, as upstream's screen does"
        );
        assert!(
            !screen.own_background,
            "the engine's plain panel is upstream's (the jar's pearl-injector texture is a \
             documented deviation)"
        );
    }

    #[test]
    fn the_endergenic_buffer_is_a_store_that_gives_nothing_out() {
        let battery = endergenic_battery();
        assert_eq!(battery.capacity, ENDERGENIC_CAPACITY);
        assert_eq!(battery.max_insert, 0, "the capability takes nothing in");
        assert_eq!(
            battery.max_extract, 0,
            "the generator pushes on its own tick, not through the capability"
        );
        assert_eq!(battery.insert_faces, [false; 6]);
        assert_eq!(battery.extract_faces, [false; 6]);
    }

    #[test]
    fn a_broken_endergenics_store_rides_on_its_item_tagged_with_its_type() {
        let mut payload = Compound::new();
        payload.insert(KEY_ENERGY.into(), Tag::Int(3_000));
        let patch = Tag::Compound(entity_data_patch(&payload, ENDERGENIC_TYPE_ID));
        let Some(Tag::Compound(payload)) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        let payload = Tag::Compound(payload.clone());
        assert_eq!(
            payload.get("id"),
            Some(&Tag::String(ENDERGENIC_TYPE_ID.into())),
            "the payload names the block entity type it is placed as"
        );
        assert_eq!(read_endergenic(&payload).energy, 3_000);
    }

    #[test]
    fn a_broken_monitors_mode_rides_on_its_item_tagged_with_its_type() {
        let mut payload = Compound::new();
        payload.insert(
            KEY_MONITOR_MODE.into(),
            Tag::String(MonitorMode::PearlFired.saved().into()),
        );
        let patch = Tag::Compound(entity_data_patch(&payload, ENDER_MONITOR_TYPE_ID));
        let Some(Tag::Compound(payload)) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        let payload = Tag::Compound(payload.clone());
        assert_eq!(
            payload.get("id"),
            Some(&Tag::String(ENDER_MONITOR_TYPE_ID.into())),
            "the payload names the block entity type it is placed as"
        );
        let restored = read_ender_monitor(&payload);
        assert_eq!(restored.mode, MonitorMode::PearlFired);
        assert!(!restored.need_pulse, "no event is owed by a placed item");
        assert_eq!(
            restored.pulses, 0,
            "the readout's counters stay on the block"
        );
        assert_eq!(restored.last, None);
    }

    #[test]
    fn the_endergenic_commands_are_declared_at_the_operator_level() {
        let mut commands = Vec::new();
        declare_commands(&mut commands);
        let ender: Vec<&str> = commands
            .iter()
            .map(|command| command.usage.as_str())
            .filter(|usage| {
                usage.contains("endergenic")
                    || usage.contains("injector")
                    || usage.contains("enderlink")
            })
            .collect();
        assert_eq!(
            ender,
            vec![
                "rftoolspower endergenic <pos:block_pos> [nonce:word]",
                "rftoolspower injector <pos:block_pos> [nonce:word]",
                "rftoolspower enderlink <pos:block_pos> <destination:block_pos>",
                "rftoolspower endergenicui <pos:block_pos> [nonce:word]",
            ]
        );
        for command in &commands {
            assert_eq!(command.level, OPERATOR_LEVEL);
        }
    }

    #[test]
    fn the_blazing_generator_has_four_insert_only_rod_slots() {
        let container = blazing_container();
        assert_eq!(container.slots, BLAZING_SLOTS);
        assert_eq!(
            container.inputs,
            vec![0, 1, 2, 3],
            "a hopper feeds every slot"
        );
        assert!(container.outputs.is_empty(), "nothing is ever taken out");
        assert_eq!(
            container.menu,
            Some(BLAZING_MENU.to_owned()),
            "the block names its GUI's menu (data/rftoolspower/horizon/menu/blazing_generator_menu.json)"
        );
        for face in container.faces {
            assert_eq!(face, vec![0, 1, 2, 3], "every face reaches the four slots");
        }
    }

    #[test]
    fn the_blazing_screen_is_upstreams_window_with_four_rod_slots() {
        let screen = blazing_screen();
        assert_eq!(
            (screen.width, screen.height),
            (180.0, 152.0),
            "blazing_generator.gui's size(180, 152)"
        );
        let expected = [
            screen_slot([10.0, 7.0]),
            screen_slot([82.0, 7.0]),
            screen_slot([10.0, 43.0]),
            screen_slot([82.0, 43.0]),
        ];
        assert_eq!(screen.slots, expected);
        assert_eq!(
            (screen.inventory_x, screen.inventory_y),
            (10.0, 70.0),
            "playerSlots(10, 70)"
        );
        assert!(
            !screen.own_labels,
            "the engine draws the title and the Inventory label, as upstream's screen does"
        );
        assert!(
            !screen.own_background,
            "the engine's plain panel is upstream's"
        );
    }

    #[test]
    fn the_blaze_ui_line_is_the_data_slots_the_screen_draws() {
        let data = [3125, 31250, 60, 10, 0, 0, RedstoneMode::On.ordinal()];
        assert_eq!(
            blaze_ui_text([302, 101, 150], &data, 77, Some("3")),
            "Blazing Generator GUI at 302,101,150: energy=100000 capacity=1000000 \
             rates=60,10,0,0 rs=on t=77 nonce=3"
        );
        assert_eq!(
            blaze_ui_text([302, 101, 150], &[], 5, None),
            "Blazing Generator GUI at 302,101,150: energy=0 capacity=0 rates=0,0,0,0 \
             rs=ignored t=5",
            "an empty data vector (before the first tick) reads as a fresh machine"
        );
    }

    #[test]
    fn the_agitate_ui_line_is_the_data_slots_the_screen_draws() {
        let mut data = agitator_menu_data(&Agitator {
            energy: 30_000,
            ..Agitator::default()
        });
        data[2] = 1;
        data[6] = 1;
        data[11] = RedstoneMode::Off.ordinal();
        assert_eq!(
            agitate_ui_text([302, 101, 150], &data, 77, Some("4")),
            "Blazing Agitator GUI at 302,101,150: energy=29984 capacity=49984 \
             locks=100010000 rs=off t=77 nonce=4"
        );
        assert_eq!(
            agitate_ui_text([302, 101, 150], &[], 5, None),
            "Blazing Agitator GUI at 302,101,150: energy=0 capacity=0 locks=000000000 \
             rs=ignored t=5",
            "an empty data vector (before the first tick) reads as a fresh machine"
        );
    }

    #[test]
    fn the_blazing_buffer_is_a_million_that_gives_nothing_out() {
        let battery = blazing_battery();
        assert_eq!(battery.capacity, BLAZING_CAPACITY);
        assert_eq!(battery.max_insert, 0, "the capability takes nothing in");
        assert_eq!(
            battery.max_extract, 0,
            "the generator pushes on its own tick (upstream's extractEnergy is 0)"
        );
        assert_eq!(battery.insert_faces, [false; 6]);
        assert_eq!(battery.extract_faces, [false; 6]);
    }

    #[test]
    fn the_rod_component_round_trips_and_takes_any_numeric_type() {
        let rod = Rod {
            steps: 7,
            time: 123.5,
            quality: 120_000.0,
            duration: 400.0,
        };
        let encoded = RodData.encode(rod);
        assert_eq!(RodData.decode(&encoded), Some(rod));
        // SNBT's `60000` is an int: upstream's codec takes it, and so does this decode.
        let from_ints = Tag::compound([
            ("steps", Tag::Int(64)),
            ("time", Tag::Int(600)),
            ("quality", Tag::Int(60_000)),
            ("duration", Tag::Int(400)),
        ]);
        assert_eq!(
            RodData.decode(&from_ints),
            Some(Rod {
                steps: 64,
                time: 600.0,
                quality: 60_000.0,
                duration: 400.0,
            })
        );
        // A missing field is the default row's (`getOrDefault(…, DEFAULT)`).
        let partial = Tag::compound([("duration", Tag::Float(3.0_f32.to_bits()))]);
        let decoded = RodData.decode(&partial).expect("a compound decodes");
        assert_eq!(decoded.duration, 3.0);
        assert_eq!(decoded.quality, Rod::default().quality);
        // SNBT's `0.05` (no `f`) is a double, and a `Double` tag carries f64 *bits* — the slice-8
        // e2e caught this arm handing the raw bits to the clock, which read 4.58e18 ticks.
        let from_double = Tag::compound([("time", Tag::Double(0.05_f64.to_bits()))]);
        let decoded = RodData.decode(&from_double).expect("a compound decodes");
        assert_eq!(decoded.time, 0.05);
        assert_eq!(RodData.decode(&Tag::Int(1)), None, "not a rod's data");
    }

    #[test]
    fn the_card_component_round_trips_the_channel() {
        for id in [-1, 0, 7, i32::MAX] {
            let encoded = PowerCard.encode(id);
            assert_eq!(
                PowerCard.decode(&encoded),
                Some(id),
                "the channel survives its typed component"
            );
        }
        assert_eq!(
            PowerCard.decode(&Tag::compound([("id", Tag::Int(7))])),
            Some(7),
            "the /give spelling `{{id: 7}}`"
        );
        assert_eq!(PowerCard.decode(&Tag::Int(7)), Some(7), "a bare int");
        assert_eq!(PowerCard.decode(&Tag::String("7".into())), None);
        assert_eq!(
            dim_card_network(-1),
            None,
            "an unlinked card names no channel"
        );
        assert_eq!(dim_card_network(7), Some(7));
    }

    #[test]
    fn the_blazing_state_reads_back_from_the_compound_it_wrote() {
        let mut state = Blazing {
            energy: 12_345,
            rs_mode: RedstoneMode::On,
            infused: 128,
            ..Blazing::default()
        };
        state.slots[0].max = 60;
        state.slots[0].rft = 12.5;
        state.slots[0].ticks = 377;
        let mut saved = compound();
        write_blazing(&mut saved, &state);
        assert_eq!(read_blazing(&saved), state);
        assert_eq!(
            read_blazing(&saved).rs_mode,
            RedstoneMode::On,
            "the saved mode is McJtyLib's rsMode under the same key the coal generator uses"
        );
        // A doctored store is clamped to the buffer on the way in.
        let mut doctored = compound();
        set_int(&mut doctored, KEY_ENERGY, 9_999_999);
        assert_eq!(read_blazing(&doctored).energy, BLAZING_CAPACITY);
        let mut negative = compound();
        set_int(&mut negative, KEY_ENERGY, -5);
        assert_eq!(read_blazing(&negative).energy, 0);
        assert_eq!(
            read_blazing(&negative).rs_mode,
            RedstoneMode::Ignored,
            "an absent mode is a fresh machine's"
        );
    }

    /// `key`'s tag in a compound, by UTF-8 key: `Compound` is keyed by the unexported UTF-16
    /// `JavaString`, so this mirrors `Tag::get`'s string-keyed read for a bare compound.
    fn field<'a>(data: &'a Compound, key: &str) -> Option<&'a Tag> {
        data.iter()
            .find(|(name, _)| name.to_string_lossy() == key)
            .map(|(_, value)| value)
    }

    #[test]
    fn a_broken_blazing_generator_carries_its_store_and_its_infusion() {
        let mut saved = Compound::new();
        saved.insert(KEY_ENERGY.into(), Tag::Int(500));
        saved.insert(KEY_INFUSABLE_SAVED.into(), Tag::Int(128));
        let patch = blazing_drop_patch(&saved).expect("a charged, infused generator carries both");
        let Some(Tag::Compound(data)) = field(&patch, BLOCK_ENTITY_DATA) else {
            panic!("the store rides as block_entity_data: {patch:?}");
        };
        assert_eq!(int(&Tag::Compound(data.clone()), KEY_ENERGY), 500);
        assert_eq!(
            field(data, "id"),
            Some(&Tag::String(BLAZING_TYPE_ID.into()))
        );
        let encoded = Infusable.encode(128);
        assert_eq!(
            field(&patch, INFUSABLE_DATA),
            Some(&encoded),
            "the infusion rides as this port's own component"
        );
        // Either alone still travels: an infused generator with an empty store keeps its level.
        let mut infusion_only = Compound::new();
        infusion_only.insert(KEY_INFUSABLE_SAVED.into(), Tag::Int(64));
        let patch =
            blazing_drop_patch(&infusion_only).expect("the infusion alone is worth carrying");
        assert!(
            field(&patch, BLOCK_ENTITY_DATA).is_none(),
            "nothing to restore into the store"
        );
        assert_eq!(field(&patch, INFUSABLE_DATA), Some(&Infusable.encode(64)));
        // A doctored level is clamped to the javadoc's 0..256.
        let mut doctored = Compound::new();
        doctored.insert(KEY_INFUSABLE_SAVED.into(), Tag::Int(9_999));
        assert_eq!(
            blazing_drop_patch(&doctored).and_then(|patch| field(&patch, INFUSABLE_DATA).cloned()),
            Some(Infusable.encode(MAX_INFUSE))
        );
        assert_eq!(
            blazing_drop_patch(&Compound::new()),
            None,
            "a plain generator drops plain"
        );
    }

    #[test]
    fn the_blazing_readout_is_the_line_the_e2e_asserts() {
        let mut state = Blazing {
            energy: 1_234,
            ..Blazing::default()
        };
        state.slots[0].max = 60;
        state.slots[0].rft = 0.41;
        state.slots[0].ticks = 399;
        let rods = [Some(BLAZING_ROD.to_owned()), None, None, None];
        let line = blazing_line([302, 101, 0], &state, &rods, true, 1_234, Some("n1"));
        assert_eq!(
            line,
            "Blazing Generator at 302,101,0: 1234/1000000 FE (working true, \
             rft=0.410000,0.000000,0.000000,0.000000, rftmax=60,0,0,0, ticks=399,0,0,0, \
             rods=rftoolspower:blazing_rod,empty,empty,empty, t=1234 nonce=n1)"
        );
    }

    #[test]
    fn the_blazing_command_is_declared_at_the_operator_level() {
        let mut commands = Vec::new();
        declare_commands(&mut commands);
        let blazing: Vec<&str> = commands
            .iter()
            .map(|command| command.usage.as_str())
            .filter(|usage| usage.contains("blazing"))
            .collect();
        assert_eq!(
            blazing,
            vec!["rftoolspower blazing <pos:block_pos> [nonce:word]"]
        );
        let mut types = Vec::new();
        declare_component(&mut types);
        declare_component(&mut types);
        assert_eq!(
            types,
            vec![
                ROD_DATA.to_owned(),
                INFUSABLE_DATA.to_owned(),
                POWERCARD_DATA.to_owned(),
            ],
            "all three components registered once"
        );
    }

    #[test]
    fn the_agitator_has_nine_rod_slots_and_nine_output_slots() {
        let container = agitator_container();
        assert_eq!(container.slots, 18, "two 3×3 boxes");
        assert_eq!(container.inputs, (0..9).collect::<Vec<usize>>());
        assert_eq!(container.outputs, (9..18).collect::<Vec<usize>>());
        assert_eq!(
            container.faces,
            std::array::from_fn(|_| (0..18).collect::<Vec<usize>>()),
            "automation reaches the box from every face, as upstream's ITEMS_AUTOMATION does"
        );
        assert_eq!(
            container.menu,
            Some(AGITATOR_MENU.to_owned()),
            "the container names its menu type \
             (data/rftoolspower/horizon/menu/blazing_agitator_menu.json)"
        );
    }

    #[test]
    fn the_agitator_screen_is_upstreams_window_with_eighteen_slots() {
        let screen = agitator_screen();
        assert_eq!(
            (screen.width, screen.height),
            (180.0, 152.0),
            "blazing_agitator.gui's size(180, 152)"
        );
        let inputs: Vec<Option<[f32; 2]>> = (0..9)
            .map(|slot| {
                screen_slot([
                    28.0 + 18.0 * (slot % 3) as f32,
                    7.0 + 18.0 * (slot / 3) as f32,
                ])
            })
            .collect();
        let outputs: Vec<Option<[f32; 2]>> = (0..9)
            .map(|slot| {
                screen_slot([
                    117.0 + 18.0 * (slot % 3) as f32,
                    7.0 + 18.0 * (slot / 3) as f32,
                ])
            })
            .collect();
        let expected: Vec<Option<[f32; 2]>> = inputs.into_iter().chain(outputs).collect();
        assert_eq!(
            screen.slots, expected,
            "box(…, 0, 28, 7, 3, 3) then box(…, 9, 117, 7, 3, 3)"
        );
        assert_eq!(
            (screen.inventory_x, screen.inventory_y),
            (10.0, 70.0),
            "playerSlots(10, 70)"
        );
        assert!(
            !screen.own_labels,
            "the engine draws the title and the Inventory label, as upstream's screen does"
        );
        assert!(
            !screen.own_background,
            "the engine's plain panel is upstream's"
        );
    }

    #[test]
    fn the_infuser_screen_is_upstreams_window_with_three_slots() {
        let screen = infuser_screen();
        assert_eq!(
            (screen.width, screen.height),
            (180.0, 152.0),
            "blazing_infuser.gui's size(180, 152)"
        );
        assert_eq!(
            screen.slots,
            vec![
                screen_slot([46.0, 7.0]),
                screen_slot([100.0, 7.0]),
                screen_slot([46.0, 25.0])
            ],
            "slot(…, 46, 7), slot(…, 100, 7) and the catalyst at 46, 25"
        );
        assert_eq!(
            (screen.inventory_x, screen.inventory_y),
            (10.0, 70.0),
            "playerSlots(10, 70)"
        );
        assert!(
            !screen.own_labels,
            "the engine draws the title and the Inventory label, as upstream's screen does"
        );
        assert!(
            !screen.own_background,
            "the engine's plain panel is upstream's"
        );
    }

    #[test]
    fn the_agitator_buffer_is_fifty_thousand_and_takes_a_hundred_a_tick() {
        let battery = agitator_battery();
        assert_eq!(
            battery.capacity, AGITATOR_CAPACITY,
            "blazingAgitatorMaxPower"
        );
        assert_eq!(
            battery.max_insert, AGITATOR_INSERT_PER_TICK,
            "blazingAgitatorRFPerTick is what one insert moves"
        );
        assert_eq!(battery.max_extract, 0, "the agitator gives nothing out");
        assert_eq!(battery.insert_faces, [true; 6], "every face takes FE in");
        assert_eq!(battery.extract_faces, [false; 6]);
    }

    #[test]
    fn the_agitators_store_and_locks_read_back_from_the_compound_it_wrote() {
        let mut saved = compound();
        assert_eq!(
            read_agitator(&saved).rs_mode,
            RedstoneMode::Ignored,
            "a fresh machine is redstone-ignored (McJtyLib's BaseBEData default)"
        );
        let mut state = Agitator {
            energy: 4_321,
            rs_mode: RedstoneMode::On,
            infused: 128,
            ..Agitator::default()
        };
        state.locks[0] = true;
        state.locks[4] = true;
        write_agitator(&mut saved, &state);
        assert_eq!(read_agitator(&saved), state);
        assert_eq!(
            saved.get("lock4"),
            Some(&Tag::Byte(1)),
            "a lock is vanilla's byte"
        );
        assert_eq!(saved.get("lock1"), Some(&Tag::Byte(0)));
        assert_eq!(
            saved.get(KEY_INFUSABLE_SAVED),
            Some(&Tag::Int(128)),
            "the infusion is saved under upstream's infusable key"
        );
        let mut doctored = compound();
        set_int(&mut doctored, "energy", 999_999);
        assert_eq!(
            read_agitator(&doctored).energy,
            AGITATOR_CAPACITY,
            "a doctored store is clamped"
        );
        let mut negative = compound();
        set_int(&mut negative, "energy", -5);
        assert_eq!(read_agitator(&negative).energy, 0);
        let mut doctored_infuse = compound();
        set_int(&mut doctored_infuse, KEY_INFUSABLE_SAVED, 9_999);
        assert_eq!(
            read_agitator(&doctored_infuse).infused,
            MAX_INFUSE,
            "a doctored infusion is clamped to the javadoc's 0..256"
        );
    }

    #[test]
    fn a_broken_agitator_carries_its_store_its_locks_and_its_infusion() {
        let mut saved = Compound::new();
        saved.insert(KEY_ENERGY.into(), Tag::Int(500));
        saved.insert(KEY_INFUSABLE_SAVED.into(), Tag::Int(128));
        let patch = agitator_drop_patch(&saved).expect("a charged, infused agitator carries both");
        let Some(Tag::Compound(data)) = field(&patch, BLOCK_ENTITY_DATA) else {
            panic!("the store rides as block_entity_data: {patch:?}");
        };
        assert_eq!(int(&Tag::Compound(data.clone()), KEY_ENERGY), 500);
        assert_eq!(
            field(data, "id"),
            Some(&Tag::String(AGITATOR_TYPE_ID.into()))
        );
        assert_eq!(
            field(&patch, INFUSABLE_DATA),
            Some(&Infusable.encode(128)),
            "the infusion rides as this port's own component"
        );
        // Either alone still travels: an infused but empty agitator keeps its level.
        let mut infusion_only = Compound::new();
        infusion_only.insert(KEY_INFUSABLE_SAVED.into(), Tag::Int(64));
        let patch =
            agitator_drop_patch(&infusion_only).expect("the infusion alone is worth carrying");
        assert!(
            field(&patch, BLOCK_ENTITY_DATA).is_none(),
            "nothing to restore into the store"
        );
        assert_eq!(field(&patch, INFUSABLE_DATA), Some(&Infusable.encode(64)));
        // A locked, empty agitator still carries its locks in the payload.
        let mut locked = Compound::new();
        locked.insert("lock4".into(), Tag::Byte(1));
        let locked_patch = agitator_drop_patch(&locked).expect("the locks alone travel");
        assert!(field(&locked_patch, BLOCK_ENTITY_DATA).is_some());
        // A doctored level is clamped to the javadoc's 0..256.
        let mut doctored = Compound::new();
        doctored.insert(KEY_INFUSABLE_SAVED.into(), Tag::Int(9_999));
        assert_eq!(
            agitator_drop_patch(&doctored).and_then(|patch| field(&patch, INFUSABLE_DATA).cloned()),
            Some(Infusable.encode(MAX_INFUSE))
        );
        assert_eq!(
            agitator_drop_patch(&Compound::new()),
            None,
            "a plain agitator drops plain"
        );
    }

    #[test]
    fn a_slot_write_leaves_a_foreign_item_alone() {
        let rod = Rod::default();
        let spent = Rod {
            time: 0.0,
            ..Rod::default()
        };
        // Unchanged: nothing is rebuilt (an agitated rod's data is written once, not every tick).
        assert_eq!(
            slot_write(RodSlot::Rod(rod), RodSlot::Rod(rod)),
            SlotWrite::Leave
        );
        assert_eq!(slot_write(RodSlot::Empty, RodSlot::Empty), SlotWrite::Leave);
        assert_eq!(
            slot_write(RodSlot::Foreign, RodSlot::Foreign),
            SlotWrite::Leave,
            "the tick never touches another item"
        );
        assert_eq!(
            slot_write(RodSlot::BlazeRod, RodSlot::Rod(rod)),
            SlotWrite::Rod(rod),
            "a converted blaze rod becomes a blazing rod"
        );
        assert_eq!(
            slot_write(RodSlot::Rod(spent), RodSlot::Empty),
            SlotWrite::Clear,
            "a rod that moved to the output box clears its slot"
        );
        assert_eq!(
            slot_write(RodSlot::Rod(spent), RodSlot::Rod(rod)),
            SlotWrite::Rod(rod)
        );
    }

    #[test]
    fn the_agitator_line_is_the_line_the_e2e_asserts() {
        let mut state = Agitator {
            energy: 4_990,
            ..Agitator::default()
        };
        state.locks[3] = true;
        let mut slots = [None; AGITATOR_SLOTS];
        slots[0] = Some(Rod::default());
        slots[1] = Some(Rod {
            quality: 60_000.5,
            time: 599.5,
            duration: 20.0625,
            ..Rod::default()
        });
        let mut rods: [Option<String>; AGITATOR_SLOTS] = std::array::from_fn(|_| None);
        rods[0] = Some(BLAZING_ROD.to_owned());
        rods[1] = Some(BLAZING_ROD.to_owned());
        let mut outputs: [Option<String>; AGITATOR_OUTPUTS] = std::array::from_fn(|_| None);
        outputs[0] = Some(BLAZING_ROD.to_owned());
        let line = agitator_line(
            [302, 101, 150],
            &state,
            &slots,
            &rods,
            &outputs,
            9_001,
            Some("n2"),
        );
        assert_eq!(
            line,
            "Blazing Agitator at 302,101,150: 4990/50000 FE (ready true, \
             time=600.000000,599.500000,-,-,-,-,-,-,-, \
             quality=60000.000000,60000.500000,-,-,-,-,-,-,-, \
             duration=20.000000,20.062500,-,-,-,-,-,-,-, \
             locks=000100000, \
             rods=rftoolspower:blazing_rod,rftoolspower:blazing_rod,empty,empty,empty,empty,empty,empty,empty, \
             out=rftoolspower:blazing_rod,empty,empty,empty,empty,empty,empty,empty,empty, \
             t=9001 nonce=n2)"
        );
    }

    #[test]
    fn the_agitator_commands_are_declared_at_the_operator_level() {
        let mut commands = Vec::new();
        declare_commands(&mut commands);
        let agitator: Vec<&str> = commands
            .iter()
            .map(|command| command.usage.as_str())
            .filter(|usage| usage.contains("agitat"))
            .collect();
        assert_eq!(
            agitator,
            vec![
                "rftoolspower agitator <pos:block_pos> [nonce:word]",
                "rftoolspower agitatelock <pos:block_pos> <slot:integer> <lock:word> [nonce:word]",
                "rftoolspower agitateui <pos:block_pos> [nonce:word]",
            ]
        );
    }

    #[test]
    fn the_infuser_has_three_slots_and_only_the_output_gives_one_back() {
        let container = infuser_container();
        assert_eq!(container.slots, INFUSER_SLOTS, "rod in, rod out, catalyst");
        assert_eq!(
            container.inputs,
            vec![INFUSER_INPUT, INFUSER_CATALYST],
            "automation may insert a rod and a catalyst, never into the output"
        );
        assert_eq!(
            container.outputs,
            vec![INFUSER_OUTPUT],
            "only the finished rod comes back out"
        );
        assert_eq!(
            container.faces,
            std::array::from_fn(|_| (0..INFUSER_SLOTS).collect::<Vec<usize>>()),
            "every face reaches all three slots, as upstream's ITEMS_AUTOMATION does"
        );
        assert_eq!(
            container.menu,
            Some(INFUSER_MENU.to_owned()),
            "the container names its menu type \
             (data/rftoolspower/horizon/menu/blazing_infuser_menu.json)"
        );
    }

    #[test]
    fn the_infuser_buffer_is_fifty_thousand_and_takes_a_hundred_a_tick() {
        let battery = infuser_battery();
        assert_eq!(battery.capacity, INFUSER_CAPACITY, "blazingInfuserMaxPower");
        assert_eq!(
            battery.max_insert, INFUSER_INSERT_PER_TICK,
            "blazingInfuserRFPerTick is what one insert moves"
        );
        assert_eq!(battery.max_extract, 0, "the infuser gives nothing out");
        assert_eq!(battery.insert_faces, [true; 6], "every face takes FE in");
        assert_eq!(battery.extract_faces, [false; 6]);
    }

    #[test]
    fn the_infusers_store_and_counter_read_back_from_the_compound_it_wrote() {
        let mut saved = compound();
        let state = Infuser {
            energy: 4_321,
            counter: 7,
        };
        write_infuser(&mut saved, &state);
        assert_eq!(read_infuser(&saved), state);
        assert_eq!(saved.get("energy"), Some(&Tag::Int(4_321)));
        assert_eq!(saved.get("counter"), Some(&Tag::Int(7)));
        let mut doctored = compound();
        set_int(&mut doctored, "energy", 999_999);
        assert_eq!(
            read_infuser(&doctored).energy,
            INFUSER_CAPACITY,
            "a doctored store is clamped"
        );
        let mut negative = compound();
        set_int(&mut negative, "energy", -5);
        assert_eq!(read_infuser(&negative).energy, 0);
        assert_eq!(
            read_infuser(&negative).counter,
            INFUSER_COUNTER_START,
            "a save without a counter starts at the field's initialiser"
        );
        let mut wild = compound();
        set_int(&mut wild, "counter", 999);
        assert_eq!(
            read_infuser(&wild).counter,
            INFUSER_COUNTER_START,
            "a doctored counter cannot delay a run forever"
        );
    }

    #[test]
    fn the_infuser_line_is_the_line_the_e2e_asserts() {
        let state = Infuser {
            energy: 4_990,
            counter: 7,
        };
        let line = infuser_line(
            [302, 101, 158],
            &state,
            &InfuserStacks {
                rod: Some(Rod::default()),
                input: Some("rftoolspower:blazing_rod x1"),
                catalyst: Some("minecraft:nether_star x1"),
                output: None,
            },
            9_002,
            Some("n3"),
        );
        assert_eq!(
            line,
            "Blazing Infuser at 302,101,158: 4990/50000 FE (counter 7, steps=64, \
             quality=60000.000000, duration=20.000000, input=rftoolspower:blazing_rod x1, \
             catalyst=minecraft:nether_star x1, output=empty, t=9002 nonce=n3)"
        );
        let empty = infuser_line(
            [302, 101, 158],
            &Infuser::default(),
            &InfuserStacks::default(),
            9_003,
            None,
        );
        assert_eq!(
            empty,
            "Blazing Infuser at 302,101,158: 0/50000 FE (counter 10, steps=-, quality=-, \
             duration=-, input=empty, catalyst=empty, output=empty, t=9003)"
        );
    }

    #[test]
    fn the_infuser_ui_line_is_the_energy_bar_it_draws() {
        assert_eq!(
            infuser_ui_text([302, 101, 190], &[1_234, 1_562], 9_003, Some("n4")),
            "Blazing Infuser GUI at 302,101,190: energy=39488 capacity=49984 t=9003 nonce=n4"
        );
        assert_eq!(
            infuser_ui_text([0, 0, 0], &[], 0, None),
            "Blazing Infuser GUI at 0,0,0: energy=0 capacity=0 t=0",
            "before the first tick the menu has sent no data"
        );
    }

    #[test]
    fn an_infuser_slot_is_named_with_its_count() {
        assert_eq!(
            slot_description("minecraft:nether_star", 3),
            "minecraft:nether_star x3",
            "the catalyst's count is what proves one consumed a run (no slot limit at this pin)"
        );
        assert_eq!(
            slot_description(BLAZING_ROD, 1),
            "rftoolspower:blazing_rod x1"
        );
    }

    #[test]
    fn the_infuser_command_is_declared_at_the_operator_level() {
        let mut commands = Vec::new();
        declare_commands(&mut commands);
        let infuser: Vec<&str> = commands
            .iter()
            .map(|command| command.usage.as_str())
            .filter(|usage| usage.contains("infuser"))
            .collect();
        assert_eq!(
            infuser,
            vec![
                "rftoolspower infuser <pos:block_pos> [nonce:word]",
                "rftoolspower infuserui <pos:block_pos> [nonce:word]",
            ],
            "the readout and the GUI's data slots"
        );
    }

    // Slice 18 — the carried cell recipes must stay the recipes `dimcell_recipe` pins:
    // the data file is what the game crafts from, the runtime spec is what the tests pin.
    #[test]
    fn the_carried_simple_cell_recipe_matches_the_runtime_spec() {
        let json = include_str!("../data/rftoolspower/recipe/dimensionalcell_simple.json");
        let recipe = crate::runtime::dimcell_recipe(crate::runtime::DimTier::Simple)
            .expect("the simple recipe is carried");
        assert!(
            json.contains(recipe.result_id),
            "the result id in the carried recipe: {json}"
        );
        for (item, _) in recipe.ingredients {
            assert!(
                json.contains(item),
                "{item} must be an ingredient of the carried recipe: {json}"
            );
        }
        for row in ["RdR", "qFq"] {
            assert!(
                json.contains(row),
                "pattern row {row} in the carried recipe"
            );
        }
    }

    // Slice 19 — likewise for the coal generator recipe.
    #[test]
    fn the_carried_generator_recipe_matches_the_runtime_spec() {
        let json = include_str!("../data/rftoolspower/recipe/coalgenerator.json");
        let recipe = crate::runtime::generator_recipe();
        assert!(
            json.contains(recipe.result_id),
            "the result id in the carried recipe: {json}"
        );
        for (item, _) in recipe.ingredients {
            assert!(
                json.contains(item),
                "{item} must be an ingredient of the carried recipe: {json}"
            );
        }
        for row in ["cTc", "cFc"] {
            assert!(
                json.contains(row),
                "pattern row {row} in the carried recipe"
            );
        }
    }

    // Slice 20 — likewise for the power monitor recipe.
    #[test]
    fn the_carried_monitor_recipe_matches_the_runtime_spec() {
        let json = include_str!("../data/rftoolspower/recipe/power_monitor.json");
        let recipe = crate::runtime::monitor_recipe();
        assert!(
            json.contains(recipe.result_id),
            "the result id in the carried recipe: {json}"
        );
        for (item, _) in recipe.ingredients {
            assert!(
                json.contains(item),
                "{item} must be an ingredient of the carried recipe: {json}"
            );
        }
        for row in [" P ", "rAr", " R "] {
            assert!(
                json.contains(row),
                "pattern row {row} in the carried recipe"
            );
        }
    }

    // Slice 21 — likewise for the ender monitor recipe.
    #[test]
    fn the_carried_ender_monitor_recipe_matches_the_runtime_spec() {
        let json = include_str!("../data/rftoolspower/recipe/ender_monitor.json");
        let recipe = crate::runtime::ender_monitor_recipe();
        assert!(
            json.contains(recipe.result_id),
            "the result id in the carried recipe: {json}"
        );
        for (item, _) in recipe.ingredients {
            assert!(
                json.contains(item),
                "{item} must be an ingredient of the carried recipe: {json}"
            );
        }
        for row in [" o ", "rAr", "TrT"] {
            assert!(
                json.contains(row),
                "pattern row {row} in the carried recipe"
            );
        }
    }

    // Slice 22 — likewise for the advanced dimensional-cell recipe.
    #[test]
    fn the_carried_advanced_cell_recipe_matches_the_runtime_spec() {
        let json = include_str!("../data/rftoolspower/recipe/dimensionalcell_advanced.json");
        let recipe = crate::runtime::dimcell_recipe(crate::runtime::DimTier::Advanced)
            .expect("the advanced recipe is carried");
        assert!(
            json.contains(recipe.result_id),
            "the result id in the carried recipe: {json}"
        );
        for (item, _) in recipe.ingredients {
            assert!(
                json.contains(item),
                "{item} must be an ingredient of the carried recipe: {json}"
            );
        }
        for row in ["R*R", "*K*"] {
            assert!(
                json.contains(row),
                "pattern row {row} in the carried recipe"
            );
        }
    }

    // Slice 23 — likewise for the cell1 recipe.
    #[test]
    fn the_carried_cell1_recipe_matches_the_runtime_spec() {
        let json = include_str!("../data/rftoolspower/recipe/cell1.json");
        let recipe = crate::runtime::cell1_recipe();
        assert!(
            json.contains(recipe.result_id),
            "the result id in the carried recipe: {json}"
        );
        for (item, _) in recipe.ingredients {
            assert!(
                json.contains(item),
                "{item} must be an ingredient of the carried recipe: {json}"
            );
        }
        for row in ["rKr", "KFK"] {
            assert!(
                json.contains(row),
                "pattern row {row} in the carried recipe"
            );
        }
    }

    // Slice 24 — likewise for the endergenic recipe.
    #[test]
    fn the_carried_endergenic_recipe_matches_the_runtime_spec() {
        let json = include_str!("../data/rftoolspower/recipe/endergenic.json");
        let recipe = crate::runtime::endergenic_recipe();
        assert!(
            json.contains(recipe.result_id),
            "the result id in the carried recipe: {json}"
        );
        for (item, _) in recipe.ingredients {
            assert!(
                json.contains(item),
                "{item} must be an ingredient of the carried recipe: {json}"
            );
        }
        for row in ["dod", "ZFZ"] {
            assert!(
                json.contains(row),
                "pattern row {row} in the carried recipe"
            );
        }
    }

    // Slice 25 — likewise for the power level recipe.
    #[test]
    fn the_carried_powerlevel_recipe_matches_the_runtime_spec() {
        let json = include_str!("../data/rftoolspower/recipe/power_level.json");
        let recipe = crate::runtime::powerlevel_recipe();
        assert!(
            json.contains(recipe.result_id),
            "the result id in the carried recipe: {json}"
        );
        for (item, _) in recipe.ingredients {
            assert!(
                json.contains(item),
                "{item} must be an ingredient of the carried recipe: {json}"
            );
        }
        for row in [" P ", "rAr", " R "] {
            assert!(
                json.contains(row),
                "pattern row {row} in the carried recipe"
            );
        }
    }

    // Slice 29 — likewise for the carried cell3 recipe file.
    #[test]
    fn the_carried_cell3_recipe_matches_the_runtime_spec() {
        let json = include_str!("../data/rftoolspower/recipe/cell3.json");
        let recipe = crate::runtime::cell3_recipe();
        assert!(
            json.contains("rftoolspower:copy_components"),
            "the registered kind names the file type: {json}"
        );
        assert!(
            json.contains(recipe.result_id),
            "the result id in the carried recipe: {json}"
        );
        for (item, _) in recipe.ingredients {
            assert!(
                json.contains(item),
                "{item} must be an ingredient of the carried recipe: {json}"
            );
        }
        for row in ["rKr", "KPK"] {
            assert!(
                json.contains(row),
                "pattern row {row} in the carried recipe"
            );
        }
    }

    // Slice 28 — the carried cell2 recipe file the registered kind reads.
    #[test]
    fn the_carried_cell2_recipe_matches_the_runtime_spec() {
        let json = include_str!("../data/rftoolspower/recipe/cell2.json");
        let recipe = crate::runtime::cell2_recipe();
        assert!(
            json.contains("rftoolspower:copy_components"),
            "the registered kind names the file type: {json}"
        );
        assert!(
            json.contains(recipe.result_id),
            "the result id in the carried recipe: {json}"
        );
        for (item, _) in recipe.ingredients {
            assert!(
                json.contains(item),
                "{item} must be an ingredient of the carried recipe: {json}"
            );
        }
        for row in ["rKr", "KPK"] {
            assert!(
                json.contains(row),
                "pattern row {row} in the carried recipe"
            );
        }
    }

    // Slice 27 — likewise for the power core 2 recipe.
    #[test]
    fn the_carried_powercore2_recipe_matches_the_runtime_spec() {
        let json = include_str!("../data/rftoolspower/recipe/power_core2.json");
        let recipe = crate::runtime::powercore2_recipe();
        assert!(
            json.contains(recipe.result_id),
            "the result id in the carried recipe: {json}"
        );
        for (item, _) in recipe.ingredients {
            assert!(
                json.contains(item),
                "{item} must be an ingredient of the carried recipe: {json}"
            );
        }
        for row in ["ses", "rRr", "srs"] {
            assert!(
                json.contains(row),
                "pattern row {row} in the carried recipe"
            );
        }
    }

    #[test]
    fn the_carried_normal_cell_recipe_matches_the_runtime_spec() {
        let json = include_str!("../data/rftoolspower/recipe/dimensionalcell.json");
        let recipe = crate::runtime::dimcell_recipe(crate::runtime::DimTier::Normal)
            .expect("the normal recipe is carried");
        assert!(
            json.contains(recipe.result_id),
            "the result id in the carried recipe: {json}"
        );
        for (item, _) in recipe.ingredients {
            assert!(
                json.contains(item),
                "{item} must be an ingredient of the carried recipe: {json}"
            );
        }
    }
}
