#!/usr/bin/env python3
"""Paint the port's own replacements for the jar's Mojang-derived textures.

The reviewer on PR #4024 blocked 0.2.41 because eight textures under
`assets/naturesaura/textures/` were Mojang's own images or derived from them
(the mod's jar had copied or recoloured vanilla files).  Three were exact
vanilla copies and now reference the vanilla sprite directly in the models
(`block/golden_leaves.png` -> `minecraft:block/oak_leaves`,
`block/oak_generator_bottom.png` -> `minecraft:block/oak_log_top`,
`item/aura_bottle.png` -> `minecraft:item/glass_bottle`).  Five were painted
here from our own pixels in 0.2.42.  The second review round (2026-12-26)
found two more recoloured/shifted copies, painted here from our own pixels in
0.2.43:

  block/nether_grass_top.png  our own dark nether ground with green tufts
  item/bottle_two_the_rebottling.png  our own round-bottom bottle with a cork

All seven are painted deterministically, with the Python standard library only
(zlib + struct):

  block/nether_grass.png      netherrack-like dark ground with a green top band
  block/nether_grass_top.png  our own dark ground with scattered green tufts
  block/oak_generator_top.png wood rings with a green centre
  block/oak_generator.png     bark stripes with a green band
  item/gold_powder.png        our own gold powder pile
  item/effect_powder.png      our own pale powder pile
  item/bottle_two_the_rebottling.png  our own round bottle with a cork

Usage:
    python3 tools/gen_textures.py            # write the seven textures
    python3 tools/gen_textures.py --check    # verify the tree matches the generator
"""

from __future__ import annotations

import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TEXTURES = ROOT / "assets/naturesaura/textures"

# The three exact vanilla copies removed in 0.2.42: their models reference the
# vanilla sprites instead, so these files must not ship.
REMOVED = [
    "block/golden_leaves.png",
    "block/oak_generator_bottom.png",
    "item/aura_bottle.png",
]


def paint(rows: list[str], palette: dict[str, tuple[int, int, int, int]]) -> bytes:
    """A 16x16 RGBA PNG from rows of palette keys (`.` is transparent)."""
    if len(rows) != 16 or any(len(row) != 16 for row in rows):
        raise SystemExit("texture rows must be 16x16")
    raw = bytearray()
    for row in rows:
        raw.append(0)  # PNG filter type 0
        for key in row:
            raw.extend(palette[key])
    return png(16, 16, bytes(raw))


def png(width: int, height: int, raw: bytes) -> bytes:
    def chunk(kind: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + kind
            + data
            + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
        )

    header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def rgb(r: int, g: int, b: int) -> tuple[int, int, int, int]:
    return (r, g, b, 255)


# Dark ground with a ragged green top band: our own pixels, not a copy or a
# recolour of vanilla netherrack.
NETHER_GRASS = paint(
    [
        "GGGGGGGGGGGGGGGG",
        "GGgGGGGgGGGGgGGG",
        "gGggGgGggGgGggGg",
        "dddddddddddddddd",
        "ddpddddddpdddddd",
        "ddddddddddddddpd",
        "dpdddddddddddddd",
        "ddddddpddddddddd",
        "ddddddddddddpddd",
        "dppddddddddddddd",
        "ddddddddpddddddd",
        "dddddddddddddddd",
        "ddddpddddddpdddd",
        "dpdddddddddddddd",
        "ddddddddddpddddd",
        "dddddddddddddddd",
    ],
    {
        "G": rgb(98, 196, 88),
        "g": rgb(58, 140, 58),
        "d": rgb(54, 34, 52),
        "p": rgb(84, 52, 74),
    },
)

# Golden wood grain with a green centre (the oak generator's top): our own
# palette and a diagonal grain, distinct from vanilla oak_log_top.
OAK_GENERATOR_TOP = paint(
    [
        "wwwwwwwwwwwwwwww",
        "wWlWlWlWlWlWlWlw",
        "wlWlWlWlWlWlWlWw",
        "wWlWlmmmmmmWlWlw",
        "wlWlmmmGGmmmWlWw",
        "wWlmmGGggGGmmWlw",
        "wlWmGGggggGGmWlw",
        "wWlmGggggggGmWlw",
        "wlWmGggggggGmWlw",
        "wWlmmGGggGGmmWlw",
        "wlWlmmmGGmmmWlWw",
        "wWlWlmmmmmmWlWlw",
        "wlWlWlWlWlWlWlWw",
        "wWlWlWlWlWlWlWlw",
        "wlWlWlWlWlWlWlWw",
        "wwwwwwwwwwwwwwww",
    ],
    {
        "w": rgb(120, 84, 52),
        "W": rgb(206, 164, 104),
        "l": rgb(170, 124, 72),
        "m": rgb(224, 190, 126),
        "G": rgb(46, 120, 74),
        "g": rgb(86, 168, 96),
    },
)

# Golden bark with a green band (the oak generator's side): same own palette.
OAK_GENERATOR = paint(
    [
        "bbbbbbbbbbbbbbbb",
        "bBBBBBBBBBBBBBBb",
        "bBbBBbBBbBBbBBbb",
        "bBBBBBBBBBBBBBBb",
        "bBbBBbBBbBBbBBbb",
        "bBBBBBBBBBBBBBBb",
        "GGGGGGGGGGGGGGGG",
        "GggGGGggGGGggGGG",
        "GggGGGggGGGggGGG",
        "GGGGGGGGGGGGGGGG",
        "bBbBBbBBbBBbBBbb",
        "bBBBBBBBBBBBBBBb",
        "bBbBBbBBbBBbBBbb",
        "bBBBBBBBBBBBBBBb",
        "bBbBBbBBbBBbBBbb",
        "bbbbbbbbbbbbbbbb",
    ],
    {
        "b": rgb(96, 66, 40),
        "B": rgb(170, 132, 80),
        "G": rgb(46, 120, 74),
        "g": rgb(86, 168, 96),
    },
)

# Our own gold powder pile (the upstream sprite was a recolour of vanilla redstone).
GOLD_POWDER = paint(
    [
        "................",
        "................",
        "................",
        ".......yy.......",
        "......yYYy......",
        ".....yYWWYy.....",
        ".....yYWWYy.....",
        "....yYWWWWYy....",
        "....yYWWWWYy....",
        "...yYYWWWWYYy...",
        "...yYWWWWWWYy...",
        "...yYWWWWWWYy...",
        "....yYWWWWYy....",
        ".....yyyyyy.....",
        "................",
        "................",
    ],
    {
        ".": (0, 0, 0, 0),
        "y": rgb(138, 116, 7),
        "Y": rgb(255, 222, 36),
        "W": rgb(255, 247, 200),
    },
)

# Our own effect powder pile (a pale dust, not vanilla redstone).
EFFECT_POWDER = paint(
    [
        "................",
        "................",
        "................",
        ".......gg.......",
        "......gGGg......",
        ".....gGWWGg.....",
        "....gGWppWGg....",
        "....gGppppGg....",
        "...gGWppppWGg...",
        "...gGppppppGg...",
        "..gGGppppppGGg..",
        "..gGppppppppGg..",
        "...gGppppppGg...",
        "....gggggggg....",
        "................",
        "................",
    ],
    {
        ".": (0, 0, 0, 0),
        "g": rgb(90, 100, 110),
        "G": rgb(150, 160, 175),
        "W": rgb(230, 235, 240),
        "p": rgb(190, 195, 205),
    },
)

# Our own nether-grass top face (the second review round found the jar's
# `nether_grass_top.png` was vanilla `block/grass_block_top.png` recoloured
# pixel for pixel).  Dark ground with scattered green tufts, matching the
# palette of our own `block/nether_grass.png` side; an irregular tuft layout
# of our own, not a copy or recolour of any vanilla texture.
NETHER_GRASS_TOP = paint(
    [
        "dddddddddddddddd",
        "ddGgddddddGgdddd",
        "dGmGgddddGmGgddd",
        "dGGggddddGGggddd",
        "ddggddpddddggddd",
        "dddddddddddddddd",
        "ddddddddddpddddd",
        "dGgddddddddGgddd",
        "dGGgddddddGGgddd",
        "ddggddpddddggddd",
        "dddddddddddddddd",
        "ddddddGgdddddddd",
        "ddpdddGmGgdddddd",
        "ddddddGGggdddddd",
        "dddddddggddddddd",
        "dddddddddddddddd",
    ],
    {
        "d": rgb(54, 34, 52),
        "p": rgb(84, 52, 74),
        "G": rgb(98, 196, 88),
        "g": rgb(58, 140, 58),
        "m": rgb(130, 220, 110),
    },
)

# Our own rebottling bottle (the second review round found the jar's
# `bottle_two_the_rebottling.png` was vanilla `item/glass_bottle.png` shifted
# three pixels left with the cork removed).  A round-bottom flask with its own
# silhouette and palette (green glass, cork in place): not a copy, shift or
# recolour of vanilla glass_bottle.
BOTTLE_TWO_THE_REBOTTLING = paint(
    [
        "................",
        "......CCCC......",
        "......CkkC......",
        ".....llggll.....",
        ".......gg.......",
        ".......gg.......",
        "......sggs......",
        ".....sghhgs.....",
        "....sghhghgs....",
        "...sghhgggghs...",
        "...sghgggggss...",
        "...sggggggggs...",
        "....sggggggs....",
        ".....ssssss.....",
        "................",
        "................",
    ],
    {
        ".": (0, 0, 0, 0),
        "C": rgb(196, 142, 78),
        "k": rgb(140, 92, 44),
        "l": rgb(96, 150, 118),
        "h": rgb(214, 245, 220),
        "g": rgb(140, 200, 160),
        "s": rgb(62, 128, 96),
    },
)

TEXTURES_BY_NAME = {
    "block/nether_grass.png": NETHER_GRASS,
    "block/nether_grass_top.png": NETHER_GRASS_TOP,
    "block/oak_generator_top.png": OAK_GENERATOR_TOP,
    "block/oak_generator.png": OAK_GENERATOR,
    "item/gold_powder.png": GOLD_POWDER,
    "item/effect_powder.png": EFFECT_POWDER,
    "item/bottle_two_the_rebottling.png": BOTTLE_TWO_THE_REBOTTLING,
}


def write_all() -> None:
    for name, data in TEXTURES_BY_NAME.items():
        path = TEXTURES / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    for name in REMOVED:
        path = TEXTURES / name
        if path.exists():
            path.unlink()


def check() -> int:
    problems: list[str] = []
    for name, data in TEXTURES_BY_NAME.items():
        path = TEXTURES / name
        if not path.is_file():
            problems.append(f"{name}: missing")
        elif path.read_bytes() != data:
            problems.append(f"{name}: differs from the generator")
    for name in REMOVED:
        if (TEXTURES / name).exists():
            problems.append(f"{name}: must not ship (vanilla sprite is referenced instead)")
    if problems:
        for problem in problems:
            print(f"gen_textures.py --check: {problem}")
        return 1
    print(
        f"gen_textures.py --check: {len(TEXTURES_BY_NAME)} own textures match the generator, "
        f"{len(REMOVED)} vanilla-copy files absent"
    )
    return 0


def main() -> int:
    if sys.argv[1:] == ["--check"]:
        return check()
    if sys.argv[1:]:
        raise SystemExit("usage: gen_textures.py [--check]")
    write_all()
    print(f"gen_textures.py: wrote {len(TEXTURES_BY_NAME)} own textures, removed {len(REMOVED)} copies")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
