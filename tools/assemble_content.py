#!/usr/bin/env python3
"""Assemble the package's `assets/` and `data/` from the pack's Nature's Aura jar.

The jar is the ATM10 file (`ports/_shared/licence-cache/NaturesAura-41.10.jar`,
SHA-1 `58e4f9a0…b8db`), kept as the licence and provenance evidence. Nothing is
invented: the blockstates, models, textures, lang file, loot tables, crafting
recipes and `altar_*` block tags come out of the jar, re-spelled only where 26.3
differs (the carry pipeline's upgrades: `{"tag": T}` -> `"#T"`, a loot
`conditions` list -> one `condition`). The block and item declarations and the
vanilla tags are written here, because the carry guesses a template and writes
no convention tags without an oracle.

Since the SDK format (2026-11-18) the carried content sits at the package root,
beside `horizon-mod.toml` and `src/`, not in a `content/` folder of its own. The
manifest is hand-written (`../horizon-mod.toml`) and this script does not touch
it. Rerun it to rebuild the carried half (it deletes only what it writes):

    python3 tools/assemble_content.py
"""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
import shutil
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_textures  # noqa: E402
JAR = ROOT.parent / "_shared/licence-cache/NaturesAura-41.10.jar"
# The package root: `assets/<id>/` and `data/<id>/` are what the flat SDK package carries.
CONTENT = ROOT
MOD = "naturesaura"
# The pack's Modrinth SHA-1 for NaturesAura-41.10.jar (version kJ1hHmK0).
JAR_SHA1 = "58e4f9a07e5320432d11aaa3d876337edeeeb8db"

BLOCKS = [
    "aura_bloom",
    "nature_altar",
    "gold_brick",
    "infused_stone",
    "decayed_leaves",
    "moss_generator",
    "flower_generator",
    "oak_generator",
    "generator_limit_remover",
    "ancient_leaves",
    "nether_grass",
    "crushing_catalyst",
    "conversion_catalyst",
    "infused_iron_block",
    "tainted_gold_block",
    # `BlockGoldenLeaves extends LeavesBlock`: the stage-driven block whose
    # 0.75 loot drops the gold leaf (a `deep` block, not a plain cube).
    "golden_leaves",
]
# The gold powder wire (`BlockGoldPowder`, a `BlockImpl` on redstone wire's
# copied properties): a block whose own blockstate draws vanilla's
# redstone-dust multipart models, so the jar ships no block model and no block
# texture for it - only its item model and texture. It is declared as a block
# (its item is the block's own), so its item assets are carried from the wire
# id below.
WIRE = "gold_powder"
# Every carried block id: the plain ones plus the wire.
ALL_BLOCKS = BLOCKS + [WIRE]
ITEMS = [
    "infused_iron",
    "tainted_gold",
    "gold_fiber",
    "aura_cache",
    "effect_powder",
    # The recharge companion: `ItemPickaxe("infused_iron_pickaxe", ModItemTier.INFUSED, 1, -2.8F)`,
    # the target the aura cache's shift-recharge repairs (`ItemAuraCache.inventoryTick`).
    "infused_iron_pickaxe",
    # The altar's `gold_powder` row input (`gold_leaf`): with it carried, the
    # last carried-but-unreachable altar row runs in game.
    "gold_leaf",
    # The altar's `breath` row input (`ItemAuraBottle extends ItemImpl`): the
    # stack carries `naturesaura:aura_bottle_data` `{aura_type: …}` and the row
    # names the end type. Its fill behaviour (`create`) landed in 0.2.40: the
    # dispenser on the empty bottle and the rebottling bottle's right-click.
    "aura_bottle",
    # The fill's other two bottles: the rebottling bottle (its right-click is
    # the fill trigger) and the vacuum bottle (the heavy-debt outcome).
    "bottle_two_the_rebottling",
    "vacuum_bottle",
]

# Carried byte-for-byte from the jar: blockstates, block and item models, the
# four textures families, the lang file, the `altar_*` block tags.
CARRIED = [
    *(f"assets/{MOD}/blockstates/{name}.json" for name in ALL_BLOCKS),
    # The wire has no block model or block texture of its own (see WIRE).
    *(f"assets/{MOD}/models/block/{name}.json" for name in BLOCKS),
    *(f"assets/{MOD}/models/item/{name}.json" for name in ALL_BLOCKS + ITEMS),
    *(f"assets/{MOD}/textures/block/{name}.png" for name in BLOCKS),
    f"assets/{MOD}/textures/block/nature_altar_top.png",
    # The limiter's cube_bottom_top model names a separate top/bottom texture.
    f"assets/{MOD}/textures/block/generator_limit_remover_top.png",
    # The flower generator's cube_bottom_top model does the same.
    f"assets/{MOD}/textures/block/flower_generator_top.png",
    # The oak generator's cube_bottom_top model does the same.
    f"assets/{MOD}/textures/block/oak_generator_bottom.png",
    f"assets/{MOD}/textures/block/oak_generator_top.png",
    # The nether grass cube_bottom_top model does the same (its bottom is
    # vanilla netherrack, its side is the looped texture below).
    f"assets/{MOD}/textures/block/nether_grass_top.png",
    *(f"assets/{MOD}/textures/item/{name}.png" for name in ITEMS + [WIRE]),
    # The aura bottle's model draws a second, tinted layer over the bottle
    # (`layer1`: the aura type's colour, registered by `register_item_tint_sources`).
    f"assets/{MOD}/textures/item/aura_bottle_overlay.png",
    # The breathless effect's icon (`PotionBreathless`'s sprite, 18x18).
    f"assets/{MOD}/textures/mob_effect/breathless.png",
    f"assets/{MOD}/lang/en_us.json",
    *(f"data/{MOD}/tags/block/altar_{kind}.json" for kind in ("wood", "stone", "gold_brick", "fancy_brick")),
]

# The ten textures the jar carried that were Mojang's own images or derived
# from them (PR #4024 reviewer blocks: eight on 0.2.41, two more on 0.2.42).
# They are not copied from the jar: three exact vanilla copies reference the
# vanilla sprite in their model instead (`gen_textures.REMOVED`), and seven are
# painted by `gen_textures.py` (the two second-round files are
# `block/nether_grass_top.png` and `item/bottle_two_the_rebottling.png`).
MOJANG_DERIVED_TEXTURES = {
    f"assets/{MOD}/textures/block/golden_leaves.png",
    f"assets/{MOD}/textures/block/oak_generator_bottom.png",
    f"assets/{MOD}/textures/block/nether_grass.png",
    f"assets/{MOD}/textures/block/nether_grass_top.png",
    f"assets/{MOD}/textures/block/oak_generator_top.png",
    f"assets/{MOD}/textures/block/oak_generator.png",
    f"assets/{MOD}/textures/item/aura_bottle.png",
    f"assets/{MOD}/textures/item/gold_powder.png",
    f"assets/{MOD}/textures/item/effect_powder.png",
    f"assets/{MOD}/textures/item/bottle_two_the_rebottling.png",
}
CARRIED = [path for path in CARRIED if path not in MOJANG_DERIVED_TEXTURES]

# The carried models that now name a vanilla sprite where an exact copy used
# to ship (the reviewer's fix for golden_leaves, oak_generator_bottom and
# aura_bottle), plus the aura bottle's item tint entries.
MODEL_OVERRIDES = {
    f"assets/{MOD}/models/block/golden_leaves.json": lambda m: m["textures"].update(
        {"all": "minecraft:block/oak_leaves"}
    ),
    f"assets/{MOD}/models/block/oak_generator.json": lambda m: m["textures"].update(
        {"bottom": "minecraft:block/oak_log_top"}
    ),
    f"assets/{MOD}/models/item/aura_bottle.json": lambda m: m["textures"].update(
        {"layer0": "minecraft:item/glass_bottle"}
    ),
}

# Loot tables and crafting recipes are carried through the upgrade functions.
LOOT = [f"data/{MOD}/loot_table/blocks/{name}.json" for name in ALL_BLOCKS]
RECIPES = [
    f"data/{MOD}/recipe/{name}.json"
    for name in (
        "gold_fiber",
        "gold_brick",
        "aura_cache",
        "gold_powder",
        "bottle_two_the_rebottling",
    )
]

# 26.3's item model definition: the jar's own `models/item` file, named by it.
# The aura bottle adds two tint entries (`ItemAuraBottle.getItemColor`):
# index 0 is the constant white body layer (`tintIndex == 0 -> 0xFFFFFFFF`)
# and index 1 the mod's own `naturesaura:aura_bottle` source, which colours
# the `layer1` overlay with the stack's aura type.
def item_definition(name: str) -> dict:
    model: dict = {"type": "minecraft:model", "model": f"{MOD}:item/{name}"}
    if name == "aura_bottle":
        model["tints"] = [
            {"type": "minecraft:constant", "value": 0xFFFFFF},
            {"type": "naturesaura:aura_bottle"},
        ]
    return {"model": model}


# `BlockGoldPowder`'s outline (tag 41.10): sixteen boxes one pixel high,
# chosen by `getShapeIndex` from which sides connect. The Java index packs the
# four booleans by `Direction.get2DDataValue` (south 0, west 1, north 2,
# east 3), which is the bit each arm extends.
GOLD_POWDER_SHAPES = [
    (3, 0, 3, 13, 1, 13),
    (3, 0, 3, 13, 1, 16),
    (0, 0, 3, 13, 1, 13),
    (0, 0, 3, 13, 1, 16),
    (3, 0, 0, 13, 1, 13),
    (3, 0, 0, 13, 1, 16),
    (0, 0, 0, 13, 1, 13),
    (0, 0, 0, 13, 1, 16),
    (3, 0, 3, 16, 1, 13),
    (3, 0, 3, 16, 1, 16),
    (0, 0, 3, 16, 1, 13),
    (0, 0, 3, 16, 1, 16),
    (3, 0, 0, 16, 1, 13),
    (3, 0, 0, 16, 1, 16),
    (0, 0, 0, 16, 1, 13),
    (0, 0, 0, 16, 1, 16),
]


def gold_powder_shape_index(n: bool, e: bool, s: bool, w: bool) -> int:
    """`BlockGoldPowder.getShapeIndex` (Java's `&&` binds tighter than `||`)."""
    index = 0
    if n or (s and not n and not e and not w):
        index |= 1 << 2  # Direction.NORTH.get2DDataValue()
    if e or (w and not n and not e and not s):
        index |= 1 << 3  # EAST
    if s or (n and not e and not s and not w):
        index |= 1 << 0  # SOUTH
    if w or (e and not n and not s and not w):
        index |= 1 << 1  # WEST
    return index


def gold_powder_shapes() -> dict:
    """The wire's outline per state, keyed by the four sides in declaration order."""
    table = {}
    for north in ("none", "side", "up"):
        for east in ("none", "side", "up"):
            for south in ("none", "side", "up"):
                for west in ("none", "side", "up"):
                    connected = (north != "none", east != "none", south != "none", west != "none")
                    box = GOLD_POWDER_SHAPES[gold_powder_shape_index(*connected)]
                    table[f"{north},{east},{south},{west}"] = [
                        [value / 16 for value in box]
                    ]
    return table


# The blocks, from `reg/ModRegistry` and their classes:
#  - `aura_bloom` is `BlockAuraBloom("aura_bloom", GRASS_BLOCK, DIRT, PODZOL,
#    COARSE_DIRT, FARMLAND)`: `Properties.of().noCollission().strength(0)
#    .sound(SoundType.GRASS)`, a bush with a `SHAPE` of 5..11 x 0..10 x 5..11.
#    `minecraft:poppy` is the pin's bush template; its ground set is vanilla's
#    dirt-like list (see notes.md for the deviation).
#  - `nature_altar` is `BlockNatureAltar`: `Properties.of().strength(4F)`, a
#    12/16-high `SHAPE`, waterloggable (not carried: the templates here have no
#    waterlogged state).
#  - `gold_brick` is `BlockImpl("gold_brick", ofFullCopy(STONE_BRICKS))`.
#  - `infused_stone` is `BlockImpl("infused_stone", sound(STONE).strength(1.75F))`.
#  - `moss_generator` is `BlockMossGenerator`: `Properties.of().strength(2.5F)
#    .sound(SoundType.STONE)`, a single-state cube (`cube_all` model). Its block
#    entity is the capped generator in `src/lib.rs`; the block itself is plain.
#  - `flower_generator` is `BlockFlowerGenerator`:
#    `Properties.of().sound(SoundType.WOOD).strength(2F)`, a single-state cube
#    (`cube_bottom_top` model). Its block entity is the flower-consuming
#    generator in `src/lib.rs`; the block itself is plain. Unlike the moss
#    generator it is NOT in the jar's pickaxe tag (its class is no
#    `IPickaxeBreakable`), so it is not added to `MINEABLE_PICKAXE` here, and
#    its crafting recipe needs the uncarried `token_joy`, so it is not carried.
#  - `oak_generator` is `BlockOakGenerator`:
#    `Properties.of().strength(2F).sound(SoundType.WOOD)`, a single-state cube
#    (`cube_bottom_top` model). Like the flower generator it is
#    `IAxeBreakable` (so it joins the jar's axe tag below) and upstream sets
#    no correct-tool-for-drops, so `requires_tool` stays false and any tool
#    drops it, as the flower generator does. Its crafting recipe needs the
#    uncarried `token_fear` (and an `aura_bottle` component ingredient), so
#    it is not carried.
#  - `generator_limit_remover` is `BlockGeneratorLimitRemover`:
#    `Properties.of().strength(2F).sound(SoundType.STONE)`, a single-state cube
#    (`cube_bottom_top` model). Upstream gives it an empty block entity for its
#    renderer (`BlockEntityGeneratorLimitRemover` has no fields or tick); the
#    port carries it as a plain block because only its id below a generator is
#    gameplay. Neither block's crafting recipe is carried: both need `token_*`
#    items this port does not carry.
#  - `ancient_leaves` is `BlockAncientLeaves extends LeavesBlock`:
#    `Properties.of().mapColor(COLOR_PINK).strength(0.2F).randomTicks()
#    .noOcclusion().sound(SoundType.GRASS)`, with a block entity holding the
#    passive container the replenishing effect drains (its initial aura is
#    the Part's in `src/lib.rs`). The jar's blockstate is one `""` variant,
#    which binds over the leaves template's states as the fallback variant.
#    Its loot table drops itself only to silk touch, as decayed leaves'.
#    Upstream's empty-container random tick to decayed leaves and its client
#    colour/particles are not ported (recorded in `notes.md`).
#  - `nether_grass` is `BlockNetherGrass extends BlockImpl`:
#    `Properties.ofFullCopy(Blocks.NETHERRACK).randomTicks()`, a single-state
#    cube (`cube_bottom_top`: netherrack bottom, its own side/top). The
#    `minecraft:netherrack` template is single-state, so the jar's `""`
#    variant binds, and its numbers (hardness/resistance 0.4, netherrack
#    sounds, requires the pickaxe the jar's tag lists) are the copy's. It is
#    the source of grass death's last arm (`-> netherrack`). Its `.randomTicks()`
#    is carried as the declaration's `random_ticks` property (the netherrack
#    template does not tick randomly, so the flag is load-bearing): a covered
#    nether grass decays to netherrack on its random tick (`src/lib.rs`).
#    Its bonemeal spread is not ported (recorded in `notes.md`); the separate
#    nether-grass growth effect landed in 0.2.25.
#  - `decayed_leaves` is `BlockDecayedLeaves`: `Properties.of().strength(0.2F)
#    .sound(SoundType.GRASS).noOcclusion().randomTicks()`, a plain `BlockImpl` with
#    one state (the jar's blockstate is a single `""` variant). It is the outcome
#    of the leaf branch of `GrassDieEffect`. The template is a single-state full
#    cube so the jar's variant matches; `occludes: false` carries `noOcclusion`.
#    Its `.randomTicks()` is carried as the declaration's `random_ticks`
#    property (the stone template does not tick): every random tick on the
#    server turns it to air (`src/lib.rs`).
BLOCK_DECLARATIONS = {
    "aura_bloom": {
        "template": "minecraft:poppy",
        "properties": {
            "hardness": 0.0,
            "explosion_resistance": 0.0,
            "sounds": "minecraft:grass_block",
            "requires_tool": False,
        },
        "shapes": {"default": [[5 / 16, 0.0, 5 / 16, 11 / 16, 10 / 16, 11 / 16]]},
        "collision_shapes": {"default": []},
    },
    "nature_altar": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 4.0,
            "explosion_resistance": 4.0,
            "sounds": "minecraft:stone",
            "occludes": False,
            "requires_tool": True,
        },
        "shapes": {"default": [[0.0, 0.0, 0.0, 1.0, 12 / 16, 1.0]]},
        "collision_shapes": {"default": [[0.0, 0.0, 0.0, 1.0, 12 / 16, 1.0]]},
    },
    "gold_brick": {
        "template": "minecraft:stone_bricks",
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:stone",
            "requires_tool": True,
        },
    },
    "infused_stone": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 1.75,
            "explosion_resistance": 1.75,
            "sounds": "minecraft:stone",
            "requires_tool": True,
        },
    },
    "decayed_leaves": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 0.2,
            "explosion_resistance": 0.2,
            "sounds": "minecraft:grass_block",
            "occludes": False,
            "requires_tool": False,
            "random_ticks": True,
        },
    },
    "moss_generator": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 2.5,
            "explosion_resistance": 2.5,
            "sounds": "minecraft:stone",
            "requires_tool": True,
        },
    },
    "generator_limit_remover": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 2.0,
            "sounds": "minecraft:stone",
            "requires_tool": True,
        },
    },
    "flower_generator": {
        "template": "minecraft:oak_planks",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 2.0,
            # A declaration's `sounds` names a block whose sound type is taken
            # (minecraft:wood is a sound type, not a block, and the content
            # root refuses it); oak planks carry the wood sound upstream uses.
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
        },
    },
    "oak_generator": {
        "template": "minecraft:oak_planks",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 2.0,
            # The wood sound upstream uses, named through the template block
            # (see flower_generator above).
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
        },
    },
    "ancient_leaves": {
        "template": "minecraft:oak_leaves",
        "properties": {
            "hardness": 0.2,
            "explosion_resistance": 0.2,
            "sounds": "minecraft:grass_block",
            "occludes": False,
            "requires_tool": False,
            # The oak-leaves template ticks as a vanilla leaf, but the mod
            # block's random-tick Part route (the empty-container branch in
            # src/lib.rs) needs the declaration flag to be picked at all —
            # hosted attempt 36: without it the queue never filled.
            "random_ticks": True,
        },
    },
    "nether_grass": {
        "template": "minecraft:netherrack",
        "properties": {
            "hardness": 0.4,
            "explosion_resistance": 0.4,
            "sounds": "minecraft:netherrack",
            "requires_tool": True,
            "random_ticks": True,
        },
    },
    # The altar's two catalyst blocks (`ModRegistry.java:101-102`):
    # `new BlockImpl("..._catalyst", Block.Properties.of().sound(SoundType.STONE)
    # .strength(2.5F))` - a plain full cube, no correct tool for drops (the
    # jar's pickaxe tag only speeds the mining). The jar's blockstate is one
    # `""` variant over a `cube_all` model, so the stone template binds.
    "crushing_catalyst": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 2.5,
            "explosion_resistance": 2.5,
            "sounds": "minecraft:stone",
            "requires_tool": False,
        },
    },
    "conversion_catalyst": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 2.5,
            "explosion_resistance": 2.5,
            "sounds": "minecraft:stone",
            "requires_tool": False,
        },
    },
    # The altar's two block outputs (`ModRegistry.java:108,144`):
    # `new BlockImpl("..._block", Block.Properties.of().sound(SoundType.METAL)
    # .strength(3F))` - a plain full cube with metal sounds. The iron block
    # template is the metal-sounding full cube; the numbers are upstream's,
    # and no correct tool is set (the jar's pickaxe tag only speeds mining).
    "infused_iron_block": {
        "template": "minecraft:iron_block",
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 3.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
        },
    },
    "tainted_gold_block": {
        "template": "minecraft:iron_block",
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 3.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
        },
    },
    # `BlockGoldenLeaves extends LeavesBlock`:
    # `Properties.of().mapColor(GOLD).strength(0.2F).randomTicks()
    # .noOcclusion().sound(SoundType.GRASS)` plus its own integer `stage`
    # (0..=3, `HIGHEST_STAGE`). The leaves template supplies distance/
    # persistent/waterlogged; `stage` is declared here because no vanilla
    # leaves block has it, and the random-tick Part drives it in `src/lib.rs`.
    # The jar's blockstate is one `""` variant, which the engine binds as the
    # fallback over every state (the ancient-leaves precedent).
    "golden_leaves": {
        "template": "minecraft:oak_leaves",
        "properties": {
            "hardness": 0.2,
            "explosion_resistance": 0.2,
            "sounds": "minecraft:grass_block",
            "occludes": False,
            "requires_tool": False,
            "random_ticks": True,
        },
        "state_properties": {
            "stage": {"type": "enum", "values": ["0", "1", "2", "3"]},
        },
        "default_state": {"stage": "0"},
    },
    # `BlockGoldPowder extends BlockImpl` with
    # `Properties.ofFullCopy(Blocks.REDSTONE_WIRE)`: no collision, no
    # occlusion, zero strength, and the four `RedstoneSide` connection states
    # plus a redstone-wire shape table of its own. No vanilla block carries
    # those states without redstone wire's class rules, and the pin's wire
    # class is hard-wired to the vanilla wire block (it would rewrite this
    # block into `minecraft:redstone_wire` on its first shape update - see
    # notes.md), so the block sits on the plain stone template with the states
    # declared here: the outline is the artefact's shape table, the collision
    # empty, and `src/lib.rs` maintains the sides.
    "gold_powder": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 0.0,
            "explosion_resistance": 0.0,
            "sounds": "minecraft:stone",
            "occludes": False,
            "requires_tool": False,
        },
        "state_properties": {
            "north": {"type": "enum", "values": ["none", "side", "up"]},
            "east": {"type": "enum", "values": ["none", "side", "up"]},
            "south": {"type": "enum", "values": ["none", "side", "up"]},
            "west": {"type": "enum", "values": ["none", "side", "up"]},
        },
        "default_state": {
            "north": "none",
            "east": "none",
            "south": "none",
            "west": "none",
        },
        "shapes": {
            "properties": ["north", "east", "south", "west"],
            "values": gold_powder_shapes(),
        },
        "collision_shapes": {"default": []},
    },
}

# The plain materials (`ModItems`: `new ItemBase("infused_iron")` …), plus
# `aura_cache` (`ItemAuraCache extends ItemImpl` with `stacksTo(1)`: its stored
# aura rides on the stack as the `naturesaura:aura_data` component the
# cache-recharge effect and the altar fill write in `src/lib.rs`, so the
# declaration caps the stack at one exactly as upstream's properties do; its
# shift-to-recharge inventory tick is the `AuraCachePart` in `src/lib.rs`, and
# its trinket renderer is not ported; the trove (`aura_trove`, the same class
# at 1,200,000 max) is not carried), and
# `infused_iron_pickaxe` (`ItemPickaxe` on `ModItemTier.INFUSED`: 250 uses,
# speed 6, attack 2, -2.8 speed modifier - the same numbers as the vanilla iron
# pickaxe the declaration templates, so the stat line is exact).
ITEM_DECLARATIONS = {
    name: {"template": "minecraft:iron_ingot"}
    for name in ITEMS
    if name not in ("aura_cache", "infused_iron_pickaxe")
} | {
    "aura_cache": {"template": "minecraft:iron_ingot", "max_stack_size": 1},
    "infused_iron_pickaxe": {"template": "minecraft:iron_pickaxe"},
}

# The breathless mob effect (`PotionBreathless extends MobEffect` via
# `PotionImpl("breathless", HARMFUL, 0)`): the content declaration carries its
# category and colour; its tick behaviour is code (the two effect hooks in
# `src/lib.rs`), as the declaration schema supplies neither tick behaviour
# nor attribute modifiers.
EFFECT_DECLARATIONS = {
    "breathless": {"category": "harmful", "color": 0},
}

# Upstream's own item group (`itemGroup.naturesaura`), listing the slice's
# items only.
TAB = {
    "title": "item_group.naturesaura.tab",
    "icon": f"{MOD}:nature_altar",
    "items": [f"{MOD}:{name}" for name in ALL_BLOCKS + ITEMS],
}

# The jar's own tag files, filtered to the slice's blocks: pickaxe mineable
# (the altar, gold brick and infused stone), small flowers (the bloom), and the
# vanilla `leaves` tag (decayed, ancient and golden leaves, all `LeavesBlock`s
# upstream; the item-side tag is written below too, so the gold-fiber recipe's
# `#minecraft:leaves` ingredient accepts them as the jar's does).
MINEABLE_PICKAXE = {
    "values": [
        f"{MOD}:nature_altar",
        f"{MOD}:gold_brick",
        f"{MOD}:infused_stone",
        f"{MOD}:moss_generator",
        f"{MOD}:generator_limit_remover",
        f"{MOD}:nether_grass",
        # Both catalysts are in the jar's pickaxe tag (ModRegistry.java:101-102).
        f"{MOD}:crushing_catalyst",
        f"{MOD}:conversion_catalyst",
        # Both altar block outputs are in it too (ModRegistry.java:108,144).
        f"{MOD}:infused_iron_block",
        f"{MOD}:tainted_gold_block",
    ]
}
# The jar's dirt tag (`nether_grass` is its only value): the block counts as
# dirt upstream, so vanilla dirt checks see it the same way here.
DIRT_TAG = {"values": [f"{MOD}:nether_grass"]}
SMALL_FLOWERS = {"values": [f"{MOD}:aura_bloom"]}
LEAVES_TAG = {
    "values": [
        f"{MOD}:golden_leaves",
        f"{MOD}:ancient_leaves",
        f"{MOD}:decayed_leaves",
    ]
}
# The jar's axe tag (`IAxeBreakable` blocks), filtered to the carried blocks:
# the flower generator's entry was missed in 0.2.9 (only its pickaxe absence
# was checked); both generators carry it now.
MINEABLE_AXE = {
    "values": [
        f"{MOD}:flower_generator",
        f"{MOD}:oak_generator",
    ]
}

# The `gold_fiber` recipe names `c:nuggets/gold`, which the prepared 26.3 root
# does not ship; an unknown tag is an empty ingredient, so it is written.
# The ore-spawn effect reads the NeoForge common ore tags the same way
# (`ModRecipes.ore` registers `c:ores/<family>`; the jar ships none of
# them, NeoForge supplies them upstream). The prepared root ships only
# the `minecraft:<family>_ores` spellings, so the common tags are
# written here with the prepared root's vanilla members in vanilla
# order (stone-hosted first, gold's nether ore second as
# `minecraft:gold_ores` lists it). Only the families vanilla defines
# are carried; the modded families (tin, lead, ...) stay memberless and
# the effect's renormalized pick skips them, as upstream's re-pick loop
# skips empty tags. The nether families are the same shape over the
# nether-hosted member: each `ores/nether/<family>` carries the ore
# block vanilla lists first under `minecraft:<family>_ores` (gold's is
# `nether_gold_ore`, the member `minecraft:gold_ores` lists), and
# `ores/quartz` carries `nether_quartz_ore`, the tail of
# `minecraft:ores`. The deepslate variants stay overworld-only, as
# they are in the prepared root's lists for the nether's sake.
CONVENTION_TAGS = {
    "data/c/tags/item/nuggets/gold.json": {"values": ["minecraft:gold_nugget"]},
    "data/c/tags/block/ores/coal.json": {
        "values": ["minecraft:coal_ore", "minecraft:deepslate_coal_ore"]
    },
    "data/c/tags/block/ores/iron.json": {
        "values": ["minecraft:iron_ore", "minecraft:deepslate_iron_ore"]
    },
    "data/c/tags/block/ores/gold.json": {
        "values": [
            "minecraft:gold_ore",
            "minecraft:nether_gold_ore",
            "minecraft:deepslate_gold_ore",
        ]
    },
    "data/c/tags/block/ores/diamond.json": {
        "values": ["minecraft:diamond_ore", "minecraft:deepslate_diamond_ore"]
    },
    "data/c/tags/block/ores/lapis.json": {
        "values": ["minecraft:lapis_ore", "minecraft:deepslate_lapis_ore"]
    },
    "data/c/tags/block/ores/redstone.json": {
        "values": ["minecraft:redstone_ore", "minecraft:deepslate_redstone_ore"]
    },
    "data/c/tags/block/ores/emerald.json": {
        "values": ["minecraft:emerald_ore", "minecraft:deepslate_emerald_ore"]
    },
    "data/c/tags/block/ores/copper.json": {
        "values": ["minecraft:copper_ore", "minecraft:deepslate_copper_ore"]
    },
    "data/c/tags/block/ores/nether/coal.json": {"values": ["minecraft:coal_ore"]},
    "data/c/tags/block/ores/nether/iron.json": {"values": ["minecraft:iron_ore"]},
    "data/c/tags/block/ores/nether/gold.json": {"values": ["minecraft:nether_gold_ore"]},
    "data/c/tags/block/ores/nether/diamond.json": {"values": ["minecraft:diamond_ore"]},
    "data/c/tags/block/ores/nether/lapis.json": {"values": ["minecraft:lapis_ore"]},
    "data/c/tags/block/ores/nether/redstone.json": {"values": ["minecraft:redstone_ore"]},
    "data/c/tags/block/ores/nether/emerald.json": {"values": ["minecraft:emerald_ore"]},
    "data/c/tags/block/ores/nether/copper.json": {"values": ["minecraft:copper_ore"]},
    "data/c/tags/block/ores/quartz.json": {"values": ["minecraft:nether_quartz_ore"]},
    # The nether-grass growth effect converts `Tags.Blocks.NETHERRACKS`
    # blocks; that NeoForge common tag is `c:netherracks`, whose only
    # vanilla member is `minecraft:netherrack`. Same shape as the ore tags
    # above: the prepared root ships no `c:` tags, so it is written here.
    "data/c/tags/block/netherracks.json": {"values": ["minecraft:netherrack"]},
}

def ingredient(value):
    """One 1.21.1 ingredient object as 26.3's bare `id` / `#tag` string.

    Both halves matter: a shaped recipe's `key` and a shapeless recipe's
    `ingredients` list use the same object form in 1.21.1, and a leftover
    `{"item": …}` is rejected at load by 26.3 (`recipes: invalid ingredient`),
    so the recipe parses to nothing. A list of alternatives is already the 26.3
    shape and is returned untouched.
    """
    if isinstance(value, dict) and "tag" in value:
        return f"#{value['tag']}"
    if isinstance(value, dict) and "item" in value:
        return value["item"]
    return value


def upgrade_recipe(recipe: dict) -> dict:
    """The carry pipeline's 1.21.1 -> 26.3 ingredient upgrade."""
    for key, value in list(recipe.get("key", {}).items()):
        recipe["key"][key] = ingredient(value)
    ingredients = recipe.get("ingredients")
    if isinstance(ingredients, list):
        recipe["ingredients"] = [ingredient(value) for value in ingredients]
    return recipe


def upgrade_loot(loot: dict) -> dict:
    """The carry pipeline's loot upgrade: one `condition` object per level.

    26.3 spells every `conditions` list singular, at pool level and at entry
    level alike (the `nether_grass` alternatives child carries its silk-touch
    match there), so the conversion walks the whole table. A list with more
    than one condition is their conjunction: `minecraft:all_of` with `terms`,
    exactly the shape the pin's own carry writes (`horizon-port-pack`'s
    `upgrade_loot`). The golden leaves need it: their entry requires both
    `survives_explosion` and the `stage=3` block-state property.
    """
    def upgrade(condition: dict) -> dict:
        condition = dict(condition)
        kind = condition.pop("condition").split(":")[-1]
        # 26.3's registry spells the block-state test `match_block`, with
        # `blocks` and `state`; the 1.21.1 jar's `block_state_property` (with
        # `block`/`properties`) is no longer a registered loot condition id,
        # and the pin validates every referenced id against the 26.3 registry
        # (the game refuses the whole datapack otherwise). The evaluator reads
        # both spellings, so the rename keeps the drop identical.
        if kind == "block_state_property":
            kind = "match_block"
            if "block" in condition:
                condition["blocks"] = condition.pop("block")
            if "properties" in condition:
                condition["state"] = condition.pop("properties")
        condition["type"] = f"minecraft:{kind}"
        return condition

    def walk(node):
        if isinstance(node, dict):
            conditions = node.pop("conditions", None)
            if conditions:
                terms = [upgrade(condition) for condition in conditions]
                node["condition"] = (
                    terms[0]
                    if len(terms) == 1
                    else {"type": "minecraft:all_of", "terms": terms}
                )
            for value in node.values():
                walk(value)
        elif isinstance(node, list):
            for value in node:
                walk(value)

    walk(loot)
    return loot


def write(relative: str, data) -> None:
    path = CONTENT / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(data, bytes):
        path.write_bytes(data)
    else:
        path.write_text(json.dumps(data, indent=2, sort_keys=True) + "\n")


def main() -> None:
    raw = JAR.read_bytes()
    digest = hashlib.sha1(raw).hexdigest()
    if digest != JAR_SHA1:
        raise SystemExit(f"jar SHA-1 {digest} is not the pack record {JAR_SHA1}")
    archive = zipfile.ZipFile(JAR)

    # Remove only what this script owns, so a hand-added patches/ file survives.
    for folder in ("assets", "data"):
        shutil.rmtree(CONTENT / folder, ignore_errors=True)

    for name in CARRIED:
        write(name, archive.read(name))
    gen_textures.write_all()
    for name, edit in MODEL_OVERRIDES.items():
        model = json.loads((CONTENT / name).read_text())
        edit(model)
        write(name, model)
    for name in LOOT:
        write(name, upgrade_loot(json.loads(archive.read(name))))
    for name in RECIPES:
        write(name, upgrade_recipe(json.loads(archive.read(name))))

    for name in ALL_BLOCKS + ITEMS:
        write(f"assets/{MOD}/items/{name}.json", item_definition(name))
    for name, declaration in BLOCK_DECLARATIONS.items():
        write(f"data/{MOD}/horizon/block/{name}.json", declaration)
    for name, declaration in ITEM_DECLARATIONS.items():
        write(f"data/{MOD}/horizon/item/{name}.json", declaration)
    for name, declaration in EFFECT_DECLARATIONS.items():
        write(f"data/{MOD}/horizon/mob_effect/{name}.json", declaration)
    write(f"data/{MOD}/horizon/creative_tab/natures_aura.json", TAB)
    write("data/minecraft/tags/block/mineable/pickaxe.json", MINEABLE_PICKAXE)
    write("data/minecraft/tags/block/mineable/axe.json", MINEABLE_AXE)
    write("data/minecraft/tags/block/small_flowers.json", SMALL_FLOWERS)
    write("data/minecraft/tags/block/leaves.json", LEAVES_TAG)
    write("data/minecraft/tags/item/leaves.json", LEAVES_TAG)
    write("data/minecraft/tags/block/dirt.json", DIRT_TAG)
    for relative, data in CONVENTION_TAGS.items():
        write(relative, data)

    files = sorted(
        p for folder in ("assets", "data") for p in (CONTENT / folder).rglob("*") if p.is_file()
    )
    print(f"{len(files)} files under {CONTENT}/assets and {CONTENT}/data")
    for path in files:
        print(" ", path.relative_to(CONTENT))


if __name__ == "__main__":
    main()
