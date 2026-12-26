// Nature's Aura, slice 1: the aura store, the aura bloom's generation, the
// nature's altar's multiblock and its transmutation rules.
//
// This file is both the standalone crate library and the injected
// `crate::game::naturesaura` module, so it holds no game access: the glue in
// `support.rs` reads chunks, block entities and blocks and calls in here.
//
// Ported from Nature's Aura 41.10 (MIT), Minecraft 1.21.1 NeoForge, by
// rewriting the behaviour of `AuraChunk`, `BlockEntityImpl.generateAura`,
// `BlockEntityAuraBloom`, `BlockEntityNatureAltar`, `Multiblocks.ALTAR` and
// `Multiblocks`/`Multiblock`. See `FINDINGS.md`.

use std::collections::BTreeMap;

/// The aura every chunk of an aura-bearing level starts with, before any drain
/// spot deviates from it (`IAuraChunk.DEFAULT_AURA`).
pub const DEFAULT_AURA: i32 = 1_000_000;

/// What an aura bloom stores the one time it generates
/// (`BlockEntityAuraBloom.generateAura(150000)`).
pub const BLOOM_GENERATED_AURA: i32 = 150_000;

/// The radius a generator looks for the emptiest drain spot in
/// (`BlockEntityImpl.generateAura`).
pub const GENERATE_RADIUS: i32 = 35;

/// The radius the altar looks for the fullest drain spot in
/// (`BlockEntityNatureAltar.tick`).
pub const ALTAR_RADIUS: i32 = 20;

/// The altar's own aura container (`BasicAuraContainer(null, 500000)`).
pub const ALTAR_MAX_AURA: i32 = 500_000;

/// How much aura a complete altar moves from the chunk into its container each
/// tick (`container.storeAura(300, true)`).
pub const ALTAR_PULL_PER_TICK: i32 = 300;

/// How often a complete altar re-checks its multiblock
/// (`level.getGameTime() % 40 == 0`).
pub const ALTAR_CHECK_TICKS: i64 = 40;

/// How much aura the altar offers an aura-container item each tick
/// (`this.container.drainAura(1000, true)` in `BlockEntityNatureAltar.tick`).
pub const ALTAR_FILL_PER_TICK: i32 = 1_000;

/// The carried aura cache's capacity: `ItemAuraCache`'s
/// `ItemAuraContainer(..., 400000)` stored in `naturesaura:aura_data`.
pub const AURA_CACHE_MAX: i32 = 400_000;

/// One tick of the altar's aura-container item branch
/// (`BlockEntityNatureAltar.tick`: `drainAura(1000, true)` →
/// `storeAura(theoretical, false)` → `drainAura(stored, false)`).
///
/// Offers at most [`ALTAR_FILL_PER_TICK`] of the altar's aura to the item's
/// container, moves only what fits below `max`, and answers the altar's aura
/// left beside the container's stored aura after.
#[must_use]
pub fn fill_container(altar_aura: i32, stored: i32, max: i32) -> (i32, i32) {
    let altar_aura = altar_aura.max(0);
    let max = max.max(0);
    let stored = stored.clamp(0, max);
    let offered = altar_aura.min(ALTAR_FILL_PER_TICK);
    let accepted = offered.min(max - stored);
    (altar_aura - accepted, stored + accepted)
}

// ---------------------------------------------------------------------------
// Drain spots
// ---------------------------------------------------------------------------

/// The drain spots of one chunk: `pos -> amount`, the shape
/// `AuraChunk.drainSpots` saves as `{drain_spots: [{pos, amount}]}`.
///
/// A spot at 0 is absent (the Java store removes it), and a spot may be
/// negative — that is aura the area owes, and the next generator fills it first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChunkAura {
    spots: BTreeMap<[i32; 3], i32>,
    /// Per-spot spread origin (`DrainSpot.originalSpreadPos`): the position the
    /// aura originally spread from. A spot with no entry never had spread aura
    /// stored into it under a null origin; dropping a spot drops its origin.
    origins: BTreeMap<[i32; 3], [i32; 3]>,
}

impl ChunkAura {
    /// An empty chunk store: every spot reads 0.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A store built from saved pairs; pairs at 0 are dropped, as the Java
    /// store drops them.
    #[must_use]
    pub fn from_spots(spots: impl IntoIterator<Item = ([i32; 3], i32)>) -> Self {
        let spots = spots
            .into_iter()
            .filter(|&(_, amount)| amount != 0)
            .collect();
        Self {
            spots,
            origins: BTreeMap::new(),
        }
    }

    /// A store built from saved triples (`pos`, `amount`, optional spread
    /// origin); pairs at 0 are dropped with their origin, as the Java store
    /// drops a spot at 0.
    #[must_use]
    pub fn from_saved(spots: impl IntoIterator<Item = ([i32; 3], i32, Option<[i32; 3]>)>) -> Self {
        let mut store = Self::default();
        for (pos, amount, origin) in spots {
            if amount != 0 {
                store.spots.insert(pos, amount);
                if let Some(origin) = origin {
                    store.origins.insert(pos, origin);
                }
            }
        }
        store
    }

    /// The spread origin of one spot (`DrainSpot.originalSpreadPos`), when it
    /// has one.
    #[must_use]
    pub fn original_at(&self, pos: [i32; 3]) -> Option<[i32; 3]> {
        self.origins.get(&pos).copied()
    }

    /// Records the spread origin of an existing spot, answering whether the
    /// spot exists — upstream sets the field on the live `DrainSpot` object,
    /// which a spot emptied to 0 no longer has.
    pub fn set_original(&mut self, pos: [i32; 3], origin: [i32; 3]) -> bool {
        if self.spots.contains_key(&pos) {
            self.origins.insert(pos, origin);
            true
        } else {
            false
        }
    }

    /// Every non-zero spot, in position order (deterministic for saving).
    pub fn spots(&self) -> impl Iterator<Item = ([i32; 3], i32)> + '_ {
        self.spots.iter().map(|(&pos, &amount)| (pos, amount))
    }

    /// How much aura one spot holds (`getDrainSpot`).
    #[must_use]
    pub fn amount_at(&self, pos: [i32; 3]) -> i32 {
        self.spots.get(&pos).copied().unwrap_or(0)
    }

    /// Stores `amount` at `pos`, answering how much was stored
    /// (`IAuraChunk.storeAura`). With `aim_for_zero` a store that would cross
    /// from a negative spot to a positive one stops at 0 instead.
    pub fn store(&mut self, pos: [i32; 3], amount: i32, aim_for_zero: bool) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let mut amount = amount;
        let current = self.amount_at(pos);
        if aim_for_zero && current < 0 && current.saturating_add(amount) > 0 {
            amount = -current;
        }
        if amount == 0 {
            return 0;
        }
        self.set(pos, current.saturating_add(amount));
        amount
    }

    /// Drains `amount` from `pos`, answering how much was drained
    /// (`IAuraChunk.drainAura`). With `aim_for_zero` a drain that would cross
    /// from a positive spot to a negative one stops at 0 instead; without it a
    /// drain from an empty spot leaves a negative one, as the altar's own
    /// `drainAura(pos, amount)` does.
    pub fn drain(&mut self, pos: [i32; 3], amount: i32, aim_for_zero: bool) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let mut amount = amount;
        let current = self.amount_at(pos);
        if aim_for_zero && current > 0 && current.saturating_sub(amount) < 0 {
            amount = current;
        }
        self.set(pos, current.saturating_sub(amount));
        amount
    }

    /// The spots within `radius` of `center`, as the Java `getSpots(pos,
    /// radius, consumer)` selects them (`distSqr <= radius * radius`).
    pub fn spots_in(
        &self,
        center: [i32; 3],
        radius: i32,
    ) -> impl Iterator<Item = ([i32; 3], i32)> + '_ {
        let limit = i64::from(radius) * i64::from(radius);
        self.spots.iter().filter_map(move |(&pos, &amount)| {
            let d = delta_squared(center, pos);
            (d <= limit).then_some((pos, amount))
        })
    }

    /// The sum of the spots in radius (`AuraChunk.getAuraAndSpotAmount`'s aura
    /// half): the area's aura is [`DEFAULT_AURA`] plus this.
    #[must_use]
    pub fn sum_in(&self, center: [i32; 3], radius: i32) -> i32 {
        self.spots_in(center, radius)
            .fold(0i32, |sum, (_, amount)| sum.saturating_add(amount))
    }

    /// How many spots are in radius.
    #[must_use]
    pub fn count_in(&self, center: [i32; 3], radius: i32) -> usize {
        self.spots_in(center, radius).count()
    }

    /// The sum of the positive spots in radius, for the balance effect's
    /// `positiveAura` (`otherSpot > 0` in `getSpotsInArea`).
    #[must_use]
    pub fn positive_sum_in(&self, center: [i32; 3], radius: i32) -> i32 {
        self.spots_in(center, radius)
            .filter(|&(_, amount)| amount > 0)
            .fold(0i32, |sum, (_, amount)| sum.saturating_add(amount))
    }

    /// The most indebted spot in radius, with its amount — `getLowestSpot`
    /// only answers one when it is below 0.
    #[must_use]
    pub fn lowest_in(&self, center: [i32; 3], radius: i32) -> Option<([i32; 3], i32)> {
        self.spots_in(center, radius)
            .filter(|&(_, amount)| amount < 0)
            .min_by_key(|&(pos, amount)| (amount, pos))
    }

    /// The fullest spot in radius, with its amount — `getHighestSpot` only
    /// answers one when it is above 0.
    #[must_use]
    pub fn highest_in(&self, center: [i32; 3], radius: i32) -> Option<([i32; 3], i32)> {
        self.spots_in(center, radius)
            .filter(|&(_, amount)| amount > 0)
            .max_by_key(|&(pos, amount)| (amount, std::cmp::Reverse(pos)))
    }

    fn set(&mut self, pos: [i32; 3], amount: i32) {
        if amount == 0 {
            self.spots.remove(&pos);
            self.origins.remove(&pos);
        } else {
            self.spots.insert(pos, amount);
        }
    }
}

/// The squared block distance between two positions, as `BlockPos.distSqr`
/// measures it.
fn delta_squared(a: [i32; 3], b: [i32; 3]) -> i64 {
    let d = |i: usize| i64::from(a[i]) - i64::from(b[i]);
    d(0) * d(0) + d(1) * d(1) + d(2) * d(2)
}

// ---------------------------------------------------------------------------
// Altar recipes
// ---------------------------------------------------------------------------

/// The block the altar reads as a catalyst: it must stand on one of the four
/// lower gold pillars (`naturesaura:crushing_catalyst`).
pub const CRUSHING_CATALYST: &str = "naturesaura:crushing_catalyst";
/// The other catalyst block (`naturesaura:conversion_catalyst`).
pub const CONVERSION_CATALYST: &str = "naturesaura:conversion_catalyst";

/// The four blocks the altar reads as its catalysts, relative to the altar:
/// one above the multiblock's four lower gold brick pillars (`Multiblocks.
/// ALTAR`'s `M` at ±(2, 0, ±2)), as `BlockEntityNatureAltar.tick` reads them.
pub const ALTAR_CATALYST_OFFSETS: [[i32; 3]; 4] = [[-2, 1, -2], [-2, 1, 2], [2, 1, -2], [2, 1, 2]];

/// What the altar's slot holds, as the recipe matcher sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AltarInput<'a> {
    /// The stack's item id.
    pub item: &'a str,
    /// The aura bottle's type, when the stack carries
    /// `naturesaura:aura_bottle_data` (only the `breath` recipe reads it).
    pub aura_type: Option<&'a str>,
}

impl<'a> AltarInput<'a> {
    /// A plain item with no component gate.
    #[must_use]
    pub fn item(item: &'a str) -> Self {
        Self {
            item,
            aura_type: None,
        }
    }
}

/// The aura bottle's item id: the one item whose aura-type component the
/// altar's matcher reads (`ItemAuraBottle`).
pub const AURA_BOTTLE_ITEM: &str = "naturesaura:aura_bottle";

/// What the altar's slot holds as the recipe matcher sees it: the item id and,
/// for the aura bottle only, the aura type its `naturesaura:aura_bottle_data`
/// component names. Upstream's `getType` is consulted by the bottle's own
/// ingredient predicate, so a stray component on another item must not open the
/// `breath` row.
#[must_use]
pub fn altar_input<'a>(item: &'a str, bottle_type: Option<&'a str>) -> AltarInput<'a> {
    AltarInput {
        item,
        aura_type: if item == AURA_BOTTLE_ITEM {
            bottle_type
        } else {
            None
        },
    }
}

/// One `naturesaura:altar` recipe: what the slot must hold, what it becomes,
/// and the aura and ticks the altar spends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AltarRecipe {
    /// The item in the altar's slot (`input`).
    pub input: &'static str,
    /// The aura bottle type the input must carry, when the recipe's input is a
    /// component predicate rather than a plain item (`breath` names the end).
    pub input_aura_type: Option<&'static str>,
    /// What the slot holds afterwards (`output.id`).
    pub output: &'static str,
    /// The output's count (`output.count`, 1 when absent).
    pub count: u32,
    /// The aura the whole transmutation costs (`aura`).
    pub aura: i32,
    /// The ticks it takes (`time`).
    pub time: i32,
    /// The catalyst block that must stand on one of the altar's four lower
    /// gold pillars for the recipe to start (`catalyst`, `None` when the jar's
    /// recipe names none).
    pub catalyst: Option<&'static str>,
}

/// Every altar recipe of the jar this port can run, the carried ones first
/// (their saved indices stay stable), then the 31 catalyst recipes in the
/// jar's file order, then the jar's two block-output recipes (appended last so
/// no saved index moves).
pub const ALTAR_RECIPES: [AltarRecipe; 36] = [
    AltarRecipe {
        input: "minecraft:iron_ingot",
        input_aura_type: None,
        output: "naturesaura:infused_iron",
        count: 1,
        aura: 15_000,
        time: 80,
        catalyst: None,
    },
    AltarRecipe {
        input: "minecraft:stone",
        input_aura_type: None,
        output: "naturesaura:infused_stone",
        count: 1,
        aura: 7_500,
        time: 40,
        catalyst: None,
    },
    AltarRecipe {
        input: "minecraft:gold_ingot",
        input_aura_type: None,
        output: "naturesaura:tainted_gold",
        count: 1,
        aura: 3_000,
        time: 300,
        catalyst: None,
    },
    // The jar's catalyst recipes, in file order (`data/naturesaura/recipe/
    // altar/<name>.json`), each named by its recipe.
    AltarRecipe {
        // amethyst
        input: "minecraft:amethyst_block",
        input_aura_type: None,
        output: "minecraft:amethyst_shard",
        count: 1,
        aura: 25_000,
        time: 200,
        catalyst: Some(CRUSHING_CATALYST),
    },
    AltarRecipe {
        // arrow
        input: "minecraft:arrow",
        input_aura_type: None,
        output: "minecraft:spectral_arrow",
        count: 1,
        aura: 10_000,
        time: 50,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // blaze
        input: "minecraft:blaze_rod",
        input_aura_type: None,
        output: "minecraft:blaze_powder",
        count: 4,
        aura: 5_000,
        time: 60,
        catalyst: Some(CRUSHING_CATALYST),
    },
    AltarRecipe {
        // bone
        input: "minecraft:bone",
        input_aura_type: None,
        output: "minecraft:bone_meal",
        count: 6,
        aura: 3_000,
        time: 40,
        catalyst: Some(CRUSHING_CATALYST),
    },
    AltarRecipe {
        // breath: the input is the end's aura bottle, a component predicate
        input: "naturesaura:aura_bottle",
        input_aura_type: Some("naturesaura:end"),
        output: "minecraft:dragon_breath",
        count: 1,
        aura: 20_000,
        time: 80,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // chorus
        input: "minecraft:popped_chorus_fruit",
        input_aura_type: None,
        output: "minecraft:chorus_flower",
        count: 1,
        aura: 15_000,
        time: 80,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // coal
        input: "minecraft:charcoal",
        input_aura_type: None,
        output: "minecraft:coal",
        count: 1,
        aura: 30_000,
        time: 250,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // crimson_fungus
        input: "minecraft:red_mushroom",
        input_aura_type: None,
        output: "minecraft:crimson_fungus",
        count: 1,
        aura: 30_000,
        time: 250,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // egg
        input: "minecraft:apple",
        input_aura_type: None,
        output: "minecraft:egg",
        count: 1,
        aura: 5_000,
        time: 50,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // ender_pearl
        input: "minecraft:amethyst_shard",
        input_aura_type: None,
        output: "minecraft:ender_pearl",
        count: 1,
        aura: 90_000,
        time: 300,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // fermented
        input: "minecraft:spider_eye",
        input_aura_type: None,
        output: "minecraft:fermented_spider_eye",
        count: 1,
        aura: 10_000,
        time: 50,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // ghast_tear
        input: "minecraft:soul_soil",
        input_aura_type: None,
        output: "minecraft:ghast_tear",
        count: 1,
        aura: 90_000,
        time: 300,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // gilded_blackstone
        input: "minecraft:blackstone",
        input_aura_type: None,
        output: "minecraft:gilded_blackstone",
        count: 1,
        aura: 50_000,
        time: 300,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // glowstone
        input: "minecraft:glowstone",
        input_aura_type: None,
        output: "minecraft:glowstone_dust",
        count: 4,
        aura: 3_000,
        time: 40,
        catalyst: Some(CRUSHING_CATALYST),
    },
    AltarRecipe {
        // gold_powder (its gold_leaf input is not carried: unreachable)
        input: "naturesaura:gold_leaf",
        input_aura_type: None,
        output: "naturesaura:gold_powder",
        count: 4,
        aura: 2_000,
        time: 20,
        catalyst: Some(CRUSHING_CATALYST),
    },
    AltarRecipe {
        // lead
        input: "minecraft:string",
        input_aura_type: None,
        output: "minecraft:lead",
        count: 1,
        aura: 10_000,
        time: 50,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // leather
        input: "minecraft:rotten_flesh",
        input_aura_type: None,
        output: "minecraft:leather",
        count: 1,
        aura: 10_000,
        time: 50,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // milk
        input: "minecraft:water_bucket",
        input_aura_type: None,
        output: "minecraft:milk_bucket",
        count: 1,
        aura: 80_000,
        time: 200,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // mud
        input: "minecraft:packed_mud",
        input_aura_type: None,
        output: "minecraft:mud",
        count: 1,
        aura: 2_000,
        time: 20,
        catalyst: Some(CRUSHING_CATALYST),
    },
    AltarRecipe {
        // nether_wart
        input: "minecraft:crimson_fungus",
        input_aura_type: None,
        output: "minecraft:nether_wart",
        count: 1,
        aura: 30_000,
        time: 250,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // nether_wart_crushing
        input: "minecraft:nether_wart_block",
        input_aura_type: None,
        output: "minecraft:nether_wart",
        count: 1,
        aura: 25_000,
        time: 200,
        catalyst: Some(CRUSHING_CATALYST),
    },
    AltarRecipe {
        // potato
        input: "minecraft:poisonous_potato",
        input_aura_type: None,
        output: "minecraft:potato",
        count: 1,
        aura: 10_000,
        time: 50,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // prismarine
        input: "minecraft:quartz",
        input_aura_type: None,
        output: "minecraft:prismarine_shard",
        count: 1,
        aura: 55_000,
        time: 200,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // prismarine_crystal
        input: "minecraft:prismarine_shard",
        input_aura_type: None,
        output: "minecraft:prismarine_crystals",
        count: 1,
        aura: 55_000,
        time: 200,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // rabbit_foot
        input: "minecraft:rabbit_stew",
        input_aura_type: None,
        output: "minecraft:rabbit_foot",
        count: 1,
        aura: 15_000,
        time: 80,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // sand
        input: "minecraft:cobblestone",
        input_aura_type: None,
        output: "minecraft:sand",
        count: 1,
        aura: 3_000,
        time: 40,
        catalyst: Some(CRUSHING_CATALYST),
    },
    AltarRecipe {
        // soul_sand
        input: "minecraft:sand",
        input_aura_type: None,
        output: "minecraft:soul_sand",
        count: 1,
        aura: 5_000,
        time: 100,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // soul_sand_crushing
        input: "minecraft:soul_soil",
        input_aura_type: None,
        output: "minecraft:soul_sand",
        count: 1,
        aura: 6_000,
        time: 40,
        catalyst: Some(CRUSHING_CATALYST),
    },
    AltarRecipe {
        // sugar
        input: "minecraft:sugar_cane",
        input_aura_type: None,
        output: "minecraft:sugar",
        count: 3,
        aura: 3_000,
        time: 40,
        catalyst: Some(CRUSHING_CATALYST),
    },
    AltarRecipe {
        // warped_fungus
        input: "minecraft:brown_mushroom",
        input_aura_type: None,
        output: "minecraft:warped_fungus",
        count: 1,
        aura: 30_000,
        time: 250,
        catalyst: Some(CONVERSION_CATALYST),
    },
    AltarRecipe {
        // water
        input: "minecraft:glass_bottle",
        input_aura_type: None,
        output: "minecraft:potion",
        count: 1,
        aura: 25_000,
        time: 200,
        catalyst: Some(CONVERSION_CATALYST),
    },
    // The jar's two block-output rows, appended after every index-bearing row
    // so a saved `recipe` index keeps its meaning. No catalyst.
    AltarRecipe {
        // infused_iron_block
        input: "minecraft:iron_block",
        input_aura_type: None,
        output: "naturesaura:infused_iron_block",
        count: 1,
        aura: 135_000,
        time: 700,
        catalyst: None,
    },
    AltarRecipe {
        // tainted_gold_block
        input: "minecraft:gold_block",
        input_aura_type: None,
        output: "naturesaura:tainted_gold_block",
        count: 1,
        aura: 27_000,
        time: 2_625,
        catalyst: None,
    },
];

/// Whether the slot holds the recipe's input (`Ingredient.test`): the item id
/// and, when the recipe's input is a component predicate, the aura bottle type.
fn input_matches(recipe: &AltarRecipe, input: AltarInput<'_>) -> bool {
    recipe.input == input.item
        && recipe
            .input_aura_type
            .is_none_or(|aura_type| input.aura_type == Some(aura_type))
}

/// The recipe an item in the slot starts (`getRecipeForInput`), by index: the
/// first table entry whose input matches and whose catalyst is either absent
/// or on one of the altar's four pillars.
#[must_use]
pub fn altar_recipe(input: AltarInput<'_>, catalysts: [Option<&str>; 4]) -> Option<usize> {
    ALTAR_RECIPES.iter().position(|recipe| {
        input_matches(recipe, input)
            && recipe
                .catalyst
                .is_none_or(|catalyst| catalysts.iter().flatten().any(|placed| *placed == catalyst))
    })
}

/// The recipe a saved `recipe` index names, or `None` when the save holds an
/// index the table does not have (an older or foreign save, or a hand-edited
/// one). [`Altar::step`] indexes the table directly, so a restored index has to
/// be checked here first: an unchecked one panicked the altar's tick.
#[must_use]
pub fn recipe_at(index: usize) -> Option<&'static AltarRecipe> {
    ALTAR_RECIPES.get(index)
}

/// The aura one tick of a recipe costs: `ceil(aura / time)`
/// (`BlockEntityNatureAltar.tick`).
///
/// # Panics
///
/// Panics when a recipe's `time` is not positive; the table above has none.
#[must_use]
pub fn aura_per_tick(recipe: &AltarRecipe) -> i32 {
    assert!(recipe.time > 0, "an altar recipe needs a positive time");
    (recipe.aura + recipe.time - 1) / recipe.time
}

// ---------------------------------------------------------------------------
// The altar's own state
// ---------------------------------------------------------------------------

/// The altar's saved state (`writeNBT`): its aura container, the recipe it is
/// working on and how far it got.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Altar {
    /// Aura in the altar's container (`container.writeNBT`).
    pub aura: i32,
    /// Ticks the current recipe has run (`timer`).
    pub timer: i32,
    /// The recipe being worked on, as an index into [`ALTAR_RECIPES`]
    /// (upstream saves its id as `recipe`).
    pub recipe: Option<usize>,
}

impl Altar {
    /// An empty altar.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// How much aura the container can take this tick: at most
    /// [`ALTAR_PULL_PER_TICK`], and nothing when it is full.
    #[must_use]
    pub fn pull_room(&self) -> i32 {
        (ALTAR_MAX_AURA - self.aura).clamp(0, ALTAR_PULL_PER_TICK)
    }

    /// Adds what the chunk gave (`this.container.storeAura(toStore, false)`).
    pub fn take_pulled(&mut self, amount: i32) {
        if amount > 0 {
            self.aura = self.aura.saturating_add(amount).min(ALTAR_MAX_AURA);
        }
    }

    /// One tick of the ritual, with whatever the slot holds
    /// (`BlockEntityNatureAltar.tick`, the non-aura-container branch).
    ///
    /// The first tick an input is present only starts the recipe (the
    /// catalysts are read then, as upstream's `getRecipeForInput` is only
    /// called while no recipe runs); each later tick spends
    /// [`aura_per_tick`] while the container can pay it, and after `time`
    /// ticks answers the completed recipe's index into [`ALTAR_RECIPES`].
    pub fn step(
        &mut self,
        slot: Option<AltarInput<'_>>,
        catalysts: [Option<&str>; 4],
    ) -> Option<usize> {
        let Some(index) = self.recipe else {
            self.recipe = slot.and_then(|input| altar_recipe(input, catalysts));
            return None;
        };
        let Some(recipe) = recipe_at(index) else {
            // A saved index the table no longer has: drop the run instead of
            // panicking on the table's bounds.
            self.recipe = None;
            self.timer = 0;
            return None;
        };
        if slot.is_none_or(|input| !input_matches(recipe, input)) {
            self.recipe = None;
            self.timer = 0;
            return None;
        }
        let required = aura_per_tick(recipe);
        if self.aura < required {
            return None;
        }
        self.aura -= required;
        self.timer += 1;
        if self.timer < recipe.time {
            return None;
        }
        self.recipe = None;
        self.timer = 0;
        Some(index)
    }
}

// ---------------------------------------------------------------------------
// The altar multiblock
// ---------------------------------------------------------------------------

/// What one matched position of the altar multiblock accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AltarPart {
    /// The altar itself (`0`).
    Altar,
    /// `naturesaura:altar_stone`: `#minecraft:stone_bricks` and nether bricks
    /// (`B`).
    Stone,
    /// `naturesaura:altar_wood`: `#minecraft:planks`, crimson and warped
    /// planks (`W`).
    Wood,
    /// `naturesaura:altar_fancy_brick`: red nether bricks and chiseled stone
    /// bricks (`C`).
    Fancy,
    /// `naturesaura:altar_gold_brick`: the mod's two gold brick blocks (`M`).
    Gold,
}

/// The altar multiblock's pattern, layer by layer from the top: `Multiblocks.
/// ALTAR`, the four `String[]` rows as they are written there.
const ALTAR_PATTERN: [&[&str; 9]; 4] = [
    &[
        "    M    ",
        "         ",
        "         ",
        "         ",
        "M       M",
        "         ",
        "         ",
        "         ",
        "    M    ",
    ],
    &[
        "    B    ",
        "         ",
        "         ",
        "         ",
        "B       B",
        "         ",
        "         ",
        "         ",
        "    B    ",
    ],
    &[
        "    B    ",
        "         ",
        "  M   M  ",
        "         ",
        "B   0   B",
        "         ",
        "  M   M  ",
        "         ",
        "    B    ",
    ],
    &[
        "         ",
        "   WBW   ",
        "   WBW   ",
        " WWCWCWW ",
        " BBW WBB ",
        " WWCWCWW ",
        "   WBW   ",
        "   WBW   ",
        "         ",
    ],
];

/// Where the pattern's `0` sits inside it (`Multiblock.xOffset/yOffset/zOffset`):
/// the altar is at the raw offset `(4, 1, 4)` of a 9 x 4 x 9 box.
pub const ALTAR_OFFSET: [i32; 3] = [4, 1, 4];

/// Every matched position of the altar multiblock, relative to the altar's own
/// position, with what it accepts. Blank positions match anything and are not
/// listed, as `Multiblock`'s matcher map leaves them out.
#[must_use]
pub fn altar_parts() -> Vec<([i32; 3], AltarPart)> {
    let mut parts = Vec::new();
    for (layer, rows) in ALTAR_PATTERN.iter().enumerate() {
        let y = 3 - layer as i32;
        for (z, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                let part = match c {
                    '0' => AltarPart::Altar,
                    'B' => AltarPart::Stone,
                    'W' => AltarPart::Wood,
                    'C' => AltarPart::Fancy,
                    'M' => AltarPart::Gold,
                    _ => continue,
                };
                let pos = [
                    x as i32 - ALTAR_OFFSET[0],
                    y - ALTAR_OFFSET[1],
                    z as i32 - ALTAR_OFFSET[2],
                ];
                parts.push((pos, part));
            }
        }
    }
    parts
}

/// Whether a block id satisfies one part, by the ids the jar's `altar_*` block
/// tags hold.
#[must_use]
pub fn part_accepts(part: AltarPart, block: &str) -> bool {
    let name = block.strip_prefix("minecraft:").unwrap_or(block);
    match part {
        AltarPart::Altar => block == "naturesaura:nature_altar",
        AltarPart::Stone => matches!(
            name,
            "stone_bricks"
                | "mossy_stone_bricks"
                | "cracked_stone_bricks"
                | "chiseled_stone_bricks"
                | "nether_bricks"
        ),
        AltarPart::Wood => {
            name.ends_with("_planks") && is_vanilla_wood(name.trim_end_matches("_planks"))
        }
        AltarPart::Fancy => matches!(name, "red_nether_bricks" | "chiseled_stone_bricks"),
        AltarPart::Gold => {
            block == "naturesaura:gold_brick" || block == "naturesaura:gold_nether_brick"
        }
    }
}

/// The eleven wood types whose planks `#minecraft:planks` holds.
fn is_vanilla_wood(wood: &str) -> bool {
    matches!(
        wood,
        "oak"
            | "spruce"
            | "birch"
            | "jungle"
            | "acacia"
            | "dark_oak"
            | "mangrove"
            | "cherry"
            | "bamboo"
            | "crimson"
            | "warped"
    )
}

/// Whether the multiblock around the altar at `altar` is complete
/// (`Multiblocks.ALTAR.isComplete`), reading each matched position through
/// `block_at`.
#[must_use]
pub fn altar_complete(altar: [i32; 3], block_at: impl Fn([i32; 3]) -> String) -> bool {
    altar_parts().into_iter().all(|(offset, part)| {
        let pos = [
            altar[0] + offset[0],
            altar[1] + offset[1],
            altar[2] + offset[2],
        ];
        part_accepts(part, &block_at(pos))
    })
}

/// How far a player without operator permission may be from an altar to read it.
pub const INSPECT_RANGE: f64 = 8.0;

/// `Commands.LEVEL_ADMINS`: the permission level that bypasses the reach check.
pub const LEVEL_ADMINS: u8 = 2;

/// Whether a caller may read an altar's contents: an operator, or a player in
/// the same level within [`INSPECT_RANGE`] of the block.
pub fn may_inspect(op: bool, same_level: bool, distance: f64) -> bool {
    op || (same_level && distance <= INSPECT_RANGE)
}

/// Whether taking a finished output may clear the altar's slot: only a full
/// transfer commits. An incompatible hand inserts nothing, and the old code
/// still cleared the slot (the review finding).
pub fn transfer_is_complete(count: u32, inserted: u32) -> bool {
    count > 0 && count == inserted
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: grass death (`GrassDieEffect`)
// ---------------------------------------------------------------------------

/// The radius the drain-spot effect measures the area over
/// (`getAuraAndSpotAmountInArea(level, pos, 50)`).
pub const GRASS_DIE_RADIUS: i32 = 50;

/// What one grass-die pass derives from a spot (`GrassDieEffect.calcValues`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrassDie {
    /// How many blocks the pass tries to change (`amount`).
    pub amount: i32,
    /// The scatter radius, clamped to 5..=75 (`dist`).
    pub dist: i32,
}

/// Whether a drained spot's grass-die effect fires, and with what reach.
///
/// Upstream fires only at a *negative* spot whose radius-50 area aura
/// (`1_000_000 + the spot sum`) is also negative, and only when the debt is
/// concentrated enough to make `amount > 1`.
pub fn grass_die(spot: i32, area_aura: i32, spot_count: i32) -> Option<GrassDie> {
    if spot >= 0 || spot_count <= 0 || area_aura >= 0 {
        return None;
    }
    let magnitude = i64::from(area_aura.unsigned_abs());
    // `Mth.ceil(abs(aura) / 100000F / spotCount)` — one division, so the rounding
    // is on the whole quotient, not on `abs(aura) / 100000` first.
    let denominator = 100_000_i64 * i64::from(spot_count);
    let amount = ((magnitude + denominator - 1) / denominator).min(300);
    if amount <= 1 {
        return None;
    }
    // `Mth.clamp(abs(aura) / 75000, 5, 75)` — Java's integer division.
    let dist = (magnitude / 75_000).clamp(5, 75);
    Some(GrassDie {
        amount: amount as i32,
        dist: dist as i32,
    })
}

/// The next value of the port's small deterministic generator. Upstream samples
/// `level.random`; the port owns its sequence so a drained spot's scatter is
/// reproducible from the spot alone (recorded as a deviation in `notes.md`).
fn next_offset(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *seed >> 33
}

/// Where one grass-die pass looks for grass: the spot itself first, then
/// `amount - 1` positions scattered within `dist` (halved on Y, as upstream's
/// `dist / 2` does). Starting at the spot is a deliberate deviation: upstream's
/// pure gaussian scatter can miss the very spot that drives the effect, which
/// makes it unobservable in a small scenario.
#[must_use]
pub fn grass_die_targets(pos: [i32; 3], params: &GrassDie) -> Vec<[i32; 3]> {
    let mut targets = Vec::with_capacity(params.amount.max(1) as usize);
    targets.push(pos);
    let mut seed = (pos[0] as u64 & 0xffff_ffff)
        ^ ((pos[1] as u64 & 0xffff) << 32)
        ^ ((pos[2] as u64 & 0xffff) << 48)
        ^ 0x9e37_79b9_7f4a_7c15;
    let (span, yspan) = (params.dist.max(1), (params.dist / 2).max(1));
    for _ in 1..params.amount.max(1) {
        let x = pos[0] + (next_offset(&mut seed) % (2 * span as u64 + 1)) as i32 - span;
        let y = pos[1] + (next_offset(&mut seed) % (2 * yspan as u64 + 1)) as i32 - yspan;
        let z = pos[2] + (next_offset(&mut seed) % (2 * span as u64 + 1)) as i32 - span;
        targets.push([x, y, z]);
    }
    targets
}

/// The block tag the leaf branch reads at runtime (`minecraft:leaves`).
pub const LEAVES_TAG: &str = "minecraft:leaves";

/// What a grass-die pass replaces a block with (`GrassDieEffect.update`).
///
/// The artefact checks `instanceof LeavesBlock` first, then `GrassBlock`, then
/// `BushBlock` and its own nether grass. The port asks the installed game's
/// merged `minecraft:leaves` tag instead of a baked id table (the glue passes
/// `Host::block_in_tag`'s answer), so a datapack or mod leaf in that tag is a
/// target and a leaf the tag no longer contains is not; `None` (tags not
/// loaded yet) leaves the leaf branch inert while grass still changes. Our
/// content puts decayed leaves in that tag, but upstream targets
/// `LeavesBlock` instances and decayed leaves are not one, so they are never
/// re-targeted. Our own `nether_grass` is matched by id, as upstream's
/// `block == ModBlocks.NETHER_GRASS` arm is: `BlockNetherGrass` extends
/// `BlockImpl`, so it is no `LeavesBlock` upstream even if a datapack put it
/// in the tag, and it answers before the tag test for that reason. The bush
/// branch remains a gap in `notes.md`.
pub fn grass_die_replacement(block: &str, in_leaves_tag: Option<bool>) -> Option<&'static str> {
    if block == "naturesaura:decayed_leaves" {
        return None;
    }
    if block == "naturesaura:nether_grass" {
        return Some("minecraft:netherrack");
    }
    if in_leaves_tag == Some(true) {
        return Some("naturesaura:decayed_leaves");
    }
    (block == "minecraft:grass_block").then_some("minecraft:coarse_dirt")
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: plant boost (`PlantBoostEffect`)
// ---------------------------------------------------------------------------

/// The radius the plant-boost effect measures the area over
/// (`getAuraAndSpotAmountInArea(level, pos, 30)`).
pub const PLANT_BOOST_RADIUS: i32 = 30;

/// The least radius-30 area aura at which the effect fires (`aura < 1500000` refuses).
pub const PLANT_BOOST_MIN_AURA: i32 = 1_500_000;

/// The radius around a bonemealed plant whose fullest spot pays for the growth
/// (`IAuraChunk.getHighestSpot(level, plantPos, 25, pos)`).
pub const PLANT_BOOST_DRAIN_RADIUS: i32 = 25;

/// What one valid bonemeal target costs the area (`drainAura(closestSpot, 3500)`).
pub const PLANT_BOOST_COST: i32 = 3_500;

/// What one plant-boost pass derives from a spot (`PlantBoostEffect.calcValues`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlantBoost {
    /// The ceiling of the per-pass attempt count (`amount`).
    pub amount: i32,
    /// The scatter radius, clamped to 5..=35 (`dist`).
    pub dist: i32,
}

/// Whether a rich spot's plant-boost effect fires, and with what reach.
///
/// Upstream fires only at a *positive* spot whose radius-30 area aura
/// (`1_000_000 + the spot sum`) is at least 1,500,000, and only when the amount
/// `min(75, ceil(|aura| / 50000 / spotCount))` exceeds 1.
#[must_use]
pub fn plant_boost(spot: i32, area_aura: i32, spot_count: i32) -> Option<PlantBoost> {
    if spot <= 0 || spot_count <= 0 || area_aura < PLANT_BOOST_MIN_AURA {
        return None;
    }
    let magnitude = i64::from(area_aura.unsigned_abs());
    // `Mth.ceil(abs(aura) / 50000F / spotCount)` — one division, so the rounding
    // is on the whole quotient, not on `abs(aura) / 50000` first.
    let denominator = 50_000_i64 * i64::from(spot_count);
    let amount = ((magnitude + denominator - 1) / denominator).min(75);
    if amount <= 1 {
        return None;
    }
    // `Mth.clamp(abs(aura) / 150000, 5, 35)` — Java's integer division.
    let dist = (magnitude / 150_000).clamp(5, 35);
    Some(PlantBoost {
        amount: amount as i32,
        dist: dist as i32,
    })
}

/// How many targets one pass tries. Upstream draws
/// `amount / 2 + random.nextInt(amount / 2)`, so between `amount / 2 + 1` and
/// `amount` attempts; the port takes the minimum, deterministically.
#[must_use]
pub fn plant_boost_attempts(params: &PlantBoost) -> i32 {
    params.amount / 2 + 1
}

/// Where one plant-boost pass looks for plants: the spot itself first, then
/// `attempts - 1` positions scattered within `dist` (halved on Y, as upstream's
/// `dist / 2` does). Starting at the spot is the grass-die deviation: upstream's
/// pure random scatter can miss the very spot that drives the effect.
#[must_use]
pub fn plant_boost_targets(pos: [i32; 3], params: &PlantBoost) -> Vec<[i32; 3]> {
    let attempts = plant_boost_attempts(params).max(1);
    let mut targets = Vec::with_capacity(attempts as usize);
    targets.push(pos);
    let mut seed = (pos[0] as u64 & 0xffff_ffff)
        ^ ((pos[1] as u64 & 0xffff) << 32)
        ^ ((pos[2] as u64 & 0xffff) << 48)
        ^ 0x9e37_79b9_7f4a_7c15
        ^ 0x51ab_3c9d_27e4_f08a;
    let (span, yspan) = (params.dist.max(1), (params.dist / 2).max(1));
    for _ in 1..attempts {
        let x = pos[0] + (next_offset(&mut seed) % (2 * span as u64 + 1)) as i32 - span;
        let y = pos[1] + (next_offset(&mut seed) % (2 * yspan as u64 + 1)) as i32 - yspan;
        let z = pos[2] + (next_offset(&mut seed) % (2 * span as u64 + 1)) as i32 - span;
        targets.push([x, y, z]);
    }
    targets
}

/// Whether the artefact refuses to bonemeal this block id (`PlantBoostEffect`
/// `EXCEPTIONS`, plus its `DoublePlantBlock`/`TallGrassBlock` exclusions).
///
/// The glue asks the pin's `LevelRef::bone_meal` handle afterwards, which itself
/// refuses a block that is not a valid bonemeal target; this rule is upstream's
/// first gate, so an exempt block (grass block above all) is never even asked.
#[must_use]
pub fn plant_boost_exempt(block: &str) -> bool {
    matches!(
        block,
        "minecraft:grass_block"
            | "minecraft:moss_block"
            | "minecraft:glow_lichen"
            | "minecraft:small_dripleaf"
            | "minecraft:big_dripleaf"
            | "minecraft:big_dripleaf_stem"
            | "minecraft:pink_petals"
            | "minecraft:azalea"
            | "minecraft:flowering_azalea"
            | "minecraft:tall_grass"
            | "minecraft:large_fern"
            | "minecraft:sunflower"
            | "minecraft:lilac"
            | "minecraft:rose_bush"
            | "minecraft:peony"
            | "minecraft:pitcher_plant"
            | "minecraft:tall_dry_grass"
    )
}

// ---------------------------------------------------------------------------
// The effect-powder system (`ItemEffectPowder`, `EntityEffectInhibitor`,
// `LevelData.effectPowders`)
// ---------------------------------------------------------------------------

/// The five effects a powder can carry (`DrainSpotEffects.init`'s
/// `EFFECT_POWDERS` registrations), in registration order.
pub const POWDER_EFFECTS: [&str; 5] = [
    "naturesaura:plant_boost",
    "naturesaura:cache_recharge",
    "naturesaura:animal",
    "naturesaura:ore_spawn",
    "naturesaura:nether_grass",
];

/// The candidate window of `isEffectPowderActive` (`new AABB(pos).inflate(64)`):
/// a powder whose eye position lies outside it is never consulted, however
/// large its amount is.
pub const POWDER_CANDIDATE_RANGE: f64 = 64.0;

/// One carrier's line in the per-level powder store
/// (`LevelData.effectPowders[effect] = [(eyePos, amount)]`).
#[derive(Clone, Debug, PartialEq)]
pub struct PowderEntry {
    /// The carrier entity's uuid: the port's key for the entry (upstream
    /// matches the carrier's previous eye position instead).
    pub uuid: u128,
    /// The inhibited (or enabled) effect's id (`naturesaura:plant_boost`, ...).
    pub effect: String,
    /// The carrier's eye position (`EntityEffectInhibitor.getEyePosition()`).
    pub eye: [f64; 3],
    /// The range the powder reaches: the placed stack's count
    /// (`EntityEffectInhibitor.setAmount(stack.getCount())`).
    pub amount: i32,
}

/// The per-level store of active powders (`ILevelData.getLevelData(level)
/// .effectPowders`), kept current by each carrier's tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PowderStore {
    entries: Vec<PowderEntry>,
}

impl PowderStore {
    /// An empty store.
    pub fn new() -> PowderStore {
        PowderStore {
            entries: Vec::new(),
        }
    }

    /// Insert or replace one carrier's entry (`updatePowderListStatus`):
    /// the carrier contributes exactly one entry, at its current eye
    /// position, whatever it held before.
    pub fn upsert(&mut self, entry: PowderEntry) {
        if let Some(slot) = self.entries.iter_mut().find(|e| e.uuid == entry.uuid) {
            *slot = entry;
        } else {
            self.entries.push(entry);
        }
    }

    /// Take one carrier's entry out (its removal from the level, or its
    /// retrieval). Answers whether an entry was there.
    pub fn remove(&mut self, uuid: u128) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.uuid != uuid);
        self.entries.len() != before
    }

    /// The entries, in insertion order.
    pub fn entries(&self) -> &[PowderEntry] {
        &self.entries
    }

    /// Whether `effect`'s powder is active at block position `pos`
    /// (`InternalHooks.isEffectPowderActive`): some entry for the effect has
    /// its eye inside the candidate box `AABB(pos).inflate(64)` and the
    /// block's centre point inside the eye's box inflated by its amount.
    #[must_use]
    pub fn active(&self, effect: &str, pos: [i32; 3]) -> bool {
        let centre = [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]) + 0.5,
            f64::from(pos[2]) + 0.5,
        ];
        self.entries.iter().any(|entry| {
            if entry.effect != effect {
                return false;
            }
            let in_candidate = (0..3).all(|axis| {
                let lo = f64::from(pos[axis]) - POWDER_CANDIDATE_RANGE;
                let hi = f64::from(pos[axis]) + 1.0 + POWDER_CANDIDATE_RANGE;
                entry.eye[axis] >= lo && entry.eye[axis] <= hi
            });
            if !in_candidate {
                return false;
            }
            let reach = f64::from(entry.amount);
            (0..3).all(|axis| {
                centre[axis] >= entry.eye[axis] - reach && centre[axis] <= entry.eye[axis] + reach
            })
        })
    }
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: animal, hatch branch (`AnimalEffect`)
// ---------------------------------------------------------------------------

/// The radius the animal effect measures the area over
/// (`getAuraAndSpotAmountInArea(level, pos, 30)`).
pub const ANIMAL_RADIUS: i32 = 30;

/// The least signed radius-30 area aura the effect fires at
/// (`aura < 1500000` returns).
pub const ANIMAL_MIN_AREA: i32 = 1_500_000;

/// How often the effect fires (`level.getGameTime() % 200 != 0` returns).
/// The port's effects driver is a running-tick counter, so the period is
/// the same 200 ticks at an arbitrary phase (balance precedent).
pub const ANIMAL_TICKS: i64 = 200;

/// The cap on the inflated-box reach (`Mth.clamp(|aura| / 150000, 5, 35)`).
pub const ANIMAL_MAX_DIST: i32 = 35;

/// What one hatched egg drains from the fullest spot in radius 35 of the
/// item (`drainAura(closestSpot, 2000)`).
pub const ANIMAL_HATCH_COST: i32 = 2_000;

/// The radius the hatch drain searches for its spot
/// (`getHighestSpot(level, item.blockPosition(), 35, pos)`).
pub const ANIMAL_DRAIN_RADIUS: i32 = 35;

/// The animal count at which the whole update returns
/// (`ModConfig.maxAnimalsAroundPowder`, default 200).
pub const ANIMAL_MAX_ANIMALS: usize = 200;

/// A vanilla item entity's lifespan in ticks (`ItemEntity.lifespan`):
/// upstream's hatch gate is half of the ITEM's lifespan, and the pin
/// despawns item entities at 6000, so no shipped item entity carries
/// another lifespan to read.
pub const EGG_ITEM_LIFESPAN: i32 = 6_000;

/// The age a freshly hatched chicken starts at (`chicken.setAge(-24000)`):
/// the pin's `set_baby(true)` sets exactly this for a chicken
/// (`baby_start_age`, pin `mobs/finalize.rs`).
pub const CHICKEN_BABY_AGE: i32 = -24_000;

/// What one animal pass derives from a spot (`AnimalEffect.calcValues`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Animal {
    /// The amount the spot's block box is inflated by on every side (`dist`).
    pub dist: i32,
    /// The breed branch's chance (`min(50, ceil(|aura| / 500000 / count))`):
    /// computed for fidelity; the breed branch itself is
    /// `blocked(no-set-in-love-handle)` and does not consume it yet.
    pub chance: i32,
}

/// Whether an animal hatch pass fires, and with what reach and chance.
///
/// Upstream fires only at a *strictly positive* spot whose signed
/// radius-30 area aura reaches 1,500,000. `chance =
/// min(50, ceil(|aura| / 500000 / spotCount))` (the float ceil becomes
/// exact integer ceil-division in i64, the spread precedent) and `dist =
/// clamp(|aura| / 150000, 5, 35)` (Java integer division). A spot count of
/// 0 cannot occur for a spot that exists; the guard keeps the division
/// total at the port's widths.
#[must_use]
pub fn animal(spot: i32, area_aura: i32, spot_count: i32) -> Option<Animal> {
    if spot <= 0 || spot_count <= 0 || area_aura < ANIMAL_MIN_AREA {
        return None;
    }
    let magnitude = i64::from(area_aura.unsigned_abs());
    let denominator = 500_000_i64 * i64::from(spot_count);
    let chance = ((magnitude + denominator - 1) / denominator).min(50);
    if chance <= 0 {
        return None;
    }
    let dist = (magnitude / 150_000).clamp(5, i64::from(ANIMAL_MAX_DIST));
    Some(Animal {
        dist: dist as i32,
        chance: chance as i32,
    })
}

/// Whether the animal pass is due on this tick (`gameTime % 200 == 0`).
#[must_use]
pub fn animal_due(tick: i64) -> bool {
    tick % ANIMAL_TICKS == 0
}

/// Whether an item entity's stack is an egg past half its lifespan, ready
/// to hatch (`stack.getItem() instanceof EggItem` and
/// `item.getAge() >= item.lifespan / 2`).
///
/// The pin exposes no `EggItem` class test, so the port matches the
/// vanilla egg id (the anger species-set precedent); modded `EggItem`
/// subclasses are missed. Turtle and sniffer eggs are blocks upstream,
/// never thrown-egg items.
#[must_use]
pub fn hatch_ready(item_id: &str, age: i32) -> bool {
    item_id == "minecraft:egg" && age >= EGG_ITEM_LIFESPAN / 2
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: ore spawn (`OreSpawnEffect`)
// ---------------------------------------------------------------------------

/// The radius the ore-spawn effect measures the area over
/// (`getAuraAndSpotAmountInArea(level, pos, 30)`).
pub const ORE_SPAWN_RADIUS: i32 = 30;

/// The least signed radius-30 area aura the effect fires past
/// (`aura <= 2000000` returns — strictly greater required).
pub const ORE_SPAWN_MIN_AREA: i32 = 2_000_000;

/// How often the effect fires (`level.getGameTime() % 40 != 0` returns).
/// The port's effects driver is a running-tick counter, so the period is
/// the same 40 ticks at an arbitrary phase (explosion precedent).
pub const ORE_SPAWN_TICKS: i64 = 40;

/// The cap on the attempt count (`min(20, ceil(aura / 300000 / count))`).
pub const ORE_SPAWN_MAX_AMOUNT: i32 = 20;

/// The cap on the inflated-box reach (`clamp(aura / 150000, 5, 20)`).
pub const ORE_SPAWN_MAX_DIST: i32 = 20;

/// The radius the conversion drain searches for its spot
/// (`getHighestSpot(level, orePos, 30, pos)`).
pub const ORE_SPAWN_DRAIN_RADIUS: i32 = 30;

/// The overworld ore families upstream registers (`ModRecipes.init`):
/// each entry is a NeoForge common block tag and its weight
/// (`WeightedOre`, `ModRecipes.java:45-96`). Families the installed game
/// has no members for (every modded tag here in a vanilla-only game)
/// are filtered out by the glue, which is upstream's re-pick loop
/// renormalized.
pub const OVERWORLD_ORES: &[(&str, i32)] = &[
    ("c:ores/coal", 5_000),
    ("c:ores/iron", 3_000),
    ("c:ores/gold", 500),
    ("c:ores/diamond", 50),
    ("c:ores/lapis", 250),
    ("c:ores/redstone", 200),
    ("c:ores/emerald", 30),
    ("c:ores/copper", 2_000),
    ("c:ores/tin", 1_800),
    ("c:ores/lead", 1_500),
    ("c:ores/silver", 1_000),
    ("c:ores/nickel", 100),
    ("c:ores/platinum", 20),
    ("c:ores/aluminum", 1_200),
    ("c:ores/aluminium", 1_200),
    ("c:ores/osmium", 1_500),
    ("c:ores/zinc", 1_000),
    ("c:ores/yellorite", 1_200),
    ("c:ores/uranium", 400),
    ("c:ores/apatite", 700),
    ("c:ores/ruby", 40),
    ("c:ores/peridot", 40),
    ("c:ores/topaz", 40),
    ("c:ores/tanzanite", 40),
    ("c:ores/malachite", 40),
    ("c:ores/sapphire", 40),
    ("c:ores/amber", 150),
    ("c:ores/resonating", 50),
    ("c:ores/sulfur", 600),
    ("c:ores/saltpeter", 250),
    ("c:ores/salt", 2_900),
    ("c:ores/draconium", 5),
];

/// The nether ore families upstream registers (`ModRecipes.init`,
/// `ModRecipes.java:46-95`): each entry is a NeoForge common block tag
/// (`ore()` builds `c:<name>`) and its weight, appended to
/// `NETHER_ORES` in this order. Quartz, `netherite_scrap`, firestone,
/// cobalt and ardite carry no `nether/` segment in their tag names.
/// Families the installed game has no members for are filtered out by
/// the glue, exactly as in [`OVERWORLD_ORES`].
pub const NETHER_ORES: &[(&str, i32)] = &[
    ("c:ores/nether/coal", 5_000),
    ("c:ores/nether/iron", 3_000),
    ("c:ores/nether/gold", 500),
    ("c:ores/nether/diamond", 50),
    ("c:ores/nether/lapis", 250),
    ("c:ores/nether/redstone", 200),
    ("c:ores/nether/emerald", 30),
    ("c:ores/quartz", 8_000),
    ("c:ores/netherite_scrap", 30),
    ("c:ores/nether/copper", 2_000),
    ("c:ores/nether/tin", 1_800),
    ("c:ores/nether/lead", 1_500),
    ("c:ores/nether/silver", 1_000),
    ("c:ores/nether/nickel", 100),
    ("c:ores/nether/platinum", 20),
    ("c:ores/firestone", 30),
    ("c:ores/cobalt", 50),
    ("c:ores/ardite", 50),
];

/// The dimension arm of one ore-spawn pass (`OreSpawnEffect.java:87-93`):
/// the exact required base block and the family table for the level the
/// spot stands in. The overworld arm requires `minecraft:stone` and
/// reads [`OVERWORLD_ORES`]; the else arm — the nether, the only other
/// type `appliesHere` (:154-157) admits — requires
/// `minecraft:netherrack` and reads [`NETHER_ORES`].
#[must_use]
pub fn ore_branch(nether: bool) -> (&'static str, &'static [(&'static str, i32)]) {
    if nether {
        ("minecraft:netherrack", NETHER_ORES)
    } else {
        ("minecraft:stone", OVERWORLD_ORES)
    }
}

/// What one ore-spawn pass derives from a spot (`OreSpawnEffect.calcValues`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OreSpawn {
    /// The per-pass attempt count (`amount`, capped at 20).
    pub amount: i32,
    /// The inflated-box reach (`dist`, clamped to 5..=20).
    pub dist: i32,
}

/// Whether an ore-spawn pass fires at a spot, and with what reach.
///
/// Upstream fires only at a *strictly positive* spot whose signed
/// radius-30 area aura **exceeds** 2,000,000 (`aura <= 2000000` returns,
/// unlike the other effects' at-least gates). `amount =
/// min(20, ceil(|aura| / 300000 / spotCount))` (the float ceil becomes
/// exact integer ceil-division in i64, the spread precedent) and `dist =
/// clamp(|aura| / 150000, 5, 20)` (Java integer division; at the floor
/// the quotient is already 13). A spot count of 0 cannot occur for a
/// spot that exists; the guard keeps the division total.
#[must_use]
pub fn ore_spawn(spot: i32, area_aura: i32, spot_count: i32) -> Option<OreSpawn> {
    if spot <= 0 || spot_count <= 0 || area_aura <= ORE_SPAWN_MIN_AREA {
        return None;
    }
    let magnitude = i64::from(area_aura.unsigned_abs());
    let denominator = 300_000_i64 * i64::from(spot_count);
    let amount = ((magnitude + denominator - 1) / denominator).min(i64::from(ORE_SPAWN_MAX_AMOUNT));
    if amount <= 0 {
        return None;
    }
    let dist = (magnitude / 150_000).clamp(5, i64::from(ORE_SPAWN_MAX_DIST));
    Some(OreSpawn {
        amount: amount as i32,
        dist: dist as i32,
    })
}

/// Whether the ore-spawn pass is due on this tick (`gameTime % 40 == 0`).
#[must_use]
pub fn ore_spawn_due(tick: i64) -> bool {
    tick % ORE_SPAWN_TICKS == 0
}

/// What one conversion drains from the fullest spot in radius 30 of the
/// ore (`(20000 - ore.getWeight().asInt() * 2) * 2`): the rarer the
/// family, the dearer the stone.
#[must_use]
pub fn ore_drain(weight: i32) -> i32 {
    (20_000 - weight * 2) * 2
}

/// The weighted family draw (`WeightedRandom.getRandomItem`): `roll`
/// reduced over the entries' total weight, walked in table order.
/// Entries are the families the installed game has members for (the
/// glue's filter), which is upstream's re-pick-until-membered loop
/// renormalized. Non-positive weights never draw.
#[must_use]
pub fn ore_pick<'a>(entries: &[(&'a str, i32)], roll: u64) -> Option<(&'a str, i32)> {
    let total: u64 = entries
        .iter()
        .map(|&(_, weight)| u64::try_from(weight.max(0)).unwrap_or(0))
        .sum();
    if total == 0 {
        return None;
    }
    let mut draw = roll % total;
    for &(tag, weight) in entries {
        let span = u64::try_from(weight.max(0)).unwrap_or(0);
        if draw < span {
            return Some((tag, weight));
        }
        draw -= span;
    }
    None
}

/// The deterministic draw seed for one pass (`level.random` has no
/// observable order the port can reproduce; the landed effects shake a
/// position-seeded LCG instead, grass-die precedent). Seeded by the spot
/// and the driver tick, so passes differ and runs reproduce.
#[must_use]
pub fn ore_roll(pos: [i32; 3], tick: i64) -> u64 {
    let mut seed = (pos[0] as u64 & 0xffff_ffff)
        ^ ((pos[1] as u64 & 0xffff) << 32)
        ^ ((pos[2] as u64 & 0xffff) << 48)
        ^ (tick as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ 0xd1b5_4a32_d192_ed03;
    next_offset(&mut seed)
}

/// Where one ore-spawn pass looks for stone: the spot itself first, then
/// `amount - 1` positions scattered within `dist` (halved on Y, the
/// grass-die shape). Starting at the spot is a deliberate deviation:
/// upstream's gaussian scatter around the powder eye can miss the very
/// spot that drives the effect, which makes it unobservable in a small
/// game scenario (the grass-die precedent, recorded there).
#[must_use]
pub fn ore_targets(pos: [i32; 3], params: &OreSpawn, tick: i64) -> Vec<[i32; 3]> {
    let mut targets = Vec::with_capacity(params.amount.max(1) as usize);
    targets.push(pos);
    let mut seed = (pos[0] as u64 & 0xffff_ffff)
        ^ ((pos[1] as u64 & 0xffff) << 32)
        ^ ((pos[2] as u64 & 0xffff) << 48)
        ^ (tick as u64).wrapping_mul(0x2545_f491_4f6c_dd1d)
        ^ 0x9e37_79b9_7f4a_7c15;
    let (span, yspan) = (params.dist.max(1), (params.dist / 2).max(1));
    for _ in 1..params.amount.max(1) {
        let x = pos[0] + (next_offset(&mut seed) % (2 * span as u64 + 1)) as i32 - span;
        let y = pos[1] + (next_offset(&mut seed) % (2 * yspan as u64 + 1)) as i32 - yspan;
        let z = pos[2] + (next_offset(&mut seed) % (2 * span as u64 + 1)) as i32 - span;
        targets.push([x, y, z]);
    }
    targets
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: nether-grass growth (`NetherGrassEffect`)
// ---------------------------------------------------------------------------

/// The radius the nether-grass growth effect measures the area over
/// (`getAuraAndSpotAmountInArea(level, pos, 30)`).
pub const NETHER_GRASS_GROW_RADIUS: i32 = 30;

/// The least signed radius-30 area aura the effect fires at
/// (`aura < 1500000` returns — allow-on-equal).
pub const NETHER_GRASS_GROW_MIN_AREA: i32 = 1_500_000;

/// How often the effect fires (`level.getGameTime() % 40 != 0` returns).
/// The port's effects driver is a running-tick counter, so the period is
/// the same 40 ticks at an arbitrary phase (ore-spawn precedent).
pub const NETHER_GRASS_GROW_TICKS: i64 = 40;

/// The cap on the attempt count (`min(20, ceil(aura / 100000 / count))`).
pub const NETHER_GRASS_GROW_MAX_AMOUNT: i32 = 20;

/// The cap on the scatter reach (`clamp(aura / 100000, 5, 35)`).
pub const NETHER_GRASS_GROW_MAX_DIST: i32 = 35;

/// The radius the conversion drain searches for its spot
/// (`getHighestSpot(level, goalPos, 25, pos)`).
pub const NETHER_GRASS_GROW_DRAIN_RADIUS: i32 = 25;

/// What one conversion drains from the fullest spot in radius 25
/// (`drainAura(closestSpot, 500)`).
pub const NETHER_GRASS_GROW_COST: i32 = 500;

/// The common block tag the growth branch converts (`Tags.Blocks.NETHERRACKS`,
/// the NeoForge common tag `c:netherracks`; the port carries that tag file
/// with the vanilla `minecraft:netherrack` member, as the ore-spawn slice
/// carries `c:ores/*`, because the prepared 26.3 root ships no `c:` tags).
pub const NETHER_RACKS_TAG: &str = "c:netherracks";

/// What one nether-grass growth pass derives from a spot
/// (`NetherGrassEffect.calcValues`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NetherGrassGrow {
    /// The ceiling of the per-pass attempt count (`amount`, capped at 20).
    pub amount: i32,
    /// The scatter radius, clamped to 5..=35 (`dist`).
    pub dist: i32,
}

/// Whether a rich spot's nether-grass growth effect fires, and with what reach.
///
/// Upstream fires only at a *strictly positive* spot whose signed
/// radius-30 area aura reaches 1,500,000 (`aura < 1500000` returns).
/// `amount = min(20, ceil(|aura| / 100000 / spotCount))` (the float ceil
/// becomes exact integer ceil-division in i64, the ore-spawn precedent),
/// refused at `<= 1`; `dist = clamp(|aura| / 100000, 5, 35)` (Java integer
/// division). A spot count of 0 cannot occur for a spot that exists; the
/// guard keeps the division total.
#[must_use]
pub fn nether_grass_grow(spot: i32, area_aura: i32, spot_count: i32) -> Option<NetherGrassGrow> {
    if spot <= 0 || spot_count <= 0 || area_aura < NETHER_GRASS_GROW_MIN_AREA {
        return None;
    }
    let magnitude = i64::from(area_aura.unsigned_abs());
    let denominator = 100_000_i64 * i64::from(spot_count);
    let amount =
        ((magnitude + denominator - 1) / denominator).min(i64::from(NETHER_GRASS_GROW_MAX_AMOUNT));
    if amount <= 1 {
        return None;
    }
    let dist = (magnitude / 100_000).clamp(5, i64::from(NETHER_GRASS_GROW_MAX_DIST));
    Some(NetherGrassGrow {
        amount: amount as i32,
        dist: dist as i32,
    })
}

/// Whether the nether-grass growth pass is due on this tick
/// (`gameTime % 40 == 0`).
#[must_use]
pub fn nether_grass_grow_due(tick: i64) -> bool {
    tick % NETHER_GRASS_GROW_TICKS == 0
}

/// How many targets one pass tries. Upstream's inclusive loop starts at
/// `amount / 2 + random(amount / 2)` down to 0, so between `amount / 2 + 1`
/// and `amount` attempts; the port takes the minimum, deterministically.
#[must_use]
pub fn nether_grass_grow_attempts(params: &NetherGrassGrow) -> i32 {
    params.amount / 2 + 1
}

/// Whether a block converts to nether grass (`NetherGrassEffect.update`
/// `:76-82`): it is in the netherracks tag, and the cell above it is not
/// face-sturdy down. Both answers are the glue's reads (the merged tag and
/// the pin's face-support query); an unknown answer on either side is
/// inert, never a conversion — the leaves-tag `None` precedent, and for
/// the sturdy read the loader's settled cells the query answers `Some`.
#[must_use]
pub fn nether_grass_grow_converts(
    in_netherracks_tag: Option<bool>,
    above_sturdy: Option<bool>,
) -> bool {
    in_netherracks_tag == Some(true) && above_sturdy == Some(false)
}

/// Where one nether-grass growth pass looks: the spot itself first, then
/// `attempts - 1` positions scattered within `dist` (halved on Y, the
/// ore-spawn shape; upstream scatters by a full gaussian on every axis,
/// which can miss the driving spot entirely). Seeded by spot and tick so
/// passes differ and runs reproduce. The glue scans each target's column
/// `y - 5 ..= y + 5` as upstream does (`:71-73`).
#[must_use]
pub fn nether_grass_grow_targets(
    pos: [i32; 3],
    params: &NetherGrassGrow,
    tick: i64,
) -> Vec<[i32; 3]> {
    let attempts = nether_grass_grow_attempts(params).max(1);
    let mut targets = Vec::with_capacity(attempts as usize);
    targets.push(pos);
    let mut seed = (pos[0] as u64 & 0xffff_ffff)
        ^ ((pos[1] as u64 & 0xffff) << 32)
        ^ ((pos[2] as u64 & 0xffff) << 48)
        ^ (tick as u64).wrapping_mul(0x2545_f491_4f6c_dd1d)
        ^ 0x9e37_79b9_7f4a_7c15
        ^ 0xa24b_a303_9b2c_7d19;
    let (span, yspan) = (params.dist.max(1), (params.dist / 2).max(1));
    for _ in 1..attempts {
        let x = pos[0] + (next_offset(&mut seed) % (2 * span as u64 + 1)) as i32 - span;
        let y = pos[1] + (next_offset(&mut seed) % (2 * yspan as u64 + 1)) as i32 - yspan;
        let z = pos[2] + (next_offset(&mut seed) % (2 * span as u64 + 1)) as i32 - span;
        targets.push([x, y, z]);
    }
    targets
}

// ---------------------------------------------------------------------------
// Block behaviour: nether-grass random-tick decay (`BlockNetherGrass`)
// ---------------------------------------------------------------------------

/// What a covered nether grass decays to on its random tick
/// (`Blocks.NETHERRACK.defaultBlockState()`).
pub const NETHER_GRASS_DECAY_TARGET: &str = "minecraft:netherrack";

/// Whether a randomly ticked block decays (`BlockNetherGrass.randomTick`):
/// only the mod's own nether grass, and only when the cell above it is
/// face-sturdy down. The sturdy answer is the glue's pin read
/// (`LevelRef::block_face_sturdy` on the cell above, `Down`/`Full`); an
/// unknown answer is inert, never a decay — upstream's boolean false there,
/// and the growth slice's `None` precedent.
#[must_use]
pub fn nether_grass_decay_decays(block_id: &str, above_sturdy: Option<bool>) -> bool {
    block_id == "naturesaura:nether_grass" && above_sturdy == Some(true)
}

/// Whether a block id is air (`BlockState.isAir`: the three air blocks).
#[must_use]
pub fn nether_grass_is_air(block_id: &str) -> bool {
    matches!(
        block_id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

/// Whether bone meal is a valid target on a nether grass whose cell above
/// holds `above` (`BlockNetherGrass.isValidBonemealTarget`).
#[must_use]
pub fn nether_grass_bonemeal_valid(above: &str) -> bool {
    nether_grass_is_air(above)
}

/// Whether the spread places a grass block in a cell (`performBonemeal`):
/// the cell is air and the block below it is in the dirt tag
/// (`GrassBlock.canSurvive`); an unknown tag answer never places.
#[must_use]
pub fn nether_grass_spread_places(cell: &str, below_in_dirt: Option<bool>) -> bool {
    nether_grass_is_air(cell) && below_in_dirt == Some(true)
}

/// Whether the spread walk continues from a cell (`performBonemeal`'s walk
/// test): the block below the walk cell is this block and the walk cell is
/// not a full collision cube.
#[must_use]
pub fn nether_grass_walk_continues(below: &str, cell_full_collision: bool) -> bool {
    below == "naturesaura:nether_grass" && !cell_full_collision
}

/// Whether collision `boxes` at `cell` are exactly the cell's full cube
/// (`BlockState.isCollisionShapeFullBlock` under an empty context).
#[must_use]
pub fn nether_grass_collision_is_full(boxes: &[[f64; 6]], cell: [i32; 3]) -> bool {
    boxes.len() == 1
        && boxes[0]
            == [
                f64::from(cell[0]),
                f64::from(cell[1]),
                f64::from(cell[2]),
                f64::from(cell[0] + 1),
                f64::from(cell[1] + 1),
                f64::from(cell[2] + 1),
            ]
}

/// How many attempts one bonemeal spread makes (`for (i = 0; i < 128; ++i)`);
/// attempt `i` walks `i / 16` steps before its placement check.
pub const NETHER_GRASS_BONEMEAL_ATTEMPTS: i32 = 128;

/// The block tag the spread's placement test reads (`GrassBlock.canSurvive`
/// asks the block below against `minecraft:dirt`); this port carries the tag
/// with the mod's nether grass as its only value.
pub const DIRT_TAG: &str = "minecraft:dirt";

// ---------------------------------------------------------------------------
// Block behaviour: decayed-leaves random tick (`BlockDecayedLeaves`)
// ---------------------------------------------------------------------------

/// Whether a randomly ticked block decays to air (`BlockDecayedLeaves.
/// randomTick`): unconditional on the server — the block's own id is the
/// whole rule, with no state, neighbour or roll condition.
#[must_use]
pub fn decayed_leaves_decay_decays(block_id: &str) -> bool {
    block_id == "naturesaura:decayed_leaves"
}

/// Whether an ancient leaves cell decays to decayed leaves on its random
/// tick (`BlockAncientLeaves.randomTick`'s container branch): the block is
/// the mod's ancient leaves and its container holds no aura (`<= 0`). An
/// unknown container answer (`None`, no block-entity read) never decays.
#[must_use]
pub fn ancient_leaves_empty_decays(block_id: &str, container_aura: Option<i32>) -> bool {
    block_id == "naturesaura:ancient_leaves" && container_aura.is_some_and(|aura| aura <= 0)
}

// ---------------------------------------------------------------------------
// Block behaviour: golden-leaves random tick (`BlockGoldenLeaves`)
// ---------------------------------------------------------------------------

/// The jar's highest `stage` (`BlockGoldenLeaves.HIGHEST_STAGE`), the stage
/// its loot table requires.
pub const GOLDEN_LEAVES_HIGHEST_STAGE: u8 = 3;

/// The six unit offsets in `Direction.values()` order (down, up, north,
/// south, west, east) - `Direction.getRandom`'s order.
pub const UNIT_OFFSETS: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

/// The stage a random tick moves a golden leaves block to
/// (`BlockGoldenLeaves.randomTick`'s `stage < HIGHEST_STAGE` branch): one
/// higher, or `None` at the top, where the block keeps its stage.
#[must_use]
pub fn golden_leaves_next_stage(stage: u8) -> Option<u8> {
    (stage < GOLDEN_LEAVES_HIGHEST_STAGE).then(|| stage + 1)
}

/// Whether a random tick on a golden leaves block converts a neighbour
/// (`BlockGoldenLeaves.convert`): a leaf that is neither the mod's ancient
/// nor its golden leaves. The pin has no `instanceof LeavesBlock` test, so
/// the glue supplies the installed game's merged `minecraft:leaves`
/// membership (`None` when tags are unavailable: inert), and the two
/// exclusions are by id, as upstream's two class checks are.
#[must_use]
pub fn golden_leaves_converts(block_id: &str, in_leaves_tag: Option<bool>) -> bool {
    in_leaves_tag == Some(true)
        && block_id != "naturesaura:ancient_leaves"
        && block_id != "naturesaura:golden_leaves"
}

/// The `distance` a converted golden leaves takes from its source
/// (`BlockGoldenLeaves.convert` copies it when present, else 1).
#[must_use]
pub fn golden_leaves_distance(source: Option<&str>) -> &str {
    source.unwrap_or("1")
}

/// The `persistent` a converted golden leaves takes from its source
/// (copied when present, else false).
#[must_use]
pub fn golden_leaves_persistent(source: Option<&str>) -> bool {
    source == Some("true")
}

/// The `Direction` index (into [`UNIT_OFFSETS`]) one random tick picks.
/// Upstream draws `level.random`; the port owns a sequence seeded from the
/// position alone so the pick is reproducible (recorded as a deviation in
/// `notes.md`), the same shape as the grass-die scatter.
#[must_use]
pub fn golden_leaves_direction(pos: [i32; 3]) -> usize {
    let mut seed = (pos[0] as u64 & 0xffff_ffff)
        ^ ((pos[1] as u64 & 0xffff) << 32)
        ^ ((pos[2] as u64 & 0xffff) << 48)
        ^ 0xd1b5_4a32_d192_ed03;
    (next_offset(&mut seed) % 6) as usize
}

/// What one gold-fiber use does (`ItemGoldFiber.useOn` calling
/// `BlockGoldenLeaves.convert`): the converted state's copied properties and
/// the fiber the use spends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoldFiberUse<'a> {
    /// The `distance` the converted golden leaves takes from its source.
    pub distance: &'a str,
    /// The `persistent` the converted golden leaves takes from its source.
    pub persistent: bool,
    /// How many fibers the use spends (`stack.shrink(1)`).
    pub consumed: u32,
}

/// The decision `ItemGoldFiber.useOn` makes on the clicked block: the same
/// leaf rule the golden leaves' random tick uses, with the source's
/// `distance`/`persistent` copied (the golden leaves' own `stage` stays at its
/// default 0) and one fiber spent. `None` when the block is no convertible
/// leaf, where upstream passes and spends nothing.
#[must_use]
pub fn gold_fiber_use<'a>(
    block_id: &str,
    in_leaves_tag: Option<bool>,
    distance: Option<&'a str>,
    persistent: Option<&'a str>,
) -> Option<GoldFiberUse<'a>> {
    if !golden_leaves_converts(block_id, in_leaves_tag) {
        return None;
    }
    Some(GoldFiberUse {
        distance: golden_leaves_distance(distance),
        persistent: golden_leaves_persistent(persistent),
        consumed: 1,
    })
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: nether decay (`NetherDecayEffect`)
// ---------------------------------------------------------------------------

/// The radius the nether-decay effect measures the area over
/// (`getAuraAndSpotAmountInArea(level, pos, 50)`).
pub const NETHER_DECAY_RADIUS: i32 = 50;

/// The block tag the nylium branch reads at runtime (`minecraft:nylium`).
pub const NYLIUM_TAG: &str = "minecraft:nylium";

/// What one nether-decay pass derives from a spot (`NetherDecayEffect.calcValues`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NetherDecay {
    /// The ceiling of the per-pass attempt count (`amount`).
    pub amount: i32,
    /// The scatter radius, clamped to 5..=75 (`dist`).
    pub dist: i32,
}

/// Whether a drained Nether spot's decay effect fires, and with what reach.
///
/// Upstream fires only at a *negative* spot whose radius-50 area aura
/// (`1_000_000 + the spot sum`) is also negative, and only when
/// `amount = min(300, ceil(|aura| / 50000 / spotCount))` exceeds 1 — half the
/// grass-die divisors, so it reacts to half the debt. `dist` is
/// `clamp(|aura| / 50000, 5, 75)` (Java integer division). Unlike plant boost,
/// a pass drains no aura: the spot's debt is the trigger, not the price.
#[must_use]
pub fn nether_decay(spot: i32, area_aura: i32, spot_count: i32) -> Option<NetherDecay> {
    if spot >= 0 || spot_count <= 0 || area_aura >= 0 {
        return None;
    }
    let magnitude = i64::from(area_aura.unsigned_abs());
    // `Mth.ceil(abs(aura) / 50000F / spotCount)` — one division, so the rounding
    // is on the whole quotient, not on `abs(aura) / 50000` first.
    let denominator = 50_000_i64 * i64::from(spot_count);
    let amount = ((magnitude + denominator - 1) / denominator).min(300);
    if amount <= 1 {
        return None;
    }
    // `Mth.clamp(abs(aura) / 50000, 5, 75)` — Java's integer division.
    let dist = (magnitude / 50_000).clamp(5, 75);
    Some(NetherDecay {
        amount: amount as i32,
        dist: dist as i32,
    })
}

/// How many targets one pass tries. Upstream's inclusive loop starts at
/// `amount / 2 + random(amount / 2)` down to 0, so between `amount / 2 + 1`
/// and `amount` attempts; the port takes the minimum, deterministically.
#[must_use]
pub fn nether_decay_attempts(params: &NetherDecay) -> i32 {
    params.amount / 2 + 1
}

/// Where one nether-decay pass looks: the spot itself first, then
/// `attempts - 1` positions scattered within `dist` (halved on Y, as the
/// grass-die and plant-boost precedents do; upstream scatters by a full
/// gaussian on every axis, which can miss the driving spot entirely).
#[must_use]
pub fn nether_decay_targets(pos: [i32; 3], params: &NetherDecay) -> Vec<[i32; 3]> {
    let attempts = nether_decay_attempts(params).max(1);
    let mut targets = Vec::with_capacity(attempts as usize);
    targets.push(pos);
    let mut seed = (pos[0] as u64 & 0xffff_ffff)
        ^ ((pos[1] as u64 & 0xffff) << 32)
        ^ ((pos[2] as u64 & 0xffff) << 48)
        ^ 0x9e37_79b9_7f4a_7c15
        ^ 0x51ab_3c9d_27e4_f08a
        ^ 0x6d2b_79f5_8a3c_e1d7;
    let (span, yspan) = (params.dist.max(1), (params.dist / 2).max(1));
    for _ in 1..attempts {
        let x = pos[0] + (next_offset(&mut seed) % (2 * span as u64 + 1)) as i32 - span;
        let y = pos[1] + (next_offset(&mut seed) % (2 * yspan as u64 + 1)) as i32 - yspan;
        let z = pos[2] + (next_offset(&mut seed) % (2 * span as u64 + 1)) as i32 - span;
        targets.push([x, y, z]);
    }
    targets
}

/// What a nether-decay pass replaces a block with (`NetherDecayEffect.update`'s
/// degrade branch, in branch order).
///
/// Nylium is the installed game's merged `minecraft:nylium` tag (the glue
/// passes `Host::block_in_tag`'s answer), so a datapack or mod nylium in the
/// tag decays and one the tag removed does not; `None` (tags not loaded yet)
/// leaves only that branch inert while the explicit ids still degrade, as
/// the leaves branch treats `None`. The chain ends at soul sand: glowstone
/// to netherrack, nylium and netherrack to soul soil, soul soil to soul sand.
/// The artefact's fire branch has no public pin helper and is not ported
/// (recorded in `notes.md`); a just-degraded solid block could not be ignited
/// in the same attempt either way, since `canBePlacedAt` needs air there.
#[must_use]
pub fn nether_decay_replacement(block: &str, in_nylium_tag: Option<bool>) -> Option<&'static str> {
    match block {
        "minecraft:glowstone" => Some("minecraft:netherrack"),
        "minecraft:netherrack" => Some("minecraft:soul_soil"),
        "minecraft:soul_soil" => Some("minecraft:soul_sand"),
        _ if in_nylium_tag == Some(true) => Some("minecraft:soul_soil"),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: breathless (`BreathlessEffect` + `PotionBreathless`)
// ---------------------------------------------------------------------------

/// The radius the breathless effect measures the area over
/// (`getAuraInArea(level, pos, 50)`).
pub const BREATHLESS_RADIUS: i32 = 50;

/// How long each application lasts (`new MobEffectInstance(BREATHLESS, 300, amp)`).
pub const BREATHLESS_DURATION: i32 = 300;

/// How often the effect re-applies (`level.getGameTime() % 100 != 0` returns).
/// The port's effects driver is a running-tick counter, so the period is the
/// same 100 ticks at an arbitrary phase (balance precedent).
pub const BREATHLESS_TICKS: i64 = 100;

/// The least inflated-box reach the effect fires at (`dist < 10` returns).
pub const BREATHLESS_MIN_DIST: i32 = 10;

/// The cap on the inflated-box reach (`Math.min(|aura| / 50000, 75)`).
pub const BREATHLESS_MAX_DIST: i32 = 75;

/// What one breathless pass derives from a spot (`BreathlessEffect.calcValues`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Breathless {
    /// The amount the spot's block box is inflated by on every side (`dist`).
    pub dist: i32,
    /// The effect amplifier (`min(floor(|aura| / 2500000), 3)`).
    pub amp: i32,
}

/// Whether a breathless pass fires, and with what reach and strength.
///
/// Upstream fires only at a *negative* spot whose radius-50 area aura is
/// not positive (`aura > 0` returns; an area of exactly 0 then refuses on
/// `dist`). `dist = min(|aura| / 50000, 75)` (Java integer division) must
/// reach 10, and `amp` rises one per 2,500,000 of area debt, capped at 3.
/// Upstream computes the amplifier through an f32 division; integer
/// division is the intended floor (spread-slice defect precedent).
#[must_use]
pub fn breathless(spot: i32, area_aura: i32) -> Option<Breathless> {
    if spot >= 0 || area_aura > 0 {
        return None;
    }
    let magnitude = i64::from(area_aura.unsigned_abs());
    let dist = (magnitude / 50_000).min(i64::from(BREATHLESS_MAX_DIST));
    if dist < i64::from(BREATHLESS_MIN_DIST) {
        return None;
    }
    let amp = (magnitude / 2_500_000).min(3);
    Some(Breathless {
        dist: dist as i32,
        amp: amp as i32,
    })
}

/// Whether the breathless pass is due on this tick (`gameTime % 100 == 0`).
#[must_use]
pub fn breathless_due(tick: i64) -> bool {
    tick % BREATHLESS_TICKS == 0
}

/// The effect tick's period for an amplifier (`200 >> amplifier`).
///
/// Java masks the shift distance to five bits, so amplifiers 8..31 divide
/// the period to 0 (the tick never acts) and 32 starts again at 200. That
/// quirk is preserved: an amplifier that arrives here came from
/// `addEffect`, which accepts 0..=255.
#[must_use]
pub fn breathless_tick_mod(amplifier: i32) -> i32 {
    200_i32.wrapping_shr(amplifier.max(0) as u32)
}

/// Whether the breathless effect acts this tick
/// (`PotionBreathless.shouldApplyEffectTickThisTick`): the period divides
/// the ticks left and the drawn coin lands. Upstream draws an unseeded
/// `Random` coin; the glue supplies an LCG coin (recorded deviation in
/// `notes.md`), which leaves the period rule — the observable shape —
/// exact.
#[must_use]
pub fn breathless_should_tick(duration: i32, amplifier: i32, coin: bool) -> bool {
    let period = breathless_tick_mod(amplifier);
    period > 0 && duration % period == 0 && coin
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: explosion (`ExplosionEffect`)
// ---------------------------------------------------------------------------

/// The radius the explosion effect measures the area over
/// (`getAuraInArea(level, pos, 85)`).
pub const EXPLOSION_RADIUS: i32 = 85;

/// The area-aura floor the effect needs (`aura > -5000000` returns; an area
/// of exactly -5,000,000 passes).
pub const EXPLOSION_AREA_FLOOR: i32 = -5_000_000;

/// How often the effect fires (`level.getGameTime() % 40 != 0` returns). The
/// port's effects driver is a running-tick counter, so the period is the
/// same 40 ticks at an arbitrary phase (balance/breathless precedent).
pub const EXPLOSION_TICKS: i64 = 40;

/// What one explosion pass derives from a spot (`ExplosionEffect.calcValues`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Explosion {
    /// The blast radius (`min(|aura| / 5000000F, 5F)`).
    pub strength: f32,
    /// The scatter/reach limit (`clamp(|aura| / 200000, 25, 100)`).
    pub dist: i32,
}

/// Whether an explosion pass fires, and with what blast.
///
/// Upstream fires only at a *negative* spot whose radius-85 area aura is at
/// most -5,000,000. The random gate `chance = 140 - |aura| / 200000` refuses
/// unless `nextInt(chance) == 0` when `chance > 1`; the glue supplies that
/// draw as `coin` (a splitmix64 counter, breathless precedent), so a chance
/// of 1 or below — an area debt of 27,800,000 or more — always fires.
/// `strength` rises one per 5,000,000 of area debt, capped at 5 (upstream's
/// `strength <= 0` refusal is unreachable once the -5,000,000 floor passes,
/// as strength is then at least 1); `dist` is one block per 200,000 of debt,
/// clamped to 25..=100. The magnitude is taken in i64 so `i32::MIN` cannot
/// overflow the way Java's `Math.abs(int)` would.
#[must_use]
pub fn explosion(spot: i32, area_aura: i32, coin: bool) -> Option<Explosion> {
    if spot >= 0 || area_aura > EXPLOSION_AREA_FLOOR {
        return None;
    }
    let magnitude = i64::from(area_aura.unsigned_abs());
    let chance = 140 - magnitude / 200_000;
    if chance > 1 && !coin {
        return None;
    }
    let strength = ((magnitude as f32) / 5_000_000.0).min(5.0);
    if strength <= 0.0 {
        return None;
    }
    let dist = (magnitude / 200_000).clamp(25, 100) as i32;
    Some(Explosion { strength, dist })
}

/// Whether the explosion pass is due on this tick (`gameTime % 40 == 0`).
#[must_use]
pub fn explosion_due(tick: i64) -> bool {
    tick % EXPLOSION_TICKS == 0
}

/// The deterministic explosion centre for one pass: the spot's own column at
/// the surface height the glue read there, when that position is within
/// `dist` of the spot (`chosenPos.distSqr(pos) <= dist * dist`, all axes).
///
/// Upstream scatters the column by a gaussian draw of `dist` blocks on x/z;
/// the port centres on the spot column instead (the grass-die spot-first
/// precedent, recorded in `notes.md`), which keeps the blast observable and
/// inside the same reach rule.
#[must_use]
pub fn explosion_target(pos: [i32; 3], surface_y: i32, params: &Explosion) -> Option<[i32; 3]> {
    let dx = i64::from(pos[0]) - i64::from(pos[0]);
    let dy = i64::from(surface_y) - i64::from(pos[1]);
    let dz = i64::from(pos[2]) - i64::from(pos[2]);
    let limit = i64::from(params.dist) * i64::from(params.dist);
    if dx * dx + dy * dy + dz * dz > limit {
        return None;
    }
    Some([pos[0], surface_y, pos[2]])
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: anger (`AngerEffect`)
// ---------------------------------------------------------------------------

/// The radius the anger effect measures the area over
/// (`getAuraInArea(level, pos, 50)`).
pub const ANGER_RADIUS: i32 = 50;

/// How often the effect fires (`level.getGameTime() % 100 != 0` returns).
/// The port's effects driver is a running-tick counter, so the period is
/// the same 100 ticks at an arbitrary phase (breathless precedent).
pub const ANGER_TICKS: i64 = 100;

/// The least inflated-box reach the effect fires at (`dist < 10` returns).
pub const ANGER_MIN_DIST: i32 = 10;

/// The cap on the inflated-box reach (`Math.min(|aura| / 50000, 75)`).
pub const ANGER_MAX_DIST: i32 = 75;

/// How near a player must be for a mob to be set on them
/// (`level.getNearestPlayer(entity, 25)`).
pub const ANGER_PLAYER_RANGE: i32 = 25;

/// What one anger pass derives from a spot (`AngerEffect.calcValues`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anger {
    /// The amount the spot's block box is inflated by on every side (`dist`).
    pub dist: i32,
}

/// Whether an anger pass fires, and with what reach.
///
/// Upstream fires only at a *negative* spot whose radius-50 area aura is
/// not positive (`aura > 0` returns; an area of exactly 0 then refuses on
/// `dist`). `dist = min(|aura| / 50000, 75)` (Java integer division) must
/// reach 10. The magnitude is taken in i64 so `i32::MIN` cannot overflow
/// the way Java's `Math.abs(int)` would (breathless precedent).
#[must_use]
pub fn anger(spot: i32, area_aura: i32) -> Option<Anger> {
    if spot >= 0 || area_aura > 0 {
        return None;
    }
    let magnitude = i64::from(area_aura.unsigned_abs());
    let dist = (magnitude / 50_000).min(i64::from(ANGER_MAX_DIST));
    if dist < i64::from(ANGER_MIN_DIST) {
        return None;
    }
    Some(Anger { dist: dist as i32 })
}

/// Whether the anger pass is due on this tick (`gameTime % 100 == 0`).
#[must_use]
pub fn anger_due(tick: i64) -> bool {
    tick % ANGER_TICKS == 0
}

/// Whether a block id names a vanilla `NeutralMob` species.
///
/// Upstream tests `entity instanceof NeutralMob`; the pin exposes no
/// public class test, so the port matches the six vanilla species by id
/// (the oak generator's sapling-id precedent): the pin's persistent-anger
/// species (`Wolf`, `IronGolem`, `PolarBear`, `Enderman`,
/// `ZombifiedPiglin`, whose anger is `Extra::anger`) plus the `Bee`,
/// which keeps its own `NeutralMob` anger. Modded `NeutralMob`
/// subclasses are missed.
#[must_use]
pub fn is_neutral_mob(id: &str) -> bool {
    matches!(
        id,
        "minecraft:bee"
            | "minecraft:wolf"
            | "minecraft:iron_golem"
            | "minecraft:polar_bear"
            | "minecraft:enderman"
            | "minecraft:zombified_piglin"
    )
}

/// The index of the nearest player position within
/// [`ANGER_PLAYER_RANGE`] of the mob (`level.getNearestPlayer(entity, 25)`):
/// the smallest squared distance over all axes, first wins on a tie, and
/// exactly 25 blocks still counts. The glue filters the positions to the
/// mob's level; the pin's target write refuses a creative or spectator
/// player, as upstream's `asValidTarget` chain does.
#[must_use]
pub fn anger_target_player(mob_pos: [f64; 3], player_positions: &[[f64; 3]]) -> Option<usize> {
    let limit = f64::from(ANGER_PLAYER_RANGE) * f64::from(ANGER_PLAYER_RANGE);
    let mut best: Option<usize> = None;
    let mut best_d2 = f64::INFINITY;
    for (index, at) in player_positions.iter().enumerate() {
        let dx = at[0] - mob_pos[0];
        let dy = at[1] - mob_pos[1];
        let dz = at[2] - mob_pos[2];
        let d2 = dx * dx + dy * dy + dz * dz;
        if d2 <= limit && d2 < best_d2 {
            best = Some(index);
            best_d2 = d2;
        }
    }
    best
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: replenishing (`ReplenishingEffect`)
// ---------------------------------------------------------------------------

/// The radius the replenishing effect collects drainable block entities over
/// (`Helper.getBlockEntitiesInArea(level, pos, 25, …)`).
pub const REPLENISH_RADIUS: i32 = 25;

/// What one passive drain takes at most (`NaturalAuraContainer`'s
/// `drainAmount` for the ancient leaves' container).
pub const REPLENISH_PASSIVE: i32 = 500;

/// The ancient leaves container's stored (and maximum) aura
/// (`NaturalAuraContainer(TYPE_OVERWORLD, 2000, 500)`; the constructor also
/// starts the container full).
pub const ANCIENT_LEAVES_AURA: i32 = 2_000;

/// What one replenishing pass does (`ReplenishingEffect.update`'s single
/// deterministic pick in the port).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Replenish {
    /// The drainable block entity's position.
    pub pos: [i32; 3],
    /// How much aura moved out of its container into the spot.
    pub drained: i32,
    /// What the container holds after the drain.
    pub remaining: i32,
}

/// How much one passive drain moves (`NaturalAuraContainer.drainAuraPassively`
/// through `BasicAuraContainer.drainAura`): `min(500, -spot, stored)`, and
/// nothing at a non-negative spot or from an empty container. The debt
/// magnitude is taken in i64 so `i32::MIN` cannot overflow (anger precedent).
#[must_use]
pub fn replenish_drain(spot: i32, stored: i32) -> Option<i32> {
    if spot >= 0 || stored <= 0 {
        return None;
    }
    let drained = i64::from(REPLENISH_PASSIVE)
        .min(i64::from(spot.unsigned_abs()))
        .min(i64::from(stored));
    (drained > 0).then_some(drained as i32)
}

/// The one candidate a replenishing pass drains, and what it yields.
///
/// Upstream collects every `ISpotDrainable` block entity in the radius-25
/// sphere, makes `nextInt(6) + 1` uniformly random picks with replacement,
/// and stores each pick's passive drain back into the effect spot. The port
/// makes exactly one deterministic pick per effect second (upstream's minimum
/// count, the grass-die/plant-boost minimum-attempts precedent) on the
/// nearest drainable candidate (squared distance, then position order; the
/// moss generator's first-target precedent), skipping candidates that would
/// drain nothing. The Overworld-only type rule (`isAcceptableType` against
/// the container's `TYPE_OVERWORLD`) is the glue's level gate.
#[must_use]
pub fn replenish_pick(
    spot_pos: [i32; 3],
    spot_amount: i32,
    candidates: &[([i32; 3], i32)],
) -> Option<Replenish> {
    let limit = i64::from(REPLENISH_RADIUS) * i64::from(REPLENISH_RADIUS);
    let mut best: Option<(i64, [i32; 3], Replenish)> = None;
    for &(pos, stored) in candidates {
        let dx = i64::from(pos[0]) - i64::from(spot_pos[0]);
        let dy = i64::from(pos[1]) - i64::from(spot_pos[1]);
        let dz = i64::from(pos[2]) - i64::from(spot_pos[2]);
        let d2 = dx * dx + dy * dy + dz * dz;
        if d2 > limit {
            continue;
        }
        let Some(drained) = replenish_drain(spot_amount, stored) else {
            continue;
        };
        let pick = Replenish {
            pos,
            drained,
            remaining: stored - drained,
        };
        if best
            .as_ref()
            .is_none_or(|(best_d2, best_pos, _)| (d2, pos) < (*best_d2, *best_pos))
        {
            best = Some((d2, pos, pick));
        }
    }
    best.map(|(_, _, pick)| pick)
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: balance (`BalanceEffect`)
// ---------------------------------------------------------------------------

/// The least spot the balance effect fires at (`spot < 100000` returns).
pub const BALANCE_MIN_SPOT: i32 = 100_000;

/// How often the balance effect fires (`level.getGameTime() % 200 != 0`
/// returns). The port's effects driver is a running-tick counter, so the
/// period is the same 200 ticks at an arbitrary phase (recorded deviation).
pub const BALANCE_TICKS: i64 = 200;

/// The cap on the radius the effect sums positive spots over
/// (`Math.min(45, spot / 10000)`).
pub const BALANCE_SEARCH_CAP: i32 = 45;

/// The cap on the radius the effect looks for its lowest spot in
/// (`Math.min(80, positiveAura / 5000)`).
pub const BALANCE_RADIUS_CAP: i32 = 80;

/// Whether the balance effect fires on this tick (`gameTime % 200 == 0`).
#[must_use]
pub fn balance_due(tick: i64) -> bool {
    tick % BALANCE_TICKS == 0
}

/// The radius the effect sums positive spots over, or `None` below the floor
/// (`Math.min(45, spot / 10000)`; Java integer division).
#[must_use]
pub fn balance_search_radius(spot: i32) -> Option<i32> {
    (spot >= BALANCE_MIN_SPOT).then(|| (spot / 10_000).min(BALANCE_SEARCH_CAP))
}

/// The radius the effect looks for its lowest spot in
/// (`Math.min(80, positiveAura / 5000)`).
#[must_use]
pub fn balance_radius(positive_aura: i32) -> i32 {
    (positive_aura / 5_000).clamp(0, BALANCE_RADIUS_CAP)
}

/// How much aura one balance pass stores into the lowest spot (`spot / 50`,
/// Java integer division). The caller only asks at or above
/// [`BALANCE_MIN_SPOT`], where the amount is at least 2,000.
#[must_use]
pub fn balance_amount(spot: i32) -> i32 {
    spot / 50
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: spread (`SpreadEffect`)
// ---------------------------------------------------------------------------

/// The least spot magnitude the spread effect fires at (`|spot| < 500000` returns).
pub const SPREAD_MIN_SPOT: i32 = 500_000;

/// The radius whose aura deviation gates the effect (`getAuraInArea(pos, 25)`).
pub const SPREAD_AREA_RADIUS: i32 = 25;

/// The least radius-25 area deviation from [`DEFAULT_AURA`] that lets the
/// effect fire (`|area - DEFAULT_AURA| < 1000000` returns; equality passes).
pub const SPREAD_AREA_DEVIATION: i32 = 1_000_000;

/// How far out the six candidate offsets sit (`pos.relative(facing, 15)`).
pub const SPREAD_OFFSET: i32 = 15;

/// The radius searched for the recipient spot around the chosen offset
/// (`getLowestSpot`/`getHighestSpot(..., 14, ...)`).
pub const SPREAD_TARGET_RADIUS: i32 = 14;

/// How far spread aura may travel from its origin before a positive spot
/// fizzles out (`ModConfig.maxAuraSpreadRange`, default 150; this port has no
/// config surface, so the default is the value).
pub const SPREAD_RANGE: i32 = 150;

/// Defensive bound on one spread pass's installments. Upstream's
/// `while (toMove > 0)` loop has no progress guard; the port breaks on a
/// zero-move installment (see [`spread_installment`]), and this cap bounds the
/// loop even in a pathological tiny-move chain. Legitimate passes take six
/// installments plus at most one clamped remainder.
pub const SPREAD_MAX_INSTALLMENTS: usize = 1024;

/// One spread pass, planned from the effect spot's live value and its
/// radius-25 area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpreadPlan {
    /// True when the spot drains (a positive spot spreads outward); false
    /// when a negative spot is filled from its offsets.
    pub drain: bool,
    /// The total aura the pass moves: the intended 72% of the spot.
    pub to_move: i32,
    /// The per-installment amount (`toMove / 6`, Java integer division).
    pub per_side: i32,
}

/// The spread plan for one spot, or `None` when either floor refuses
/// (`SpreadEffect.update`'s opening condition; both comparisons refuse
/// strictly below, so equality passes).
///
/// `to_move` is the exact integer `ceil(|spot| * 72 / 100)` — the intended
/// total. Upstream computes `Mth.ceil(Math.abs(spot) * 0.72F)` in f32 and
/// then moves a fixed `perSide` per iteration without clamping the last one,
/// which for a 600,000 spot moves 504,000 (84%) instead of 432,000; the port
/// fixes that overshoot (recorded in `notes.md` under upstream defects).
#[must_use]
pub fn spread_gate(spot: i32, area: i32) -> Option<SpreadPlan> {
    let magnitude = i64::from(spot).abs();
    let deviation = (i64::from(area) - i64::from(DEFAULT_AURA)).abs();
    if magnitude < i64::from(SPREAD_MIN_SPOT) || deviation < i64::from(SPREAD_AREA_DEVIATION) {
        return None;
    }
    // ceil(|spot| * 72 / 100) in i64: |spot| <= 2^31, so this cannot overflow,
    // and the result (<= 1,547,895,373) always fits i32.
    let to_move = ((magnitude * 72) + 99) / 100;
    let to_move = i32::try_from(to_move).unwrap_or(i32::MAX);
    Some(SpreadPlan {
        drain: spot > 0,
        to_move,
        per_side: to_move / 6,
    })
}

/// One installment of a spread pass: `per_side`, clamped to what remains. A
/// zero `per_side` (or nothing remaining) answers 0, and the caller must stop
/// there — upstream's unguarded loop would spin forever on a 0-move.
#[must_use]
pub fn spread_installment(per_side: i32, remaining: i32) -> i32 {
    per_side.clamp(0, remaining.max(0))
}

/// The six candidate offsets of a spread pass, in vanilla `Direction.values()`
/// order (DOWN, UP, NORTH, SOUTH, WEST, EAST) — the order upstream's strict
/// comparisons break ties by.
#[must_use]
pub fn spread_offsets(pos: [i32; 3]) -> [[i32; 3]; 6] {
    let [x, y, z] = pos;
    [
        [x, y - SPREAD_OFFSET, z],
        [x, y + SPREAD_OFFSET, z],
        [x, y, z - SPREAD_OFFSET],
        [x, y, z + SPREAD_OFFSET],
        [x - SPREAD_OFFSET, y, z],
        [x + SPREAD_OFFSET, y, z],
    ]
}

/// The index of the chosen offset: the emptiest area when draining, the
/// fullest when filling, strict comparisons so the first extreme wins.
/// `None` entries are ineligible offsets (unloaded chunk or outside the
/// build height); all-`None` answers `None` and the pass stops.
#[must_use]
pub fn spread_choice(amounts: &[Option<i32>], drain: bool) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (index, amount) in amounts.iter().enumerate() {
        let Some(amount) = amount else { continue };
        let better = match best {
            None => true,
            Some(current) => {
                let current_amount =
                    amounts[current].unwrap_or(if drain { i32::MAX } else { i32::MIN });
                if drain {
                    *amount < current_amount
                } else {
                    *amount > current_amount
                }
            }
        };
        if better {
            best = Some(index);
        }
    }
    best
}

/// The origin a spread recipient inherits: the source spot's own origin when
/// it has one, otherwise the source position itself
/// (`bestSpot.originalSpreadPos = actualSpot.originalSpreadPos`, then `= pos`
/// when still null).
#[must_use]
pub fn spread_origin_for(source_origin: Option<[i32; 3]>, source_pos: [i32; 3]) -> [i32; 3] {
    source_origin.unwrap_or(source_pos)
}

/// Whether a spot fizzles out now (`AuraChunk.update`): positive, carrying a
/// spread origin, and not strictly closer than [`SPREAD_RANGE`] to it
/// (`closerThan` is `distSqr < range * range`, so exactly 150 fizzles). The
/// caller drains the spot's whole value, as upstream does.
#[must_use]
pub fn spread_fizzles(pos: [i32; 3], amount: i32, origin: Option<[i32; 3]>) -> bool {
    amount > 0
        && origin.is_some_and(|origin| {
            delta_squared(origin, pos) >= i64::from(SPREAD_RANGE) * i64::from(SPREAD_RANGE)
        })
}

/// Packs a block position as vanilla `BlockPos.asLong` does: 26-bit x, 26-bit
/// z, 12-bit y, the storage form of both the spot position and its spread
/// origin upstream.
#[must_use]
pub fn pos_as_long(pos: [i32; 3]) -> i64 {
    ((i64::from(pos[0]) & 0x3FF_FFFF) << 38)
        | ((i64::from(pos[2]) & 0x3FF_FFFF) << 12)
        | (i64::from(pos[1]) & 0xFFF)
}

/// Unpacks a vanilla `BlockPos.asLong` value (`BlockPos.of`): the fields are
/// sign-extended from their packed widths.
#[must_use]
pub fn pos_of_long(packed: i64) -> [i32; 3] {
    let x = (packed >> 38) as i32;
    let z = ((packed << 26) >> 38) as i32;
    let y = ((packed << 52) >> 52) as i32;
    [x, y, z]
}

// ---------------------------------------------------------------------------
// The moss generator (`BlockEntityMossGenerator`) and the generator cap
// ---------------------------------------------------------------------------

/// How much aura one moss conversion generates (`var toAdd = 5000`).
pub const MOSS_GENERATOR_AURA: i32 = 5_000;

/// The half-width of the cube the moss generator scans (`var range = 2`).
pub const MOSS_GENERATOR_RANGE: i32 = 2;

/// How often the moss generator ticks (`level.getGameTime() % 20 != 0` returns).
pub const MOSS_GENERATOR_TICKS: i64 = 20;

/// Whether a gated generator may generate now
/// (`BlockEntityImpl.canGenerateRightNow`): a limit remover below the generator
/// bypasses the cap; otherwise the radius-35 area plus `to_add` must stay at or
/// below twice [`DEFAULT_AURA`] (allow-on-equal). The addition saturates at the
/// port's `i32` widths.
#[must_use]
pub fn can_generate(area: i32, to_add: i32, limit_remover_below: bool) -> bool {
    limit_remover_below || area.saturating_add(to_add) <= 2 * DEFAULT_AURA
}

/// What stripping the moss from one block leaves behind: the inverse of
/// `NaturesAuraAPI.BOTANIST_PICKAXE_CONVERSIONS` as `ModRecipes.init` fills it at
/// tag 41.10 (plain default state -> mossy default state). The botanist's pickaxe
/// walks the map forwards; the moss generator walks it backwards, so every mossy
/// variant names its clean block here. Matching is by block id and the write is
/// the clean block's default state, as upstream's defaults are.
#[must_use]
pub fn moss_conversion(block: &str) -> Option<&'static str> {
    match block {
        "minecraft:mossy_cobblestone" => Some("minecraft:cobblestone"),
        "minecraft:mossy_stone_bricks" => Some("minecraft:stone_bricks"),
        "minecraft:mossy_cobblestone_wall" => Some("minecraft:cobblestone_wall"),
        "minecraft:mossy_stone_brick_wall" => Some("minecraft:stone_brick_wall"),
        _ => None,
    }
}

/// Every convertible block in the range-[`MOSS_GENERATOR_RANGE`] cube around
/// `center`, in upstream's scan order (x outer, then y, then z), each with the
/// clean block it converts to. Upstream picks one at random; the caller takes
/// the first, so repeated ticks strip the cube in a fixed order and the end
/// state is the same (recorded deviation). Upstream also skips positions in
/// `recentlyConvertedMossStones`, which only the botanist's pickaxe (or a
/// chisel) populates; this port carries neither, so that list is always empty.
#[must_use]
pub fn moss_targets(
    center: [i32; 3],
    mut block_at: impl FnMut([i32; 3]) -> String,
) -> Vec<([i32; 3], &'static str)> {
    let mut targets = Vec::new();
    for x in -MOSS_GENERATOR_RANGE..=MOSS_GENERATOR_RANGE {
        for y in -MOSS_GENERATOR_RANGE..=MOSS_GENERATOR_RANGE {
            for z in -MOSS_GENERATOR_RANGE..=MOSS_GENERATOR_RANGE {
                let pos = [center[0] + x, center[1] + y, center[2] + z];
                if let Some(clean) = moss_conversion(&block_at(pos)) {
                    targets.push((pos, clean));
                }
            }
        }
    }
    targets
}

// ---------------------------------------------------------------------------
// The flower generator (`BlockEntityFlowerGenerator`)
// ---------------------------------------------------------------------------

/// How much aura a fresh flower generates before diminishing
/// (`var addAmount = 25000`).
pub const FLOWER_GENERATOR_AURA: i32 = 25_000;

/// The half-width in x and z the flower generator scans (`var range = 3`).
pub const FLOWER_GENERATOR_RANGE: i32 = 3;

/// The half-width in y the flower generator scans (its y loop is `-1..=1`).
pub const FLOWER_GENERATOR_Y_RANGE: i32 = 1;

/// How often the flower generator ticks (`level.getGameTime() % 10 == 0`).
pub const FLOWER_GENERATOR_TICKS: i64 = 10;

/// How much each recent consumption of the same flower diminishes the next
/// generation (`curr * 100`).
pub const FLOWER_DIMINISH_PER_RECENT: i32 = 100;

/// How much the chosen flower's recent-consumption entry grows per consumption
/// (`curr.add(5)`).
pub const FLOWER_RECENT_STEP: i32 = 5;

/// The block tag whose members a flower generator consumes
/// (`BlockTags.SMALL_FLOWERS`).
pub const SMALL_FLOWERS_TAG: &str = "minecraft:small_flowers";

/// The aura one flower generates given how recently the same flower was
/// consumed: `max(0, 25000 - curr * 100)` (`BlockEntityFlowerGenerator.tick`).
/// Computed in `i64` so a hand-edited save cannot overflow; a `curr` of 250 or
/// more gives 0, and upstream's counter only ever grows from there.
#[must_use]
pub fn flower_diminished(consumed_recently: i32) -> i32 {
    let to_add = i64::from(FLOWER_GENERATOR_AURA)
        - i64::from(consumed_recently) * i64::from(FLOWER_DIMINISH_PER_RECENT);
    to_add.clamp(0, i64::from(i32::MAX)) as i32
}

/// Per-flower recent-consumption counters (`consumedRecently`): how much each
/// flower's freshly generated aura is diminished by.
///
/// Upstream keys the map by full `BlockState` while ticking, but saves it by
/// block id and restores it as the block's default state; the port keys by
/// block id throughout (vanilla small flowers are single-state — recorded
/// deviation). An entry at 0 stays in the map, as upstream's decay leaves it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FlowerConsumed {
    entries: BTreeMap<String, i32>,
}

impl FlowerConsumed {
    /// No flower consumed yet: every flower generates its full amount.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A store restored from saved `(block, amount)` pairs, as `readNBT`
    /// rebuilds it; a repeated block keeps its last amount.
    #[must_use]
    pub fn from_entries(entries: impl IntoIterator<Item = (String, i32)>) -> Self {
        Self {
            entries: entries.into_iter().collect(),
        }
    }

    /// How recently `block` was consumed (`computeIfAbsent` reads 0 for a new
    /// flower).
    #[must_use]
    pub fn amount_of(&self, block: &str) -> i32 {
        self.entries.get(block).copied().unwrap_or(0)
    }

    /// Every entry, in block order, for saving (`writeNBT`'s list).
    pub fn entries(&self) -> impl Iterator<Item = (&str, i32)> + '_ {
        self.entries
            .iter()
            .map(|(block, amount)| (block.as_str(), *amount))
    }

    /// Consumes one `block`, answering the aura it generates *before* the
    /// bookkeeping: the diminished amount for its current counter. Then, as
    /// upstream's tick does after the generation gate, every other entry
    /// decrements by 1 when positive and the chosen entry gains
    /// [`FLOWER_RECENT_STEP`] — even when the amount is 0.
    pub fn consume(&mut self, block: &str) -> i32 {
        let to_add = flower_diminished(self.amount_of(block));
        self.entries.entry(block.to_owned()).or_insert(0);
        for (other, amount) in &mut self.entries {
            if other.as_str() != block && *amount > 0 {
                *amount -= 1;
            }
        }
        if let Some(curr) = self.entries.get_mut(block) {
            *curr = curr.saturating_add(FLOWER_RECENT_STEP);
        }
        to_add
    }
}

/// Every small flower in the range-[`FLOWER_GENERATOR_RANGE`] by
/// ±[`FLOWER_GENERATOR_Y_RANGE`] box around `center`, in upstream's scan
/// order (x outer, then y, then z), each with its block id. `probe` answers a
/// block's id and whether it is in [`SMALL_FLOWERS_TAG`] (the glue asks the
/// installed game's merged tag, so `false` for a tag not loaded yet is inert,
/// as the leaf branch treats it). Upstream picks one at random; the caller
/// takes the first, so repeated ticks consume the box in a fixed order and
/// the end state is the same (recorded deviation, the moss precedent).
#[must_use]
pub fn flower_targets(
    center: [i32; 3],
    mut probe: impl FnMut([i32; 3]) -> (String, bool),
) -> Vec<([i32; 3], String)> {
    let mut targets = Vec::new();
    for x in -FLOWER_GENERATOR_RANGE..=FLOWER_GENERATOR_RANGE {
        for y in -FLOWER_GENERATOR_Y_RANGE..=FLOWER_GENERATOR_Y_RANGE {
            for z in -FLOWER_GENERATOR_RANGE..=FLOWER_GENERATOR_RANGE {
                let pos = [center[0] + x, center[1] + y, center[2] + z];
                let (block, in_small_flowers) = probe(pos);
                if in_small_flowers {
                    targets.push((pos, block));
                }
            }
        }
    }
    targets
}

// ---------------------------------------------------------------------------
// The oak generator (`BlockEntityOakGenerator` / `BlockOakGenerator`)
// ---------------------------------------------------------------------------

/// How much aura one scheduled big tree generates (`var toAdd = 100000`).
pub const OAK_GENERATOR_AURA: i32 = 100_000;

/// The radius (blocks) within which a growing sapling looks for an oak
/// generator (`Helper.getBlockEntitiesInArea(level, pos, 10, …)`).
pub const OAK_GENERATOR_RADIUS: i32 = 10;

/// The block tag a scheduled position must hold before its tree generates
/// (`BlockTags.LOGS` in the oak generator's tick).
pub const LOGS_TAG: &str = "minecraft:logs";

/// The plain feature a fancy oak growth is downgraded to, and the only
/// growths the oak generator schedules (`BlockOakGenerator.getReplacement`
/// at tag 41.10). Any other feature — plain oak included — is left alone:
/// no schedule, no replacement. At this pin a sapling only ever draws
/// `fancy_oak` and `fancy_oak_bees_005` of these (the oak grower's trees
/// and flower-trees lists); the rest are worldgen features upstream maps
/// the same way, kept so the rule is upstream's whole table.
#[must_use]
pub fn oak_replacement(feature: &str) -> Option<&'static str> {
    match feature {
        "minecraft:fancy_oak" | "minecraft:fancy_oak_bees" => Some("minecraft:oak"),
        "minecraft:fancy_oak_bees_002" => Some("minecraft:oak_bees_002"),
        "minecraft:fancy_oak_bees_0002" => Some("minecraft:oak_bees_0002"),
        "minecraft:fancy_oak_bees_005" => Some("minecraft:oak_bees_005"),
        _ => None,
    }
}

/// Whether `block` is a vanilla sapling block (`instanceof SaplingBlock`
/// in upstream's grow handler). The pin exposes no block-class test inside
/// the grow hook, so this matches the vanilla sapling ids; a modded
/// `SaplingBlock` subclass outside the set is missed, which cannot matter
/// for a fancy-oak feature (only the oak grower draws one).
#[must_use]
pub fn is_sapling_block(block: &str) -> bool {
    matches!(
        block,
        "minecraft:oak_sapling"
            | "minecraft:spruce_sapling"
            | "minecraft:birch_sapling"
            | "minecraft:jungle_sapling"
            | "minecraft:acacia_sapling"
            | "minecraft:dark_oak_sapling"
            | "minecraft:cherry_sapling"
            | "minecraft:pale_oak_sapling"
            | "minecraft:mangrove_propagule"
            | "minecraft:azalea"
            | "minecraft:flowering_azalea"
    )
}

/// The first oak generator within the [`OAK_GENERATOR_RADIUS`] sphere
/// around `center` (a growing sapling's position), scanning x outer, then
/// y, then z and keeping positions whose squared distance is at most the
/// radius squared — upstream's `getBlockEntitiesInArea` test, whose
/// iteration order over a chunk's block-entity set is unspecified, so the
/// deterministic scan order is a recorded deviation with the same end
/// state. `probe` answers the block id at a position.
#[must_use]
pub fn oak_generator_search(
    center: [i32; 3],
    mut probe: impl FnMut([i32; 3]) -> String,
) -> Option<[i32; 3]> {
    let radius_sq = i64::from(OAK_GENERATOR_RADIUS) * i64::from(OAK_GENERATOR_RADIUS);
    for x in -OAK_GENERATOR_RADIUS..=OAK_GENERATOR_RADIUS {
        for y in -OAK_GENERATOR_RADIUS..=OAK_GENERATOR_RADIUS {
            for z in -OAK_GENERATOR_RADIUS..=OAK_GENERATOR_RADIUS {
                let dist_sq = i64::from(x) * i64::from(x)
                    + i64::from(y) * i64::from(y)
                    + i64::from(z) * i64::from(z);
                if dist_sq > radius_sq {
                    continue;
                }
                let pos = [center[0] + x, center[1] + y, center[2] + z];
                if probe(pos) == "naturesaura:oak_generator" {
                    return Some(pos);
                }
            }
        }
    }
    None
}

/// The scheduled big trees (`scheduledBigTrees`): positions a downgraded
/// fancy-oak growth queued on one generator, drained FIFO by its tick
/// (`Queue.remove()` takes the head). Upstream keeps one queue per block
/// entity and never saves it; the glue holds these in a volatile static
/// (the grow hook has no block-entity write), lost on restart exactly as
/// upstream's is, but surviving a chunk unload upstream would lose —
/// recorded deviation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OakQueue {
    entries: std::collections::VecDeque<([i32; 3], [i32; 3])>,
}

impl OakQueue {
    /// No tree scheduled anywhere.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues `target` (the growing sapling's position) on `generator`.
    pub fn push(&mut self, generator: [i32; 3], target: [i32; 3]) {
        self.entries.push_back((generator, target));
    }

    /// Removes and answers every tree queued on `generator`, head first;
    /// other generators' trees stay queued in their order.
    #[must_use]
    pub fn take_for(&mut self, generator: [i32; 3]) -> Vec<[i32; 3]> {
        let mut taken = Vec::new();
        let mut kept = std::collections::VecDeque::new();
        for (queued_on, target) in self.entries.drain(..) {
            if queued_on == generator {
                taken.push(target);
            } else {
                kept.push_back((queued_on, target));
            }
        }
        self.entries = kept;
        taken
    }
}

// ---------------------------------------------------------------------------
// Drain-spot passive effect: cache recharge (`CacheRechargeEffect`)
// ---------------------------------------------------------------------------

/// The radius the cache-recharge effect reads its area aura and spot count over
/// (`IAuraChunk.getAuraAndSpotAmountInArea(level, pos, 20)`).
pub const CACHE_RECHARGE_RADIUS: i32 = 20;

/// The least spot the cache-recharge effect fires at (`spot < 100000` returns).
pub const CACHE_RECHARGE_MIN_SPOT: i32 = 100_000;

/// The least radius-20 area aura it fires at (`aura < 1500000` returns).
pub const CACHE_RECHARGE_MIN_AREA: i32 = 1_500_000;

/// The reach cap (`Mth.clamp(aura / 3500, 3, 15)`; at the area floor the quotient
/// is already 428, so the cap is the reach whenever the gate passes).
pub const CACHE_RECHARGE_MAX_DIST: i32 = 15;

/// The aura cache's capacity (`ItemAuraContainer(s, null, 400000)` for
/// `ModItems.AURA_CACHE`, `ModRegistry.java:385`).
pub const AURA_CACHE_MAX_AURA: i32 = 400_000;

/// What one cache-recharge pass computes (`CacheRechargeEffect.calcValues`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheRecharge {
    /// The inflated box's reach on every side (`dist`).
    pub dist: i32,
    /// What each player in the box is offered per pass (`amount`).
    pub amount: i32,
}

/// The gate and the per-player amount (`calcValues`): a spot of at least
/// [`CACHE_RECHARGE_MIN_SPOT`] whose radius-20 area reaches
/// [`CACHE_RECHARGE_MIN_AREA`] fires; `dist = clamp(area / 3500, 3, 15)` (Java int
/// division) and `amount = ceil(area / 250 / spotCount)`. The port computes the
/// amount in exact integer arithmetic where upstream divides in float
/// (`aura / 250F / spotCount`, then `Mth.ceil`): at every area the gate admits in a
/// real game (a few million) the float quotient is exact to the integer, so the
/// amounts agree — the spread slice's exact-total precedent. A zero spot count
/// refuses defensively (in upstream the effect spot itself is in its own radius,
/// so a firing pass always counts at least one).
#[must_use]
pub fn cache_recharge(spot: i32, area_aura: i32, spot_count: i32) -> Option<CacheRecharge> {
    if spot < CACHE_RECHARGE_MIN_SPOT || area_aura < CACHE_RECHARGE_MIN_AREA || spot_count <= 0 {
        return None;
    }
    let dist = (i64::from(area_aura) / 3_500).clamp(3, i64::from(CACHE_RECHARGE_MAX_DIST));
    let divisor = 250_i64 * i64::from(spot_count);
    let amount = (i64::from(area_aura) + divisor - 1) / divisor;
    Some(CacheRecharge {
        dist: dist as i32,
        amount: amount as i32,
    })
}

/// The container one player's insert goes into, and what it holds
/// (`Helper.getEquippedItem`'s first inventory slot carrying an aura container;
/// the Curios-first branch has no surface at the pin, recorded in `notes.md`).
/// `slots` are `(slot, is_container, stored)` lowest first, as
/// `player_inventory_slots` answers them; the first container wins, full or not
/// ([`cache_store`] is what refuses a full one).
#[must_use]
pub fn cache_pick(slots: &[(u32, bool, i32)]) -> Option<(u32, i32)> {
    slots
        .iter()
        .find(|(_, is_container, _)| *is_container)
        .map(|(slot, _, stored)| (*slot, *stored))
}

/// What a container holds after one insert (`ItemAuraContainer.storeAura`):
/// `min(amount, max - stored)` more, answered as the new stored amount, or
/// `None` when nothing fits — upstream's simulate insert answers false then
/// (`storeAura(.., true) > 0` is the gate), so the spot is not drained.
#[must_use]
pub fn cache_store(stored: i32, amount: i32) -> Option<i32> {
    let actual = i64::from(amount).min(i64::from(AURA_CACHE_MAX_AURA) - i64::from(stored));
    (actual > 0).then_some(stored + actual as i32)
}

// ---------------------------------------------------------------------------
// The aura cache's shift-recharge (`ItemAuraCache.inventoryTick`)
// ---------------------------------------------------------------------------

/// What one repair costs the cache (`Helper.rechargeAuraItem(stack, container, 300)`:
/// the drain amount both recharge providers pass).
pub const CACHE_RECHARGE_COST: i32 = 300;

/// A rechargeable stack the cache's scan meets: its inventory slot, its stored
/// damage and whether its capability needs the selected slot
/// (`ModRegistry.registerCapabilities`: armour is
/// `Helper.makeRechargeProvider(false)`, tools `makeRechargeProvider(true)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RechargeTarget {
    /// The slot number `player_inventory_slots` uses.
    pub slot: u32,
    /// The stack's stored damage (`ItemStack.getDamageValue`).
    pub damage: u32,
    /// Whether the capability answers only in the selected slot.
    pub needs_selected: bool,
}

/// What one repair moves: the cache's stored aura and the target's damage after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheRepair {
    /// The cache's `aura_amount` after paying [`CACHE_RECHARGE_COST`].
    pub stored_after: i32,
    /// The target's damage, one less.
    pub damage_after: u32,
}

/// The recharge capability for one item id (`ModRegistry.registerCapabilities`:
/// the mod's armour answers [`Some(false)`], its tools [`Some(true)`], every
/// other item [`None`]). Only carried items can exist in a game built with this
/// package; this slice carries `infused_iron_pickaxe` (the armour and the other
/// tools are not carried yet, and a later carry adds its row here).
#[must_use]
pub fn recharge_rule(item_id: &str) -> Option<bool> {
    match item_id {
        "naturesaura:infused_iron_pickaxe" => Some(true),
        _ => None,
    }
}

/// One target's answer (`Helper.makeRechargeProvider` then
/// `Helper.rechargeAuraItem`): the provider answers for a target that needs no
/// selection or whose slot is the selected one, and the repair needs stored
/// damage and the whole [`CACHE_RECHARGE_COST`] in the cache
/// (`drainAura(300, true) >= 300`).
#[must_use]
pub fn cache_repair(
    stored: i32,
    target: RechargeTarget,
    selected_slot: Option<usize>,
) -> Option<CacheRepair> {
    if stored < CACHE_RECHARGE_COST || target.damage == 0 {
        return None;
    }
    if target.needs_selected && selected_slot != Some(target.slot as usize) {
        return None;
    }
    Some(CacheRepair {
        stored_after: stored - CACHE_RECHARGE_COST,
        damage_after: target.damage - 1,
    })
}

/// The first target in slot order that answers: upstream's loop breaks after
/// one successful recharge, so at most one item is repaired per cache tick.
#[must_use]
pub fn cache_repair_pick(
    stored: i32,
    targets: &[RechargeTarget],
    selected_slot: Option<usize>,
) -> Option<(RechargeTarget, CacheRepair)> {
    targets.iter().find_map(|target| {
        cache_repair(stored, *target, selected_slot).map(|repair| (*target, repair))
    })
}

// ---------------------------------------------------------------------------
// Block behaviour: the gold powder wire (`BlockGoldPowder`)
// ---------------------------------------------------------------------------

/// The wire block this port carries (`ModBlocks.GOLD_POWDER`).
pub const GOLD_POWDER: &str = "naturesaura:gold_powder";

/// The four horizontal connection properties, in the order the declaration
/// and the harness name them (`BlockGoldPowder.NORTH`, `EAST`, `SOUTH`,
/// `WEST`, each a `RedstoneSide`).
pub const GOLD_POWDER_SIDES: [&str; 4] = ["north", "east", "south", "west"];

/// No connection (`RedstoneSide.NONE`).
pub const GOLD_POWDER_NONE: &str = "none";
/// A flat connection along the ground (`RedstoneSide.SIDE`).
pub const GOLD_POWDER_SIDE: &str = "side";
/// A connection that turns up into a wire standing above a solid neighbour
/// (`RedstoneSide.UP`).
pub const GOLD_POWDER_UP: &str = "up";

/// Whether `block` is this wire: `BlockGoldPowder.canConnectTo` is
/// `blockState.getBlock() == this`, so the wire connects to itself only -
/// never to a lever, a lamp or vanilla redstone.
#[must_use]
pub fn gold_powder_connects(block: &str) -> bool {
    block == GOLD_POWDER
}

/// The facts `BlockGoldPowder.getSide` reads around one direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoldPowderNeighbour<'a> {
    /// The block at `pos.relative(face)`.
    pub block: &'a str,
    /// The block above that neighbour.
    pub above: &'a str,
    /// The block below that neighbour.
    pub below: &'a str,
    /// Whether the neighbour's collision shape is the full cube
    /// (`BlockState.isCollisionShapeFullBlock`).
    pub full_collision: bool,
    /// Whether the neighbour's top face is sturdy
    /// (`BlockState.isFaceSturdy(…, Direction.UP)`).
    pub top_sturdy: bool,
}

/// `BlockGoldPowder.getSide`: the connection value one direction takes.
///
/// `above_full` is whether the cell above the wire is a full collision cube.
/// The rule is vanilla redstone wire's with one difference: a neighbour is
/// connectable only when it is this wire. A wire standing above a sturdy
/// neighbour is reached with `up` (or `side` over a non-full one); otherwise a
/// side is drawn only while the neighbour - or the block under it - is
/// connectable.
#[must_use]
pub fn gold_powder_side(above_full: bool, neighbour: &GoldPowderNeighbour<'_>) -> &'static str {
    if !above_full {
        let supports = neighbour.top_sturdy || neighbour.block == "minecraft:hopper";
        if supports && gold_powder_connects(neighbour.above) {
            return if neighbour.full_collision {
                GOLD_POWDER_UP
            } else {
                GOLD_POWDER_SIDE
            };
        }
    }
    if !gold_powder_connects(neighbour.block)
        && (neighbour.full_collision || !gold_powder_connects(neighbour.below))
    {
        GOLD_POWDER_NONE
    } else {
        GOLD_POWDER_SIDE
    }
}

/// Whether collision `boxes` are exactly the full cube
/// (`BlockState.isCollisionShapeFullBlock` under an empty context). The
/// collision shape is answered in the block's own coordinates, so the cube is
/// the unit box, not the world cell.
#[must_use]
pub fn collision_is_full_cube(boxes: &[[f64; 6]]) -> bool {
    boxes.len() == 1 && boxes[0] == [0.0, 0.0, 0.0, 1.0, 1.0, 1.0]
}

/// `BlockGoldPowder.canSurvive`: the block below has a sturdy top face, or is
/// a hopper (whose top face is not sturdy but holds redstone).
#[must_use]
pub fn gold_powder_survives(floor: &str, floor_top_sturdy: bool) -> bool {
    floor_top_sturdy || floor == "minecraft:hopper"
}

/// A Java RGB colour as the opaque ARGB the SDK's tint sources take: a block
/// colour carries no transparency.
#[must_use]
pub const fn opaque_rgb(rgb: u32) -> u32 {
    0xFF00_0000 | (rgb & 0x00FF_FFFF)
}

// ---------------------------------------------------------------------------
// The aura bottle's fill (`ItemAuraBottle.create`)
// ---------------------------------------------------------------------------

/// The vacuum bottle (`ModItems.VACUUM_BOTTLE`): what a bottle becomes in a
/// heavily drained area. A plain item with no behaviour of its own.
pub const VACUUM_BOTTLE_ITEM: &str = "naturesaura:vacuum_bottle";

/// The bottle two the rebottling (`ModItems.BOTTLE_TWO_THE_REBOTTLING`): the
/// item whose right-click-in-air fills a bottle from the area.
pub const REBOTTLING_BOTTLE_ITEM: &str = "naturesaura:bottle_two_the_rebottling";

/// The radius `ItemAuraBottle.create` reads the area aura at
/// (`IAuraChunk.getAuraInArea(level, pos, 30)`).
pub const AURA_BOTTLE_RADIUS: i32 = 30;

/// How much aura one filled bottle drains from the fullest spot in that radius
/// (`IAuraChunk.getAuraChunk(level, spot).drainAura(spot, 20000)`).
pub const AURA_BOTTLE_DRAIN: i32 = 20_000;

/// What one attempt at filling a bottle gives (`ItemAuraBottle.create`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BottleFill {
    /// The area is at most -100,000: a vacuum bottle.
    Vacuum,
    /// The area is at least 100,000: a typed aura bottle, draining
    /// [`AURA_BOTTLE_DRAIN`] from the fullest spot.
    Aura,
    /// Between the two thresholds: nothing.
    Empty,
}

/// `ItemAuraBottle.create`'s area decision: `aura <= -100000` gives a vacuum
/// bottle, `aura >= 100000` a typed aura bottle, and nothing in between.
#[must_use]
pub fn aura_bottle_fill(area: i32) -> BottleFill {
    if area <= -100_000 {
        BottleFill::Vacuum
    } else if area >= 100_000 {
        BottleFill::Aura
    } else {
        BottleFill::Empty
    }
}

/// `IAuraType.forLevel`: the registered type present in the level with the
/// highest priority. `TYPE_OTHER` is `Integer.MIN_VALUE`, so it answers only
/// when no dimension type matches. The pin's dimension ids are matched.
#[must_use]
pub fn aura_type_for_dimension(dimension: &str) -> &'static str {
    match dimension {
        "minecraft:overworld" => "naturesaura:overworld",
        "minecraft:the_nether" => "naturesaura:nether",
        "minecraft:the_end" => "naturesaura:end",
        _ => "naturesaura:other",
    }
}

/// `BlockGoldPowder.getBlockColor`'s colour as the ARGB a tint layer takes:
/// the Java returns `0xf4cb42` for every state and tint index (its lambda
/// ignores its arguments).
#[must_use]
pub const fn gold_powder_tint() -> u32 {
    opaque_rgb(0xF4CB42)
}

/// `ItemAuraBottle.getItemColor`'s colour for one `IAuraType` id: the
/// `BasicAuraType` RGB registered in `NaturesAuraAPI.AURA_TYPES` as the opaque
/// ARGB the SDK's tint sources answer. An absent, empty or unknown type reads
/// as `TYPE_OTHER`, as `ItemAuraBottle.getType` falls back.
#[must_use]
pub fn aura_bottle_tint(aura_type: &str) -> u32 {
    match aura_type {
        "naturesaura:overworld" => opaque_rgb(0x89CC37),
        "naturesaura:nether" => opaque_rgb(0x871C0C),
        "naturesaura:end" => opaque_rgb(0x302624),
        _ => opaque_rgb(0x2FA8A0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOOM: [i32; 3] = [206, 200, -6];
    const ALTAR: [i32; 3] = [200, 200, 0];

    #[test]
    fn a_bloom_adds_exactly_its_aura_to_the_area() {
        let mut chunk = ChunkAura::new();
        assert_eq!(chunk.sum_in(ALTAR, ALTAR_RADIUS), 0);
        assert_eq!(
            chunk.store(BLOOM, BLOOM_GENERATED_AURA, true),
            BLOOM_GENERATED_AURA
        );
        assert_eq!(chunk.amount_at(BLOOM), BLOOM_GENERATED_AURA);
        assert_eq!(
            DEFAULT_AURA + chunk.sum_in(ALTAR, ALTAR_RADIUS),
            DEFAULT_AURA + BLOOM_GENERATED_AURA
        );
        assert_eq!(chunk.count_in(ALTAR, ALTAR_RADIUS), 1);
    }

    #[test]
    fn a_store_that_reaches_zero_from_below_stops_there() {
        let mut chunk = ChunkAura::from_spots([([1, 2, 3], -100)]);
        assert_eq!(chunk.store([1, 2, 3], 300, true), 100);
        assert_eq!(chunk.amount_at([1, 2, 3]), 0, "the spot is gone at 0");
        assert_eq!(chunk.spots().count(), 0, "the spot is gone at 0");
    }

    #[test]
    fn a_store_without_aiming_for_zero_pays_the_whole_debt() {
        let mut chunk = ChunkAura::from_spots([([1, 2, 3], -100)]);
        assert_eq!(chunk.store([1, 2, 3], 300, false), 300);
        assert_eq!(chunk.amount_at([1, 2, 3]), 200);
    }

    #[test]
    fn a_drain_that_would_cross_zero_stops_there_when_asked() {
        let mut chunk = ChunkAura::from_spots([([4, 5, 6], 250)]);
        assert_eq!(chunk.drain([4, 5, 6], 300, true), 250);
        assert_eq!(chunk.amount_at([4, 5, 6]), 0);
    }

    #[test]
    fn the_altars_drain_without_aiming_leaves_a_debt() {
        let mut chunk = ChunkAura::new();
        assert_eq!(chunk.drain([4, 5, 6], 300, false), 300);
        assert_eq!(chunk.amount_at([4, 5, 6]), -300);
        assert_eq!(
            DEFAULT_AURA + chunk.sum_in([4, 5, 6], 0),
            DEFAULT_AURA - 300,
            "a drained chunk reads below the base aura"
        );
    }

    #[test]
    fn the_emptiest_spot_is_answered_only_when_it_is_in_debt() {
        let chunk = ChunkAura::from_spots([([1, 0, 0], 500), ([2, 0, 0], -40), ([3, 0, 0], -900)]);
        assert_eq!(
            chunk.lowest_in([0, 0, 0], GENERATE_RADIUS),
            Some(([3, 0, 0], -900))
        );
        let paid = ChunkAura::from_spots([([1, 0, 0], 500)]);
        assert_eq!(paid.lowest_in([0, 0, 0], GENERATE_RADIUS), None);
    }

    #[test]
    fn the_fullest_spot_is_answered_only_when_it_holds_aura() {
        let chunk = ChunkAura::from_spots([([1, 0, 0], 500), ([2, 0, 0], 900)]);
        assert_eq!(
            chunk.highest_in([0, 0, 0], ALTAR_RADIUS),
            Some(([2, 0, 0], 900))
        );
        let debt = ChunkAura::from_spots([([1, 0, 0], -500)]);
        assert_eq!(debt.highest_in([0, 0, 0], ALTAR_RADIUS), None);
    }

    #[test]
    fn spots_outside_the_radius_are_ignored() {
        let chunk = ChunkAura::from_spots([([0, 0, 0], 100), ([0, 21, 0], 900)]);
        assert_eq!(chunk.sum_in([0, 0, 0], ALTAR_RADIUS), 100);
        assert_eq!(chunk.count_in([0, 0, 0], ALTAR_RADIUS), 1);
    }

    #[test]
    fn only_the_catalyst_free_altar_recipes_are_known() {
        assert_eq!(
            altar_recipe(AltarInput::item("minecraft:iron_ingot"), [None; 4]),
            Some(0)
        );
        assert_eq!(
            altar_recipe(AltarInput::item("minecraft:stone"), [None; 4]),
            Some(1)
        );
        assert_eq!(
            altar_recipe(AltarInput::item("minecraft:gold_ingot"), [None; 4]),
            Some(2)
        );
        assert_eq!(
            altar_recipe(AltarInput::item("minecraft:charcoal"), [None; 4]),
            None,
            "charcoal needs a catalyst"
        );
        assert_eq!(
            altar_recipe(
                AltarInput::item("minecraft:charcoal"),
                [Some(CONVERSION_CATALYST), None, None, None]
            )
            .map(|index| ALTAR_RECIPES[index].output),
            Some("minecraft:coal")
        );
    }

    #[test]
    fn a_recipe_costs_its_aura_rounded_up_per_tick() {
        assert_eq!(aura_per_tick(&ALTAR_RECIPES[0]), 188, "ceil(15000 / 80)");
        assert_eq!(aura_per_tick(&ALTAR_RECIPES[1]), 188, "ceil(7500 / 40)");
        assert_eq!(aura_per_tick(&ALTAR_RECIPES[2]), 10, "ceil(3000 / 300)");
    }

    #[test]
    fn the_altar_turns_an_ingot_into_infused_iron_after_eighty_ticks() {
        let mut altar = Altar::new();
        let input = Some(AltarInput::item("minecraft:iron_ingot"));
        assert_eq!(
            altar.step(input, [None; 4]),
            None,
            "the first tick only starts"
        );
        assert_eq!(altar.recipe, Some(0));
        // One tick as `BlockEntityNatureAltar.tick` runs it: make room, take
        // what the chunk gives, then run the recipe.
        let mut pulled = 0;
        let mut ticks = 0;
        let output = loop {
            ticks += 1;
            let room = altar.pull_room();
            altar.take_pulled(room);
            pulled += room;
            if let Some(index) = altar.step(input, [None; 4]) {
                break index;
            }
            assert!(ticks < 200, "the recipe never finished");
        };
        assert_eq!(ticks, 80);
        assert_eq!(
            recipe_at(output).map(|recipe| recipe.output),
            Some("naturesaura:infused_iron")
        );
        assert_eq!(pulled, 300 * 80, "a full pull every tick");
        assert_eq!(
            altar.aura,
            pulled - 188 * 80,
            "the recipe over-spends by its rounding"
        );
        assert_eq!(altar.recipe, None);
        assert_eq!(altar.timer, 0);
    }

    #[test]
    fn a_dry_altar_does_not_progress() {
        let mut altar = Altar::new();
        let input = Some(AltarInput::item("minecraft:iron_ingot"));
        altar.step(input, [None; 4]);
        for _ in 0..200 {
            assert_eq!(altar.step(input, [None; 4]), None);
        }
        assert_eq!(altar.timer, 0, "no tick ran without aura");
        assert_eq!(altar.aura, 0);
    }

    #[test]
    fn an_altar_holds_at_most_188_less_than_a_tick_of_aura() {
        let mut altar = Altar::new();
        let stone = Some(AltarInput::item("minecraft:stone"));
        altar.aura = 187;
        altar.step(stone, [None; 4]);
        assert_eq!(altar.timer, 0);
        altar.aura = 188;
        altar.step(stone, [None; 4]);
        assert_eq!(altar.timer, 1);
        assert_eq!(altar.aura, 0);
    }

    #[test]
    fn a_container_in_the_altar_slot_takes_a_thousand_a_tick() {
        // Upstream `BlockEntityNatureAltar.tick`: drainAura(1000, true) →
        // storeAura(theoretical, false) → drainAura(stored, false).
        assert_eq!(fill_container(2_500, 0, AURA_CACHE_MAX), (1_500, 1_000));
        assert_eq!(
            fill_container(500, 0, AURA_CACHE_MAX),
            (0, 500),
            "the altar gives only what it has"
        );
        assert_eq!(
            fill_container(ALTAR_MAX_AURA, 0, AURA_CACHE_MAX),
            (ALTAR_MAX_AURA - 1_000, 1_000),
            "a full altar is still capped at 1000 a tick"
        );
    }

    #[test]
    fn a_catalyst_recipe_needs_its_catalyst() {
        let none = [None; 4];
        assert_eq!(
            altar_recipe(AltarInput::item("minecraft:bone"), none),
            None,
            "bone needs the crushing catalyst"
        );
        let crushing = [Some(CRUSHING_CATALYST), None, None, None];
        let bone = altar_recipe(AltarInput::item("minecraft:bone"), crushing)
            .expect("the crushing catalyst answers the bone recipe");
        assert_eq!(ALTAR_RECIPES[bone].output, "minecraft:bone_meal");
        assert_eq!(
            altar_recipe(
                AltarInput::item("minecraft:bone"),
                [Some(CONVERSION_CATALYST), None, None, None]
            ),
            None,
            "the conversion catalyst is not the bone recipe's"
        );
    }

    #[test]
    fn a_catalyst_on_any_of_the_four_pillars_answers() {
        let pillars: [[Option<&str>; 4]; 4] = core::array::from_fn(|placed| {
            core::array::from_fn(|cell| (cell == placed).then_some(CRUSHING_CATALYST))
        });
        for (index, catalysts) in pillars.into_iter().enumerate() {
            assert!(
                altar_recipe(AltarInput::item("minecraft:bone"), catalysts).is_some(),
                "the catalyst on pillar {index} did not answer"
            );
        }
    }

    #[test]
    fn the_first_matching_recipe_wins() {
        // Two recipes share `minecraft:soul_soil`: the conversion one makes a
        // ghast tear, the crushing one soul sand. The jar's file order decides
        // the tie when both catalysts stand, as upstream's recipe map order does.
        let both = [
            Some(CRUSHING_CATALYST),
            Some(CONVERSION_CATALYST),
            None,
            None,
        ];
        let first = altar_recipe(AltarInput::item("minecraft:soul_soil"), both)
            .expect("soul soil has two recipes");
        assert_eq!(ALTAR_RECIPES[first].output, "minecraft:ghast_tear");
        let crushing = altar_recipe(
            AltarInput::item("minecraft:soul_soil"),
            [Some(CRUSHING_CATALYST), None, None, None],
        )
        .expect("the crushing catalyst answers soul soil");
        assert_eq!(ALTAR_RECIPES[crushing].output, "minecraft:soul_sand");
    }

    #[test]
    fn a_running_recipe_keeps_going_without_its_catalyst() {
        // Upstream checks only `currentRecipe.input` each tick; the catalyst is
        // read when the recipe starts.
        let mut altar = Altar::new();
        altar.aura = 10_000;
        altar.step(
            Some(AltarInput::item("minecraft:bone")),
            [Some(CRUSHING_CATALYST), None, None, None],
        );
        let started = altar.recipe.expect("the bone recipe started");
        let mut finished = None;
        for _ in 0..200 {
            if let Some(index) = altar.step(Some(AltarInput::item("minecraft:bone")), [None; 4]) {
                finished = Some(index);
                break;
            }
        }
        assert_eq!(finished, Some(started));
        assert_eq!(ALTAR_RECIPES[started].output, "minecraft:bone_meal");
    }

    #[test]
    fn a_catalyst_recipe_spends_exactly_its_aura() {
        let mut altar = Altar::new();
        altar.aura = 100_000;
        let crushing = [Some(CRUSHING_CATALYST), None, None, None];
        altar.step(Some(AltarInput::item("minecraft:bone")), crushing);
        let bone = altar.recipe.expect("the bone recipe started");
        for _ in 0..ALTAR_RECIPES[bone].time {
            altar.step(Some(AltarInput::item("minecraft:bone")), crushing);
        }
        assert_eq!(altar.aura, 100_000 - ALTAR_RECIPES[bone].aura);
        assert_eq!(altar.aura, 97_000, "bone costs 3,000 aura over 40 ticks");
        assert_eq!(altar.recipe, None);
    }

    #[test]
    fn the_breath_recipe_needs_the_end_bottle() {
        let cat = [Some(CONVERSION_CATALYST), None, None, None];
        let end = AltarInput {
            item: "naturesaura:aura_bottle",
            aura_type: Some("naturesaura:end"),
        };
        let breath = altar_recipe(end, cat).expect("the end bottle answers");
        assert_eq!(ALTAR_RECIPES[breath].output, "minecraft:dragon_breath");
        let overworld = AltarInput {
            item: "naturesaura:aura_bottle",
            aura_type: Some("naturesaura:overworld"),
        };
        assert_eq!(
            altar_recipe(overworld, cat),
            None,
            "only the end bottle is the breath recipe's input"
        );
        assert_eq!(
            altar_recipe(AltarInput::item("naturesaura:aura_bottle"), cat),
            None
        );
    }

    #[test]
    fn only_the_aura_bottle_carries_its_type_into_the_matcher() {
        let cat = [Some(CONVERSION_CATALYST), None, None, None];
        let end = altar_input(AURA_BOTTLE_ITEM, Some("naturesaura:end"));
        assert_eq!(end.aura_type, Some("naturesaura:end"));
        let breath = altar_recipe(end, cat).expect("the end bottle answers");
        assert_eq!(ALTAR_RECIPES[breath].output, "minecraft:dragon_breath");
        // A stray aura-type component on another item opens nothing.
        assert_eq!(
            altar_input("minecraft:bone", Some("naturesaura:end")),
            AltarInput::item("minecraft:bone")
        );
        // The bottle without the end type is not the breath row's input.
        assert_eq!(
            altar_recipe(
                altar_input(AURA_BOTTLE_ITEM, Some("naturesaura:overworld")),
                cat
            ),
            None
        );
        assert_eq!(altar_recipe(altar_input(AURA_BOTTLE_ITEM, None), cat), None);
    }

    #[test]
    fn the_breath_recipe_spends_exactly_twenty_thousand_over_eighty_ticks() {
        let cat = [Some(CONVERSION_CATALYST), None, None, None];
        let end = AltarInput {
            item: "naturesaura:aura_bottle",
            aura_type: Some("naturesaura:end"),
        };
        let breath = altar_recipe(end, cat).expect("the end bottle answers");
        let recipe = &ALTAR_RECIPES[breath];
        assert_eq!((recipe.aura, recipe.time), (20_000, 80));
        assert_eq!(aura_per_tick(recipe), 250);
        let mut altar = Altar::new();
        altar.aura = 20_000;
        // One start tick, then 80 spending ticks: the run completes exactly on
        // the eightieth spend with the container at zero.
        for _ in 0..=80 {
            altar.step(Some(end), cat);
        }
        assert_eq!(altar.aura, 0, "one breath run spends exactly 20,000");
        assert_eq!(altar.recipe, None);
    }

    #[test]
    fn the_altar_table_completes_with_the_two_block_recipes() {
        // The jar's last two rows produce block items and need no catalyst.
        let expected = [
            (
                "minecraft:iron_block",
                "naturesaura:infused_iron_block",
                135_000,
                700,
            ),
            (
                "minecraft:gold_block",
                "naturesaura:tainted_gold_block",
                27_000,
                2_625,
            ),
        ];
        for (input, output, aura, time) in expected {
            let index = altar_recipe(AltarInput::item(input), [None; 4])
                .unwrap_or_else(|| panic!("{input} has no altar recipe"));
            let recipe = &ALTAR_RECIPES[index];
            assert_eq!(recipe.output, output, "{input}'s output");
            assert_eq!(recipe.aura, aura, "{input}'s aura");
            assert_eq!(recipe.time, time, "{input}'s time");
            assert_eq!(recipe.catalyst, None, "{input} needs no catalyst");
        }
        assert_eq!(ALTAR_RECIPES.len(), 36, "the jar's 36 altar recipes");
    }

    #[test]
    fn a_block_recipe_costs_its_aura_rounded_up_per_tick() {
        let iron = altar_recipe(AltarInput::item("minecraft:iron_block"), [None; 4])
            .expect("the iron block recipe");
        assert_eq!(
            aura_per_tick(&ALTAR_RECIPES[iron]),
            193,
            "ceil(135000 / 700)"
        );
        let gold = altar_recipe(AltarInput::item("minecraft:gold_block"), [None; 4])
            .expect("the gold block recipe");
        assert_eq!(
            aura_per_tick(&ALTAR_RECIPES[gold]),
            11,
            "ceil(27000 / 2625)"
        );
    }

    #[test]
    fn a_block_recipe_spends_its_rounded_total_over_its_time() {
        let mut altar = Altar::new();
        altar.aura = ALTAR_MAX_AURA;
        let input = Some(AltarInput::item("minecraft:iron_block"));
        altar.step(input, [None; 4]);
        let mut calls = 0;
        loop {
            calls += 1;
            if altar.step(input, [None; 4]).is_some() {
                break;
            }
            assert!(calls < 1_000, "the iron block recipe never finished");
        }
        assert_eq!(calls, 700, "one spending tick per recipe tick");
        assert_eq!(
            altar.aura,
            ALTAR_MAX_AURA - 135_100,
            "700 x ceil(135000/700)"
        );
        assert_eq!(altar.recipe, None);
        assert_eq!(altar.timer, 0);
    }

    #[test]
    fn the_gold_powder_recipe_costs_exactly_hundred_a_tick() {
        // The jar's gold_powder row: gold_leaf + crushing catalyst -> four
        // gold powder, 2,000 aura over 20 ticks. Its input was the last altar
        // input the port did not carry, so the row existed but could never run
        // in game (the 0.2.33 coverage table's "carried, unreachable" line).
        let cat = [Some(CRUSHING_CATALYST), None, None, None];
        let index = altar_recipe(AltarInput::item("naturesaura:gold_leaf"), cat)
            .expect("the gold leaf has its crushing recipe");
        let recipe = &ALTAR_RECIPES[index];
        assert_eq!(recipe.output, "naturesaura:gold_powder");
        assert_eq!(recipe.count, 4);
        assert_eq!(recipe.aura, 2_000);
        assert_eq!(recipe.time, 20);
        assert_eq!(aura_per_tick(recipe), 100, "ceil(2000 / 20)");

        let mut altar = Altar::new();
        altar.aura = 2_100;
        let input = Some(AltarInput::item("naturesaura:gold_leaf"));
        assert_eq!(altar.step(input, cat), None, "the first tick only starts");
        let mut calls = 0;
        loop {
            calls += 1;
            if altar.step(input, cat).is_some() {
                break;
            }
            assert!(calls < 100, "the gold powder recipe never finished");
        }
        assert_eq!(calls, 20, "one spending tick per recipe tick");
        assert_eq!(altar.aura, 100, "20 x 100 spent");
        assert_eq!(altar.recipe, None);
        assert_eq!(altar.timer, 0);
    }

    #[test]
    fn every_named_catalyst_is_one_of_the_two_carried_blocks() {
        let mut catalysts = 0;
        for recipe in &ALTAR_RECIPES {
            let Some(catalyst) = recipe.catalyst else {
                continue;
            };
            catalysts += 1;
            assert!(
                catalyst == CRUSHING_CATALYST || catalyst == CONVERSION_CATALYST,
                "{catalyst} is not a carried catalyst block"
            );
        }
        assert_eq!(catalysts, 31, "the jar's 31 catalyst altar recipes");
    }

    #[test]
    fn the_catalyst_cells_sit_on_the_lower_gold_pillars() {
        assert_eq!(
            ALTAR_CATALYST_OFFSETS,
            [[-2, 1, -2], [-2, 1, 2], [2, 1, -2], [2, 1, 2]]
        );
        let gold: Vec<[i32; 3]> = altar_parts()
            .into_iter()
            .filter(|(_, part)| *part == AltarPart::Gold)
            .map(|(pos, _)| pos)
            .collect();
        for cell in ALTAR_CATALYST_OFFSETS {
            let below = [cell[0], cell[1] - 1, cell[2]];
            assert!(
                gold.contains(&below),
                "no gold pillar at {below:?} under the catalyst cell {cell:?}"
            );
        }
    }

    #[test]
    fn a_full_container_takes_nothing_and_the_altar_keeps_its_aura() {
        assert_eq!(
            fill_container(2_000, AURA_CACHE_MAX, AURA_CACHE_MAX),
            (2_000, AURA_CACHE_MAX)
        );
        assert_eq!(
            fill_container(2_000, AURA_CACHE_MAX - 300, AURA_CACHE_MAX),
            (1_700, AURA_CACHE_MAX),
            "only what fits below the maximum moves"
        );
    }

    #[test]
    fn an_empty_altar_container_fills_nothing() {
        assert_eq!(fill_container(0, 0, AURA_CACHE_MAX), (0, 0));
        // The altar's saved aura is clamped on read; the rule itself never
        // hands out aura the container does not have.
        assert_eq!(fill_container(-500, 0, AURA_CACHE_MAX), (0, 0));
    }

    #[test]
    fn a_saved_recipe_index_past_the_table_is_dropped_not_indexed() {
        // `lib.rs` restores the saved `recipe` index into `Altar.recipe`;
        // an index the table does not have used to panic the tick.
        assert!(recipe_at(0).is_some());
        assert!(recipe_at(ALTAR_RECIPES.len() - 1).is_some());
        assert!(recipe_at(ALTAR_RECIPES.len()).is_none());
        assert!(recipe_at(usize::MAX).is_none());
        let mut altar = Altar::new();
        let input = Some(AltarInput::item("minecraft:iron_ingot"));
        altar.aura = ALTAR_MAX_AURA;
        altar.recipe = Some(ALTAR_RECIPES.len() + 7);
        assert_eq!(altar.step(input, [None; 4]), None);
        assert_eq!(altar.recipe, None, "the broken run is reset");
        assert_eq!(altar.timer, 0);
        // The next tick starts the item's own recipe again.
        assert_eq!(altar.step(input, [None; 4]), None);
        assert_eq!(altar.recipe, Some(0));
    }

    #[test]
    fn a_swapped_input_restarts_the_ritual() {
        let mut altar = Altar::new();
        altar.aura = 10_000;
        let iron = Some(AltarInput::item("minecraft:iron_ingot"));
        altar.step(iron, [None; 4]);
        for _ in 0..10 {
            altar.step(iron, [None; 4]);
        }
        assert_eq!(altar.timer, 10);
        assert_eq!(
            altar.step(Some(AltarInput::item("minecraft:stone")), [None; 4]),
            None
        );
        assert_eq!(altar.recipe, None);
        assert_eq!(altar.timer, 0);
        altar.step(Some(AltarInput::item("minecraft:stone")), [None; 4]);
        assert_eq!(altar.recipe, Some(1));
    }

    #[test]
    fn the_container_takes_at_most_three_hundred_a_tick() {
        let mut altar = Altar::new();
        assert_eq!(altar.pull_room(), ALTAR_PULL_PER_TICK);
        altar.take_pulled(300);
        assert_eq!(altar.aura, 300);
        altar.aura = ALTAR_MAX_AURA - 10;
        assert_eq!(
            altar.pull_room(),
            10,
            "a nearly full container takes only its room"
        );
        altar.take_pulled(10);
        assert_eq!(altar.pull_room(), 0);
        assert_eq!(altar.aura, ALTAR_MAX_AURA);
    }

    #[test]
    fn the_altar_pattern_is_the_jars_forty_eight_positions_plus_the_altar() {
        let parts = altar_parts();
        assert_eq!(parts.len(), 49, "48 matched blocks and the altar itself");
        let count = |kind: AltarPart| parts.iter().filter(|(_, p)| *p == kind).count();
        // Counted from the four `String[]` rows of `Multiblocks.ALTAR`:
        // 20 W + 16 B + 8 M + 4 C + the altar.
        assert_eq!(count(AltarPart::Altar), 1);
        assert_eq!(count(AltarPart::Gold), 8);
        assert_eq!(count(AltarPart::Stone), 16);
        assert_eq!(count(AltarPart::Wood), 20);
        assert_eq!(count(AltarPart::Fancy), 4);
        // The gold bricks: the top layer's four corners and the four mid ones.
        for offset in [[0, 2, -4], [-4, 2, 0], [4, 2, 0], [0, 2, 4]] {
            assert!(
                parts.contains(&(offset, AltarPart::Gold)),
                "top gold brick at {offset:?}"
            );
        }
        for offset in [[-2, 0, -2], [2, 0, -2], [-2, 0, 2], [2, 0, 2]] {
            assert!(
                parts.contains(&(offset, AltarPart::Gold)),
                "mid gold brick at {offset:?}"
            );
        }
        // The stone bricks under the top corners, and the bottom ring.
        assert!(parts.contains(&([0, 1, -4], AltarPart::Stone)));
        assert!(parts.contains(&([0, 0, -4], AltarPart::Stone)));
        assert!(parts.contains(&([-3, -1, 0], AltarPart::Stone)));
        // The bottom ring's planks and fancy bricks, from the pattern's rows.
        assert!(parts.contains(&([-1, -1, -3], AltarPart::Wood)));
        assert!(parts.contains(&([-3, -1, -1], AltarPart::Wood)));
        assert!(parts.contains(&([-1, -1, -1], AltarPart::Fancy)));
        assert!(
            !parts.iter().any(|(pos, _)| *pos == [0, -1, 0]),
            "the bottom centre under the altar matches anything"
        );
        // The altar itself is the only Altar part, at the origin.
        assert!(parts.contains(&([0, 0, 0], AltarPart::Altar)));
    }

    #[test]
    fn the_parts_accept_exactly_the_jars_tags() {
        assert!(part_accepts(AltarPart::Stone, "minecraft:stone_bricks"));
        assert!(part_accepts(AltarPart::Stone, "minecraft:nether_bricks"));
        assert!(!part_accepts(AltarPart::Stone, "minecraft:stone"));
        assert!(part_accepts(AltarPart::Wood, "minecraft:oak_planks"));
        assert!(part_accepts(AltarPart::Wood, "minecraft:crimson_planks"));
        assert!(part_accepts(AltarPart::Wood, "minecraft:bamboo_planks"));
        assert!(!part_accepts(AltarPart::Wood, "minecraft:oak_log"));
        assert!(!part_accepts(AltarPart::Wood, "mymod:planks"));
        assert!(part_accepts(
            AltarPart::Fancy,
            "minecraft:red_nether_bricks"
        ));
        assert!(part_accepts(
            AltarPart::Fancy,
            "minecraft:chiseled_stone_bricks"
        ));
        assert!(!part_accepts(AltarPart::Fancy, "minecraft:stone_bricks"));
        assert!(part_accepts(AltarPart::Gold, "naturesaura:gold_brick"));
        assert!(part_accepts(
            AltarPart::Gold,
            "naturesaura:gold_nether_brick"
        ));
        assert!(!part_accepts(AltarPart::Gold, "minecraft:gold_block"));
        assert!(part_accepts(AltarPart::Altar, "naturesaura:nature_altar"));
        assert!(!part_accepts(AltarPart::Altar, "naturesaura:gold_brick"));
    }

    #[test]
    fn a_complete_structure_is_complete_and_one_missing_block_is_not() {
        let build = |skip: Option<[i32; 3]>| {
            let parts = altar_parts();
            move |pos: [i32; 3]| {
                let offset = [pos[0] - ALTAR[0], pos[1] - ALTAR[1], pos[2] - ALTAR[2]];
                if Some(offset) == skip {
                    return "minecraft:air".to_owned();
                }
                match parts.iter().find(|(p, _)| *p == offset) {
                    Some((_, AltarPart::Stone)) => "minecraft:nether_bricks",
                    Some((_, AltarPart::Wood)) => "minecraft:oak_planks",
                    Some((_, AltarPart::Fancy)) => "minecraft:red_nether_bricks",
                    Some((_, AltarPart::Gold)) => "naturesaura:gold_brick",
                    Some((_, AltarPart::Altar)) => "naturesaura:nature_altar",
                    None => "minecraft:air",
                }
                .to_owned()
            }
        };
        assert!(altar_complete(ALTAR, build(None)));
        assert!(
            !altar_complete(ALTAR, build(Some([-4, 2, 0]))),
            "one top gold brick short"
        );
        let wrong = |pos: [i32; 3]| {
            let offset = [pos[0] - ALTAR[0], pos[1] - ALTAR[1], pos[2] - ALTAR[2]];
            if offset == [-1, -1, -3] {
                "minecraft:stone".to_owned()
            } else {
                build(None)(pos)
            }
        };
        assert!(
            !altar_complete(ALTAR, wrong),
            "stone is not in the altar stone tag"
        );
    }

    #[test]
    fn an_altar_readout_needs_an_operator_reach_or_the_same_level() {
        assert!(may_inspect(true, false, f64::MAX), "an operator");
        assert!(may_inspect(false, true, 2.0), "a player in reach");
        assert!(!may_inspect(false, true, 9.0), "out of reach");
        assert!(!may_inspect(false, false, 1.0), "another level");
    }

    #[test]
    fn only_a_full_transfer_clears_the_output() {
        assert!(transfer_is_complete(3, 3));
        assert!(!transfer_is_complete(3, 0), "an incompatible hand");
        assert!(!transfer_is_complete(3, 2), "a partial insert");
        assert!(!transfer_is_complete(0, 0), "nothing to take");
    }

    #[test]
    fn grass_die_fires_only_at_a_debt_whose_area_is_negative() {
        // One spot of -2,500,000: the area is 1,000,000 - 2,500,000 = -1,500,000.
        // amount = ceil(1,500,000 / 100000 / 1) = 15; dist = clamp(1,500,000 /
        // 75,000 = 20, 5, 75) = 20.
        assert_eq!(
            grass_die(-2_500_000, -1_500_000, 1),
            Some(GrassDie {
                amount: 15,
                dist: 20
            })
        );
        // A positive spot never kills grass, even with a negative area (the
        // area's debt belongs to some other spot).
        assert_eq!(grass_die(1, -1_500_000, 1), None);
        // A negative spot in a still-positive area is inert.
        assert_eq!(grass_die(-100, DEFAULT_AURA - 100, 1), None);
        // A zero spot is no spot at all.
        assert_eq!(grass_die(0, DEFAULT_AURA, 0), None);
    }

    #[test]
    fn grass_die_concentrates_the_debt_over_the_spot_count() {
        // The same -1,500,000 area debt split over 20 spots: amount =
        // ceil(1,500,000 / (100000 * 20)) = 1, which upstream rejects.
        assert_eq!(grass_die(-75_000, -1_500_000, 20), None);
        // Over 5 spots it is ceil(1,500,000 / 500,000) = 3 and dist stays 20.
        assert_eq!(
            grass_die(-300_000, -1_500_000, 5),
            Some(GrassDie {
                amount: 3,
                dist: 20
            })
        );
        // amount is capped at 300 no matter how deep the debt.
        let huge = grass_die(-100_000_000, -99_999_000, 1).unwrap();
        assert_eq!(huge.amount, 300);
        assert_eq!(huge.dist, 75, "dist is capped at 75");
    }

    #[test]
    fn grass_die_targets_start_at_the_spot_and_stay_within_dist() {
        let params = GrassDie {
            amount: 15,
            dist: 20,
        };
        let targets = grass_die_targets([200, 200, 0], &params);
        assert_eq!(targets.len(), 15);
        assert_eq!(
            targets[0],
            [200, 200, 0],
            "the spot itself is the first target"
        );
        assert!(
            targets.iter().all(|&[x, y, z]| {
                (x - 200).abs() <= 20 && z.abs() <= 20 && (y - 200).abs() <= 10
            })
        );
        // Position-seeded, so two passes over the same spot agree.
        assert_eq!(targets, grass_die_targets([200, 200, 0], &params));
        assert_ne!(targets, grass_die_targets([201, 200, 0], &params));
    }

    #[test]
    fn grass_die_turns_grass_into_coarse_dirt() {
        assert_eq!(
            grass_die_replacement("minecraft:grass_block", Some(false)),
            Some("minecraft:coarse_dirt")
        );
        // The grass branch does not depend on the tags being loaded.
        assert_eq!(
            grass_die_replacement("minecraft:grass_block", None),
            Some("minecraft:coarse_dirt")
        );
        // The bush -> air branch still needs behaviour this port does not
        // carry; it remains a gap in notes.md. (The nether-grass arm has its
        // own test below.)
        assert_eq!(
            grass_die_replacement("naturesaura:aura_bloom", Some(false)),
            None
        );
        assert_eq!(grass_die_replacement("minecraft:dirt", Some(false)), None);
    }

    #[test]
    fn grass_die_turns_runtime_tagged_leaves_into_decayed_leaves() {
        // Vanilla oak leaves, in the installed game's minecraft:leaves tag.
        assert_eq!(
            grass_die_replacement("minecraft:oak_leaves", Some(true)),
            Some("naturesaura:decayed_leaves")
        );
        // A custom/mod leaf block the world's tag contains classifies as a leaf:
        // this is the coverage the old static 14-id table could not reach.
        assert_eq!(
            grass_die_replacement("examplemod:custom_leaves", Some(true)),
            Some("naturesaura:decayed_leaves")
        );
        // A non-leaf in the same drained position stays.
        assert_eq!(grass_die_replacement("minecraft:stone", Some(false)), None);
        // Not in the tag (a datapack removed it) or tags not loaded yet: inert.
        assert_eq!(
            grass_die_replacement("minecraft:oak_leaves", Some(false)),
            None
        );
        assert_eq!(grass_die_replacement("minecraft:oak_leaves", None), None);
        // Decayed leaves extend BlockImpl, not LeavesBlock, and our content puts
        // them in minecraft:leaves: a second pass must still leave them alone.
        assert_eq!(
            grass_die_replacement("naturesaura:decayed_leaves", Some(true)),
            None
        );
        assert_eq!(
            grass_die_replacement("minecraft:grass_block", Some(false)),
            Some("minecraft:coarse_dirt")
        );
    }

    #[test]
    fn grass_die_turns_nether_grass_into_netherrack() {
        // `GrassDieEffect.update`'s last arm (`block == ModBlocks.NETHER_GRASS
        // -> Blocks.NETHERRACK`): `BlockNetherGrass` extends `BlockImpl`, so
        // it is neither a `LeavesBlock` nor a `GrassBlock` upstream — the id
        // arm answers whatever the leaves tag says, tags unloaded included.
        assert_eq!(
            grass_die_replacement("naturesaura:nether_grass", Some(false)),
            Some("minecraft:netherrack")
        );
        assert_eq!(
            grass_die_replacement("naturesaura:nether_grass", Some(true)),
            Some("minecraft:netherrack")
        );
        assert_eq!(
            grass_die_replacement("naturesaura:nether_grass", None),
            Some("minecraft:netherrack")
        );
    }

    #[test]
    fn plant_boost_fires_only_at_a_positive_spot_with_a_high_area() {
        // `PlantBoostEffect.calcValues` at tag 41.10: spot > 0, radius-30 area
        // >= 1,500,000, amount = min(75, ceil(aura / 50000 / spotCount)) > 1,
        // dist = clamp(aura / 150000, 5, 35).
        assert_eq!(PLANT_BOOST_RADIUS, 30);
        assert_eq!(PLANT_BOOST_MIN_AURA, 1_500_000);
        assert_eq!(PLANT_BOOST_DRAIN_RADIUS, 25);
        assert_eq!(PLANT_BOOST_COST, 3_500);
        // One 600,000 spot: area 1,600,000, count 1 -> ceil(1.6M / 50,000) = 32, dist 10.
        assert_eq!(
            plant_boost(600_000, 1_600_000, 1),
            Some(PlantBoost {
                amount: 32,
                dist: 10
            })
        );
        // A spot at or below zero, a low area, or no spots: nothing fires, and a
        // control spot (the e2e's undrained sapling) is never a plant-boost spot.
        assert_eq!(plant_boost(0, 1_600_000, 1), None);
        assert_eq!(plant_boost(-1, 1_600_000, 1), None);
        assert_eq!(plant_boost(600_000, 1_499_999, 1), None);
        assert_eq!(plant_boost(600_000, 1_600_000, 0), None);
        // The amount <= 1 refusal: a huge spot count dilutes the share to one.
        assert_eq!(plant_boost(600_000, 1_500_000, 1_000_000), None);
    }

    #[test]
    fn plant_boost_concentrates_the_area_over_the_spot_count_and_clamps() {
        // Two spots share 1,600,000: ceil(1.6M / 50,000 / 2) = 16.
        assert_eq!(
            plant_boost(300_000, 1_600_000, 2),
            Some(PlantBoost {
                amount: 16,
                dist: 10
            })
        );
        // The amount clamps at 75 and the distance at 35 on a huge area.
        assert_eq!(
            plant_boost(99_000_000, 100_000_000, 1),
            Some(PlantBoost {
                amount: 75,
                dist: 35
            })
        );
        // A just-over-the-line area rounds the amount up (ceil on the whole quotient).
        assert_eq!(
            plant_boost(500_001, 1_500_001, 1),
            Some(PlantBoost {
                amount: 31,
                dist: 10
            })
        );
    }

    #[test]
    fn plant_boost_attempts_are_the_upstream_minimum_and_start_at_the_spot() {
        let params = PlantBoost {
            amount: 32,
            dist: 10,
        };
        // Upstream draws between amount/2+1 and amount attempts; the port takes
        // the minimum, deterministically (recorded deviation, grass-die precedent).
        assert_eq!(plant_boost_attempts(&params), 17);
        assert_eq!(plant_boost_attempts(&PlantBoost { amount: 2, dist: 5 }), 2);
        assert_eq!(
            plant_boost_attempts(&PlantBoost {
                amount: 75,
                dist: 35
            }),
            38
        );
        let targets = plant_boost_targets([600, 200, 40], &params);
        assert_eq!(targets.len(), 17);
        assert_eq!(targets[0], [600, 200, 40]);
        for target in &targets {
            assert!(target[0].abs_diff(600) <= 10, "x out of dist: {target:?}");
            assert!(target[2].abs_diff(40) <= 10, "z out of dist: {target:?}");
            assert!(target[1].abs_diff(200) <= 5, "y out of dist/2: {target:?}");
        }
        // Reproducible from the spot alone, and different spots scatter differently.
        assert_eq!(targets, plant_boost_targets([600, 200, 40], &params));
        assert_ne!(targets, plant_boost_targets([601, 200, 40], &params));
    }

    #[test]
    fn plant_boost_never_targets_its_exceptions_or_double_plants() {
        // `PlantBoostEffect.EXCEPTIONS` at tag 41.10, plus the DoublePlantBlock and
        // TallGrassBlock exclusions in `update`. The glue still asks the pin's
        // bone_meal handle, which itself refuses a non-bonemealable block; this rule
        // is the artefact's own first gate (grass block would otherwise spread).
        for exempt in [
            "minecraft:grass_block",
            "minecraft:moss_block",
            "minecraft:glow_lichen",
            "minecraft:small_dripleaf",
            "minecraft:big_dripleaf",
            "minecraft:big_dripleaf_stem",
            "minecraft:pink_petals",
            "minecraft:azalea",
            "minecraft:flowering_azalea",
            "minecraft:tall_grass",
            "minecraft:large_fern",
            "minecraft:sunflower",
            "minecraft:lilac",
            "minecraft:rose_bush",
            "minecraft:peony",
            "minecraft:pitcher_plant",
            "minecraft:tall_dry_grass",
        ] {
            assert!(plant_boost_exempt(exempt), "exempt id {exempt}");
        }
        for target in [
            "minecraft:oak_sapling",
            "minecraft:wheat",
            "minecraft:short_grass",
            "minecraft:stone",
        ] {
            assert!(!plant_boost_exempt(target), "target id {target}");
        }
    }

    #[test]
    fn nether_decay_fires_only_at_a_debt_whose_area_is_negative() {
        // `NetherDecayEffect.calcValues` at tag 41.10: spot < 0, radius-50 area
        // < 0, amount = min(300, ceil(|aura| / 50000 / spotCount)) > 1,
        // dist = clamp(|aura| / 50000, 5, 75). One -2,500,000 spot: area
        // -1,500,000, count 1 -> amount 30, dist 30 (half the grass-die divisors).
        assert_eq!(NETHER_DECAY_RADIUS, 50);
        assert_eq!(NYLIUM_TAG, "minecraft:nylium");
        assert_eq!(
            nether_decay(-2_500_000, -1_500_000, 1),
            Some(NetherDecay {
                amount: 30,
                dist: 30
            })
        );
        // A spot at or above zero, a still-positive area, or no spots: nothing.
        assert_eq!(nether_decay(0, -1_500_000, 1), None);
        assert_eq!(nether_decay(1, -1_500_000, 1), None);
        assert_eq!(nether_decay(-100, DEFAULT_AURA - 100, 1), None);
        assert_eq!(nether_decay(-100, DEFAULT_AURA - 100, 0), None);
    }

    #[test]
    fn nether_decay_concentrates_the_debt_over_the_spot_count_and_clamps() {
        // The -1,500,000 area debt over 20 spots: ceil(1.5M / (50000 * 20)) = 2,
        // still above the refusal line, dist stays 30.
        assert_eq!(
            nether_decay(-75_000, -1_500_000, 20),
            Some(NetherDecay {
                amount: 2,
                dist: 30
            })
        );
        // Over 100 spots the share is ceil(1.5M / 5,000,000) = 1: refused.
        assert_eq!(nether_decay(-15_000, -1_500_000, 100), None);
        // amount is capped at 300 and dist at 75 no matter how deep the debt.
        let huge = nether_decay(-100_000_000, -99_999_000, 1).unwrap();
        assert_eq!(huge.amount, 300);
        assert_eq!(huge.dist, 75, "dist is capped at 75");
        // A shallow debt (amount 2) still gets the minimum distance of 5.
        let shallow = nether_decay(-1_075_000, -75_000, 1).unwrap();
        assert_eq!(shallow.amount, 2);
        assert_eq!(shallow.dist, 5, "dist is floored at 5");
    }

    #[test]
    fn nether_decay_attempts_are_the_upstream_minimum_and_start_at_the_spot() {
        let params = NetherDecay {
            amount: 30,
            dist: 30,
        };
        // Upstream's inclusive loop draws between amount/2+1 and amount attempts;
        // the port takes the minimum, deterministically (grass-die precedent).
        assert_eq!(nether_decay_attempts(&params), 16);
        assert_eq!(
            nether_decay_attempts(&NetherDecay { amount: 2, dist: 5 }),
            2
        );
        assert_eq!(
            nether_decay_attempts(&NetherDecay {
                amount: 300,
                dist: 75
            }),
            151
        );
        let targets = nether_decay_targets([-400, 120, 40], &params);
        assert_eq!(targets.len(), 16);
        assert_eq!(targets[0], [-400, 120, 40]);
        for target in &targets {
            assert!((target[0] + 400).abs() <= 30, "x out of dist: {target:?}");
            assert!(target[2].abs_diff(40) <= 30, "z out of dist: {target:?}");
            assert!(target[1].abs_diff(120) <= 15, "y out of dist/2: {target:?}");
        }
        // Reproducible from the spot alone, and different spots scatter differently.
        assert_eq!(targets, nether_decay_targets([-400, 120, 40], &params));
        assert_ne!(targets, nether_decay_targets([-399, 120, 40], &params));
    }

    #[test]
    fn nether_decay_degrades_each_source_to_its_artefact_block() {
        // The degrade map in `NetherDecayEffect.update`, in branch order.
        assert_eq!(
            nether_decay_replacement("minecraft:glowstone", Some(false)),
            Some("minecraft:netherrack")
        );
        assert_eq!(
            nether_decay_replacement("minecraft:netherrack", Some(false)),
            Some("minecraft:soul_soil")
        );
        assert_eq!(
            nether_decay_replacement("minecraft:soul_soil", Some(false)),
            Some("minecraft:soul_sand")
        );
        // Nylium is the runtime tag test: crimson/warped nylium in the installed
        // game's merged minecraft:nylium tag degrade; out of the tag they do not.
        assert_eq!(
            nether_decay_replacement("minecraft:crimson_nylium", Some(true)),
            Some("minecraft:soul_soil")
        );
        assert_eq!(
            nether_decay_replacement("examplemod:custom_nylium", Some(true)),
            Some("minecraft:soul_soil")
        );
        assert_eq!(
            nether_decay_replacement("minecraft:crimson_nylium", Some(false)),
            None
        );
        // Tags not loaded yet: the nylium branch is inert, the explicit ids still work.
        assert_eq!(
            nether_decay_replacement("minecraft:warped_nylium", None),
            None
        );
        assert_eq!(
            nether_decay_replacement("minecraft:glowstone", None),
            Some("minecraft:netherrack")
        );
        // The chain ends at soul sand; unrelated blocks are untouched.
        assert_eq!(
            nether_decay_replacement("minecraft:soul_sand", Some(false)),
            None
        );
        assert_eq!(
            nether_decay_replacement("minecraft:stone", Some(false)),
            None
        );
        assert_eq!(nether_decay_replacement("minecraft:air", Some(false)), None);
    }

    #[test]
    fn balance_refuses_below_the_floor_and_scales_its_search_radius() {
        // `BalanceEffect.update`: `spot < 100000` returns; the search radius is
        // `min(45, spot / 10000)` in Java integer division.
        assert_eq!(balance_search_radius(99_999), None);
        assert_eq!(balance_search_radius(0), None);
        assert_eq!(balance_search_radius(-2_500_000), None);
        assert_eq!(balance_search_radius(100_000), Some(10));
        assert_eq!(balance_search_radius(449_999), Some(44));
        assert_eq!(balance_search_radius(450_000), Some(45));
        // 600,000 / 10,000 = 60, capped at 45.
        assert_eq!(balance_search_radius(600_000), Some(45));
        assert_eq!(balance_search_radius(i32::MAX), Some(45));
    }

    #[test]
    fn balance_amount_is_a_fiftieth_and_its_radius_scales_with_positive_aura() {
        // The stored amount is `spot / 50`, Java integer division (truncating).
        assert_eq!(balance_amount(600_000), 12_000);
        assert_eq!(balance_amount(100_000), 2_000);
        assert_eq!(balance_amount(100_001), 2_000);
        assert_eq!(balance_amount(599_999), 11_999);
        // The transfer radius is `min(80, positiveAura / 5000)`.
        assert_eq!(balance_radius(600_000), 80);
        assert_eq!(balance_radius(400_000), 80);
        assert_eq!(balance_radius(399_999), 79);
        assert_eq!(balance_radius(100_000), 20);
        assert_eq!(balance_radius(95_000), 19);
        assert_eq!(balance_radius(4_999), 0);
        assert_eq!(balance_radius(0), 0);
    }

    #[test]
    fn balance_is_due_every_200_ticks() {
        // `level.getGameTime() % 200 != 0` returns; the port's running-tick
        // counter carries the same period (recorded phase deviation).
        assert!(balance_due(0));
        assert!(balance_due(200));
        assert!(balance_due(400));
        assert!(!balance_due(1));
        assert!(!balance_due(199));
        assert!(!balance_due(201));
    }

    #[test]
    fn balance_positive_sum_counts_only_positive_spots_in_radius() {
        // `getSpotsInArea` summed over `otherSpot > 0` only.
        let chunk = ChunkAura::from_spots([
            ([780, 200, 40], 600_000),
            ([820, 200, 40], -50_000),
            ([781, 200, 40], 100),
            ([900, 200, 40], 150_000),
        ]);
        assert_eq!(chunk.positive_sum_in([780, 200, 40], 45), 600_100);
        assert_eq!(chunk.positive_sum_in([780, 200, 40], 0), 600_000);
    }

    #[test]
    fn balance_transfer_conserves_the_area_and_picks_the_deepest_debt() {
        // The glue sequence over one store: threshold -> search -> positive sum
        // -> radius -> lowest (negative-only) -> store spot/50 (aimForZero) ->
        // drain exactly what was stored.
        let rich = [780, 200, 40];
        let poor = [820, 200, 40];
        let deeper = [800, 200, 40];
        let mut chunk = ChunkAura::from_spots([
            (rich, 600_000),
            (poor, -50_000),
            (deeper, -80_000),
            ([880, 200, 40], 99_000),
        ]);
        let before = chunk.sum_in(rich, 80);
        assert_eq!(before, 470_000);
        // The deepest debt wins within the radius, not the nearer shallower one;
        // positive spots (rich itself, the 99,000 control) are never selected.
        let lowest = chunk.lowest_in(rich, balance_radius(600_000)).unwrap();
        assert_eq!(lowest, (deeper, -80_000));
        let stored = chunk.store(lowest.0, balance_amount(600_000), true);
        assert_eq!(stored, 12_000);
        let drained = chunk.drain(rich, stored, false);
        assert_eq!(drained, 12_000);
        assert_eq!(chunk.amount_at(rich), 588_000);
        assert_eq!(chunk.amount_at(deeper), -68_000);
        assert_eq!(chunk.amount_at(poor), -50_000);
        assert_eq!(chunk.amount_at([880, 200, 40]), 99_000);
        assert_eq!(chunk.sum_in(rich, 80), before);
        // aimForZero caps the store at the debt, and only the capped amount drains.
        let mut capped = ChunkAura::from_spots([(rich, 600_000), (poor, -5_000)]);
        let stored = capped.store(poor, balance_amount(600_000), true);
        assert_eq!(stored, 5_000);
        assert_eq!(capped.amount_at(poor), 0);
    }

    #[test]
    fn spread_refuses_below_either_floor_and_passes_on_equality() {
        // `|spot| < 500000` or `|area25 - DEFAULT| < 1000000` returns; equality passes.
        assert_eq!(spread_gate(499_999, 2_000_000), None);
        assert_eq!(spread_gate(-499_999, 0), None);
        assert_eq!(spread_gate(0, 2_000_000), None);
        // A lone 600,000 spot (area 1,600,000, deviation 600,000) does not fire.
        assert_eq!(spread_gate(600_000, 1_600_000), None);
        assert_eq!(spread_gate(600_000, 1_999_999), None);
        assert_eq!(spread_gate(-600_000, 1), None);
        assert_eq!(
            spread_gate(600_000, 2_000_000),
            Some(SpreadPlan {
                drain: true,
                to_move: 432_000,
                per_side: 72_000,
            })
        );
        assert_eq!(
            spread_gate(-600_000, 0),
            Some(SpreadPlan {
                drain: false,
                to_move: 432_000,
                per_side: 72_000,
            })
        );
        assert!(spread_gate(500_000, 2_000_000).is_some());
        assert!(spread_gate(-500_000, 0).is_some());
    }

    #[test]
    fn spread_moves_an_exact_seventy_two_percent_in_clamped_installments() {
        // Exact integer ceil(|spot| * 72 / 100): the intended total, not the
        // artefact's f32-plus-overshoot (see notes.md, upstream defects fixed).
        assert_eq!(spread_gate(500_001, 2_000_000).unwrap().to_move, 360_001);
        assert_eq!(spread_gate(999_999, 2_000_000).unwrap().to_move, 720_000);
        assert_eq!(
            spread_gate(-2_500_000, -1_500_000).unwrap().to_move,
            1_800_000
        );
        let plan = spread_gate(500_001, 2_000_000).unwrap();
        assert_eq!(plan.per_side, 60_000);
        // Six full installments, then the clamped remainder of 1.
        let mut remaining = plan.to_move;
        let mut moved_total = 0;
        for _ in 0..7 {
            let installment = spread_installment(plan.per_side, remaining);
            remaining -= installment;
            moved_total += installment;
        }
        assert_eq!(moved_total, 360_001);
        assert_eq!(remaining, 0);
        // The 0-store bound: no progress is claimed from a zero installment.
        assert_eq!(spread_installment(0, 360_001), 0);
        assert_eq!(spread_installment(60_000, 0), 0);
        assert_eq!(spread_gate(600_000, 2_000_000).unwrap().per_side, 72_000);
    }

    #[test]
    fn spread_offsets_follow_direction_order_at_fifteen_blocks() {
        // `Direction.values()` order: DOWN, UP, NORTH, SOUTH, WEST, EAST.
        assert_eq!(
            spread_offsets([980, 200, 40]),
            [
                [980, 185, 40],
                [980, 215, 40],
                [980, 200, 25],
                [980, 200, 55],
                [965, 200, 40],
                [995, 200, 40],
            ]
        );
    }

    #[test]
    fn spread_choice_takes_the_first_strict_extreme_and_skips_ineligible_offsets() {
        let areas = [
            Some(1_000_000),
            Some(1_000_000),
            Some(900_000),
            Some(900_000),
            None,
            Some(1_400_000),
        ];
        // Drain: emptiest wins; the 900,000 tie keeps the first (North).
        assert_eq!(spread_choice(&areas, true), Some(2));
        // Fill: fullest wins.
        assert_eq!(spread_choice(&areas, false), Some(5));
        let tied = [Some(1_000_000), Some(1_000_000), None, None, None, None];
        assert_eq!(spread_choice(&tied, true), Some(0));
        assert_eq!(spread_choice(&tied, false), Some(0));
        assert_eq!(spread_choice(&[None; 6], true), None);
        assert_eq!(spread_choice(&[None; 6], false), None);
    }

    #[test]
    fn spread_fizzles_a_positive_spot_at_or_beyond_the_configured_range() {
        let pos = [980, 200, 40];
        // `closerThan` is strict: exactly 150 does not count as closer.
        assert!(!spread_fizzles(pos, 72_000, Some([980 - 149, 200, 40])));
        assert!(spread_fizzles(pos, 72_000, Some([980 - 150, 200, 40])));
        assert!(spread_fizzles(pos, 72_000, Some([980 - 151, 200, 40])));
        assert!(!spread_fizzles(pos, 72_000, None));
        assert!(!spread_fizzles(pos, -72_000, Some([0, 200, 40])));
        assert!(!spread_fizzles(pos, 0, Some([0, 200, 40])));
    }

    #[test]
    fn spread_origin_is_inherited_until_absent_then_the_source_position() {
        assert_eq!(
            spread_origin_for(Some([1, 2, 3]), [980, 200, 40]),
            [1, 2, 3]
        );
        assert_eq!(spread_origin_for(None, [980, 200, 40]), [980, 200, 40]);
    }

    #[test]
    fn chunk_aura_origins_survive_persistence_and_die_with_the_spot() {
        let mut chunk = ChunkAura::from_saved([
            ([980, 200, 40], 600_000, None),
            ([980, 185, 40], 144_000, Some([980, 200, 40])),
        ]);
        assert_eq!(chunk.original_at([980, 185, 40]), Some([980, 200, 40]));
        assert_eq!(chunk.original_at([980, 200, 40]), None);
        // Setting an origin on an existing spot works once; absent spots refuse.
        assert!(chunk.set_original([980, 200, 40], [980, 200, 40]));
        assert!(!chunk.set_original([1, 2, 3], [980, 200, 40]));
        // Storing into a persisting spot keeps its origin; draining it to 0 drops both.
        chunk.store([980, 185, 40], 10, true);
        assert_eq!(chunk.original_at([980, 185, 40]), Some([980, 200, 40]));
        chunk.drain([980, 185, 40], 144_010, false);
        assert_eq!(chunk.amount_at([980, 185, 40]), 0);
        assert_eq!(chunk.original_at([980, 185, 40]), None);
    }

    #[test]
    fn spread_packing_round_trips_block_positions() {
        // `BlockPos.asLong` / `BlockPos.of`: 26-bit x, 26-bit z, 12-bit y.
        for pos in [
            [0, 0, 0],
            [980, 200, 40],
            [-400, 120, 40],
            [-1, -64, -1],
            [1_000_000, 319, -1_000_000],
        ] {
            assert_eq!(pos_of_long(pos_as_long(pos)), pos, "pos {pos:?}");
        }
        assert_eq!(pos_as_long([0, 0, 0]), 0);
    }

    #[test]
    fn spread_drain_pass_conserves_the_area_and_propagates_origins() {
        // The glue loop over one store, phase S geometry: rich 600,000 at P,
        // partner 400,000 at P+14x (radius-25 area exactly 2,000,000).
        let p = [980, 200, 40];
        let q = [994, 200, 40];
        let mut chunk = ChunkAura::from_spots([(p, 600_000), (q, 400_000)]);
        let area = DEFAULT_AURA + chunk.sum_in(p, SPREAD_AREA_RADIUS);
        assert_eq!(area, 2_000_000);
        let plan = spread_gate(chunk.amount_at(p), area).unwrap();
        let mut remaining = plan.to_move;
        let mut guard = 0;
        while remaining > 0 {
            guard += 1;
            assert!(guard <= 64, "installment loop did not terminate");
            let offsets = spread_offsets(p);
            let amounts: [Option<i32>; 6] = offsets
                .map(|offset| Some(DEFAULT_AURA + chunk.sum_in(offset, SPREAD_TARGET_RADIUS)));
            let index = spread_choice(&amounts, plan.drain).unwrap();
            let offset = offsets[index];
            let target = chunk
                .lowest_in(offset, SPREAD_TARGET_RADIUS)
                .map_or(offset, |(pos, _)| pos);
            let installment = spread_installment(plan.per_side, remaining);
            let moved = chunk.store(target, installment, true);
            assert!(moved > 0, "a zero store must break the loop, not spin");
            chunk.drain(p, moved, false);
            if chunk.amount_at(target) != 0 && chunk.original_at(target).is_none() {
                let origin = spread_origin_for(chunk.original_at(p), p);
                assert!(chunk.set_original(target, origin));
            }
            remaining -= moved;
        }
        assert_eq!(chunk.amount_at(p), 168_000);
        assert_eq!(chunk.amount_at(q), 400_000);
        assert_eq!(chunk.amount_at([980, 185, 40]), 144_000);
        assert_eq!(chunk.amount_at([980, 215, 40]), 72_000);
        assert_eq!(chunk.amount_at([980, 200, 25]), 72_000);
        assert_eq!(chunk.amount_at([980, 200, 55]), 72_000);
        assert_eq!(chunk.amount_at([965, 200, 40]), 72_000);
        assert_eq!(chunk.amount_at([995, 200, 40]), 0);
        assert_eq!(chunk.sum_in(p, SPREAD_AREA_RADIUS), 1_000_000);
        assert_eq!(chunk.count_in(p, SPREAD_AREA_RADIUS), 7);
        assert_eq!(chunk.original_at([980, 185, 40]), Some(p));
        assert_eq!(chunk.original_at([995, 200, 40]), None);
    }

    #[test]
    fn spread_fill_pass_lifts_a_debt_by_exactly_seventy_two_percent() {
        // Fill composition: -2,500,000 source, six offsets drained uncapped,
        // source stored aimForZero; recipients inherit the source as origin.
        let p = [150, 200, 40];
        let mut chunk = ChunkAura::from_spots([(p, -2_500_000)]);
        let area = DEFAULT_AURA + chunk.sum_in(p, SPREAD_AREA_RADIUS);
        assert_eq!(area, -1_500_000);
        let plan = spread_gate(chunk.amount_at(p), area).unwrap();
        assert!(!plan.drain);
        assert_eq!(plan.per_side, 300_000);
        let mut remaining = plan.to_move;
        let mut guard = 0;
        while remaining > 0 {
            guard += 1;
            assert!(guard <= 64, "installment loop did not terminate");
            let offsets = spread_offsets(p);
            let amounts: [Option<i32>; 6] = offsets
                .map(|offset| Some(DEFAULT_AURA + chunk.sum_in(offset, SPREAD_TARGET_RADIUS)));
            let index = spread_choice(&amounts, plan.drain).unwrap();
            let offset = offsets[index];
            let target = chunk
                .highest_in(offset, SPREAD_TARGET_RADIUS)
                .map_or(offset, |(pos, _)| pos);
            let installment = spread_installment(plan.per_side, remaining);
            let moved = chunk.drain(target, installment, false);
            assert!(moved > 0, "a zero drain must break the loop, not spin");
            chunk.store(p, moved, true);
            if chunk.amount_at(target) != 0 && chunk.original_at(target).is_none() {
                let origin = spread_origin_for(chunk.original_at(p), p);
                assert!(chunk.set_original(target, origin));
            }
            remaining -= moved;
        }
        assert_eq!(chunk.amount_at(p), -700_000);
        for offset in spread_offsets(p) {
            assert_eq!(chunk.amount_at(offset), -300_000, "offset {offset:?}");
            assert_eq!(chunk.original_at(offset), Some(p), "offset {offset:?}");
        }
        assert_eq!(chunk.sum_in(p, 50), -2_500_000);
    }

    #[test]
    fn the_generator_cap_allows_equality_and_refuses_overshoot() {
        // `canGenerateRightNow`: area + toAdd <= 2 * DEFAULT_AURA, allow-on-equal.
        assert_eq!(MOSS_GENERATOR_AURA, 5_000);
        assert!(can_generate(1_995_000, MOSS_GENERATOR_AURA, false));
        assert!(!can_generate(1_995_001, MOSS_GENERATOR_AURA, false));
        assert!(!can_generate(2_000_000, MOSS_GENERATOR_AURA, false));
        // A limit remover below bypasses the cap entirely.
        assert!(can_generate(2_000_000, MOSS_GENERATOR_AURA, true));
        assert!(can_generate(i32::MAX, MOSS_GENERATOR_AURA, true));
        // The addition saturates instead of overflowing.
        assert!(!can_generate(i32::MAX, MOSS_GENERATOR_AURA, false));
    }

    #[test]
    fn the_moss_generator_strips_each_mossy_variant_to_its_clean_block() {
        // The inverse of BOTANIST_PICKAXE_CONVERSIONS (ModRecipes.init at tag 41.10):
        // mossy state -> the clean default state it came from.
        for (mossy, clean) in [
            ("minecraft:mossy_cobblestone", "minecraft:cobblestone"),
            ("minecraft:mossy_stone_bricks", "minecraft:stone_bricks"),
            (
                "minecraft:mossy_cobblestone_wall",
                "minecraft:cobblestone_wall",
            ),
            (
                "minecraft:mossy_stone_brick_wall",
                "minecraft:stone_brick_wall",
            ),
        ] {
            assert_eq!(moss_conversion(mossy), Some(clean), "block {mossy}");
        }
        // Clean blocks are the pickaxe's inputs, not the generator's targets.
        assert_eq!(moss_conversion("minecraft:cobblestone"), None);
        assert_eq!(moss_conversion("minecraft:stone"), None);
        assert_eq!(moss_conversion("naturesaura:moss_generator"), None);
        assert_eq!(moss_conversion("naturesaura:generator_limit_remover"), None);
    }

    #[test]
    fn moss_targets_scan_the_range_two_cube_in_upstream_order() {
        let center = [100, 200, 100];
        let block_at = |pos: [i32; 3]| -> String {
            match pos {
                [102, 198, 98] => "minecraft:mossy_stone_bricks".to_owned(),
                [98, 200, 100] => "minecraft:mossy_cobblestone".to_owned(),
                [103, 200, 100] => "minecraft:mossy_cobblestone".to_owned(),
                [100, 197, 100] => "minecraft:mossy_cobblestone".to_owned(),
                _ => "minecraft:stone".to_owned(),
            }
        };
        // x outer, y, z inner (BlockEntityMossGenerator.tick's loops); y-3 and x+3 are out.
        assert_eq!(
            moss_targets(center, block_at),
            vec![
                ([98, 200, 100], "minecraft:cobblestone"),
                ([102, 198, 98], "minecraft:stone_bricks"),
            ]
        );
        assert_eq!(MOSS_GENERATOR_RANGE, 2);
        assert_eq!(MOSS_GENERATOR_TICKS, 20);
    }

    #[test]
    fn the_flower_generator_diminishes_by_recent_consumption_of_the_same_flower() {
        // `toAdd = max(0, 25000 - curr * 100)` (BlockEntityFlowerGenerator.tick:55-56).
        assert_eq!(FLOWER_GENERATOR_AURA, 25_000);
        assert_eq!(flower_diminished(0), 25_000);
        assert_eq!(flower_diminished(5), 24_500);
        assert_eq!(flower_diminished(249), 100);
        assert_eq!(
            flower_diminished(250),
            0,
            "curr reaches addAmount/100 exactly"
        );
        assert_eq!(flower_diminished(251), 0, "clamped at 0, never negative");
        assert_eq!(
            flower_diminished(i32::MAX),
            0,
            "the multiplication saturates"
        );
    }

    #[test]
    fn the_flower_cap_allows_the_tuned_area_and_refuses_the_cap_without_a_remover() {
        // The brief's tuning point: 1,975,000 + 25,000 lands exactly on the cap.
        assert!(can_generate(1_975_000, flower_diminished(0), false));
        assert!(!can_generate(1_975_001, flower_diminished(0), false));
        assert!(!can_generate(2_000_000, flower_diminished(0), false));
        // A limit remover below bypasses the cap for the diminished amount too.
        assert!(can_generate(2_000_000, flower_diminished(0), true));
        assert!(can_generate(2_000_000, flower_diminished(5), true));
        assert!(!can_generate(2_000_000, flower_diminished(5), false));
    }

    #[test]
    fn consuming_a_flower_decays_the_others_and_adds_five_to_the_chosen_one() {
        // Upstream (:66-73), after the gate: every other entry decrements when
        // positive, then the chosen flower's entry gains 5 — even at toAdd 0.
        let mut consumed = FlowerConsumed::from_entries([
            ("minecraft:poppy".to_owned(), 5),
            ("minecraft:dandelion".to_owned(), 0),
            ("minecraft:oxeye_daisy".to_owned(), 1),
        ]);
        assert_eq!(consumed.amount_of("minecraft:poppy"), 5);
        assert_eq!(consumed.consume("minecraft:poppy"), 24_500);
        assert_eq!(consumed.amount_of("minecraft:poppy"), 10, "5 + 5");
        assert_eq!(
            consumed.amount_of("minecraft:dandelion"),
            0,
            "an entry at 0 floors there and stays in the map"
        );
        assert_eq!(
            consumed.amount_of("minecraft:oxeye_daisy"),
            0,
            "1 decays to 0"
        );
        assert_eq!(
            consumed.consume("minecraft:poppy"),
            24_000,
            "curr is now 10"
        );
        // A flower never consumed before starts at 0 (computeIfAbsent), full amount.
        assert_eq!(consumed.consume("minecraft:blue_orchid"), 25_000);
        assert_eq!(consumed.amount_of("minecraft:blue_orchid"), 5);
        assert_eq!(
            consumed.amount_of("minecraft:poppy"),
            14,
            "decayed once more"
        );
        // At curr 250 the amount is 0, but the bookkeeping still runs.
        let mut spent = FlowerConsumed::from_entries([("minecraft:poppy".to_owned(), 250)]);
        assert_eq!(spent.consume("minecraft:poppy"), 0);
        assert_eq!(spent.amount_of("minecraft:poppy"), 255);
    }

    #[test]
    fn flower_generator_constants_and_saved_entries_round_trip() {
        assert_eq!(FLOWER_GENERATOR_RANGE, 3);
        assert_eq!(FLOWER_GENERATOR_Y_RANGE, 1);
        assert_eq!(FLOWER_GENERATOR_TICKS, 10);
        assert_eq!(SMALL_FLOWERS_TAG, "minecraft:small_flowers");
        assert_eq!(FLOWER_DIMINISH_PER_RECENT, 100);
        assert_eq!(FLOWER_RECENT_STEP, 5);
        // The persisted form (writeNBT:100-116) keys by block id; entries come
        // back in a stable order for saving.
        let consumed = FlowerConsumed::from_entries([
            ("minecraft:poppy".to_owned(), 10),
            ("minecraft:dandelion".to_owned(), 0),
        ]);
        let saved: Vec<(&str, i32)> = consumed.entries().collect();
        assert_eq!(
            saved,
            vec![("minecraft:dandelion", 0), ("minecraft:poppy", 10)]
        );
        assert!(FlowerConsumed::new().entries().next().is_none());
    }

    #[test]
    fn flower_targets_scan_range_three_by_one_in_upstream_order() {
        let center = [100, 200, 100];
        let probe = |pos: [i32; 3]| -> (String, bool) {
            match pos {
                [97, 199, 103] => ("minecraft:poppy".to_owned(), true),
                [97, 201, 97] => ("minecraft:dandelion".to_owned(), true),
                [103, 200, 100] => ("minecraft:oxeye_daisy".to_owned(), true),
                // y +2 and x +4 are outside the -1..=1 / -3..=3 box, even tagged.
                [100, 202, 100] => ("minecraft:poppy".to_owned(), true),
                [104, 200, 100] => ("minecraft:poppy".to_owned(), true),
                [100, 199, 96] => ("minecraft:poppy".to_owned(), true),
                // Inside the box but not in minecraft:small_flowers.
                [98, 200, 100] => ("minecraft:stone".to_owned(), false),
                _ => ("minecraft:air".to_owned(), false),
            }
        };
        // x outer, then y (-1..=1), then z (-3..=3): BlockEntityFlowerGenerator.tick:37-45.
        assert_eq!(
            flower_targets(center, probe),
            vec![
                ([97, 199, 103], "minecraft:poppy".to_owned()),
                ([97, 201, 97], "minecraft:dandelion".to_owned()),
                ([103, 200, 100], "minecraft:oxeye_daisy".to_owned()),
            ]
        );
    }

    // ------------------------------------------------------------------
    // The oak generator (`BlockEntityOakGenerator`)
    // ------------------------------------------------------------------

    #[test]
    fn a_fancy_oak_growth_is_downgraded_to_the_plain_feature() {
        assert_eq!(OAK_GENERATOR_AURA, 100_000);
        assert_eq!(OAK_GENERATOR_RADIUS, 10);
        assert_eq!(LOGS_TAG, "minecraft:logs");
        assert_eq!(
            oak_replacement("minecraft:fancy_oak"),
            Some("minecraft:oak")
        );
        assert_eq!(
            oak_replacement("minecraft:fancy_oak_bees"),
            Some("minecraft:oak")
        );
        assert_eq!(
            oak_replacement("minecraft:fancy_oak_bees_002"),
            Some("minecraft:oak_bees_002")
        );
        assert_eq!(
            oak_replacement("minecraft:fancy_oak_bees_0002"),
            Some("minecraft:oak_bees_0002")
        );
        assert_eq!(
            oak_replacement("minecraft:fancy_oak_bees_005"),
            Some("minecraft:oak_bees_005")
        );
        // Plain, mega and other trees are never scheduled or replaced.
        assert_eq!(oak_replacement("minecraft:oak"), None);
        assert_eq!(oak_replacement("minecraft:oak_bees_005"), None);
        assert_eq!(oak_replacement("minecraft:dark_oak"), None);
        assert_eq!(oak_replacement("minecraft:spruce"), None);
        assert_eq!(oak_replacement(""), None);
    }

    #[test]
    fn the_oak_cap_allows_the_tuned_area_and_refuses_the_cap_without_a_remover() {
        assert!(can_generate(1_900_000, OAK_GENERATOR_AURA, false));
        assert!(!can_generate(1_900_001, OAK_GENERATOR_AURA, false));
        assert!(!can_generate(2_000_000, OAK_GENERATOR_AURA, false));
        assert!(can_generate(2_000_000, OAK_GENERATOR_AURA, true));
    }

    #[test]
    fn only_vanilla_sapling_blocks_can_schedule_a_big_tree() {
        for sapling in [
            "minecraft:oak_sapling",
            "minecraft:spruce_sapling",
            "minecraft:birch_sapling",
            "minecraft:jungle_sapling",
            "minecraft:acacia_sapling",
            "minecraft:dark_oak_sapling",
            "minecraft:cherry_sapling",
            "minecraft:pale_oak_sapling",
            "minecraft:mangrove_propagule",
            "minecraft:azalea",
            "minecraft:flowering_azalea",
        ] {
            assert!(is_sapling_block(sapling), "{sapling}");
        }
        for not_sapling in [
            "minecraft:oak_log",
            "minecraft:stone",
            "minecraft:air",
            "minecraft:red_mushroom",
            "naturesaura:oak_generator",
            "",
        ] {
            assert!(!is_sapling_block(not_sapling), "{not_sapling}");
        }
    }

    #[test]
    fn the_oak_search_finds_the_first_generator_in_the_radius_ten_sphere() {
        let center = [100, 200, 100];
        // Two generators inside the sphere: the scan (x outer, then y, then
        // z) reaches [90, 200, 100] first. One at distance 11 along x and
        // one at [100, 211, 100] (distSq 121) are outside the sphere.
        let probe = |pos: [i32; 3]| match pos {
            [90, 200, 100] | [100, 200, 90] => "naturesaura:oak_generator".to_owned(),
            [111, 200, 100] | [100, 211, 100] => "naturesaura:oak_generator".to_owned(),
            _ => "minecraft:air".to_owned(),
        };
        assert_eq!(oak_generator_search(center, probe), Some([90, 200, 100]));
        let none_probe = |_pos: [i32; 3]| "minecraft:stone".to_owned();
        assert_eq!(oak_generator_search(center, none_probe), None);
    }

    #[test]
    fn breathless_fires_only_below_zero_with_dist_and_amp_from_the_area() {
        // Phase T's tune: spot -2,500,000, radius-50 area -1,500,000.
        assert_eq!(
            breathless(-2_500_000, -1_500_000),
            Some(Breathless { dist: 30, amp: 0 })
        );
        // The gate is the spot's sign and the area's sign, nothing else: a
        // shallow negative spot over a deep area still fires.
        assert_eq!(
            breathless(-1, -1_500_000),
            Some(Breathless { dist: 30, amp: 0 })
        );
        for (spot, area) in [
            (0, -1_500_000),
            (100_000, -1_500_000),
            (-2_500_000, 1),
            (-2_500_000, 0),
            (-2_500_000, -499_999),
        ] {
            assert_eq!(breathless(spot, area), None, "spot {spot}, area {area}");
        }
        // dist floor: |area| / 50000 reaches 10 exactly at -500,000.
        assert_eq!(
            breathless(-500_000, -500_000),
            Some(Breathless { dist: 10, amp: 0 })
        );
        // amp steps each 2,500,000 of area debt; dist caps at 75 from 3,750,000.
        assert_eq!(
            breathless(-1, -2_500_000),
            Some(Breathless { dist: 50, amp: 1 })
        );
        assert_eq!(
            breathless(-1, -5_000_000),
            Some(Breathless { dist: 75, amp: 2 })
        );
        assert_eq!(
            breathless(-1, -7_500_000),
            Some(Breathless { dist: 75, amp: 3 })
        );
        assert_eq!(
            breathless(-1, i32::MIN),
            Some(Breathless { dist: 75, amp: 3 })
        );
        assert_eq!(BREATHLESS_RADIUS, 50);
        assert_eq!(BREATHLESS_DURATION, 300);
        assert_eq!(BREATHLESS_TICKS, 100);
    }

    #[test]
    fn breathless_is_due_every_hundred_ticks() {
        for tick in [0_i64, 100, 200, 1_000] {
            assert!(breathless_due(tick), "tick {tick}");
        }
        for tick in [1_i64, 20, 99, 101, 250] {
            assert!(!breathless_due(tick), "tick {tick}");
        }
    }

    #[test]
    fn breathless_tick_acts_on_the_java_shifted_period_with_a_coin() {
        // `200 >> amplifier` with Java's masked shift distance (preserved
        // quirk: amplifier 32 shifts by 0 again, 8..31 divide to 0).
        for (amplifier, period) in [
            (0, 200),
            (1, 100),
            (2, 50),
            (3, 25),
            (7, 1),
            (8, 0),
            (32, 200),
        ] {
            assert_eq!(breathless_tick_mod(amplifier), period, "amp {amplifier}");
        }
        assert!(breathless_should_tick(200, 0, true));
        assert!(!breathless_should_tick(200, 0, false));
        assert!(!breathless_should_tick(199, 0, true));
        assert!(breathless_should_tick(100, 1, true));
        assert!(breathless_should_tick(25, 3, true));
        assert!(!breathless_should_tick(26, 3, true));
        assert!(!breathless_should_tick(200, 8, true));
        assert!(breathless_should_tick(0, 0, true));
    }

    #[test]
    fn explosion_fires_only_at_a_deep_negative_area_with_the_java_strength_dist_and_chance_rules() {
        // Threshold: spot >= 0 or area > -5,000,000 refuses; equality passes.
        assert_eq!(explosion(0, -28_000_000, true), None);
        assert_eq!(explosion(1, -28_000_000, true), None);
        assert_eq!(explosion(-1, -4_999_999, true), None);
        // At exactly -5,000,000: chance = 140 - 25 = 115, so the coin decides;
        // strength = 1, dist = clamp(25, 25, 100) = 25.
        assert_eq!(explosion(-1, -5_000_000, false), None);
        assert_eq!(
            explosion(-1, -5_000_000, true),
            Some(Explosion {
                strength: 1.0,
                dist: 25,
            })
        );
        // Strength steps: one per 5,000,000 of area debt; dist one per 200,000.
        assert_eq!(
            explosion(-1, -10_000_000, true),
            Some(Explosion {
                strength: 2.0,
                dist: 50,
            })
        );
        assert_eq!(
            explosion(-1, -12_500_000, true),
            Some(Explosion {
                strength: 2.5,
                dist: 62,
            })
        );
        // chance == 3 at -27,600,000 (140 - 138): the coin still decides.
        assert_eq!(explosion(-1, -27_600_000, false), None);
        assert_eq!(
            explosion(-1, -27_600_000, true),
            Some(Explosion {
                strength: 5.0,
                dist: 100,
            })
        );
        // chance == 1 at -27,800,000 (140 - 139): `chance > 1` is false, so
        // the pass always fires whatever the coin did.
        assert_eq!(
            explosion(-1, -27_800_000, false),
            Some(Explosion {
                strength: 5.0,
                dist: 100,
            })
        );
        // chance == 0 at the phase-U tune (spot -29,000,000, area -28,000,000):
        // always fires, strength capped at 5, dist clamped at 100.
        assert_eq!(
            explosion(-29_000_000, -28_000_000, false),
            Some(Explosion {
                strength: 5.0,
                dist: 100,
            })
        );
        // The deepest possible area: strength/dist still cap, no abs overflow.
        assert_eq!(
            explosion(-1, i32::MIN, false),
            Some(Explosion {
                strength: 5.0,
                dist: 100,
            })
        );
        assert_eq!(EXPLOSION_RADIUS, 85);
        assert_eq!(EXPLOSION_AREA_FLOOR, -5_000_000);
        assert_eq!(EXPLOSION_TICKS, 40);
    }

    #[test]
    fn explosion_is_due_every_forty_ticks() {
        for tick in [0_i64, 40, 80, 200, 1_000] {
            assert!(explosion_due(tick), "tick {tick}");
        }
        for tick in [1_i64, 20, 39, 41, 99] {
            assert!(!explosion_due(tick), "tick {tick}");
        }
    }

    #[test]
    fn explosion_target_is_the_spot_column_when_the_surface_is_within_dist() {
        let params = Explosion {
            strength: 5.0,
            dist: 25,
        };
        let pos = [1180, 200, 40];
        // The deterministic centre is the spot column at the surface height
        // (grass-die spot-first precedent); the reach check is upstream's
        // `chosenPos.distSqr(pos) <= dist * dist` over all three axes.
        assert_eq!(explosion_target(pos, 200, &params), Some([1180, 200, 40]));
        assert_eq!(explosion_target(pos, 210, &params), Some([1180, 210, 40]));
        assert_eq!(explosion_target(pos, 225, &params), Some([1180, 225, 40]));
        assert_eq!(explosion_target(pos, 226, &params), None);
        let wide = Explosion {
            strength: 5.0,
            dist: 100,
        };
        assert_eq!(explosion_target(pos, 120, &wide), Some([1180, 120, 40]));
        assert_eq!(explosion_target(pos, 99, &wide), None);
    }

    #[test]
    fn the_oak_queue_drains_one_generators_trees_in_fifo_order() {
        let mut queue = OakQueue::new();
        let own = [100, 200, 100];
        let other = [120, 200, 100];
        queue.push(own, [101, 200, 100]);
        queue.push(other, [121, 200, 100]);
        queue.push(own, [102, 200, 100]);
        assert_eq!(queue.take_for(own), vec![[101, 200, 100], [102, 200, 100]]);
        // Drained entries are gone, the other generator's stay queued.
        assert!(queue.take_for(own).is_empty());
        assert_eq!(queue.take_for(other), vec![[121, 200, 100]]);
        assert!(queue.take_for(other).is_empty());
    }

    #[test]
    fn anger_fires_only_below_zero_with_dist_from_the_radius_50_area() {
        // The phase-V tune: spot -2,500,000, radius-50 area -1,500,000.
        assert_eq!(anger(-2_500_000, -1_500_000), Some(Anger { dist: 30 }));
        // A non-negative spot or a positive area refuses (calcValues).
        assert_eq!(anger(0, -1_500_000), None);
        assert_eq!(anger(1, -1_500_000), None);
        assert_eq!(anger(-1, 1), None);
        // An area of exactly 0 passes the sign test, then refuses on dist;
        // the floor is dist 10 at |area| 500,000 exactly.
        assert_eq!(anger(-1, 0), None);
        assert_eq!(anger(-1, -499_999), None);
        assert_eq!(anger(-1, -500_000), Some(Anger { dist: 10 }));
        // The reach caps at 75, and i32::MIN cannot overflow the magnitude.
        assert_eq!(anger(-1, -3_750_000), Some(Anger { dist: 75 }));
        assert_eq!(anger(-1, -10_000_000), Some(Anger { dist: 75 }));
        assert_eq!(anger(-1, i32::MIN), Some(Anger { dist: 75 }));
        assert_eq!(ANGER_RADIUS, 50);
        assert_eq!(ANGER_MIN_DIST, 10);
        assert_eq!(ANGER_MAX_DIST, 75);
        assert_eq!(ANGER_TICKS, 100);
        assert_eq!(ANGER_PLAYER_RANGE, 25);
    }

    #[test]
    fn anger_is_due_every_hundred_ticks() {
        for tick in [0_i64, 100, 200, 1_000] {
            assert!(anger_due(tick), "tick {tick}");
        }
        for tick in [1_i64, 40, 99, 101] {
            assert!(!anger_due(tick), "tick {tick}");
        }
    }

    #[test]
    fn anger_targets_the_six_vanilla_neutral_mob_species() {
        for id in [
            "minecraft:bee",
            "minecraft:wolf",
            "minecraft:iron_golem",
            "minecraft:polar_bear",
            "minecraft:enderman",
            "minecraft:zombified_piglin",
        ] {
            assert!(is_neutral_mob(id), "{id} is a NeutralMob");
        }
        // Brain-backed piglins are not NeutralMobs, and neither are the
        // mobs the earlier effects scanned (cows, spiders).
        for id in [
            "minecraft:cow",
            "minecraft:piglin",
            "minecraft:piglin_brute",
            "minecraft:spider",
            "minecraft:zombie",
            "minecraft:player",
        ] {
            assert!(!is_neutral_mob(id), "{id} is no NeutralMob");
        }
    }

    #[test]
    fn anger_target_player_is_the_nearest_player_within_25() {
        let mob = [100.5, 200.0, 40.5];
        // Two players in range: the nearer wins (getNearestPlayer).
        let players = [[120.5, 200.0, 40.5], [108.5, 200.0, 40.5]];
        assert_eq!(anger_target_player(mob, &players), Some(1));
        // Exactly 25 blocks passes; 26 does not.
        assert_eq!(anger_target_player(mob, &[[125.5, 200.0, 40.5]]), Some(0));
        assert_eq!(anger_target_player(mob, &[[126.5, 200.0, 40.5]]), None);
        // Vertical distance counts too (squared distance over all axes).
        assert_eq!(anger_target_player(mob, &[[100.5, 226.0, 40.5]]), None);
        assert_eq!(anger_target_player(mob, &[]), None);
    }

    #[test]
    fn replenishing_drains_passively_up_to_the_passive_cap_the_debt_and_the_stored_aura() {
        // The phase-W tune: spot -2,500,000, a full 2,000-aura container.
        assert_eq!(replenish_drain(-2_500_000, 2_000), Some(500));
        // The debt caps the drain (`drainAuraPassively(-spot)` through `min(500, amount)`).
        assert_eq!(replenish_drain(-300, 2_000), Some(300));
        assert_eq!(replenish_drain(-1, 2_000), Some(1));
        // An emptier container caps it too (`BasicAuraContainer.drainAura`).
        assert_eq!(replenish_drain(-2_500_000, 200), Some(200));
        // A non-negative spot or an empty/negative stored amount drains nothing.
        assert_eq!(replenish_drain(0, 2_000), None);
        assert_eq!(replenish_drain(5, 2_000), None);
        assert_eq!(replenish_drain(-2_500_000, 0), None);
        assert_eq!(replenish_drain(-2_500_000, -50), None);
        // `i32::MIN` cannot overflow the debt magnitude.
        assert_eq!(replenish_drain(i32::MIN, 2_000), Some(500));
        assert_eq!(REPLENISH_RADIUS, 25);
        assert_eq!(REPLENISH_PASSIVE, 500);
        assert_eq!(ANCIENT_LEAVES_AURA, 2_000);
    }

    #[test]
    fn replenishing_picks_the_nearest_drainable_leaves_inside_the_sphere() {
        let spot = [2080, 200, 40];
        // The leaves on the spot itself drain the passive cap.
        assert_eq!(
            replenish_pick(spot, -2_500_000, &[([2080, 200, 40], 2_000)]),
            Some(Replenish {
                pos: [2080, 200, 40],
                drained: 500,
                remaining: 1_500,
            })
        );
        // The nearest drainable candidate wins; the sphere is distSqr <= 25*25:
        // (2100,200,50) is about 22 away, (2106,200,40) is 26 away and never picked.
        assert_eq!(
            replenish_pick(
                spot,
                -2_500_000,
                &[
                    ([2100, 200, 50], 2_000),
                    ([2090, 200, 40], 2_000),
                    ([2106, 200, 40], 2_000),
                ]
            ),
            Some(Replenish {
                pos: [2090, 200, 40],
                drained: 500,
                remaining: 1_500,
            })
        );
        // Exactly 25 blocks on an axis still counts.
        assert_eq!(
            replenish_pick(spot, -2_500_000, &[([2105, 200, 40], 300)]),
            Some(Replenish {
                pos: [2105, 200, 40],
                drained: 300,
                remaining: 0,
            })
        );
        assert_eq!(
            replenish_pick(spot, -2_500_000, &[([2080, 226, 40], 2_000)]),
            None
        );
        // An empty nearest candidate is skipped for the next drainable one.
        assert_eq!(
            replenish_pick(
                spot,
                -2_500_000,
                &[([2080, 200, 40], 0), ([2090, 200, 40], 2_000)]
            ),
            Some(Replenish {
                pos: [2090, 200, 40],
                drained: 500,
                remaining: 1_500,
            })
        );
        // Equidistant candidates break by position order (west before east).
        assert_eq!(
            replenish_pick(
                spot,
                -2_500_000,
                &[([2090, 200, 40], 2_000), ([2070, 200, 40], 2_000)]
            ),
            Some(Replenish {
                pos: [2070, 200, 40],
                drained: 500,
                remaining: 1_500,
            })
        );
        assert_eq!(replenish_pick(spot, -2_500_000, &[]), None);
        assert_eq!(
            replenish_pick(spot, -2_500_000, &[([2080, 200, 40], 0)]),
            None
        );
        // The debt caps the pick (`drainAuraPassively(-spot)`), and a
        // non-negative spot picks nothing however full the container is.
        assert_eq!(
            replenish_pick(spot, -300, &[([2080, 200, 40], 2_000)]),
            Some(Replenish {
                pos: [2080, 200, 40],
                drained: 300,
                remaining: 1_700,
            })
        );
        assert_eq!(replenish_pick(spot, 0, &[([2080, 200, 40], 2_000)]), None);
    }

    #[test]
    fn cache_recharge_fires_only_at_a_rich_spot_in_a_rich_area() {
        // The phase-X tune: a lone 600,000 spot (radius-20 area 1,600,000, count 1)
        // gives dist = clamp(1600000/3500, 3, 15) = 15 and
        // amount = ceil(1600000/250/1) = 6400.
        assert_eq!(
            cache_recharge(600_000, 1_600_000, 1),
            Some(CacheRecharge {
                dist: 15,
                amount: 6_400,
            })
        );
        // The spot floor is strict below 100,000 and passes at exactly it
        // (`spot < 100000` returns).
        assert_eq!(cache_recharge(99_999, 1_600_000, 1), None);
        assert_eq!(
            cache_recharge(100_000, 1_600_000, 1),
            Some(CacheRecharge {
                dist: 15,
                amount: 6_400,
            })
        );
        // The area floor is strict below 1,500,000 and passes at exactly it
        // (`aura < 1500000` returns); at the floor the amount is 6000 and the
        // reach is already clamped (1500000/3500 = 428, above the cap of 15).
        assert_eq!(cache_recharge(600_000, 1_499_999, 1), None);
        assert_eq!(
            cache_recharge(600_000, 1_500_000, 1),
            Some(CacheRecharge {
                dist: 15,
                amount: 6_000,
            })
        );
        // The spot count dilutes the amount (`ceil(aura/250/spotCount)`), with the
        // ceil rounding up a remainder.
        assert_eq!(
            cache_recharge(600_000, 1_600_000, 4),
            Some(CacheRecharge {
                dist: 15,
                amount: 1_600,
            })
        );
        assert_eq!(
            cache_recharge(600_000, 1_600_000, 3),
            Some(CacheRecharge {
                dist: 15,
                amount: 2_134,
            })
        );
        assert_eq!(
            cache_recharge(600_000, 1_600_001, 1),
            Some(CacheRecharge {
                dist: 15,
                amount: 6_401,
            })
        );
        // No spot in the radius cannot fire (the effect spot itself is in radius
        // whenever a spot fires it, so a zero count is a defensive refusal).
        assert_eq!(cache_recharge(600_000, 1_600_000, 0), None);
        assert_eq!(CACHE_RECHARGE_RADIUS, 20);
        assert_eq!(CACHE_RECHARGE_MIN_SPOT, 100_000);
        assert_eq!(CACHE_RECHARGE_MIN_AREA, 1_500_000);
        assert_eq!(CACHE_RECHARGE_MAX_DIST, 15);
    }

    #[test]
    fn cache_store_moves_only_what_fits_and_refuses_a_full_container() {
        // An empty cache takes the whole amount.
        assert_eq!(cache_store(0, 6_400), Some(6_400));
        // A nearly full cache takes only the space left (`ItemAuraContainer.storeAura`'s
        // min): the moved amount is 100 here, which is what the port drains from the
        // spot — upstream drains the full requested amount and destroys the rest
        // (recorded defect in notes.md).
        assert_eq!(cache_store(399_900, 6_400), Some(400_000));
        assert_eq!(
            cache_store(399_900, 6_400).map(|new| new - 399_900),
            Some(100)
        );
        // A full cache stores nothing: the simulate insert answers false upstream,
        // so no aura moves and the spot is not drained.
        assert_eq!(cache_store(400_000, 6_400), None);
        assert_eq!(cache_store(0, 0), None);
        assert_eq!(cache_store(50, -1), None);
        assert_eq!(AURA_CACHE_MAX_AURA, 400_000);
    }

    #[test]
    fn cache_pick_takes_the_first_container_in_slot_order() {
        // `Helper.getEquippedItem`: the first inventory slot holding a container
        // capability wins (the Curios-first branch has no surface at the pin).
        assert_eq!(
            cache_pick(&[(0, false, 0), (3, true, 0), (40, true, 50)]),
            Some((3, 0))
        );
        // A full container is still the pick; cache_store is what refuses it.
        assert_eq!(cache_pick(&[(36, true, 400_000)]), Some((36, 400_000)));
        assert_eq!(cache_pick(&[(0, false, 0)]), None);
        assert_eq!(cache_pick(&[]), None);
    }

    #[test]
    fn cache_repairs_armor_in_any_slot_and_tools_only_when_selected() {
        // `ModRegistry.registerCapabilities`: armour is
        // `Helper.makeRechargeProvider(false)`, tools `makeRechargeProvider(true)`;
        // `Helper.rechargeAuraItem` needs damage and the whole 300 in the cache.
        assert_eq!(CACHE_RECHARGE_COST, 300);
        assert_eq!(
            recharge_rule("naturesaura:infused_iron_pickaxe"),
            Some(true)
        );
        assert_eq!(recharge_rule("naturesaura:aura_cache"), None);
        assert_eq!(recharge_rule("minecraft:iron_pickaxe"), None);
        let armor = RechargeTarget {
            slot: 36,
            damage: 5,
            needs_selected: false,
        };
        assert_eq!(
            cache_repair(600, armor, None),
            Some(CacheRepair {
                stored_after: 300,
                damage_after: 4
            })
        );
        let tool = RechargeTarget {
            slot: 5,
            damage: 5,
            needs_selected: true,
        };
        // The provider answers false for an unselected tool.
        assert_eq!(cache_repair(600, tool, None), None);
        assert_eq!(cache_repair(600, tool, Some(0)), None);
        assert_eq!(
            cache_repair(600, tool, Some(5)),
            Some(CacheRepair {
                stored_after: 300,
                damage_after: 4
            })
        );
    }

    #[test]
    fn cache_repairs_nothing_without_damage_or_the_whole_cost() {
        let undamaged = RechargeTarget {
            slot: 0,
            damage: 0,
            needs_selected: false,
        };
        assert_eq!(cache_repair(600, undamaged, None), None);
        // `drainAura(300, true) >= 300`: exactly 300 passes, 299 does not.
        let damaged = RechargeTarget {
            slot: 0,
            damage: 3,
            needs_selected: false,
        };
        assert_eq!(cache_repair(299, damaged, None), None);
        assert_eq!(
            cache_repair(300, damaged, None),
            Some(CacheRepair {
                stored_after: 0,
                damage_after: 2
            })
        );
        // An empty cache answers nothing (the tick returns on stored <= 0).
        assert_eq!(cache_repair(0, damaged, None), None);
        assert_eq!(cache_repair(-5, damaged, None), None);
    }

    #[test]
    fn cache_repairs_one_target_per_tick_in_slot_order() {
        // The scan breaks after the first successful recharge, so the second
        // damaged target keeps its damage until the next tick.
        let targets = [
            RechargeTarget {
                slot: 2,
                damage: 0,
                needs_selected: false,
            },
            RechargeTarget {
                slot: 5,
                damage: 4,
                needs_selected: true,
            },
            RechargeTarget {
                slot: 36,
                damage: 7,
                needs_selected: false,
            },
        ];
        // Slot 5 is a tool and slot 36 armour: unselected, the armour answers.
        assert_eq!(
            cache_repair_pick(600, &targets, Some(0)),
            Some((
                targets[2],
                CacheRepair {
                    stored_after: 300,
                    damage_after: 6
                }
            ))
        );
        // Selecting slot 5 makes the tool answer before the armour.
        assert_eq!(
            cache_repair_pick(600, &targets, Some(5)),
            Some((
                targets[1],
                CacheRepair {
                    stored_after: 300,
                    damage_after: 3
                }
            ))
        );
        // No selection surface: only the armour answers.
        assert_eq!(
            cache_repair_pick(600, &targets, None),
            Some((
                targets[2],
                CacheRepair {
                    stored_after: 300,
                    damage_after: 6
                }
            ))
        );
        // Nothing damaged: nothing is picked.
        assert_eq!(cache_repair_pick(600, &targets[..1], Some(0)), None);
        // An empty cache never picks, even with a damaged target.
        assert_eq!(cache_repair_pick(0, &targets[2..], Some(0)), None);
    }

    #[test]
    fn powder_active_only_inside_the_inflated_range_and_candidate_window() {
        // `InternalHooks.isEffectPowderActive`: the eye position must lie in the
        // block's radius-64 candidate box, and the checked point (block centre)
        // inside the eye box inflated by the powder's amount (its stack count).
        let mut store = PowderStore::new();
        store.upsert(PowderEntry {
            uuid: 7,
            effect: "naturesaura:plant_boost".to_owned(),
            eye: [100.5, 201.85, 40.5],
            amount: 30,
        });
        // The plant under the inhibitor: centre inside eye +/- 30 on every axis.
        assert!(store.active("naturesaura:plant_boost", [100, 200, 40]));
        // 31 blocks east of the eye the inflated box has ended.
        assert!(!store.active("naturesaura:plant_boost", [132, 200, 40]));
        // Another effect's powder never inhibits this one.
        assert!(!store.active("naturesaura:cache_recharge", [100, 200, 40]));
        // A huge amount still loses to the radius-64 candidate window: the eye
        // is 100 blocks from this plant, outside AABB(pos).inflate(64), so the
        // bounds are never consulted.
        let mut far = PowderStore::new();
        far.upsert(PowderEntry {
            uuid: 8,
            effect: "naturesaura:plant_boost".to_owned(),
            eye: [200.5, 201.85, 40.5],
            amount: 500,
        });
        assert!(!far.active("naturesaura:plant_boost", [100, 200, 40]));
        assert_eq!(POWDER_CANDIDATE_RANGE, 64.0);
    }

    #[test]
    fn powder_store_upsert_replaces_by_uuid_and_remove_clears_it() {
        // `EntityEffectInhibitor.updatePowderListStatus`: one entry per carrier,
        // refreshed with its (possibly moved) eye position every tick and taken
        // out when the carrier leaves. The port keys the entry by the carrier's
        // uuid where upstream matches the old eye position.
        let mut store = PowderStore::new();
        store.upsert(PowderEntry {
            uuid: 9,
            effect: "naturesaura:plant_boost".to_owned(),
            eye: [100.5, 201.85, 40.5],
            amount: 30,
        });
        store.upsert(PowderEntry {
            uuid: 9,
            effect: "naturesaura:plant_boost".to_owned(),
            eye: [300.5, 201.85, 40.5],
            amount: 30,
        });
        assert_eq!(store.entries().len(), 1);
        assert!(!store.active("naturesaura:plant_boost", [100, 200, 40]));
        assert!(store.active("naturesaura:plant_boost", [300, 200, 40]));
        assert!(store.remove(9));
        assert!(!store.remove(9));
        assert!(store.entries().is_empty());
        assert!(!store.active("naturesaura:plant_boost", [300, 200, 40]));
    }

    #[test]
    fn the_five_powder_effects_are_the_registered_set() {
        // `DrainSpotEffects.init` registers exactly five powders
        // (`NaturesAuraAPI.EFFECT_POWDERS`); the component accepts these ids and
        // no others is promised.
        assert_eq!(
            POWDER_EFFECTS,
            [
                "naturesaura:plant_boost",
                "naturesaura:cache_recharge",
                "naturesaura:animal",
                "naturesaura:ore_spawn",
                "naturesaura:nether_grass",
            ]
        );
        assert_eq!(POWDER_CANDIDATE_RANGE, 64.0);
    }

    #[test]
    fn animal_hatch_gate_fires_only_at_a_positive_spot_over_the_radius_30_floor() {
        // `AnimalEffect.calcValues`: spot <= 0 refuses (strictly positive,
        // unlike the >= floors of the other positive effects); the signed
        // radius-30 area must reach 1,500,000 (equality passes).
        // Phase Z tune: a lone 600,000 spot -> area 1,600,000, count 1,
        // dist = clamp(1600000/150000, 5, 35) = 10.
        assert_eq!(
            animal(600_000, 1_600_000, 1),
            Some(Animal {
                dist: 10,
                chance: 4
            })
        );
        assert_eq!(animal(0, 1_600_000, 1), None);
        assert_eq!(animal(-1, 1_600_000, 1), None);
        assert_eq!(animal(600_000, 1_499_999, 1), None);
        assert_eq!(animal(600_000, -2_000_000, 1), None);
        // At exactly the floor: dist = 1500000/150000 = 10 pre-clamp,
        // chance = ceil(1500000/500000/1) = 3.
        assert_eq!(
            animal(1, 1_500_000, 1),
            Some(Animal {
                dist: 10,
                chance: 3
            })
        );
        // The dist cap: area 10,500,000 -> 70 pre-clamp, capped at 35;
        // chance = ceil(10500000/500000) = 21.
        assert_eq!(
            animal(600_000, 10_500_000, 1),
            Some(Animal {
                dist: 35,
                chance: 21
            })
        );
        // The chance cap and the count dilution:
        // ceil(30000000/500000/1) = 60 -> capped 50.
        assert_eq!(animal(600_000, 30_000_000, 1).map(|a| a.chance), Some(50));
        // ceil(1500000/500000/4) = ceil(0.75) = 1.
        assert_eq!(animal(600_000, 1_500_000, 4).map(|a| a.chance), Some(1));
        assert_eq!(animal(600_000, 1_600_000, 0), None);
        assert_eq!(ANIMAL_RADIUS, 30);
        assert_eq!(ANIMAL_MIN_AREA, 1_500_000);
        assert_eq!(ANIMAL_MAX_DIST, 35);
    }

    #[test]
    fn animal_hatch_is_due_every_200_ticks_and_costs_what_the_artefact_costs() {
        // `update`: gameTime % 200 gate; the hatch drains exactly 2000 from
        // the highest spot in radius 35 of the item; at/over 200 animals in
        // the box the whole update returns; a chicken hatched by
        // setAge(-24000) starts its life at exactly -24000.
        assert!(animal_due(200));
        assert!(animal_due(400));
        assert!(!animal_due(199));
        assert!(!animal_due(201));
        assert!(!animal_due(20));
        assert_eq!(ANIMAL_TICKS, 200);
        assert_eq!(ANIMAL_HATCH_COST, 2_000);
        assert_eq!(ANIMAL_DRAIN_RADIUS, 35);
        assert_eq!(ANIMAL_MAX_ANIMALS, 200);
        assert_eq!(CHICKEN_BABY_AGE, -24_000);
    }

    #[test]
    fn only_an_egg_past_half_its_lifespan_hatches() {
        // `item.getAge() < item.lifespan / 2` refuses; vanilla lifespan is
        // 6000 and the pin despawns item entities at 6000, so the gate is
        // age >= 3000 on the vanilla egg id (the EggItem class test has no
        // pin handle; matched by id, anger/oak precedent).
        assert!(hatch_ready("minecraft:egg", 3_000));
        assert!(hatch_ready("minecraft:egg", 5_999));
        assert!(!hatch_ready("minecraft:egg", 2_999));
        assert!(!hatch_ready("minecraft:egg", 0));
        assert!(!hatch_ready("minecraft:stone", 5_999));
        assert!(!hatch_ready("minecraft:turtle_egg", 5_999));
        assert_eq!(EGG_ITEM_LIFESPAN, 6_000);
        assert_eq!(EGG_ITEM_LIFESPAN / 2, 3_000);
    }

    #[test]
    fn ore_spawn_fires_only_at_a_positive_spot_whose_radius_30_area_exceeds_two_million() {
        // `calcValues` (`OreSpawnEffect.java:48-60`): spot <= 0 refuses;
        // the signed radius-30 area aura <= 2,000,000 refuses (strictly
        // greater required); amount = min(20, ceil(|aura| / 300000 /
        // spotCount)); dist = clamp(|aura| / 150000, 5, 20).
        assert_eq!(ore_spawn(0, 3_000_000, 1), None);
        assert_eq!(ore_spawn(-600_000, 3_000_000, 1), None);
        assert_eq!(ore_spawn(1_000_000, 2_000_000, 1), None);
        assert_eq!(ore_spawn(1_000_000, 1_999_999, 1), None);
        // Just past the floor at count 1: ceil(2000001 / 300000) = 7;
        // 2000001 / 150000 = 13 (Java int division, already above 5).
        assert_eq!(
            ore_spawn(1_000_001, 2_000_001, 1),
            Some(OreSpawn {
                amount: 7,
                dist: 13
            })
        );
        // The e2e tune: the radius-30 area read includes the two partner
        // spots, so the count dilutes the amount to ceil(2200000/900000)=3.
        assert_eq!(
            ore_spawn(600_000, 2_200_000, 3),
            Some(OreSpawn {
                amount: 3,
                dist: 14
            })
        );
        // Caps: amount clamps at 20, dist at 20, however rich the area.
        assert_eq!(
            ore_spawn(9_000_000, 10_000_000, 1),
            Some(OreSpawn {
                amount: 20,
                dist: 20
            })
        );
        assert_eq!(ore_spawn(600_000, 2_200_000, 0), None);
        assert_eq!(ORE_SPAWN_RADIUS, 30);
        assert_eq!(ORE_SPAWN_MIN_AREA, 2_000_000);
        assert_eq!(ORE_SPAWN_MAX_DIST, 20);
        assert_eq!(ORE_SPAWN_MAX_AMOUNT, 20);
    }

    #[test]
    fn ore_spawn_is_due_every_40_ticks_and_drains_by_the_weight_formula() {
        // `update`: gameTime % 40 gate (:80-81); the drain is
        // (20000 - weight * 2) * 2 (:143) from the highest spot in
        // radius 30 of the ore (:144).
        assert!(ore_spawn_due(40));
        assert!(ore_spawn_due(80));
        assert!(!ore_spawn_due(20));
        assert!(!ore_spawn_due(39));
        assert!(!ore_spawn_due(41));
        assert_eq!(ORE_SPAWN_TICKS, 40);
        assert_eq!(ORE_SPAWN_DRAIN_RADIUS, 30);
        assert_eq!(ore_drain(5_000), 20_000);
        assert_eq!(ore_drain(30), 39_880);
        assert_eq!(ore_drain(8_000), 8_000);
    }

    #[test]
    fn ore_pick_is_the_weighted_draw_over_the_membered_families() {
        // `WeightedRandom.getRandomItem(level.random, ores, totalWeight)`
        // (:116), re-picking while the tag has no members — which is a
        // weighted draw renormalized over the membered entries, the set
        // the glue hands in. Rolls walk the weights in table order.
        let entries: &[(&str, i32)] = &[("c:ores/coal", 5_000), ("c:ores/iron", 3_000)];
        assert_eq!(ore_pick(entries, 0), Some(("c:ores/coal", 5_000)));
        assert_eq!(ore_pick(entries, 4_999), Some(("c:ores/coal", 5_000)));
        assert_eq!(ore_pick(entries, 5_000), Some(("c:ores/iron", 3_000)));
        assert_eq!(ore_pick(entries, 7_999), Some(("c:ores/iron", 3_000)));
        assert_eq!(ore_pick(entries, 8_000), Some(("c:ores/coal", 5_000)));
        assert_eq!(ore_pick(&[], 0), None);
        let sparse: &[(&str, i32)] = &[("c:ores/coal", 5_000), ("c:ores/diamond", 50)];
        assert_eq!(ore_pick(sparse, 5_049), Some(("c:ores/diamond", 50)));
        assert_eq!(ore_pick(sparse, 5_050), Some(("c:ores/coal", 5_000)));
    }

    #[test]
    fn the_overworld_ore_table_is_the_registrations_weights() {
        // `ModRecipes.init` (`ModRecipes.java:45-96`): the `c:ores/<name>`
        // tag and weight per family. The glue filters this table to the
        // families the installed game has members for.
        let weight = |tag: &str| {
            OVERWORLD_ORES
                .iter()
                .find(|(name, _)| *name == tag)
                .map(|(_, weight)| *weight)
        };
        assert_eq!(weight("c:ores/coal"), Some(5_000));
        assert_eq!(weight("c:ores/iron"), Some(3_000));
        assert_eq!(weight("c:ores/copper"), Some(2_000));
        assert_eq!(weight("c:ores/gold"), Some(500));
        assert_eq!(weight("c:ores/lapis"), Some(250));
        assert_eq!(weight("c:ores/redstone"), Some(200));
        assert_eq!(weight("c:ores/diamond"), Some(50));
        assert_eq!(weight("c:ores/emerald"), Some(30));
        assert_eq!(weight("c:ores/tin"), Some(1_800));
        assert_eq!(weight("c:ores/draconium"), Some(5));
    }

    #[test]
    fn the_nether_ore_branch_is_netherrack_and_the_nether_table() {
        // `OreSpawnEffect.update`'s else arm (`OreSpawnEffect.java:90-93`):
        // not overworld-similar (and `appliesHere` :154-157 restricts to
        // overworld/nether, so the else is exactly the nether) requires
        // `Blocks.NETHERRACK` and reads `NETHER_ORES`; the overworld arm
        // requires stone and reads `OVERWORLD_ORES`. `calcValues`
        // (:48-60) runs before that choice, so the gate, cadence and
        // drain are the same derivation in both dimensions — only the
        // base block and the table switch.
        assert_eq!(ore_branch(false).0, "minecraft:stone");
        assert_eq!(ore_branch(true).0, "minecraft:netherrack");
        assert_eq!(ore_branch(false).1, OVERWORLD_ORES);
        assert_eq!(ore_branch(true).1, NETHER_ORES);
        // The nether e2e tune shape (area 2,200,000, count 3) derives the
        // same amount/dist through the shared `calcValues`.
        assert_eq!(
            ore_spawn(600_000, 2_200_000, 3),
            Some(OreSpawn {
                amount: 3,
                dist: 14
            })
        );
    }

    #[test]
    fn the_nether_ore_table_is_the_registrations_weights_in_order() {
        // `ModRecipes.init` (`ModRecipes.java:46-95`): the `c:<name>` tag
        // and weight per nether family, appended in this order
        // (`ore()` :113-115 builds `c:` + name). Note quartz and
        // netherite_scrap/firestone carry no `nether/` segment.
        assert_eq!(NETHER_ORES.len(), 18);
        assert_eq!(NETHER_ORES[0], ("c:ores/nether/coal", 5_000));
        assert_eq!(NETHER_ORES[7], ("c:ores/quartz", 8_000));
        let weight = |tag: &str| {
            NETHER_ORES
                .iter()
                .find(|(name, _)| *name == tag)
                .map(|(_, weight)| *weight)
        };
        assert_eq!(weight("c:ores/nether/iron"), Some(3_000));
        assert_eq!(weight("c:ores/nether/gold"), Some(500));
        assert_eq!(weight("c:ores/nether/diamond"), Some(50));
        assert_eq!(weight("c:ores/nether/lapis"), Some(250));
        assert_eq!(weight("c:ores/nether/redstone"), Some(200));
        assert_eq!(weight("c:ores/nether/emerald"), Some(30));
        assert_eq!(weight("c:ores/netherite_scrap"), Some(30));
        assert_eq!(weight("c:ores/nether/copper"), Some(2_000));
        assert_eq!(weight("c:ores/nether/tin"), Some(1_800));
        assert_eq!(weight("c:ores/platinum"), None);
        assert_eq!(weight("c:ores/nether/platinum"), Some(20));
        assert_eq!(weight("c:ores/firestone"), Some(30));
        assert_eq!(weight("c:ores/cobalt"), Some(50));
        assert_eq!(weight("c:ores/ardite"), Some(50));
        // The shared drain prices the likeliest nether family (quartz,
        // 8000) at exactly 8,000 and the rarest carried vanilla one
        // (emerald, 30) at 39,880.
        assert_eq!(ore_drain(8_000), 8_000);
        assert_eq!(ore_drain(30), 39_880);
    }

    #[test]
    fn ore_targets_start_at_the_spot_and_stay_within_dist() {
        // The grass-die precedent: the spot itself is the first target
        // (upstream's gaussian scatter can miss it), the rest scatter
        // within dist on x/z and dist/2 on y, seeded by spot and tick so
        // passes differ. Exactly `amount` attempts per pass.
        let params = OreSpawn {
            amount: 3,
            dist: 14,
        };
        let pos = [2880, 200, 40];
        let targets = ore_targets(pos, &params, 40);
        assert_eq!(targets.len(), 3);
        assert_eq!(targets[0], pos);
        for target in &targets {
            assert!((target[0] - pos[0]).abs() <= 14, "{target:?}");
            assert!((target[1] - pos[1]).abs() <= 7, "{target:?}");
            assert!((target[2] - pos[2]).abs() <= 14, "{target:?}");
        }
        assert_ne!(ore_targets(pos, &params, 40), ore_targets(pos, &params, 80));
        let one = OreSpawn { amount: 1, dist: 5 };
        assert_eq!(ore_targets(pos, &one, 40), vec![pos]);
    }

    #[test]
    fn nether_grass_grow_fires_only_at_a_rich_positive_spot() {
        // `NetherGrassEffect.calcValues` (:30-42): strictly positive spot,
        // radius-30 area at least 1,500,000 (allow-on-equal, unlike ore
        // spawn's strict gate), amount = min(20, ceil(|aura| / 100000 /
        // spotCount)) refused at <= 1, dist = clamp(|aura| / 100000, 5, 35).
        // The 600,000 tune: area 1,600,000, count 1 -> amount 16, dist 16.
        assert_eq!(
            nether_grass_grow(600_000, 1_600_000, 1),
            Some(NetherGrassGrow {
                amount: 16,
                dist: 16
            })
        );
        // Exactly at the floor fires (aura < 1500000 refuses, :35-36).
        assert_eq!(
            nether_grass_grow(500_000, 1_500_000, 1),
            Some(NetherGrassGrow {
                amount: 15,
                dist: 15
            })
        );
        assert_eq!(nether_grass_grow(0, 1_600_000, 1), None);
        assert_eq!(nether_grass_grow(-600_000, 1_600_000, 1), None);
        assert_eq!(nether_grass_grow(600_000, 1_499_999, 1), None);
        // The spot count dilutes the amount to the <= 1 refusal (:37-39).
        assert_eq!(nether_grass_grow(600_000, 1_600_000, 16), None);
        assert_eq!(nether_grass_grow(600_000, 1_600_000, 0), None);
        // Caps: amount clamps at 20, dist at 35, however rich the area.
        assert_eq!(
            nether_grass_grow(9_000_000, 10_000_000, 1),
            Some(NetherGrassGrow {
                amount: 20,
                dist: 35
            })
        );
        assert_eq!(NETHER_GRASS_GROW_RADIUS, 30);
        assert_eq!(NETHER_GRASS_GROW_MIN_AREA, 1_500_000);
        assert_eq!(NETHER_GRASS_GROW_MAX_AMOUNT, 20);
        assert_eq!(NETHER_GRASS_GROW_MAX_DIST, 35);
        assert_eq!(NETHER_GRASS_GROW_DRAIN_RADIUS, 25);
        assert_eq!(NETHER_GRASS_GROW_COST, 500);
        assert_eq!(NETHER_RACKS_TAG, "c:netherracks");
    }

    #[test]
    fn nether_grass_grow_is_due_every_40_ticks_with_the_inclusive_attempts() {
        // `update` (:62-63): gameTime % 40 gate. The attempt loop (:66) is
        // inclusive down to 0, so between amount/2 + 1 and amount tries;
        // the port takes the minimum, deterministically.
        assert!(nether_grass_grow_due(40));
        assert!(nether_grass_grow_due(80));
        assert!(!nether_grass_grow_due(20));
        assert!(!nether_grass_grow_due(39));
        assert!(!nether_grass_grow_due(41));
        assert_eq!(NETHER_GRASS_GROW_TICKS, 40);
        let params = NetherGrassGrow {
            amount: 16,
            dist: 16,
        };
        assert_eq!(nether_grass_grow_attempts(&params), 9);
        let params = NetherGrassGrow {
            amount: 15,
            dist: 15,
        };
        assert_eq!(nether_grass_grow_attempts(&params), 8);
    }

    #[test]
    fn nether_grass_grow_converts_only_open_topped_netherracks() {
        // `update` (:76-82): the cell above must NOT be face-sturdy-down,
        // and the block itself must be in the netherracks tag. An unknown
        // sturdy answer (unloaded above cell) or an unknown tag answer is
        // inert, never a conversion.
        assert!(nether_grass_grow_converts(Some(true), Some(false)));
        assert!(!nether_grass_grow_converts(Some(true), Some(true)));
        assert!(!nether_grass_grow_converts(Some(false), Some(false)));
        assert!(!nether_grass_grow_converts(None, Some(false)));
        assert!(!nether_grass_grow_converts(Some(true), None));
        assert!(!nether_grass_grow_converts(None, None));
    }

    #[test]
    fn nether_grass_grow_targets_start_at_the_spot_and_stay_within_dist() {
        // The ore-spawn precedent: the spot itself is the first target
        // (upstream's gaussian scatter (:67-69) can miss it), the rest
        // scatter within dist on x/z and dist/2 on y, seeded by spot and
        // tick so passes differ. Exactly the minimum attempt count.
        let params = NetherGrassGrow {
            amount: 16,
            dist: 16,
        };
        let pos = [-2600, 120, 40];
        let targets = nether_grass_grow_targets(pos, &params, 40);
        assert_eq!(targets.len(), 9);
        assert_eq!(targets[0], pos);
        for target in &targets {
            assert!((target[0] - pos[0]).abs() <= 16, "{target:?}");
            assert!((target[1] - pos[1]).abs() <= 8, "{target:?}");
            assert!((target[2] - pos[2]).abs() <= 16, "{target:?}");
        }
        assert_ne!(
            nether_grass_grow_targets(pos, &params, 40),
            nether_grass_grow_targets(pos, &params, 80)
        );
    }

    #[test]
    fn nether_grass_decay_fires_only_covered() {
        // `BlockNetherGrass.randomTick`: decay only when the cell above is
        // face-sturdy down; an open cell (Some(false)) and every other block
        // under a sturdy cell stay.
        assert!(nether_grass_decay_decays(
            "naturesaura:nether_grass",
            Some(true)
        ));
        assert!(!nether_grass_decay_decays(
            "naturesaura:nether_grass",
            Some(false)
        ));
        assert!(!nether_grass_decay_decays(
            "minecraft:netherrack",
            Some(true)
        ));
        assert!(!nether_grass_decay_decays("minecraft:stone", Some(true)));
        assert!(!nether_grass_decay_decays(
            "minecraft:grass_block",
            Some(true)
        ));
        assert!(!nether_grass_decay_decays(
            "naturesaura:decayed_leaves",
            Some(true)
        ));
    }

    #[test]
    fn nether_grass_decay_is_inert_on_an_unknown_sturdy_answer() {
        // The pin's sturdy query answers None for an unloaded or unsupported
        // cell; upstream's boolean false there is no decay either.
        assert!(!nether_grass_decay_decays("naturesaura:nether_grass", None));
        assert_eq!(NETHER_GRASS_DECAY_TARGET, "minecraft:netherrack");
    }

    #[test]
    fn nether_grass_bonemeal_valid_only_under_air() {
        // `BlockNetherGrass.isValidBonemealTarget`: the cell above is air.
        // The covered twin (stone above) is refused, so the meal is kept.
        assert!(nether_grass_bonemeal_valid("minecraft:air"));
        assert!(nether_grass_bonemeal_valid("minecraft:cave_air"));
        assert!(nether_grass_bonemeal_valid("minecraft:void_air"));
        assert!(!nether_grass_bonemeal_valid("minecraft:stone"));
        assert!(!nether_grass_bonemeal_valid("naturesaura:nether_grass"));
        assert!(!nether_grass_bonemeal_valid("minecraft:netherrack"));
    }

    #[test]
    fn nether_grass_spread_places_only_in_air_over_dirt() {
        // `performBonemeal`'s placement: an air cell whose below block is in
        // the dirt tag (grass_block.canSurvive). Non-air cells are never
        // overwritten, including nether grass itself.
        assert!(nether_grass_spread_places("minecraft:air", Some(true)));
        assert!(nether_grass_spread_places("minecraft:cave_air", Some(true)));
        assert!(!nether_grass_spread_places("minecraft:air", Some(false)));
        assert!(!nether_grass_spread_places("minecraft:air", None));
        assert!(!nether_grass_spread_places(
            "naturesaura:nether_grass",
            Some(true)
        ));
        assert!(!nether_grass_spread_places(
            "minecraft:grass_block",
            Some(true)
        ));
        assert!(!nether_grass_spread_places("minecraft:stone", Some(true)));
    }

    #[test]
    fn nether_grass_walk_continues_only_over_own_grass_without_full_collision() {
        // The walk's continuation test (:76): below the walk cell is this
        // block, and the walk cell is not a full collision cube.
        assert!(nether_grass_walk_continues(
            "naturesaura:nether_grass",
            false
        ));
        assert!(!nether_grass_walk_continues(
            "naturesaura:nether_grass",
            true
        ));
        assert!(!nether_grass_walk_continues("minecraft:netherrack", false));
        assert!(!nether_grass_walk_continues("minecraft:air", false));
    }

    #[test]
    fn ancient_leaves_empty_container_decays() {
        // `BlockAncientLeaves.randomTick`'s container branch: the block
        // becomes decayed leaves exactly when its container holds no aura
        // (`<= 0` upstream); a full container and every other block stay.
        assert!(ancient_leaves_empty_decays(
            "naturesaura:ancient_leaves",
            Some(0)
        ));
        assert!(ancient_leaves_empty_decays(
            "naturesaura:ancient_leaves",
            Some(-250)
        ));
        assert!(!ancient_leaves_empty_decays(
            "naturesaura:ancient_leaves",
            Some(1)
        ));
        assert!(!ancient_leaves_empty_decays(
            "naturesaura:ancient_leaves",
            Some(2000)
        ));
        assert!(!ancient_leaves_empty_decays(
            "naturesaura:decayed_leaves",
            Some(0)
        ));
        assert!(!ancient_leaves_empty_decays(
            "minecraft:oak_leaves",
            Some(0)
        ));
    }

    #[test]
    fn ancient_leaves_unknown_container_never_decays() {
        // No block-entity read (None) is inert, never a conversion — the
        // upstream `instanceof` guard's shape.
        assert!(!ancient_leaves_empty_decays(
            "naturesaura:ancient_leaves",
            None
        ));
    }

    #[test]
    fn decayed_leaves_decay_fires_only_on_own_block() {
        // `BlockDecayedLeaves.randomTick`: unconditional on the server — the
        // block's own id is the whole rule; every other block stays.
        assert!(decayed_leaves_decay_decays("naturesaura:decayed_leaves"));
        assert!(!decayed_leaves_decay_decays("minecraft:oak_leaves"));
        assert!(!decayed_leaves_decay_decays("naturesaura:ancient_leaves"));
        assert!(!decayed_leaves_decay_decays("minecraft:stone"));
        assert!(!decayed_leaves_decay_decays("minecraft:air"));
    }

    #[test]
    fn golden_leaves_advance_one_stage_to_the_top() {
        // `BlockGoldenLeaves.randomTick`: a stage below the highest moves up
        // by one; the highest stage stays (and is the one its loot needs).
        assert_eq!(GOLDEN_LEAVES_HIGHEST_STAGE, 3);
        assert_eq!(golden_leaves_next_stage(0), Some(1));
        assert_eq!(golden_leaves_next_stage(1), Some(2));
        assert_eq!(golden_leaves_next_stage(2), Some(3));
        assert_eq!(golden_leaves_next_stage(3), None);
    }

    #[test]
    fn golden_leaves_convert_only_other_leaves() {
        // `BlockGoldenLeaves.convert`: a `LeavesBlock` that is neither the
        // ancient nor the golden leaves. The pin has no `instanceof`, so the
        // glue supplies the merged `minecraft:leaves` membership.
        assert!(golden_leaves_converts("minecraft:oak_leaves", Some(true)));
        assert!(golden_leaves_converts(
            "naturesaura:decayed_leaves",
            Some(true)
        ));
        assert!(!golden_leaves_converts(
            "naturesaura:ancient_leaves",
            Some(true)
        ));
        assert!(!golden_leaves_converts(
            "naturesaura:golden_leaves",
            Some(true)
        ));
        assert!(!golden_leaves_converts("minecraft:stone", Some(false)));
        assert!(!golden_leaves_converts("minecraft:oak_leaves", None));
        // The converted state copies the source's distance/persistent.
        assert_eq!(golden_leaves_distance(Some("5")), "5");
        assert_eq!(golden_leaves_distance(None), "1");
        assert!(golden_leaves_persistent(Some("true")));
        assert!(!golden_leaves_persistent(Some("false")));
        assert!(!golden_leaves_persistent(None));
        // The direction is a real Direction index, stable for one position.
        let direction = golden_leaves_direction([200, 200, 0]);
        assert!(direction < 6);
        assert_eq!(direction, golden_leaves_direction([200, 200, 0]));
        assert_eq!(UNIT_OFFSETS.len(), 6);
    }

    #[test]
    fn a_gold_fiber_converts_one_leaf_and_spends_one_fiber() {
        // `ItemGoldFiber.useOn` -> `BlockGoldenLeaves.convert`: the random
        // tick's leaf rule, the source's distance/persistent copied (stage is
        // the golden leaves' default 0), and exactly one fiber spent.
        assert_eq!(
            gold_fiber_use("minecraft:oak_leaves", Some(true), Some("5"), Some("true")),
            Some(GoldFiberUse {
                distance: "5",
                persistent: true,
                consumed: 1,
            })
        );
        // A source without the vanilla leaves properties takes the defaults.
        assert_eq!(
            gold_fiber_use("examplemod:custom_leaves", Some(true), None, None),
            Some(GoldFiberUse {
                distance: "1",
                persistent: false,
                consumed: 1,
            })
        );
        // Not a leaf, an excluded leaf, or tags unavailable: nothing happens.
        assert_eq!(
            gold_fiber_use("minecraft:stone", Some(false), None, None),
            None
        );
        assert_eq!(
            gold_fiber_use("naturesaura:ancient_leaves", Some(true), Some("1"), None),
            None
        );
        assert_eq!(
            gold_fiber_use("naturesaura:golden_leaves", Some(true), Some("1"), None),
            None
        );
        assert_eq!(
            gold_fiber_use("minecraft:oak_leaves", None, Some("5"), Some("true")),
            None
        );
    }

    #[test]
    fn nether_grass_collision_is_full_only_for_the_exact_cube() {
        // `isCollisionShapeFullBlock`: exactly one box, the cell's own cube.
        let cell = [-4200, 121, 40];
        let full = vec![[-4200.0, 121.0, 40.0, -4199.0, 122.0, 41.0]];
        assert!(nether_grass_collision_is_full(&full, cell));
        assert!(!nether_grass_collision_is_full(&[], cell));
        let slab = [[-4200.0, 121.0, 40.0, -4199.0, 121.5, 41.0]];
        assert!(!nether_grass_collision_is_full(&slab, cell));
        let mut two = full.clone();
        two.push(full[0]);
        assert!(!nether_grass_collision_is_full(&two, cell));
    }

    #[test]
    fn a_gold_powder_connects_only_to_itself() {
        // `BlockGoldPowder.canConnectTo`: `blockState.getBlock() == this`, so
        // a lever, a lamp or vanilla redstone wire beside the wire is not
        // connectable - only another gold powder is.
        assert_eq!(GOLD_POWDER, "naturesaura:gold_powder");
        assert!(gold_powder_connects("naturesaura:gold_powder"));
        assert!(!gold_powder_connects("minecraft:redstone_wire"));
        assert!(!gold_powder_connects("minecraft:lever"));
        assert!(!gold_powder_connects("minecraft:stone"));
        assert!(!gold_powder_connects("minecraft:air"));
        assert_eq!(GOLD_POWDER_SIDES, ["north", "east", "south", "west"]);
    }

    #[test]
    fn a_gold_powder_side_follows_the_redstone_wire_rule() {
        // The plain wire neighbour: connectable itself, not a full cube.
        let powder = GoldPowderNeighbour {
            block: GOLD_POWDER,
            above: "minecraft:air",
            below: "minecraft:air",
            full_collision: false,
            top_sturdy: false,
        };
        assert_eq!(gold_powder_side(false, &powder), GOLD_POWDER_SIDE);

        // A solid block beside the wire: nothing connectable above or below
        // it, so the side is not drawn.
        let stone = GoldPowderNeighbour {
            block: "minecraft:stone",
            above: "minecraft:air",
            below: "minecraft:air",
            full_collision: true,
            top_sturdy: true,
        };
        assert_eq!(gold_powder_side(false, &stone), GOLD_POWDER_NONE);

        // The same neighbour over a wire: a full cube stays disconnected...
        let over_powder_full = GoldPowderNeighbour {
            below: GOLD_POWDER,
            ..stone
        };
        assert_eq!(gold_powder_side(false, &over_powder_full), GOLD_POWDER_NONE);
        // ...while one that is not a full cube reaches the wire below it.
        let over_powder = GoldPowderNeighbour {
            below: GOLD_POWDER,
            full_collision: false,
            ..stone
        };
        assert_eq!(gold_powder_side(false, &over_powder), GOLD_POWDER_SIDE);

        // A wire above a sturdy full neighbour: the side turns up into it.
        let up = GoldPowderNeighbour {
            above: GOLD_POWDER,
            ..stone
        };
        assert_eq!(gold_powder_side(false, &up), GOLD_POWDER_UP);
        // Over a neighbour that is not a full cube (a slab, a hopper) the
        // same wire above is reached by a flat side.
        let slab = GoldPowderNeighbour {
            full_collision: false,
            ..up
        };
        assert_eq!(gold_powder_side(false, &slab), GOLD_POWDER_SIDE);

        // The cell above the wire being a full cube skips the up rule, so the
        // same neighbour draws nothing.
        assert_eq!(gold_powder_side(true, &up), GOLD_POWDER_NONE);

        // The hopper exception: its top face holds a wire although it is not
        // sturdy, and its own collision is not a cube, so the side is flat.
        let hopper = GoldPowderNeighbour {
            block: "minecraft:hopper",
            above: GOLD_POWDER,
            below: "minecraft:air",
            full_collision: false,
            top_sturdy: false,
        };
        assert_eq!(gold_powder_side(false, &hopper), GOLD_POWDER_SIDE);
    }

    #[test]
    fn a_full_collision_cube_is_the_unit_box() {
        // `isCollisionShapeFullBlock`: the collision query answers the block's
        // own coordinates, so the full cube is the unit box.
        assert!(collision_is_full_cube(&[[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]));
        assert!(!collision_is_full_cube(&[]));
        assert!(!collision_is_full_cube(&[[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]]));
        assert!(!collision_is_full_cube(&[
            [0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            [0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        ]));
    }

    #[test]
    fn a_gold_powder_survives_on_a_sturdy_top_or_a_hopper() {
        // `BlockGoldPowder.canSurvive`: the block below has a sturdy up face,
        // or is a hopper (whose top face is not sturdy but holds the wire).
        assert!(gold_powder_survives("minecraft:dirt", true));
        assert!(gold_powder_survives("minecraft:hopper", false));
        assert!(!gold_powder_survives("minecraft:air", false));
        assert!(!gold_powder_survives("minecraft:glass", false));
    }

    #[test]
    fn a_gold_powder_wire_is_tinted_the_artefact_gold() {
        // `BlockGoldPowder.getBlockColor` is
        // `(state, level, pos, tintIndex) -> 0xf4cb42`: the lambda ignores
        // every argument, so one colour covers every state, and the SDK's
        // tint colours are ARGB, so the tint is opaque.
        let tint = gold_powder_tint();
        assert_eq!(tint & 0x00FF_FFFF, 0xF4CB42, "the artefact's RGB");
        assert_eq!(tint >> 24, 0xFF, "the tint is opaque (ARGB)");
        assert_eq!(tint, opaque_rgb(0xF4CB42));
    }

    #[test]
    fn a_bottle_fills_from_a_rich_area_and_vacuums_a_debt() {
        // `ItemAuraBottle.create`: `aura <= -100000` is a vacuum bottle,
        // `aura >= 100000` a typed bottle, nothing in between - both bounds
        // included, on the area (base 1,000,000 plus spots).
        assert_eq!(aura_bottle_fill(1_000_000), BottleFill::Aura);
        assert_eq!(aura_bottle_fill(100_000), BottleFill::Aura);
        assert_eq!(aura_bottle_fill(99_999), BottleFill::Empty);
        assert_eq!(aura_bottle_fill(0), BottleFill::Empty);
        assert_eq!(aura_bottle_fill(-99_999), BottleFill::Empty);
        assert_eq!(aura_bottle_fill(-100_000), BottleFill::Vacuum);
        assert_eq!(aura_bottle_fill(i32::MIN), BottleFill::Vacuum);
        assert_eq!(AURA_BOTTLE_RADIUS, 30);
        assert_eq!(AURA_BOTTLE_DRAIN, 20_000);
    }

    #[test]
    fn the_bottle_type_is_the_dimensions_aura_type() {
        // `IAuraType.forLevel`: the present type with the highest priority;
        // TYPE_OTHER (Integer.MIN_VALUE) only when no dimension type matches.
        assert_eq!(
            aura_type_for_dimension("minecraft:overworld"),
            "naturesaura:overworld"
        );
        assert_eq!(
            aura_type_for_dimension("minecraft:the_nether"),
            "naturesaura:nether"
        );
        assert_eq!(
            aura_type_for_dimension("minecraft:the_end"),
            "naturesaura:end"
        );
        assert_eq!(
            aura_type_for_dimension("example:dimension"),
            "naturesaura:other"
        );
    }

    #[test]
    fn an_aura_bottle_tint_is_its_types_colour() {
        // `ItemAuraBottle.getItemColor` colours tint index > 0 with
        // `ARGB32.opaque(getType(stack).getColor())`: `NaturesAuraAPI`'s four
        // `BasicAuraType` colours, opaque for the SDK's tint sources; a
        // missing, empty or unknown type is TYPE_OTHER's colour.
        assert_eq!(
            aura_bottle_tint("naturesaura:overworld"),
            opaque_rgb(0x89CC37)
        );
        assert_eq!(aura_bottle_tint("naturesaura:nether"), opaque_rgb(0x871C0C));
        assert_eq!(aura_bottle_tint("naturesaura:end"), opaque_rgb(0x302624));
        assert_eq!(aura_bottle_tint("naturesaura:other"), opaque_rgb(0x2FA8A0));
        assert_eq!(aura_bottle_tint(""), opaque_rgb(0x2FA8A0));
        assert_eq!(aura_bottle_tint("example:unknown"), opaque_rgb(0x2FA8A0));
    }
}
