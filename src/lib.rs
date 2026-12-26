//! Nature's Aura for Horizon — slice 1: the aura loop as one `impl Hooks` and two Parts.
//!
//! Ported from Nature's Aura 41.10 (Ellpeck/NaturesAura, MIT); see `FINDINGS.md` for the
//! behaviour read from the jar and the upstream repository, and `notes.md` for the hook map,
//! the gaps and the migration to the SDK format.
//!
//! The generator blocks are **block entities**, so their moments are Parts attached to
//! the types this mod declares, not global hooks: the aura bloom fills 150,000 aura at the
//! emptiest drain spot in radius 35 once, when it appears; the moss generator strips moss from
//! one block in its range-2 cube every 20 ticks and generates 5,000 aura for it unless the
//! radius-35 area is at the 2,000,000 cap without a limit remover below (the block converts
//! either way); the flower generator consumes one small flower in its range-3/±1 box every 10 ticks
//! and generates its diminished amount (25,000 less 100 per recent consumption of the same flower)
//! under the same cap and Overworld rule, removing the flower either way; the oak generator
//! downgrades a fancy-oak sapling growth within 10 blocks through the grow hook and queues it,
//! then generates 100,000 aura on its tick when the grown position holds a log, under the same
//! cap (the tree itself is never touched); the nature's altar checks its 9x4x9
//! multiblock, pulls 300 aura a tick out of the area it stands in (only in the Overworld and
//! the Nether, as upstream's `IAuraType` says), spends it on one of the three catalyst-free
//! transmutations and puts the result in its one slot. The altar's click is a block Part
//! (`use_item_on`/`use_without_item`), and the `/naturesaura` commands are the port's
//! harness surface; at a positive spot whose radius-30 area reaches 1,500,000 the
//! plant-boost effect bonemeals plants near it through `LevelRef::bone_meal` and drains
//! 3,500 aura per valid growth from the fullest spot in radius 25 (Overworld only);
//! at a negative spot the replenishing effect drains the nearest ancient leaves'
//! passive container within radius 25 by 500 aura back into the spot (Overworld only);
//! in the Nether, at a negative spot whose radius-50 area is negative, the
//! nether-decay effect degrades glowstone to netherrack, nylium and netherrack
//! to soul soil, and soul soil to soul sand (its fire branch has no public pin
//! helper and is not ported); every 40 ticks, at a negative spot whose
//! radius-85 area is at most -5,000,000, the explosion effect sets off a
//! surface blast at the spot column through `LevelRef::explode` (strength
//! one per 5,000,000 of area debt capped at 5, reach one per 200,000 capped
//! at 100, chance-gated until the debt reaches 27,800,000); every 100 ticks, at a negative spot whose
//! radius-50 area is not positive, the breathless effect gives every living
//! entity in the inflated box (reach |area|/50000 capped at 75, amplifier
//! one per 2,500,000 of area debt capped at 3) 300 ticks of breathlessness,
//! which stings for 1 magic damage on its period ticks; every 100 ticks, at a negative spot whose
//! radius-50 area is not positive, the anger effect sets every neutral mob in the
//! inflated box (reach |area|/50000 capped at 75) on the nearest player within 25
//! blocks through `MobRef::set_target`; every effect second, at a spot of at least
//! 100,000 whose radius-20 area reaches 1,500,000, the cache-recharge effect stores
//! `ceil(area/250/spotCount)` aura into each player in the inflated box's aura
//! cache, draining the same from the spot; every 200 ticks, at a positive spot
//! whose radius-30 area reaches 1,500,000, an aged egg under an active animal
//! powder hatches into a baby chicken for 2,000 aura from the fullest spot in
//! radius 35 (its breed branch has no pin love write and is not ported); every 40 ticks, at a
//! positive spot whose radius-30 area exceeds 2,000,000, the ore-spawn effect turns stone under
//! an active ore_spawn powder into a weighted first member of the game's merged
//! `c:ores` block tags, draining `(20000 - 2*weight) * 2` from the fullest spot in
//! radius 30 of the ore — in the Nether the same pass requires netherrack
//! and reads the `NETHER_ORES` families; every 40 ticks in the Nether, at a
//! positive spot whose radius-30 area reaches 1,500,000, the nether-grass
//! growth effect turns an open-topped netherracks-tag block into the mod's
//! nether grass for exactly 500 aura from the fullest spot in radius 25,
//! unless an active nether_grass powder inhibits that cell; the nether grass
//! block's own random tick decays a covered cell (the block above it
//! face-sturdy down) to netherrack, and bone meal on an open-topped nether
//! grass is always valid and spreads grass blocks into the air above
//! neighbouring nether grass, a decayed leaves block vanishes to air
//! on a random tick, and an ancient leaves whose container stands empty
//! becomes decayed leaves on its random tick; every 200 ticks the
//! balance effect moves a fiftieth of any spot of at least 100,000 aura into the deepest indebted
//! spot in its radius, in every dimension, conserving the area's aura; and
//! the spread effect moves 72% of any spot of at least 500,000 whose
//! radius-25 area deviates by at least 1,000,000 toward the emptiest or
//! fullest of the six spots 15 blocks out, propagating the spread origin
//! that bounds how far aura travels before a positive spot fizzles out.
//! The chunk aura store is a typed attachment on the chunk.
//!
//! The numbers, and every rule that decides aura, live in [`runtime`], which has no
//! `mod_api` type and is unit-tested by `cargo test` alone.

pub mod runtime;

use std::array;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use mod_api::{
    self, ActiveEffect, ApplyEffectTickEvent, AttachmentCodec, AttachmentError, AttachmentType,
    AttackEntityEvent, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTicksEvent, BlockFace, BlockGrowFeatureEvent, BlockKey, BlockPart, BlockPos,
    BlockShapeKind, BlockState, BlockUpdateFlags, ClientHost, Command, CommandArgumentValue,
    CommandSource, Component, ComponentTypesEvent, Compound, Direction, DispenseItemEvent,
    Dispensed, EffectKey, EntityPart, EntityPartState, ExplosionInteraction, ExplosionSettings,
    Flow, GeneralEntityCategory, GeneralEntityTickEvent, GeneralSavePolicy, Heightmap, Hooks, Host,
    HostSide, HostTransaction, Identifier, InteractionResult, InventoryTickEvent,
    IsBonemealSuccessEvent, IsValidBonemealTargetEvent, ItemKey, ItemPart, ItemPlace, ItemResource,
    ItemStack, ItemTintSourceEvent, LevelDimension, LevelHost, LevelRandomHost, LevelRef,
    LevelSide, LevelTicksHost, LevelWriteHost, ModBlockEntityView, ModContainer,
    NeighborChangedEvent, PerformBonemealEvent, RandomSource, RandomTickEvent,
    RegisterBlockTintSourcesEvent, RegisterCommandsEvent, RegisterItemTintSourcesEvent, Registrar,
    RegistrationContext, RunModCommandEvent, ServerHost, ServerTickEvent, ServerTickPhase,
    ShouldApplyEffectTickThisTickEvent, SoundSource, SpawnReason, StateForPlacementEvent,
    SupportType, Tag, Text, TintLayer, UpdateShapeEvent, UseItemEvent, UseItemOnEvent, UseOnEvent,
    UseWithoutItemEvent, VanillaTint,
};
use runtime::{
    ALTAR_CATALYST_OFFSETS, ALTAR_CHECK_TICKS, ALTAR_MAX_AURA, ALTAR_RADIUS, ALTAR_RECIPES,
    ANCIENT_LEAVES_AURA, ANGER_RADIUS, ANIMAL_DRAIN_RADIUS, ANIMAL_MAX_ANIMALS, ANIMAL_RADIUS,
    AURA_BOTTLE_DRAIN, AURA_BOTTLE_ITEM, AURA_BOTTLE_RADIUS, AURA_CACHE_MAX, Altar, AltarPart,
    BLOOM_GENERATED_AURA, BREATHLESS_DURATION, BREATHLESS_RADIUS, BottleFill,
    CACHE_RECHARGE_RADIUS, ChunkAura, DEFAULT_AURA, DIRT_TAG, EXPLOSION_RADIUS,
    FLOWER_GENERATOR_TICKS, FlowerConsumed, GENERATE_RADIUS, GOLD_POWDER, GRASS_DIE_RADIUS,
    GoldPowderNeighbour, LEAVES_TAG, LEVEL_ADMINS, LOGS_TAG, MOSS_GENERATOR_AURA,
    MOSS_GENERATOR_TICKS, NETHER_DECAY_RADIUS, NETHER_GRASS_BONEMEAL_ATTEMPTS,
    NETHER_GRASS_DECAY_TARGET, NETHER_GRASS_GROW_COST, NETHER_GRASS_GROW_DRAIN_RADIUS,
    NETHER_GRASS_GROW_RADIUS, NETHER_RACKS_TAG, NYLIUM_TAG, OAK_GENERATOR_AURA,
    ORE_SPAWN_DRAIN_RADIUS, ORE_SPAWN_RADIUS, OakQueue, PLANT_BOOST_COST, PLANT_BOOST_DRAIN_RADIUS,
    PLANT_BOOST_RADIUS, POWDER_EFFECTS, PowderEntry, PowderStore, REBOTTLING_BOTTLE_ITEM,
    REPLENISH_RADIUS, RechargeTarget, SMALL_FLOWERS_TAG, SPREAD_AREA_RADIUS,
    SPREAD_MAX_INSTALLMENTS, SPREAD_TARGET_RADIUS, UNIT_OFFSETS, VACUUM_BOTTLE_ITEM,
    altar_complete, altar_input, altar_parts, altar_recipe, ancient_leaves_empty_decays, anger,
    anger_target_player, animal, animal_due, aura_bottle_fill, aura_bottle_tint,
    aura_type_for_dimension, balance_amount, balance_due, balance_radius, balance_search_radius,
    breathless, breathless_due, breathless_should_tick, cache_pick, cache_recharge,
    cache_repair_pick, cache_store, can_generate, collision_is_full_cube,
    decayed_leaves_decay_decays, explosion, explosion_due, explosion_target, fill_container,
    flower_diminished, flower_targets, gold_powder_side, gold_powder_survives, gold_powder_tint,
    golden_leaves_converts, golden_leaves_direction, golden_leaves_distance,
    golden_leaves_next_stage, golden_leaves_persistent, grass_die, grass_die_replacement,
    grass_die_targets, hatch_ready, is_neutral_mob, is_sapling_block, may_inspect, moss_targets,
    nether_decay, nether_decay_replacement, nether_decay_targets, nether_grass_bonemeal_valid,
    nether_grass_collision_is_full, nether_grass_decay_decays, nether_grass_grow,
    nether_grass_grow_converts, nether_grass_grow_due, nether_grass_grow_targets,
    nether_grass_is_air, nether_grass_spread_places, nether_grass_walk_continues,
    oak_generator_search, oak_replacement, ore_branch, ore_drain, ore_pick, ore_roll, ore_spawn,
    ore_spawn_due, ore_targets, plant_boost, plant_boost_exempt, plant_boost_targets, pos_as_long,
    pos_of_long, recharge_rule, recipe_at, replenish_pick, spread_choice, spread_fizzles,
    spread_gate, spread_installment, spread_offsets, spread_origin_for, transfer_is_complete,
};

/// The aura bloom (`BlockAuraBloom("aura_bloom", …)`).
const BLOOM: &str = "naturesaura:aura_bloom";
/// The nature's altar (`BlockNatureAltar`).
const ALTAR: &str = "naturesaura:nature_altar";
/// The moss generator (`BlockMossGenerator`, the Swamp Homi).
const MOSS_GENERATOR: &str = "naturesaura:moss_generator";
/// The flower generator (`BlockFlowerGenerator`).
const FLOWER_GENERATOR: &str = "naturesaura:flower_generator";
/// The oak generator (`BlockOakGenerator`, the Canopy Diminisher).
const OAK_GENERATOR: &str = "naturesaura:oak_generator";
/// The ancient leaves (`BlockAncientLeaves`): upstream's only
/// `ISpotDrainable` block entity, a passive aura container the replenishing
/// effect drains; its saved container key is also `aura`
/// (`BasicAuraContainer.writeNBT`).
const ANCIENT_LEAVES: &str = "naturesaura:ancient_leaves";
/// The nether grass (`BlockNetherGrass`): its random tick decays a covered
/// cell to netherrack (the Part below), and grass death's last arm and the
/// growth effect convert to and from it.
const NETHER_GRASS: &str = "naturesaura:nether_grass";
/// The decayed leaves (`BlockDecayedLeaves`): its random tick turns it to air.
const DECAYED_LEAVES: &str = "naturesaura:decayed_leaves";
/// The golden leaves (`BlockGoldenLeaves extends LeavesBlock`): its random
/// tick steps its `stage` up and, past stage 1, converts a neighbouring leaf.
const GOLDEN_LEAVES: &str = "naturesaura:golden_leaves";
/// The gold fiber (`ItemGoldFiber`): its use on a leaf converts it to golden
/// leaves and spends one fiber (the Part below).
const GOLD_FIBER: &str = "naturesaura:gold_fiber";
/// The generator limit remover (`BlockGeneratorLimitRemover`, the Creational
/// Catalyst): only its presence directly below a generator is gameplay.
const LIMIT_REMOVER: &str = "naturesaura:generator_limit_remover";
/// The breathless mob effect (`ModPotions.BREATHLESS`, declared in content as
/// harmful with colour 0; its tick behaviour is the two effect hooks below).
const BREATHLESS_ID: &str = "naturesaura:breathless";
/// The aura cache (`ModItems.AURA_CACHE`): the container item the
/// cache-recharge effect fills (`ItemAuraContainer` at 400,000 max). The
/// trove is not carried (`blocked(no-carried-naturesaura:aura_trove)`).
const AURA_CACHE: &str = "naturesaura:aura_cache";
/// The aura container component (`ItemAuraContainer.Data.TYPE`, registered as
/// `naturesaura:aura_data`): a record `{aura_amount: int}` on the stack.
const AURA_DATA: &str = "naturesaura:aura_data";
/// The component value's one key (`Data.CODEC`'s `aura_amount` field).
const AURA_AMOUNT_KEY: &str = "aura_amount";
/// The bottle's component (`ItemAuraBottle.Data.TYPE`, registered as
/// `naturesaura:aura_bottle_data`): a record `{aura_type: string}`.
const AURA_BOTTLE_DATA: &str = "naturesaura:aura_bottle_data";
/// The bottle's item tint source id (`naturesaura:aura_bottle`), declared by
/// `register_item_tint_sources` and named at tint index 1 of the carried
/// `assets/naturesaura/items/aura_bottle.json` model.
const AURA_BOTTLE_TINT_SOURCE: &str = "naturesaura:aura_bottle";
/// The component value's one key (`Data.CODEC`'s `auraType` field).
const AURA_TYPE_KEY: &str = "aura_type";

/// The aura a container stack holds, as the `naturesaura:aura_data` component:
/// upstream's `Data(int auraAmount)` record, encoded as its codec's compound.
/// An absent or malformed component reads as empty, upstream's answer for a
/// stack that never had the component set.
struct AuraData;

impl Component for AuraData {
    type Value = i32;

    fn id(&self) -> &str {
        AURA_DATA
    }

    fn decode(&self, value: &Tag) -> Option<i32> {
        match value {
            Tag::Compound(data) => int_of(data, AURA_AMOUNT_KEY),
            _ => None,
        }
    }

    fn encode(&self, value: i32) -> Tag {
        let mut data = Compound::new();
        data.insert(AURA_AMOUNT_KEY.into(), Tag::Int(value));
        Tag::Compound(data)
    }
}

/// The aura type an aura bottle stack carries, as the
/// `naturesaura:aura_bottle_data` component: upstream's `Data(String auraType)`
/// record, encoded as its codec's compound. An absent or malformed component
/// reads as none (upstream's `getType` answers `TYPE_OTHER` then, which no altar
/// recipe names, so the `breath` row stays unreachable without the end type).
struct AuraBottleData;

impl Component for AuraBottleData {
    type Value = String;

    fn id(&self) -> &str {
        AURA_BOTTLE_DATA
    }

    fn decode(&self, value: &Tag) -> Option<String> {
        match value {
            Tag::Compound(data) => match tag(data, AURA_TYPE_KEY) {
                Some(Tag::String(aura_type)) => Some(aura_type.to_string_lossy()),
                _ => None,
            },
            _ => None,
        }
    }

    fn encode(&self, value: String) -> Tag {
        let mut data = Compound::new();
        data.insert(AURA_TYPE_KEY.into(), Tag::String(value.as_str().into()));
        Tag::Compound(data)
    }
}

/// The effect powder item (`ModItems.EFFECT_POWDER`): one item whose stacks
/// carry the effect in the component below, the count becoming the placed
/// powder's range.
const EFFECT_POWDER_ITEM: &str = "naturesaura:effect_powder";
/// The inhibitor carrier entity type (`ModEntities.EFFECT_INHIBITOR`): a plain
/// 1x1 entity. At this pin it is a mod-declared general entity type; its row
/// keeps still where it is placed, as upstream's `Entity.tick` does.
const EFFECT_INHIBITOR: &str = "naturesaura:effect_inhibitor";
/// The powder component (`ItemEffectPowder.Data.TYPE`, registered as
/// `naturesaura:effect_powder_data`): a record `{effect: string}`.
const EFFECT_POWDER_DATA: &str = "naturesaura:effect_powder_data";
/// The component value's one key (`Data.CODEC`'s `effect` field).
const EFFECT_KEY: &str = "effect";
/// The carrier type's path in its own namespace, for the declaration.
const INHIBITOR_PATH: &str = "effect_inhibitor";

/// The effect a powder stack carries, as the `naturesaura:effect_powder_data`
/// component: upstream's `Data(String effect)` record, encoded as its codec's
/// compound. An absent or malformed component reads as none, upstream's
/// `getEffect` answer for a stack that never had one set.
struct EffectPowderData;

impl Component for EffectPowderData {
    type Value = String;

    fn id(&self) -> &str {
        EFFECT_POWDER_DATA
    }

    fn decode(&self, value: &Tag) -> Option<String> {
        match value {
            Tag::Compound(data) => match tag(data, EFFECT_KEY) {
                Some(Tag::String(effect)) => Some(effect.to_string_lossy()),
                _ => None,
            },
            _ => None,
        }
    }

    fn encode(&self, value: String) -> Tag {
        let mut data = Compound::new();
        data.insert(EFFECT_KEY.into(), Tag::String(value.as_str().into()));
        Tag::Compound(data)
    }
}

/// The effect powder item's key, requested once at registration: retrieval
/// builds its drop stack from it.
static POWDER_ITEM_KEY: OnceLock<ItemKey> = OnceLock::new();

/// Running serial for minted carrier UUIDs (see the placement path): each
/// placement takes the next value, mixed into the placing player's uuid.
static POWDER_SERIAL: AtomicU64 = AtomicU64::new(0);

/// The block entity types this mod declares, one per block, in its own namespace.
const BLOOM_TYPE: &str = "aura_bloom";
const ALTAR_TYPE: &str = "nature_altar";
const MOSS_TYPE: &str = "moss_generator";
const FLOWER_TYPE: &str = "flower_generator";
const OAK_TYPE: &str = "oak_generator";
const ANCIENT_TYPE: &str = "ancient_leaves";

/// The altar's one item slot (`ItemStackHandlerNA(1, this, true)`).
const ALTAR_SLOT: u32 = 0;
const SLOT_COUNT: usize = 1;

/// The altar's saved keys (`BlockEntityNatureAltar.writeNBT`, plus the cached multiblock
/// answer, which upstream keeps as `complete`).
const KEY_AURA: &str = "aura";
const KEY_TIMER: &str = "timer";
const KEY_RECIPE: &str = "recipe";
const KEY_COMPLETE: &str = "complete";
/// The bloom's saved flag (`BlockEntityAuraBloom.just_generated`).
const KEY_JUST_GENERATED: &str = "just_generated";
/// The flower generator's saved counters (`consumed_recently`).
const KEY_CONSUMED_RECENTLY: &str = "consumed_recently";
/// `recipe = -1` and `complete = -1` in a fresh block entity: not decided yet.
const UNSET: i32 = -1;

/// The registration keys, so a hot tick compares block identity instead of allocating a
/// string per block read. Registration runs before any hook.
static BLOOM_KEY: OnceLock<BlockKey> = OnceLock::new();
static ALTAR_KEY: OnceLock<BlockKey> = OnceLock::new();
/// The ancient leaves' key, so the replenishing pass compares block identity
/// while filtering the enumerated block entities.
static ANCIENT_KEY: OnceLock<BlockKey> = OnceLock::new();
/// Every altar recipe's output item, resolved once at load: the altar's tick needs an
/// `ItemKey` to put in its slot, while [`runtime`] names items by id only. The assert in
/// `register` keeps this count equal to `ALTAR_RECIPES.len()`.
const RECIPE_COUNT: usize = 36;
static RECIPE_OUTPUTS: OnceLock<[ItemKey; RECIPE_COUNT]> = OnceLock::new();
/// The breathless effect's key, requested once at registration: the tick
/// hooks compare it per event instead of resolving the id each time.
static BREATHLESS_KEY: OnceLock<EffectKey> = OnceLock::new();
/// The nether grass block's key, requested once at registration: the decay
/// Part compares it per random tick instead of resolving the id each time.
static NETHER_GRASS_KEY: OnceLock<BlockKey> = OnceLock::new();
/// The aura bottle's key, resolved once at registration: a fill builds its
/// result stack from it.
static AURA_BOTTLE_KEY: OnceLock<ItemKey> = OnceLock::new();
/// The vacuum bottle's key: the heavy-debt fill's result.
static VACUUM_BOTTLE_KEY: OnceLock<ItemKey> = OnceLock::new();
/// The empty glass bottle's key: the dispenser behaviour is registered on it,
/// and it is the drop when no fill is made.
static GLASS_BOTTLE_KEY: OnceLock<ItemKey> = OnceLock::new();
/// The coin upstream draws from an unseeded `Random` in
/// `shouldApplyEffectTickThisTick`; the port advances a splitmix64 counter
/// instead (a recorded deviation: the period rule is exact, the coin
/// sequence is the port's own).
static BREATHLESS_COIN: AtomicU64 = AtomicU64::new(0x2545_F491_4F6C_DD1D);

/// The chance draw upstream makes from `level.random` in
/// `ExplosionEffect.calcValues` (`nextInt(chance) == 0`); the port advances
/// its own splitmix64 counter (breathless precedent). The runtime rule only
/// consults it while `chance > 1`.
static EXPLOSION_COIN: AtomicU64 = AtomicU64::new(0xA076_1D64_78BD_642F);

/// One pseudo-random coin flip for the explosion chance gate.
fn explosion_coin() -> bool {
    let mut z = EXPLOSION_COIN
        .fetch_add(0x9E37_79B9_7C15, Ordering::Relaxed)
        .wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) >> 63 == 1
}

/// One pseudo-random coin flip for the breathless effect tick.
fn breathless_coin() -> bool {
    let mut z = BREATHLESS_COIN
        .fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed)
        .wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) >> 63 == 1
}

// ---------------------------------------------------------------------------
// The chunk aura store (a typed attachment)
// ---------------------------------------------------------------------------

/// The drain spots of a chunk, saved as `AuraChunk.serializeNBT` saves them
/// (`{drain_spots: [{pos, amount}]}`), here as `{spots: [{x, y, z, amount}]}` because the
/// package writes NBT compounds, not packed longs.
///
/// `sync: false`: the aura is a server-side fact; the slice has no client HUD that shows it
/// (upstream sends `PacketAuraChunk`; that is a later slice).
static AURA: AttachmentType<ChunkAura> = AttachmentType {
    namespace: "naturesaura",
    name: "aura",
    default: ChunkAura::new,
    codec: Some(AttachmentCodec {
        encode: encode_aura,
        decode: decode_aura,
    }),
    copy_on_death: false,
    sync: false,
};

fn encode_aura(chunk: &ChunkAura) -> Result<Compound, AttachmentError> {
    let spots = chunk
        .spots()
        .map(|(pos, amount)| {
            let mut spot = Compound::new();
            write_int(&mut spot, "x", pos[0]);
            write_int(&mut spot, "y", pos[1]);
            write_int(&mut spot, "z", pos[2]);
            write_int(&mut spot, "amount", amount);
            // `DrainSpot.serializeNBT`: the origin rides only when present.
            if let Some(origin) = chunk.original_at(pos) {
                write_long(&mut spot, "original_spread_pos", pos_as_long(origin));
            }
            Tag::Compound(spot)
        })
        .collect();
    let mut out = Compound::new();
    out.insert("spots".into(), Tag::List(spots));
    Ok(out)
}

fn decode_aura(data: &Compound) -> Result<ChunkAura, AttachmentError> {
    let Some(Tag::List(list)) = tag(data, "spots") else {
        return Ok(ChunkAura::new());
    };
    let mut spots = Vec::with_capacity(list.len());
    for entry in list {
        let Tag::Compound(spot) = entry else {
            return Err(AttachmentError::Decode);
        };
        let (Some(x), Some(y), Some(z), Some(amount)) = (
            int_of(spot, "x"),
            int_of(spot, "y"),
            int_of(spot, "z"),
            int_of(spot, "amount"),
        ) else {
            return Err(AttachmentError::Decode);
        };
        // `DrainSpot(CompoundTag)`: an absent `original_spread_pos` is no origin.
        let origin = long_of(spot, "original_spread_pos").map(pos_of_long);
        spots.push(([x, y, z], amount, origin));
    }
    Ok(ChunkAura::from_saved(spots))
}

// ---------------------------------------------------------------------------
// The effect-powder store and carrier state (typed attachments)
// ---------------------------------------------------------------------------

/// What one carrier entity remembers (`EntityEffectInhibitor`'s synced
/// INHIBITED_EFFECT and AMOUNT): the effect it carries and its range, the
/// placed stack's count. The empty state is a carrier nobody configured —
/// its tick contributes nothing, upstream's `""` effect with amount 0.
#[derive(Clone, Debug, PartialEq, Eq, mod_api::Wire)]
struct PowderState {
    effect: String,
    amount: i32,
}

fn powder_state_default() -> PowderState {
    PowderState {
        effect: String::new(),
        amount: 0,
    }
}

/// The carrier's saved state (`addAdditionalSaveData`: effect/amount), kept
/// on the entity holder so it survives the row's save and reload.
/// `sync: false`: the client renderer is not ported.
static POWDER_STATE: AttachmentType<PowderState> = AttachmentType {
    namespace: "naturesaura",
    name: "effect_powder_state",
    default: powder_state_default,
    codec: Some(AttachmentCodec {
        encode: encode_powder_state,
        decode: decode_powder_state,
    }),
    copy_on_death: false,
    sync: false,
};

fn encode_powder_state(state: &PowderState) -> Result<Compound, AttachmentError> {
    let mut out = Compound::new();
    out.insert(EFFECT_KEY.into(), Tag::String(state.effect.as_str().into()));
    write_int(&mut out, "amount", state.amount);
    Ok(out)
}

fn decode_powder_state(data: &Compound) -> Result<PowderState, AttachmentError> {
    let effect = match tag(data, EFFECT_KEY) {
        Some(Tag::String(effect)) => effect.to_string_lossy(),
        _ => String::new(),
    };
    Ok(PowderState {
        effect,
        amount: int_of(data, "amount").unwrap_or(0),
    })
}

/// The per-level powder store (`LevelData.effectPowders`), saved as
/// `{powders: [{uuid, effect, x, y, z, amount}]}` here because the package
/// writes NBT compounds: the uuid keys each carrier's one entry, doubles
/// ride as their bit patterns.
static POWDERS: AttachmentType<PowderStore> = AttachmentType {
    namespace: "naturesaura",
    name: "effect_powders",
    default: PowderStore::new,
    codec: Some(AttachmentCodec {
        encode: encode_powders,
        decode: decode_powders,
    }),
    copy_on_death: false,
    sync: false,
};

fn encode_powders(store: &PowderStore) -> Result<Compound, AttachmentError> {
    let entries = store
        .entries()
        .iter()
        .map(|entry| {
            let mut saved = Compound::new();
            let uuid = format!("{:032x}", entry.uuid);
            saved.insert("uuid".into(), Tag::String(uuid.as_str().into()));
            saved.insert(EFFECT_KEY.into(), Tag::String(entry.effect.as_str().into()));
            for (axis, key) in [(0, "x"), (1, "y"), (2, "z")] {
                saved.insert(key.into(), Tag::Double(entry.eye[axis].to_bits()));
            }
            write_int(&mut saved, "amount", entry.amount);
            Tag::Compound(saved)
        })
        .collect();
    let mut out = Compound::new();
    out.insert("powders".into(), Tag::List(entries));
    Ok(out)
}

fn decode_powders(data: &Compound) -> Result<PowderStore, AttachmentError> {
    let Some(Tag::List(list)) = tag(data, "powders") else {
        return Ok(PowderStore::new());
    };
    let mut store = PowderStore::new();
    for entry in list {
        let Tag::Compound(saved) = entry else {
            return Err(AttachmentError::Decode);
        };
        let (Some(Tag::String(uuid)), Some(Tag::String(effect)), Some(amount)) = (
            tag(saved, "uuid"),
            tag(saved, EFFECT_KEY),
            int_of(saved, "amount"),
        ) else {
            return Err(AttachmentError::Decode);
        };
        let Ok(uuid) = u128::from_str_radix(&uuid.to_string_lossy(), 16) else {
            return Err(AttachmentError::Decode);
        };
        let mut eye = [0.0; 3];
        for (axis, key) in [(0, "x"), (1, "y"), (2, "z")] {
            match tag(saved, key) {
                Some(Tag::Double(bits)) => eye[axis] = f64::from_bits(*bits),
                _ => return Err(AttachmentError::Decode),
            }
        }
        store.upsert(PowderEntry {
            uuid,
            effect: effect.to_string_lossy(),
            eye,
            amount,
        });
    }
    Ok(store)
}

/// The inhibitor carrier's Part: its tick keeps the level store current
/// (upstream's `powderListDirty` refresh in `tick()`), one upsert by uuid
/// per tick. The eye position is the row's position raised by its height:
/// the carrier is a 1x1 plain entity, whose eye height is its height.
struct InhibitorPart;

#[mod_api::horizon_part]
impl EntityPart for InhibitorPart {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        powder_tick(host, event.entity);
    }
}

impl EntityPartState for InhibitorPart {
    type Data = PowderState;

    const DATA: &'static AttachmentType<PowderState> = &POWDER_STATE;
}

/// One carrier tick: refresh its store entry from its state and position.
/// A carrier with no configured effect contributes nothing.
fn powder_tick(host: &mut dyn ServerHost, entity: mod_api::EntityRef) {
    let Ok(Some(state)) = InhibitorPart::state_existing(&*host, entity) else {
        return;
    };
    if state.effect.is_empty() || state.amount <= 0 {
        return;
    }
    let (Some(mut at), Some(uuid)) = (entity.position(&*host), entity.uuid(host)) else {
        return;
    };
    at[1] += 1.0;
    let Ok(mut store) = POWDERS.get(host.attachments(), mod_api::Holder::Level) else {
        return;
    };
    store.upsert(PowderEntry {
        uuid,
        effect: state.effect,
        eye: at,
        amount: state.amount,
    });
    let _ = POWDERS.set(host.attachments(), mod_api::Holder::Level, store);
}

/// Whether `effect`'s powder is active at `pos` in the level currently in
/// place (`InternalHooks.isEffectPowderActive`): the store lookup the
/// inhibition checks share.
fn powder_active_at(host: &mut dyn ServerHost, effect: &str, pos: [i32; 3]) -> bool {
    POWDERS
        .get_existing(host.attachments(), mod_api::Holder::Level)
        .ok()
        .flatten()
        .is_some_and(|store| store.active(effect, pos))
}

/// The chunks a block position and radius touch, in a stable order.
fn chunks_in_radius(center: [i32; 3], radius: i32) -> Vec<[i32; 2]> {
    let (x0, x1) = (center[0] - radius, center[0] + radius);
    let (z0, z1) = (center[2] - radius, center[2] + radius);
    let mut chunks = Vec::new();
    for cx in (x0 >> 4)..=(x1 >> 4) {
        for cz in (z0 >> 4)..=(z1 >> 4) {
            chunks.push([cx, cz]);
        }
    }
    chunks
}

/// The store of one chunk, if it has one. A chunk nobody has written holds no spots, which
/// is different from an empty store only in that reading it must not create a save entry.
fn store_of(host: &mut dyn ServerHost, chunk: [i32; 2]) -> Option<ChunkAura> {
    AURA.get_existing(host.attachments(), mod_api::Holder::Chunk(chunk))
        .ok()
        .flatten()
}

/// The aura of the area: the base [`DEFAULT_AURA`] plus every drain spot within `radius`
/// (`InternalHooks.getAuraInArea`). Chunks that are not loaded hold no spots, so they add
/// nothing.
fn area_aura(host: &mut dyn ServerHost, center: [i32; 3], radius: i32) -> i32 {
    let mut spots = 0i32;
    for chunk in chunks_in_radius(center, radius) {
        let Some(store) = store_of(host, chunk) else {
            continue;
        };
        spots = spots.saturating_add(store.sum_in(center, radius));
    }
    DEFAULT_AURA.saturating_add(spots)
}

/// The area's spot sum and count in one walk, for the readout.
fn area_spots(host: &mut dyn ServerHost, center: [i32; 3], radius: i32) -> (i32, usize) {
    let (mut sum, mut count) = (0i32, 0usize);
    for chunk in chunks_in_radius(center, radius) {
        let Some(store) = store_of(host, chunk) else {
            continue;
        };
        sum = sum.saturating_add(store.sum_in(center, radius));
        count += store.count_in(center, radius);
    }
    (sum, count)
}

/// The sum of the positive spots in radius, for the balance effect's
/// `positiveAura` (`getSpotsInArea` over `otherSpot > 0`).
fn positive_spots(host: &mut dyn ServerHost, center: [i32; 3], radius: i32) -> i32 {
    let mut sum = 0i32;
    for chunk in chunks_in_radius(center, radius) {
        let Some(store) = store_of(host, chunk) else {
            continue;
        };
        sum = sum.saturating_add(store.positive_sum_in(center, radius));
    }
    sum
}

/// The fullest spot in radius (`getHighestAuraDrainSpot`), if any holds aura.
fn highest_spot(host: &mut dyn ServerHost, center: [i32; 3], radius: i32) -> Option<[i32; 3]> {
    let mut best: Option<([i32; 3], i32)> = None;
    for chunk in chunks_in_radius(center, radius) {
        let Some(store) = store_of(host, chunk) else {
            continue;
        };
        if let Some(candidate) = store.highest_in(center, radius)
            && best.is_none_or(|(_, amount)| candidate.1 > amount)
        {
            best = Some(candidate);
        }
    }
    best.map(|(pos, _)| pos)
}

/// The most indebted spot in radius (`getLowestAuraDrainSpot`), if any is in debt.
fn lowest_spot(host: &mut dyn ServerHost, center: [i32; 3], radius: i32) -> Option<[i32; 3]> {
    let mut best: Option<([i32; 3], i32)> = None;
    for chunk in chunks_in_radius(center, radius) {
        let Some(store) = store_of(host, chunk) else {
            continue;
        };
        if let Some(candidate) = store.lowest_in(center, radius)
            && best.is_none_or(|(_, amount)| candidate.1 < amount)
        {
            best = Some(candidate);
        }
    }
    best.map(|(pos, _)| pos)
}

/// Drains one spot (`IAuraChunk.drainAura(pos, amount)`), answering what moved.
fn drain_at(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> i32 {
    let chunk = [pos[0] >> 4, pos[2] >> 4];
    let mut store = AURA
        .get(host.attachments(), mod_api::Holder::Chunk(chunk))
        .unwrap_or_default();
    let drained = store.drain(pos, amount, false);
    if drained > 0 {
        let _ = AURA.set(host.attachments(), mod_api::Holder::Chunk(chunk), store);
    }
    drained
}

/// Stores into one spot (`IAuraChunk.storeAura(pos, amount)`), answering what went in.
fn store_at(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> i32 {
    let chunk = [pos[0] >> 4, pos[2] >> 4];
    let mut store = AURA
        .get(host.attachments(), mod_api::Holder::Chunk(chunk))
        .unwrap_or_default();
    let stored = store.store(pos, amount, true);
    if stored > 0 {
        let _ = AURA.set(host.attachments(), mod_api::Holder::Chunk(chunk), store);
    }
    stored
}

/// What one spot holds, for the readout and the harness.
fn amount_at(host: &mut dyn ServerHost, pos: [i32; 3]) -> i32 {
    store_of(host, [pos[0] >> 4, pos[2] >> 4]).map_or(0, |store| store.amount_at(pos))
}

/// The spread origin one spot carries, if any.
fn original_at(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<[i32; 3]> {
    store_of(host, [pos[0] >> 4, pos[2] >> 4]).and_then(|store| store.original_at(pos))
}

/// Records a spread origin on an existing spot (`bestSpot.originalSpreadPos`),
/// answering whether the spot was there to record it on.
fn set_original_at(host: &mut dyn ServerHost, pos: [i32; 3], origin: [i32; 3]) -> bool {
    let chunk = [pos[0] >> 4, pos[2] >> 4];
    let mut store = AURA
        .get(host.attachments(), mod_api::Holder::Chunk(chunk))
        .unwrap_or_default();
    let recorded = store.set_original(pos, origin);
    if recorded {
        let _ = AURA.set(host.attachments(), mod_api::Holder::Chunk(chunk), store);
    }
    recorded
}

/// `BlockEntityImpl.generateAura`: fill the emptiest spot in radius 35, then the next one,
/// until the aura is placed (a bounded number of spots, as Java's `while` also ends because
/// every store takes what it is given).
fn generate_aura(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) {
    let mut left = amount;
    for _ in 0..8 {
        if left <= 0 {
            break;
        }
        let spot = lowest_spot(host, pos, GENERATE_RADIUS).unwrap_or(pos);
        let stored = store_at(host, spot, left);
        if stored <= 0 {
            break;
        }
        left -= stored;
    }
}

/// Whether the altar may pull aura here: upstream pulls only when the level's aura type is
/// the overworld's or the nether's (`IAuraType.forLevel`).
fn altar_pulls_here(host: &dyn Host, level: LevelRef) -> bool {
    // The pin's Nether dimension id is `minecraft:the_nether` (its vanilla
    // dimension-type table); `minecraft:nether` never matched a level, which
    // left every Nether leg of this port dead until the nether-decay slice.
    host.level("minecraft:overworld") == Some(level)
        || host.level("minecraft:the_nether") == Some(level)
}

// ---------------------------------------------------------------------------
// The bloom: a block entity Part
// ---------------------------------------------------------------------------

/// `BlockEntityAuraBloom`: it generates once, the first tick after it appears, and then only
/// sleeps.
struct BloomPart;

#[mod_api::horizon_part]
impl BlockPart for BloomPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for BloomPart {
    /// A fresh bloom has not generated yet (`BlockEntityAuraBloom.just_generated = true`).
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::new();
        write_int(&mut nbt, KEY_JUST_GENERATED, 1);
        Some(nbt)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        if read_int(&event.entity.nbt, KEY_JUST_GENERATED) == 0 {
            // Nothing of this Part's payload changed: do not dirty the chunk every tick.
            *event.reply = mod_api::BlockEntityTickReply::Unchanged;
            return;
        }
        let pos = event.pos;
        write_int(&mut event.entity.nbt, KEY_JUST_GENERATED, 0);
        generate_aura(host, pos, BLOOM_GENERATED_AURA);
    }
}

// ---------------------------------------------------------------------------
// The moss generator: a block entity Part
// ---------------------------------------------------------------------------

/// `BlockEntityMossGenerator`: every 20 ticks it strips the moss from one block
/// in the range-2 cube around it, generating 5,000 aura for that block unless
/// the radius-35 area is already at the cap and no limit remover sits below it.
/// The conversion itself happens either way, exactly as upstream's tick writes
/// the block outside the `canGenerateRightNow` gate.
struct MossPart;

#[mod_api::horizon_part]
impl BlockPart for MossPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for MossPart {
    /// The generator keeps no saved state of its own.
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = level_in_place(host) else {
            *event.reply = mod_api::BlockEntityTickReply::Unchanged;
            return;
        };
        if level.game_time(host).unwrap_or(0) % MOSS_GENERATOR_TICKS != 0 {
            *event.reply = mod_api::BlockEntityTickReply::Unchanged;
            return;
        }
        let pos = event.pos;
        let targets = moss_targets(pos, |at| block_id(host, level, at).unwrap_or_default());
        let Some(&(target, clean)) = targets.first() else {
            *event.reply = mod_api::BlockEntityTickReply::Unchanged;
            return;
        };
        let limit_remover_below =
            block_id(host, level, [pos[0], pos[1] - 1, pos[2]]).as_deref() == Some(LIMIT_REMOVER);
        if can_generate(
            area_aura(host, pos, GENERATE_RADIUS),
            MOSS_GENERATOR_AURA,
            limit_remover_below,
        ) {
            generate_aura(host, pos, MOSS_GENERATOR_AURA);
        }
        let Some(state) = host.block_state_id(clean) else {
            return;
        };
        let _ = level.set_block(
            host,
            target,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

// ---------------------------------------------------------------------------
// The flower generator: a block entity Part
// ---------------------------------------------------------------------------

/// `BlockEntityFlowerGenerator`: every 10 ticks it consumes one small flower
/// in the range-3/±1 box around it and generates that flower's diminished
/// amount in the Overworld, unless the radius-35 area is at the cap without a
/// limit remover below (or the level is not the Overworld). As upstream, the
/// bookkeeping (other counters decay, this flower's gains 5) and the flower's
/// removal happen either way — only the aura is gated.
struct FlowerPart;

#[mod_api::horizon_part]
impl BlockPart for FlowerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for FlowerPart {
    /// A fresh flower generator has consumed nothing yet.
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = level_in_place(host) else {
            *event.reply = mod_api::BlockEntityTickReply::Unchanged;
            return;
        };
        if level.game_time(host).unwrap_or(0) % FLOWER_GENERATOR_TICKS != 0 {
            *event.reply = mod_api::BlockEntityTickReply::Unchanged;
            return;
        }
        let pos = event.pos;
        // The installed game's merged small-flowers tag, like the leaves tag
        // the grass-die effect asks; tags not loaded yet answer None and the
        // block is inert this tick.
        let targets = flower_targets(pos, |at| {
            let Some(block_key) = level.block(host, at) else {
                return (String::new(), false);
            };
            let in_small_flowers = host.block_in_tag(block_key, SMALL_FLOWERS_TAG) == Some(true);
            (block_key.id(host), in_small_flowers)
        });
        let Some((target, block)) = targets.first().cloned() else {
            *event.reply = mod_api::BlockEntityTickReply::Unchanged;
            return;
        };
        let limit_remover_below =
            block_id(host, level, [pos[0], pos[1] - 1, pos[2]]).as_deref() == Some(LIMIT_REMOVER);
        let mut consumed = flower_consumed_of(&event.entity.nbt);
        // The gate first, as upstream: generate only a positive diminished
        // amount, only in the Overworld, only under the cap.
        let to_add = flower_diminished(consumed.amount_of(&block));
        if to_add > 0
            && host.level("minecraft:overworld") == Some(level)
            && can_generate(
                area_aura(host, pos, GENERATE_RADIUS),
                to_add,
                limit_remover_below,
            )
        {
            generate_aura(host, pos, to_add);
        }
        // Then the bookkeeping and the removal, either way.
        consumed.consume(&block);
        write_flower_consumed(&mut event.entity.nbt, &consumed);
        let Some(state) = host.block_state_id("minecraft:air") else {
            return;
        };
        let _ = level.set_block(
            host,
            target,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

/// The flower generator's saved counters (`writeNBT`'s `consumed_recently`
/// list of `{block, amount}` compounds; a missing or malformed entry is
/// skipped, as `readNBT` skips a block id it does not know).
fn flower_consumed_of(nbt: &Compound) -> FlowerConsumed {
    let Some(Tag::List(list)) = tag(nbt, KEY_CONSUMED_RECENTLY) else {
        return FlowerConsumed::new();
    };
    let mut entries = Vec::with_capacity(list.len());
    for entry in list {
        let Tag::Compound(saved) = entry else {
            continue;
        };
        let (Some(Tag::String(block)), Some(amount)) =
            (tag(saved, "block"), int_of(saved, "amount"))
        else {
            continue;
        };
        entries.push((block.to_string_lossy(), amount));
    }
    FlowerConsumed::from_entries(entries)
}

/// Writes the counters back in upstream's saved shape.
fn write_flower_consumed(nbt: &mut Compound, consumed: &FlowerConsumed) {
    let mut list = Vec::new();
    for (block, amount) in consumed.entries() {
        let mut saved = Compound::new();
        saved.insert("block".into(), Tag::String(block.into()));
        write_int(&mut saved, "amount", amount);
        list.push(Tag::Compound(saved));
    }
    nbt.insert(KEY_CONSUMED_RECENTLY.into(), Tag::List(list));
}

// ---------------------------------------------------------------------------
// The nether grass block: its random-tick decay (`BlockNetherGrass`)
// ---------------------------------------------------------------------------

/// The decay candidates the random-tick Part queued since the last server
/// tick: (dimension id, block position). The pin's face-sturdy query needs
/// the game host, which a Part does not hold (`LevelWriteHost` exposes no
/// sturdy read), so — the morered/createaddition precedent — the Part queues
/// and `server_tick` resolves each candidate with the exact
/// `LevelRef::block_face_sturdy` read the growth effect uses. Volatile, like
/// the oak queue: an unloaded chunk's candidate is simply dropped.
type DecayQueue = Vec<(String, [i32; 3])>;

static DECAY_QUEUE: OnceLock<Mutex<DecayQueue>> = OnceLock::new();

fn decay_queue() -> &'static Mutex<DecayQueue> {
    DECAY_QUEUE.get_or_init(|| Mutex::new(Vec::new()))
}

/// The bonemeal spread jobs the Part queued since the last server tick:
/// (dimension id, block position). The walk needs the game host for its
/// exact collision read and its level-random draws in one place, so — the
/// decay shape above — `perform_bonemeal` queues and `server_tick`
/// executes the walk. Volatile, like the decay queue.
type BonemealQueue = Vec<(String, [i32; 3])>;

static BONEMEAL_QUEUE: OnceLock<Mutex<BonemealQueue>> = OnceLock::new();

fn bonemeal_queue() -> &'static Mutex<BonemealQueue> {
    BONEMEAL_QUEUE.get_or_init(|| Mutex::new(Vec::new()))
}

/// The ancient-leaves empty candidates the Part queued since the last
/// server tick: (dimension id, block position). The container read needs
/// the game host (the replenishing pass's `block_entity` read), so — the
/// decay shape — the Part queues and `server_tick` drains.
static ANCIENT_QUEUE: OnceLock<Mutex<DecayQueue>> = OnceLock::new();

fn ancient_queue() -> &'static Mutex<DecayQueue> {
    ANCIENT_QUEUE.get_or_init(|| Mutex::new(Vec::new()))
}

/// The gold powder wire cells whose connection state the Part queued since
/// the last server tick: (dimension id, block position), one entry per cell.
/// A block Part's host has no face-sturdy or collision-shape read, so - the
/// nether grass decay's shape - the Part queues and `server_tick` resolves
/// each cell with the exact `LevelRef` reads. A set, because a placement and
/// every shape update of one cell between two ticks are one recompute.
type GoldPowderQueue = BTreeSet<(String, [i32; 3])>;

static GOLD_POWDER_QUEUE: OnceLock<Mutex<GoldPowderQueue>> = OnceLock::new();

fn gold_powder_queue() -> &'static Mutex<GoldPowderQueue> {
    GOLD_POWDER_QUEUE.get_or_init(|| Mutex::new(BTreeSet::new()))
}

/// Queue the wire at `pos` in `dimension` for the next server tick.
fn queue_gold_powder(dimension: &LevelDimension, pos: [i32; 3]) {
    gold_powder_queue()
        .lock()
        .expect("gold powder queue lock poisoned")
        .insert((dimension.key().id().to_owned(), pos));
}

/// `BlockNetherGrass.randomTick`: the engine picks this block only because
/// its declaration carries `random_ticks` (upstream's `.randomTicks()`; the
/// netherrack template does not tick randomly). The Part queues the cell and
/// answers `Cancel` (handled): the template's own random tick is netherrack's
/// no-op, and the conversion itself lands in the next server-tick drain.
struct NetherGrassPart;

#[mod_api::horizon_part]
impl BlockPart for NetherGrassPart {
    fn random_tick(&self, _level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        if NETHER_GRASS_KEY.get() != Some(&event.state.block()) {
            return Flow::Continue;
        }
        let BlockPos { x, y, z } = event.pos;
        decay_queue()
            .lock()
            .expect("nether grass decay queue lock poisoned")
            .push((event.dimension.key().id().to_owned(), [x, y, z]));
        Flow::Cancel
    }

    /// `BlockNetherGrass.isValidBonemealTarget`: the cell above is air. Both
    /// sides answer from the same block read (the mysticalagradditions
    /// precedent), so the client predicts the same use the server accepts;
    /// an unknown above answer refuses inertly.
    fn is_valid_bonemeal_target(
        &self,
        level: LevelSide<'_>,
        event: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        let level: &dyn LevelHost = match level {
            LevelSide::Server(level) | LevelSide::Client(level) => level,
        };
        let BlockPos { x, y, z } = event.pos;
        let above = level
            .block_state([x, y + 1, z])
            .and_then(|state| level.state_block(state))
            .map(str::to_owned);
        Some(above.as_deref().is_some_and(nether_grass_bonemeal_valid))
    }

    /// `BlockNetherGrass.isBonemealSuccess` is always true.
    fn is_bonemeal_success(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut IsBonemealSuccessEvent,
    ) {
        event.success = true;
    }

    /// `BlockNetherGrass.performBonemeal`: queue the spread walk for the
    /// next server-tick drain (the decay shape above); the meal itself is
    /// spent by the game from the valid/success answers.
    fn perform_bonemeal(&self, _level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        let BlockPos { x, y, z } = event.pos;
        bonemeal_queue()
            .lock()
            .expect("nether grass bonemeal queue lock poisoned")
            .push((event.dimension.key().id().to_owned(), [x, y, z]));
    }
}

/// `BlockDecayedLeaves.randomTick`: unconditional on the server. The engine
/// picks this block only because its declaration carries `random_ticks`
/// (upstream's `.randomTicks()`; the stone template does not tick), and no
/// read is needed before the write, so — unlike the decay candidate above —
/// the conversion happens directly inside the tick, at upstream's timing.
struct DecayedLeavesPart;

#[mod_api::horizon_part]
impl BlockPart for DecayedLeavesPart {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        if !level
            .state_block(event.state)
            .is_some_and(decayed_leaves_decay_decays)
        {
            return Flow::Continue;
        }
        let Some(air) = level.block_state_id("minecraft:air") else {
            return Flow::Continue;
        };
        let BlockPos { x, y, z } = event.pos;
        if level.set_block(
            [x, y, z],
            air,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        ) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

/// `BlockGoldenLeaves.randomTick`: upstream runs `super.randomTick` first,
/// then steps `stage` up while below the highest and, from stage 2, converts
/// one randomly chosen neighbour leaf. The Part runs before the template's
/// own leaves tick and answers `Continue` so that tick still runs; a cell it
/// then decays is gone, where upstream's write-back after `super` would
/// resurrect it (deliberate: never reproduce an upstream defect). The
/// direction comes from the port's position-seeded sequence, not
/// `level.random` (the recorded deviation).
struct GoldenLeavesPart;

#[mod_api::horizon_part]
impl BlockPart for GoldenLeavesPart {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        let Some(stage) = level
            .state_property(event.state, "stage")
            .and_then(|stage| stage.parse::<u8>().ok())
        else {
            return Flow::Continue;
        };
        if let Some(next) = golden_leaves_next_stage(stage)
            && let Some(state) = level.state_with_property(event.state, "stage", &next.to_string())
        {
            let _ = level.set_block(
                [x, y, z],
                state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            );
        }
        if stage > 1 {
            let [dx, dy, dz] = UNIT_OFFSETS[golden_leaves_direction([x, y, z])];
            let target = [x + dx, y + dy, z + dz];
            if let Some(state) = level.block_state(target)
                && let Some(block) = level.state_block(state).map(str::to_owned)
                && golden_leaves_converts(&block, level.block_in_tag(state.block(), LEAVES_TAG))
                && let Some(golden) = level.block_state_id(GOLDEN_LEAVES)
            {
                let distance = level.state_property(state, "distance").map(str::to_owned);
                let persistent = level.state_property(state, "persistent").map(str::to_owned);
                let converted = level
                    .state_with_property(
                        golden,
                        "distance",
                        golden_leaves_distance(distance.as_deref()),
                    )
                    .and_then(|state| {
                        level.state_with_property(
                            state,
                            "persistent",
                            if golden_leaves_persistent(persistent.as_deref()) {
                                "true"
                            } else {
                                "false"
                            },
                        )
                    });
                if let Some(converted) = converted {
                    let _ = level.set_block(
                        target,
                        converted,
                        BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
                    );
                }
            }
        }
        Flow::Continue
    }
}

// ---------------------------------------------------------------------------
// The gold fiber's use-on (`ItemGoldFiber.useOn`)
// ---------------------------------------------------------------------------

/// The gold fiber's Part: right-clicking a convertible leaf with it turns the
/// clicked block into golden leaves through the same rule as the random tick
/// (`BlockGoldenLeaves.convert`: the leaf test, the source's
/// `distance`/`persistent` copied, `stage` left at its default 0) and spends
/// one fiber. Any other block is left alone and no fiber is spent, as
/// upstream's `useOn` passes.
struct GoldFiberPart;

#[mod_api::horizon_part]
impl ItemPart for GoldFiberPart {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let pos = event.pos;
        let level = host.level(host.dimension())?;
        let block_key = level.block(host, pos)?;
        let in_leaves_tag = host.block_in_tag(block_key, LEAVES_TAG);
        let distance = level.block_property(host, pos, "distance");
        let persistent = level.block_property(host, pos, "persistent");
        let decision = runtime::gold_fiber_use(
            &block_key.id(host),
            in_leaves_tag,
            distance.as_deref(),
            persistent.as_deref(),
        )?;
        // The golden leaves' state with the copied properties; `stage` keeps
        // its default 0, as upstream's `defaultBlockState()` does.
        let state = host.block_state_id(&format!(
            "{}[distance={},persistent={}]",
            GOLDEN_LEAVES, decision.distance, decision.persistent
        ))?;
        let hand = ItemPlace::PlayerHand {
            player: event.player,
            hand: event.hand,
        };
        let resource = ItemResource::of(event.stack);
        let converted = host
            .transaction(|host, tx| {
                // A creative player's hand gives without losing any (the
                // altar precedent); upstream's `shrink(1)` empties it even
                // there - recorded deviation.
                if hand.extract(host, tx, &resource, decision.consumed) != decision.consumed {
                    return Err(());
                }
                level
                    .set_block(
                        host,
                        pos,
                        state,
                        BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
                    )
                    .map_err(|_| ())?;
                Ok::<(), ()>(())
            })
            .is_ok();
        converted.then_some(InteractionResult::Success)
    }
}

// ---------------------------------------------------------------------------
// The aura bottle's fill (`ItemAuraBottle.create`)
// ---------------------------------------------------------------------------

/// `ItemAuraBottle.create`: the area aura at `pos` (radius 30) decides what a
/// bottle fill gives - a typed aura bottle (draining [`AURA_BOTTLE_DRAIN`] from
/// the fullest spot in that radius), a vacuum bottle, or nothing. `dimension`
/// names the level for the bottle's aura type (`IAuraType.forLevel`).
fn fill_bottle(host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3]) -> Option<ItemStack> {
    let fill = aura_bottle_fill(area_aura(host, pos, AURA_BOTTLE_RADIUS));
    complete_fill(host, dimension, pos, fill)
}

/// The stack a decided fill gives (`ItemAuraBottle.create`'s two non-empty
/// branches): the typed bottle's 20,000-aura drain from the fullest spot in
/// radius 30 happens here, the vacuum bottle costs nothing.
fn complete_fill(
    host: &mut dyn ServerHost,
    dimension: &str,
    pos: [i32; 3],
    fill: BottleFill,
) -> Option<ItemStack> {
    match fill {
        BottleFill::Vacuum => Some(ItemStack::of(*VACUUM_BOTTLE_KEY.get()?)),
        BottleFill::Aura => {
            let spot = highest_spot(host, pos, AURA_BOTTLE_RADIUS).unwrap_or(pos);
            drain_at(host, spot, AURA_BOTTLE_DRAIN);
            let mut stack = ItemStack::of(*AURA_BOTTLE_KEY.get()?);
            stack
                .set(
                    &AuraBottleData,
                    aura_type_for_dimension(dimension).to_owned(),
                )
                .ok()?;
            Some(stack)
        }
        BottleFill::Empty => None,
    }
}

/// The empty bottle's dispenser behaviour (`ItemAuraBottle`'s constructor
/// registers it on the empty bottle): with air in front of the dispenser, that
/// position's area decides what is dispensed - a filled bottle replaces the
/// empty one; otherwise (or in the empty window) the empty bottle drops with
/// its usual pickup delay.
struct BottleDispensePart;

#[mod_api::horizon_part]
impl ItemPart for BottleDispensePart {
    fn dispense_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut DispenseItemEvent<'_>,
    ) -> Option<Dispensed> {
        let level = host.level(event.dimension)?;
        let [dx, dy, dz] = event.facing.normal();
        let front = [event.pos[0] + dx, event.pos[1] + dy, event.pos[2] + dz];
        let front_is_air = level
            .block(host, front)
            .is_some_and(|key| key.id(host) == "minecraft:air");
        let dropped = if front_is_air {
            fill_bottle(host, event.dimension, front)
        } else {
            None
        }
        .unwrap_or(ItemStack::of(*GLASS_BOTTLE_KEY.get()?));
        // `DefaultDispenseItemBehavior.spawnItem` at
        // `DispenserBlock.getDispensePosition` (the block centre plus 0.7 of
        // the facing), with its 6-tick pickup delay.
        let at = [
            f64::from(event.pos[0]) + 0.5 + f64::from(dx) * 0.7,
            f64::from(event.pos[1]) + 0.5 + f64::from(dy) * 0.7,
            f64::from(event.pos[2]) + 0.5 + f64::from(dz) * 0.7,
        ];
        let _ = level.spawn_item(host, at[0], at[1], at[2], dropped, 6);
        // `stack.split(1)`: the dispenser keeps the rest.
        let count = event.stack.count();
        let remainder = (count > 1).then(|| {
            let mut rest = event.stack.clone();
            let _ = rest.set_count(count - 1);
            rest
        });
        Some((remainder, 1000))
    }
}

/// The bottle two the rebottling's right-click (`ItemAuraBottle$EventHandler
/// .onRightClick`): fills a bottle from the area at the player and consumes one
/// rebottling bottle. Upstream also refuses the click when its ray hits a
/// block; the pin's `use_item` already runs only where `Item.use` would, so
/// that extra test has no field to read here (recorded deviation).
struct RebottlingPart;

#[mod_api::horizon_part]
impl ItemPart for RebottlingPart {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        let at = player.entity().position(host)?;
        let pos = [
            at[0].floor() as i32,
            at[1].floor() as i32,
            at[2].floor() as i32,
        ];
        let dimension = host.dimension();
        let fill = aura_bottle_fill(area_aura(host, pos, AURA_BOTTLE_RADIUS));
        if fill == BottleFill::Empty {
            return None;
        }
        // Consume one bottle first (a creative hand gives without losing
        // any, the gold-fiber precedent), then complete the fill.
        let hand = ItemPlace::PlayerHand {
            player: event.player,
            hand: event.hand,
        };
        let held = ItemResource::of(event.stack);
        let consumed = host
            .transaction(|host, tx| Ok::<u32, ()>(hand.extract(host, tx, &held, 1)))
            .is_ok_and(|moved| moved == 1);
        if !consumed {
            return None;
        }
        let filled = complete_fill(host, dimension, pos, fill)?;
        if let Some(level) = host.level(dimension) {
            level.play_sound(
                host,
                "minecraft:item.bottle.fill_dragonbreath",
                at,
                SoundSource::Players,
                1.0,
                1.0,
            );
        }
        let resource = ItemResource::of(&filled);
        // `insert` puts what does not fit into the player's inventory, and drops
        // the rest at the root commit (upstream's `addItem` else `addFreshEntity`).
        let _ = host
            .transaction(|host, tx| Ok::<u32, ()>(hand.insert(host, tx, &resource, 1)))
            .unwrap_or(0);
        Some(InteractionResult::Success)
    }
}

// ---------------------------------------------------------------------------
// The gold powder wire: its connection states (`BlockGoldPowder`)
// ---------------------------------------------------------------------------

/// `BlockGoldPowder`'s placed form. The Part only queues: its host cannot read
/// face sturdiness or collision shapes (`LevelHost` exposes neither, and a Part
/// holds no `LevelRef`), so the four sides and the support check run in the
/// server-tick drain with the exact reads - the nether grass decay's shape,
/// one tick later than upstream's in-place update.
struct GoldPowderPart;

#[mod_api::horizon_part]
impl BlockPart for GoldPowderPart {
    /// `BlockGoldPowder.getStateForPlacement`: the four sides around the new
    /// cell. They are written by the next tick's drain.
    fn state_for_placement(
        &self,
        _level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        queue_gold_powder(
            &event.dimension,
            [
                event.context.pos.x,
                event.context.pos.y,
                event.context.pos.z,
            ],
        );
        None
    }

    /// `BlockGoldPowder.updateShape`: a neighbour's shape changed; the cell is
    /// queued and the drain recomputes all four sides (cheaper than the
    /// direction bookkeeping, the same final state).
    fn update_shape(
        &self,
        _level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        queue_gold_powder(&event.dimension, [event.pos.x, event.pos.y, event.pos.z]);
        None
    }

    /// `BlockGoldPowder.neighborChanged`: a neighbour changed (a `/setblock`
    /// removal notifies without a shape update), so the support check and the
    /// sides are queued here too.
    fn neighbor_changed(&self, _level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        queue_gold_powder(&event.dimension, [event.pos.x, event.pos.y, event.pos.z]);
    }
}

/// The wire's side properties with their directions, in the order the
/// declaration and the harness name them (`BlockGoldPowder.NORTH`...`WEST`).
const GOLD_POWDER_DIRECTIONS: [(Direction, &str); 4] = [
    (Direction::North, "north"),
    (Direction::East, "east"),
    (Direction::South, "south"),
    (Direction::West, "west"),
];

/// Whether `state` at `pos` is a full collision cube
/// (`BlockState.isCollisionShapeFullBlock` under an empty context). The
/// collision query answers the block's own coordinates.
fn collision_is_full(host: &dyn Host, level: LevelRef, state: BlockState, pos: [i32; 3]) -> bool {
    level
        .block_shape(host, state, pos, BlockShapeKind::Collision)
        .is_some_and(|boxes| collision_is_full_cube(&boxes))
}

/// `BlockGoldPowder.getSide` at `pos` for `direction`, read from the level:
/// the cell above the wire, and the neighbour's id, collision fullness,
/// top-face sturdiness and the blocks above and below it.
fn gold_powder_side_at(
    host: &dyn Host,
    level: LevelRef,
    pos: [i32; 3],
    direction: Direction,
) -> &'static str {
    let [dx, dy, dz] = direction.normal();
    let neighbour_pos = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
    let above_pos = [pos[0], pos[1] + 1, pos[2]];
    let above_neighbour = [neighbour_pos[0], neighbour_pos[1] + 1, neighbour_pos[2]];
    let below_neighbour = [neighbour_pos[0], neighbour_pos[1] - 1, neighbour_pos[2]];
    let above_full = level
        .block_state(host, above_pos)
        .is_some_and(|state| collision_is_full(host, level, state, above_pos));
    let neighbour_id = block_id(host, level, neighbour_pos).unwrap_or_default();
    let above_id = block_id(host, level, above_neighbour).unwrap_or_default();
    let below_id = block_id(host, level, below_neighbour).unwrap_or_default();
    let neighbour = GoldPowderNeighbour {
        block: &neighbour_id,
        above: &above_id,
        below: &below_id,
        full_collision: level
            .block_state(host, neighbour_pos)
            .is_some_and(|state| collision_is_full(host, level, state, neighbour_pos)),
        top_sturdy: level.block_face_sturdy(host, neighbour_pos, BlockFace::Up, SupportType::Full)
            == Some(true),
    };
    gold_powder_side(above_full, &neighbour)
}

/// Recompute every queued wire cell: pop it when its support is gone
/// (`BlockGoldPowder.neighborChanged` drops the wire), otherwise write each
/// changed side (`BlockGoldPowder.updateShape`). Runs at the start of every
/// server tick, so a wire settles one tick after the change that touched it.
fn drain_gold_powder(host: &mut dyn ServerHost) {
    let queued = std::mem::take(
        &mut *gold_powder_queue()
            .lock()
            .expect("gold powder queue lock poisoned"),
    );
    if queued.is_empty() {
        return;
    }
    for (dimension, pos) in queued {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        if block_id(host, level, pos).as_deref() != Some(GOLD_POWDER) {
            continue;
        }
        let floor_pos = [pos[0], pos[1] - 1, pos[2]];
        // An unloaded neighbour is not read as unsupported (upstream's
        // `getBlockState` would load the chunk; the pin's read refuses it), so
        // a wire on a chunk border is left as it is.
        if !level.is_loaded(host, floor_pos) {
            continue;
        }
        let floor = block_id(host, level, floor_pos).unwrap_or_default();
        let sturdy = level.block_face_sturdy(host, floor_pos, BlockFace::Up, SupportType::Full)
            == Some(true);
        if !gold_powder_survives(&floor, sturdy) {
            // Upstream drops the block's resources and removes it; the
            // level's own destroy path runs the loot table.
            let _ = level.destroy_block(host, pos, true, None, false);
            continue;
        }
        for (direction, name) in GOLD_POWDER_DIRECTIONS {
            let side = gold_powder_side_at(host, level, pos, direction);
            if level.block_property(host, pos, name).as_deref() != Some(side) {
                let _ = host.set_block_property(pos, name, side);
            }
        }
    }
}

/// Drain the queued decay candidates (`BlockNetherGrass.randomTick`'s sturdy
/// test and write): resolve the level by dimension id, require the cell to
/// still hold the mod's nether grass, read the cell above face-sturdy down
/// through `LevelRef::block_face_sturdy`, and convert only on `Some(true)`
/// (the runtime rule; an unknown answer is inert). Recorded deviation: the
/// read and write land at the next server-tick start after the engine's
/// random pick (at most one tick), not inside the pick itself.
fn drain_nether_grass_decay(host: &mut dyn ServerHost) {
    let queued = std::mem::take(
        &mut *decay_queue()
            .lock()
            .expect("nether grass decay queue lock poisoned"),
    );
    if queued.is_empty() {
        return;
    }
    let Some(state) = host.block_state_id(NETHER_GRASS_DECAY_TARGET) else {
        return;
    };
    for (dimension, pos) in queued {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        let Some(id) = block_id(host, level, pos) else {
            continue;
        };
        let sturdy = level.block_face_sturdy(
            host,
            [pos[0], pos[1] + 1, pos[2]],
            BlockFace::Down,
            SupportType::Full,
        );
        if !nether_grass_decay_decays(&id, sturdy) {
            continue;
        }
        let _ = level.set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

/// Drain the queued bonemeal spreads (`BlockNetherGrass.performBonemeal`):
/// the upstream walk in structure — 128 attempts, attempt `i` walks `i / 16`
/// steps (draws in Java order: x, then the y factor pair, then z) before its
/// placement check; a grass-block cell draws the 1/10 vanilla sub-bonemeal;
/// placement only in air over the dirt tag; the walk stops on a block below
/// that is not this block or on a full collision cube. Draws come from a
/// copy of the level's random, stored back afterwards, so the level stream
/// moves as upstream's does. Recorded deviation: the walk runs at the next
/// server-tick start after the use (the queue), not inside the perform call.
fn drain_nether_grass_bonemeal(host: &mut dyn ServerHost) {
    let queued = std::mem::take(
        &mut *bonemeal_queue()
            .lock()
            .expect("nether grass bonemeal queue lock poisoned"),
    );
    for (dimension, pos) in queued {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        if block_id(host, level, pos).as_deref() != Some(NETHER_GRASS) {
            continue;
        }
        let Some(grass) = host.block_state_id("minecraft:grass_block") else {
            continue;
        };
        let Some(mut random) = level.random(host) else {
            continue;
        };
        for i in 0..NETHER_GRASS_BONEMEAL_ATTEMPTS {
            let mut cell = [pos[0], pos[1] + 1, pos[2]];
            let mut j = 0;
            loop {
                if j >= i / 16 {
                    let cell_id = block_id(host, level, cell).unwrap_or_default();
                    if cell_id == "minecraft:grass_block"
                        && random.next_int_bound(10).unwrap_or(0) == 0
                    {
                        let _ = level.bone_meal(host, cell);
                    }
                    if !nether_grass_is_air(&cell_id) {
                        break;
                    }
                    let below_in_dirt = level
                        .block(host, [cell[0], cell[1] - 1, cell[2]])
                        .and_then(|key| host.block_in_tag(key, DIRT_TAG));
                    if nether_grass_spread_places(&cell_id, below_in_dirt) {
                        let _ = level.set_block(
                            host,
                            cell,
                            grass,
                            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
                        );
                    }
                    break;
                }
                cell = [
                    cell[0] + random.next_int_bound(3).unwrap_or(0) - 1,
                    cell[1]
                        + (random.next_int_bound(3).unwrap_or(0) - 1)
                            * random.next_int_bound(3).unwrap_or(0)
                            / 2,
                    cell[2] + random.next_int_bound(3).unwrap_or(0) - 1,
                ];
                let below =
                    block_id(host, level, [cell[0], cell[1] - 1, cell[2]]).unwrap_or_default();
                let full = level
                    .collision_boxes(
                        host,
                        [
                            f64::from(cell[0]),
                            f64::from(cell[1]),
                            f64::from(cell[2]),
                            f64::from(cell[0] + 1),
                            f64::from(cell[1] + 1),
                            f64::from(cell[2] + 1),
                        ],
                    )
                    .is_none_or(|boxes| nether_grass_collision_is_full(&boxes, cell));
                if !nether_grass_walk_continues(&below, full) {
                    break;
                }
                j += 1;
            }
        }
        let _ = level.set_random(host, random);
    }
}

// ---------------------------------------------------------------------------
// The oak generator: a block entity Part plus the grow hook
// ---------------------------------------------------------------------------

/// The scheduled big trees (`scheduledBigTrees`): the grow hook queues a
/// downgraded fancy-oak sapling's position on the generator that claimed
/// it, and that generator's tick drains its own queue. The queue is
/// volatile, like upstream's unsaved field (see [`OakQueue`]).
static OAK_QUEUE: OnceLock<Mutex<OakQueue>> = OnceLock::new();

fn oak_queue() -> &'static Mutex<OakQueue> {
    OAK_QUEUE.get_or_init(|| Mutex::new(OakQueue::new()))
}

/// `BlockEntityOakGenerator`: every tick it drains its scheduled big
/// trees; for each position that now holds a log it generates 100,000 aura
/// unless the radius-35 area is at the cap without a limit remover below.
/// The tree itself is never touched — upstream neither consumes nor
/// converts it, and a queued position that holds no log is just dropped.
struct OakPart;

#[mod_api::horizon_part]
impl BlockPart for OakPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for OakPart {
    /// The generator keeps no saved state of its own (its queue is
    /// volatile, as upstream's is).
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = level_in_place(host) else {
            *event.reply = mod_api::BlockEntityTickReply::Unchanged;
            return;
        };
        let pos = event.pos;
        let targets = oak_queue()
            .lock()
            .expect("oak queue lock poisoned")
            .take_for(pos);
        if targets.is_empty() {
            *event.reply = mod_api::BlockEntityTickReply::Unchanged;
            return;
        }
        let limit_remover_below =
            block_id(host, level, [pos[0], pos[1] - 1, pos[2]]).as_deref() == Some(LIMIT_REMOVER);
        for target in targets {
            // The tick's `is(BlockTags.LOGS)` test through the installed
            // game's merged tag; tags not loaded yet answer None and the
            // tree is dropped, as a non-log position is.
            let is_log = level
                .block(host, target)
                .and_then(|key| host.block_in_tag(key, LOGS_TAG))
                == Some(true);
            if is_log
                && can_generate(
                    area_aura(host, pos, GENERATE_RADIUS),
                    OAK_GENERATOR_AURA,
                    limit_remover_below,
                )
            {
                generate_aura(host, pos, OAK_GENERATOR_AURA);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The ancient leaves: a block entity Part holding a passive aura container
// ---------------------------------------------------------------------------

/// `BlockEntityAncientLeaves`: its only saved state is the container's aura
/// (`BasicAuraContainer.writeNBT`'s `aura` key, written when the save is not
/// the block-item form), starting full at 2,000. Upstream's tile never ticks
/// (the empty-container decay is the block's random tick, not ported), so
/// this Part subscribes to no tick: it only supplies the fresh compound.
struct AncientPart;

#[mod_api::horizon_part]
impl BlockPart for AncientPart {}

/// `BlockAncientLeaves.randomTick`'s container branch starts here: queue
/// the cell for the drain's container read and answer `Continue`, so the
/// template's own leaves tick (upstream's `super.randomTick`) still runs
/// after us — a cell it decays to air is skipped at the drain, exactly as
/// upstream's super-first order leaves it. A distinct type from
/// `AncientPart`: the pin refuses one part type attached both ways
/// (hosted attempt 35: "attached twice" at load).
struct AncientLeavesPart;

#[mod_api::horizon_part]
impl BlockPart for AncientLeavesPart {
    fn random_tick(&self, _level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        ancient_queue()
            .lock()
            .expect("ancient leaves queue lock poisoned")
            .push((event.dimension.key().id().to_owned(), [x, y, z]));
        Flow::Continue
    }
}

/// Drain the queued ancient-leaves candidates: resolve the level, require
/// the cell to still hold the mod's ancient leaves, read its container
/// through the saved compound (the replenishing pass's read), and convert
/// to decayed leaves only on the runtime rule (empty container). Recorded
/// deviation: the read and write land at the next server-tick start after
/// the pick (at most one tick), not inside the tick itself.
fn drain_ancient_leaves_empty(host: &mut dyn ServerHost) {
    let queued = std::mem::take(
        &mut *ancient_queue()
            .lock()
            .expect("ancient leaves queue lock poisoned"),
    );
    if queued.is_empty() {
        return;
    }
    let Some(state) = host.block_state_id(DECAYED_LEAVES) else {
        return;
    };
    for (dimension, pos) in queued {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        let Some(id) = block_id(host, level, pos) else {
            continue;
        };
        let container = host
            .block_entity(level, pos)
            .and_then(|entity| entity.data(host))
            .map(|nbt| read_int(&nbt, KEY_AURA));
        if !ancient_leaves_empty_decays(&id, container) {
            continue;
        }
        let _ = level.set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for AncientPart {
    /// A fresh ancient leaves block holds a full container.
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::new();
        write_int(&mut nbt, KEY_AURA, ANCIENT_LEAVES_AURA);
        Some(nbt)
    }
}

// ---------------------------------------------------------------------------
// The altar: a block entity Part and a click Part
// ---------------------------------------------------------------------------

/// `BlockEntityNatureAltar`: the multiblock check and the ritual.
struct AltarEntityPart;

#[mod_api::horizon_part]
impl BlockPart for AltarEntityPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for AltarEntityPart {
    /// A fresh altar holds no aura, runs no recipe, and has not decided its multiblock.
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::new();
        write_int(&mut nbt, KEY_AURA, 0);
        write_int(&mut nbt, KEY_TIMER, 0);
        write_int(&mut nbt, KEY_RECIPE, UNSET);
        write_int(&mut nbt, KEY_COMPLETE, UNSET);
        Some(nbt)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = level_in_place(host) else {
            *event.reply = mod_api::BlockEntityTickReply::Unchanged;
            return;
        };
        let pos = event.pos;
        altar_tick(host, level, pos, &mut event.entity);
    }
}

/// `Helper.putStackOnTile` and the altar's own handler rules: a right click puts one recipe
/// input on the altar, or takes a finished product off it.
struct AltarClickPart;

#[mod_api::horizon_part]
impl BlockPart for AltarClickPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        altar_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        altar_click(host, event.click, None)
    }
}

/// One server tick of the altar (`BlockEntityNatureAltar.tick`): pulls aura from
/// the area into its container, fills an aura-container item in its slot, and
/// runs the recipe when the slot holds an input instead.
fn altar_tick(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    entity: &mut ModBlockEntityView<'_>,
) {
    if entity.items.len() < SLOT_COUNT {
        entity.items.resize(SLOT_COUNT, None);
    }
    let mut altar = Altar::new();
    altar.aura = read_int(&entity.nbt, KEY_AURA).clamp(0, ALTAR_MAX_AURA);
    altar.timer = read_int(&entity.nbt, KEY_TIMER).max(0);
    // A saved index the table does not have is dropped here: `Altar::step` indexes
    // `ALTAR_RECIPES` directly (`recipe_at` checks the bounds).
    altar.recipe = match read_int(&entity.nbt, KEY_RECIPE) {
        UNSET => None,
        index if index >= 0 => recipe_at(index as usize).map(|_| index as usize),
        _ => None,
    };
    let cached = read_int(&entity.nbt, KEY_COMPLETE);
    let complete = if cached == UNSET || level.game_time(host).unwrap_or(0) % ALTAR_CHECK_TICKS == 0
    {
        let answer = altar_complete(pos, |at| block_id(host, level, at).unwrap_or_default());
        write_int(&mut entity.nbt, KEY_COMPLETE, i32::from(answer));
        answer
    } else {
        cached == 1
    };

    let mut crafted = false;
    if complete {
        let room = altar.pull_room();
        if room > 0 && altar_pulls_here(host, level) {
            // `toStore = min(area aura, room)`: a drained area can answer a negative amount,
            // and then nothing is pulled.
            let area = area_aura(host, pos, ALTAR_RADIUS);
            let to_store = area.min(room);
            if to_store > 0 {
                let spot = highest_spot(host, pos, ALTAR_RADIUS).unwrap_or(pos);
                altar.take_pulled(drain_at(host, spot, to_store));
            }
        }
        let slot_index = ALTAR_SLOT as usize;
        // The aura-container item branch (`BlockEntityNatureAltar.tick`): a
        // container stack in the slot is filled from the altar's own container
        // (up to 1000 a tick), and the recipe branch is skipped that tick.
        let mut container_in_slot = false;
        if let Some(mut stack) = entity.items[slot_index].take() {
            if stack.item().id(&*host) == AURA_CACHE {
                container_in_slot = true;
                let stored = stack.get(&AuraData).unwrap_or(0);
                let (aura, stored_after) = fill_container(altar.aura, stored, AURA_CACHE_MAX);
                if stored_after != stored && stack.set(&AuraData, stored_after).is_ok() {
                    altar.aura = aura;
                }
            }
            entity.items[slot_index] = Some(stack);
        }
        // What the slot holds as the matcher sees it: the id and, for an aura
        // bottle, the aura type its component names (`ItemAuraBottle.Data`).
        let slot = entity.items[slot_index]
            .as_ref()
            .map(|stack| altar_stack_input(host, stack));
        // The step is called with an empty slot too: it drops a run whose input
        // left the slot (`BlockEntityNatureAltar.tick` re-tests the stack).
        let slot_input = slot
            .as_ref()
            .map(|(item, aura_type)| altar_input(item, aura_type.as_deref()));
        // The four catalyst cells are read only when a recipe could start
        // (`BlockEntityNatureAltar.tick` refreshes its array every 40 ticks;
        // the port reads them fresh at each start, a 0-tick lag instead of up
        // to 39).
        let catalyst_ids = if altar.recipe.is_none() {
            altar_catalyst_ids(host, level, pos)
        } else {
            [None, None, None, None]
        };
        let catalysts = catalyst_ids.each_ref().map(|id| id.as_deref());
        if !container_in_slot
            && let Some(index) = altar.step(slot_input, catalysts)
            && let Some(recipe) = recipe_at(index)
            && let Some(stack) =
                recipe_output(index).and_then(|key| ItemStack::new(key, recipe.count))
        {
            entity.items[slot_index] = Some(stack);
            crafted = true;
        }
    }

    write_int(&mut entity.nbt, KEY_AURA, altar.aura);
    write_int(&mut entity.nbt, KEY_TIMER, altar.timer);
    write_int(
        &mut entity.nbt,
        KEY_RECIPE,
        altar.recipe.map_or(UNSET, |index| index as i32),
    );
    if crafted {
        host.block_entity_sync(pos);
    }
}

/// The item a recipe's output slot should hold, resolved at registration.
fn recipe_output(index: usize) -> Option<ItemKey> {
    RECIPE_OUTPUTS
        .get()
        .and_then(|outputs| outputs.get(index))
        .copied()
}

/// The block items on the altar's four lower gold pillars
/// (`BlockEntityNatureAltar.tick`'s `catalysts` array), at
/// [`ALTAR_CATALYST_OFFSETS`].
fn altar_catalyst_ids(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> [Option<String>; 4] {
    ALTAR_CATALYST_OFFSETS.map(|offset| {
        block_id(
            host,
            level,
            [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]],
        )
    })
}

/// What a stack is as the recipe matcher sees it: its item id and the aura type
/// its `naturesaura:aura_bottle_data` component names (`ItemAuraBottle.Data`;
/// [`altar_input`] decides which item that applies to).
fn altar_stack_input(host: &dyn Host, stack: &ItemStack) -> (String, Option<String>) {
    (stack.item().id(host), stack.get(&AuraBottleData))
}

/// Whether the altar admits `stack` as an input right now: the recipe matcher
/// over the stack's id, its aura-bottle type and the four catalyst cells.
fn altar_matches(host: &dyn Host, stack: &ItemStack, catalysts: [Option<&str>; 4]) -> bool {
    let (item, aura_type) = altar_stack_input(host, stack);
    altar_recipe(altar_input(&item, aura_type.as_deref()), catalysts).is_some()
}

/// The altar's slot at `pos`, if that block entity is one.
fn altar_slot(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<ItemStack> {
    if !is_block(host, level, pos, &ALTAR_KEY) {
        return None;
    }
    host.block_entity(level, pos)?
        .item_slot(host, ALTAR_SLOT)
        .ok()
        .flatten()
}

/// A right click on the altar: insert one input, or take a finished product.
///
/// Upstream's handler refuses an input through `canExtract`, and the game asks a click for
/// each hand: taking only a **finished product** by hand keeps a second ask from undoing the
/// insert. Automation may still take an input; that is a recorded gap in `notes.md`.
fn altar_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    if !is_block(host, level, pos, &ALTAR_KEY) {
        return None;
    }
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    // `canInsert`/`canExtract` both ask `getRecipeForInput`, which reads the
    // four catalyst cells (upstream's array is at most 39 ticks stale; the
    // port reads them fresh).
    let catalyst_ids = altar_catalyst_ids(host, level, pos);
    let catalysts = catalyst_ids.each_ref().map(|id| id.as_deref());
    if let Some(stack) = held
        && stack.count() > 0
        && altar_matches(host, stack, catalysts)
        && altar_slot(host, level, pos).is_none()
    {
        // One item of the held stack with its component patch kept: an aura
        // bottle's aura type is what the breath row reads, so dropping the
        // components here would make a hand-inserted bottle the wrong input.
        let mut one = stack.clone();
        let _ = one.set_count(1);
        let resource = ItemResource::of(stack);
        let placed = host
            .transaction(|host, tx| {
                let entity = host.block_entity(level, pos).ok_or(())?;
                entity
                    .set_item_slot(host, tx, ALTAR_SLOT, Some(one))
                    .map_err(|_| ())?;
                // A creative player's hand gives without losing any.
                let _ = hand.extract(host, tx, &resource, 1);
                Ok::<(), ()>(())
            })
            .is_ok();
        if placed {
            return Some(InteractionResult::Success);
        }
    }
    let stack = altar_slot(host, level, pos);
    let Some(stack) = stack else {
        // The altar consumes the click whether or not it had something to give, as
        // 0.1.0's unconditional cancel did.
        return Some(InteractionResult::Success);
    };
    if altar_matches(host, &stack, catalysts) {
        return Some(InteractionResult::Success);
    }
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    // Fill the hand first and clear the slot only after a full transfer, in one
    // transaction: an incompatible occupied hand inserts nothing, and a partial
    // insert aborts the transaction (the journal rolls it back), so the finished
    // output is never destroyed. The review finding: the old order cleared the
    // slot and then ignored how much the hand took.
    let _ = host.transaction(|host, tx| {
        let inserted = hand.insert(host, tx, &resource, count);
        if !transfer_is_complete(count, inserted) {
            return Err(());
        }
        let entity = host.block_entity(level, pos).ok_or(())?;
        entity
            .set_item_slot(host, tx, ALTAR_SLOT, None)
            .map_err(|_| ())?;
        Ok::<(), ()>(())
    });
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The drained-spot passive effect: grass death (`AuraChunk.update`)
// ---------------------------------------------------------------------------

/// `AuraChunk.update()` runs once a second at 20 tps.
const EFFECT_TICKS: u64 = 20;

/// How far around an online player the port looks for loaded chunks with spots.
/// Upstream walks `LevelData.auraChunksWithSpots` (every loaded chunk that holds
/// a spot); the public SDK exposes loaded chunks via `Host::chunk`, so the port
/// scans the chunk window a player keeps loaded. Eight chunks is 128 blocks,
/// wider than the effect's own 75-block scatter and 50-block area radius.
const EFFECT_CHUNKS: i32 = 8;

/// One passing second: apply the grass-die, plant-boost, replenishing, balance, breathless,
/// spread, cache-recharge and nether-decay effects at every spot the port can see, in the
/// artefact's registration order, then the spot's fizzle-out check. Upstream
/// walks `LevelData.auraChunksWithSpots` and calls each effect's `update` per
/// spot; here the spots live in chunk attachments and a loaded chunk is one a
/// player keeps in memory. `balance` is the 200-tick gate: only every tenth
/// second passes it. `breathless` is the 100-tick gate: every fifth second.
/// `explosion` is the 40-tick gate: every second second.
fn effects_second(
    host: &mut dyn ServerHost,
    balance: bool,
    breathless_due_now: bool,
    explosion_due_now: bool,
    animal_due_now: bool,
    ore_due_now: bool,
    tick: i64,
) {
    let players = host.players().server_players();
    for level in host.levels().list_levels() {
        // `GrassDieEffect.appliesHere`: overworld or nether only.
        // `PlantBoostEffect.appliesHere`: overworld only.
        // `BalanceEffect.appliesHere`, `BreathlessEffect.appliesHere` (its
        // config aside) and `SpreadEffect.appliesHere`: unconditional —
        // every dimension.
        // `NetherDecayEffect.appliesHere`: nether only. The pin's Nether
        // dimension id is `minecraft:the_nether`, not `minecraft:nether`.
        let in_overworld = host.level("minecraft:overworld") == Some(level);
        let in_nether = host.level("minecraft:the_nether") == Some(level);
        let centers = players
            .iter()
            .filter(|player| player.level(host) == Some(level))
            .filter_map(|player| player.entity().position(host))
            .map(|at| [at[0] as i32 >> 4, at[2] as i32 >> 4])
            .collect::<Vec<_>>();
        for [px, pz] in centers {
            for cx in (px - EFFECT_CHUNKS)..=(px + EFFECT_CHUNKS) {
                for cz in (pz - EFFECT_CHUNKS)..=(pz + EFFECT_CHUNKS) {
                    let chunk = [cx, cz];
                    if host.chunk(level, chunk).is_none() {
                        continue;
                    }
                    let Some(store) = store_of(host, chunk) else {
                        continue;
                    };
                    for (pos, amount) in store.spots().collect::<Vec<_>>() {
                        if in_overworld || in_nether {
                            grass_die_at(host, level, pos, amount);
                        }
                        if in_overworld {
                            plant_boost_at(host, level, pos, amount);
                        }
                        // `ReplenishingEffect.appliesHere` is unconditional;
                        // its container accepts only the Overworld aura type,
                        // which is the gate inside this pass.
                        if in_overworld {
                            replenish_at(host, level, pos);
                        }
                        if balance {
                            balance_at(host, pos);
                        }
                        if explosion_due_now {
                            explosion_at(host, level, pos, amount);
                        }
                        if breathless_due_now {
                            breathless_at(host, level, pos, amount);
                        }
                        // `SpreadEffect.appliesHere`: unconditional.
                        spread_at(host, level, pos);
                        // `CacheRechargeEffect.appliesHere` is unconditional
                        // (its config aside); registered eighth, after spread.
                        cache_recharge_at(host, level, pos);
                        // `AnimalEffect.appliesHere` is its config (default
                        // true); registered ninth, after cache-recharge.
                        // Only the hatch branch is ported (the breed branch
                        // is blocked(no-set-in-love-handle)).
                        if animal_due_now {
                            animal_hatch_at(host, level, pos, amount);
                        }
                        // `OreSpawnEffect.appliesHere`: overworld or
                        // nether (the else arm is exactly the nether);
                        // registered tenth, after animal.
                        if ore_due_now && (in_overworld || in_nether) {
                            ore_spawn_at(host, level, pos, amount, tick, in_nether);
                        }
                        // `NetherGrassEffect.appliesHere`: nether only;
                        // registered eleventh, after ore spawn. Its gate
                        // is the same 40-tick due shape on this driver.
                        if in_nether && nether_grass_grow_due(tick) {
                            nether_grass_grow_at(host, level, pos, amount, tick);
                        }
                        if in_nether {
                            nether_decay_at(host, level, pos, amount);
                        }
                        // `AngerEffect` is registered last, and its 100-tick
                        // gate is the same due flag breathless rides.
                        if breathless_due_now {
                            anger_at(host, level, pos, amount);
                        }
                        // `AuraChunk.update`'s fizzle-out, after the spot's effects.
                        spread_fizzle_at(host, pos);
                    }
                }
            }
        }
    }
}

/// One spot's grass-die pass. The threshold, the target choice and the block
/// mapping live in [`runtime`]; this function only reads and writes blocks.
fn grass_die_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], amount: i32) {
    let (sum, count) = area_spots(host, pos, GRASS_DIE_RADIUS);
    let area = DEFAULT_AURA.saturating_add(sum);
    let Some(params) = grass_die(amount, area, count as i32) else {
        return;
    };
    for target in grass_die_targets(pos, &params) {
        let Some(block_key) = level.block(host, target) else {
            continue;
        };
        let id = block_key.id(host);
        // The installed game's merged leaves tag (datapacks and content mods
        // included), not a baked id list; None before tags load is inert for
        // the leaf branch in the runtime rule.
        let in_leaves_tag = host.block_in_tag(block_key, LEAVES_TAG);
        let Some(replacement) = grass_die_replacement(&id, in_leaves_tag) else {
            continue;
        };
        let Some(state) = host.block_state_id(replacement) else {
            continue;
        };
        let _ = level.set_block(
            host,
            target,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

/// One spot's nether-decay pass (`NetherDecayEffect.update`'s degrade branch).
/// The threshold, the target choice and the block mapping live in [`runtime`];
/// this function only reads and writes blocks. The artefact's fire branch is
/// not ported: the pin exposes no public `canBePlacedAt`/`getState` fire
/// helper to mods (`blocked(no-public-fire-helper)` in `notes.md`), and a
/// just-degraded solid block could not be ignited in the same attempt anyway
/// because fire placement needs air at the target. No aura is drained: the
/// effect spends nothing, upstream and here.
fn nether_decay_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], amount: i32) {
    let (sum, count) = area_spots(host, pos, NETHER_DECAY_RADIUS);
    let area = DEFAULT_AURA.saturating_add(sum);
    let Some(params) = nether_decay(amount, area, count as i32) else {
        return;
    };
    for target in nether_decay_targets(pos, &params) {
        let Some(block_key) = level.block(host, target) else {
            continue;
        };
        let id = block_key.id(host);
        // The installed game's merged nylium tag, as the leaves branch does;
        // None before tags load is inert for the nylium branch in the rule.
        let in_nylium_tag = host.block_in_tag(block_key, NYLIUM_TAG);
        let Some(replacement) = nether_decay_replacement(&id, in_nylium_tag) else {
            continue;
        };
        let Some(state) = host.block_state_id(replacement) else {
            continue;
        };
        let _ = level.set_block(
            host,
            target,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

/// Whether the block at `pos` is empty, for the `Helper.getClosestAirAboveGround` scan.
fn block_is_empty(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    match level.block(host, pos) {
        None => true,
        Some(key) => matches!(
            key.id(host).as_str(),
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
        ),
    }
}

/// `Helper.getClosestAirAboveGround(level, raw, dist / 2).below()`: the first
/// empty block whose below neighbour is not empty, scanning above then below
/// (`i = 0..radius`), and the block under it — the plant a scatter point lands on.
fn plant_pos_for(host: &dyn Host, level: LevelRef, raw: [i32; 3], dist: i32) -> [i32; 3] {
    for i in 0..dist / 2 {
        for candidate in [[raw[0], raw[1] + i, raw[2]], [raw[0], raw[1] - i, raw[2]]] {
            let below = [candidate[0], candidate[1] - 1, candidate[2]];
            if block_is_empty(host, level, candidate) && !block_is_empty(host, level, below) {
                return below;
            }
        }
    }
    [raw[0], raw[1] - 1, raw[2]]
}

/// One spot's replenishing pass (`ReplenishingEffect.update`), every effect
/// second in the Overworld. The threshold, the radius-25 sphere and the
/// passive drain live in [`runtime`]; this function enumerates the block
/// entities of the radius-25 box through the pin's public
/// `LevelRef::block_entities` (the `Helper.getBlockEntitiesInArea` analogue:
/// loaded chunks, maxima exclusive, hence the `+1`), keeps the ancient
/// leaves by block identity, drains the picked container through the saved
/// compound (the accessor's client update is upstream's `sendToClients`),
/// and stores what moved into the effect spot `aimForZero`, as upstream's
/// `storeAura(pos, drained)` overload does. The amount is re-read live, the
/// balance precedent. A `None` enumeration (a box over more than 64 chunks
/// can never arise at radius 25, which spans at most 5x5) simply passes.
fn replenish_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let amount = amount_at(host, pos);
    if amount >= 0 {
        return;
    }
    let min = [
        pos[0] - REPLENISH_RADIUS,
        pos[1] - REPLENISH_RADIUS,
        pos[2] - REPLENISH_RADIUS,
    ];
    let max = [
        pos[0] + REPLENISH_RADIUS + 1,
        pos[1] + REPLENISH_RADIUS + 1,
        pos[2] + REPLENISH_RADIUS + 1,
    ];
    let Some(ats) = level.block_entities(host, min, max) else {
        return;
    };
    let mut candidates = Vec::new();
    for at in ats {
        if !is_block(host, level, at.pos, &ANCIENT_KEY) {
            continue;
        }
        let Some(stored) = host
            .block_entity(level, at.pos)
            .and_then(|entity| entity.data(host))
            .map(|nbt| read_int(&nbt, KEY_AURA).clamp(0, ANCIENT_LEAVES_AURA))
        else {
            continue;
        };
        candidates.push((at.pos, stored));
    }
    let Some(pick) = replenish_pick(pos, amount, &candidates) else {
        return;
    };
    let mut data = Compound::new();
    write_int(&mut data, KEY_AURA, pick.remaining);
    if merge_data(host, level, pick.pos, data) {
        store_at(host, pos, pick.drained);
    }
}

/// One spot's balance pass (`BalanceEffect.update`), due every 200 ticks in
/// every dimension. The threshold, the search and transfer radii and the
/// amount live in [`runtime`]; this function sums the positive spots in the
/// search radius, picks the deepest indebted spot in the transfer radius
/// (none in debt: upstream's `getLowestSpot(..., null)` is null and the pass
/// does nothing), stores spot/50 there `aimForZero`, and drains exactly what
/// was stored from the effect spot — so the area's aura is conserved. The
/// amount is re-read live, as upstream reads the spot's current value: a
/// grass/plant pass earlier in this second may already have moved it.
fn balance_at(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let amount = amount_at(host, pos);
    let Some(search_radius) = balance_search_radius(amount) else {
        return;
    };
    let positive = positive_spots(host, pos, search_radius);
    let Some(lowest) = lowest_spot(host, pos, balance_radius(positive)) else {
        return;
    };
    let stored = store_at(host, lowest, balance_amount(amount));
    drain_at(host, pos, stored);
}

/// One spot's explosion pass (`ExplosionEffect.update`), due every 40 ticks
/// in every dimension. The threshold, chance gate, strength and reach live
/// in [`runtime`]; this function reads the radius-85 area, resolves the
/// spot column's WORLD_SURFACE height through the pin's public
/// `surface_heights`, keeps upstream's loaded-and-in-reach refusals (an
/// unloaded column answers no height), and sets the blast off through
/// `LevelRef::explode` at the block centre, sourceless, with no fire.
/// Upstream's `BlockInteraction.DESTROY` maps to the pin's
/// `ExplosionInteraction::Block` — the block-breaking variant; its drops
/// may decay under `block_explosion_drop_decay` where DESTROY's do not
/// (recorded deviation). The artefact's `explosionEffect` config gate is
/// not ported (no config surface here, as every landed effect slice), and
/// the gaussian centre scatter is the spot column (see
/// [`runtime::explosion_target`]).
fn explosion_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], amount: i32) {
    let Some(params) = explosion(
        amount,
        area_aura(host, pos, EXPLOSION_RADIUS),
        explosion_coin(),
    ) else {
        return;
    };
    let Some(dimension) = level.dimension().id(host) else {
        return;
    };
    let Ok(mut heights) =
        host.surface_heights(&dimension, &[(pos[0], pos[2])], Heightmap::WorldSurface)
    else {
        return;
    };
    let Some(surface_y) = heights.pop().flatten() else {
        return;
    };
    let Some(target) = explosion_target(pos, surface_y, &params) else {
        return;
    };
    let centre = [
        f64::from(target[0]) + 0.5,
        f64::from(target[1]) + 0.5,
        f64::from(target[2]) + 0.5,
    ];
    let _ = level.explode(
        host,
        None,
        centre,
        params.strength,
        false,
        ExplosionInteraction::Block,
        ExplosionSettings::default(),
    );
}

/// One spot's spread pass (`SpreadEffect.update`), in every dimension. The
/// floors, the exact total, the offset choice and the origin rule live in
/// [`runtime`]; this function reads the live spot and its radius-25 area,
/// then moves `perSide` installments (the last clamped to the remainder)
/// toward the emptiest (draining) or fullest (filling) of the six offsets 15
/// blocks out that are loaded and inside the build height, storing/draining
/// at the lowest/highest spot within radius 14 of the chosen offset (the
/// offset itself when none qualifies). A recipient that still exists after
/// its installment and carries no origin inherits the source's origin, or
/// the source position. The loop breaks on a zero-move installment instead
/// of spinning as upstream's unguarded `while` would.
fn spread_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let amount = amount_at(host, pos);
    let Some(plan) = spread_gate(amount, area_aura(host, pos, SPREAD_AREA_RADIUS)) else {
        return;
    };
    let source_origin = original_at(host, pos);
    let build_height = level
        .dimension_type(host)
        .map(|kind| (kind.min_y, kind.min_y + kind.height));
    let mut remaining = plan.to_move;
    for _ in 0..SPREAD_MAX_INSTALLMENTS {
        if remaining <= 0 {
            break;
        }
        let offsets = spread_offsets(pos);
        let mut amounts = [None; 6];
        for (index, offset) in offsets.iter().enumerate() {
            let loaded = host
                .chunk(level, [offset[0] >> 4, offset[2] >> 4])
                .is_some();
            let in_height =
                build_height.is_some_and(|(min_y, max_y)| offset[1] >= min_y && offset[1] <= max_y);
            if loaded && in_height {
                amounts[index] = Some(area_aura(host, *offset, SPREAD_TARGET_RADIUS));
            }
        }
        let Some(index) = spread_choice(&amounts, plan.drain) else {
            break;
        };
        let offset = offsets[index];
        let target = if plan.drain {
            lowest_spot(host, offset, SPREAD_TARGET_RADIUS)
        } else {
            highest_spot(host, offset, SPREAD_TARGET_RADIUS)
        }
        .unwrap_or(offset);
        let installment = spread_installment(plan.per_side, remaining);
        if installment <= 0 {
            break;
        }
        let moved = if plan.drain {
            let moved = store_at(host, target, installment);
            drain_at(host, pos, moved);
            moved
        } else {
            let moved = drain_at(host, target, installment);
            store_at(host, pos, moved);
            moved
        };
        if moved <= 0 {
            break;
        }
        if amount_at(host, target) != 0 && original_at(host, target).is_none() {
            set_original_at(host, target, spread_origin_for(source_origin, pos));
        }
        remaining = remaining.saturating_sub(moved);
    }
}

/// The fizzle-out after a spot's effects (`AuraChunk.update`): a positive
/// spot whose spread origin is at least `SPREAD_RANGE`-far is drained dry.
fn spread_fizzle_at(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let amount = amount_at(host, pos);
    if amount > 0 && spread_fizzles(pos, amount, original_at(host, pos)) {
        drain_at(host, pos, amount);
    }
}

/// One spot's cache-recharge pass (`CacheRechargeEffect.update`), every effect
/// second in every dimension. The gate, reach and amount live in [`runtime`];
/// this function inflates the spot block's box by `dist` (upstream's
/// `new AABB(pos).inflate(dist)`), scans the players whose bounds meet it, and
/// for each takes the first aura-cache stack in their inventory
/// (`Helper.getEquippedItem`'s slot order; the pin has no Curios surface for the
/// branch upstream checks first), stores what fits of the pass's amount into it
/// through the in-place slot write, and drains exactly what was stored from the
/// effect spot (live amount, the replenishing precedent — upstream's spot is the
/// live `DrainSpot`), skipping a player an active cache-recharge powder
/// covers. One upstream behaviour is not reproduced, recorded in `notes.md`:
/// the full-amount drain past a nearly full container (the port drains the
/// stored amount only). The `cacheRechargeEffect` config gate likewise has no
/// surface here, as every landed effect slice records.
fn cache_recharge_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let amount = amount_at(host, pos);
    let (sum, count) = area_spots(host, pos, CACHE_RECHARGE_RADIUS);
    let area = DEFAULT_AURA.saturating_add(sum);
    let Some(params) = cache_recharge(amount, area, count as i32) else {
        return;
    };
    let dist = f64::from(params.dist);
    let min = [
        f64::from(pos[0]) - dist,
        f64::from(pos[1]) - dist,
        f64::from(pos[2]) - dist,
    ];
    let max = [
        f64::from(pos[0]) + 1.0 + dist,
        f64::from(pos[1]) + 1.0 + dist,
        f64::from(pos[2]) + 1.0 + dist,
    ];
    let Some(entities) = level.entities_in(host, min, max) else {
        return;
    };
    let players: Vec<mod_api::PlayerRef> = host
        .players()
        .server_players()
        .into_iter()
        .filter(|player| player.level(host) == Some(level))
        .filter(|player| entities.contains(&player.entity()))
        .collect();
    for player in players {
        // `CacheRechargeEffect.update`: an active cache-recharge powder over
        // the player inhibits the recharge for this pass.
        let player_pos = player.entity().position(&*host).map(|at| {
            [
                at[0].floor() as i32,
                at[1].floor() as i32,
                at[2].floor() as i32,
            ]
        });
        if player_pos.is_some_and(|at| powder_active_at(host, "naturesaura:cache_recharge", at)) {
            continue;
        }
        let Some(slots) = player.inventory_slots(host) else {
            continue;
        };
        let carried: Vec<(u32, bool, i32)> = slots
            .iter()
            .map(|(slot, stack)| {
                (
                    *slot,
                    stack.item().id(&*host) == AURA_CACHE,
                    stack.get(&AuraData).unwrap_or(0),
                )
            })
            .collect();
        let Some((slot, stored)) = cache_pick(&carried) else {
            continue;
        };
        let Some(new_stored) = cache_store(stored, params.amount) else {
            continue;
        };
        let Some((_, mut stack)) = slots.into_iter().find(|(s, _)| *s == slot) else {
            continue;
        };
        if stack.set(&AuraData, new_stored).is_err() {
            continue;
        }
        if player.update_inventory_slot(host, slot, stack).is_err() {
            continue;
        }
        drain_at(host, pos, new_stored - stored);
    }
}

/// One spot's animal hatch pass (`AnimalEffect.update`'s egg branch), due
/// every 200 ticks in every dimension. The threshold, reach and egg-age
/// rule live in [`runtime`]; this function applies the artefact's own
/// order: at or over [`ANIMAL_MAX_ANIMALS`] animals in the inflated box
/// the whole pass returns; per item entity in the box, an active animal
/// powder at the item's block position enables the hatch (the enabling
/// polarity, against plant-boost/cache-recharge inhibition), one egg is
/// consumed (the entity dies at count 1), a baby chicken spawns at the
/// item through `LevelRef::spawn_mob` + `MobRef::set_baby(true)` — the
/// pin's exactly -24,000 start age — and exactly
/// [`runtime::ANIMAL_HATCH_COST`] drains from the fullest spot in radius
/// 35 of the item, defaulting to the effect spot. The breed branch is
/// `blocked(no-set-in-love-handle)` and is not attempted; the
/// `animalEffect` config gate is not ported (default-on, as every landed
/// effect slice).
fn animal_hatch_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], amount: i32) {
    let (sum, count) = area_spots(host, pos, ANIMAL_RADIUS);
    let area = DEFAULT_AURA.saturating_add(sum);
    let Some(params) = animal(amount, area, count as i32) else {
        return;
    };
    let dist = f64::from(params.dist);
    let min = [
        f64::from(pos[0]) - dist,
        f64::from(pos[1]) - dist,
        f64::from(pos[2]) - dist,
    ];
    let max = [
        f64::from(pos[0]) + 1.0 + dist,
        f64::from(pos[1]) + 1.0 + dist,
        f64::from(pos[2]) + 1.0 + dist,
    ];
    let Some(entities) = level.entities_in(host, min, max) else {
        return;
    };
    let animals = entities
        .iter()
        .filter(|entity| {
            entity
                .kind(&*host)
                .is_some_and(|kind| host.entity_type_is_animal(&kind.id(&*host)))
        })
        .count();
    if animals >= ANIMAL_MAX_ANIMALS {
        return;
    }
    for entity in entities {
        let Some(item) = host.item_entity(entity) else {
            continue;
        };
        let Some(stack) = item.stack(&*host) else {
            continue;
        };
        let Some(age) = item.age(&*host) else {
            continue;
        };
        if !hatch_ready(&stack.item().id(&*host), age) {
            continue;
        }
        let Some(at) = entity.position(&*host) else {
            continue;
        };
        let block = [
            at[0].floor() as i32,
            at[1].floor() as i32,
            at[2].floor() as i32,
        ];
        if !powder_active_at(host, "naturesaura:animal", block) {
            continue;
        }
        if stack.count() <= 1 {
            let _ = entity.discard(host);
        } else if let Some(smaller) = ItemStack::new(stack.item(), stack.count() - 1) {
            let _ = item.set_stack(host, smaller);
        }
        if let Some(chicken) = level.spawn_mob(host, "minecraft:chicken", at, SpawnReason::Breeding)
            && let Some(mob) = host.mob(chicken)
        {
            let _ = mob.set_baby(host, true);
        }
        let spot = highest_spot(host, block, ANIMAL_DRAIN_RADIUS).unwrap_or(pos);
        drain_at(host, spot, runtime::ANIMAL_HATCH_COST);
    }
}

/// One spot's ore-spawn pass (`OreSpawnEffect.update`), due every 40
/// ticks in the Overworld and the Nether. The threshold, the weighted
/// family tables, the dimension arm, the drain formula and the target
/// scatter live in [`runtime`]; this function reads the installed
/// game's merged `c:ores/*` tags through the pin's tag service (the
/// artefact's `BuiltInRegistries.BLOCK.getTag` loop), converts the
/// first found base block (stone in the Overworld, netherrack in the
/// Nether) under an active ore_spawn powder to the picked family's
/// first member, and drains by the family's weight from the fullest
/// spot in radius 30. Deviations, recorded: the deterministic scatter
/// and roll (runtime), the placement state is the block's default
/// (upstream's fake-player context chooses the same for ores), and the
/// `SPAWN_EXCEPTIONS` config set is empty without a config surface.
fn ore_spawn_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    amount: i32,
    tick: i64,
    nether: bool,
) {
    let (required_block, table) = ore_branch(nether);
    let (sum, count) = area_spots(host, pos, ORE_SPAWN_RADIUS);
    let area = DEFAULT_AURA.saturating_add(sum);
    let Some(params) = ore_spawn(amount, area, count as i32) else {
        return;
    };
    // The pass is inert without an active ore_spawn powder in the
    // inflated box (the enabling polarity): the first target being the
    // spot itself means the spot's own coverage is the gate, and every
    // later attempt re-checks coverage at its target.
    if !powder_active_at(host, "naturesaura:ore_spawn", pos) {
        return;
    }
    // The membered families, in table order, each with its first
    // non-air member in the tag's vanilla order (upstream iterates the
    // holders and places the first usable one).
    let mut entries: Vec<(&str, i32, String)> = Vec::new();
    for &(tag, weight) in table {
        let Ok(id) = Identifier::parse(tag) else {
            continue;
        };
        let Some(key) = host.tags().key(&id) else {
            continue;
        };
        let Some(members) = host.tags().blocks(key) else {
            continue;
        };
        let Some(first) = members
            .iter()
            .map(|member| member.id(&*host))
            .find(|member| member != "minecraft:air")
        else {
            continue;
        };
        entries.push((tag, weight, first));
    }
    let weighted: Vec<(&str, i32)> = entries
        .iter()
        .map(|(tag, weight, _)| (*tag, *weight))
        .collect();
    let Some((picked_tag, weight)) = ore_pick(&weighted, ore_roll(pos, tick)) else {
        return;
    };
    let Some((_, _, target_block)) = entries.iter().find(|(tag, _, _)| *tag == picked_tag) else {
        return;
    };
    let dist2 = i64::from(params.dist) * i64::from(params.dist);
    for target in ore_targets(pos, &params, tick) {
        let dx = i64::from(target[0] - pos[0]);
        let dy = i64::from(target[1] - pos[1]);
        let dz = i64::from(target[2] - pos[2]);
        if dx * dx + dy * dy + dz * dz > dist2 {
            continue;
        }
        if target != pos && !powder_active_at(host, "naturesaura:ore_spawn", target) {
            continue;
        }
        let Some(block_key) = level.block(host, target) else {
            continue;
        };
        if block_key.id(&*host) != required_block {
            continue;
        }
        let Some(state) = host.block_state_id(target_block) else {
            continue;
        };
        if level
            .set_block(
                host,
                target,
                state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            )
            .is_err()
        {
            continue;
        }
        let spot = highest_spot(host, target, ORE_SPAWN_DRAIN_RADIUS).unwrap_or(pos);
        drain_at(host, spot, ore_drain(weight));
        break;
    }
}

/// One spot's nether-grass growth pass (`NetherGrassEffect.update`), due
/// every 40 ticks in the Nether. The threshold, attempt count, scatter and
/// conversion rule live in [`runtime`]; this function scans each target's
/// column `y - 5 ..= y + 5` as upstream does, skips a goal an active
/// nether_grass powder inhibits (the inhibiting polarity, per goal, no
/// spot-level gate) or whose cell above is face-sturdy down through the
/// pin's `LevelRef::block_face_sturdy` read, converts the first
/// netherracks-tag block found in the column to the mod's nether grass,
/// and drains exactly [`NETHER_GRASS_GROW_COST`] from the fullest spot in
/// radius [`NETHER_GRASS_GROW_DRAIN_RADIUS`] of it. Deviations, recorded:
/// the deterministic scatter (runtime), an unknown sturdy answer is inert
/// rather than a conversion (runtime), and the `PLANT_BOOST` particles
/// packet is not fired (the moss/flower/oak particle precedent).
fn nether_grass_grow_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    amount: i32,
    tick: i64,
) {
    let (sum, count) = area_spots(host, pos, NETHER_GRASS_GROW_RADIUS);
    let area = DEFAULT_AURA.saturating_add(sum);
    let Some(params) = nether_grass_grow(amount, area, count as i32) else {
        return;
    };
    let Some(state) = host.block_state_id("naturesaura:nether_grass") else {
        return;
    };
    let limit = i64::from(params.dist) * i64::from(params.dist);
    for target in nether_grass_grow_targets(pos, &params, tick) {
        for y_off in -5..=5 {
            let goal = [target[0], target[1] + y_off, target[2]];
            let dx = i64::from(goal[0] - pos[0]);
            let dy = i64::from(goal[1] - pos[1]);
            let dz = i64::from(goal[2] - pos[2]);
            if dx * dx + dy * dy + dz * dz > limit {
                continue;
            }
            if powder_active_at(host, "naturesaura:nether_grass", goal) {
                continue;
            }
            let above = [goal[0], goal[1] + 1, goal[2]];
            let sturdy = level.block_face_sturdy(host, above, BlockFace::Down, SupportType::Full);
            let Some(block_key) = level.block(host, goal) else {
                continue;
            };
            let in_tag = host.block_in_tag(block_key, NETHER_RACKS_TAG);
            if !nether_grass_grow_converts(in_tag, sturdy) {
                continue;
            }
            if level
                .set_block(
                    host,
                    goal,
                    state,
                    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
                )
                .is_err()
            {
                continue;
            }
            let spot = highest_spot(host, goal, NETHER_GRASS_GROW_DRAIN_RADIUS).unwrap_or(pos);
            drain_at(host, spot, NETHER_GRASS_GROW_COST);
            break;
        }
    }
}

/// One spot's breathless pass (`BreathlessEffect.update`), due every 100
/// ticks in every dimension. The threshold, reach and amplifier live in
/// [`runtime`]; this function inflates the spot block's box by `dist` on
/// every side (upstream's `new AABB(pos).inflate(dist)`), scans the living
/// entities whose bounds meet it, and gives each the effect for
/// [`BREATHLESS_DURATION`] ticks through `LivingRef::add_effect` — the
/// game's own `addEffect` path, past `canBeAffected` for mobs. The
/// artefact's `breathlessEffect` config gate is not ported (no config
/// surface here, as every landed effect slice).
fn breathless_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], amount: i32) {
    let Some(params) = breathless(amount, area_aura(host, pos, BREATHLESS_RADIUS)) else {
        return;
    };
    let Some(key) = BREATHLESS_KEY.get().copied() else {
        return;
    };
    let dist = f64::from(params.dist);
    let min = [
        f64::from(pos[0]) - dist,
        f64::from(pos[1]) - dist,
        f64::from(pos[2]) - dist,
    ];
    let max = [
        f64::from(pos[0]) + 1.0 + dist,
        f64::from(pos[1]) + 1.0 + dist,
        f64::from(pos[2]) + 1.0 + dist,
    ];
    let Some(entities) = level.entities_in(host, min, max) else {
        return;
    };
    let effect = ActiveEffect::new(key, BREATHLESS_DURATION, params.amp, false, true, true);
    for entity in entities {
        if let Some(living) = host.living(entity) {
            let _ = living.add_effect(host, &effect);
        }
    }
}

/// One spot's anger pass (`AngerEffect.update`), due every 100 ticks in
/// every dimension and registered last. The threshold and reach live in
/// [`runtime`]; this function inflates the spot block's box by `dist` on
/// every side (upstream's `new AABB(pos).inflate(dist)`), scans the mobs
/// whose bounds meet it, keeps the vanilla `NeutralMob` species by entity
/// id (the pin exposes no class test), and sets each on the nearest
/// player in its level within 25 blocks through `MobRef::set_target` —
/// the pin's `Mob.setTarget` write, which runs the species' own setter
/// side effects and refuses a creative or spectator player, as upstream's
/// `asValidTarget` chain does. The mob's own tick then derives its
/// persistent anger target from the new target. The artefact's
/// `angerEffect` config gate is not ported (no config surface here, as
/// every landed effect slice).
fn anger_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], amount: i32) {
    let Some(params) = anger(amount, area_aura(host, pos, ANGER_RADIUS)) else {
        return;
    };
    let dist = f64::from(params.dist);
    let min = [
        f64::from(pos[0]) - dist,
        f64::from(pos[1]) - dist,
        f64::from(pos[2]) - dist,
    ];
    let max = [
        f64::from(pos[0]) + 1.0 + dist,
        f64::from(pos[1]) + 1.0 + dist,
        f64::from(pos[2]) + 1.0 + dist,
    ];
    let Some(entities) = level.entities_in(host, min, max) else {
        return;
    };
    let targets: Vec<([f64; 3], mod_api::LivingRef)> = host
        .players()
        .server_players()
        .iter()
        .filter(|player| player.level(host) == Some(level))
        .filter_map(|player| {
            let entity = player.entity();
            let at = entity.position(host)?;
            let living = host.living(entity)?;
            Some((at, living))
        })
        .collect();
    if targets.is_empty() {
        return;
    }
    let positions: Vec<[f64; 3]> = targets.iter().map(|(at, _)| *at).collect();
    for entity in entities {
        let Some(mob) = host.mob(entity) else {
            continue;
        };
        let Some(kind) = entity.kind(&*host) else {
            continue;
        };
        if !is_neutral_mob(&kind.id(&*host)) {
            continue;
        }
        let Some(mob_pos) = entity.position(host) else {
            continue;
        };
        let Some(index) = anger_target_player(mob_pos, &positions) else {
            continue;
        };
        let _ = mob.set_target(host, Some(targets[index].1));
    }
}

/// One spot's plant-boost pass (`PlantBoostEffect.update`). The threshold, the
/// target choice and the exemption list live in [`runtime`]; this function only
/// resolves plants, asks the pin's public `LevelRef::bone_meal` handle to grow
/// one, and drains exactly [`PLANT_BOOST_COST`] from the fullest spot in radius
/// [`PLANT_BOOST_DRAIN_RADIUS`] of it (the effect spot when none holds aura),
/// as upstream does after a valid bonemeal target.
fn plant_boost_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], amount: i32) {
    let (sum, count) = area_spots(host, pos, PLANT_BOOST_RADIUS);
    let area = DEFAULT_AURA.saturating_add(sum);
    let Some(params) = plant_boost(amount, area, count as i32) else {
        return;
    };
    let limit = i64::from(params.dist) * i64::from(params.dist);
    // One bonemeal (and one 3,500 drain) per plant per pass: upstream's random
    // attempts can re-hit a plant within a pass, but the port's deterministic
    // scatter starting at the spot would always re-hit it — recorded deviation.
    let mut seen: Vec<[i32; 3]> = Vec::new();
    for raw in plant_boost_targets(pos, &params) {
        let plant_pos = plant_pos_for(host, level, raw, params.dist);
        let dx = i64::from(plant_pos[0]) - i64::from(pos[0]);
        let dy = i64::from(plant_pos[1]) - i64::from(pos[1]);
        let dz = i64::from(plant_pos[2]) - i64::from(pos[2]);
        if dx * dx + dy * dy + dz * dz > limit || seen.contains(&plant_pos) {
            continue;
        }
        seen.push(plant_pos);
        let Some(block_key) = level.block(host, plant_pos) else {
            continue;
        };
        if plant_boost_exempt(&block_key.id(host)) {
            continue;
        }
        // `PlantBoostEffect.update`: an active plant-boost powder over this
        // plant inhibits its growth (and no aura is drained for it).
        if powder_active_at(host, "naturesaura:plant_boost", plant_pos) {
            continue;
        }
        if !level.bone_meal(host, plant_pos) {
            continue;
        }
        let drain_pos = highest_spot(host, plant_pos, PLANT_BOOST_DRAIN_RADIUS).unwrap_or(pos);
        drain_at(host, drain_pos, PLANT_BOOST_COST);
    }
}

// ---------------------------------------------------------------------------
// Placing a powder (`ItemEffectPowder.useOn`)
// ---------------------------------------------------------------------------

/// The powder item's Part: right-clicking a block with a powder stack places
/// its carrier above the clicked point and pays the whole stack as the
/// powder's range (`EntityEffectInhibitor.place(level, stack, hit.x,
/// hit.y + 1, hit.z)`, then `stack.setCount(0)`).
struct PowderItemPart;

#[mod_api::horizon_part]
impl ItemPart for PowderItemPart {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // Upstream places even an effect-less stack and crashes doing so (the
        // colour lookup unboxes null); the port refuses the placement
        // instead — the recorded defect fix.
        let effect = event.stack.get(&EffectPowderData)?;
        if effect.is_empty() || !POWDER_EFFECTS.contains(&effect.as_str()) {
            return None;
        }
        let count = event.stack.count();
        if count == 0 {
            return None;
        }
        let Ok(amount) = i32::try_from(count) else {
            return None;
        };
        let hit = event.hit.point;
        let at = [hit[0], hit[1] + 1.0, hit[2]];
        let hand = ItemPlace::PlayerHand {
            player: event.player,
            hand: event.hand,
        };
        let resource = ItemResource::of(event.stack);
        // The summon compound must carry the row's UUID: the pin's general
        // record load refuses a tree whose envelope has none (its mob loads
        // generate one instead; the general path does not), so the port
        // mints one from the placing player's uuid and a running counter.
        let serial = POWDER_SERIAL
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_add(1);
        let mixed = event.player
            ^ u128::from(serial).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ u128::from(serial.rotate_left(32));
        let mut summon_nbt = Compound::new();
        summon_nbt.insert(
            "UUID".into(),
            Tag::IntArray(vec![
                mixed as i32,
                (mixed >> 32) as i32,
                (mixed >> 64) as i32,
                (mixed >> 96) as i32,
            ]),
        );
        let placed = host
            .transaction(|host, tx| {
                // A creative player's hand gives without losing any (the
                // altar precedent); upstream's `setCount(0)` empties it even
                // there — recorded deviation.
                let _ = hand.extract(host, tx, &resource, count);
                let dimension = host.dimension();
                let id = host
                    .summon(dimension, EFFECT_INHIBITOR, at, summon_nbt)
                    .ok_or(())?;
                let entity = host.entity(id).ok_or(())?;
                InhibitorPart::edit_state(host, entity, |_, state| {
                    *state = PowderState {
                        effect: effect.clone(),
                        amount,
                    };
                })
                .map_err(|_| ())?;
                Ok::<(), ()>(())
            })
            .is_ok();
        placed.then_some(InteractionResult::Success)
    }
}

// ---------------------------------------------------------------------------
// The aura cache's shift-recharge (`ItemAuraCache.inventoryTick`)
// ---------------------------------------------------------------------------

/// The aura cache's Part: `ItemAuraCache.inventoryTick` - while the carrying
/// player sneaks, a cache holding aura repairs one carried rechargeable item
/// (the mod's armour in any slot, its tools only in the selected slot) by one
/// damage point for exactly 300 aura (the recharge providers' drain amount).
struct AuraCachePart;

#[mod_api::horizon_part]
impl ItemPart for AuraCachePart {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(player) = host.players().acting_player() else {
            return;
        };
        // `player.isShiftKeyDown()`: the server-side crouch pose.
        if !player.entity().is_crouching(&*host).unwrap_or(false) {
            return;
        }
        // The cache's own container (`stackIn.getCapability(AURA_CONTAINER…)`):
        // an empty one returns before the scan.
        let stored = event.stack.get(&AuraData).unwrap_or(0);
        if stored <= 0 {
            return;
        }
        let Some(slots) = player.inventory_slots(&*host) else {
            return;
        };
        let targets: Vec<RechargeTarget> = slots
            .iter()
            .filter_map(|(slot, stack)| {
                let needs_selected = recharge_rule(&stack.item().id(&*host))?;
                Some(RechargeTarget {
                    slot: *slot,
                    damage: stack.damage(),
                    needs_selected,
                })
            })
            .collect();
        let selected = player.selected_slot(&*host);
        let Some((target, repair)) = cache_repair_pick(stored, &targets, selected) else {
            return;
        };
        let Some((_, carried)) = slots.iter().find(|(slot, _)| *slot == target.slot) else {
            return;
        };
        let mut repaired = carried.clone();
        repaired.set_damage(repair.damage_after);
        let cache = ItemPlace::PlayerSlot {
            player: player.uuid(),
            slot: event.slot,
        };
        // One transaction for both writes: the repair lands first, and a cache
        // write that does not (a stale cache place, a refused component) aborts
        // the repair too, so no aura is created or destroyed by a half-write.
        let done = host.transaction(|host, tx| {
            player
                .set_inventory_slot(host, target.slot, Some(repaired))
                .map_err(|_| ())?;
            let mut wrote = false;
            let edited = cache.edit(host, tx, |stack| {
                wrote = stack.set(&AuraData, repair.stored_after).is_ok();
            });
            if edited && wrote { Ok(()) } else { Err(()) }
        });
        let _ = done;
    }
}

// ---------------------------------------------------------------------------
// The one impl Hooks
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Mod {
    /// Running count of authoritative ticks, advanced once per running tick.
    tick: AtomicU64,
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// `AuraChunk.update()`: once a running second, apply the drained spots' passive
    /// effect. A frozen step does not advance the world and does nothing.
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        let ServerTickPhase::ServerTickStart {
            world_running: true,
        } = event.phase
        else {
            return;
        };
        let tick = self.tick.fetch_add(1, Ordering::Relaxed) + 1;
        drain_nether_grass_decay(host);
        drain_nether_grass_bonemeal(host);
        drain_ancient_leaves_empty(host);
        drain_gold_powder(host);
        if tick.is_multiple_of(EFFECT_TICKS) {
            effects_second(
                host,
                balance_due(tick.cast_signed()),
                breathless_due(tick.cast_signed()),
                explosion_due(tick.cast_signed()),
                animal_due(tick.cast_signed()),
                ore_spawn_due(tick.cast_signed()),
                tick.cast_signed(),
            );
        }
    }

    /// `PotionBreathless.shouldApplyEffectTickThisTick`: the breathlessness
    /// tick acts when the ticks left divide by `200 >> amplifier` and the
    /// coin lands. The period and coin rules live in [`runtime`]; this hook
    /// only answers for our own effect (vanilla's base answer is no, and
    /// other mods' effects keep it).
    fn should_apply_effect_tick_this_tick(
        &self,
        _host: &dyn Host,
        event: &mut ShouldApplyEffectTickThisTickEvent,
    ) {
        if BREATHLESS_KEY.get() == Some(&event.effect) {
            event.apply =
                breathless_should_tick(event.tick_count, event.amplifier, breathless_coin());
        }
    }

    /// `PotionBreathless.applyEffectTick`: one point of magic damage on the
    /// holder, queued through the event's own hurt change (the game applies
    /// it after the hook, as vanilla applies the hurt inside its tick).
    fn apply_effect_tick(&self, _host: &dyn Host, event: &mut ApplyEffectTickEvent<'_>) {
        if BREATHLESS_KEY.get() == Some(&event.effect) {
            event.hurt("minecraft:magic", 1.0);
        }
    }

    /// `BlockOakGenerator.onTreeGrow` (NeoForge's `BlockGrowFeatureEvent`):
    /// in the Overworld, when a sapling is about to grow a fancy-oak
    /// feature and an oak generator stands within 10 blocks, downgrade the
    /// feature to its plain counterpart and queue the sapling's position
    /// on that generator; its tick generates once the tree's log is there.
    /// Any other growth is left exactly as vanilla drew it.
    fn block_grow_feature(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut BlockGrowFeatureEvent<'_>,
    ) -> Flow {
        if event.dimension != LevelDimension::Overworld {
            return Flow::Continue;
        }
        let Some(feature) = event.feature.as_deref() else {
            return Flow::Continue;
        };
        let Some(replacement) = oak_replacement(feature) else {
            return Flow::Continue;
        };
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let level = &*level;
        let is_sapling = level
            .block_state(pos)
            .and_then(|state| level.state_block(state))
            .is_some_and(is_sapling_block);
        if !is_sapling {
            return Flow::Continue;
        }
        let Some(generator) = oak_generator_search(pos, |at| {
            level
                .block_state(at)
                .and_then(|state| level.state_block(state))
                .unwrap_or_default()
                .to_owned()
        }) else {
            return Flow::Continue;
        };
        *event.feature = Some(replacement.to_owned());
        oak_queue()
            .lock()
            .expect("oak queue lock poisoned")
            .push(generator, pos);
        Flow::Continue
    }

    /// Retrieving a powder (`EntityEffectInhibitor.hurt`): any player's blow
    /// on a carrier drops its powder stack at its position and removes it,
    /// and the blow itself does nothing more. The dropped stack is the
    /// effect powder of the carrier's amount carrying its effect.
    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        let Ok(id) = u32::try_from(event.entity) else {
            return Flow::Continue;
        };
        let Some(entity) = host.entity(id) else {
            return Flow::Continue;
        };
        // The guest attack path reports an empty kind for general rows at
        // this pin (its target_type names no general type), so the resolved
        // entity kind answers when the event's does not.
        if event.kind != EFFECT_INHIBITOR
            && entity.kind(&*host).map(|key| key.id(&*host)).as_deref() != Some(EFFECT_INHIBITOR)
        {
            return Flow::Continue;
        }
        let Ok(Some(state)) = InhibitorPart::state_existing(&*host, entity) else {
            return Flow::Continue;
        };
        if state.effect.is_empty() || state.amount <= 0 {
            return Flow::Continue;
        }
        let Some(key) = POWDER_ITEM_KEY.get().copied() else {
            return Flow::Continue;
        };
        let Some(mut stack) = u32::try_from(state.amount)
            .ok()
            .and_then(|count| ItemStack::new(key, count))
        else {
            return Flow::Continue;
        };
        if stack.set(&EffectPowderData, state.effect.clone()).is_err() {
            return Flow::Continue;
        }
        let uuid = entity.uuid(host);
        if entity.spawn_at_location(host, stack, 0.0).is_err() {
            return Flow::Continue;
        }
        entity.discard(host);
        event.cancelled = true;
        if let Some(uuid) = uuid
            && let Ok(mut store) = POWDERS.get(host.attachments(), mod_api::Holder::Level)
        {
            store.remove(uuid);
            let _ = POWDERS.set(host.attachments(), mod_api::Holder::Level, store);
        }
        Flow::Continue
    }

    /// Declare the six block entity types (each held by its own block), their Parts, the
    /// altar's one item slot, the click Part and the recipe outputs.
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        assert_eq!(
            ALTAR_RECIPES.len(),
            RECIPE_COUNT,
            "the recipe table changed: RECIPE_COUNT must follow it"
        );
        let bloom = r.block_key(BLOOM);
        let altar = r.block_key(ALTAR);
        let _ = BLOOM_KEY.set(bloom);
        let _ = ALTAR_KEY.set(altar);
        let _ = ANCIENT_KEY.set(r.block_key(ANCIENT_LEAVES));
        let _ = RECIPE_OUTPUTS.set(array::from_fn(|index| {
            r.item_key(ALTAR_RECIPES[index].output)
        }));
        let _ = BREATHLESS_KEY.set(r.effect_key(BREATHLESS_ID));

        let bloom_type = r.block_entity_type(BLOOM_TYPE).blocks(&[BLOOM]).build();
        let _ = r.block_entity_part(&bloom_type, BloomPart);

        let moss_type = r
            .block_entity_type(MOSS_TYPE)
            .blocks(&[MOSS_GENERATOR])
            .build();
        let _ = r.block_entity_part(&moss_type, MossPart);

        let flower_type = r
            .block_entity_type(FLOWER_TYPE)
            .blocks(&[FLOWER_GENERATOR])
            .build();
        let _ = r.block_entity_part(&flower_type, FlowerPart);

        let oak_type = r
            .block_entity_type(OAK_TYPE)
            .blocks(&[OAK_GENERATOR])
            .build();
        let _ = r.block_entity_part(&oak_type, OakPart);

        let ancient_type = r
            .block_entity_type(ANCIENT_TYPE)
            .blocks(&[ANCIENT_LEAVES])
            .build();
        let _ = r.block_entity_part(&ancient_type, AncientPart);
        // The block hooks (random_tick) subscribe through block_part, not the
        // block-entity attachment (hosted attempt 34: the drain queue never
        // filled and the emptied cell never converted; attempt 35: one part
        // type attached both ways is refused at load).
        let ancient_block = r.block_key(ANCIENT_LEAVES);
        r.block_part(ancient_block, AncientLeavesPart);

        let altar_type = r.block_entity_type(ALTAR_TYPE).blocks(&[ALTAR]).build();
        let _ = r.block_entity_part(&altar_type, AltarEntityPart);

        r.block_container(
            &altar,
            ModContainer {
                slots: SLOT_COUNT,
                faces: array::from_fn(|_| vec![ALTAR_SLOT as usize]),
                inputs: vec![ALTAR_SLOT as usize],
                outputs: vec![ALTAR_SLOT as usize],
                menu: None,
            },
        );
        r.block_part(altar, AltarClickPart);

        let grass = r.block_key(NETHER_GRASS);
        let _ = NETHER_GRASS_KEY.set(grass);
        r.block_part(grass, NetherGrassPart);
        let decayed = r.block_key(DECAYED_LEAVES);
        r.block_part(decayed, DecayedLeavesPart);
        let golden = r.block_key(GOLDEN_LEAVES);
        r.block_part(golden, GoldenLeavesPart);
        // The gold powder wire's connection states (`BlockGoldPowder`): the
        // Part queues, the server-tick drain computes.
        let powder = r.block_key(GOLD_POWDER);
        r.block_part(powder, GoldPowderPart);

        // The inhibitor carrier (`ModRegistry.java:293-296`): a plain 1x1
        // entity, tracking range 64, update interval 20, saving its rows.
        // At this pin it is a declared general entity type; the Part's state
        // rides the entity holder (the pin test's robot pattern).
        let _ = r.declare_general_entity(
            INHIBITOR_PATH,
            GeneralEntityCategory::Misc,
            1.0,
            1.0,
            GeneralSavePolicy::Save,
            true,
            64,
            20,
            1,
            &[],
        );
        let _ = r.entity_part_with_state(EFFECT_INHIBITOR, InhibitorPart);
        let powder_key = r.item_key(EFFECT_POWDER_ITEM);
        let _ = POWDER_ITEM_KEY.set(powder_key);
        r.item_part(powder_key, PowderItemPart);
        // The aura cache's own inventory tick (`ItemAuraCache.inventoryTick`):
        // while sneaking, it recharges one carried mod armour/tool.
        let cache_key = r.item_key(AURA_CACHE);
        r.item_part(cache_key, AuraCachePart);
        // The gold fiber's use-on (`ItemGoldFiber.useOn`): converts the
        // clicked leaf into golden leaves and spends one fiber.
        let fiber_key = r.item_key(GOLD_FIBER);
        r.item_part(fiber_key, GoldFiberPart);
        // The aura bottle's fill (`ItemAuraBottle`): the empty bottle's
        // dispenser behaviour and the rebottling bottle's right-click both
        // read the area and give the typed or vacuum bottle.
        let aura_bottle_key = r.item_key(AURA_BOTTLE_ITEM);
        let _ = AURA_BOTTLE_KEY.set(aura_bottle_key);
        let vacuum_key = r.item_key(VACUUM_BOTTLE_ITEM);
        let _ = VACUUM_BOTTLE_KEY.set(vacuum_key);
        let glass_key = r.item_key("minecraft:glass_bottle");
        let _ = GLASS_BOTTLE_KEY.set(glass_key);
        r.item_part(glass_key, BottleDispensePart);
        let rebottling_key = r.item_key(REBOTTLING_BOTTLE_ITEM);
        r.item_part(rebottling_key, RebottlingPart);
    }

    /// `BlockGoldPowder`'s `IColorProvidingBlock` (`getBlockColor`): the
    /// carried redstone-dust models put `tintindex: 0` on their line faces
    /// and none on the transparent overlay, so one gold layer colours exactly
    /// the dust. The Java lambda answers `0xf4cb42` for every state, so the
    /// layer is a constant.
    fn register_block_tint_sources(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterBlockTintSourcesEvent<'_>,
    ) {
        event.sources.register(
            vec![TintLayer::Vanilla(
                VanillaTint::Constant(gold_powder_tint()),
            )],
            vec![GOLD_POWDER.to_owned()],
        );
    }

    /// `ItemAuraBottle`'s `IColorProvidingItem`: one client tint source
    /// (`naturesaura:aura_bottle`) the carried item definition names at tint
    /// index 1, colouring the bottle's `layer1` overlay with the stack's aura
    /// type while `layer0` stays white.
    fn register_item_tint_sources(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterItemTintSourcesEvent<'_>,
    ) {
        event.sources.push(AURA_BOTTLE_TINT_SOURCE.to_owned());
    }

    /// `ItemAuraBottle.getItemColor` (`tintIndex > 0 ? ARGB32.opaque(type.getColor()) : 0xFFFFFFFF`):
    /// the tint source's colour per stack, from its `naturesaura:aura_bottle_data`
    /// aura type; an absent or unknown type is `TYPE_OTHER`'s colour.
    fn item_tint_source(&self, _host: &dyn ClientHost, event: &mut ItemTintSourceEvent<'_>) {
        if event.source == AURA_BOTTLE_TINT_SOURCE {
            let aura_type = event.stack.get(&AuraBottleData).unwrap_or_default();
            event.color = aura_bottle_tint(&aura_type);
        }
    }

    /// `ItemAuraContainer.Data.TYPE`'s registration (`naturesaura:aura_data`):
    /// the component type the aura cache's stored aura rides on, declared
    /// before content loads so stack writes carrying it validate.
    fn component_types(&self, _cx: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.push(AURA_DATA.to_owned());
        // `ItemAuraBottle.Data.TYPE`'s registration (`naturesaura:aura_bottle_data`,
        // ModRegistry.java): the aura type a bottle stack carries, so the
        // `breath` row's component predicate can be given and read.
        event.types.push(AURA_BOTTLE_DATA.to_owned());
        // `ItemEffectPowder.Data.TYPE`'s registration (`naturesaura:
        // effect_powder_data`, ModRegistry.java:364): the component a powder
        // stack's effect rides on.
        event.types.push(EFFECT_POWDER_DATA.to_owned());
    }

    /// `/naturesaura aura|spot|altar|altar-build|altar-aura|drain` (upstream's own command
    /// manages aura; these read the slice's state and give the harness the same reach).
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new(
            "naturesaura aura <pos:block_pos> [radius:integer]",
        ));
        event
            .commands
            .push(Command::new("naturesaura spot <pos:block_pos>"));
        event
            .commands
            .push(Command::new("naturesaura altar <pos:block_pos>"));
        event
            .commands
            .push(Command::op("naturesaura altar-build <pos:block_pos>", 2));
        event.commands.push(Command::op(
            "naturesaura altar-aura <pos:block_pos> <amount:integer>",
            2,
        ));
        event.commands.push(Command::op(
            "naturesaura drain <pos:block_pos> <amount:integer>",
            2,
        ));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let invocation = event.command;
        let Some(CommandArgumentValue::BlockPos(pos)) = invocation.argument("pos") else {
            feedback(
                host,
                "usage: /naturesaura aura|spot|altar|altar-build|drain ...",
            );
            return Flow::Cancel;
        };
        let pos = *pos;
        match invocation.literals.get(1).map(String::as_str) {
            Some("aura") => {
                let radius = match invocation.argument("radius") {
                    Some(CommandArgumentValue::Integer(radius)) => (*radius).clamp(0, 128),
                    _ => ALTAR_RADIUS,
                };
                let (spots, count) = area_spots(host, pos, radius);
                let area = DEFAULT_AURA.saturating_add(spots);
                feedback(
                    host,
                    format!(
                        "Nature's Aura at {}, {}, {} (radius {radius}): area={area} base={DEFAULT_AURA} spots={spots} count={count}",
                        pos[0], pos[1], pos[2]
                    ),
                );
                Flow::Cancel
            }
            Some("spot") => {
                let amount = amount_at(host, pos);
                feedback(
                    host,
                    format!("Aura spot at {}, {}, {}: {amount}", pos[0], pos[1], pos[2]),
                );
                Flow::Cancel
            }
            Some("altar") => {
                // The readout names the altar's item and count: gate it like a
                // reach, so another player's altar is not read from afar.
                let Some(level) = level_of(host, invocation) else {
                    feedback(host, format!("{pos:?} is not a mod block entity."));
                    return Flow::Cancel;
                };
                if !may_read(&*host, event.source, level, pos) {
                    feedback(
                        host,
                        format!(
                            "You must be an operator or within {:.0} blocks of the altar.",
                            runtime::INSPECT_RANGE
                        ),
                    );
                    return Flow::Cancel;
                }
                let line = altar_readout(host, invocation, pos);
                feedback(host, line);
                Flow::Cancel
            }
            Some("altar-build") => {
                let placed = build_altar(host, invocation, pos);
                let (spots, _) = area_spots(host, pos, ALTAR_RADIUS);
                feedback(
                    host,
                    format!(
                        "Nature's Altar frame around {}, {}, {}: placed {placed} blocks; area={}",
                        pos[0],
                        pos[1],
                        pos[2],
                        DEFAULT_AURA.saturating_add(spots)
                    ),
                );
                Flow::Cancel
            }
            Some("altar-aura") => {
                let Some(CommandArgumentValue::Integer(amount)) = invocation.argument("amount")
                else {
                    feedback(
                        host,
                        "usage: /naturesaura altar-aura <x> <y> <z> <amount>".to_owned(),
                    );
                    return Flow::Cancel;
                };
                let amount = (*amount).clamp(0, ALTAR_MAX_AURA);
                let level = level_of(host, invocation)
                    .filter(|level| altar_block_there(&*host, *level, pos));
                let line = match level {
                    Some(level) => {
                        let mut data = Compound::new();
                        write_int(&mut data, KEY_AURA, amount);
                        if merge_data(host, level, pos, data) {
                            format!(
                                "Nature's Altar at {}, {}, {}: the container holds {amount}/{ALTAR_MAX_AURA} aura.",
                                pos[0], pos[1], pos[2]
                            )
                        } else {
                            format!("{pos:?} is not a nature's altar.")
                        }
                    }
                    None => format!("{pos:?} is not a nature's altar."),
                };
                feedback(host, line);
                Flow::Cancel
            }
            Some("drain") => {
                let Some(CommandArgumentValue::Integer(amount)) = invocation.argument("amount")
                else {
                    feedback(
                        host,
                        "usage: /naturesaura drain <x> <y> <z> <amount>".to_owned(),
                    );
                    return Flow::Cancel;
                };
                let drained = drain_at(host, pos, (*amount).max(0));
                let left = amount_at(host, pos);
                let (spots, _) = area_spots(host, pos, ALTAR_RADIUS);
                feedback(
                    host,
                    format!(
                        "Aura spot at {}, {}, {}: drained {drained}, {left} left; area={}",
                        pos[0],
                        pos[1],
                        pos[2],
                        DEFAULT_AURA.saturating_add(spots)
                    ),
                );
                Flow::Cancel
            }
            _ => {
                feedback(
                    host,
                    "usage: /naturesaura aura|spot|altar|altar-build|drain ...",
                );
                Flow::Cancel
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The altar's readout and the harness's build helper
// ---------------------------------------------------------------------------

/// Whether this command source may read the altar at `pos`: an operator, or a
/// player in the same level within [`runtime::INSPECT_RANGE`] of the block.
fn may_read(host: &dyn ServerHost, source: &CommandSource, level: LevelRef, pos: [i32; 3]) -> bool {
    let op = source.permission().level() >= LEVEL_ADMINS;
    match source {
        CommandSource::Player { player, .. } => {
            let same_level = player.level(host) == Some(level);
            let distance = player
                .entity()
                .position(host)
                .map(|at| {
                    let block = [
                        f64::from(pos[0]) + 0.5,
                        f64::from(pos[1]) + 0.5,
                        f64::from(pos[2]) + 0.5,
                    ];
                    (0..3)
                        .map(|axis| (at[axis] - block[axis]).powi(2))
                        .sum::<f64>()
                        .sqrt()
                })
                .unwrap_or(f64::MAX);
            may_inspect(op, same_level, distance)
        }
        _ => op,
    }
}

/// The altar's state as `/naturesaura altar` prints it: whether its multiblock is complete,
/// its container, its recipe, its slot and the aura of the area.
fn altar_readout(
    host: &mut dyn ServerHost,
    invocation: &mod_api::CommandInvocation,
    pos: [i32; 3],
) -> String {
    let Some(level) = level_of(host, invocation) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    if host.block_entity(level, pos).is_none() {
        return format!("{pos:?} is not a mod block entity.");
    }
    if !is_block(host, level, pos, &ALTAR_KEY) {
        let found = block_id(host, level, pos).unwrap_or_default();
        return format!("{pos:?} is a {found} not a nature's altar.");
    }
    let Some(nbt) = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(host))
    else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let aura = read_int(&nbt, KEY_AURA).clamp(0, ALTAR_MAX_AURA);
    let timer = read_int(&nbt, KEY_TIMER).max(0);
    let recipe = match read_int(&nbt, KEY_RECIPE) {
        UNSET => "none".to_owned(),
        index if index >= 0 => ALTAR_RECIPES
            .get(index as usize)
            .map_or_else(|| "none".to_owned(), |recipe| recipe.input.to_owned()),
        _ => "none".to_owned(),
    };
    let slot = match altar_slot(host, level, pos) {
        Some(stack) => format!("{} x{}", stack.item().id(host), stack.count()),
        None => "empty".to_owned(),
    };
    let complete = read_int(&nbt, KEY_COMPLETE) == 1;
    let (spots, _) = area_spots(host, pos, ALTAR_RADIUS);
    format!(
        "Nature's Altar at {}, {}, {}: complete={} aura={aura}/{ALTAR_MAX_AURA} timer={timer} recipe={recipe} slot={slot} area={}",
        pos[0],
        pos[1],
        pos[2],
        i32::from(complete),
        DEFAULT_AURA.saturating_add(spots)
    )
}

/// Whether `pos` holds a nature's altar whose block entity exists (the command's guard).
fn altar_block_there(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    is_block(host, level, pos, &ALTAR_KEY) && host.block_entity(level, pos).is_some()
}

/// `/naturesaura altar-build` (harness only): place every matched block of the altar
/// multiblock around `pos`, but not the altar itself, so a scenario can build the structure
/// the way a player would without 48 typed setblocks.
fn build_altar(
    host: &mut dyn ServerHost,
    invocation: &mod_api::CommandInvocation,
    pos: [i32; 3],
) -> usize {
    let Some(level) = level_of(host, invocation) else {
        return 0;
    };
    let mut placed = 0;
    for (offset, part) in altar_parts() {
        let Some(id) = multiblock_block(part) else {
            continue;
        };
        let at = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
        let Some(state) = host.block_state_id(id) else {
            continue;
        };
        if level.set_block(
            host,
            at,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        ) == Ok(true)
        {
            placed += 1;
        }
    }
    placed
}

/// The block a part of the altar is built from: the first id each jar tag lists.
fn multiblock_block(part: AltarPart) -> Option<&'static str> {
    match part {
        AltarPart::Altar => None,
        AltarPart::Stone => Some("minecraft:stone_bricks"),
        AltarPart::Wood => Some("minecraft:oak_planks"),
        AltarPart::Fancy => Some("minecraft:red_nether_bricks"),
        AltarPart::Gold => Some("naturesaura:gold_brick"),
    }
}

// ---------------------------------------------------------------------------
// Level and command helpers
// ---------------------------------------------------------------------------

/// The level a command executes in, from the dimension its invocation named.
fn level_of(host: &dyn ServerHost, invocation: &mod_api::CommandInvocation) -> Option<LevelRef> {
    invocation.dimension.id(host).and_then(|id| host.level(&id))
}

/// The level whose block entities the server ticks now. A block-entity tick is not told its
/// level; the level in place is the one being ticked.
fn level_in_place(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
}

/// Whether `pos` holds the block registered under `key`.
fn is_block(host: &dyn Host, level: LevelRef, pos: [i32; 3], key: &OnceLock<BlockKey>) -> bool {
    let Some(found) = level.block(host, pos) else {
        return false;
    };
    key.get().is_some_and(|wanted| *wanted == found)
}

fn block_id(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    level.block(host, pos).map(|key| key.id(host))
}

/// Merge `data` into the block entity at `pos` (`BlockDataAccessor.setData`: load,
/// `setChanged`, and a client update). Answers whether it changed.
fn merge_data(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], data: Compound) -> bool {
    host.block_entity(level, pos)
        .is_some_and(|entity| entity.merge_data(host, data).unwrap_or(false))
}

fn feedback(host: &mut dyn ServerHost, line: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(line.into()));
}

// ---------------------------------------------------------------------------
// Saved-compound reads
// ---------------------------------------------------------------------------

/// `key`'s tag, with Java's UTF-16 key spelling.
fn tag<'a>(nbt: &'a Compound, key: &str) -> Option<&'a Tag> {
    let units: Vec<u16> = key.encode_utf16().collect();
    nbt.iter()
        .find(|(name, _)| name.0 == units)
        .map(|(_, tag)| tag)
}

fn int_of(compound: &Compound, key: &str) -> Option<i32> {
    match tag(compound, key) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

fn long_of(compound: &Compound, key: &str) -> Option<i64> {
    match tag(compound, key) {
        Some(Tag::Long(value)) => Some(*value),
        _ => None,
    }
}

fn read_int(nbt: &Compound, key: &str) -> i32 {
    int_of(nbt, key).unwrap_or(0)
}

fn write_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

fn write_long(nbt: &mut Compound, key: &str, value: i64) {
    nbt.insert(key.into(), Tag::Long(value));
}
