# Nature's Aura for Horizon

A native Horizon port of [Nature's Aura](https://github.com/Ellpeck/NaturesAura)
41.10 (MIT) by Ellpeck. It implements the mod's aura economy and the families
this campaign has carried so far: the chunk aura store with its drain spots,
the aura bloom and the gated generators, the nature's altar with its multiblock
and its recipe table, the aura-driven drain-spot effects, and the blocks, items
and effects they need. Since 2026-11-18 it is one **flat SDK package**
(`naturesaura.hmod`, `api = "0.2"`), which carries the code, `assets/` and
`data/` together.

## What works

- **Aura drain spots.** A chunk carries `pos -> amount` spots (its base is
  1,000,000 aura), kept in a typed chunk attachment and summed over a radius, as
  the original's `AuraChunk` does. Producers store into the lowest spot in
  radius 35, consumers drain the highest in radius 20, and the effects move aura
  between spots with upstream's arithmetic.
- **The generators**: the aura bloom (150,000 aura once when it appears, no
  cap, as upstream), the moss generator (5,000 per stripped mossy block), the
  flower generator (25,000 diminished by recent consumption) and the oak
  generator (100,000 for a fancy-oak growth downgraded to plain oak), the last
  three under upstream's `2 x 1,000,000` radius-35 cap, with the generator limit
  remover bypassing it.
- **The nature's altar** (`naturesaura:nature_altar`) inside its 9x4x9
  multiblock: it pulls up to 300 aura a tick out of the area into its own
  500,000 container (in the Overworld and the Nether, as upstream), fills an
  aura-container item in its slot, and otherwise transmutes one item at a time.
- **All 36 altar recipes**: the catalyst-free ones (`iron_ingot -> infused_iron`
  15,000 aura / 80 ticks, `stone -> infused_stone` 7,500 / 40,
  `gold_ingot -> tainted_gold` 3,000 / 300, plus `iron_block ->
  infused_iron_block` 135,000 / 700 and `gold_block -> tainted_gold_block`
  27,000 / 2,625), and the jar's 31 catalyst-gated ones: the altar reads the
  block on top of each of its four lower gold pillars and admits a recipe when
  its catalyst (`crushing_catalyst` or `conversion_catalyst`) stands there.
- **Materials**: the gold bricks the multiblock needs are craftable in-game
  (`gold nuggets + short grass + leaves -> gold_fiber`, then
  `stone_bricks + gold_fiber -> gold_brick`); both catalyst blocks, gold powder,
  gold leaf, the aura bottle and the two altar block outputs are carried, so the
  altar's `gold_powder` row (gold leaf -> four gold powder, 2,000 aura / 20 ticks)
  runs, and an end-typed `aura_bottle` runs the `breath` row (dragon breath,
  20,000 aura / 80 ticks).
- **The drain-spot effects** this port carries: grass death (grass to coarse
  dirt, leaves to decayed leaves, nether grass to netherrack), plant boost,
  nether decay's degrade branch, balance, spread (with the fizzle-out), the
  breathless effect (with its carried mob effect), explosion, anger,
  replenishing and cache recharge.
- **Aura containers and powders**: the aura cache's altar fill and shift
  recharge, the effect-powder item with its inhibitor entity, and the nether
  grass growth, decay and bonemeal spread.
- **Drained-spot and block ticks**: decayed leaves and an emptied ancient
  leaves decay on their random tick, a covered nether grass decays to
  netherrack on its random tick, and the golden leaves step their own stage up
  on a random tick (0 to 3) and, past stage 1, convert a neighbouring leaf into
  golden leaves. Their stage-3 loot drops a gold leaf at a 0.75 chance, and one
  gold leaf crafts two gold powder in a crafting table. A gold fiber used on a
  leaf converts the clicked block to golden leaves, copying its distance and
  persistent (stage 0), and is spent; any other block is left alone.
- **The gold powder wire**: the placed form of the carried powder connects to
  other gold powder only (redstone-wire-style `none`/`side`/`up` sides on all
  four directions, drawn with the artefact's own shape table and no collision),
  carries no redstone signal - a lever beside it neither connects nor lights a
  lamp through it - and pops off when its support goes. Its dust renders the
  artefact's gold tint (`0xf4cb42`) through the block-colour registration, in
  every connection state.
- **The aura bottle's fill**: an empty bottle fills from the area - through a
  dispenser or the rebottling bottle's right click - with the dimension's aura
  type in its `naturesaura:aura_bottle_data` component, draining exactly 20,000
  from the fullest spot in radius 30; a deep debt (area at most -100,000) gives
  a vacuum bottle instead, and an area in between gives nothing.

## What does not work yet (by design — see `FINDINGS.md` §3.1)

The mod's remaining blocks and items (the other 60-odd blocks and 130-odd
items), the aura trove, the RF converter, the tree ritual, the
offering table, the altars of birthing, the guide book, worldgen for the
bloom, and the client aura overlay and particle work. Some families stay
`blocked(...)` on the pin's missing surface and are recorded in `notes.md`:
the grass-die bush branch (no faithful target set), the animal breed write (no
love setter), the inhibitor retrieval in-game (ctl cannot target general
entities), and the nether-decay fire branch (no public fire helper). The
altar's own crafting recipe is a tree ritual upstream, so this port gives it
none.

## Playing it

The mod is delivered as **one file**, `naturesaura.hmod`: content and code in one
package, as the SDK format defines. Install it once — there is no separate content
package to add. The launcher builds it against the exact Horizon / Mixins commits
the manifest pins.

In game: `give naturesaura:aura_bloom`, plant it on dirt or grass, then build the
altar's multiblock around where the altar will stand (`FINDINGS.md` §2.3 has the
four pattern layers: 20 planks, 16 stone bricks, 4 fancy bricks and 8 gold bricks
on a 9x4x9 frame, the altar one block above the bottom layer's centre), place the
altar, and right-click it with an iron ingot. 80 ticks later it holds infused
iron; a right click with an empty hand takes it off. A recipe input is not taken
back by hand — only a finished product is (a hopper can take either, as
upstream's `canExtract` refuses an input too).

## Commands

| Command | What it does |
|---|---|
| `/naturesaura aura <x> <y> <z> [radius]` | the area's aura (base + spots), its spot sum and count |
| `/naturesaura spot <x> <y> <z>` | one spot's amount |
| `/naturesaura altar <x> <y> <z>` | completeness, container, recipe, slot and area |
| `/naturesaura altar-build <x> <y> <z>` | *(op)* builds the multiblock frame, for tests |
| `/naturesaura drain <x> <y> <z> <amount>` | *(op)* drains a spot |
| `/naturesaura altar-aura <x> <y> <z> <amount>` | *(op)* sets the altar's container |

## Building

```
cargo test                                        # the pure rules
cargo clippy --all-targets -- -D warnings
cargo fmt --check
rm -f Cargo.lock                                  # see notes.md, migration trap 12
cargo horizon-mod build                           # -> target/horizon-mod/naturesaura.hmod
cp target/horizon-mod/naturesaura.hmod ./naturesaura.hmod
cargo horizon-mod check naturesaura.hmod
cargo horizon-mod fits naturesaura.hmod --build <the manifest's pin>
```

`cargo horizon-mod` fetches `.horizon/sdk/` on first use (gitignored, never packed).
`tools/assemble_content.py` rebuilds `assets/` and `data/` from the pack jar
(SHA-1 checked) and `tools/stamp_license.py` writes the licence copies the content
half carries; `tools/e2e.sh` is the in-game harness and `tools/e2e-all.sh` the
0.1.0 one, kept unchanged.

## Licence

MIT, as upstream. The port records upstream's copyright and licence in `LICENSE`
and `LICENSE-NOTICE.md` (both inside the package, and copied into the content half
as `data/naturesaura/license/`); it is local-only until the maintainer approves
publishing.
