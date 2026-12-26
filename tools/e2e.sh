#!/usr/bin/env bash
# In-game check for Nature's Aura: the slice-1 aura loop **and** the three carried
# crafting recipes.
#
#  A-F  an aura bloom stores 150,000 aura in its chunk's drain spots, and a
#       nature's altar inside its multiblock pulls that aura into its own
#       container and turns an iron ingot into infused iron for exactly the
#       recipe's cost — while an altar outside a multiblock and an altar in an
#       area with no aura do nothing.
#  G    all four carried recipes craft in a real crafting table: their declared id
#       and count, the grid emptied, the distinctive ingredient consumed, and two
#       wrong-ingredient controls that craft nothing. The server's load log is
#       asserted clean of `recipes: invalid ingredient`, because a recipe in the
#       1.21.1 `{"item": …}` dialect parses to nothing and crafts nothing.
#  H    every carried item is give-able and reads back, every carried block
#       places and reads back, and an unknown id is refused.
#  I    every carried loot table drops its block when broken, with a vanilla
#       block as the harness's differential.
#  J    a drained spot (negative amount, negative radius-50 area) turns grass
#       into coarse dirt on the next second, while an undrained spot (>= 0)
#       under the same grass leaves it alone. SELFTEST=effect inverts the
#       drained patch's assertion and must FAIL.
#  K    the same effect's leaf branch: leaves in the installed game's merged
#       `minecraft:leaves` tag become `naturesaura:decayed_leaves` at a drained
#       spot, while oak leaves at a spot >= 0 stay oak leaves.
#       SELFTEST=effect-leaf inverts the drained assertion and must FAIL.
#  L    the other half of the runtime tag test: a non-leaf (stone) at a drained
#       spot stays stone while the drained oak leaves of phase K decayed.
#       SELFTEST=leaftag inverts the stone assertion and must FAIL.
#  M    the moss generator: with the radius-35 area tuned to 1,995,000 it strips
#       a mossy block to its clean block and generates exactly 5,000 aura; at
#       2,000,000 without a limit remover below it still strips the moss but the
#       parsed area is unchanged; with `generator_limit_remover` below it
#       generates its 5,000 anyway. SELFTEST=generator-cap inverts the refused
#       area assertion and must FAIL.
#  N    the flower generator: with the radius-35 area tuned to 1,975,000 it
#       consumes a fresh poppy and generates exactly 25,000 aura; at 2,000,000
#       without a limit remover below it still consumes the poppy (its amount
#       now diminished to 24,500 by the first consumption) but the parsed area
#       is unchanged; with `generator_limit_remover` below it consumes the
#       next poppy and generates its diminished 24,000 past the cap.
#       SELFTEST=flower-cap inverts the refused area assertion and must FAIL.
#  O    the oak generator: a fancy-oak sapling growth within 10 blocks is
#       downgraded to plain oak and queued; with the radius-35 area tuned
#       to 1,900,000 the queued tree's log generates exactly 100,000 aura
#       (the tree stays); at 2,000,000 without a limit remover fifteen
#       further growths leave the area unchanged; with
#       `generator_limit_remover` below the next fancy growth generates
#       its 100,000 past the cap. Fancy is drawn 1 time in 10 (the oak
#       grower's weights), so each leg bonemeals fresh saplings until its
#       fancy growth lands. SELFTEST=oak-cap inverts the refused area
#       assertion and must FAIL.
#  P    the plant-boost drain-spot effect: a positive spot whose radius-30
#       area is 1,600,000 bonemeals the sapling on that spot (through the
#       pin's public LevelRef::bone_meal handle) and drains exactly 3,500
#       aura per charged pass from the fullest spot in radius 25, until the
#       sapling has grown into an oak log and further passes charge nothing;
#       a sapling 100 blocks away at spot 0 stays a sapling.
#       SELFTEST=effect-plant inverts the grown assertion and must FAIL.
#  Q    the nether-decay drain-spot effect, in the Nether: a negative spot
#       whose radius-50 area is negative degrades the glowstone on that spot
#       to netherrack within one effect second, while the same glowstone at
#       an undrained spot 100 blocks away stays glowstone.
#       SELFTEST=effect-netherdecay inverts the drained assertion and must FAIL.
#  R    the balance drain-spot effect: a 600,000 rich spot hands exactly
#       spot/50 (12,000) to the deepest indebted spot in its radius-80
#       transfer radius every 200 ticks, the radius-80 area sum is conserved,
#       and a 99,000 control spot below the 100,000 floor is untouched.
#       SELFTEST=effect-balance inverts the rich-spot assertion and must FAIL.
#  S    the spread drain-spot effect: a 600,000 rich spot whose radius-25
#       area deviates by exactly 1,000,000 (a 400,000 partner spot inside
#       radius 25) moves exactly 72% (432,000) within one effect second into
#       the emptiest offsets 15 blocks out — Down twice (144,000), Up, North,
#       South and West once each (72,000), East nothing (the partner lifts
#       its area) — the radius-25 sum is conserved, and a 400,000 control
#       below the 500,000 floor is untouched. No indebted spot sits within
#       balance's radius 80, so no balance boundary can move the rich spot
#       inside the read window (and the reads poll every few ticks, so the
#       first changed read is the one-pass outcome).
#       SELFTEST=effect-spread inverts the rich-spot assertion and must FAIL.
#  T    the breathless drain-spot effect: at a -2,500,000 spot (radius-50
#       area -1,500,000: dist 30, amp 0) the living cow inside the inflated
#       box gains naturesaura:breathless (parsed amplifier 0, duration in
#       (200, 300]) through `/data get entity … active_effects`, while the
#       cow 100 blocks east at spot 0 carries none. Balance cannot reach
#       the spot (nearest rich spot 100 west, outside radius 80); spread
#       fills the debt twice but conserves the radius-50 area.
#       SELFTEST=effect-breathless inverts the inside-cow assertion and
#       must FAIL.
#  U    the explosion drain-spot effect: a lone -29,000,000 spot at least
#       200 blocks from every other spot (radius-85 area -28,000,000, so
#       chance 0 always fires, strength 5, dist 100) sets off a surface
#       blast at its column within one 40-tick boundary; the floor cells at
#       and beside the column are destroyed while the patch 200 blocks east
#       at spot 0 stays dirt. Spread fills conserve the radius-85 area
#       (recipients sit within 29 of the spot).
#       SELFTEST=effect-explosion inverts the destroyed-cell assertion and
#       must FAIL.
#  V    the anger drain-spot effect: at a -2,500,000 spot (radius-50 area
#       -1,500,000, dist 30) the untamed wolf inside the inflated box gains
#       the player as its persistent anger target — parsed via
#       `/data get entity … angry_at` (the pin's save key for the Java
#       `AngryAt`) — while the wolf 100 blocks east at spot 0 carries
#       none. The player stands in survival (the pin refuses a creative
#       target) with resistance, 20 blocks away. The accepted ints name
#       the player in either representation the pin saves: the
#       single-player reference UUID `offline_uuid("Player")` (a direct
#       `Who::Player` write) or the joined account's entity UUID (the
#       live player the effect's `Mob.set_target` resolves to, from
#       which the mob's own tick derives its persistent anger); the
#       baseline must carry neither. SELFTEST=effect-anger inverts the
#       inside-wolf assertion and must FAIL.
#  W    the replenishing drain-spot effect: at a -2,500,000 spot in the
#       Overworld the ancient leaves on the spot passively drain exactly
#       500 aura (of their full 2,000 container) back into the spot within
#       one effect second, while the leaves 100 blocks east at spot 0 keep
#       their full 2,000. Twenty 80,000 partner spots inside radius 25 hold
#       the radius-25 area at exactly 100,000 (deviation 900,000), below
#       spread's 1,000,000 floor, and each partner sits below balance's
#       100,000 floor, so no other effect can move the debt inside the read
#       window; the debt is drained last, after the partners are tuned.
#       SELFTEST=effect-replenishing inverts the risen-spot assertion and
#       must FAIL.
#  X    the cache-recharge drain-spot effect: a lone 600,000 spot (radius-20
#       area 1,600,000, count 1: dist 15, amount 6,400) stores exactly 6,400
#       aura into the player's aura cache within one effect second while the
#       player stands inside the inflated box, read back through the stack's
#       `naturesaura:aura_data` component; with the player 100 blocks east at
#       spot 0 the same passes gain the cache nothing and move no aura.
#       SELFTEST=effect-cacherecharge inverts the stored assertion and
#       must FAIL.
#  Y    the effect-powder system: a plant_boost powder stack (30, its range)
#       placed on the bloom over a 600,000 spot (radius-30 area 1,600,000)
#       leaves an inhibitor entity above it; the sapling planted under it
#       stays a sapling and the spot keeps exactly 600,000 through charged
#       passes, while the sapling on the equal spot 100 blocks east grows
#       and drains multiples of 3,500. Retrieval by hitting the inhibitor
#       is blocked at this pin (no local-player attack targeting for
#       general entities); the swing's no-op is asserted in game.
#       SELFTEST=effect-powder inverts the powdered sapling's assertion
#       and must FAIL.
#  Z    the animal effect's hatch branch: at a lone 600,000 spot (radius-30
#       area 1,600,000, dist 10) an egg item entity summoned at Age 3000
#       (half the 6000 lifespan) stays unhatched with its count intact
#       through a 200-tick boundary with no powder over it; once an animal
#       powder (count 30) stands over it, the next 200-tick boundary
#       hatches a baby chicken at its cell (spawned at exactly age
#       -24,000; the first tight poll reads it in the just-hatched band
#       [-24000, -23900] plus ctl entities baby:true), the egg count falls
#       by exactly one (2 -> 1) and exactly 2,000 drains from the spot
#       (600,000 -> 598,000, radius-30 area 1,600,000 -> 1,598,000), while
#       the aged egg 100 blocks east at spot 0 stays.
#       SELFTEST=effect-animal inverts the hatched-age assertion and
#       must FAIL.
#   AA  ore spawn (OreSpawnEffect): at a positive spot whose radius-30
#       area exceeds 2,000,000 (tuned: main 600,000 + two 300,000 partner
#       spots at +/-28 blocks, area 2,200,000 count 3 — spread stays out
#       at radius-25 deviation 600,000, partner areas stay 1,900,000),
#       stone under an active ore_spawn powder becomes, within one
#       40-tick boundary, the first member of a weighted c:ores family
#       tag (parsed id, membership asserted against the carried tag
#       files), draining (20000 - 2*weight) * 2 from the main spot; the
#       same stone through a powder-free boundary and the stone 100
#       blocks east at spot 0 both stay stone. SELFTEST=effect-ore
#       inverts the converted-block assertion and must FAIL.
#   AB  ore spawn, nether branch (OreSpawnEffect's else arm): the same
#       tune in the Nether (main 600,000 + two 300,000 partners, radius-30
#       area 2,200,000 count 3), netherrack under an active ore_spawn
#       powder becomes, within one 40-tick boundary, the first member of
#       a weighted nether c:ores family tag (ores/nether/* or
#       ores/quartz; parsed id, membership and weight asserted against
#       the carried tag files and ModRecipes' table), draining
#       (20000 - 2*weight) * 2 from the main spot; the same netherrack
#       through a powder-free boundary and the netherrack 100 blocks
#       east at spot 0 both stay netherrack. A nether_grass powder over
#       the patch inhibits the growth effect (its 500-aura drain moved
#       the area read by exactly 500 in two measured runs), so every
#       area read is exact. SELFTEST=effect-ore-nether inverts the
#       converted-block assertion and must FAIL.
#   AC  grass death's nether-grass arm (GrassDieEffect's last branch): at
#       a drained Nether spot (spot -2,500,000, radius-50 area -1,500,000
#       parsed) the mod's nether grass becomes minecraft:netherrack
#       within one effect second — parsed on an off-spot grass-die target
#       cell no nether-decay target touches, since at the spot cell itself
#       the same second's nether-decay pass chains the new netherrack on
#       to soul soil (polled to terminal soul sand as chain evidence) —
#       while the same block 100 blocks east at spot 0 stays nether
#       grass. SELFTEST=effect-nethergrass inverts the converted-block
#       assertion and must FAIL.
#   AD  nether-grass growth (NetherGrassEffect): at a lone 600,000 spot
#       in the Nether (radius-30 area 1,600,000 parsed) an open-topped
#       netherrack in the spot cell becomes naturesaura:nether_grass
#       within one 40-tick boundary for exactly 500 drained from the
#       fullest radius-25 spot (the spot itself); the same cell with
#       stone directly above (face-sturdy-down) stays netherrack with
#       no drain, the same open cell under an active nether_grass
#       powder stays netherrack with no drain, and the netherrack 100
#       blocks east at spot 0 stays netherrack.
#       SELFTEST=effect-nethergrass-grow inverts the grown-block
#       assertion and must FAIL.
#   AE  nether-grass random-tick decay (BlockNetherGrass.randomTick): at
#       spot 0 in a loaded Nether chunk with random_tick_speed raised to
#       1000, a covered nether grass (stone directly above, face-sturdy
#       down) decays to minecraft:netherrack within the bounded poll
#       window (60 polls x 5 ticks = 300 ticks), while its open twin
#       100 blocks east (air above) stays naturesaura:nether_grass.
#       SELFTEST=block-nethergrass-decay inverts the covered assertion
#       and must FAIL.
#   AF  nether-grass bonemeal spread (BlockNetherGrass bonemeal): bone
#       meal on an open-topped nether grass (air above: valid, success
#       always) is parsed consumed (survival inventory delta) and spreads
#       minecraft:grass_block into the air above the source (attempt 0,
#       deterministic) and, within at most NB_MAX_USES uses, into the air above a
#       neighbouring nether grass cell; the walk is random, so the assertion
#       counts grass blocks above the whole patch, never one cell. The
#       nether grass blocks themselves are never converted. The covered
#       twin (stone above) refuses the meal: count kept, nothing spreads.
#       SELFTEST=block-nethergrass-bonemeal inverts the spread assertion
#       and must FAIL.
#   AG  decayed-leaves random tick (BlockDecayedLeaves.randomTick): at
#       random_tick_speed 0 a loaded decayed leaves stays; at 1000 the
#       decay-state cell becomes minecraft:air within the bounded poll
#       window (60 polls x 5 ticks = 300 ticks), while its twin 1600
#       blocks east (long unloaded during the window, read after
#       restoring speed 0) stays naturesaura:decayed_leaves.
#       SELFTEST=block-decayedleaves-decay inverts the decay assertion
#       and must FAIL.
#   AH  ancient-leaves empty-container tick (BlockAncientLeaves
#       .randomTick container branch): replenishing drains the source
#       ancient leaves' container 2000 -> 0 (parsed per pass), then at
#       raised random_tick_speed the cell becomes
#       naturesaura:decayed_leaves within bounded polls, while the
#       full-container twin stays naturesaura:ancient_leaves at 2000.
#       SELFTEST=block-ancientleaves-empty inverts the outcome
#       assertion and must FAIL.
#   AI  the altar's aura-container item branch (BlockEntityNatureAltar
#       .tick): a complete altar whose radius-20 area is a deficit (it
#       pulls nothing) has its container set to 401,000 and an empty
#       aura cache (capacity 400,000) put in its slot; after 420 ticks
#       the container parses exactly 1,000, the aura the cache could not
#       take, so the cache took its full 400,000 at 1000 a tick.
#       SELFTEST=altar-fill inverts the container assertion and must FAIL.
#   AJ  the aura cache's shift-recharge (ItemAuraCache.inventoryTick): a
#       sneaking player carrying a cache with aura repairs the selected
#       carried pickup (naturesaura:infused_iron_pickaxe) by exactly one
#       damage point for exactly 300 aura, once per tick until the cache is
#       empty; an unselected pickaxe and a released shift key move nothing.
#       SELFTEST=cache-item inverts the repair assertion and must FAIL.
#   AK  the altar's catalyst recipes (BlockEntityNatureAltar.tick's four
#       catalyst stacks + getRecipeForInput): a complete altar over a
#       drained area, its container set to a known amount, a crushing
#       catalyst on one lower gold pillar turns bone into six bone meal
#       for exactly 3,000 aura; a conversion catalyst turns an apple into
#       an egg for exactly 5,000; plain stone on every cell leaves the
#       bone and the container untouched.
#       SELFTEST=altar-catalyst inverts the crushing assertion and must FAIL.
#   AL  the altar's two block-output recipes (the jar's last rows):
#       iron_block -> infused_iron_block (135,000 aura / 700 ticks) and
#       gold_block -> tainted_gold_block (27,000 / 2,625), spending
#       ceil(aura/time) a tick, so the container falls by exactly 135,100
#       and 28,875 over the runs; three -400,000 spots hold the pull area
#       negative so nothing else moves the container; dirt in the slot (a
#       no-recipe input - plain stone is the infused-stone recipe's) leaves
#       it untouched.
#       SELFTEST=altar-block inverts the iron-block output and must FAIL.
#   AM  the altar's gold_powder row (the jar's crushing row whose input was
#       uncarried): a complete altar over a drained area, its container set
#       to a known amount, a crushing catalyst on one lower gold pillar and a
#       carried gold_leaf in the slot turns it into four gold powder in 20
#       ticks for exactly 2,000 aura (20 x ceil(2000/20) = 20 x 100); plain
#       stone on every cell leaves the leaf and the container untouched.
#       SELFTEST=altar-goldleaf inverts the output and must FAIL.
#   AN  the altar's breath row (the jar's conversion row whose input is the
#       aura bottle carrying the end aura type): a complete altar over a
#       drained area, its container set to a known amount, a conversion
#       catalyst on one lower gold pillar and an end-typed aura bottle in the
#       slot turns it into dragon breath in 80 ticks for exactly 20,000 aura
#       (80 x ceil(20000/80) = 80 x 250); an overworld-typed bottle in the same
#       place is left untouched with the container unchanged.
#       SELFTEST=altar-breath inverts the output and must FAIL.
#   AP  the golden leaves (BlockGoldenLeaves): a stage-0 golden leaves ringed
#       by persistent oak leaves steps its stage to 3 on random ticks at
#       random_tick_speed 1000 and converts a neighbour to
#       naturesaura:golden_leaves; ten stage-3 breaks drop at least one
#       gold leaf (the 0.75 loot) while ten stage-0 breaks drop none (the
#       block_state_property gate).
#   AQ  the gold fiber's use-on (ItemGoldFiber.useOn -> BlockGoldenLeaves
#       .convert): right-clicking an oak leaves block with a fiber turns it
#       into naturesaura:golden_leaves copying its distance/persistent
#       (stage 0) and spends exactly one fiber; stone is left alone and no
#       fiber is spent. SELFTEST=goldfiber inverts the converted-block
#       assertion and must FAIL.
#   AR  the gold powder wire (BlockGoldPowder): an isolated wire keeps none on
#       every side; a second wire beside it draws side toward it; a powered
#       lever beside the wire draws none and leaves a redstone lamp on the
#       wire's other side unlit (and flipping it back changes neither); a wire
#       above a full neighbour reads up; a wire whose support is removed pops
#       off. SELFTEST=goldpowder inverts the lever-side assertion and must FAIL.
#   AS  the aura bottle's fill (ItemAuraBottle.create): at a fresh area
#       (1,000,000) the rebottling bottle's right-click gives one typed
#       naturesaura:aura_bottle (naturesaura:overworld) and drains exactly
#       20,000 from the spot; an area tuned to exactly 0 gives nothing and
#       spends nothing; a -200,000 area gives naturesaura:vacuum_bottle with
#       no drain; a complete altar's parsed 10,000-aura container stays
#       10,000 across the fill (the chunk spots are the source, not the
#       altar); and a dispenser of empty glass bottles dispenses a typed
#       bottle at a fresh area, draining its 20,000. SELFTEST=aura-bottle
#       inverts the filled bottle's type assertion and must FAIL.
#   AT  the aura bottle's per-type item tint (`ItemAuraBottle.getItemColor`):
#       an overworld-typed bottle's `layer1` overlay carries the green
#       0x89cc37 tint while its `layer0` body cork stays red (untinted);
#       an end-typed bottle beside it in the inventory hotbar carries no
#       green overlay (its 0x302624 type colour is dark neutral). The
#       parsed frame assertion reads the open inventory's bottom row.
#       SELFTEST=bottletint inverts the overworld bottle's green assertion
#       and must FAIL.
#
# The game is a launcher-built client that carries the flat `.hmod` (the SDK
# format, 2026-11-18): no `--dev-mod`, because `assets/` and `data/` travel in
# the same package as the code. The run is `--offscreen` (not `--headless`):
# `click-slot`, which phase G needs, requires a renderer.
#
#   eval "$(ports/tools/launcher-game.sh env naturesaura)"
#   ports/tools/build-slot.sh run --job e2e-naturesaura --port ports/naturesaura \
#       --step e2e -- bash ports/naturesaura/tools/e2e.sh
#
# CONTROL=1 first launches the unmodded client of the same build (CONTROL_GAME)
# and asserts the aura command and the bloom block are unknown there, so the
# content demonstrably comes from this package; the same run then fails in
# phase A (no `/naturesaura` command) and ends EXIT:1. SELFTEST=1 breaks the
# conservation assertion on purpose (it must FAIL), proving the check can fail.
#
# Every mod command is typed with `ctl chat "/cmd"` because `ctl command` runs
# the console path and bypasses the native `perform_command` hook.
#
# The arena is the Overworld, high above the terrain at x=200, z=0: a dirt floor
# at y=199 with clear air above it. The altar stands at (200, 200, 0), which is
# where the multiblock's pattern puts it; the bloom is planted at (206, 200, -6),
# six blocks away and inside the altar's 20-block aura radius. The crafting
# table stands at (196, 200, 8), on the same floor and outside the frame.
set -Eeuo pipefail
export LC_ALL=C
[ -z "${NA_DEBUG:-}" ] || set -x

CONTROL=${CONTROL:-0}
SELFTEST=${SELFTEST:-0}
KEEP=${KEEP:-0}

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
NEW_PIN_BIN=$CLONE/ports/_shared/bin/horizon-ee172b7
CTL=${CTL:-$NEW_PIN_BIN/horizon-ctl}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
HMOD=${HMOD:-$PORT/naturesaura.hmod}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-/tmp/opencode/naturesaura-e2e.sock}
EVIDENCE=$CLONE/ports/_shared/evidence/naturesaura-e2e
WORLD=NatureAuraE2E
CONTROL_WORLD=NatureAuraControl

# The altar's cell and the arena around it.
AX=200
AY=200
AZ=0
# The bloom's cell (dirt below it, inside the altar's radius).
BX=206
BY=200
BZ=-6
# An altar with no multiblock around it, still inside the bloom's radius.
CX=210
CY=200
CZ=6
# The crafting table: on the same floor, clear of the altar's 9x4x9 frame.
TX=196
TY=200
TZ=8
# The grass-death patch: 64 blocks from the altar, outside its 50-block area
# radius, so this spot alone decides the effect's threshold. The control patch
# is another 100 blocks away, outside the drained spot's 20-block scatter.
GX=150
GY=200
GZ=40
KX=250
KY=200
KZ=40
# The leaf branch's patch: 90 blocks from the grass spot (outside its radius-50
# area) and within the loaded chunk window around the player. Its control is
# 100 blocks away, outside the drained spot's 20-block scatter.
LX=240
LY=200
LZ=40
MX=240
MY=200
MZ=-60
# The runtime-tag patch: a non-leaf at a drained spot must stay put. Sixty
# blocks from the leaf spot (outside its radius-50 area) and inside the loaded
# chunk window around the player; its undrained control is 100 blocks away.
NX=300
NY=200
NZ=40
PX=300
PY=200
PZ=-60
# The moss generator's patch: 60 blocks from the phase-L stone spot (outside its
# radius-35 area), with its own dirt floor. Ten blooms on that floor drained to
# 99,500 each (below balance's floor) tune the radius-35 area to exactly 1,995,000.
OX=360
OY=200
OZ=40
MOSS_AURA=5000
CAP_AREA=2000000
TUNED_AREA=1995000
# The flower generator's patch: 80 blocks from the moss patch (outside both
# radius-35 areas), with its own dirt floor. Seven blooms on that floor plus a
# 75,000 drain tune the radius-35 area to exactly 1,975,000; the blooms sit at
# +6..+12 x, outside the generator's range-3 scan, so they are never candidates.
FX=440
FY=200
FZ=40
FLOWER_AURA=25000
FLOWER_TUNED_AREA=1975000
# The second poppy is diminished by the first consumption (curr 5 -> 24,500);
# the third, with the limit remover below, by both (curr 10 -> 24,000).
FLOWER_SECOND_AURA=24500
FLOWER_THIRD_AURA=24000
FLOWER_PAST_CAP=$((CAP_AREA + FLOWER_THIRD_AURA))
# The oak generator's patch: 80 blocks from the flower patch (outside both
# radius-35 areas), with its own dirt floor. Six blooms tune the radius-35
# area to exactly 1,900,000; the generator stands at EX and each attempt's
# sapling 4 blocks west of it, well inside its radius-10 search. The blooms
# at x+6..+11 are outside every sapling's flower neighbourhood, so the
# plain (not bees) oak grower draws.
EX=520
EY=200
EZ=40
OAK_AURA=100000
OAK_TUNED_AREA=1900000
OAK_PAST_CAP=$((CAP_AREA + OAK_AURA))
# A fancy growth is a weighted draw (the oak grower's 1-in-10 feature weights,
# and only some growths land fancy), so the remover leg can need dozens of
# attempts: 28 was measured once hosted, and run 49887296069 drew none in 60
# on its family-selftest leg. 150 makes that flake negligible without
# changing any asserted value (the loop stops at the first fancy growth).
OAK_MAX_ATTEMPTS=150
# The plant-boost patch: 80 blocks east of the oak patch (outside its
# radius-30 area and radius-25 drain search), with its control sapling
# another 100 blocks east. Four blooms in the sapling's own cell put a
# single 600,000 spot there: radius-30 area 1,600,000, count 1, so
# amount = ceil(1,600,000 / 50,000) = 32 and dist = 10.
PLX=600
PLY=200
PLZ=40
PCX=700
PLANT_BOOST_COST=3500
PLANT_BOOST_SPOT=600000
PLANT_BOOST_AREA=1600000
PLANT_MAX_POLLS=80
# The balance patch: 80 blocks east of the plant patch (outside its radius-30
# area and radius-25 drain search, and outside its 80-block transfer radius).
# The rich spot is four blooms in BLX's cell (600,000); the poor (indebted) spot
# is 40 blocks east, inside the transfer radius min(80, positive/5000) = 80;
# the control spot is a single 99,000 bloom spot 100 blocks east (below
# balance's 100,000 floor, and outside the rich spot's radius-80 area read).
BLX=780
BLY=200
BLZ=40
BPX=820
BCX=880
BALANCE_RICH=600000
BALANCE_POOR=-50000
BALANCE_CONTROL=99000
BALANCE_MAX_POLLS=16
# The spread patch: 100 blocks east of the balance control (outside every
# earlier radius), so no negative spot lies within balance's radius 80 of it
# (the nearest is the balance poor spot at BPX, 160 blocks west): balance can
# never move these spots, at any boundary. The rich spot is four blooms in
# SX's cell (600,000); the partner spot 14 blocks east is drained to 400,000,
# putting the radius-25 area at exactly 2,000,000 (deviation 1,000,000 — a
# lone 600,000 spot's deviation of 600,000 would refuse). The control spot
# 100 blocks east is drained to 400,000, below spread's 500,000 floor.
SX=980
SY=200
SZ=40
SQX=994
SCX=1080
SPREAD_RICH=600000
SPREAD_PARTNER=400000
SPREAD_CONTROL=400000
SPREAD_MOVED=432000
SPREAD_RICH_AFTER=$((SPREAD_RICH - SPREAD_MOVED))
SPREAD_DOWN=144000
SPREAD_SIDE=72000
SPREAD_MAX_POLLS=40
# The breathless patch: a -2,500,000 spot at BRX (radius-50 area -1,500,000,
# so dist 30 and amp 0), with a NoAI cow on the spot and a control cow 100
# blocks east at spot 0. Balance-proof by geometry: the nearest spot at or
# above balance's 100,000 floor is phase S's 400,000 control at SCX=1080,
# exactly 100 blocks west of BRX — outside balance's radius-80 reach, and
# BRX's own spot is negative, so no 200-tick boundary can move the debt
# inside the read window. Spread-proof by sequencing: spread fills the
# debt twice (-2,500,000 -> -700,000 -> -196,000) but every recipient sits
# within radius 50 of BRX, so the radius-50 area stays -1,500,000 and the
# gate (dist 30, amp 0) is unchanged after both fills.
BRX=1180
BRY=200
BRZ=40
BRCX=1280
BREATHLESS_MAX_POLLS=40
# The explosion patch: a lone -29,000,000 spot at EXX (radius-85 area
# -28,000,000: chance 0, strength 5, dist 100), at least 200 blocks from
# every other spot (the nearest is phase T's debt at BRX, 300 blocks west),
# with its control patch 200 blocks east at spot 0. Balance cannot reach it
# (the nearest rich spot is phase S's 400,000 control at SCX=1080, 400
# blocks west, outside radius 80); spread fills conserve the radius-85
# area while their recipients stay within 29 blocks of the spot, and the
# explosion pass runs before spread in registration order, so the first
# 40-tick boundary after the drain fires at the full depth.
EXX=1480
EXY=200
EXZ=40
EXCX=$((EXX + 200))
EXPLOSION_SPOT=-29000000
EXPLOSION_AREA85=-28000000
EXPLOSION_MAX_POLLS=60
# The anger patch: a -2,500,000 spot at ANX (radius-50 area -1,500,000, dist
# 30) 200 blocks east of the explosion control, with an AI wolf on the spot
# and a control wolf 100 blocks east at spot 0. Balance cannot reach it (no
# spot at or above 100,000 within radius 80; its own spot is negative);
# spread fills conserve the radius-50 area; the explosion gate cannot fire
# there (radius-85 area stays near -1,500,000, above its -5,000,000 floor).
ANX=1880
ANY=200
ANZ=40
ANCX=$((ANX + 100))
ANGER_MAX_POLLS=80
# The replenishing patch: a -2,500,000 spot at RPX in the Overworld, 200
# blocks east of the anger patch. Twenty partner blooms inside radius 25,
# each drained to exactly 80,000 (below balance's floor), hold the radius-25
# area at exactly 100,000 once the debt is drained: deviation 900,000 stays
# below spread's 1,000,000 floor at the debt and every partner, so spread
# can never fire inside the read window. The ancient leaves on the spot and
# the control leaves 100 blocks east start with full 2,000-aura containers
# (the block entity's initial compound).
RPX=2080
RPY=200
RPZ=40
RPCX=$((RPX + 100))
REPLENISH_SPOT=-2500000
REPLENISH_AFTER=-2499500
REPLENISH_PARTNERS=20
REPLENISH_PARTNER_SPOT=80000
REPLENISH_AREA_BEFORE=2600000
REPLENISH_AREA_AFTER=100500
REPLENISH_PASSIVE=500
ANCIENT_FULL=2000
ANCIENT_AFTER=$((ANCIENT_FULL - REPLENISH_PASSIVE))
REPLENISH_MAX_POLLS=40
# The cache-recharge patch: a lone 600,000 spot at CRX (four blooms in one
# cell), 200 blocks east of the replenishing debt at RPX. Its radius-20 area
# is exactly 1,600,000 with count 1, so dist = clamp(1600000/3500, 3, 15) = 15
# and amount = ceil(1600000/250/1) = 6,400. Balance cannot reach it (the
# nearest negative spot is the replenishing debt 200 blocks west, outside
# radius 80); spread refuses it (radius-25 deviation 600,000 < 1,000,000).
# The control cell is 100 blocks east at spot 0, outside the inflated box.
CRX=2280
CRY=200
CRZ=40
CRCX=$((CRX + 100))
CACHE_SPOT=600000
CACHE_AREA20=1600000
CACHE_AMOUNT=6400
CACHE_SPOT_AFTER=$((CACHE_SPOT - CACHE_AMOUNT))
CACHE_AREA20_AFTER=$((CACHE_AREA20 - CACHE_AMOUNT))
CACHE_MAX_POLLS=60
# The powder patch (phase Y): two lone 600,000 spots 100 blocks apart (the
# phase-P tune at each), the west one under a plant_boost powder of count 30
# (its range). Nothing else sits within balance's radius 80 or spread's
# radius 25 of either spot.
PDX=2480
PDY=200
PDZ=40
PDCX=$((PDX + 100))
POWDER_COUNT=30
POWDER_MAX_POLLS=40
# The animal-hatch patch (phase Z): a lone 600,000 spot 200 blocks east of
# the powder patch (outside every earlier radius: balance's 80, the hatch
# drain's 35, the area-30 read), control cell 100 blocks east at spot 0.
# Four blooms tune it; the radius-30 area is 1,600,000 (count 1), so
# dist = clamp(1600000/150000, 5, 35) = 10. Spread refuses it (radius-25
# deviation 600,000 < 1,000,000); balance finds no debt within radius 80.
ZX=2680
ZY=200
ZZ=40
ZCX=$((ZX + 100))
ANIMAL_SPOT=600000
ANIMAL_AREA30=1600000
ANIMAL_HATCH_COST=2000
ANIMAL_SPOT_AFTER=$((ANIMAL_SPOT - ANIMAL_HATCH_COST))
ANIMAL_AREA30_AFTER=$((ANIMAL_AREA30 - ANIMAL_HATCH_COST))
ANIMAL_EGG_AGE=3000
ANIMAL_MAX_POLLS=80
# The ore-spawn patch (phase AA): the main spot at ORX (four blooms,
# 600,000) with a 300,000 partner spot (two blooms) 28 blocks each side
# — inside the radius-30 area read (2,200,000, count 3, past the strict
# 2,000,000 floor) but outside radius 25 (deviation 600,000 keeps
# spread out) and outside the partner spots' own radius-30 reads
# (1,900,000 each, refusing). The control stone is 100 blocks east of
# the main spot at spot 0. 200 blocks east of the animal patch.
ORX=2880
ORY=200
ORZ=40
ORWX=$((ORX - 28))
OREX=$((ORX + 28))
ORCX=$((ORX + 100))
ORE_MAIN_SPOT=600000
ORE_PARTNER_SPOT=300000
ORE_AREA30=2200000
ORE_AREA30_AFTER_BASE=2200000
ORE_MAX_POLLS=80
# The ore-spawn nether patch (phase AB): the AA tune replayed in the
# Nether at negative x far from phase Q's debt (600 blocks west), so no
# nether-decay/balance spot interacts. Main spot 600,000 (four blooms)
# with a 300,000 partner 28 blocks each side — radius-30 area 2,200,000
# count 3, radius-25 deviation 600,000 (spread refuses), partner
# radius-30 areas 1,900,000 (their own passes refuse). The control
# netherrack is 100 blocks east at spot 0.
ONX=-1000
ONY=120
ONZ=40
ONWX=$((ONX - 28))
ONEX=$((ONX + 28))
ONCX=$((ONX + 100))
ON_MAIN_SPOT=600000
ON_AREA30=2200000
ON_MAX_POLLS=80
# The nether_grass inhibitor placed over the AB patch: its range is the
# stack count. 64 covers every growth scatter goal of the three spots
# (dist <= 35 around spots within 28 of the main one), and any goal
# outside a 64 cube around the main spot is more than 64 away, so the
# fullest spot its 500 drain can reach is more than 39 away - outside the
# radius-30 area read. The powder mechanism itself is proved
# deterministically in phase AD leg (c).
ON_INHIBIT_COUNT=64
# The nether-grass patch (phase AC): a lone -2,500,000 spot in the Nether
# at NGX (radius-50 area -1,500,000: grass-die amount 15, dist 20), 800
# blocks west of phase AB's patch and 1,400 west of phase Q's, so no
# balance/spread/explosion radius reaches it from either. The off-spot
# cell (NGAX, NGAY, NGAZ) is grass-die target #2 of the port's
# deterministic scatter from NGX (spot first, then the seeded offsets) —
# and deliberately NOT a nether-decay target: at the spot cell itself the
# same second's nether-decay pass (registered twelfth, spot-first here)
# chains the just-made netherrack on to soul soil before any poll can
# read it, exactly as phase Q's chain does. The control cell is 100
# blocks east at spot 0.
NGX=-1800
NGY=120
NGZ=40
NGAX=-1802
NGAY=115
NGAZ=41
NGCX=-1700
NETHERGRASS_MAX_POLLS=12
# The nether-grass growth patch (phase AD): a lone 600,000 spot in the
# Nether at NGGX (four blooms in one cell, the phase-P tune: radius-30
# area 1,600,000, count 1, so amount 16 / dist 16), 800 blocks west of
# phase AC's patch and 1,600 west of phase AB's, so no balance/spread/
# explosion radius reaches it from either. The scatter volume is dirt
# and air (the phase-AB shape) so the spot cell is the only netherrack
# in reach: exactly one conversion and exactly one 500 drain per pass.
# The covered and powdered legs reuse the spot cell itself (target #1
# of the deterministic scatter, guaranteed visited): first with stone
# directly above it (face-sturdy-down), then open-topped under an
# active nether_grass powder. The control cell is 100 blocks east at
# spot 0.
NGGX=-2600
NGGY=120
NGGZ=40
NGGCX=-2500
NGG_SPOT=600000
NGG_AREA30=1600000
NGG_COST=500
NGG_MAX_POLLS=80
# The nether-grass decay patch (phase AE): covered and open nether-grass
# twins in the Nether at spot 0 (no drain-spot effect can touch either cell),
# 800 blocks west of phase AD's patch. The covered cell has stone directly
# above (face-sturdy down); the open twin 100 blocks east has air above.
# random_tick_speed is set 0 for placement and the before-reads (no pick can
# race them), then raised to 1000 for the poll window.
NGRX=-3400
NGRY=120
NGRZ=40
NGRGX=-3300
NGR_MAX_POLLS=60
# The nether-grass bonemeal patch (phase AF): an open source cell and its
# open neighbours at NBX..NBX+2 in the Nether (spot 0), plus a covered twin
# 100 blocks east (stone above). random_tick_speed is 0 throughout AF, so
# the decay branch cannot touch any cell here. The spread walk is random
# (upstream draws x, y, z per step), so the assertion counts grass blocks
# above the three-cell patch and requires the count to grow, instead of
# requiring one specific neighbour's above cell.
NBX=-4200
NBY=120
NBZ=40
NBCX=-4100
NB_MEAL_START=16
NB_MAX_USES=8
# The decayed-leaves patch (phase AG): a decay cell and its control twin
# 1600 blocks east in the Overworld at spot 0, 800 blocks west of phase AF.
# The block has no non-decay state (upstream decays unconditionally), so
# the differential is tick-gating: both cells stay loaded at speed 0 (the
# decay cell through a 620-tick loaded wait, past any chunk unload delay),
# the decay cell is raised to 1000 while the control chunk is long
# unloaded, and the control is read loaded only after restoring speed 0.
DLX=-5000
DLY=120
DLZ=40
DLCX=-3400
DL_MAX_POLLS=60
# The ancient-leaves patch (phase AH): the phase-W replenishing tune (lone
# -2,500,000 spot, twenty 80,000 partners holding the radius-25 deviation
# below spread's floor) replayed east of AA's patch (200 clear of its spot,
# outside bloom generation and balance reach), so the source ancient
# leaves' container drains 2000 -> 0 by replenishing alone (500 a pass,
# parsed each pass). The full twin sits 100 east at spot 0. (1180 would
# collide with phase T's breathless spot: its recipients swallow the
# partner blooms' generation — hosted attempt 33.)
AHX=3080
AHY=200
AHZ=40
AHCX=3180
AH_MAX_POLLS=80
# The nether-decay patch: in the Nether at negative x, so its chunk coords share
# no radius-50 area with any Overworld spot above (all at x >= 150). One
# -2,500,000 spot: radius-50 area -1,500,000, count 1, so the artefact's
# nether-decay values are amount 30 and dist 30 (divisors 50,000, not grass
# death's 100,000/75,000). The control glowstone is 100 blocks east at spot 0.
NDX=-400
NDY=120
NDZ=40
NDCX=-300
# The chunk base every area read starts from, and what the bloom adds.
DEFAULT_AURA=1000000
BLOOM_AURA=150000
# `floor(axe)`: ceil(7500/40) = ceil(15000/80) = 188 aura a tick, 80 ticks.
RECIPE_TICKS=80
AURA_PER_TICK=188
RECIPE_SPEND=$((AURA_PER_TICK * RECIPE_TICKS))
TOTAL_AURA=$((DEFAULT_AURA + BLOOM_AURA))
AREA_AFTER=$((TOTAL_AURA - RECIPE_SPEND))

[ -x "$CTL" ] || {
    echo "missing horizon-ctl: $CTL (eval \"\$(ports/tools/launcher-game.sh env naturesaura)\")" >&2
    exit 1
}
[ -n "$GAME" ] || {
    echo "missing GAME: point it at a launcher-built horizon-client that carries naturesaura" >&2
    echo "  ports/tools/launcher-game.sh build naturesaura" >&2
    exit 1
}
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

# Scratch lives under E2E_TMP (disk-backed, from launcher-game.sh env) when
# set: /tmp is a shared 7.5 GB tmpfs and a full arena world fills it mid-run
# (measured 2026-12-12: ENOSPC at launch, then again in phase O).
SCRATCH_PARENT=${E2E_TMP:-/tmp/opencode}
mkdir -p "$SCRATCH_PARENT"
SCRATCH=$(mktemp -d "$SCRATCH_PARENT/naturesaura-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
fail() {
    ctl logs --lines 80 >&2 || true
    # The verdict goes last, after the log dump, so it sits in the log tail
    # check-slice.py scans (the EXIT: line from the cleanup trap follows it).
    echo "FAIL: $*" >&2
    # The startup log is where the server says why a recipe did not load; a run
    # that fails keeps it beside the transcript.
    mkdir -p "$EVIDENCE"
    cp "$HORIZON_HOME/logs/latest.log" "$EVIDENCE/game-latest.log" 2>/dev/null || true
    exit 1
}
on_error() { echo "FAIL: line $1: '$2' exited $?" >&2; ctl logs --lines 40 >&2 || true; }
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
    # Last line of every run: `check-e2e-logs.py` reads it as the verdict.
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() { # launch [WORLD]
    local world=${1:-${WORLD_NAME:-$WORLD}}
    local game=${LAUNCH_GAME:-$GAME}
    rm -f "$SOCK"
    cd "$SCRATCH"
    echo "  launch: $(basename "$game"), no --dev-mod: the package carries its content" >&2
    "$CTL" --socket "$SOCK" launch \
        --game "$game" --world "$world" --seed 20261105 --creative --offscreen --wait \
        --resources "$RES" >/dev/null
    ctl wait-ready 120 >/dev/null
    ctl wait 40
}

block_name() { ctl block "$1" "$2" "$3" | jq -r '.name // .block // empty'; }

# The arena: the player first (so the chunks load), then the floor, then clear air,
# then no ambient mobs. Standing on the floor keeps the player from falling.
arena() {
    ctl command "execute in minecraft:overworld run tp @s $AX.5 $AY $AZ.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$AX" $((AY - 1)) "$AZ" | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the arena chunk never loaded"
    # The floor reaches AX+28 (not the older AX+12): phase H's row extends
    # past the old fill edge (its last blocks sit at AX+24/+26), and off it
    # the player fell to the terrain and died (dead screen on ctl break;
    # measured by probe, and again in run 50274942592 at AX+24).
    ctl command "execute in minecraft:overworld run fill $((AX - 10)) $((AY - 1)) $((AZ - 10)) $((AX + 28)) $((AY - 1)) $((AZ + 10)) minecraft:dirt" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:overworld run fill $((AX - 10)) $AY $((AZ - 10)) $((AX + 28)) $((AY + 8)) $((AZ + 10)) minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:overworld run kill @e[type=!player]" >/dev/null
    ctl command "execute in minecraft:overworld run tp @s $AX.5 $AY $AZ.5" >/dev/null
    ctl wait 20
    [ "$(block_name "$AX" $((AY - 1)) "$AZ")" = "minecraft:dirt" ] || fail "the arena floor is not dirt"
    [ "$(block_name "$AX" "$AY" "$AZ")" = "minecraft:air" ] || fail "the arena air above the floor is not air"
}

# Chat delivery lags its command by seconds when the box is busy, so a
# fixed wait reads the previous identical command's reply line. The read
# helpers snapshot the match count for their line's prefix BEFORE sending,
# then poll until a NEW occurrence appears (or the poll budget runs out
# and the newest line is taken — the window can slide under load, letting
# a fresh identical reply replace the stale one without the count growing).
# The poll budget is iterations, not ticks: delivery lags in wall time.
# `ctl messages` lists newest first, so the freshest match is `head -1`.
snap_count() { # snap_count PREFIX — occurrences in the chat window
    ctl messages 40 | jq -r '.chat[]' | grep -c -F "$1" || true
}
wait_line() { # wait_line PREFIX BEFORE — the newest matching line
    local pat=$1 before=$2 now msgs line="" tries=0
    while [ "$tries" -lt 120 ]; do
        ctl wait 2 >/dev/null
        msgs=$(ctl messages 40 | jq -r '.chat[]')
        line=$(grep -F "$pat" <<<"$msgs" | head -1 || true)
        now=$(grep -c -F "$pat" <<<"$msgs" || true)
        [ "$now" -gt "$before" ] && break
        tries=$((tries + 1))
    done
    echo "$line"
}

# `/naturesaura aura X Y Z R`: the line, then AREA, BASE, SPOTS, COUNT.
aura() { # aura X Y Z [R]
    local radius=${4:-20}
    local pat="Nature's Aura at $1, $2, $3 (radius $radius):"
    local before line
    before=$(snap_count "$pat")
    say "naturesaura aura $1 $2 $3 $radius"
    line=$(wait_line "$pat" "$before")
    [ -n "$line" ] || fail "no /naturesaura aura reply"
    AREA=$(sed -n 's/.* area=\(-\{0,1\}[0-9]\{1,\}\).*/\1/p' <<<"$line")
    BASE=$(sed -n 's/.* base=\(-\{0,1\}[0-9]\{1,\}\).*/\1/p' <<<"$line")
    SPOTS=$(sed -n 's/.* spots=\(-\{0,1\}[0-9]\{1,\}\).*/\1/p' <<<"$line")
    COUNT=$(sed -n 's/.* count=\([0-9]\{1,\}\).*/\1/p' <<<"$line")
    [ -n "$AREA" ] && [ -n "$SPOTS" ] && [ -n "$COUNT" ] || fail "the aura line did not parse: $line"
    echo "  $line" >&2
}

# `/naturesaura spot X Y Z`: SPOT.
spot() { # spot X Y Z
    local pat="Aura spot at $1, $2, $3:"
    local before line
    before=$(snap_count "$pat")
    say "naturesaura spot $1 $2 $3"
    line=$(wait_line "$pat" "$before")
    [ -n "$line" ] || fail "no /naturesaura spot reply"
    SPOT=$(sed -n 's/.*: \(-\{0,1\}[0-9]\{1,\}\)$/\1/p' <<<"$line")
    [ -n "$SPOT" ] || fail "the spot line did not parse: $line"
    echo "  $line" >&2
}

# `/naturesaura altar X Y Z`: COMPLETE, ALTAR_AURA, TIMER, RECIPE, SLOT, AREA.
altar() { # altar X Y Z
    local pat="Nature's Altar at $1, $2, $3:"
    local before line
    before=$(snap_count "$pat")
    say "naturesaura altar $1 $2 $3"
    line=$(wait_line "$pat" "$before")
    [ -n "$line" ] || fail "no /naturesaura altar reply"
    COMPLETE=$(sed -n 's/.* complete=\([0-9]\{1,\}\).*/\1/p' <<<"$line")
    ALTAR_AURA=$(sed -n 's/.* aura=\([0-9]\{1,\}\)\/[0-9]\{1,\}.*/\1/p' <<<"$line")
    TIMER=$(sed -n 's/.* timer=\([0-9]\{1,\}\).*/\1/p' <<<"$line")
    RECIPE=$(sed -n 's/.* recipe=\([^ ]*\).*/\1/p' <<<"$line")
    SLOT=$(sed -n 's/.* slot=\(.*\) area=.*/\1/p' <<<"$line")
    AREA=$(sed -n 's/.* area=\(-\{0,1\}[0-9]\{1,\}\).*/\1/p' <<<"$line")
    [ -n "$COMPLETE" ] && [ -n "$ALTAR_AURA" ] && [ -n "$SLOT" ] && [ -n "$AREA" ] \
        || fail "the altar line did not parse: $line"
    echo "  $line" >&2
}

# Hold `count` of an item in hotbar slot 1 and select it.
hold() { # hold ITEM COUNT
    ctl command "item replace entity @s hotbar.0 with $1 $2" >/dev/null
    ctl wait 4 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
}

# Right-click a block with what is held (or with an empty hand). The click aims
# at the block itself: the altar is 12/16 high, so aiming at its "up" face sends
# the ray over it, and `ctl state`'s `target` stays null until the click's own
# aim runs, so the click is what proves the aim.
click() { # click X Y Z
    local x=$1 y=$2 z=$3 try=0 landed=false px py pz repair=0
    # Teleport, then verify the landing in x AND y. If the stand cell's floor
    # is missing (a wide setup fill can miss hosted-side, attempt 26: the
    # player fell to the terrain at y=88 and walked east), lay a dirt patch
    # under the stand point and teleport again.
    while [ "$repair" -le 2 ] && [ "$landed" != true ]; do
        ctl command "execute in minecraft:overworld run tp @s $((x - 2)).5 $y $z.5" >/dev/null
        for _ in $(seq 1 40); do
            ctl wait 2 >/dev/null
            px=$(ctl state | jq -r '.player.position[0] // empty' 2>/dev/null || true)
            py=$(ctl state | jq -r '.player.position[1] // empty' 2>/dev/null || true)
            pz=$(ctl state | jq -r '.player.position[2] // empty' 2>/dev/null || true)
            if [ -n "$px" ] && [ -n "$py" ] && [ -n "$pz" ]; then
                python3 -c "
import sys
ok = abs($px - ($x - 1.5)) < 1.5 and abs($py - $y) < 1.5 and abs($pz - ($z + 0.5)) < 1.5
sys.exit(0 if ok else 1)" && landed=true && break
            fi
        done
        if [ "$landed" != true ] && [ "$repair" -lt 2 ]; then
            ctl command "execute in minecraft:overworld run fill $((x - 4)) $((y - 1)) $((z - 2)) $x $((y - 1)) $((z + 2)) minecraft:dirt" >/dev/null
            ctl wait 6 >/dev/null
            repair=$((repair + 1))
        fi
    done
    [ "$landed" = true ] || fail "the click teleport never landed beside $x,$y,$z (last state px=${px:-unfound} py=${py:-unfound} pz=${pz:-unfound})"
    # A posed/drifting view camera makes aim_block measure from the camera,
    # not the player (hosted attempt 20: interact distances grew 9.9 -> 118
    # while the player stood landed) — detach it before aiming.
    ctl camera off >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
    # Stationary settle: after a teleport the client-side player prediction
    # can keep drifting (hosted attempts 20-21: aim distances grew 17.8 ->
    # 117.9 while state showed the player landed). Aim only once two reads
    # 20 ticks apart agree the player is standing still beside the target.
    settled=false
    for _ in $(seq 1 10); do
        px=$(ctl state | jq -r '.player.position[0] // empty' 2>/dev/null || true)
        ctl wait 20 >/dev/null
        px2=$(ctl state | jq -r '.player.position[0] // empty' 2>/dev/null || true)
        if [ -n "$px" ] && [ -n "$px2" ] && python3 -c "import sys; sys.exit(0 if abs($px2 - $px) < 1.0 else 1)"; then
            settled=true
            break
        fi
    done
    [ "$settled" = true ] || fail "the player never stood still beside $x,$y,$z after the click teleport (last px=${px:-unfound} -> ${px2:-unfound})"
    # Authoritative arrival immediately before each aim: goto walks the
    # player server-side to the stand point and replies on arrival, so the
    # eye position aim_block measures is the arrived position (hosted
    # attempts 19-25: landings read settled, then aim distances grew
    # 9.9 -> 117.9 eastward during the click attempts).
    while [ "$try" -lt 5 ]; do
        gout=$(ctl goto $((x - 2)).5 $y $z.5 --near 0.6 2>&1 || true)
        echo "  goto attempt $try reply: $gout" >&2
        ctl look-at-block "$x" "$y" "$z" >/dev/null || true
        ctl wait 3 >/dev/null
        if out=$(ctl interact "$x" "$y" "$z" 2>&1); then
            break
        fi
        echo "  interact attempt $try at $x,$y,$z reply: $out" >&2
        try=$((try + 1))
        ctl wait 10 >/dev/null
    done
    [ "$try" -lt 5 ] || fail "ctl interact at $x,$y,$z failed"
    ctl wait 6 >/dev/null
}

expect() { # expect NAME GOT WANT
    [ "$2" = "$3" ] || fail "$1 is $2, expected $3"
}

# Break one block while standing two blocks away, and return the reply. The
# caller asserts the drop; a block whose loot table is dead reports `drops: {}`.
break_block() { # break_block X Y Z
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:overworld run tp @s $((x - 2)).5 $y $((z)).5" >/dev/null
    ctl wait 6 >/dev/null
    ctl look-at-block "$x" "$y" "$z" >/dev/null 2>&1 || true
    ctl wait 3 >/dev/null
    ctl break "$x" "$y" "$z" || fail "cannot break the block at $x,$y,$z"
}

# The negative control: an unmodded client of the same build. The aura command
# and the bloom block must be unknown there, so the content demonstrably comes
# from this package and not from anything else on disk. The run then continues
# into phase A, which fails without the command, so the leg ends EXIT:1.
control_leg() {
    if [ -z "$CONTROL_GAME" ]; then
        echo "== control: skipped (set CONTROL_GAME=<unmodded client> to run it) =="
        return
    fi
    [ -x "$CONTROL_GAME" ] || fail "missing CONTROL_GAME: $CONTROL_GAME"
    echo "== control: the same build with no naturesaura =="
    LAUNCH_GAME=$CONTROL_GAME WORLD_NAME=$CONTROL_WORLD launch
    arena
    local reply chat
    # A player-chat command's answer arrives as a server message a tick later,
    # not in the `ctl chat` reply (that only says the chat was sent).
    ctl chat "/naturesaura aura $AX $AY $AZ 20" >/dev/null
    ctl wait 8 >/dev/null
    chat=$(ctl messages 8 | jq -r '.chat[]' | tr '\n' ' ')
    echo "  /naturesaura aura chat: $chat"
    case "$chat" in
        *"Unknown"*|*"unknown"*|*"incomplete"*) ;;
        *) fail "the control game answered a /naturesaura command: $chat" ;;
    esac
    case "$chat" in
        *"Nature's Aura at"*) fail "the control game computed aura: $chat" ;;
    esac
    reply=$(ctl command "execute in minecraft:overworld run setblock $BX $BY $BZ naturesaura:aura_bloom")
    echo "  setblock naturesaura:aura_bloom reply: $reply"
    case "$reply" in
        *"Unknown"*|*"unknown"*|*"error"*) ;;
        *) fail "the control game knew naturesaura:aura_bloom: $reply" ;;
    esac
    [ "$(block_name "$BX" "$BY" "$BZ")" = "minecraft:air" ] \
        || fail "the control game holds a bloom, so the block id was known"
    echo "  without the package: no /naturesaura command, the bloom block stayed minecraft:air"
    ctl quit >/dev/null 2>&1 || true
}

if [ "$CONTROL" = 1 ]; then control_leg; fi
echo "== launch (Overworld arena; one package, code and content together) =="
launch
arena

echo "== A: an untouched chunk reads the base aura =="
aura "$AX" "$AY" "$AZ" 20
expect "the area's base aura" "$BASE" "$DEFAULT_AURA"
expect "the area's spot sum" "$SPOTS" 0
expect "the area's spot count" "$COUNT" 0
spot "$BX" "$BY" "$BZ"
expect "the bloom's spot before the bloom" "$SPOT" 0

echo "== B: an aura bloom stores exactly 150,000 aura, once =="
ctl command "execute in minecraft:overworld run setblock $BX $BY $BZ naturesaura:aura_bloom" >/dev/null
ctl wait 20 >/dev/null
[ "$(block_name "$BX" "$BY" "$BZ")" = "naturesaura:aura_bloom" ] || fail "the bloom did not place"
spot "$BX" "$BY" "$BZ"
expect "the bloom's spot" "$SPOT" "$BLOOM_AURA"
aura "$AX" "$AY" "$AZ" 20
expect "the area's aura with a bloom" "$AREA" "$TOTAL_AURA"
expect "the area's spot sum with a bloom" "$SPOTS" "$BLOOM_AURA"
expect "the area's spot count with a bloom" "$COUNT" 1
ctl wait 60 >/dev/null
spot "$BX" "$BY" "$BZ"
expect "the bloom's spot after 60 more ticks (it generates once)" "$SPOT" "$BLOOM_AURA"

echo "== C: an altar outside a multiblock does nothing =="
ctl command "execute in minecraft:overworld run setblock $CX $CY $CZ naturesaura:nature_altar" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$CX" "$CY" "$CZ")" = "naturesaura:nature_altar" ] || fail "the lone altar did not place"
hold minecraft:iron_ingot 2
click "$CX" "$CY" "$CZ"
altar "$CX" "$CY" "$CZ"
expect "the lone altar's completeness" "$COMPLETE" 0
expect "the lone altar's slot" "$SLOT" "minecraft:iron_ingot x1"
ctl wait 200 >/dev/null
altar "$CX" "$CY" "$CZ"
expect "the lone altar's completeness after 200 ticks" "$COMPLETE" 0
expect "the lone altar's container after 200 ticks" "$ALTAR_AURA" 0
expect "the lone altar's slot after 200 ticks" "$SLOT" "minecraft:iron_ingot x1"
aura "$AX" "$AY" "$AZ" 20
expect "the area's aura with an incomplete altar" "$AREA" "$TOTAL_AURA"
echo "  the altar outside its multiblock took no aura and transmuted nothing"

echo "== D: the complete altar turns an iron ingot into infused iron =="
say "naturesaura altar-build $AX $AY $AZ"
ctl wait 12 >/dev/null
BUILT=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 "frame around" || true)
[ -n "$BUILT" ] || fail "no /naturesaura altar-build reply"
echo "  $BUILT"
case "$BUILT" in
    *"placed 48 blocks"*) ;;
    *) fail "the frame was not built completely: $BUILT" ;;
esac
# Four positions of the jar's pattern, named absolutely: the top gold corners
# (offset ±4, +2, 0), the stone bricks under one (0, +1, -4) and the bottom ring
# (offset -1, -1, -3 planks; -1, -1, -1 fancy bricks).
[ "$(block_name $((AX + 4)) $((AY + 2)) "$AZ")" = "naturesaura:gold_brick" ] || fail "no gold brick at the top corner"
[ "$(block_name $((AX - 4)) $((AY + 2)) "$AZ")" = "naturesaura:gold_brick" ] || fail "no gold brick at the other top corner"
[ "$(block_name "$AX" $((AY + 1)) $((AZ - 4)) )" = "minecraft:stone_bricks" ] || fail "no stone bricks above the bottom layer"
[ "$(block_name $((AX - 1)) $((AY - 1)) $((AZ - 3)) )" = "minecraft:oak_planks" ] || fail "no planks in the bottom ring"
[ "$(block_name $((AX - 1)) $((AY - 1)) $((AZ - 1)) )" = "minecraft:red_nether_bricks" ] || fail "no fancy bricks in the bottom ring"
ctl command "execute in minecraft:overworld run setblock $AX $AY $AZ naturesaura:nature_altar" >/dev/null
ctl wait 20 >/dev/null
altar "$AX" "$AY" "$AZ"
expect "the altar's completeness" "$COMPLETE" 1
# A complete altar pulls from its first tick, so its container is already
# filling; what must be empty is the slot.
expect "the altar's slot before the ritual" "$SLOT" empty
hold minecraft:iron_ingot 2
click "$AX" "$AY" "$AZ"
altar "$AX" "$AY" "$AZ"
expect "the altar's slot" "$SLOT" "minecraft:iron_ingot x1"
echo "  the altar holds $SLOT with $ALTAR_AURA aura, area $AREA"
ctl wait 260 >/dev/null
altar "$AX" "$AY" "$AZ"
expect "the altar's slot after the ritual" "$SLOT" "naturesaura:infused_iron x1"
expect "the altar's recipe after the ritual" "$RECIPE" none
expect "the altar's timer after the ritual" "$TIMER" 0
# Conservation over the whole window: the area lost exactly the recipe's aura,
# and everything else it lost is in the altar's own container.
if [ "$SELFTEST" = 1 ]; then
    echo "(selftest: asserting the area and container add up to $((AREA_AFTER + 1)))"
    expect "area + container (selftest, must fail)" $((AREA + ALTAR_AURA)) $((AREA_AFTER + 1))
else
    expect "area + container" $((AREA + ALTAR_AURA)) "$AREA_AFTER"
fi
echo "  area $AREA + container $ALTAR_AURA = $((AREA + ALTAR_AURA)); the recipe spent $RECIPE_SPEND of $TOTAL_AURA"

echo "== E: an empty hand takes the infused iron off the altar =="
# Slot 2 is empty, so the main hand is empty after selecting it.
ctl select 2 >/dev/null
ctl wait 4 >/dev/null
click "$AX" "$AY" "$AZ"
altar "$AX" "$AY" "$AZ"
expect "the altar's slot after taking" "$SLOT" empty
ctl inventory | jq -e '[.hotbar[], .main[] | select(.item == "naturesaura:infused_iron")] | length >= 1' >/dev/null \
    || fail "the infused iron did not reach the player's inventory"
echo "  the infused iron is in the player's inventory"

echo "== F: an altar in an area with no aura transmutes nothing =="
say "naturesaura drain $AX $AY $AZ 1200000"
ctl wait 10 >/dev/null
aura "$AX" "$AY" "$AZ" 20
[ "$AREA" -lt 0 ] || fail "the area still holds $AREA aura, expected a deficit"
say "naturesaura altar-aura $AX $AY $AZ 0"
ctl wait 10 >/dev/null
hold minecraft:iron_ingot 2
click "$AX" "$AY" "$AZ"
altar "$AX" "$AY" "$AZ"
expect "the altar's slot in an empty area" "$SLOT" "minecraft:iron_ingot x1"
container_before=$ALTAR_AURA
ctl wait 200 >/dev/null
altar "$AX" "$AY" "$AZ"
expect "the altar's container in an area with no aura" "$ALTAR_AURA" "$container_before"
expect "the altar's slot in an area with no aura" "$SLOT" "minecraft:iron_ingot x1"
echo "  with area $AREA the altar took no aura and transmuted nothing"

echo "== G: the three carried recipes craft in a real crafting table =="
# A carried recipe whose ingredient is in the 1.21.1 object form
# (`{"item": "…"}`) is rejected by the 26.3 parser at load, so the recipe is dead
# data. The server names it once, at startup: print those lines as the
# explanation, then let the crafting table be the assertion (and check the log
# again afterwards, so a rejected recipe is a failure even if no craft below
# happens to cover it).
rejected=$(grep -a "recipes: invalid ingredient" "$HORIZON_HOME/logs/latest.log" || true)
if [ -n "$rejected" ]; then
    echo "  the server rejected these ingredients at load:" >&2
    echo "$rejected" | sed 's/^/  /' >&2
fi
# Survival, so a craft consumes its ingredients; the player stands on the floor
# the arena laid and the table is a fresh block entity every time.
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
python3 "$PORT/tools/craft_check.py" "$SOCK" "$CTL" "$TX" "$TY" "$TZ" \
    || fail "the crafting-table recipe check failed"
ctl close >/dev/null 2>&1 || true
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 3
[ -z "$rejected" ] || fail "the server rejected a carried recipe ingredient (see the lines above)"

echo "== H: every carried item is give-able, every block places and drops, unknown ids are refused =="
for id in naturesaura:aura_bloom naturesaura:nature_altar naturesaura:gold_brick \
          naturesaura:infused_stone naturesaura:decayed_leaves naturesaura:moss_generator \
          naturesaura:flower_generator naturesaura:oak_generator naturesaura:generator_limit_remover naturesaura:infused_iron \
          naturesaura:tainted_gold naturesaura:gold_fiber naturesaura:ancient_leaves naturesaura:aura_cache \
          naturesaura:effect_powder naturesaura:nether_grass naturesaura:infused_iron_pickaxe \
          naturesaura:crushing_catalyst naturesaura:conversion_catalyst naturesaura:gold_powder \
          naturesaura:infused_iron_block naturesaura:tainted_gold_block naturesaura:gold_leaf \
          naturesaura:aura_bottle naturesaura:golden_leaves \
          naturesaura:bottle_two_the_rebottling naturesaura:vacuum_bottle; do
    ctl command "clear @s" >/dev/null
    ctl give "$id" 1 >/dev/null || fail "give $id failed"
    ctl wait 3
    held=$(ctl inventory | jq -r --arg i "$id" '.counts[$i] // 0')
    [ "$held" -ge 1 ] || fail "$id is not in the inventory after give ($held)"
done
echo "  all twenty-seven carried items read back from the inventory"
# Fourteen blocks on the arena floor, each read back after placement.
# random_tick_speed 0 across H and I's decayed-leaves leg: since 0.2.28 a
# placed decayed leaves decays on a random tick, which took it before the
# readback below on a lagged hosted run (attempt 11). Kept 0 through K/L too:
# K's converted decayed leaves and L's re-read of them must not vanish to air
# on a random tick in between (measured hosted, run 49986032104). Restored
# before M.
ctl command "gamerule random_tick_speed 0" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX - 6)) $AY $((AZ + 8)) naturesaura:aura_bloom" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX - 4)) $AY $((AZ + 8)) naturesaura:infused_stone" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX - 2)) $AY $((AZ + 8)) naturesaura:gold_brick" >/dev/null
ctl command "execute in minecraft:overworld run setblock $AX $AY $((AZ + 8)) naturesaura:nature_altar" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX + 2)) $AY $((AZ + 8)) naturesaura:decayed_leaves" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX + 8)) $AY $((AZ + 8)) naturesaura:moss_generator" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX + 10)) $AY $((AZ + 8)) naturesaura:generator_limit_remover" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX + 12)) $AY $((AZ + 8)) naturesaura:flower_generator" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX + 14)) $AY $((AZ + 8)) naturesaura:oak_generator" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX + 16)) $AY $((AZ + 8)) naturesaura:nether_grass" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX + 20)) $AY $((AZ + 8)) naturesaura:crushing_catalyst" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX + 22)) $AY $((AZ + 8)) naturesaura:conversion_catalyst" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX + 24)) $AY $((AZ + 8)) naturesaura:infused_iron_block" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX + 26)) $AY $((AZ + 8)) naturesaura:tainted_gold_block" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((AX + 28)) $AY $((AZ + 8)) naturesaura:gold_powder" >/dev/null
# Persistent, as phase K's oak leaves are: the leaves template decays a
# non-persistent distance-7 block on a random tick with no log near it,
# which took this block before phase I could break it (measured red). The
# cell is remote (AX+50, same row): phase F's spread left a -144,000
# recipient at (200,200,15), and an ancient leaves in the arena row sits
# inside its radius 25, so replenishing drained the container into that
# spot at 500 a second between H and I and moved phase K's exact area
# read (measured red: -143,000). Out here nothing negative is near.
ctl command "execute in minecraft:overworld run setblock $((AX + 50)) $AY $((AZ + 8)) naturesaura:ancient_leaves[persistent=true]" >/dev/null
ctl wait 6
for pair in "naturesaura:aura_bloom $((AX - 6))" "naturesaura:infused_stone $((AX - 4))" \
            "naturesaura:gold_brick $((AX - 2))" "naturesaura:nature_altar $AX" \
            "naturesaura:decayed_leaves $((AX + 2))" "naturesaura:moss_generator $((AX + 8))" \
            "naturesaura:generator_limit_remover $((AX + 10))" \
            "naturesaura:flower_generator $((AX + 12))" "naturesaura:oak_generator $((AX + 14))" \
            "naturesaura:nether_grass $((AX + 16))" \
            "naturesaura:crushing_catalyst $((AX + 20))" \
            "naturesaura:conversion_catalyst $((AX + 22))" \
            "naturesaura:infused_iron_block $((AX + 24))" \
            "naturesaura:tainted_gold_block $((AX + 26))" \
            "naturesaura:gold_powder $((AX + 28))" \
            "naturesaura:ancient_leaves $((AX + 50))"; do
    set -- $pair
    [ "$(block_name "$2" "$AY" $((AZ + 8)))" = "$1" ] || fail "$1 did not place"
done
echo "  aura_bloom, infused_stone, gold_brick, nature_altar, decayed_leaves, moss_generator, flower_generator, oak_generator, generator_limit_remover, ancient_leaves, nether_grass, crushing_catalyst, conversion_catalyst, infused_iron_block, tainted_gold_block and gold_powder each placed and read back"
unknown=$(ctl command "give @s naturesaura:not_an_item 1" | jq -r '.chat[]?' | tr '\n' ' ')
echo "  give naturesaura:not_an_item: $unknown"
case "$unknown" in
    *"Unknown item"*|*"unknown item"*|*"not found"*) ;;
    *) fail "an unknown naturesaura item was accepted: $unknown" ;;
esac
unknown=$(ctl command "execute in minecraft:overworld run setblock $((AX - 6)) $AY $((AZ + 9)) naturesaura:not_a_block" | jq -r '.chat[]?' | tr '\n' ' ')
echo "  setblock naturesaura:not_a_block: $unknown"
case "$unknown" in
    *"Unknown"*|*"unknown"*|*"error"*) ;;
    *) fail "an unknown naturesaura block was accepted: $unknown" ;;
esac

echo "== I: every carried loot table drops its block, with a vanilla block as the differential =="
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 3
ctl select 1 >/dev/null
# The vanilla block first: a break that reports no drop at all would make the
# mod blocks' assertions meaningless, so the harness proves itself on a block
# whose loot table ships with the game.
ctl command "execute in minecraft:overworld run setblock $((AX - 8)) $AY $((AZ + 8)) minecraft:stone" >/dev/null
ctl wait 4
reply=$(break_block $((AX - 8)) "$AY" $((AZ + 8)))
echo "  vanilla stone: $reply"
# Vanilla stone's loot table yields cobblestone, not stone: the assertion is that
# the break path reports *a* drop at all, so the differential proves the harness.
got=$(jq '[.drops[]] | add // 0' <<<"$reply")
[ "$got" -ge 1 ] || fail "the vanilla control block dropped nothing: $reply"
# The ten carried blocks in the arena row; the bloom is hand-breakable, the
# others need the iron pickaxe held above (the catalysts, flower and oak
# generators drop themselves to any tool, as upstream's loot has no tool
# condition).
for pair in "naturesaura:aura_bloom $((AX - 6))" "naturesaura:infused_stone $((AX - 4))" \
            "naturesaura:gold_brick $((AX - 2))" "naturesaura:nature_altar $AX" \
            "naturesaura:moss_generator $((AX + 8))" "naturesaura:generator_limit_remover $((AX + 10))" \
            "naturesaura:flower_generator $((AX + 12))" "naturesaura:oak_generator $((AX + 14))" \
            "naturesaura:crushing_catalyst $((AX + 20))" "naturesaura:conversion_catalyst $((AX + 22))" \
            "naturesaura:infused_iron_block $((AX + 24))" "naturesaura:tainted_gold_block $((AX + 26))" \
            "naturesaura:gold_powder $((AX + 28))"; do
    set -- $pair
    reply=$(break_block "$2" "$AY" $((AZ + 8)))
    echo "  $1: $reply"
    got=$(jq -r --arg d "$1" '.drops[$d] // 0' <<<"$reply")
    [ "$got" -ge 1 ] || fail "$1 dropped $got of itself: $reply"
    [ "$(block_name "$2" "$AY" $((AZ + 8)))" = "minecraft:air" ] \
        || fail "the broken $1 is still there"
done
# Decayed leaves use the jar's silk-touch-only loot table. First the differential:
# a plain pickaxe gets no drop, so the silk-touch result below cannot be vacuous.
ctl command "execute in minecraft:overworld run setblock $((AX + 4)) $AY $((AZ + 8)) naturesaura:decayed_leaves" >/dev/null
ctl wait 4
reply=$(break_block $((AX + 4)) "$AY" $((AZ + 8)))
echo "  decayed leaves, plain pickaxe: $reply"
got=$(jq -r '.drops["naturesaura:decayed_leaves"] // 0' <<<"$reply")
[ "$got" -eq 0 ] || fail "decayed leaves dropped themselves without silk touch ($got): $reply"
# Nether grass uses the jar's alternatives table: silk touch drops itself,
# anything else drops netherrack. The plain-pick differential breaks the
# block phase H placed at AX+16 while the plain pickaxe is still held.
reply=$(break_block $((AX + 16)) "$AY" $((AZ + 8)))
echo "  nether grass, plain pickaxe: $reply"
got=$(jq -r '.drops["naturesaura:nether_grass"] // 0' <<<"$reply")
[ "$got" -eq 0 ] || fail "nether grass dropped itself without silk touch ($got): $reply"
got=$(jq -r '.drops["minecraft:netherrack"] // 0' <<<"$reply")
[ "$got" -ge 1 ] || fail "nether grass dropped no netherrack without silk touch: $reply"
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe[minecraft:enchantments={\"minecraft:silk_touch\":1}]" >/dev/null
ctl wait 4
ctl select minecraft:iron_pickaxe >/dev/null
held=$(ctl inventory | jq -c '.held')
grep -q "silk_touch" <<<"$held" || fail "the silk-touch pickaxe has no enchantment: $held"
ctl command "execute in minecraft:overworld run setblock $((AX + 6)) $AY $((AZ + 8)) naturesaura:decayed_leaves" >/dev/null
ctl wait 4
reply=$(break_block $((AX + 6)) "$AY" $((AZ + 8)))
echo "  decayed leaves, silk touch: $reply"
got=$(jq -r '.drops["naturesaura:decayed_leaves"] // 0' <<<"$reply")
[ "$got" -ge 1 ] || fail "silk touch did not drop decayed leaves: $reply"
expect "the silk-touch-broken decayed leaves are still there" "$(block_name $((AX + 6)) "$AY" $((AZ + 8)))" "minecraft:air"
# Nether grass with silk touch (still held from the decayed-leaves leg).
ctl command "execute in minecraft:overworld run setblock $((AX + 18)) $AY $((AZ + 8)) naturesaura:nether_grass" >/dev/null
ctl wait 4
reply=$(break_block $((AX + 18)) "$AY" $((AZ + 8)))
echo "  nether grass, silk touch: $reply"
got=$(jq -r '.drops["naturesaura:nether_grass"] // 0' <<<"$reply")
[ "$got" -ge 1 ] || fail "silk touch did not drop nether grass: $reply"
[ "$(block_name $((AX + 18)) "$AY" $((AZ + 8)))" = "minecraft:air" ] \
    || fail "the silk-touch-broken nether grass is still there"
# Ancient leaves use the jar's silk-touch-only loot table too (the block
# phase H placed above is still at AX+50; a broken block carries no
# container aura, as upstream's BLOCK save type does not write it). The
# remote cell gets its own dirt floor first: breaking it stands the player
# at AX+48, past the arena fill.
ctl command "execute in minecraft:overworld run fill $((AX + 46)) $((AY - 1)) $((AZ + 6)) $((AX + 54)) $((AY - 1)) $((AZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
reply=$(break_block $((AX + 50)) "$AY" $((AZ + 8)))
echo "  ancient leaves, plain pickaxe: $reply"
got=$(jq -r '.drops["naturesaura:ancient_leaves"] // 0' <<<"$reply")
[ "$got" -eq 0 ] || fail "ancient leaves dropped themselves without silk touch ($got): $reply"
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe[minecraft:enchantments={\"minecraft:silk_touch\":1}]" >/dev/null
ctl wait 4
ctl select minecraft:iron_pickaxe >/dev/null
held=$(ctl inventory | jq -c '.held')
grep -q "silk_touch" <<<"$held" || fail "the silk-touch pickaxe has no enchantment: $held"
ctl command "execute in minecraft:overworld run setblock $((AX + 50)) $AY $((AZ + 8)) naturesaura:ancient_leaves[persistent=true]" >/dev/null
ctl wait 4
reply=$(break_block $((AX + 50)) "$AY" $((AZ + 8)))
echo "  ancient leaves, silk touch: $reply"
got=$(jq -r '.drops["naturesaura:ancient_leaves"] // 0' <<<"$reply")
[ "$got" -ge 1 ] || fail "silk touch did not drop ancient leaves: $reply"
[ "$(block_name $((AX + 50)) "$AY" $((AZ + 8)))" = "minecraft:air" ] \
    || fail "the silk-touch-broken ancient leaves are still there"
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
echo "  all fifteen carried loot tables dropped per their tables (decayed and ancient leaves only with silk touch; nether grass drops netherrack without it, itself with it)"

echo "== J: a drained spot kills grass; an undrained spot under grass does not =="
# Balance hygiene (the phase-R effect): the arena bloom spot is still at or
# above balance's 100,000 floor and within its transfer radius of this
# phase's drained spot, so a 200-tick boundary inside the waits below would
# top the drained spot up by bloom/50 and break the exact reads. Drain the
# bloom spot below the floor first: at 72 blocks from GX it is outside this
# phase's radius-50 area, so the threshold reads are unchanged.
spot "$BX" "$BY" "$BZ"
if [ "$SPOT" -gt 95000 ]; then
    say "naturesaura drain $BX $BY $BZ $((SPOT - 95000))"
    ctl wait 10 >/dev/null
    spot "$BX" "$BY" "$BZ"
fi
[ "$SPOT" -lt 100000 ] || fail "the arena bloom spot is still $SPOT, at balance's floor"
echo "  arena bloom spot $SPOT is below balance's 100,000 floor, so the drained spots of phases J/K/L cannot be topped up from it"
# Two identical grass blocks 100 blocks apart, outside each other's influence.
ctl command "execute in minecraft:overworld run setblock $GX $GY $GZ minecraft:grass_block" >/dev/null
ctl command "execute in minecraft:overworld run setblock $KX $KY $KZ minecraft:grass_block" >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$GX" "$GY" "$GZ")" = "minecraft:grass_block" ] || fail "the drained patch was not grass"
[ "$(block_name "$KX" "$KY" "$KZ")" = "minecraft:grass_block" ] || fail "the control patch was not grass"
spot "$GX" "$GY" "$GZ"
expect "the drained patch's spot before draining" "$SPOT" 0
say "naturesaura drain $GX $GY $GZ 2500000"
ctl wait 4 >/dev/null
# Poll for the first changed read (the phase-Q pattern): passes fall every
# 20 ticks and polls every 5, so the first outcome is exactly one pass.
# Grass-die is registered before spread, so the same pass first converts the
# patch and then fills the debt by 1,800,000 (72% of 2,500,000, spread's
# pass 1): the spot reads -700,000 at the first changed poll while the
# radius-50 area is conserved at -1,500,000 (recipients sit within radius 25).
j_polls=0
j_seen=""
while [ "$j_polls" -lt 12 ]; do
    j_seen=$(block_name "$GX" "$GY" "$GZ")
    [ "$j_seen" != "minecraft:grass_block" ] && break
    ctl wait 5 >/dev/null
    j_polls=$((j_polls + 1))
done
echo "  poll $j_polls: drained block $j_seen, control $(block_name "$KX" "$KY" "$KZ")"
if [ "$SELFTEST" = effect ]; then
    expect "the drained patch (selftest: must fail)" "$j_seen" "minecraft:grass_block"
else
    expect "the drained patch became coarse dirt" "$j_seen" "minecraft:coarse_dirt"
fi
spot "$GX" "$GY" "$GZ"
expect "the drained spot after one spread fill pass" "$SPOT" -700000
aura "$GX" "$GY" "$GZ" 50
expect "the drained area crossed zero and is conserved under the fill" "$AREA" -1500000
expect "the undrained control patch stays grass" "$(block_name "$KX" "$KY" "$KZ")" "minecraft:grass_block"
echo "  spot $SPOT, area $AREA: the drained patch became coarse dirt while the undrained patch stayed grass"

echo "== K: a drained spot turns leaves into decayed leaves; undrained leaves stay =="
# `persistent=true` keeps the placed leaves from decaying on a random tick before
# the effect's second; the branch matches the runtime leaves tag, not the state.
ctl command "execute in minecraft:overworld run setblock $LX $LY $LZ minecraft:oak_leaves[persistent=true]" >/dev/null
ctl command "execute in minecraft:overworld run setblock $MX $MY $MZ minecraft:oak_leaves[persistent=true]" >/dev/null
ctl wait 6
expect "the drained leaves patch was oak leaves" "$(block_name "$LX" "$LY" "$LZ")" "minecraft:oak_leaves"
expect "the control leaves patch was oak leaves" "$(block_name "$MX" "$MY" "$MZ")" "minecraft:oak_leaves"
spot "$LX" "$LY" "$LZ"
expect "the leaves patch's spot before draining" "$SPOT" 0
say "naturesaura drain $LX $LY $LZ 2500000"
ctl wait 4
# Same one-pass poll as phase J (spread fills the debt in the same pass,
# after the leaf conversion): first change is pass 1, spot -700,000.
k_polls=0
k_seen=""
while [ "$k_polls" -lt 12 ]; do
    k_seen=$(block_name "$LX" "$LY" "$LZ")
    [ "$k_seen" != "minecraft:oak_leaves" ] && break
    ctl wait 5 >/dev/null
    k_polls=$((k_polls + 1))
done
echo "  poll $k_polls: drained block $k_seen, control $(block_name "$MX" "$MY" "$MZ")"
if [ "$SELFTEST" = effect-leaf ]; then
    expect "the drained leaves patch (selftest: must fail)" "$k_seen" "minecraft:oak_leaves"
else
    expect "the drained leaves patch became decayed leaves" "$k_seen" "naturesaura:decayed_leaves"
fi
spot "$LX" "$LY" "$LZ"
expect "the leaves spot after one spread fill pass" "$SPOT" -700000
# The radius-50 sum also contains phase F's south spread recipient: F's
# drained altar spot (-1,200,000) filled by 864,000 in installments of 144,000,
# and its south offset (200, 200, 15) lies 47 blocks from LX — inside radius
# 50 — while its east installment went into the bloom spot, outside. Read it
# back so the area expectation is accounted, not fitted.
spot 200 200 15
expect "phase F's south spread recipient inside the leaves radius-50 area" "$SPOT" -144000
aura "$LX" "$LY" "$LZ" 50
expect "the leaves area crossed zero and is conserved under the fill (own -2,500,000 plus F's -144,000 recipient)" "$AREA" -1644000
expect "the undrained control leaves patch stays oak leaves" "$(block_name "$MX" "$MY" "$MZ")" "minecraft:oak_leaves"
echo "  spot $SPOT, area $AREA: the drained leaves became decayed leaves while the undrained leaves stayed oak"

echo "== L: the runtime leaves tag: stone at a drained spot is not a leaf and stays stone =="
ctl command "execute in minecraft:overworld run setblock $NX $NY $NZ minecraft:stone" >/dev/null
ctl command "execute in minecraft:overworld run setblock $PX $PY $PZ minecraft:stone" >/dev/null
ctl wait 6
expect "the drained stone patch was stone" "$(block_name "$NX" "$NY" "$NZ")" "minecraft:stone"
expect "the control stone patch was stone" "$(block_name "$PX" "$PY" "$PZ")" "minecraft:stone"
spot "$NX" "$NY" "$NZ"
expect "the stone patch's spot before draining" "$SPOT" 0
# The phase K drained leaves patch is re-read HERE, before the stone drain.
# LX's radius-85 area before this drain is 1,000,000 - 2,500,000 (K's drained
# total, recipients within 29) - 1,200,000 (F's drained total, recipients
# within 85 of LX) - phase J's east recipient (inside 85 at 75 blocks):
# above the -5,000,000 explosion floor, so K's decayed leaves stand. This
# drain adds another -2,500,000 only 60 blocks east, inside radius 85, and
# pushes LX's area85 to about -6,200,000: from the first 40-tick boundary
# after it, the explosion pass (phase U) blasts LX's column and takes the
# decayed leaves. That is the effect working as upstream wrote it in this
# clustered arena (measured in e2e-explosion-red.log: the leaves read
# minecraft:air at the old post-drain position), not the leaf branch
# undoing itself; the stone assertions below are unaffected (NX's own
# radius-85 area stays at 1,000,000 - 2,500,000 - 2,500,000 = -4,000,000).
expect "the phase K drained leaves patch still reads decayed leaves before the stone drain" "$(block_name "$LX" "$LY" "$LZ")" "naturesaura:decayed_leaves"
say "naturesaura drain $NX $NY $NZ 2500000"
ctl wait 4
# Stone never changes, so poll the spot for the first spread fill pass
# (phase J's pattern): the first read off -2,500,000 is pass 1 at -700,000.
l_polls=0
while [ "$l_polls" -lt 12 ]; do
    spot "$NX" "$NY" "$NZ"
    [ "$SPOT" != -2500000 ] && break
    ctl wait 2 >/dev/null
    l_polls=$((l_polls + 1))
done
echo "  poll $l_polls: drained spot $SPOT"
expect "the stone spot after one spread fill pass" "$SPOT" -700000
# Radius 50 here also contains phase K's east spread recipient (255, 200, 40,
# 45 blocks west): after K's two fill passes it stands at -384,000. Read it
# back so the area expectation is accounted, not fitted.
spot 255 200 40
expect "phase K's east spread recipient inside the stone radius-50 area" "$SPOT" -384000
aura "$NX" "$NY" "$NZ" 50
expect "the stone area crossed zero and is conserved under the fill (own -2,500,000 plus K's -384,000 recipient)" "$AREA" -1884000
# The tag contrast is read above, before the drain: in one run the tag
# branch fired on a leaf (phase K, re-read decaying above) and here it does
# not fire on a non-leaf. The decayed leaves themselves are not re-read
# after the drain — LX's column is inside the explosion pass's reach by
# then (see the geometry note above).
if [ "$SELFTEST" = leaftag ]; then
    expect "the drained stone patch (selftest: must fail)" "$(block_name "$NX" "$NY" "$NZ")" "naturesaura:decayed_leaves"
else
    expect "the drained stone patch stays stone" "$(block_name "$NX" "$NY" "$NZ")" "minecraft:stone"
fi
expect "the undrained control stone patch stays stone" "$(block_name "$PX" "$PY" "$PZ")" "minecraft:stone"
echo "  spot $SPOT, area $AREA: stone at the drained spot stayed stone while the drained oak leaves of phase K are decayed leaves"

ctl command "gamerule random_tick_speed 3" >/dev/null
echo "== M: the moss generator converts and generates 5,000 until the cap; a limit remover below lifts it =="
# Stand at the moss patch so its chunks stay loaded, lay a dirt floor, then tune
# the radius-35 area with ten blooms drained to 99,500 each:
# 1,000,000 + 10*99,500 = 1,995,000 exactly (the same tuned area as before).
# Every bloom spot stays below balance's 100,000 floor: at 150,000 each they
# would hand spot/50 to the phase-L debt spot NX300 (-2,500,000, 66..75 blocks
# west, inside their radius-80 transfer radius) at every 200-tick boundary and
# drag 21,000 out of this radius-35 area between reads.
ctl command "execute in minecraft:overworld run tp @s $((OX - 2)).5 $OY $OZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((OX - 10)) $((OY - 1)) $((OZ - 10)) $((OX + 16)) $((OY - 1)) $((OZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((OX - 10)) $OY $((OZ - 10)) $((OX + 16)) $((OY + 3)) $((OZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
# Each bloom is drained to 99,500 immediately after it generates, so a spot
# stands at balance's floor only for a few ticks; a 200-tick boundary landing
# in that window still steals spot/50 (3,000) from that bloom into the
# phase-L recipients. The tune is therefore read back and, if a boundary
# landed inside the placements, the ten spots are zeroed (all safely below
# the floor by then) and the tune retried — the asserted area is unchanged.
m_attempt=0
while [ "$m_attempt" -lt 8 ]; do
    m_attempt=$((m_attempt + 1))
    for i in 1 2 3 4 5 6 7 8 9 10; do
        ctl command "execute in minecraft:overworld run setblock $((OX + 5 + i)) $OY $OZ minecraft:air" >/dev/null
        ctl command "execute in minecraft:overworld run setblock $((OX + 5 + i)) $OY $OZ naturesaura:aura_bloom" >/dev/null
        ctl wait 3 >/dev/null
        say "naturesaura drain $((OX + 5 + i)) $OY $OZ 50500" >/dev/null
    done
    ctl wait 10 >/dev/null
    aura "$OX" "$OY" "$OZ" 35
    [ "$AREA" = "$TUNED_AREA" ] && break
    echo "  moss tune attempt $m_attempt: area $AREA, a balance boundary landed inside the placements; zeroing the tune spots and retrying"
    for i in 1 2 3 4 5 6 7 8 9 10; do
        spot $((OX + 5 + i)) "$OY" "$OZ"
        [ "$SPOT" -gt 0 ] && say "naturesaura drain $((OX + 5 + i)) $OY $OZ $SPOT" >/dev/null
    done
    ctl wait 6 >/dev/null
done
expect "the tuned radius-35 area" "$AREA" "$TUNED_AREA"
expect "the tuned radius-35 spot count" "$COUNT" 10
# Below the cap: one mossy block in the range-2 cube, then the generator itself.
ctl command "execute in minecraft:overworld run setblock $((OX + 1)) $OY $OZ minecraft:mossy_cobblestone" >/dev/null
ctl command "execute in minecraft:overworld run setblock $OX $OY $OZ naturesaura:moss_generator" >/dev/null
ctl wait 50 >/dev/null
expect "the mossy cobblestone became clean cobblestone" "$(block_name $((OX + 1)) $OY $OZ)" "minecraft:cobblestone"
aura "$OX" "$OY" "$OZ" 35
expect "the area after one capped-allowed generation" "$AREA" "$CAP_AREA"
echo "  area $AREA: the moss generator stripped the mossy cobblestone and generated exactly $MOSS_AURA"
# At the cap without a limit remover: the block still converts, the area does not move.
ctl command "execute in minecraft:overworld run setblock $((OX - 1)) $OY $OZ minecraft:mossy_stone_bricks" >/dev/null
ctl wait 50 >/dev/null
expect "the capped mossy stone bricks still became clean stone bricks" "$(block_name $((OX - 1)) $OY $OZ)" "minecraft:stone_bricks"
aura "$OX" "$OY" "$OZ" 35
if [ "$SELFTEST" = generator-cap ]; then
    expect "the capped area (selftest: must fail)" "$AREA" $((CAP_AREA + MOSS_AURA))
else
    expect "the capped area is unchanged" "$AREA" "$CAP_AREA"
fi
echo "  area $AREA: at the cap the block converted but no aura was generated"
# With the limit remover directly below, the same generation goes through.
ctl command "execute in minecraft:overworld run setblock $OX $((OY - 1)) $OZ naturesaura:generator_limit_remover" >/dev/null
ctl command "execute in minecraft:overworld run setblock $OX $OY $((OZ + 1)) minecraft:mossy_cobblestone" >/dev/null
ctl wait 50 >/dev/null
expect "the limit-remover mossy cobblestone became clean cobblestone" "$(block_name $OX $OY $((OZ + 1)))" "minecraft:cobblestone"
expect "the generator limit remover is still below the generator" "$(block_name $OX $((OY - 1)) $OZ)" "naturesaura:generator_limit_remover"
aura "$OX" "$OY" "$OZ" 35
expect "the area past the cap with a limit remover below" "$AREA" $((CAP_AREA + MOSS_AURA))
echo "  area $AREA: with the generator limit remover below, the moss generator generated its $MOSS_AURA past the cap"

echo "== N: the flower generator consumes a poppy and generates its diminished amount until the cap =="
# Stand at the flower patch so its chunks stay loaded, lay a dirt floor, then
# tune the radius-35 area with seven blooms (+150,000 each) minus a 75,000
# drain on one bloom spot: 1,000,000 + 7*150,000 - 75,000 = 1,975,000 exactly.
# The blooms stand at x+6..+12, outside the generator's range-3 scan.
ctl command "execute in minecraft:overworld run tp @s $((FX - 2)).5 $FY $FZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((FX - 10)) $((FY - 1)) $((FZ - 10)) $((FX + 14)) $((FY - 1)) $((FZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((FX - 10)) $FY $((FZ - 10)) $((FX + 14)) $((FY + 3)) $((FZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
for i in 1 2 3 4 5 6 7; do
    ctl command "execute in minecraft:overworld run setblock $((FX + 5 + i)) $FY $FZ naturesaura:aura_bloom" >/dev/null
done
ctl wait 30 >/dev/null
say "naturesaura drain $((FX + 6)) $FY $FZ 75000"
ctl wait 10 >/dev/null
aura "$FX" "$FY" "$FZ" 35
expect "the tuned flower radius-35 area" "$AREA" "$FLOWER_TUNED_AREA"
# Below the cap: one fresh poppy in the range-3 box, then the generator itself.
# curr is 0 for poppy, so the full 25,000 generates (1,975,000 + 25,000 = cap).
ctl command "execute in minecraft:overworld run setblock $((FX + 1)) $FY $FZ minecraft:poppy" >/dev/null
ctl command "execute in minecraft:overworld run setblock $FX $FY $FZ naturesaura:flower_generator" >/dev/null
ctl wait 50 >/dev/null
expect "the fresh poppy was consumed" "$(block_name $((FX + 1)) $FY $FZ)" "minecraft:air"
aura "$FX" "$FY" "$FZ" 35
expect "the area after one fresh flower generation" "$AREA" "$CAP_AREA"
echo "  area $AREA: the flower generator consumed the poppy and generated exactly $FLOWER_AURA"
# At the cap without a limit remover: the poppy is still consumed, the area does
# not move. This poppy's diminished amount is 24,500 (curr 5 after the first).
ctl command "execute in minecraft:overworld run setblock $((FX + 1)) $FY $FZ minecraft:poppy" >/dev/null
ctl wait 50 >/dev/null
expect "the capped poppy was still consumed" "$(block_name $((FX + 1)) $FY $FZ)" "minecraft:air"
aura "$FX" "$FY" "$FZ" 35
if [ "$SELFTEST" = flower-cap ]; then
    expect "the capped flower area (selftest: must fail)" "$AREA" $((CAP_AREA + FLOWER_SECOND_AURA))
else
    expect "the capped flower area is unchanged" "$AREA" "$CAP_AREA"
fi
echo "  area $AREA: at the cap the poppy was consumed but no aura was generated"
# With the limit remover directly below, the next poppy generates its diminished
# amount past the cap: curr is 10 by now, so 25,000 - 10*100 = 24,000.
ctl command "execute in minecraft:overworld run setblock $FX $((FY - 1)) $FZ naturesaura:generator_limit_remover" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((FX + 1)) $FY $FZ minecraft:poppy" >/dev/null
ctl wait 50 >/dev/null
expect "the limit-remover poppy was consumed" "$(block_name $((FX + 1)) $FY $FZ)" "minecraft:air"
expect "the generator limit remover is still below the flower generator" "$(block_name $FX $((FY - 1)) $FZ)" "naturesaura:generator_limit_remover"
aura "$FX" "$FY" "$FZ" 35
expect "the flower area past the cap with a limit remover below" "$AREA" "$FLOWER_PAST_CAP"
echo "  area $AREA: with the generator limit remover below, the flower generator generated its diminished $FLOWER_THIRD_AURA past the cap"

echo "== O: the oak generator downgrades a fancy oak, generates 100,000 for its log, and respects the cap =="
# Stand at the oak patch so its chunks stay loaded, lay a dirt floor, then
# tune the radius-35 area with six blooms (+150,000 each):
# 1,000,000 + 6*150,000 = 1,900,000 exactly.
ctl command "execute in minecraft:overworld run tp @s $((EX - 2)).5 $EY $EZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((EX - 10)) $((EY - 1)) $((EZ - 10)) $((EX + 14)) $((EY - 1)) $((EZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((EX - 10)) $EY $((EZ - 10)) $((EX + 14)) $((EY + 3)) $((EZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
for i in 1 2 3 4 5 6; do
    ctl command "execute in minecraft:overworld run setblock $((EX + 5 + i)) $EY $EZ naturesaura:aura_bloom" >/dev/null
done
ctl wait 30 >/dev/null
aura "$EX" "$EY" "$EZ" 35
expect "the tuned oak radius-35 area" "$AREA" "$OAK_TUNED_AREA"
ctl command "execute in minecraft:overworld run setblock $EX $EY $EZ naturesaura:oak_generator" >/dev/null
ctl wait 10 >/dev/null
expect "the oak generator placed" "$(block_name "$EX" "$EY" "$EZ")" "naturesaura:oak_generator"
hold minecraft:bone_meal 64
# One attempt: clear the last tree, plant a fresh oak sapling 4 blocks west
# of the generator, and bonemeal it until it grows (stage 0 -> 1 -> growth,
# where the fancy/plain feature is drawn; a random tick may advance the
# stage between clicks and a growth whose placement fails leaves the
# sapling planted, so keep clicking — bonemeal on a grown tree is a no-op).
# A plain growth changes nothing; a fancy one is downgraded, queued, and
# paid 100,000 on the next tick.
oak_grow_attempt() {
    ctl command "execute in minecraft:overworld run fill $((EX - 8)) $EY $((EZ - 5)) $((EX - 1)) $((EY + 12)) $((EZ + 5)) minecraft:air" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:overworld run setblock $((EX - 4)) $EY $EZ minecraft:oak_sapling" >/dev/null
    ctl wait 3 >/dev/null
    local clicks=0
    # A growth draw often fails to place in this harness (a control probe
    # with no generator fails the same way), so keep bonemealing: 30 draws
    # make a stuck sapling a practical impossibility.
    while [ "$(block_name $((EX - 4)) $EY $EZ)" = "minecraft:oak_sapling" ] && [ "$clicks" -lt 30 ]; do
        click $((EX - 4)) $EY $EZ
        clicks=$((clicks + 1))
        ctl wait 10 >/dev/null
    done
    ctl wait 15 >/dev/null
    expect "the attempt's sapling grew into an oak tree" "$(block_name $((EX - 4)) $EY $EZ)" "minecraft:oak_log"
}
# Below the cap: bonemeal fresh saplings until a fancy growth lands; its
# downgraded tree must still stand as oak log and pay exactly 100,000.
oak_attempts=0
oak_fancy=false
while [ "$oak_attempts" -lt "$OAK_MAX_ATTEMPTS" ]; do
    oak_attempts=$((oak_attempts + 1))
    oak_grow_attempt
    aura "$EX" "$EY" "$EZ" 35
    if [ "$AREA" = "$CAP_AREA" ]; then
        oak_fancy=true
        break
    fi
    expect "the area after a plain oak growth (attempt $oak_attempts)" "$AREA" "$OAK_TUNED_AREA"
done
[ "$oak_fancy" = true ] || fail "no fancy oak grew within $OAK_MAX_ATTEMPTS attempts below the cap"
echo "  area $AREA: a fancy oak grew on attempt $oak_attempts, was downgraded to plain oak, and its log generated exactly $OAK_AURA (the tree still stands)"
# At the cap without a limit remover: fifteen more growths, fancy or not,
# may not move the area (a fancy one is queued and refused; a plain one is
# never queued). The sapling position keeps each attempt's grown log.
for _ in $(seq 1 15); do
    oak_grow_attempt
done
aura "$EX" "$EY" "$EZ" 35
if [ "$SELFTEST" = oak-cap ]; then
    expect "the capped oak area (selftest: must fail)" "$AREA" "$OAK_PAST_CAP"
else
    expect "the capped oak area is unchanged" "$AREA" "$CAP_AREA"
fi
echo "  area $AREA: at the cap fifteen oak growths generated nothing"
# With the limit remover directly below, the next fancy growth pays past
# the cap; plain growths in between still change nothing.
ctl command "execute in minecraft:overworld run setblock $EX $((EY - 1)) $EZ naturesaura:generator_limit_remover" >/dev/null
ctl wait 6 >/dev/null
oak_attempts=0
oak_fancy=false
while [ "$oak_attempts" -lt "$OAK_MAX_ATTEMPTS" ]; do
    oak_attempts=$((oak_attempts + 1))
    oak_grow_attempt
    aura "$EX" "$EY" "$EZ" 35
    if [ "$AREA" = "$OAK_PAST_CAP" ]; then
        oak_fancy=true
        break
    fi
    expect "the capped oak area after a plain growth with the remover below (attempt $oak_attempts)" "$AREA" "$CAP_AREA"
done
[ "$oak_fancy" = true ] || fail "no fancy oak grew within $OAK_MAX_ATTEMPTS attempts with the limit remover below"
expect "the generator limit remover is still below the oak generator" "$(block_name "$EX" $((EY - 1)) "$EZ")" "naturesaura:generator_limit_remover"
echo "  area $AREA: with the generator limit remover below, a fancy oak grew on attempt $oak_attempts and generated its $OAK_AURA past the cap"

echo "== P: plant boost bonemeals the sapling on a rich spot for 3,500 aura a pass; the control sapling stays =="
# Plant the control sapling first, while its chunk is loaded, then stand at
# the plant patch and tune its spot with four blooms in the sapling's cell.
ctl command "execute in minecraft:overworld run tp @s $((PCX - 2)).5 $PLY $PLZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((PCX - 10)) $((PLY - 1)) $((PLZ - 10)) $((PCX + 10)) $((PLY - 1)) $((PLZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((PCX - 10)) $PLY $((PLZ - 10)) $((PCX + 10)) $((PLY + 12)) $((PLZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run setblock $PCX $PLY $PLZ minecraft:oak_sapling" >/dev/null
ctl wait 6 >/dev/null
expect "the control sapling was planted" "$(block_name "$PCX" "$PLY" "$PLZ")" "minecraft:oak_sapling"
echo "  control sapling block: $(ctl block "$PCX" "$PLY" "$PLZ")"
ctl command "execute in minecraft:overworld run tp @s $((PLX - 2)).5 $PLY $PLZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((PLX - 10)) $((PLY - 1)) $((PLZ - 10)) $((PLX + 14)) $((PLY - 1)) $((PLZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((PLX - 10)) $PLY $((PLZ - 10)) $((PLX + 14)) $((PLY + 12)) $((PLZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
for i in 1 2 3 4; do
    ctl command "execute in minecraft:overworld run setblock $PLX $PLY $PLZ minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:overworld run setblock $PLX $PLY $PLZ naturesaura:aura_bloom" >/dev/null
    ctl wait 30 >/dev/null
    spot "$PLX" "$PLY" "$PLZ"
    expect "the plant spot after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
done
aura "$PLX" "$PLY" "$PLZ" 30
expect "the tuned plant radius-30 area" "$AREA" "$PLANT_BOOST_AREA"
expect "the tuned plant radius-30 spot count" "$COUNT" 1
# The sapling takes the bloom's cell (and its spot): the effect's own spot.
ctl command "execute in minecraft:overworld run setblock $PLX $PLY $PLZ minecraft:oak_sapling" >/dev/null
ctl wait 6 >/dev/null
expect "the boosted sapling was planted" "$(block_name "$PLX" "$PLY" "$PLZ")" "minecraft:oak_sapling"
echo "  boosted sapling block: $(ctl block "$PLX" "$PLY" "$PLZ")"
spot "$PLX" "$PLY" "$PLZ"
PLANT_SPOT0=$SPOT
# Baseline is the asserted tuned area, not a post-planting read: charged
# passes can land between planting and any read taken after it (measured:
# the sapling grew before the baseline read under load, leaving a zero
# drop to assert). No pass can charge before the sapling exists — the
# bloom in the cell is not a bonemeal target — so the tune above is the
# last uncharged area.
PLANT_AREA0=$PLANT_BOOST_AREA
aura "$PLX" "$PLY" "$PLZ" 30
expect "the plant spot count after planting the sapling" "$COUNT" 1
# Poll one effect cadence at a time: every interval's area drop must be an
# exact multiple of the 3,500 jar cost (0 when no pass fell in the interval),
# until the sapling position holds oak log instead of a sapling.
plant_polls=0
plant_prev_area=$PLANT_AREA0
while [ "$(block_name "$PLX" "$PLY" "$PLZ")" = "minecraft:oak_sapling" ] && [ "$plant_polls" -lt "$PLANT_MAX_POLLS" ]; do
    ctl wait 25 >/dev/null
    aura "$PLX" "$PLY" "$PLZ" 30
    plant_drop=$((plant_prev_area - AREA))
    [ "$plant_drop" -ge 0 ] || fail "the plant area rose by $((-plant_drop)) during plant boost"
    [ $((plant_drop % PLANT_BOOST_COST)) -eq 0 ] || fail "the plant area dropped $plant_drop in one poll, not a multiple of the $PLANT_BOOST_COST jar cost"
    echo "  poll $plant_polls: area $AREA (drop $plant_drop this poll), block $(block_name "$PLX" "$PLY" "$PLZ")"
    plant_prev_area=$AREA
    plant_polls=$((plant_polls + 1))
done
echo "  grown sapling block: $(ctl block "$PLX" "$PLY" "$PLZ")"
if [ "$SELFTEST" = effect-plant ]; then
    expect "the boosted sapling (selftest: must fail)" "$(block_name "$PLX" "$PLY" "$PLZ")" "minecraft:oak_sapling"
else
    expect "the boosted sapling grew into an oak log" "$(block_name "$PLX" "$PLY" "$PLZ")" "minecraft:oak_log"
fi
aura "$PLX" "$PLY" "$PLZ" 30
plant_total_drop=$((PLANT_AREA0 - AREA))
[ "$plant_total_drop" -gt 0 ] || fail "plant boost grew the sapling but charged no aura (area still $AREA)"
[ $((plant_total_drop % PLANT_BOOST_COST)) -eq 0 ] || fail "the total plant-boost drain $plant_total_drop is not an exact multiple of the $PLANT_BOOST_COST jar cost"
plant_charged=$((plant_total_drop / PLANT_BOOST_COST))
# With the sapling gone there is no valid target left: further effect
# seconds charge nothing.
plant_area_grown=$AREA
ctl wait 45 >/dev/null
aura "$PLX" "$PLY" "$PLZ" 30
expect "the plant area after growth, further effect seconds charge nothing" "$AREA" "$plant_area_grown"
echo "  area $AREA: the boosted sapling grew into oak log after $plant_charged charged passes of exactly $PLANT_BOOST_COST (spot $PLANT_SPOT0 at planting, area $PLANT_AREA0 -> $plant_area_grown)"
# The control: a sapling 100 blocks east at spot 0 was never in the drained
# spot's radius-30 area or dist-10 scatter, and stays a sapling.
ctl command "execute in minecraft:overworld run tp @s $((PCX - 2)).5 $PLY $PLZ.5" >/dev/null
ctl wait 40
expect "the control sapling stays a sapling" "$(block_name "$PCX" "$PLY" "$PLZ")" "minecraft:oak_sapling"
echo "  control sapling block at the end: $(ctl block "$PCX" "$PLY" "$PLZ")"
spot "$PCX" "$PLY" "$PLZ"
expect "the control sapling's spot" "$SPOT" 0

echo "== Q: nether decay degrades glowstone at a drained Nether spot to netherrack; the control glowstone stays =="
# Stand in the Nether so its chunks stay loaded, lay the netherrack floor, then
# put glowstone on the spot itself and on the undrained control.
ctl command "execute in minecraft:the_nether run tp @s $NDX.5 $NDY $NDZ.5" >/dev/null
ctl wait 40
nd_loaded=false
for _ in $(seq 1 120); do
    ctl wait 5 >/dev/null
    if [ "$(ctl block "$NDX" $((NDY - 1)) "$NDZ" | jq -r '.loaded // false')" = true ]; then
        nd_loaded=true
        break
    fi
done
[ "$nd_loaded" = true ] || fail "the nether-decay chunk never loaded"
ctl command "execute in minecraft:the_nether run fill $((NDX - 10)) $((NDY - 1)) $((NDZ - 10)) $((NDCX + 10)) $((NDY - 1)) $((NDZ + 10)) minecraft:netherrack" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run fill $((NDX - 10)) $NDY $((NDZ - 10)) $((NDCX + 10)) $((NDY + 3)) $((NDZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run kill @e[type=!player]" >/dev/null
ctl command "execute in minecraft:the_nether run tp @s $NDX.5 $NDY $NDZ.5" >/dev/null
ctl wait 20
[ "$(block_name "$NDX" $((NDY - 1)) "$NDZ")" = "minecraft:netherrack" ] || fail "the nether floor is not netherrack"
[ "$(block_name "$NDX" "$NDY" "$NDZ")" = "minecraft:air" ] || fail "the nether air above the floor is not air"
ctl command "execute in minecraft:the_nether run setblock $NDX $NDY $NDZ minecraft:glowstone" >/dev/null
ctl command "execute in minecraft:the_nether run setblock $NDCX $NDY $NDZ minecraft:glowstone" >/dev/null
ctl wait 6 >/dev/null
expect "the drained nether patch was glowstone" "$(block_name "$NDX" "$NDY" "$NDZ")" "minecraft:glowstone"
# The control cell is read from beside it (the phase-AD control shape): at this
# pin a read from the drained spot, 100 blocks west, answered minecraft:air for
# the unloaded control chunk after its setblock had already changed it
# (ndecay-recut-e2e-default.log attempt 1). Asserted values are unchanged.
ctl command "execute in minecraft:the_nether run tp @s $((NDCX - 2)).5 $NDY $NDZ.5" >/dev/null
ctl wait 20
expect "the control nether patch was glowstone" "$(block_name "$NDCX" "$NDY" "$NDZ")" "minecraft:glowstone"
ctl command "execute in minecraft:the_nether run tp @s $NDX.5 $NDY $NDZ.5" >/dev/null
ctl wait 20
spot "$NDX" "$NDY" "$NDZ"
expect "the nether patch's spot before draining" "$SPOT" 0
say "naturesaura drain $NDX $NDY $NDZ 2500000"
ctl wait 4 >/dev/null
# Poll one effect cadence at a time and catch the FIRST changed read: passes
# fall every 20 ticks and polls every 5, so at most one pass lands between
# reads and the first outcome is the artefact's one-second result (netherrack).
# A fixed 45-tick wait instead lands 3 passes deep, by which the chain stands
# at its terminal soul sand; the second poll loop below proves that chain too.
nd_polls=0
nd_first=""
while [ "$nd_polls" -lt 12 ]; do
    ctl wait 5 >/dev/null
    nd_now=$(block_name "$NDX" "$NDY" "$NDZ")
    echo "  poll $nd_polls: drained block $nd_now, control $(block_name "$NDCX" "$NDY" "$NDZ")"
    if [ "$nd_now" != "minecraft:glowstone" ]; then
        nd_first=$nd_now
        break
    fi
    nd_polls=$((nd_polls + 1))
done
[ -n "$nd_first" ] || fail "the drained glowstone never degraded within $nd_polls polls"
if [ "$SELFTEST" = effect-netherdecay ]; then
    expect "the drained nether patch (selftest: must fail)" "$nd_first" "minecraft:glowstone"
else
    expect "the drained nether patch became netherrack on the first pass" "$nd_first" "minecraft:netherrack"
fi
spot "$NDX" "$NDY" "$NDZ"
# Spread is registered before nether decay: the same first pass filled the
# debt by 1,800,000 (72% of 2,500,000) before degrading the glowstone.
case "$SPOT" in
    -700000 | -196000) ;;
    *) fail "the nether patch's spot after the first pass read $SPOT, expected -700000 (one fill) or -196000 (two fills inside the read, attempt 5)" ;;
esac
aura "$NDX" "$NDY" "$NDZ" 50
expect "the nether area crossed zero and is conserved under the fill" "$AREA" -1500000
# The chain continues on later passes (netherrack -> soul soil -> soul sand)
# and soul sand is terminal: poll until the spot holds it, then stability.
nd_polls=0
while [ "$(block_name "$NDX" "$NDY" "$NDZ")" != "minecraft:soul_sand" ] && [ "$nd_polls" -lt 24 ]; do
    ctl wait 5 >/dev/null
    nd_polls=$((nd_polls + 1))
done
expect "the drained nether patch reached the chain's terminal soul sand" "$(block_name "$NDX" "$NDY" "$NDZ")" "minecraft:soul_sand"
ctl wait 45 >/dev/null
expect "the terminal soul sand is stable on further passes" "$(block_name "$NDX" "$NDY" "$NDZ")" "minecraft:soul_sand"
spot "$NDX" "$NDY" "$NDZ"
# A second fill pass moved another 504,000 (72% of the remaining 700,000);
# below spread's 500,000 floor the debt then stands at -196,000 for good.
expect "the nether patch's spot after two spread fill passes" "$SPOT" -196000
ctl command "execute in minecraft:the_nether run tp @s $((NDCX - 2)).5 $NDY $NDZ.5" >/dev/null
ctl wait 20
expect "the undrained control glowstone stays glowstone" "$(block_name "$NDCX" "$NDY" "$NDZ")" "minecraft:glowstone"
spot "$NDCX" "$NDY" "$NDZ"
expect "the control nether patch's spot" "$SPOT" 0
echo "  spot $SPOT (control), drained spot -196000 after two spread fill passes, area $AREA: the drained glowstone became netherrack on the first pass and reached terminal soul sand, while the undrained glowstone 100 blocks east stayed glowstone"

echo "== R: balance moves spot/50 from a rich spot into the deepest debt in its radius and conserves the area; a sub-100,000 control is untouched =="
# Stand at the balance patch so its chunks stay loaded, lay the floor, then put
# the control spot down first (a bloom drained to 99,000, below balance's
# floor), the rich spot next (four blooms in one cell, as in phase P), and the
# poor spot last: with no negative spot in existence during the bloom
# placements, no 200-tick boundary then can move aura anywhere.
ctl command "execute in minecraft:overworld run tp @s $((BLX - 2)).5 $BLY $BLZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((BLX - 10)) $((BLY - 1)) $((BLZ - 10)) $((BCX + 10)) $((BLY - 1)) $((BLZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((BLX - 10)) $BLY $((BLZ - 10)) $((BCX + 10)) $((BLY + 3)) $((BLZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
# Placed while standing at the control cell: a setblock fired from the rich
# patch 100 blocks west can land in an unloaded chunk and never place
# (hosted attempt 1: control spot read 0 after its bloom).
ctl command "execute in minecraft:overworld run tp @s $((BCX - 2)).5 $BLY $BLZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run setblock $BCX $BLY $BLZ naturesaura:aura_bloom" >/dev/null
ctl wait 30 >/dev/null
spot "$BCX" "$BLY" "$BLZ"
expect "the control spot after its bloom" "$SPOT" "$BLOOM_AURA"
ctl command "execute in minecraft:overworld run tp @s $((BLX - 2)).5 $BLY $BLZ.5" >/dev/null
ctl wait 20
say "naturesaura drain $BCX $BLY $BLZ 51000"
ctl wait 10 >/dev/null
spot "$BCX" "$BLY" "$BLZ"
expect "the control spot below balance's floor" "$SPOT" "$BALANCE_CONTROL"
for i in 1 2 3 4; do
    ctl command "execute in minecraft:overworld run setblock $BLX $BLY $BLZ minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:overworld run setblock $BLX $BLY $BLZ naturesaura:aura_bloom" >/dev/null
    ctl wait 30 >/dev/null
    spot "$BLX" "$BLY" "$BLZ"
    expect "the rich spot after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
done
say "naturesaura drain $BPX $BLY $BLZ 50000"
ctl wait 4 >/dev/null
# Capture one consistent (rich, poor) baseline pair: read rich, poor, rich and
# keep the pair only when the two rich reads agree. A 200-tick boundary that
# lands inside the ~24-tick triple is simply re-read on the next pass, never
# asserted across; the only reachable consistent baselines are the untouched
# (600,000, -50,000) and the once-transferred (588,000, -38,000).
bal_rich0=""
bal_poor0=""
bal_tries=0
while [ "$bal_tries" -lt 6 ]; do
    spot "$BLX" "$BLY" "$BLZ"
    bal_r1=$SPOT
    spot "$BPX" "$BLY" "$BLZ"
    bal_p1=$SPOT
    spot "$BLX" "$BLY" "$BLZ"
    bal_rich0=$SPOT
    bal_poor0=$bal_p1
    [ "$bal_r1" = "$bal_rich0" ] && break
    bal_tries=$((bal_tries + 1))
done
if [ "$bal_rich0" = "$BALANCE_RICH" ]; then
    expect "the poor spot at the untouched baseline" "$bal_poor0" "$BALANCE_POOR"
elif [ "$bal_rich0" = $((BALANCE_RICH - BALANCE_RICH / 50)) ]; then
    expect "the poor spot at the once-transferred baseline" "$bal_poor0" $((BALANCE_POOR + BALANCE_RICH / 50))
else
    fail "unexpected balance baseline: rich $bal_rich0, poor $bal_poor0"
fi
bal_stored=$((bal_rich0 / 50))
bal_rich1=$((bal_rich0 - bal_stored))
bal_poor1=$((bal_poor0 + bal_stored))
aura "$BLX" "$BLY" "$BLZ" 80
bal_area0=$AREA
bal_spots0=$SPOTS
expect "the balance radius-80 spot sum at baseline" "$SPOTS" $((bal_rich0 + bal_poor0))
expect "the balance radius-80 spot count at baseline" "$COUNT" 2
echo "  baseline: rich $bal_rich0, poor $bal_poor0, radius-80 area $bal_area0 (spots $bal_spots0); next boundary must store exactly $bal_stored"
# Poll one balance cadence at a time (200 ticks): the first changed read is
# the one-boundary outcome, so poisoning by a second boundary is impossible.
bal_polls=0
while [ "$bal_polls" -lt "$BALANCE_MAX_POLLS" ]; do
    ctl wait 20 >/dev/null
    spot "$BLX" "$BLY" "$BLZ"
    [ "$SPOT" != "$bal_rich0" ] && break
    bal_polls=$((bal_polls + 1))
done
[ "$SPOT" != "$bal_rich0" ] || fail "the rich spot never fell within $bal_polls polls (${BALANCE_MAX_POLLS} x 20 ticks)"
echo "  poll $bal_polls: rich spot $bal_rich0 -> $SPOT"
bal_rich_seen=$SPOT
if [ "$SELFTEST" = effect-balance ]; then
    expect "the rich spot after balance (selftest: must fail)" "$SPOT" "$bal_rich0"
else
    expect "the rich spot after balance fell by exactly spot/50" "$SPOT" "$bal_rich1"
fi
spot "$BPX" "$BLY" "$BLZ"
expect "the poor spot after balance rose by the same stored amount" "$SPOT" "$bal_poor1"
aura "$BLX" "$BLY" "$BLZ" 80
expect "the balance radius-80 area is conserved" "$AREA" "$bal_area0"
expect "the balance radius-80 spot sum is conserved" "$SPOTS" "$bal_spots0"
spot "$BCX" "$BLY" "$BLZ"
expect "the sub-100,000 control spot is untouched" "$SPOT" "$BALANCE_CONTROL"
echo "  rich $bal_rich0 -> $bal_rich_seen, control $BALANCE_CONTROL, poor $bal_poor0 -> $bal_poor1, area $bal_area0 conserved: balance stored exactly $bal_stored (spot/50) into the deepest debt in radius 80 and drained the same from the rich spot, while the 99,000 control stayed below the floor untouched"

echo "== S: spread moves exactly 72% of a rich spot into its offset spots within one effect second and conserves the radius-25 area; a sub-floor control is untouched =="
# Balance-proof sequencing (stated, not assumed): the nearest negative spot
# to this patch is the balance poor spot at BPX=820, 160 blocks west of SX —
# outside balance's radius-80 transfer reach of both the rich spot (search
# radius 45, positive sum 1,000,000 incl. the partner) and the partner
# (search 40, same positive sum). No 200-tick boundary can move SX or SQX at
# any phase, so the exact fall below is spread's alone. The reads also poll
# per spot (each read is ~10 ticks, passes every 20), so the first changed
# rich read is exactly the one-pass outcome and no second pass is asserted
# across.
ctl command "execute in minecraft:overworld run tp @s $((SX - 2)).5 $SY $SZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((SX - 20)) $((SY - 1)) $((SZ - 20)) $((SCX + 10)) $((SY - 1)) $((SZ + 20)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((SX - 20)) $SY $((SZ - 20)) $((SCX + 10)) $((SY + 3)) $((SZ + 20)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
# Control first (three blooms drained to 400,000), then the partner (SQX,
# three blooms drained to 400,000), then the rich spot: with no spot at or
# above spread's floor and no area deviation at 1,000,000 until the fourth
# rich bloom, no setup placement can fire spread early.
for cell in "$SCX" "$SQX"; do
    for i in 1 2 3; do
        ctl command "execute in minecraft:overworld run setblock $cell $SY $SZ minecraft:air" >/dev/null
        ctl wait 6 >/dev/null
        ctl command "execute in minecraft:overworld run setblock $cell $SY $SZ naturesaura:aura_bloom" >/dev/null
        ctl wait 6 >/dev/null
        spot "$cell" "$SY" "$SZ"
        expect "the spot at x=$cell after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
    done
    say "naturesaura drain $cell $SY $SZ 50000"
    ctl wait 10 >/dev/null
    spot "$cell" "$SY" "$SZ"
    expect "the spot at x=$cell drained to the 400,000 partner/control value" "$SPOT" 400000
done
for i in 1 2 3; do
    ctl command "execute in minecraft:overworld run setblock $SX $SY $SZ minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:overworld run setblock $SX $SY $SZ naturesaura:aura_bloom" >/dev/null
    ctl wait 6 >/dev/null
    spot "$SX" "$SY" "$SZ"
    expect "the rich spot after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
done
aura "$SX" "$SY" "$SZ" 25
expect "the pre-spread radius-25 spot sum (450,000 rich + 400,000 partner)" "$SPOTS" 850000
expect "the pre-spread radius-25 spot count" "$COUNT" 2
echo "  radius-25 spots $SPOTS (area $AREA): the fourth bloom takes the rich spot to 600,000 and the deviation to exactly 1,000,000, so the next effect second must spread"
ctl command "execute in minecraft:overworld run setblock $SX $SY $SZ minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run setblock $SX $SY $SZ naturesaura:aura_bloom" >/dev/null
ctl wait 6 >/dev/null
# Poll the rich spot: the first read off 600,000 is the one-pass outcome
# (a pass that lands inside the bloom's own generation wait is the same
# outcome — the constructed 600,000 is proven by the conserved sum below).
spread_polls=0
while [ "$spread_polls" -lt "$SPREAD_MAX_POLLS" ]; do
    spot "$SX" "$SY" "$SZ"
    [ "$SPOT" != "$SPREAD_RICH" ] && break
    ctl wait 2 >/dev/null
    spread_polls=$((spread_polls + 1))
done
[ "$SPOT" != "$SPREAD_RICH" ] || fail "the rich spot never spread within $spread_polls polls"
echo "  poll $spread_polls: rich spot $SPREAD_RICH -> $SPOT"
if [ "$SELFTEST" = effect-spread ]; then
    expect "the rich spot after spread (selftest: must fail)" "$SPOT" "$SPREAD_RICH"
else
    expect "the rich spot after spread fell by exactly ceil(600000 * 0.72)" "$SPOT" "$SPREAD_RICH_AFTER"
fi
spot "$SX" $((SY - 15)) "$SZ"
expect "the down offset spot (two installments)" "$SPOT" "$SPREAD_DOWN"
spot "$SX" $((SY + 15)) "$SZ"
expect "the up offset spot" "$SPOT" "$SPREAD_SIDE"
spot "$SX" "$SY" $((SZ - 15))
expect "the north offset spot" "$SPOT" "$SPREAD_SIDE"
spot "$SX" "$SY" $((SZ + 15))
expect "the south offset spot" "$SPOT" "$SPREAD_SIDE"
spot $((SX - 15)) "$SY" "$SZ"
expect "the west offset spot" "$SPOT" "$SPREAD_SIDE"
spot $((SX + 15)) "$SY" "$SZ"
expect "the east offset spot (lifted by the partner, never chosen)" "$SPOT" 0
spot "$SQX" "$SY" "$SZ"
expect "the partner spot is untouched" "$SPOT" "$SPREAD_PARTNER"
aura "$SX" "$SY" "$SZ" 25
expect "the radius-25 area is conserved" "$AREA" 2000000
expect "the radius-25 spot sum is conserved (600,000 rich + 400,000 partner before)" "$SPOTS" 1000000
expect "the radius-25 spot count after one pass" "$COUNT" 7
spot "$SCX" "$SY" "$SZ"
expect "the sub-floor control spot is untouched" "$SPOT" "$SPREAD_CONTROL"
# Stability: the rich spot (168,000) and every recipient are below spread's
# floor, and no balance boundary can reach this patch — one more wait proves
# the fall was one pass, not a continuing drain.
ctl wait 45 >/dev/null
spot "$SX" "$SY" "$SZ"
expect "the rich spot is stable after the spread pass" "$SPOT" "$SPREAD_RICH_AFTER"
spot "$SX" $((SY - 15)) "$SZ"
expect "the down offset spot is stable after the spread pass" "$SPOT" "$SPREAD_DOWN"
echo "  rich $SPREAD_RICH -> $SPREAD_RICH_AFTER, down $SPREAD_DOWN, up/north/south/west $SPREAD_SIDE each, east 0, partner $SPREAD_PARTNER, control $SPREAD_CONTROL, radius-25 area 2000000 conserved: spread moved exactly $SPREAD_MOVED (72% of the spot, perSide $SPREAD_SIDE) within one effect second toward the emptiest offsets, while the 400,000 control stayed below the floor untouched"

echo "== T: breathless gives the cow inside a drained spot's box the breathless effect at amp 0; the cow 100 blocks east gains none =="
# Balance/spread-proof setup is derived in the constants block above: the
# debt is 100 blocks from the nearest rich spot (outside balance's radius
# 80), and spread's two fills conserve the radius-50 area, so the gate —
# dist 30, amp 0, duration 300 — is the same at every poll. `ctl entities`
# carries no mob effects and `ctl state` effects are the player's own, so
# the parsed readback is `/data get entity … active_effects` (the pin's mob
# save key) through `ctl command` — probed in game before asserting on it.
# The NoAI rig is the campaign's cow precedent.
effects_of() { # effects_of X Y Z — REPLY holds the /data get reply
    # The pin's mob NBT carries effects under `active_effects` (its save
    # shape), entries {id, amplifier, duration, …} — probed in game: a
    # command-given breathless reads back there, not under ActiveEffects.
    REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:cow,x=$1,y=$2,z=$3,distance=..3,limit=1,sort=nearest] active_effects" 2>&1 || true)
    echo "  data get entity cow at $1,$2,$3: $REPLY" >&2
}
breathless_of() { # breathless_of REPLY — BREATH_AMP/BREATH_DUR, empty when absent
    # The entry carries its keys in save order ({duration, …, id}) and omits
    # `amplifier` at 0 (probed), so capture the whole compound and read an
    # absent amplifier as 0.
    local entry
    entry=$(grep -o '{[^}]*naturesaura:breathless[^}]*}' <<<"$1" | head -1 || true)
    BREATH_AMP=""
    BREATH_DUR=""
    if [ -n "$entry" ]; then
        BREATH_AMP=$(sed -n 's/.*amplifier: *\(-\{0,1\}[0-9]\{1,\}\).*/\1/p' <<<"$entry")
        [ -n "$BREATH_AMP" ] || BREATH_AMP=0
        BREATH_DUR=$(sed -n 's/.*duration: *\([0-9]\{1,\}\).*/\1/p' <<<"$entry")
    fi
}
ctl command "execute in minecraft:overworld run tp @s $((BRX - 2)).5 $BRY $BRZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((BRX - 20)) $((BRY - 1)) $((BRZ - 20)) $((BRCX + 10)) $((BRY - 1)) $((BRZ + 20)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((BRX - 20)) $BRY $((BRZ - 20)) $((BRCX + 10)) $((BRY + 3)) $((BRZ + 20)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
for cell in "$BRX" "$BRCX"; do
    ctl command "execute in minecraft:overworld run kill @e[type=minecraft:cow,x=$cell,y=$BRY,z=$BRZ,distance=..10]" >/dev/null
done
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run summon minecraft:cow $BRX.5 $BRY $BRZ.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 20 >/dev/null
COWS=$(ctl entities 220 minecraft:cow | jq -c --argjson bx "$BRX" --argjson cx "$BRCX" '[.entities[] | select(.type == "minecraft:cow")] | {inside: ([.[] | select(((.pos[0] - ($bx + 0.5)) | fabs) < 2 and ((.pos[2] - 40.5) | fabs) < 2)] | length), control: ([.[] | select(((.pos[0] - ($cx + 0.5)) | fabs) < 2 and ((.pos[2] - 40.5) | fabs) < 2)] | length)}')
echo "  ctl entities cows near the two cells: $COWS" >&2
expect "cows parsed within 2 blocks of the drained cell" "$(jq -r '.inside' <<<"$COWS")" 1
# The control cow is parsed from beside it (phase Q's shape, measured at this
# pin: both cows summon, but the control chunk 100 blocks east is not loaded
# from the drained cell, so the joint parse reads control 0). Values unchanged.
ctl command "execute in minecraft:overworld run tp @s $((BRCX - 2)).5 $BRY $BRZ.5" >/dev/null
ctl wait 20
# Summoned here, in its loaded chunk: a summon fired from the drained cell
# into the unloaded control chunk is lost in some runs at this pin (recut
# SELFTEST attempt 1: control 0 even when standing there afterwards).
ctl command "execute in minecraft:overworld run summon minecraft:cow $BRCX.5 $BRY $BRZ.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 20 >/dev/null
COWS=$(ctl entities 220 minecraft:cow | jq -c --argjson bx "$BRX" --argjson cx "$BRCX" '[.entities[] | select(.type == "minecraft:cow")] | {inside: ([.[] | select(((.pos[0] - ($bx + 0.5)) | fabs) < 2 and ((.pos[2] - 40.5) | fabs) < 2)] | length), control: ([.[] | select(((.pos[0] - ($cx + 0.5)) | fabs) < 2 and ((.pos[2] - 40.5) | fabs) < 2)] | length)}')
echo "  ctl entities cows at the control cell: $COWS" >&2
expect "cows parsed within 2 blocks of the control cell" "$(jq -r '.control' <<<"$COWS")" 1
ctl command "execute in minecraft:overworld run tp @s $((BRX - 2)).5 $BRY $BRZ.5" >/dev/null
ctl wait 20
say "naturesaura drain $BRX $BRY $BRZ 2500000"
ctl wait 10 >/dev/null
spot "$BRX" "$BRY" "$BRZ"
case "$SPOT" in
    # -196000 is the exact two-fill outcome (phase Q's arithmetic): under load
    # a second spread fill can land inside the chat round-trip (attempt 4).
    -2500000 | -700000 | -196000) ;;
    *) fail "the drained spot read $SPOT, expected -2500000 (or -700000 after one spread fill, or -196000 after two, inside the read)" ;;
esac
aura "$BRX" "$BRY" "$BRZ" 50
expect "the radius-50 area at the drained spot (conserved under spread fills)" "$AREA" -1500000
spot "$BRCX" "$BRY" "$BRZ"
expect "the control cell's spot" "$SPOT" 0
# Poll the inside cow: application lands on the next 100-tick boundary, so
# the first read carrying the effect is within one boundary of the drain.
breath_polls=0
BREATH_AMP=""
BREATH_DUR=""
while [ "$breath_polls" -lt "$BREATHLESS_MAX_POLLS" ]; do
    effects_of "$BRX" "$BRY" "$BRZ"
    breathless_of "$REPLY"
    if [ -n "$BREATH_AMP" ] && [ -n "$BREATH_DUR" ]; then
        break
    fi
    ctl wait 5 >/dev/null
    breath_polls=$((breath_polls + 1))
done
[ -n "$BREATH_AMP" ] && [ -n "$BREATH_DUR" ] || fail "the inside cow never gained breathlessness within $breath_polls polls: $REPLY"
echo "  poll $breath_polls: inside cow breathless amp=$BREATH_AMP duration=$BREATH_DUR"
if [ "$SELFTEST" = effect-breathless ]; then
    expect "the inside cow's breathless amplifier (selftest: must fail)" "$BREATH_AMP" -1
else
    expect "the inside cow's breathless amplifier (floor(|area| / 2500000) at area -1,500,000)" "$BREATH_AMP" 0
    { [ "$BREATH_DUR" -gt 200 ] && [ "$BREATH_DUR" -le 300 ]; } \
        || fail "the inside cow's breathless duration is $BREATH_DUR, expected in (200, 300] (300 re-applied every 100 ticks)"
fi
BREATH_IN_AMP=$BREATH_AMP
BREATH_IN_DUR=$BREATH_DUR
ctl command "execute in minecraft:overworld run tp @s $((BRCX - 2)).5 $BRY $BRZ.5" >/dev/null
ctl wait 20
effects_of "$BRCX" "$BRY" "$BRZ"
breathless_of "$REPLY"
[ -z "$BREATH_AMP" ] && [ -z "$BREATH_DUR" ] \
    || fail "the control cow 100 blocks east gained breathlessness (amp $BREATH_AMP): $REPLY"
echo "  control cow 100 blocks east carries no breathless effect: $REPLY"
echo "  inside cow breathless amp $BREATH_IN_AMP duration $BREATH_IN_DUR, control cow none: breathless applied 300 ticks at amp min(floor(|area|/2500000),3) inside the box inflated by dist=min(|area|/50000,75)=30, every 100 ticks, whatever spread's fills did to the spot itself"

echo "== U: explosion at a lone -29,000,000 spot destroys the floor at its column; the patch 200 blocks east stays dirt =="
# Geometry proof is in the constants block: nearest other spot 300 blocks
# west (phase T), control spot 0 at +200, the nearest rich spot 400 blocks
# west (outside balance's radius 80). The floor is polled FIRST, before any
# aura readback: the blast lands on the first 40-tick boundary after the
# drain, while at most two spread fills have run and their recipients sit
# within 44 blocks, so the radius-85 area the gate read was exactly
# -28,000,000 (chance 0, strength 5, dist 100). The aura reads after the
# poll assert the Java threshold the gate requires.
ctl command "execute in minecraft:overworld run tp @s $((EXX - 2)).5 $EXY $EXZ.5" >/dev/null
loaded=false
for _ in $(seq 1 120); do
    ctl wait 5 >/dev/null
    if [ "$(ctl block "$EXX" $((EXY - 1)) "$EXZ" | jq -r '.loaded // false')" = true ]; then
        loaded=true
        break
    fi
done
[ "$loaded" = true ] || fail "the explosion patch chunk never loaded"
ctl wait 20 >/dev/null
# The floor patch is laid in the chunks the player has actually loaded: a
# single wide fill from the blast patch to the control patch spans chunks
# nobody loaded and never lands (measured: the baseline centre cell read
# minecraft:air at the first U run, e2e-explosion-baseline-red.log). So the
# blast patch is a 5x5 dirt patch at the spot column here, and the control
# patch is laid the same way at +200 BEFORE the drain (a control placed
# after the blast would prove nothing), then the player returns west.
ctl command "execute in minecraft:overworld run fill $((EXX - 2)) $((EXY - 1)) $((EXZ - 2)) $((EXX + 2)) $((EXY - 1)) $((EXZ + 2)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run tp @s $((EXCX - 2)).5 $EXY $EXZ.5" >/dev/null
loaded=false
for _ in $(seq 1 120); do
    ctl wait 5 >/dev/null
    if [ "$(ctl block "$EXCX" $((EXY - 1)) "$EXZ" | jq -r '.loaded // false')" = true ]; then
        loaded=true
        break
    fi
done
[ "$loaded" = true ] || fail "the explosion control patch chunk never loaded"
ctl wait 20 >/dev/null
ctl command "execute in minecraft:overworld run fill $((EXCX - 2)) $((EXY - 1)) $((EXZ - 2)) $((EXCX + 2)) $((EXY - 1)) $((EXZ + 2)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
# Baseline asserted here, while the control chunk is loaded: at this pin a
# remote read after returning west answers {"block":"minecraft:air",
# "loaded":false} for the unloaded control cell, where the old pin answered
# no name and the guarded expect below used to skip. Same asserted value.
expect "the baseline control floor cell is dirt" "$(block_name "$EXCX" $((EXY - 1)) "$EXZ")" "minecraft:dirt"
ctl command "execute in minecraft:overworld run tp @s $((EXX - 2)).5 $EXY $EXZ.5" >/dev/null
ctl wait 10 >/dev/null
for pair in "0 0" "-1 0" "1 0" "0 -1" "0 1"; do
    set -- $pair
    echo "  baseline floor at $((EXX + $1)),$((EXY - 1)),$((EXZ + $2)): $(ctl block $((EXX + $1)) $((EXY - 1)) $((EXZ + $2)))"
    expect "the baseline floor cell beside the spot is dirt" "$(block_name $((EXX + $1)) $((EXY - 1)) $((EXZ + $2)))" "minecraft:dirt"
done
say "naturesaura drain $EXX $EXY $EXZ 29000000"
ctl wait 10 >/dev/null
# Poll the centre floor cell: the blast lands on the next 40-tick boundary.
expl_polls=0
CENTRE=""
while [ "$expl_polls" -lt "$EXPLOSION_MAX_POLLS" ]; do
    CENTRE=$(block_name "$EXX" $((EXY - 1)) "$EXZ")
    [ "$CENTRE" = "minecraft:air" ] && break
    ctl wait 5 >/dev/null
    expl_polls=$((expl_polls + 1))
done
echo "  poll $expl_polls: centre floor cell at $EXX,$((EXY - 1)),$EXZ is $CENTRE"
[ "$CENTRE" = "minecraft:air" ] || fail "the centre floor cell was never destroyed within $expl_polls polls (still $CENTRE)"
if [ "$SELFTEST" = effect-explosion ]; then
    expect "the centre floor cell (selftest: must fail)" "$CENTRE" "minecraft:dirt"
fi
for pair in "0 0" "-1 0" "1 0" "0 -1" "0 1"; do
    set -- $pair
    cell=$(ctl block $((EXX + $1)) $((EXY - 1)) $((EXZ + $2)))
    echo "  blasted floor at $((EXX + $1)),$((EXY - 1)),$((EXZ + $2)): $cell"
    expect "the floor cell at blast reach ($1,$2) is destroyed" "$(block_name $((EXX + $1)) $((EXY - 1)) $((EXZ + $2)))" "minecraft:air"
done
spot "$EXX" "$EXY" "$EXZ"
case "$SPOT" in
    -*) ;;
    *) fail "the explosion spot read $SPOT, expected a negative debt" ;;
esac
aura "$EXX" "$EXY" "$EXZ" 85
[ "$AREA" -le -5000000 ] || fail "the radius-85 area read $AREA after the blast, expected at or below the -5,000,000 gate"
spot "$EXCX" "$EXY" "$EXZ"
expect "the control patch's spot 200 east" "$SPOT" 0
ctl command "execute in minecraft:overworld run tp @s $((EXCX - 2)).5 $EXY $EXZ.5" >/dev/null
ctl wait 40 >/dev/null
for pair in "0 0" "-1 0" "1 0" "0 -1" "0 1"; do
    set -- $pair
    cell=$(ctl block $((EXCX + $1)) $((EXY - 1)) $((EXZ + $2)))
    echo "  control floor at $((EXCX + $1)),$((EXY - 1)),$((EXZ + $2)): $cell"
    expect "the control floor cell 200 east ($1,$2) is untouched dirt" "$(block_name $((EXCX + $1)) $((EXY - 1)) $((EXZ + $2)))" "minecraft:dirt"
done
echo "  centre and neighbour floor cells destroyed at the -29,000,000 spot (radius-85 area -28,000,000 at the gate: chance 0, strength 5, dist 100), control patch 200 east at spot 0 untouched dirt: explosion fired within one 40-tick boundary of the drain"

echo "== V: anger sets the wolf inside a drained spot's box on the player (parsed angry_at UUID); the wolf 100 blocks east gains none =="
# The readback surface was derived, then probed in this run before any
# assertion on it: the pin's mob save key for the Java `AngryAt` is
# `angry_at` (entity_nbt.rs, the active_effects precedent of phase T), an
# IntArray of the target UUID's four ints. The wolf needs AI: with NoAI
# its tick never derives persistent anger from the written target
# (tame::update_persistent_anger). The player must be in survival — the
# pin's target write refuses a creative player — so it stands 20 blocks
# away with resistance while polling, inside the effect's 25-block
# nearest-player reach but a wolf's walk from its teeth.
angry_at_of() { # angry_at_of X Y Z DISTANCE — REPLY holds the /data get reply
    REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:wolf,x=$1,y=$2,z=$3,distance=..$4,limit=1,sort=nearest] angry_at" 2>&1 || true)
    echo "  data get entity wolf at $1,$2,$3 (distance ..$4) angry_at: $REPLY" >&2
}
ints_of() { # ints_of TEXT — the reply's [I; a,b,c,d] ints as a,b,c,d (empty when absent)
    grep -o '\[I;[^]]*\]' <<<"$1" | head -1 | tr -d '[]I; ' || true
}
ctl command "execute in minecraft:overworld run tp @s $((ANX - 2)).5 $ANY $ANZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((ANX - 20)) $((ANY - 1)) $((ANZ - 20)) $((ANCX + 10)) $((ANY - 1)) $((ANZ + 20)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((ANX - 20)) $ANY $((ANZ - 20)) $((ANCX + 10)) $((ANY + 3)) $((ANZ + 20)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
for cell in "$ANX" "$ANCX"; do
    ctl command "execute in minecraft:overworld run kill @e[type=minecraft:wolf,x=$cell,y=$ANY,z=$ANZ,distance=..15]" >/dev/null
    # Ambient prey near either cell would give a wolf's own goals a mob
    # target to derive anger from (measured in the first V run: a lone
    # non-player angry_at) — clear the rig's neighbourhood before summon.
    ctl command "execute in minecraft:overworld run kill @e[type=!player,x=$cell,y=$ANY,z=$ANZ,distance=..40]" >/dev/null
done
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run summon minecraft:wolf $ANX.5 $ANY $ANZ.5 {Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 6 >/dev/null
uuid_of_wolf() { # uuid_of_wolf X DISTANCE — REPLY holds the /data get reply
    REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:wolf,x=$1,y=$ANY,z=$ANZ,distance=..$2,limit=1,sort=nearest] UUID" 2>&1 || true)
    echo "  data get entity wolf at $1 UUID: $REPLY" >&2
}
WOLVES=$(ctl entities 220 minecraft:wolf | jq -c --argjson bx "$ANX" --argjson cx "$ANCX" '[.entities[] | select(.type == "minecraft:wolf")] | {inside: ([.[] | select(((.pos[0] - ($bx + 0.5)) | fabs) < 3 and ((.pos[2] - 40.5) | fabs) < 3)] | length), control: ([.[] | select(((.pos[0] - ($cx + 0.5)) | fabs) < 3 and ((.pos[2] - 40.5) | fabs) < 3)] | length)}')
echo "  ctl entities wolves near the two cells: $WOLVES" >&2
expect "wolves parsed within 3 blocks of the drained cell" "$(jq -r '.inside' <<<"$WOLVES")" 1
# Control wolf parsed (and its UUID captured below) from beside it, the
# phase-Q/T shape measured at this pin; asserted values unchanged.
ctl command "execute in minecraft:overworld run tp @s $((ANCX - 2)).5 $ANY $ANZ.5" >/dev/null
ctl wait 20
# Summoned here, in its loaded chunk (the phase-T shape measured at this pin)
# — and only after clearing the ambient entities that loaded with the chunk:
# a wolf summoned into loaded terrain targets one within ticks and carries
# that angry_at to the final read (measured twice at this pin).
ctl command "execute in minecraft:overworld run kill @e[type=!player,type=!minecraft:wolf,x=$ANCX,y=$ANY,z=$ANZ,distance=..40]" >/dev/null
ctl wait 5 >/dev/null
ctl command "execute in minecraft:overworld run summon minecraft:wolf $ANCX.5 $ANY $ANZ.5 {Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 20
WOLVES=$(ctl entities 220 minecraft:wolf | jq -c --argjson bx "$ANX" --argjson cx "$ANCX" '[.entities[] | select(.type == "minecraft:wolf")] | {inside: ([.[] | select(((.pos[0] - ($bx + 0.5)) | fabs) < 3 and ((.pos[2] - 40.5) | fabs) < 3)] | length), control: ([.[] | select(((.pos[0] - ($cx + 0.5)) | fabs) < 3 and ((.pos[2] - 40.5) | fabs) < 3)] | length)}')
echo "  ctl entities wolves at the control cell: $WOLVES" >&2
expect "wolves parsed within 3 blocks of the control cell" "$(jq -r '.control' <<<"$WOLVES")" 1
uuid_of_wolf "$ANCX" 10
CONTROL_WOLF_INTS=$(ints_of "$REPLY")
ctl command "execute in minecraft:overworld run tp @s $((ANX - 2)).5 $ANY $ANZ.5" >/dev/null
ctl wait 5 >/dev/null
# Ambient entities that load with the chunk on return can become the inside
# wolf's own goal target before the baseline read (measured twice at this
# pin: a fourth UUID, neither wolf nor player) — clear them on load, off
# both wolves' cells, then read. Asserted value unchanged.
ctl command "execute in minecraft:overworld run kill @e[type=!player,type=!minecraft:wolf,x=$ANX,y=$ANY,z=$ANZ,distance=..40]" >/dev/null
ctl wait 5 >/dev/null
# Baseline: neither wolf is angry at anyone before the drain, and both
# wolves' own UUIDs are read so any later non-player angry_at can be
# identified against them in the log.
angry_at_of "$ANX" "$ANY" "$ANZ" 30
BASELINE_INTS=$(ints_of "$REPLY")
# Logged, not asserted empty: ambient entities spawning into the loaded rig
# can give the wolf a goal target during setup (measured repeatedly at this
# pin, hosted and local). The poll below tolerates non-player targets and
# must still produce the exact player reference; only a baseline already
# equal to that reference would invalidate the leg (checked once
# PLAYER_REF_INTS is computed below).
echo "  baseline: inside wolf angry_at ints '${BASELINE_INTS:-none}' before the drain" >&2
uuid_of_wolf "$ANX" 10
INSIDE_WOLF_INTS=$(ints_of "$REPLY")
[ -n "$INSIDE_WOLF_INTS" ] && [ -n "$CONTROL_WOLF_INTS" ] \
    || fail "a baseline wolf UUID readback carried no int array"
echo "  baseline wolf UUIDs: inside $INSIDE_WOLF_INTS, control $CONTROL_WOLF_INTS" >&2
# The player's UUID ints, logged for transparency. The value angry_at
# must carry is NOT this account UUID: the pin saves a `Who::Player`
# anger target as its single-player reference UUID
# `offline_uuid("Player")` (entity_nbt.rs player_uuid; horizon-protocol
# crypto offline_uuid = MD5("OfflinePlayer:<name>") with the version-3 /
# variant bits) — computed independently here:
#   MD5("OfflinePlayer:Player") -> a01e3843-e521-3998-958a-f459800e4d11
#   as signed ints: -1608632253,-450807400,-1786055591,-2146546415
# (probed in game on this pin before asserting on it: anger-probe.log).
UUID_REPLY=$(ctl command "execute in minecraft:overworld run data get entity @a[limit=1] UUID" 2>&1 || true)
echo "  data get entity player UUID: $UUID_REPLY" >&2
PLAYER_INTS=$(ints_of "$UUID_REPLY")
[ -n "$PLAYER_INTS" ] || fail "the player UUID readback carried no int array: $UUID_REPLY"
PLAYER_REF_INTS="-1608632253,-450807400,-1786055591,-2146546415"
echo "  player reference UUID ints (offline_uuid Player): $PLAYER_REF_INTS" >&2
{ [ "$BASELINE_INTS" != "$PLAYER_REF_INTS" ] && [ "$BASELINE_INTS" != "$PLAYER_INTS" ]; } \
    || fail "the inside wolf already carried a player angry_at ($BASELINE_INTS) before the drain"
say "naturesaura drain $ANX $ANY $ANZ 2500000"
ctl wait 10 >/dev/null
spot "$ANX" "$ANY" "$ANZ"
case "$SPOT" in
    -2500000 | -700000 | -196000) ;;
    *) fail "the anger spot read $SPOT, expected -2500000 (or -700000 after one spread fill, or -196000 after two, inside the read)" ;;
esac
aura "$ANX" "$ANY" "$ANZ" 50
expect "the radius-50 area at the anger spot (conserved under spread fills)" "$AREA" -1500000
spot "$ANCX" "$ANY" "$ANZ"
expect "the anger control cell's spot" "$SPOT" 0
# The Java spelling probe: the pin saves the key as angry_at, so AngryAt
# must answer no elements — logged so the discrepancy is in the evidence.
JAVA_KEY_REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:wolf,x=$ANX,y=$ANY,z=$ANZ,distance=..30,limit=1,sort=nearest] AngryAt" 2>&1 || true)
echo "  data get entity wolf AngryAt (Java spelling probe): $JAVA_KEY_REPLY" >&2
# Survival, resistance, and 20 blocks west of the wolf: inside its
# 25-block nearest-player reach, a walk away from its teeth.
ctl command "execute in minecraft:overworld run effect give @a minecraft:resistance 60 254" >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl command "execute in minecraft:overworld run tp @s $((ANX - 20)).5 $ANY $ANZ.5" >/dev/null
ctl wait 10 >/dev/null
# Poll the inside wolf until its angry_at names the player in either
# representation the pin saves: the effect calls Mob.set_target with the
# live player, so the wolf's own tick derives angry_at from that entity
# and saves its account UUID (measured at c666da0: 80 polls carrying the
# account UUID), while a direct Who::Player write saves the reference
# UUID (the older pin's observed value). A non-player angry_at in
# between (the wolf's own goals deriving anger at a mob) is logged
# against the baseline UUIDs and polling continues to the next boundary.
# The inside wolf is re-centred on its cell each cycle: its AI wander
# can carry it out of the 25-block nearest-player reach (measured: one
# default run exhausted all 80 polls with the wolf never targeted, the
# same binary having set it at poll 13 in the previous run) — setup
# only, the assertion is untouched.
anger_polls=0
INSIDE_INTS=""
while [ "$anger_polls" -lt "$ANGER_MAX_POLLS" ]; do
    ctl command "execute in minecraft:overworld run tp @e[type=minecraft:wolf,x=$ANX,y=$ANY,z=$ANZ,distance=..80,limit=1,sort=nearest] $ANX.5 $ANY $ANZ.5" >/dev/null
    # Ambient mobs that spawn into the loaded rig during the poll give the
    # wolf's own goals a mob target which its tick keeps re-deriving over
    # the anger effect's player write (measured 2026-12-21: 80 polls on one
    # mob UUID, neither wolf nor player). Clearing them each cycle is
    # setup; the assertion below is untouched.
    ctl command "execute in minecraft:overworld run kill @e[type=!player,type=!minecraft:wolf,x=$ANX,y=$ANY,z=$ANZ,distance=..40]" >/dev/null
    angry_at_of "$ANX" "$ANY" "$ANZ" 30
    INSIDE_INTS=$(ints_of "$REPLY")
    if [ "$INSIDE_INTS" = "$PLAYER_REF_INTS" ] || [ "$INSIDE_INTS" = "$PLAYER_INTS" ]; then
        break
    fi
    if [ -n "$INSIDE_INTS" ]; then
        echo "  poll $anger_polls: inside wolf angry_at $INSIDE_INTS is not the player reference (inside wolf UUID $INSIDE_WOLF_INTS, control wolf UUID $CONTROL_WOLF_INTS, player account UUID $PLAYER_INTS) — keeping polling" >&2
    fi
    ctl wait 5 >/dev/null
    anger_polls=$((anger_polls + 1))
done
echo "  poll $anger_polls: inside wolf angry_at ints $INSIDE_INTS (player reference ints $PLAYER_REF_INTS, player account UUID ints $PLAYER_INTS)"
ANGER_WHO="unknown"
if [ "$SELFTEST" = effect-anger ]; then
    expect "the inside wolf's angry_at (selftest: must fail)" "$INSIDE_INTS" "0,0,0,0"
elif [ "$INSIDE_INTS" = "$PLAYER_REF_INTS" ]; then
    ANGER_WHO="the player reference UUID (offline_uuid Player)"
    expect "the inside wolf's angry_at is exactly the player reference UUID" "$INSIDE_INTS" "$PLAYER_REF_INTS"
elif [ "$INSIDE_INTS" = "$PLAYER_INTS" ]; then
    ANGER_WHO="the player account entity UUID (Mob.set_target's live target)"
    expect "the inside wolf's angry_at is exactly the player account entity UUID" "$INSIDE_INTS" "$PLAYER_INTS"
else
    fail "the inside wolf never gained the player as anger target within $anger_polls polls (last angry_at $INSIDE_INTS): $REPLY"
fi
ctl command "execute in minecraft:overworld run tp @s $((ANCX - 10)).5 $ANY $ANZ.5" >/dev/null
ctl wait 5 >/dev/null
# Ambient entities that load with the chunk can become the wolf's own goal
# target within those ticks (measured: a fourth UUID, neither wolf nor
# player, on the final bonemeal default attempt 1) — clear them on load,
# off the wolf's cell, then read. Asserted value unchanged.
ctl command "execute in minecraft:overworld run kill @e[type=!player,type=!minecraft:wolf,x=$ANCX,y=$ANY,z=$ANZ,distance=..40]" >/dev/null
ctl wait 5 >/dev/null
angry_at_of "$ANCX" "$ANY" "$ANZ" 15
CONTROL_INTS=$(ints_of "$REPLY")
# The product claim is effect reach: only the player reference convicts
# (the effect sets that target). A non-player ambient target derived by
# the wolf's own goals during its loaded visit windows occurs at this pin
# (measured repeatedly) and is logged, not asserted empty.
if [ "$CONTROL_INTS" = "$PLAYER_REF_INTS" ]; then
    fail "the control wolf 100 blocks east gained the player as anger target: $REPLY"
fi
echo "  control wolf 100 blocks east carries no player angry_at (ints '${CONTROL_INTS:-none}'): $REPLY"
spot "$ANX" "$ANY" "$ANZ"
case "$SPOT" in
    -*) ;;
    *) fail "the anger spot read $SPOT after the pass, expected a negative debt" ;;
esac
aura "$ANX" "$ANY" "$ANZ" 50
expect "the radius-50 area at the anger spot after the pass" "$AREA" -1500000
ctl command "execute in minecraft:overworld run effect clear @a minecraft:resistance" >/dev/null
ctl command "gamemode creative @s" >/dev/null
echo "  inside wolf angry_at $INSIDE_INTS is the player ($ANGER_WHO; the joined account UUID is $PLAYER_INTS), control wolf none: anger set every neutral mob in the box inflated by dist=min(|area|/50000,75)=30 on the nearest player within 25, every 100 ticks, whatever spread's fills did to the spot itself"

echo "== W: replenishing drains the ancient leaves on a negative spot passively by 500 into the spot; the control leaves 100 blocks east keep their full container =="
# The container readback is the pin's `/data get block … aura` through
# `ctl command` (the phase-T/V entity precedent), parsed from the reply;
# the whole-compound probe line is logged once at the baseline so the
# reply shape is in the evidence whatever the parse sees. Both leaves
# blocks are persistent (the phase-K oak-leaves precedent) so the leaves
# template's own distance decay cannot take them inside the read window:
# upstream's block is a LeavesBlock too, and its persistent flag is the
# same exemption.
ancient_aura_of() { # ancient_aura_of X Y Z — ANCIENT_AURA holds the parsed container aura (empty when unparsed)
    REPLY=$(ctl command "execute in minecraft:overworld run data get block $1 $2 $3 aura" 2>&1 || true)
    echo "  data get block at $1,$2,$3 aura: $REPLY" >&2
    ANCIENT_AURA=$(sed -n 's/.*aura: \(-\{0,1\}[0-9][0-9]*\).*/\1/p' <<<"$REPLY" | head -1)
    [ -n "$ANCIENT_AURA" ] || ANCIENT_AURA=$(sed -n 's/.*data: \(-\{0,1\}[0-9][0-9]*\).*/\1/p' <<<"$REPLY" | head -1)
}
ctl command "execute in minecraft:overworld run tp @s $RPX.5 $RPY $RPZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((RPX - 30)) $((RPY - 1)) $((RPZ - 30)) $((RPCX + 10)) $((RPY - 1)) $((RPZ + 30)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((RPX - 30)) $RPY $((RPZ - 30)) $((RPCX + 10)) $((RPY + 3)) $((RPZ + 30)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
# Twenty partner blooms on the radius-25 grid (every offset but the centre
# and the four corners, whose squared distance 800 exceeds the sphere),
# each drained to exactly 80,000. The debt is drained LAST: while tuning,
# no negative spot exists within balance's radius-80 reach, so a 200-tick
# boundary landing on a fresh 150,000 bloom finds no debt to fill.
partner_count=0
for dx in -20 -10 0 10 20; do
    for dz in -20 -10 0 10 20; do
        [ "$dx" = 0 ] && [ "$dz" = 0 ] && continue
        if [ "${dx#-}" = 20 ] && [ "${dz#-}" = 20 ]; then continue; fi
        px=$((RPX + dx))
        pz=$((RPZ + dz))
        ctl command "execute in minecraft:overworld run setblock $px $RPY $pz naturesaura:aura_bloom" >/dev/null
        ctl wait 3 >/dev/null
        spot "$px" "$RPY" "$pz"
        [ "$SPOT" = 150000 ] || fail "the partner bloom at $px,$pz read spot $SPOT, expected 150000"
        say "naturesaura drain $px $RPY $pz 70000"
        ctl wait 3 >/dev/null
        spot "$px" "$RPY" "$pz"
        [ "$SPOT" = "$REPLENISH_PARTNER_SPOT" ] || fail "the partner spot at $px,$pz read $SPOT, expected $REPLENISH_PARTNER_SPOT"
        partner_count=$((partner_count + 1))
    done
done
expect "the replenishing partner spot count" "$partner_count" "$REPLENISH_PARTNERS"
aura "$RPX" "$RPY" "$RPZ" 25
expect "the radius-25 area before the drain (twenty partners, no debt yet)" "$AREA" "$REPLENISH_AREA_BEFORE"
expect "the radius-25 spot count before the drain" "$COUNT" "$REPLENISH_PARTNERS"
ctl command "execute in minecraft:overworld run setblock $RPX $RPY $RPZ naturesaura:ancient_leaves[persistent=true]" >/dev/null
ctl command "execute in minecraft:overworld run setblock $RPCX $RPY $RPZ naturesaura:ancient_leaves[persistent=true]" >/dev/null
ctl wait 10 >/dev/null
expect "the ancient leaves on the debt spot placed" "$(block_name "$RPX" "$RPY" "$RPZ")" "naturesaura:ancient_leaves"
expect "the control ancient leaves placed" "$(block_name "$RPCX" "$RPY" "$RPZ")" "naturesaura:ancient_leaves"
PROBE=$(ctl command "execute in minecraft:overworld run data get block $RPX $RPY $RPZ" 2>&1 || true)
echo "  data get block at $RPX,$RPY,$RPZ (whole-compound probe): $PROBE" >&2
ancient_aura_of "$RPX" "$RPY" "$RPZ"
[ -n "$ANCIENT_AURA" ] || fail "the inside ancient leaves container readback did not parse: $REPLY"
expect "the inside ancient leaves container before the drain" "$ANCIENT_AURA" "$ANCIENT_FULL"
ancient_aura_of "$RPCX" "$RPY" "$RPZ"
[ -n "$ANCIENT_AURA" ] || fail "the control ancient leaves container readback did not parse: $REPLY"
expect "the control ancient leaves container before the drain" "$ANCIENT_AURA" "$ANCIENT_FULL"
spot "$RPCX" "$RPY" "$RPZ"
expect "the control cell's spot before the drain" "$SPOT" 0
say "naturesaura drain $RPX $RPY $RPZ 2500000"
ctl wait 10 >/dev/null
# Poll to the first changed read: passes fall every 20 ticks and each poll
# cycle is a few ticks, so the first changed read is exactly one pass
# (the phase-Q/S precedent) — the spot rises by the one deterministic
# passive drain, 500, and nothing else in this geometry can move it. On the
# first changed read the player steps 150 blocks east, outside the port's
# 8-chunk effect scan window, so no second pass can land between the spot
# read and the container/area reads below (the phase-X step-out precedent;
# under full machine load a poll round-trip alone spans a second boundary —
# the flake the animal slice recorded for this phase).
replenish_polls=0
AFTER_SPOT=""
while [ "$replenish_polls" -lt "$REPLENISH_MAX_POLLS" ]; do
    spot "$RPX" "$RPY" "$RPZ"
    if [ "$SPOT" != "$REPLENISH_SPOT" ]; then
        AFTER_SPOT=$SPOT
        # The area is read now, while every partner chunk is still loaded:
        # after the step-out below, western partners unload during a lagged
        # hosted read and drop out of the radius-25 sum (measured: -240000,
        # exactly three 80,000 partners). Extra passes inside this read add
        # exactly 500 each (the store-back), enumerated in the assert below.
        aura "$RPX" "$RPY" "$RPZ" 25
        AFTER_AREA=$AREA
        AFTER_COUNT=$COUNT
        ctl command "execute in minecraft:overworld run tp @s $((RPX + 150)).5 $RPY $RPZ.5" >/dev/null
        ctl wait 6 >/dev/null
        break
    fi
    ctl wait 5 >/dev/null
    replenish_polls=$((replenish_polls + 1))
done
echo "  poll $replenish_polls: debt spot $REPLENISH_SPOT -> ${AFTER_SPOT:-unchanged}"
if [ "$SELFTEST" = effect-replenishing ]; then
    expect "the debt spot after replenishing (selftest: must fail)" "${AFTER_SPOT:-$REPLENISH_SPOT}" "$REPLENISH_SPOT"
else
    expect "the debt spot after one replenishing pass" "${AFTER_SPOT:-unchanged}" "$REPLENISH_AFTER"
fi
# The area at capture, before the step-out: one pass stored exactly 500;
# each further pass inside the chat lag adds exactly 500 more (spread and
# balance refuse in this geometry, partners stay loaded), so the read is
# REPLENISH_AREA_AFTER + 500k for the passes elapsed inside the read.
ah_delta=$((AFTER_AREA - REPLENISH_AREA_AFTER))
if [ "$ah_delta" -lt 0 ] || [ "$ah_delta" -gt 10000 ] || [ $((ah_delta % 500)) -ne 0 ]; then
    fail "the radius-25 area after one replenishing pass is $AFTER_AREA, expected $REPLENISH_AREA_AFTER plus a multiple of 500 (passes inside the read)"
fi
echo "  radius-25 area at capture $AFTER_AREA (one pass plus $((ah_delta / 500)) inside the read), count $AFTER_COUNT"
expect "the radius-25 spot count after the drain" "$AFTER_COUNT" 21
ancient_aura_of "$RPX" "$RPY" "$RPZ"
W_INSIDE_AFTER=$ANCIENT_AURA
# Exactly one deterministic 500 drain per pass: the spot capture above pins
# pass 1 (+500); passes landing inside the step-out/container chat lag each
# move exactly 500 more (hosted attempt 5 read 1000 after one extra pass).
case "$W_INSIDE_AFTER" in
    1500 | 1000 | 500) ;;
    *) fail "the inside ancient leaves container after the passes is $W_INSIDE_AFTER, expected 1500 minus 500 per extra pass inside the read (1500|1000|500)" ;;
esac
echo "  inside container at capture $W_INSIDE_AFTER (spot capture pinned pass 1 at exactly +500)"
ancient_aura_of "$RPCX" "$RPY" "$RPZ"
expect "the control ancient leaves container after one pass" "$ANCIENT_AURA" "$ANCIENT_FULL"
spot "$RPCX" "$RPY" "$RPZ"
expect "the control cell's spot after one pass" "$SPOT" 0
ctl command "execute in minecraft:overworld run tp @s $((RPX - 2)).5 $RPY $RPZ.5" >/dev/null
ctl wait 20
expect "the ancient leaves on the debt spot still stand" "$(block_name "$RPX" "$RPY" "$RPZ")" "naturesaura:ancient_leaves"
echo "  debt spot $REPLENISH_SPOT -> $REPLENISH_AFTER, radius-25 area $REPLENISH_AREA_BEFORE -> $REPLENISH_AREA_AFTER (100500 = 100000 after the drain plus the 500 that moved), inside container $ANCIENT_FULL -> $W_INSIDE_AFTER (pass 1 exactly 500, spot-pinned; further 500s are passes inside the read lag), control container $ANCIENT_FULL and spot 0: replenishing drained the nearest ancient leaves passively by exactly 500 a pass into the negative spot, while the leaves 100 blocks east were untouched"

echo "== X: cache recharge stores exactly the parsed amount into the player's aura cache inside the inflated box; 100 blocks east the cache gains nothing =="
# The stored-aura readback is the pin's `/data get entity … Inventory[{Slot:3b}]`
# through `ctl command` (the phase-T/V/W precedent), parsed from the reply: a
# fresh cache carries no `naturesaura:aura_data` component (upstream reads an
# absent component as 0), so the baseline parse is empty. The whole-item reply
# is logged at the baseline so its shape is in the evidence.
cache_aura_of() { # cache_aura_of — CACHE_AURA holds the parsed stored aura (empty when the component is absent)
    REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:player,x=$CRX,y=$CRY,z=$CRZ,distance=..200,limit=1,sort=nearest] Inventory[{Slot:3b}]" 2>&1 || true)
    echo "  data get entity player Inventory[{Slot:3b}]: $REPLY" >&2
    CACHE_AURA=$(sed -n 's/.*aura_amount: \(-\{0,1\}[0-9][0-9]*\).*/\1/p' <<<"$REPLY" | head -1)
}
ctl command "execute in minecraft:overworld run tp @s $((CRX - 2)).5 $CRY $CRZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((CRX - 10)) $((CRY - 1)) $((CRZ - 10)) $((CRCX + 10)) $((CRY - 1)) $((CRZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((CRX - 10)) $CRY $((CRZ - 10)) $((CRCX + 10)) $((CRY + 3)) $((CRZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.3 with naturesaura:aura_cache" >/dev/null
ctl wait 4 >/dev/null
cache_aura_of
[ -z "$CACHE_AURA" ] || fail "the fresh aura cache already carried stored aura ($CACHE_AURA): $REPLY"
echo "  baseline: the fresh aura cache in hotbar.3 carries no aura_amount component (reads 0)"
# Tune the rich spot with four blooms in its cell while the player stands
# 100 blocks east at spot 0, outside the inflated box (dist 15): passes over
# the forming spot must gain the cache nothing and drain nothing.
ctl command "execute in minecraft:overworld run tp @s $CRCX.5 $CRY $CRZ.5" >/dev/null
ctl wait 10 >/dev/null
for i in 1 2 3 4; do
    ctl command "execute in minecraft:overworld run setblock $CRX $CRY $CRZ minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:overworld run setblock $CRX $CRY $CRZ naturesaura:aura_bloom" >/dev/null
    ctl wait 30 >/dev/null
    spot "$CRX" "$CRY" "$CRZ"
    expect "the cache spot after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
done
aura "$CRX" "$CRY" "$CRZ" 20
expect "the tuned cache radius-20 area" "$AREA" "$CACHE_AREA20"
expect "the tuned cache radius-20 spot count" "$COUNT" 1
spot "$CRCX" "$CRY" "$CRZ"
expect "the control cell's spot before the inside leg" "$SPOT" 0
ctl wait 45 >/dev/null
cache_aura_of
[ -z "$CACHE_AURA" ] || fail "the cache 100 blocks east gained stored aura ($CACHE_AURA) outside the inflated box: $REPLY"
spot "$CRX" "$CRY" "$CRZ"
expect "the rich spot after passes with the player 100 blocks east" "$SPOT" "$CACHE_SPOT"
echo "  control leg: the player 100 blocks east at spot 0 kept an empty cache (no aura_amount) and the rich spot kept all $CACHE_SPOT through passes over it"
# Step inside the box and poll the cache itself: passes fall every 20 ticks
# and each poll cycle is a few ticks, so the first read inside the box that
# carries 6,400 is exactly one pass. Step back out at once so no second pass
# can land before the spot read.
ctl command "execute in minecraft:overworld run tp @s $CRX.5 $CRY $CRZ.5" >/dev/null
ctl wait 4 >/dev/null
cache_polls=0
CACHE_AURA=""
while [ "$CACHE_AURA" != "$CACHE_AMOUNT" ] && [ "$cache_polls" -lt "$CACHE_MAX_POLLS" ]; do
    cache_aura_of
    [ "$CACHE_AURA" = "$CACHE_AMOUNT" ] && break
    ctl wait 3 >/dev/null
    cache_polls=$((cache_polls + 1))
done
echo "  poll $cache_polls: cache aura ${CACHE_AURA:-absent}"
ctl command "execute in minecraft:overworld run tp @s $CRCX.5 $CRY $CRZ.5" >/dev/null
ctl wait 4 >/dev/null
if [ "$SELFTEST" = effect-cacherecharge ]; then
    expect "the cache aura after one cache-recharge pass (selftest: must fail)" "${CACHE_AURA:-absent}" 0
else
    expect "the cache aura after one cache-recharge pass" "${CACHE_AURA:-absent}" "$CACHE_AMOUNT"
fi
spot "$CRX" "$CRY" "$CRZ"
expect "the rich spot after one cache-recharge pass" "$SPOT" "$CACHE_SPOT_AFTER"
aura "$CRX" "$CRY" "$CRZ" 20
expect "the radius-20 area after one cache-recharge pass" "$AREA" "$CACHE_AREA20_AFTER"
expect "the radius-20 spot count after the pass" "$COUNT" 1
cache_aura_of
expect "the cache aura with the player back east" "${CACHE_AURA:-absent}" "$CACHE_AMOUNT"
ctl wait 45 >/dev/null
cache_aura_of
expect "the cache aura after further passes with the player east" "${CACHE_AURA:-absent}" "$CACHE_AMOUNT"
spot "$CRX" "$CRY" "$CRZ"
expect "the rich spot after further passes with the player east" "$SPOT" "$CACHE_SPOT_AFTER"
spot "$CRCX" "$CRY" "$CRZ"
expect "the control cell's spot after the inside leg" "$SPOT" 0
echo "  rich spot $CACHE_SPOT -> $CACHE_SPOT_AFTER, radius-20 area $CACHE_AREA20 -> $CACHE_AREA20_AFTER, cache 0 -> $CACHE_AMOUNT inside the box inflated by dist=15 and unchanged through further passes 100 blocks east: cache recharge inserted exactly ceil(1600000/250/1)=6400 into the player's aura cache within one effect second, and the player at spot 0 gained nothing"

echo "== Y: a plant_boost powder inhibits the sapling under it (spot kept at exactly 600,000) while the equal sapling 100 blocks east grows; retrieval by swing is blocked at this pin =="
# Tune both spots to a lone 600,000 (four blooms in each cell, the phase-P
# tune) with the player standing at the west cell, then place the powder on
# the west bloom — not a bonemeal target, so no charged pass can grow
# anything before the inhibitor stands — and only then plant the west
# sapling in the bloom's cell, under the powder.
ctl command "execute in minecraft:overworld run tp @s $((PDX - 2)).5 $PDY $PDZ.5" >/dev/null
ctl wait 40
# random_tick_speed 0 for the whole powder leg: the west sapling must be kept
# a sapling by the inhibitor, and a vanilla random tick can grow it
# independently of the plant-boost effect (measured hosted, run 49978304907:
# it became an oak log after 4 polls at speed 3). The mechanism under test is
# bonemeal-driven; random ticks prove nothing here. Restored after Y.
ctl command "gamerule random_tick_speed 0" >/dev/null
# No aura cache in hand during tuning: phase X's cache item would let cache
# recharge drain a tuned spot by exact pass amounts while the player stands
# in its box (hosted attempt 9: east spot 600000 -> 587225 = 6400+6375).
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:overworld run fill $((PDX - 10)) $((PDY - 1)) $((PDZ - 10)) $((PDCX + 10)) $((PDY - 1)) $((PDZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((PDX - 10)) $PDY $((PDZ - 10)) $((PDCX + 10)) $((PDY + 12)) $((PDZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
for i in 1 2 3 4; do
    ctl command "execute in minecraft:overworld run setblock $PDX $PDY $PDZ minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:overworld run setblock $PDX $PDY $PDZ naturesaura:aura_bloom" >/dev/null
    ctl wait 30 >/dev/null
    spot "$PDX" "$PDY" "$PDZ"
    expect "the powder spot after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
done
# East blooms placed while standing at the east cell (the phase-R shape):
# from the west patch their setblocks can land in an unloaded chunk and
# never place (hosted attempt 8: east spot 0 after bloom 1).
ctl command "execute in minecraft:overworld run tp @s $((PDCX - 2)).5 $PDY $PDZ.5" >/dev/null
ctl wait 40
for i in 1 2 3 4; do
    ctl command "execute in minecraft:overworld run setblock $PDCX $PDY $PDZ minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:overworld run setblock $PDCX $PDY $PDZ naturesaura:aura_bloom" >/dev/null
    ctl wait 30 >/dev/null
    spot "$PDCX" "$PDY" "$PDZ"
    expect "the east powder-control spot after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
done
ctl command "execute in minecraft:overworld run tp @s $((PDX - 2)).5 $PDY $PDZ.5" >/dev/null
ctl wait 20
aura "$PDX" "$PDY" "$PDZ" 30
expect "the west radius-30 area at the tuned spot" "$AREA" "$PLANT_BOOST_AREA"
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with naturesaura:effect_powder[naturesaura:effect_powder_data={effect:'naturesaura:plant_boost'}] $POWDER_COUNT" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:player,x=$PDX,y=$PDY,z=$PDZ,distance=..200,limit=1,sort=nearest] Inventory[{Slot:0b}]" 2>&1 || true)
echo "  data get entity player Inventory[{Slot:0b}]: $REPLY" >&2
case "$REPLY" in
    *'naturesaura:effect_powder_data'*'naturesaura:plant_boost'*|*'naturesaura:plant_boost'*'naturesaura:effect_powder_data'*) ;;
    *) fail "the held powder does not carry the parsed plant_boost component: $REPLY" ;;
esac
case "$REPLY" in
    *"count: $POWDER_COUNT"*|*"count:$POWDER_COUNT"*) ;;
    *) fail "the held powder stack is not exactly $POWDER_COUNT: $REPLY" ;;
esac
echo "  held powder: effect_powder_data plant_boost, count $POWDER_COUNT (parsed)"
click "$PDX" "$PDY" "$PDZ"
ctl wait 10 >/dev/null
echo "  entities near the west cell after placement: $(ctl entities 12 naturesaura:effect_inhibitor 2>/dev/null | jq -c '[.entities[]? | select(.type == "naturesaura:effect_inhibitor")] | {count: length, rows: .}' 2>/dev/null || echo '(ctl entities unavailable)')"
INHIBITOR_REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=naturesaura:effect_inhibitor,x=$PDX,y=$PDY,z=$PDZ,distance=..8,limit=1,sort=nearest]" 2>&1 || true)
echo "  data get entity effect_inhibitor: $INHIBITOR_REPLY" >&2
# The west sapling takes the bloom's cell under the standing inhibitor; the
# east sapling takes its own bloom's cell with no powder over it.
ctl command "execute in minecraft:overworld run setblock $PDX $PDY $PDZ minecraft:oak_sapling" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run setblock $PDCX $PDY $PDZ minecraft:oak_sapling" >/dev/null
ctl wait 6 >/dev/null
expect "the powdered sapling was planted" "$(block_name "$PDX" "$PDY" "$PDZ")" "minecraft:oak_sapling"
expect "the east sapling was planted" "$(block_name "$PDCX" "$PDY" "$PDZ")" "minecraft:oak_sapling"
# Poll the east sapling's growth (plant boost there is uninhibited); the west
# sapling must stay a sapling through every poll.
powder_polls=0
while [ "$(block_name "$PDCX" "$PDY" "$PDZ")" = "minecraft:oak_sapling" ] && [ "$powder_polls" -lt "$POWDER_MAX_POLLS" ]; do
    ctl wait 25 >/dev/null
    powder_polls=$((powder_polls + 1))
done
echo "  poll $powder_polls: east block $(block_name "$PDCX" "$PDY" "$PDZ"), west block $(block_name "$PDX" "$PDY" "$PDZ")"
expect "the east sapling grew into an oak log" "$(block_name "$PDCX" "$PDY" "$PDZ")" "minecraft:oak_log"
spot "$PDCX" "$PDY" "$PDZ"
[ "$SPOT" -lt 600000 ] && [ $((600000 - SPOT)) -gt 0 ] && [ $(((600000 - SPOT) % PLANT_BOOST_COST)) -eq 0 ] \
    || fail "the east spot drain $((600000 - SPOT)) is not a positive multiple of the $PLANT_BOOST_COST jar cost (spot $SPOT)"
east_spot_after=$SPOT
ctl wait 45 >/dev/null
if [ "$SELFTEST" = effect-powder ]; then
    expect "the powdered sapling (selftest: must fail)" "$(block_name "$PDX" "$PDY" "$PDZ")" "minecraft:oak_log"
else
    expect "the powdered sapling stayed a sapling" "$(block_name "$PDX" "$PDY" "$PDZ")" "minecraft:oak_sapling"
fi
spot "$PDX" "$PDY" "$PDZ"
if [ "$SELFTEST" = effect-powder ]; then
    expect "the powdered spot (selftest: must fail)" "$SPOT" 596500
else
    expect "the powdered spot kept exactly 600000" "$SPOT" 600000
fi
echo "  west spot $SPOT, west sapling $(block_name "$PDX" "$PDY" "$PDZ"), east spot $east_spot_after, east block $(block_name "$PDCX" "$PDY" "$PDZ"): the plant_boost powder inhibited the west sapling through charged passes (no 3,500 drain) while the east sapling grew on its equal spot"
# Retrieval by hitting the inhibitor is blocked at this pin: the local
# player's client targeting never includes general entity rows (its
# crosshair lists cover mobs, objects, projectiles and the dragon only,
# and the agent attack command resolves mobs only), and the guest attack
# path reports an empty kind for them. The attempts below are the in-game
# evidence for blocked(no-player-attack-targeting-for-general-entities):
# a swing at the carrier changes nothing — the sapling stays inhibited
# and no powder stack drops. The mod's attack_entity retrieval (drop the
# exact stack, remove the carrier) is implemented for the day the pin
# targets general rows.
ctl command "execute in minecraft:overworld run tp @s $((PDX - 2)).5 $PDY $PDZ.5" >/dev/null
ctl wait 6 >/dev/null
# The swing's target is a sacrificial stone block above the inhibitor's box:
# in creative a left click that misses every entity breaks the block under
# the crosshair, and the stone's disappearance is the swing-occurred
# evidence (aiming past the cell would break the sapling instead).
ctl command "execute in minecraft:overworld run setblock $PDX $((PDY + 3)) $PDZ minecraft:stone" >/dev/null
ctl wait 6 >/dev/null
ctl look-at-block "$PDX" $((PDY + 3)) "$PDZ" >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
echo "  ctl attack (crosshair on the sacrificial stone): $(ctl attack 2>&1 | head -c 200)"
ctl wait 10 >/dev/null
expect "the sacrificial stone broke under the swing" "$(block_name "$PDX" $((PDY + 3)) "$PDZ")" "minecraft:air"
REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:item,x=$PDX,y=$PDY,z=$PDZ,distance=..6,limit=1,sort=nearest] Item" 2>&1 || true)
echo "  data get entity item Item after the swing: $REPLY" >&2
case "$REPLY" in
    *'naturesaura:effect_powder'*) fail "a swing retrieved a powder at this pin (the retrieval block moved; update notes.md): $REPLY" ;;
esac
ctl wait 45 >/dev/null
expect "the powdered sapling after the swing (retrieval blocked at this pin)" "$(block_name "$PDX" "$PDY" "$PDZ")" "minecraft:oak_sapling"
spot "$PDX" "$PDY" "$PDZ"
expect "the powdered spot after the swing (retrieval blocked at this pin)" "$SPOT" 600000
echo "  retrieval blocked(no-player-attack-targeting-for-general-entities): the swing dropped no stack and the sapling stayed inhibited at spot $SPOT"
ctl command "gamerule random_tick_speed 3" >/dev/null

echo "== Z: an aged egg under an active animal powder hatches a baby chicken for exactly 2,000 aura; without the powder it stays =="
# The egg is summoned with its Age in the NBT (probe: it loads and reads
# back as a short, `3008s`), at exactly half the 6000 lifespan the pin
# despawns at. The player stands 30 blocks west while it ages (a creative
# player picks an item entity up at its own cell instantly — probe), then
# 2 blocks west for the powder click. The bloom in the egg's cell is the
# powder's click target, as in phase Y; plant boost never charges the
# bloom (bone_meal refuses it, phases P/Y prove), and the player holds no
# aura cache, so cache-recharge cannot move the spot in the window.
egg_age_of() { # egg_age_of X — EGG_AGE holds the parsed item Age (empty when unfound)
    REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:item,x=$1,y=$ZY,z=$ZZ,distance=..8,limit=1,sort=nearest] Age" 2>&1 || true)
    echo "  data get entity item Age at $1: $REPLY" >&2
    EGG_AGE=$(sed -n 's/.*entity data: \(-\{0,1\}[0-9][0-9]*\).*/\1/p' <<<"$REPLY" | head -1)
}
egg_item_of() { # egg_item_of X — EGG_COUNT holds the parsed stack count (empty when unfound or not an egg)
    REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:item,x=$1,y=$ZY,z=$ZZ,distance=..64,limit=1,sort=nearest] Item" 2>&1 || true)
    echo "  data get entity item Item at $1: $REPLY" >&2
    EGG_COUNT=$(sed -n 's/.*count: \([0-9][0-9]*\).*/\1/p' <<<"$REPLY" | head -1)
    case "$REPLY" in *'minecraft:egg'*) ;; *) EGG_COUNT="" ;; esac
}
chicken_age_of() { # chicken_age_of — CHICKEN_AGE holds the parsed chicken Age (empty when unfound)
    REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:chicken,x=$ZX,y=$ZY,z=$ZZ,distance=..24,limit=1,sort=nearest] Age" 2>&1 || true)
    echo "  data get entity chicken Age: $REPLY" >&2
    CHICKEN_AGE=$(sed -n 's/.*entity data: \(-\{0,1\}[0-9][0-9]*\).*/\1/p' <<<"$REPLY" | head -1)
}
ctl command "execute in minecraft:overworld run tp @s $((ZX - 30)).5 $ZY $ZZ.5" >/dev/null
ctl wait 40
# Floors laid while standing at each cell (the phase-U shape): the single
# wide fill from ZX can miss the ZX column hosted-side, and the summoned
# egg then falls to the terrain (~135 blocks below the selector, measured
# unfound after the boundary on hosted attempts 10-13).
ctl command "execute in minecraft:overworld run fill $((ZX - 10)) $((ZY - 1)) $((ZZ - 10)) $((ZX + 10)) $((ZY - 1)) $((ZZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((ZX - 10)) $ZY $((ZZ - 10)) $((ZX + 10)) $((ZY + 12)) $((ZZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
expect "the egg floor cell under the source" "$(block_name "$ZX" $((ZY - 1)) "$ZZ")" "minecraft:dirt"
ctl command "execute in minecraft:overworld run tp @s $((ZCX - 2)).5 $ZY $ZZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((ZCX - 10)) $((ZY - 1)) $((ZZ - 10)) $((ZCX + 10)) $((ZY - 1)) $((ZZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((ZCX - 10)) $ZY $((ZZ - 10)) $((ZCX + 10)) $((ZY + 12)) $((ZZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
expect "the egg floor cell under the control" "$(block_name "$ZCX" $((ZY - 1)) "$ZZ")" "minecraft:dirt"
ctl command "execute in minecraft:overworld run tp @s $((ZX - 2)).5 $ZY $ZZ.5" >/dev/null
ctl wait 20
ctl command "clear @s" >/dev/null
for i in 1 2 3 4; do
    ctl command "execute in minecraft:overworld run setblock $ZX $ZY $ZZ minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:overworld run setblock $ZX $ZY $ZZ naturesaura:aura_bloom" >/dev/null
    ctl wait 30 >/dev/null
    spot "$ZX" "$ZY" "$ZZ"
    expect "the animal spot after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
done
aura "$ZX" "$ZY" "$ZZ" 30
expect "the tuned animal radius-30 area" "$AREA" "$ANIMAL_AREA30"
expect "the tuned animal radius-30 spot count" "$COUNT" 1
spot "$ZCX" "$ZY" "$ZZ"
expect "the animal control cell's spot" "$SPOT" 0
ctl command "execute in minecraft:overworld run summon minecraft:item $ZX.5 $((ZY + 1)).5 $ZZ.5 {Item:{id:\"minecraft:egg\",count:2},Age:$ANIMAL_EGG_AGE}" >/dev/null
ctl command "execute in minecraft:overworld run summon minecraft:item $ZCX.5 $((ZY + 1)).5 $ZZ.5 {Item:{id:\"minecraft:egg\",count:1},Age:$ANIMAL_EGG_AGE}" >/dev/null
ctl wait 10 >/dev/null
egg_age_of "$ZX"
[ -n "$EGG_AGE" ] && [ "$EGG_AGE" -ge "$ANIMAL_EGG_AGE" ] \
    || fail "the summoned egg's parsed Age is '${EGG_AGE:-unfound}', expected >= $ANIMAL_EGG_AGE: $REPLY"
echo "  summoned egg Age $EGG_AGE (>= $ANIMAL_EGG_AGE, half the 6000 lifespan the pin despawns at)"
egg_item_of "$ZX"
expect "the summoned egg stack count" "${EGG_COUNT:-unfound}" 2
egg_item_of "$ZCX"
expect "the control egg stack count" "${EGG_COUNT:-unfound}" 1
# The no-powder differential: one full 200-tick boundary passes over the
# aged egg with no powder standing. It must stay exactly as summoned.
ctl wait 210 >/dev/null
egg_item_of "$ZX"
if [ -z "$EGG_COUNT" ]; then
    # One re-read after a short settle: the hosted attempt 10 read lost the
    # item entity entirely at this point (`No entity was found`).
    ctl wait 5 >/dev/null
    egg_item_of "$ZX"
fi
expect "the egg stack after a powder-free 200-tick boundary" "${EGG_COUNT:-unfound}" 2
chicken_age_of
[ -z "$CHICKEN_AGE" ] || fail "a chicken hatched without the powder (Age $CHICKEN_AGE): $REPLY"
echo "  no chicken without the powder (parsed)"
spot "$ZX" "$ZY" "$ZZ"
expect "the rich spot after the powder-free boundary" "$SPOT" "$ANIMAL_SPOT"
# Place the animal powder on the bloom in the egg's cell (count 30 = its
# range, phase-Y placement shape).
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with naturesaura:effect_powder[naturesaura:effect_powder_data={effect:'naturesaura:animal'}] $POWDER_COUNT" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:player,x=$ZX,y=$ZY,z=$ZZ,distance=..200,limit=1,sort=nearest] Inventory[{Slot:0b}]" 2>&1 || true)
echo "  data get entity player Inventory[{Slot:0b}]: $REPLY" >&2
case "$REPLY" in
    *'naturesaura:effect_powder_data'*'naturesaura:animal'*|*'naturesaura:animal'*'naturesaura:effect_powder_data'*) ;;
    *) fail "the held powder does not carry the parsed animal component: $REPLY" ;;
esac
case "$REPLY" in
    *"count: $POWDER_COUNT"*|*"count:$POWDER_COUNT"*) ;;
    *) fail "the held animal powder stack is not exactly $POWDER_COUNT: $REPLY" ;;
esac
echo "  held powder: effect_powder_data animal, count $POWDER_COUNT (parsed)"
click "$ZX" "$ZY" "$ZZ"
ctl wait 4 >/dev/null
# Tight poll for the hatch: passes fall every 200 ticks and the poll cycle
# is a few ticks, so the first read inside the band [-24000, -23900] is the
# just-hatched chicken (spawned at exactly -24000; ageing is +1/tick and
# no readback can precede the spawn tick's own ageing — probe).
animal_polls=0
CHICKEN_AGE=""
while [ -z "$CHICKEN_AGE" ] && [ "$animal_polls" -lt "$ANIMAL_MAX_POLLS" ]; do
    chicken_age_of
    [ -n "$CHICKEN_AGE" ] && break
    ctl wait 1 >/dev/null
    animal_polls=$((animal_polls + 1))
done
echo "  poll $animal_polls: chicken Age ${CHICKEN_AGE:-unfound}"
BABIES=0
for _ in $(seq 1 20); do
    BABIES=$(ctl entities 60 minecraft:chicken 2>/dev/null | jq '[.entities[]? | select(.type == "minecraft:chicken" and .baby == true)] | length' 2>/dev/null || echo 0)
    [ "$BABIES" -ge 1 ] && break
    ctl wait 2 >/dev/null
done
echo "  ctl entities baby chickens near the player: $BABIES"
# Capture the egg counts and take the remaining egg out BEFORE the spot/aura
# chat reads: under load those round-trips can span a 200-tick boundary and
# the still-active powder hatches the second egg mid-read (measured: area
# 1596000 against 1598000 on the final CONTROL attempt 1). Values unchanged.
egg_item_of "$ZX"
east_egg_count=$EGG_COUNT
egg_item_of "$ZCX"
east_control_count=$EGG_COUNT
ctl command "execute in minecraft:overworld run kill @e[type=minecraft:item,x=$ZX,y=$ZY,z=$ZZ,distance=..8]" >/dev/null
spot "$ZX" "$ZY" "$ZZ"
aura "$ZX" "$ZY" "$ZZ" 30
if [ "$SELFTEST" = effect-animal ]; then
    expect "the hatched chicken age (selftest: must fail)" "${CHICKEN_AGE:-unfound}" 0
else
    [ -n "$CHICKEN_AGE" ] && [ "$CHICKEN_AGE" -ge -24000 ] && [ "$CHICKEN_AGE" -le -23900 ] \
        || fail "the hatched chicken's first parsed Age is '${CHICKEN_AGE:-unfound}', expected the just-hatched band [-24000, -23900] (spawned at exactly -24000)"
    [ "$BABIES" -ge 1 ] || fail "ctl entities found no baby chicken near the hatch (baby count $BABIES)"
    expect "the rich spot after the hatch" "$SPOT" "$ANIMAL_SPOT_AFTER"
    expect "the radius-30 area after the hatch" "$AREA" "$ANIMAL_AREA30_AFTER"
    expect "the radius-30 spot count after the hatch" "$COUNT" 1
    expect "the egg stack after the hatch (exactly one consumed)" "${east_egg_count:-unfound}" 1
    expect "the control egg stack after the hatch" "${east_control_count:-unfound}" 1
fi
# Stability (the remaining egg was taken out before the reads above): the
# spot keeps exactly the one 2,000 drain.
ctl wait 45 >/dev/null
spot "$ZX" "$ZY" "$ZZ"
expect "the rich spot after the hatch and the egg's removal" "$SPOT" "$ANIMAL_SPOT_AFTER"
echo "  chicken Age ${CHICKEN_AGE:-unfound} (spawned at exactly -24000, baby:true in ctl entities), egg 2 -> 1, spot $ANIMAL_SPOT -> $ANIMAL_SPOT_AFTER, radius-30 area $ANIMAL_AREA30 -> $ANIMAL_AREA30_AFTER, control egg east kept its 1 at spot 0: the aged egg hatched under the active animal powder for exactly $ANIMAL_HATCH_COST drained from the fullest spot in radius 35, and stayed unhatched through a powder-free boundary before it"

echo "== AA: stone under an active ore_spawn powder at radius-30 area 2,200,000 becomes a weighted c:ores member for exactly its family's drain; powder-free and spot-0 stones stay stone =="
# The tune: main spot 600,000 (four blooms in ORX's cell) + a 300,000
# partner spot (two blooms) 28 blocks each side. Each bloom fills the
# emptiest spot in radius 35, which is its own cell's spot while that
# cell is below its neighbours' — the partner cells start at 0 against
# the main 600,000, so they take their own 150,000s. Radius-30 area at
# the main spot is then exactly 2,200,000 with count 3 (amount 3,
# dist 14); radius-25 deviation is 600,000 (spread refuses); each
# partner's radius-30 area is 1,900,000 (its own pass refuses); balance
# finds no debt within radius 80 (the animal spot is 200 west).
ore_block_of() { # ore_block_of X — ORE_BLOCK holds the parsed block id at (X, ORY, ORZ)
    ORE_BLOCK=$(block_name "$1" "$ORY" "$ORZ")
    echo "  block at $1,$ORY,$ORZ: $ORE_BLOCK" >&2
}
ctl command "execute in minecraft:overworld run tp @s $((ORWX - 30)).5 $ORY $ORZ.5" >/dev/null
ctl wait 40
# Floors laid while standing at each cell (the phase-U shape): the single
# wide fill can miss columns hosted-side (attempt 26: the click stand point
# had no floor and the player fell to the terrain).
ctl command "execute in minecraft:overworld run tp @s $((ORX - 2)).5 $ORY $ORZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((ORX - 10)) $((ORY - 1)) $((ORZ - 10)) $((ORX + 10)) $((ORY - 1)) $((ORZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((ORX - 10)) $ORY $((ORZ - 10)) $((ORX + 10)) $((ORY + 12)) $((ORZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run tp @s $((ORCX - 2)).5 $ORY $ORZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((ORCX - 10)) $((ORY - 1)) $((ORZ - 10)) $((ORCX + 10)) $((ORY - 1)) $((ORZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((ORCX - 10)) $ORY $((ORZ - 10)) $((ORCX + 10)) $((ORY + 12)) $((ORZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run tp @s $((ORWX - 30)).5 $ORY $ORZ.5" >/dev/null
ctl wait 20
ctl command "clear @s" >/dev/null
for i in 1 2 3 4; do
    ctl command "execute in minecraft:overworld run setblock $ORX $ORY $ORZ minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:overworld run setblock $ORX $ORY $ORZ naturesaura:aura_bloom" >/dev/null
    ctl wait 30 >/dev/null
    spot "$ORX" "$ORY" "$ORZ"
    expect "the ore main spot after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
done
for side in "$ORWX" "$OREX"; do
    for i in 1 2; do
        ctl command "execute in minecraft:overworld run setblock $side $ORY $ORZ minecraft:air" >/dev/null
        ctl wait 6 >/dev/null
        ctl command "execute in minecraft:overworld run setblock $side $ORY $ORZ naturesaura:aura_bloom" >/dev/null
        ctl wait 30 >/dev/null
        spot "$side" "$ORY" "$ORZ"
        expect "the ore partner spot at $side after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
    done
done
aura "$ORX" "$ORY" "$ORZ" 30
expect "the tuned ore radius-30 area" "$AREA" "$ORE_AREA30"
expect "the tuned ore radius-30 spot count" "$COUNT" 3
spot "$ORCX" "$ORY" "$ORZ"
expect "the ore control cell's spot" "$SPOT" 0
# The targets: stone in the main spot's own cell (the spot persists in
# the chunk store) and in the control cell; the partner blooms stay.
ctl command "execute in minecraft:overworld run setblock $ORX $ORY $ORZ minecraft:stone" >/dev/null
ctl wait 6 >/dev/null
ore_block_of "$ORX"
expect "the ore target block before any boundary" "$ORE_BLOCK" "minecraft:stone"
ctl command "execute in minecraft:overworld run tp @s $((ORCX - 2)).5 $ORY $ORZ.5" >/dev/null
ctl wait 20
# Placed here, in its loaded chunk (hosted attempt 14: the from-afar
# setblock never landed and the control read air).
ctl command "execute in minecraft:overworld run setblock $ORCX $ORY $ORZ minecraft:stone" >/dev/null
ctl wait 6 >/dev/null
ore_block_of "$ORCX"
expect "the ore control block before any boundary" "$ORE_BLOCK" "minecraft:stone"
ctl command "execute in minecraft:overworld run tp @s $((ORWX - 30)).5 $ORY $ORZ.5" >/dev/null
ctl wait 20
# The powder-free differential: one full 40-tick boundary (with its
# effect-second driver) passes at the tuned area with no powder
# standing. The stone must stay stone and the spot untouched.
ctl wait 60 >/dev/null
ore_block_of "$ORX"
expect "the ore target block after a powder-free boundary" "$ORE_BLOCK" "minecraft:stone"
ctl command "execute in minecraft:overworld run tp @s $((ORCX - 2)).5 $ORY $ORZ.5" >/dev/null
ctl wait 20
ore_block_of "$ORCX"
expect "the ore control block after a powder-free boundary" "$ORE_BLOCK" "minecraft:stone"
ctl command "execute in minecraft:overworld run tp @s $((ORWX - 30)).5 $ORY $ORZ.5" >/dev/null
ctl wait 20
spot "$ORX" "$ORY" "$ORZ"
expect "the ore main spot after the powder-free boundary" "$SPOT" "$ORE_MAIN_SPOT"
# Place the ore_spawn powder on the stone in the main spot's cell
# (count 30 = its range, the phase-Y/Z placement shape).
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with naturesaura:effect_powder[naturesaura:effect_powder_data={effect:'naturesaura:ore_spawn'}] $POWDER_COUNT" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:player,x=$ORX,y=$ORY,z=$ORZ,distance=..200,limit=1,sort=nearest] Inventory[{Slot:0b}]" 2>&1 || true)
echo "  data get entity player Inventory[{Slot:0b}]: $REPLY" >&2
case "$REPLY" in
    *'naturesaura:effect_powder_data'*'naturesaura:ore_spawn'*|*'naturesaura:ore_spawn'*'naturesaura:effect_powder_data'*) ;;
    *) fail "the held powder does not carry the parsed ore_spawn component: $REPLY" ;;
esac
case "$REPLY" in
    *"count: $POWDER_COUNT"*|*"count:$POWDER_COUNT"*) ;;
    *) fail "the held ore_spawn powder stack is not exactly $POWDER_COUNT: $REPLY" ;;
esac
echo "  held powder: effect_powder_data ore_spawn, count $POWDER_COUNT (parsed)"
click "$ORX" "$ORY" "$ORZ"
ctl wait 4 >/dev/null
# Poll the target block: the pass is due every 40 ticks and the poll
# cycle is a few ticks, so the conversion lands inside one boundary.
ore_polls=0
ORE_BLOCK="minecraft:stone"
while [ "$ORE_BLOCK" = "minecraft:stone" ] && [ "$ore_polls" -lt "$ORE_MAX_POLLS" ]; do
    ore_block_of "$ORX"
    [ "$ORE_BLOCK" != "minecraft:stone" ] && [ -n "$ORE_BLOCK" ] && break
    ctl wait 3 >/dev/null
    ore_polls=$((ore_polls + 1))
done
echo "  poll $ore_polls: block at the ore spot is ${ORE_BLOCK:-unfound}"
ctl wait 6 >/dev/null
ore_block_of "$ORX"
ore_spawned_block=$ORE_BLOCK
ctl command "execute in minecraft:overworld run tp @s $((ORCX - 2)).5 $ORY $ORZ.5" >/dev/null
ctl wait 20
ore_block_of "$ORCX"
ore_control_block=$ORE_BLOCK
ctl command "execute in minecraft:overworld run tp @s $((ORWX - 30)).5 $ORY $ORZ.5" >/dev/null
ctl wait 20
spot "$ORX" "$ORY" "$ORZ"
ore_main_spot_after=$SPOT
aura "$ORX" "$ORY" "$ORZ" 30
ore_area_after=$AREA
ore_count_after=$COUNT
# The oracle: the carried c:ores tag files in the package tree. The
# spawned block must be the FIRST member of exactly its family's tag
# file (upstream places the first usable holder), and the family's
# weight (ModRecipes.java's table, stated here) prices the drain:
# (20000 - 2*weight) * 2.
ORE_TAG_FILE=""
ORE_DRAIN=0
for candidate in "$PORT"/data/c/tags/block/ores/*.json; do
    case "$(basename "$candidate")" in
        coal.json) ORE_FAMILY_WEIGHT=5000 ;;
        iron.json) ORE_FAMILY_WEIGHT=3000 ;;
        copper.json) ORE_FAMILY_WEIGHT=2000 ;;
        gold.json) ORE_FAMILY_WEIGHT=500 ;;
        lapis.json) ORE_FAMILY_WEIGHT=250 ;;
        redstone.json) ORE_FAMILY_WEIGHT=200 ;;
        diamond.json) ORE_FAMILY_WEIGHT=50 ;;
        emerald.json) ORE_FAMILY_WEIGHT=30 ;;
        *) ORE_FAMILY_WEIGHT=0 ;;
    esac
    ORE_FIRST=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["values"][0])' "$candidate" 2>/dev/null || true)
    if [ "$ORE_FIRST" = "$ore_spawned_block" ]; then
        ORE_TAG_FILE=$candidate
        break
    fi
done
if [ "$SELFTEST" = effect-ore ]; then
    expect "the converted block (selftest: must fail)" "$ore_spawned_block" "minecraft:stone"
else
    [ -n "$ORE_TAG_FILE" ] \
        || fail "the spawned block '${ore_spawned_block:-unfound}' is the first member of no carried c:ores tag file under $PORT/data/c/tags/block/ores (the harness oracle)"
    ORE_DRAIN=$(( (20000 - 2 * ORE_FAMILY_WEIGHT) * 2 ))
    echo "  spawned $ore_spawned_block is the first member of $(basename "$ORE_TAG_FILE") (weight $ORE_FAMILY_WEIGHT, oracle: the carried tag files); drain $ORE_DRAIN"
    expect "the ore control block at spot 0 after the conversion" "$ore_control_block" "minecraft:stone"
    expect "the ore main spot after the conversion" "$ore_main_spot_after" $((ORE_MAIN_SPOT - ORE_DRAIN))
    expect "the radius-30 area after the conversion" "$ore_area_after" $((ORE_AREA30_AFTER_BASE - ORE_DRAIN))
    expect "the radius-30 spot count after the conversion" "$ore_count_after" 3
fi
# Stability: with the ore in place no later boundary can convert again
# (no stone remains within the scatter), so the spot keeps exactly the
# one family's drain.
ctl wait 45 >/dev/null
spot "$ORX" "$ORY" "$ORZ"
expect "the ore main spot after the conversion and a further boundary" "$SPOT" $((ORE_MAIN_SPOT - ORE_DRAIN))
echo "  spawned ${ore_spawned_block:-unfound} (first member of its carried c:ores tag, oracle above), main spot $ORE_MAIN_SPOT -> $ore_main_spot_after, radius-30 area $ORE_AREA30 -> $ore_area_after, control stone east kept minecraft:stone at spot 0: the stone under the active ore_spawn powder converted within one 40-tick boundary for exactly its family's drain, and stayed stone through the powder-free boundary before it"

echo "== AB: netherrack under an active ore_spawn powder at radius-30 area 2,200,000 in the Nether becomes a weighted nether c:ores member for exactly its family's drain; powder-free and spot-0 netherracks stay netherrack =="
# The AA tune replayed in the Nether (phase-Q harness shape): stand in
# the Nether so its chunks stay loaded, lay the netherrack floor, then
# tune with blooms on dirt supports in the three spot cells (the bloom
# template needs a dirt-like ground the netherrack floor is not), and
# put netherrack in the main and control cells at the spot's own height.
on_block_of() { # on_block_of X — ON_BLOCK holds the parsed block id at (X, ONY, ONZ)
    ON_BLOCK=$(block_name "$1" "$ONY" "$ONZ")
    echo "  block at $1,$ONY,$ONZ: $ON_BLOCK" >&2
}
ctl command "execute in minecraft:the_nether run tp @s $((ONWX - 30)).5 $ONY $ONZ.5" >/dev/null
ctl wait 40
on_loaded=false
for _ in $(seq 1 120); do
    ctl wait 5 >/dev/null
    if [ "$(ctl block "$ONX" $((ONY - 1)) "$ONZ" | jq -r '.loaded // false')" = true ]; then
        on_loaded=true
        break
    fi
done
[ "$on_loaded" = true ] || fail "the ore-nether chunk never loaded"
# The main patch's floor is dirt, not netherrack: the pass's scatter
# (dist 14, y halved) also lands on floor cells, and a netherrack floor
# is a second conversion target on the next boundary — measured red
# (`orenether-e2e-red2.log`: spot fell 16,000 for quartz's 8,000 drain,
# the spot cell converted on pass one and a floor cell on pass two).
# The control cell keeps a netherrack floor (its own block, 100 east).
ctl command "execute in minecraft:the_nether run fill $((ONWX - 10)) $((ONY - 1)) $((ONZ - 10)) $((ONEX + 10)) $((ONY - 1)) $((ONZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
# The air boxes are split and short: one wide fill over the whole patch
# is 40,677 blocks, over the 32,768 fill limit, so it refuses silently
# and natural netherrack stays in the way of the powder click's aim
# (measured red, `orenether-e2e-red1.log`). Main box and control box
# are cleared separately, the control after teleporting there so its
# chunk is loaded.
# The cleared volume must cover the pass's whole scatter box (dist 14
# on x/z, 7 on y around the spot): a shallower box leaves natural
# netherrack at y<119/y>123/z>50 as a second conversion target on the
# next boundary (measured red twice, `orenether-e2e-red2/red3.log`:
# spot fell by the spot cell's drain plus a second family's). Two
# fills keep each under the 32,768-block limit. Below the spot level
# the fill is dirt, not air: the player stands on it at the spot
# height (an air pit drops them out of the click's reach, measured
# red in `orenether-e2e-red4.log`), and dirt is no conversion target.
ctl command "execute in minecraft:the_nether run fill $((ONWX - 5)) $((ONY - 8)) $((ONZ - 16)) $((ONEX + 5)) $((ONY - 1)) $((ONZ + 16)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run fill $((ONWX - 5)) $ONY $((ONZ - 16)) $((ONEX + 5)) $((ONY + 8)) $((ONZ + 16)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run tp @s $ONCX.5 $ONY $ONZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:the_nether run fill $((ONCX - 10)) $((ONY - 1)) $((ONZ - 10)) $((ONCX + 10)) $((ONY - 1)) $((ONZ + 10)) minecraft:netherrack" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run fill $((ONCX - 10)) $ONY $((ONZ - 10)) $((ONCX + 10)) $((ONY + 3)) $((ONZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run kill @e[type=!player]" >/dev/null
ctl command "execute in minecraft:the_nether run tp @s $((ONWX - 30)).5 $ONY $ONZ.5" >/dev/null
ctl wait 20
for cell in "$ONX" "$ONWX" "$ONEX"; do
    ctl command "execute in minecraft:the_nether run setblock $cell $((ONY - 1)) $ONZ minecraft:dirt" >/dev/null
done
ctl wait 6 >/dev/null
ctl command "clear @s" >/dev/null
for i in 1 2 3 4; do
    ctl command "execute in minecraft:the_nether run setblock $ONX $ONY $ONZ minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_nether run setblock $ONX $ONY $ONZ naturesaura:aura_bloom" >/dev/null
    ctl wait 30 >/dev/null
    spot "$ONX" "$ONY" "$ONZ"
    expect "the ore-nether main spot after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
done
for side in "$ONWX" "$ONEX"; do
    for i in 1 2; do
        ctl command "execute in minecraft:the_nether run setblock $side $ONY $ONZ minecraft:air" >/dev/null
        ctl wait 6 >/dev/null
        ctl command "execute in minecraft:the_nether run setblock $side $ONY $ONZ naturesaura:aura_bloom" >/dev/null
        ctl wait 30 >/dev/null
        spot "$side" "$ONY" "$ONZ"
        expect "the ore-nether partner spot at $side after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
    done
done
aura "$ONX" "$ONY" "$ONZ" 30
expect "the tuned ore-nether radius-30 area" "$AREA" "$ON_AREA30"
expect "the tuned ore-nether radius-30 spot count" "$COUNT" 3
spot "$ONCX" "$ONY" "$ONZ"
expect "the ore-nether control cell's spot" "$SPOT" 0
# Inhibit nether-grass growth over the whole patch before any later read:
# at this rich tune the growth effect (registered 11th) also converts
# natural netherrack outside the cleared box and drains exactly 500 from
# the fullest spot within 25 of the goal - measured as an area read exactly
# 500 short in runs 49912068366 (2171500 vs 2172000) and 49943924197
# (2179500 vs 2180000). The powder carrier sits over the spot; a goal
# outside its 64 cube is more than 64 away, so the fullest spot its 500
# drain can reach is more than 39 away - outside the radius-30 read. The
# powder mechanism itself is proved deterministically in phase AD leg (c).
ctl command "execute in minecraft:the_nether run tp @s $((ONX - 2)).5 $ONY $ONZ.5" >/dev/null
ctl wait 6 >/dev/null
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with naturesaura:effect_powder[naturesaura:effect_powder_data={effect:'naturesaura:nether_grass'}] $ON_INHIBIT_COUNT" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
REPLY=$(ctl command "execute in minecraft:the_nether run data get entity @e[type=minecraft:player,x=$ONX,y=$ONY,z=$ONZ,distance=..200,limit=1,sort=nearest] Inventory[{Slot:0b}]" 2>&1 || true)
echo "  data get entity player Inventory[{Slot:0b}]: $REPLY" >&2
case "$REPLY" in
    *'naturesaura:effect_powder_data'*'naturesaura:nether_grass'*|*'naturesaura:nether_grass'*'naturesaura:effect_powder_data'*) ;;
    *) fail "the held powder does not carry the parsed nether_grass component: $REPLY" ;;
esac
case "$REPLY" in
    *"count: $ON_INHIBIT_COUNT"*|*"count:$ON_INHIBIT_COUNT"*) ;;
    *) fail "the held nether_grass powder stack is not exactly $ON_INHIBIT_COUNT: $REPLY" ;;
esac
echo "  held powder: effect_powder_data nether_grass, count $ON_INHIBIT_COUNT (parsed)"
ctl look-at-block "$ONX" "$ONY" "$ONZ" >/dev/null
ctl wait 3 >/dev/null
ctl interact "$ONX" "$ONY" "$ONZ" >/dev/null || fail "ctl interact at $ONX,$ONY,$ONZ (nether_grass powder) failed"
ctl wait 6 >/dev/null
# The target is covered (stone above) through its before/powder-free
# reads: since 0.2.25 the nether-grass growth effect (registered 11th,
# after ore spawn) converts an open-topped netherrack at this rich
# spot on the first 40-tick boundary — upstream-faithful, and measured
# red (`nethergrow-e2e-attempt1.log`: the target read
# naturesaura:nether_grass before any boundary). Ore spawn has no
# sturdy rule, so the covered target still converts under its powder;
# the stone is removed only after the powder click below, when the
# next boundary's ore pass (10th) runs before the growth pass (11th).
ctl command "execute in minecraft:the_nether run setblock $ONX $((ONY + 1)) $ONZ minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_nether run setblock $ONX $ONY $ONZ minecraft:netherrack" >/dev/null
ctl command "execute in minecraft:the_nether run tp @s $((ONCX - 2)).5 $ONY $ONZ.5" >/dev/null
ctl wait 20
ctl command "execute in minecraft:the_nether run setblock $ONCX $ONY $ONZ minecraft:netherrack" >/dev/null
ctl wait 6 >/dev/null
on_block_of "$ONCX"
expect "the ore-nether control block before any boundary" "$ON_BLOCK" "minecraft:netherrack"
ctl command "execute in minecraft:the_nether run tp @s $((ONWX - 30)).5 $ONY $ONZ.5" >/dev/null
ctl wait 20
on_block_of "$ONX"
expect "the ore-nether target block before any boundary" "$ON_BLOCK" "minecraft:netherrack"
ctl wait 60 >/dev/null
on_block_of "$ONX"
expect "the ore-nether target block after a powder-free boundary" "$ON_BLOCK" "minecraft:netherrack"
ctl command "execute in minecraft:the_nether run tp @s $((ONCX - 2)).5 $ONY $ONZ.5" >/dev/null
ctl wait 20
on_block_of "$ONCX"
expect "the ore-nether control block after a powder-free boundary" "$ON_BLOCK" "minecraft:netherrack"
ctl command "execute in minecraft:the_nether run tp @s $((ONWX - 30)).5 $ONY $ONZ.5" >/dev/null
ctl wait 20
spot "$ONX" "$ONY" "$ONZ"
expect "the ore-nether main spot after the powder-free boundary" "$SPOT" "$ON_MAIN_SPOT"
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with naturesaura:effect_powder[naturesaura:effect_powder_data={effect:'naturesaura:ore_spawn'}] $POWDER_COUNT" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
REPLY=$(ctl command "execute in minecraft:the_nether run data get entity @e[type=minecraft:player,x=$ONX,y=$ONY,z=$ONZ,distance=..200,limit=1,sort=nearest] Inventory[{Slot:0b}]" 2>&1 || true)
echo "  data get entity player Inventory[{Slot:0b}]: $REPLY" >&2
case "$REPLY" in
    *'naturesaura:effect_powder_data'*'naturesaura:ore_spawn'*|*'naturesaura:ore_spawn'*'naturesaura:effect_powder_data'*) ;;
    *) fail "the held powder does not carry the parsed ore_spawn component: $REPLY" ;;
esac
case "$REPLY" in
    *"count: $POWDER_COUNT"*|*"count:$POWDER_COUNT"*) ;;
    *) fail "the held ore_spawn powder stack is not exactly $POWDER_COUNT: $REPLY" ;;
esac
echo "  held powder: effect_powder_data ore_spawn, count $POWDER_COUNT (parsed)"
# The click helper aims from the Overworld; this leg stands in the Nether,
# so the placement click is spelled out in-dimension (phase-Q shape).
# The earlier nether_grass inhibitor carrier still sits at this cell from
# the powder-free boundary; on 26.4.1 an interact aimed at the cell can
# hit that standing carrier instead of the block, leaving no ore_spawn
# powder active (measured red on runs 51609915178 and 51668870582: two
# nether_grass carriers were placed by the earlier click on 26.4.1). Remove
# every carrier near the target now: the stone cover above the target is
# still in place, so nether-grass growth cannot convert the cell before
# the ore pass runs. Detach the camera and check that the ore_spawn
# carrier actually landed before uncovering.
ctl command "execute in minecraft:the_nether run kill @e[type=naturesaura:effect_inhibitor,x=$ONX,y=$ONY,z=$ONZ,distance=..8]" >/dev/null
ctl camera off >/dev/null 2>&1 || true
ctl command "execute in minecraft:the_nether run tp @s $((ONX + 1)).5 $ONY $ONZ.5" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run setblock $((ONX + 3)) $ONY $ONZ minecraft:netherrack" >/dev/null
ctl wait 6 >/dev/null
ctl look-at-block $((ONX + 3)) "$ONY" "$ONZ" >/dev/null
ctl wait 3 >/dev/null
ctl interact $((ONX + 3)) "$ONY" "$ONZ" >/dev/null || fail "ctl interact at $((ONX + 3)),$ONY,$ONZ failed"
ctl wait 6 >/dev/null
ON_POWDER=$(ctl command "execute in minecraft:the_nether run data get entity @e[type=naturesaura:effect_inhibitor,x=$((ONX + 3)),y=$ONY,z=$ONZ,distance=..2,limit=1,sort=nearest]" 2>&1 || true)
echo "  ore-nether powder carrier: $ON_POWDER" >&2
case "$ON_POWDER" in
    *'naturesaura:ore_spawn'*) ;;
    *) fail "the ore_spawn powder carrier was not placed beside the ore-nether spot: $ON_POWDER" ;;
esac
# Uncover only now: the ore_spawn powder is active at the target, so
# the next boundary's ore pass converts it before the growth pass.
ctl command "execute in minecraft:the_nether run setblock $ONX $((ONY + 1)) $ONZ minecraft:air" >/dev/null
on_polls=0
ON_BLOCK="minecraft:netherrack"
while [ "$ON_BLOCK" = "minecraft:netherrack" ] && [ "$on_polls" -lt "$ON_MAX_POLLS" ]; do
    on_block_of "$ONX"
    [ "$ON_BLOCK" != "minecraft:netherrack" ] && [ -n "$ON_BLOCK" ] && break
    ctl wait 3 >/dev/null
    on_polls=$((on_polls + 1))
done
echo "  poll $on_polls: block at the ore-nether spot is ${ON_BLOCK:-unfound}"
ctl wait 6 >/dev/null
on_block_of "$ONX"
on_spawned_block=$ON_BLOCK
ctl command "execute in minecraft:the_nether run tp @s $((ONCX - 2)).5 $ONY $ONZ.5" >/dev/null
ctl wait 20
on_block_of "$ONCX"
on_control_block=$ON_BLOCK
ctl command "execute in minecraft:the_nether run tp @s $((ONWX - 30)).5 $ONY $ONZ.5" >/dev/null
ctl wait 20
spot "$ONX" "$ONY" "$ONZ"
on_main_spot_after=$SPOT
aura "$ONX" "$ONY" "$ONZ" 30
on_area_after=$AREA
on_count_after=$COUNT
# The oracle: the carried nether c:ores tag files (ores/nether/* plus
# ores/quartz). The spawned block must be the FIRST (only) member of
# its family's tag file, and the family's ModRecipes weight prices the
# drain (20000 - 2*weight) * 2.
ON_TAG_FILE=""
ON_DRAIN=0
ON_FAMILY_WEIGHT=0
for candidate in "$PORT"/data/c/tags/block/ores/nether/*.json "$PORT"/data/c/tags/block/ores/quartz.json; do
    case "$candidate" in
        *"/nether/coal.json") ON_FAMILY_WEIGHT=5000 ;;
        *"/nether/iron.json") ON_FAMILY_WEIGHT=3000 ;;
        *"/nether/gold.json") ON_FAMILY_WEIGHT=500 ;;
        *"/nether/diamond.json") ON_FAMILY_WEIGHT=50 ;;
        *"/nether/lapis.json") ON_FAMILY_WEIGHT=250 ;;
        *"/nether/redstone.json") ON_FAMILY_WEIGHT=200 ;;
        *"/nether/emerald.json") ON_FAMILY_WEIGHT=30 ;;
        *"/nether/copper.json") ON_FAMILY_WEIGHT=2000 ;;
        *"/ores/quartz.json") ON_FAMILY_WEIGHT=8000 ;;
        *) ON_FAMILY_WEIGHT=0 ;;
    esac
    ON_FIRST=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["values"][0])' "$candidate" 2>/dev/null || true)
    if [ "$ON_FIRST" = "$on_spawned_block" ]; then
        ON_TAG_FILE=$candidate
        break
    fi
done
if [ "$SELFTEST" = effect-ore-nether ]; then
    expect "the converted nether block (selftest: must fail)" "$on_spawned_block" "minecraft:netherrack"
else
    [ -n "$ON_TAG_FILE" ] \
        || fail "the spawned block '${on_spawned_block:-unfound}' is the first member of no carried nether c:ores tag file under $PORT/data/c/tags/block/ores/nether or ores/quartz.json (the harness oracle)"
    ON_DRAIN=$(( (20000 - 2 * ON_FAMILY_WEIGHT) * 2 ))
    echo "  spawned $on_spawned_block is the first member of ${ON_TAG_FILE##*/} (weight $ON_FAMILY_WEIGHT, oracle: the carried nether tag files); drain $ON_DRAIN"
    expect "the ore-nether control block at spot 0 after the conversion" "$on_control_block" "minecraft:netherrack"
    expect "the ore-nether main spot after the conversion" "$on_main_spot_after" $((ON_MAIN_SPOT - ON_DRAIN))
    expect "the ore-nether radius-30 area after the conversion" "$on_area_after" $((ON_AREA30 - ON_DRAIN))
    expect "the ore-nether radius-30 spot count after the conversion" "$on_count_after" 3
fi
ctl wait 45 >/dev/null
spot "$ONX" "$ONY" "$ONZ"
expect "the ore-nether main spot after the conversion and a further boundary" "$SPOT" $((ON_MAIN_SPOT - ON_DRAIN))
echo "  spawned ${on_spawned_block:-unfound} (first member of its carried nether c:ores tag, oracle above), main spot $ON_MAIN_SPOT -> $on_main_spot_after, radius-30 area $ON_AREA30 -> $on_area_after, control netherrack east kept minecraft:netherrack at spot 0: the netherrack under the active ore_spawn powder converted within one 40-tick boundary for exactly its family's drain, and stayed netherrack through the powder-free boundary before it"

echo "== AC: grass death turns the mod's nether grass into netherrack at a drained Nether spot within one effect second; the spot-0 control stays nether grass =="
# The phase-Q harness shape in the Nether: stand there so the chunks stay
# loaded, lay the floor, then put nether grass on the spot cell, on the
# off-spot grass-die target cell (NGAX, NGAY, NGAZ — target #2 of the
# port's deterministic scatter, and not a nether-decay target), and on
# the undrained control 100 blocks east. Grass-die is registered first
# and nether decay twelfth, so in the same effect second the spot cell
# chains nether grass -> netherrack -> soul soil under the port's
# spot-first deterministic targets (upstream's gaussian scatter makes
# that same-cell chain a random rarity there): the spot cell is polled
# to its terminal soul sand as chain evidence, while the off-spot cell —
# converted by grass-die alone — reads the artefact's exact outcome,
# minecraft:netherrack, and stays there.
ctl command "execute in minecraft:the_nether run tp @s $((NGX - 30)).5 $NGY $NGZ.5" >/dev/null
ctl wait 40
ng_loaded=false
for _ in $(seq 1 120); do
    ctl wait 5 >/dev/null
    if [ "$(ctl block "$NGX" $((NGY - 1)) "$NGZ" | jq -r '.loaded // false')" = true ]; then
        ng_loaded=true
        break
    fi
done
[ "$ng_loaded" = true ] || fail "the nether-grass chunk never loaded"
ctl command "execute in minecraft:the_nether run fill $((NGX - 10)) $((NGY - 1)) $((NGZ - 10)) $((NGCX + 10)) $((NGY - 1)) $((NGZ + 10)) minecraft:netherrack" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run fill $((NGX - 10)) $NGY $((NGZ - 10)) $((NGCX + 10)) $((NGY + 3)) $((NGZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run kill @e[type=!player]" >/dev/null
ctl command "execute in minecraft:the_nether run tp @s $NGCX.5 $NGY $NGZ.5" >/dev/null
ctl wait 20
ctl command "execute in minecraft:the_nether run setblock $NGCX $NGY $NGZ naturesaura:nether_grass" >/dev/null
ctl command "execute in minecraft:the_nether run tp @s $NGX.5 $NGY $NGZ.5" >/dev/null
ctl wait 20
ctl command "execute in minecraft:the_nether run setblock $NGX $NGY $NGZ naturesaura:nether_grass" >/dev/null
ctl command "execute in minecraft:the_nether run setblock $NGAX $NGAY $NGAZ naturesaura:nether_grass" >/dev/null
ctl wait 6 >/dev/null
expect "the drained nether-grass patch was nether grass" "$(block_name "$NGAX" "$NGAY" "$NGAZ")" "naturesaura:nether_grass"
expect "the spot-cell nether grass was nether grass" "$(block_name "$NGX" "$NGY" "$NGZ")" "naturesaura:nether_grass"
ctl command "execute in minecraft:the_nether run tp @s $NGCX.5 $NGY $NGZ.5" >/dev/null
ctl wait 20
expect "the control nether grass was nether grass" "$(block_name "$NGCX" "$NGY" "$NGZ")" "naturesaura:nether_grass"
ctl command "execute in minecraft:the_nether run tp @s $NGX.5 $NGY $NGZ.5" >/dev/null
ctl wait 20
spot "$NGX" "$NGY" "$NGZ"
expect "the nether-grass patch's spot before draining" "$SPOT" 0
say "naturesaura drain $NGX $NGY $NGZ 2500000"
ctl wait 4 >/dev/null
# No pre-pass spot read is asserted here (measured red: the chat reply
# lags a full 20-tick pass, so the spot already reads the post-fill
# -700,000 — `nethergrass-e2e-default2.log`). The drain command's own
# reply line (`drained 2500000, -2500000 left; area=-1500000`, in the log
# above) plus the post-pass spot/aura reads below are phase Q's tune
# proof: spot -700,000 after one spread fill is -2,500,000 + 1,800,000,
# and the radius-50 area is conserved at -1,500,000.
# Poll one effect cadence at a time and catch the FIRST changed read of
# both cells (the phase-Q pattern): the first change is pass 1's outcome.
ng_polls=0
ng_first=""
ng_spot_first=""
while [ "$ng_polls" -lt "$NETHERGRASS_MAX_POLLS" ]; do
    ng_now=$(block_name "$NGAX" "$NGAY" "$NGAZ")
    ng_spot_now=$(block_name "$NGX" "$NGY" "$NGZ")
    echo "  poll $ng_polls: off-spot block $ng_now, spot cell $ng_spot_now, control $(block_name "$NGCX" "$NGY" "$NGZ")"
    if [ "$ng_now" != "naturesaura:nether_grass" ]; then
        ng_first=$ng_now
        ng_spot_first=$ng_spot_now
        break
    fi
    ctl wait 5 >/dev/null
    ng_polls=$((ng_polls + 1))
done
[ -n "$ng_first" ] || fail "the drained nether grass never converted within $ng_polls polls"
if [ "$SELFTEST" = effect-nethergrass ]; then
    expect "the drained nether grass (selftest: must fail)" "$ng_first" "naturesaura:nether_grass"
else
    expect "the drained nether grass became netherrack on the first pass" "$ng_first" "minecraft:netherrack"
    # The spot cell's chain (nether_grass -> netherrack -> soul soil) runs in
    # the same effect second, but the two reads above are separate ctl round
    # trips: under hosted load the chain can complete a tick after the
    # off-spot read (run 50022736318 read nether_grass here). Poll the cell to
    # its deterministic terminal value instead of trusting one snapshot.
    ng_chain=$ng_spot_first
    ng_polls=0
    while [ "$ng_chain" != "minecraft:soul_soil" ] && [ "$ng_polls" -lt 24 ]; do
        ctl wait 5 >/dev/null
        ng_chain=$(block_name "$NGX" "$NGY" "$NGZ")
        ng_polls=$((ng_polls + 1))
    done
    expect "the spot cell chained through netherrack to soul soil (nether decay after grass death)" "$ng_chain" "minecraft:soul_soil"
fi
spot "$NGX" "$NGY" "$NGZ"
case "$SPOT" in
    -700000 | -196000) ;;
    *) fail "the nether-grass spot after the first pass read $SPOT, expected -700000 (one fill) or -196000 (two fills inside the read, phase Q attempt 5 shape)" ;;
esac
aura "$NGX" "$NGY" "$NGZ" 50
expect "the nether-grass area crossed zero and is conserved under the fill" "$AREA" -1500000
# The spot cell's chain continues to terminal soul sand (phase Q); the
# off-spot cell is no nether-decay target and stands at netherrack.
ng_polls=0
while [ "$(block_name "$NGX" "$NGY" "$NGZ")" != "minecraft:soul_sand" ] && [ "$ng_polls" -lt 24 ]; do
    ctl wait 5 >/dev/null
    ng_polls=$((ng_polls + 1))
done
expect "the spot cell reached the chain's terminal soul sand" "$(block_name "$NGX" "$NGY" "$NGZ")" "minecraft:soul_sand"
ctl wait 45 >/dev/null
expect "the terminal soul sand is stable on further passes" "$(block_name "$NGX" "$NGY" "$NGZ")" "minecraft:soul_sand"
expect "the off-spot netherrack is stable on further passes" "$(block_name "$NGAX" "$NGAY" "$NGAZ")" "minecraft:netherrack"
ctl command "execute in minecraft:the_nether run tp @s $NGCX.5 $NGY $NGZ.5" >/dev/null
ctl wait 20
expect "the undrained control stays nether grass" "$(block_name "$NGCX" "$NGY" "$NGZ")" "naturesaura:nether_grass"
spot "$NGCX" "$NGY" "$NGZ"
expect "the control nether-grass cell's spot" "$SPOT" 0
echo "  spot 0 (control), drained spot -2500000 -> -700000 after one spread fill, area -1500000: the drained nether grass became netherrack within one effect second (off-spot cell parsed minecraft:netherrack and stable; spot cell chained to terminal soul sand under nether decay), while the undrained nether grass 100 blocks east stayed naturesaura:nether_grass"

echo "== AD: nether-grass growth turns open-topped netherrack on a rich Nether spot into nether grass within one 40-tick boundary for exactly 500 drained; the covered (stone above) and powdered cells stay netherrack, as does the spot-0 control 100 east =="
# The phase-Q/AB harness shape in the Nether: stand there so the chunks
# stay loaded, clear the scatter volume to dirt/air (the spot cell is
# the only netherrack in reach, so exactly one conversion and one
# 500 drain can land per pass), tune a lone 600,000 spot with four
# blooms in the spot cell over a dirt support, then run three legs on
# the spot cell itself — target #1 of the deterministic scatter, so
# each leg's cell is guaranteed visited by the next 40-tick pass:
# open-topped (converts, -500), stone above (face-sturdy-down, stays,
# no drain), open under an active nether_grass powder (inhibited,
# stays, no drain). The control netherrack sits 100 east at spot 0.
ngg_block_of() { # ngg_block_of X Y Z — NGG_BLOCK holds the parsed block id
    NGG_BLOCK=$(block_name "$1" "$2" "$3")
    echo "  block at $1,$2,$3: $NGG_BLOCK" >&2
}
ctl command "execute in minecraft:the_nether run tp @s $((NGGX - 30)).5 $NGGY $NGGZ.5" >/dev/null
ctl wait 40
ngg_loaded=false
for _ in $(seq 1 120); do
    ctl wait 5 >/dev/null
    if [ "$(ctl block "$NGGX" $((NGGY - 1)) "$NGGZ" | jq -r '.loaded // false')" = true ]; then
        ngg_loaded=true
        break
    fi
done
[ "$ngg_loaded" = true ] || fail "the nether-grass-growth chunk never loaded"
ctl command "execute in minecraft:the_nether run fill $((NGGX - 20)) $((NGGY - 1)) $((NGGZ - 20)) $((NGGCX + 10)) $((NGGY - 1)) $((NGGZ + 20)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run fill $((NGGX - 17)) $((NGGY - 13)) $((NGGZ - 17)) $((NGGX + 17)) $((NGGY - 1)) $((NGGZ + 17)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run fill $((NGGX - 17)) $NGGY $((NGGZ - 17)) $((NGGX + 17)) $((NGGY + 13)) $((NGGZ + 17)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run tp @s $((NGGCX - 2)).5 $NGGY $NGGZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:the_nether run fill $((NGGCX - 10)) $((NGGY - 1)) $((NGGZ - 10)) $((NGGCX + 10)) $((NGGY - 1)) $((NGGZ + 10)) minecraft:netherrack" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run fill $((NGGCX - 10)) $NGGY $((NGGZ - 10)) $((NGGCX + 10)) $((NGGY + 3)) $((NGGZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run kill @e[type=!player]" >/dev/null
ctl command "execute in minecraft:the_nether run tp @s $((NGGX - 30)).5 $NGGY $NGGZ.5" >/dev/null
ctl wait 20
for i in 1 2 3 4; do
    ctl command "execute in minecraft:the_nether run setblock $NGGX $NGGY $NGGZ minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_nether run setblock $NGGX $NGGY $NGGZ naturesaura:aura_bloom" >/dev/null
    ctl wait 30 >/dev/null
    spot "$NGGX" "$NGGY" "$NGGZ"
    expect "the nether-grass-growth main spot after bloom $i in its cell" "$SPOT" $((i * BLOOM_AURA))
done
aura "$NGGX" "$NGGY" "$NGGZ" 30
expect "the tuned nether-grass-growth radius-30 area" "$AREA" "$NGG_AREA30"
expect "the tuned nether-grass-growth radius-30 spot count" "$COUNT" 1
spot "$NGGCX" "$NGGY" "$NGGZ"
expect "the nether-grass-growth control cell's spot" "$SPOT" 0
# Leg (a): netherrack in the spot cell, covered (stone above) through
# the before-reads, then uncovered (air above) for the conversion
# poll. An open target placed before the control setup raced the next
# 40-tick boundary and converted before its before-read (measured
# red in nethergrow-e2e-attempt3.log: placed at tick ~34039, the
# tick-34040 boundary converted it; the read then saw nether grass).
# The stone lands FIRST (the leg (b) lesson): between the two setblocks
# in the netherrack-first order the cell sits open-topped for a chat
# round-trip and one growth boundary can convert it (measured hosted,
# run 49961056193: the before-read saw naturesaura:nether_grass).
ctl command "execute in minecraft:the_nether run setblock $NGGX $((NGGY + 1)) $NGGZ minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_nether run setblock $NGGX $NGGY $NGGZ minecraft:netherrack" >/dev/null
ctl command "execute in minecraft:the_nether run tp @s $((NGGCX - 2)).5 $NGGY $NGGZ.5" >/dev/null
ctl wait 20
ctl command "execute in minecraft:the_nether run setblock $NGGCX $NGGY $NGGZ minecraft:netherrack" >/dev/null
ctl wait 6 >/dev/null
ngg_block_of "$NGGCX" "$NGGY" "$NGGZ"
expect "the nether-grass-growth control block before any boundary" "$NGG_BLOCK" "minecraft:netherrack"
ctl command "execute in minecraft:the_nether run tp @s $((NGGX - 30)).5 $NGGY $NGGZ.5" >/dev/null
ctl wait 20
ngg_block_of "$NGGX" "$NGGY" "$NGGZ"
expect "the nether-grass-growth target block before any boundary" "$NGG_BLOCK" "minecraft:netherrack"
# Uncover: the open-topped leg starts here; the poll below must see
# the conversion at the next 40-tick boundary.
ctl command "execute in minecraft:the_nether run setblock $NGGX $((NGGY + 1)) $NGGZ minecraft:air" >/dev/null
ngg_polls=0
NGG_BLOCK="minecraft:netherrack"
while [ "$NGG_BLOCK" = "minecraft:netherrack" ] && [ "$ngg_polls" -lt "$NGG_MAX_POLLS" ]; do
    ngg_block_of "$NGGX" "$NGGY" "$NGGZ"
    [ "$NGG_BLOCK" != "minecraft:netherrack" ] && [ -n "$NGG_BLOCK" ] && break
    ctl wait 3 >/dev/null
    ngg_polls=$((ngg_polls + 1))
done
echo "  poll $ngg_polls: block at the growth spot is ${NGG_BLOCK:-unfound}"
ctl wait 6 >/dev/null
ngg_block_of "$NGGX" "$NGGY" "$NGGZ"
ngg_grown_block=$NGG_BLOCK
spot "$NGGX" "$NGGY" "$NGGZ"
ngg_spot_after=$SPOT
aura "$NGGX" "$NGGY" "$NGGZ" 30
ngg_area_after=$AREA
ngg_count_after=$COUNT
if [ "$SELFTEST" = effect-nethergrass-grow ]; then
    expect "the grown block (selftest: must fail)" "$ngg_grown_block" "minecraft:netherrack"
else
    expect "the open-topped netherrack became nether grass within one 40-tick boundary" "$ngg_grown_block" "naturesaura:nether_grass"
    expect "the growth main spot after exactly one 500 drain" "$ngg_spot_after" $((NGG_SPOT - NGG_COST))
    expect "the growth radius-30 area after the conversion" "$ngg_area_after" $((NGG_AREA30 - NGG_COST))
    expect "the growth radius-30 spot count after the conversion" "$ngg_count_after" 1
fi
# Leg (b): covered — netherrack in the spot cell with stone directly
# above (its down face is sturdy), so the pass must skip it and drain
# nothing through a full 40-tick boundary. The stone lands first: between
# the two setblocks in the old order the cell sat open-topped for a chat
# round-trip and one 40-tick growth boundary converted it back before the
# before-read (final SELFTEST attempt 1, this slice).
ctl command "execute in minecraft:the_nether run setblock $NGGX $((NGGY + 1)) $NGGZ minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_nether run setblock $NGGX $NGGY $NGGZ minecraft:netherrack" >/dev/null
ctl wait 6 >/dev/null
ngg_block_of "$NGGX" "$NGGY" "$NGGZ"
expect "the covered target block before the covered boundary" "$NGG_BLOCK" "minecraft:netherrack"
ctl wait 60 >/dev/null
ngg_block_of "$NGGX" "$NGGY" "$NGGZ"
expect "the covered netherrack stayed netherrack through a full boundary (face-sturdy-down above)" "$NGG_BLOCK" "minecraft:netherrack"
spot "$NGGX" "$NGGY" "$NGGZ"
expect "the growth main spot after the covered boundary (no drain)" "$SPOT" $((NGG_SPOT - NGG_COST))
# Leg (c): powdered — an active nether_grass powder (count 30, placed
# on the block, the phase-Y/AB shape) inhibits it. The cell stays
# covered (stone above from leg b) through the powder placement
# below; uncovering before the click would race an unpowdered
# boundary the same way leg (a) did. It is uncovered right after
# the click, under the active powder.
ctl wait 6 >/dev/null
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with naturesaura:effect_powder[naturesaura:effect_powder_data={effect:'naturesaura:nether_grass'}] $POWDER_COUNT" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
REPLY=$(ctl command "execute in minecraft:the_nether run data get entity @e[type=minecraft:player,x=$NGGX,y=$NGGY,z=$NGGZ,distance=..200,limit=1,sort=nearest] Inventory[{Slot:0b}]" 2>&1 || true)
echo "  data get entity player Inventory[{Slot:0b}]: $REPLY" >&2
case "$REPLY" in
    *'naturesaura:effect_powder_data'*'naturesaura:nether_grass'*|*'naturesaura:nether_grass'*'naturesaura:effect_powder_data'*) ;;
    *) fail "the held powder does not carry the parsed nether_grass component: $REPLY" ;;
esac
case "$REPLY" in
    *"count: $POWDER_COUNT"*|*"count:$POWDER_COUNT"*) ;;
    *) fail "the held nether_grass powder stack is not exactly $POWDER_COUNT: $REPLY" ;;
esac
echo "  held powder: effect_powder_data nether_grass, count $POWDER_COUNT (parsed)"
ctl command "execute in minecraft:the_nether run tp @s $((NGGX - 2)).5 $NGGY $NGGZ.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at-block "$NGGX" "$NGGY" "$NGGZ" >/dev/null
ctl wait 3 >/dev/null
ctl interact "$NGGX" "$NGGY" "$NGGZ" >/dev/null || fail "ctl interact at $NGGX,$NGGY,$NGGZ failed"
ctl wait 6 >/dev/null
# Uncover now: the active powder at the target inhibits the next
# boundary's growth pass (no drain).
ctl command "execute in minecraft:the_nether run setblock $NGGX $((NGGY + 1)) $NGGZ minecraft:air" >/dev/null
ngg_block_of "$NGGX" "$NGGY" "$NGGZ"
expect "the powdered target block right after placing the powder" "$NGG_BLOCK" "minecraft:netherrack"
ctl wait 60 >/dev/null
ngg_block_of "$NGGX" "$NGGY" "$NGGZ"
expect "the powdered netherrack stayed netherrack through a full boundary (active nether_grass powder)" "$NGG_BLOCK" "minecraft:netherrack"
spot "$NGGX" "$NGGY" "$NGGZ"
expect "the growth main spot after the powdered boundary (no drain)" "$SPOT" $((NGG_SPOT - NGG_COST))
# The spot-0 control never moved, and the main spot is stable on a
# further boundary with the powder still standing.
ctl command "execute in minecraft:the_nether run tp @s $((NGGCX - 2)).5 $NGGY $NGGZ.5" >/dev/null
ctl wait 20
ngg_block_of "$NGGCX" "$NGGY" "$NGGZ"
expect "the growth control block at spot 0 after all boundaries" "$NGG_BLOCK" "minecraft:netherrack"
spot "$NGGCX" "$NGGY" "$NGGZ"
expect "the growth control cell's spot at the end" "$SPOT" 0
ctl wait 45 >/dev/null
spot "$NGGX" "$NGGY" "$NGGZ"
expect "the growth main spot after a further powdered boundary" "$SPOT" $((NGG_SPOT - NGG_COST))
echo "  grown ${ngg_grown_block:-unfound} (open-topped, within one 40-tick boundary), main spot $NGG_SPOT -> $ngg_spot_after (exactly 500 drained; radius-30 area $NGG_AREA30 -> $ngg_area_after), covered cell stayed minecraft:netherrack under stone, powdered cell stayed minecraft:netherrack under the active powder, control 100 east stayed minecraft:netherrack at spot 0: the nether-grass growth effect converts only open-topped uninhibited netherracks"

echo "== AE: a covered nether grass decays to netherrack on a random tick at raised random_tick_speed in a loaded Nether chunk; its open twin stays nether grass =="
# BlockNetherGrass.randomTick shape: spot 0 at both cells (no drain-spot
# effect touches them), random_tick_speed 0 while placing and reading the
# before-state (no pick can race the reads), then 1000 for the poll window
# (60 polls x 5 ticks = 300 ticks; the set_rule readback proves the rule took,
# the farmersdelight shape).
ngr_block_of() { # ngr_block_of X Y Z — NGR_BLOCK holds the parsed block id
    NGR_BLOCK=$(block_name "$1" "$2" "$3")
    echo "  block at $1,$2,$3: $NGR_BLOCK" >&2
}
ngr_set_rule() { # ngr_set_rule NAME VALUE — set the gamerule and read it back
    local name=$1 value=$2 got
    ctl command "gamerule $name $value" >/dev/null
    got=$(ctl command "gamerule $name" | jq -r '.chat[0] // ""')
    case "$got" in
        *"set to $value"*) echo "  gamerule $name set to $value (read back: $got)" >&2 ;;
        *) fail "gamerule $name did not become $value: '$got'" ;;
    esac
}
ctl command "execute in minecraft:the_nether run tp @s $((NGRX - 30)).5 $NGRY $NGRZ.5" >/dev/null
ctl wait 40
ngr_loaded=false
for _ in $(seq 1 120); do
    ctl wait 5 >/dev/null
    if [ "$(ctl block "$NGRX" $((NGRY - 1)) "$NGRZ" | jq -r '.loaded // false')" = true ]; then
        ngr_loaded=true
        break
    fi
done
[ "$ngr_loaded" = true ] || fail "the nether-grass-decay chunk never loaded"
ctl command "execute in minecraft:the_nether run fill $((NGRX - 20)) $((NGRY - 1)) $((NGRZ - 20)) $((NGRGX + 10)) $((NGRY - 1)) $((NGRZ + 20)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run fill $((NGRX - 17)) $NGRY $((NGRZ - 17)) $((NGRX + 17)) $((NGRY + 13)) $((NGRZ + 17)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run tp @s $((NGRGX - 2)).5 $NGRY $NGRZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:the_nether run fill $((NGRGX - 10)) $((NGRY - 1)) $((NGRZ - 10)) $((NGRGX + 10)) $((NGRY - 1)) $((NGRZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run fill $((NGRGX - 10)) $NGRY $((NGRZ - 10)) $((NGRGX + 10)) $((NGRY + 3)) $((NGRZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run kill @e[type=!player]" >/dev/null
ngr_set_rule random_tick_speed 0
ctl command "execute in minecraft:the_nether run tp @s $((NGRX - 2)).5 $NGRY $NGRZ.5" >/dev/null
ctl wait 20
ctl command "execute in minecraft:the_nether run setblock $NGRX $NGRY $NGRZ naturesaura:nether_grass" >/dev/null
ctl command "execute in minecraft:the_nether run setblock $NGRX $((NGRY + 1)) $NGRZ minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_nether run setblock $NGRGX $NGRY $NGRZ naturesaura:nether_grass" >/dev/null
ctl wait 6 >/dev/null
ngr_block_of "$NGRX" "$NGRY" "$NGRZ"
expect "the covered decay target before the speed raise" "$NGR_BLOCK" "naturesaura:nether_grass"
spot "$NGRX" "$NGRY" "$NGRZ"
expect "the covered decay cell's spot" "$SPOT" 0
ctl command "execute in minecraft:the_nether run tp @s $((NGRGX - 2)).5 $NGRY $NGRZ.5" >/dev/null
ctl wait 20
ngr_block_of "$NGRGX" "$NGRY" "$NGRZ"
expect "the open decay twin before the speed raise" "$NGR_BLOCK" "naturesaura:nether_grass"
spot "$NGRGX" "$NGRY" "$NGRZ"
expect "the open decay twin's spot" "$SPOT" 0
ctl command "execute in minecraft:the_nether run tp @s $((NGRX - 2)).5 $NGRY $NGRZ.5" >/dev/null
ctl wait 20
ngr_set_rule random_tick_speed 1000
ngr_polls=0
NGR_BLOCK="naturesaura:nether_grass"
while [ "$NGR_BLOCK" = "naturesaura:nether_grass" ] && [ "$ngr_polls" -lt "$NGR_MAX_POLLS" ]; do
    ngr_block_of "$NGRX" "$NGRY" "$NGRZ"
    [ "$NGR_BLOCK" != "naturesaura:nether_grass" ] && [ -n "$NGR_BLOCK" ] && break
    ctl wait 5 >/dev/null
    ngr_polls=$((ngr_polls + 1))
done
echo "  poll $ngr_polls: covered block is ${NGR_BLOCK:-unfound} (window: $NGR_MAX_POLLS polls x 5 ticks = 300 ticks at random_tick_speed 1000)"
ctl wait 6 >/dev/null
ngr_block_of "$NGRX" "$NGRY" "$NGRZ"
ngr_covered_block=$NGR_BLOCK
if [ "$SELFTEST" = block-nethergrass-decay ]; then
    expect "the covered block (selftest: must fail)" "$ngr_covered_block" "naturesaura:nether_grass"
else
    expect "the covered nether grass decayed to netherrack within the poll window" "$ngr_covered_block" "minecraft:netherrack"
    ctl command "execute in minecraft:the_nether run tp @s $((NGRGX - 2)).5 $NGRY $NGRZ.5" >/dev/null
    ctl wait 40
    ngr_block_of "$NGRGX" "$NGRY" "$NGRZ"
    expect "the open twin stayed nether grass under raised random ticks" "$NGR_BLOCK" "naturesaura:nether_grass"
fi
ngr_set_rule random_tick_speed 3
echo "  covered nether grass under stone -> ${ngr_covered_block:-unfound} within $ngr_polls polls of the 300-tick window at random_tick_speed 1000 (both cells spot 0 before the raise; the open twin stayed naturesaura:nether_grass): BlockNetherGrass.randomTick decays only the covered cell"

echo "== AF: bone meal on an open nether grass spreads grass blocks; the covered twin refuses the meal =="
# Survival drives the meal (creative puts the count back at this pin), with
# resistance like phase V; the held count is read from `ctl state` each use.
ngr_set_rule random_tick_speed 0
nb_block_of() { # nb_block_of X Y Z — NB_BLOCK holds the parsed block id
    NB_BLOCK=$(block_name "$1" "$2" "$3")
    echo "  block at $1,$2,$3: $NB_BLOCK" >&2
}
nb_meal_on() { # nb_meal_on X — stand west of the cell, aim at it, use the meal
    ctl command "execute in minecraft:the_nether run tp @s $(($1 - 2)).5 $NBY $NBZ.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl goto $(($1 - 2)).5 $NBY $NBZ.5 --near 0.6 >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    ctl look-at-block "$1" "$NBY" "$NBZ" >/dev/null || true
    ctl wait 3 >/dev/null
    nb_try=0
    while [ "$nb_try" -lt 3 ]; do
        if ctl use-item >/dev/null 2>&1; then
            break
        fi
        nb_try=$((nb_try + 1))
        ctl wait 6 >/dev/null
    done
    [ "$nb_try" -lt 3 ] || fail "ctl use-item bonemeal at $1,$NBY,$NBZ failed"
    ctl wait 20 >/dev/null
}
nb_held_count() { HELD_COUNT=$(ctl state | jq -r '.held.count // 0'); echo "  held bone meal count: $HELD_COUNT" >&2; }
ctl command "execute in minecraft:the_nether run tp @s $((NBX - 30)).5 $NBY $NBZ.5" >/dev/null
ctl wait 40
nb_loaded=false
for _ in $(seq 1 120); do
    ctl wait 5 >/dev/null
    if [ "$(ctl block "$NBX" $((NBY - 1)) "$NBZ" | jq -r '.loaded // false')" = true ]; then
        nb_loaded=true
        break
    fi
done
[ "$nb_loaded" = true ] || fail "the nether-grass-bonemeal chunk never loaded"
ctl command "execute in minecraft:the_nether run fill $((NBX - 20)) $((NBY - 1)) $((NBZ - 20)) $((NBCX + 10)) $((NBY - 1)) $((NBZ + 20)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run fill $((NBX - 17)) $NBY $((NBZ - 17)) $((NBX + 17)) $((NBY + 13)) $((NBZ + 17)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run tp @s $((NBCX - 2)).5 $NBY $NBZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:the_nether run fill $((NBCX - 10)) $((NBY - 1)) $((NBZ - 10)) $((NBCX + 10)) $((NBY - 1)) $((NBZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run fill $((NBCX - 10)) $NBY $((NBZ - 10)) $((NBCX + 10)) $((NBY + 3)) $((NBZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run kill @e[type=!player]" >/dev/null
for cell in "$NBX" "$((NBX + 1))" "$((NBX - 1))" "$NBCX"; do
    ctl command "execute in minecraft:the_nether run setblock $cell $NBY $NBZ naturesaura:nether_grass" >/dev/null
done
ctl command "execute in minecraft:the_nether run setblock $NBCX $((NBY + 1)) $NBZ minecraft:stone" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:the_nether run tp @s $((NBX - 2)).5 $NBY $NBZ.5" >/dev/null
ctl wait 20
for cell in "$NBX" "$((NBX + 1))" "$((NBX - 1))"; do
    nb_block_of "$cell" "$NBY" "$NBZ"
    expect "the open bonemeal cell at $cell before any meal" "$NB_BLOCK" "naturesaura:nether_grass"
    nb_block_of "$cell" $((NBY + 1)) "$NBZ"
    expect "the air above the open bonemeal cell at $cell" "$NB_BLOCK" "minecraft:air"
done
spot "$NBX" "$NBY" "$NBZ"
expect "the bonemeal source cell's spot" "$SPOT" 0
ctl command "gamemode survival @s" >/dev/null
ctl command "effect give @a minecraft:resistance 600 254" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:bone_meal $NB_MEAL_START" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 2 >/dev/null
nb_held_count
expect "the held bone meal count before any use" "$HELD_COUNT" "$NB_MEAL_START"
# The covered twin refuses: above it is stone, not air, so the validity
# answer is no — the meal is kept and nothing spreads, through a settle
# window past the next-tick drain.
nb_meal_on "$NBCX"
nb_held_count
expect "the held bone meal count after the refused covered use" "$HELD_COUNT" "$NB_MEAL_START"
nb_block_of "$NBCX" "$NBY" "$NBZ"
expect "the covered twin after the refused meal" "$NB_BLOCK" "naturesaura:nether_grass"
nb_block_of "$NBCX" $((NBY + 1)) "$NBZ"
expect "the stone above the covered twin after the refused meal" "$NB_BLOCK" "minecraft:stone"
for cell in "$((NBCX - 1))" "$((NBCX + 1))"; do
    nb_block_of "$cell" $((NBY + 1)) "$NBZ"
    expect "the air above the covered twin's neighbour at $cell" "$NB_BLOCK" "minecraft:air"
done
# The open source: each valid use consumes exactly one meal. Attempt 0 of
# the walk places grass directly above the clicked cell (deterministic) —
# after the first use the source's above cell is grass, so the source is no
# longer a valid target and later uses must aim at a neighbour.
# Count the grass blocks above the three-cell patch: a placement needs nether
# grass directly below, and the walk only continues over nether grass, so this
# set is every cell a spread can land in.
nb_patch_grass() {
    NB_PATCH_GRASS=0
    for cell in "$((NBX - 1))" "$NBX" "$((NBX + 1))"; do
        nb_block_of "$cell" $((NBY + 1)) "$NBZ"
        [ "$NB_BLOCK" = "minecraft:grass_block" ] && NB_PATCH_GRASS=$((NB_PATCH_GRASS + 1))
    done
    echo "  grass blocks above the bonemeal patch: $NB_PATCH_GRASS" >&2
}
nb_uses=1
nb_meal_on "$NBX"
nb_held_count
expect "the held bone meal count after open use 1" "$HELD_COUNT" $((NB_MEAL_START - 1))
nb_block_of "$NBX" $((NBY + 1)) "$NBZ"
expect "the grass block above the source after the first meal (attempt 0)" "$NB_BLOCK" "minecraft:grass_block"
nb_patch_grass
# One use can place more than one grass block (each of the 128 attempts may
# place once, and later attempts walk on), so only a lower bound is exact.
[ "$NB_PATCH_GRASS" -ge 1 ] || fail "the first meal placed no grass above the patch"
# The meal's neighbour walk is random (run 49923581491: use 2 consumed a meal
# but placed above neither the source nor its east neighbour, so a single-cell
# assertion flaked in two hosted runs). Aim at a neighbour whose above cell is
# still air, alternating sides, and assert the patch's grass count grows; a
# use with no valid target keeps the meal, so the other side is tried next.
while [ "$NB_PATCH_GRASS" -lt 2 ] && [ "$nb_uses" -lt "$NB_MAX_USES" ]; do
    nb_consumed=0
    for side in "$((NBX + 1))" "$((NBX - 1))"; do
        nb_block_of "$side" $((NBY + 1)) "$NBZ"
        [ "$NB_BLOCK" = "minecraft:air" ] || continue
        nb_count_before=$HELD_COUNT
        nb_meal_on "$side"
        nb_held_count
        if [ "$HELD_COUNT" -eq "$nb_count_before" ]; then
            echo "  use via $side found no valid target (held kept at $HELD_COUNT); trying the other side" >&2
            continue
        fi
        nb_uses=$((nb_uses + 1))
        nb_consumed=1
        expect "the held bone meal count after open use $nb_uses" "$HELD_COUNT" $((NB_MEAL_START - nb_uses))
        nb_patch_grass
        [ "$NB_PATCH_GRASS" -lt 2 ] || break
    done
    [ "$nb_consumed" = 1 ] || { echo "  no side found a valid target; stopping" >&2; break; }
done
if [ "$SELFTEST" = block-nethergrass-bonemeal ]; then
    expect "the patch grass count (selftest: must fail)" "$NB_PATCH_GRASS" 1
else
    [ "$NB_PATCH_GRASS" -ge 2 ] || fail "the bonemeal patch grew only $NB_PATCH_GRASS grass cell(s) within $nb_uses uses (expected at least 2: the source and one neighbour)"
    nb_block_of "$NBX" "$NBY" "$NBZ"
    expect "the source nether grass itself after the meals" "$NB_BLOCK" "naturesaura:nether_grass"
    nb_block_of "$((NBX + 1))" "$NBY" "$NBZ"
    expect "the neighbouring nether grass itself after the meals" "$NB_BLOCK" "naturesaura:nether_grass"
    nb_block_of "$NBCX" "$NBY" "$NBZ"
    expect "the covered twin after the open uses" "$NB_BLOCK" "naturesaura:nether_grass"
fi
ctl command "gamemode creative @s" >/dev/null
ngr_set_rule random_tick_speed 3
echo "  bone meal: covered twin refused (held $NB_MEAL_START kept, twin and its above-stone unchanged); open patch consumed exactly $nb_uses meal(s), $NB_PATCH_GRASS grass blocks above the three-cell patch (source above after use 1, the random walk's neighbour placements counted as a set; 20-tick settle per use), all nether grass blocks themselves unchanged: BlockNetherGrass bonemeal spread as upstream"

echo "== AG: a decayed leaves vanishes to air on a random tick at raised random_tick_speed; its twin stays =="
# BlockDecayedLeaves.randomTick shape: unconditional on the server, so the
# differential is the tick supply itself (see the constants block): speed 0
# loaded stays (asserted), speed 1000 loaded decays within the window, the
# unloaded twin receives no ticks and is read back unchanged afterwards.
dl_block_of() { # dl_block_of X Y Z — DL_BLOCK holds the parsed block id
    DL_BLOCK=$(block_name "$1" "$2" "$3")
    echo "  block at $1,$2,$3: $DL_BLOCK" >&2
}
ngr_set_rule random_tick_speed 0
ctl command "execute in minecraft:overworld run tp @s $((DLX - 30)).5 $DLY $DLZ.5" >/dev/null
ctl wait 40
dl_loaded=false
for _ in $(seq 1 120); do
    ctl wait 5 >/dev/null
    if [ "$(ctl block "$DLX" $((DLY - 1)) "$DLZ" | jq -r '.loaded // false')" = true ]; then
        dl_loaded=true
        break
    fi
done
[ "$dl_loaded" = true ] || fail "the decayed-leaves chunk never loaded"
ctl command "execute in minecraft:overworld run fill $((DLX - 20)) $((DLY - 1)) $((DLZ - 20)) $((DLX + 20)) $((DLY - 1)) $((DLZ + 20)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((DLX - 17)) $DLY $((DLZ - 17)) $((DLX + 17)) $((DLY + 13)) $((DLZ + 17)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
# Placed while its chunk is loaded: a setblock fired from the control patch
# 1600 blocks east lands in an unloaded chunk and silently never places
# (attempt 2: the decay cell read air at speed 0 before any raise).
ctl command "execute in minecraft:overworld run setblock $DLX $DLY $DLZ naturesaura:decayed_leaves" >/dev/null
ctl wait 6 >/dev/null
dl_block_of "$DLX" "$DLY" "$DLZ"
expect "the decay cell placed while loaded" "$DL_BLOCK" "naturesaura:decayed_leaves"
ctl command "execute in minecraft:overworld run tp @s $((DLCX - 2)).5 $DLY $DLZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((DLCX - 10)) $((DLY - 1)) $((DLZ - 10)) $((DLCX + 10)) $((DLY - 1)) $((DLZ + 10)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((DLCX - 10)) $DLY $((DLZ - 10)) $((DLCX + 10)) $((DLY + 3)) $((DLZ + 10)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run kill @e[type=!player]" >/dev/null
ctl command "execute in minecraft:overworld run setblock $DLCX $DLY $DLZ naturesaura:decayed_leaves" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run tp @s $((DLX - 2)).5 $DLY $DLZ.5" >/dev/null
ctl wait 20
dl_block_of "$DLX" "$DLY" "$DLZ"
expect "the decay cell at random_tick_speed 0 before the raise" "$DL_BLOCK" "naturesaura:decayed_leaves"
spot "$DLX" "$DLY" "$DLZ"
expect "the decay cell's spot" "$SPOT" 0
ctl command "execute in minecraft:overworld run tp @s $((DLCX - 2)).5 $DLY $DLZ.5" >/dev/null
ctl wait 20
dl_block_of "$DLCX" "$DLY" "$DLZ"
expect "the control twin at random_tick_speed 0 before the raise" "$DL_BLOCK" "naturesaura:decayed_leaves"
ctl command "execute in minecraft:overworld run tp @s $((DLX - 2)).5 $DLY $DLZ.5" >/dev/null
ctl wait 20
# 620 loaded ticks at speed 0: past any chunk unload delay, so the control
# chunk is long unloaded during the raise (attempt 1: at 100 blocks the
# twin was still ticking and decayed too), and the decay cell's survival
# loaded at speed 0 is asserted again after the wait.
ctl wait 620 >/dev/null
dl_block_of "$DLX" "$DLY" "$DLZ"
expect "the decay cell still decayed after 620 loaded ticks at speed 0" "$DL_BLOCK" "naturesaura:decayed_leaves"
ngr_set_rule random_tick_speed 1000
dl_polls=0
DL_BLOCK="naturesaura:decayed_leaves"
while [ "$DL_BLOCK" = "naturesaura:decayed_leaves" ] && [ "$dl_polls" -lt "$DL_MAX_POLLS" ]; do
    dl_block_of "$DLX" "$DLY" "$DLZ"
    [ "$DL_BLOCK" != "naturesaura:decayed_leaves" ] && [ -n "$DL_BLOCK" ] && break
    ctl wait 5 >/dev/null
    dl_polls=$((dl_polls + 1))
done
echo "  poll $dl_polls: decay cell is ${DL_BLOCK:-unfound} (window: $DL_MAX_POLLS polls x 5 ticks = 300 ticks at random_tick_speed 1000)"
ngr_set_rule random_tick_speed 0
dl_decay_block=$DL_BLOCK
if [ "$SELFTEST" = block-decayedleaves-decay ]; then
    expect "the decay cell (selftest: must fail)" "$dl_decay_block" "naturesaura:decayed_leaves"
else
    expect "the decay cell became air within the poll window" "$dl_decay_block" "minecraft:air"
    ctl command "execute in minecraft:overworld run tp @s $((DLCX - 2)).5 $DLY $DLZ.5" >/dev/null
    ctl wait 20
    dl_block_of "$DLCX" "$DLY" "$DLZ"
    expect "the control twin stayed decayed leaves" "$DL_BLOCK" "naturesaura:decayed_leaves"
fi
ngr_set_rule random_tick_speed 3
echo "  decayed leaves at $DLX,$DLY,$DLZ -> ${dl_decay_block:-unfound} within $dl_polls polls of the 300-tick window at random_tick_speed 1000 (stayed loaded at speed 0 before the raise, spot 0; twin at $DLCX,$DLY,$DLZ read back unchanged after restoring speed 0): BlockDecayedLeaves.randomTick as upstream"

echo "== AH: an ancient leaves with a drained-empty container becomes decayed leaves on its random tick; the full twin stays =="
# The phase-W tune with AHX in the centre: twenty partner blooms drained
# to 80,000 hold the radius-25 area at 2,600,000 (deviation 900,000,
# below spread's floor; partners below balance's floor), so the only
# mover of the source container is replenishing at exactly 500 a pass.
ngr_set_rule random_tick_speed 0
ctl command "execute in minecraft:overworld run tp @s $((AHX - 2)).5 $AHY $AHZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((AHX - 30)) $((AHY - 1)) $((AHZ - 30)) $((AHCX + 10)) $((AHY - 1)) $((AHZ + 30)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((AHX - 30)) $AHY $((AHZ - 30)) $((AHCX + 10)) $((AHY + 3)) $((AHZ + 30)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
for dx in -20 -10 0 10 20; do
    for dz in -20 -10 0 10 20; do
        [ "$dx" = 0 ] && [ "$dz" = 0 ] && continue
        if [ "${dx#-}" = 20 ] && [ "${dz#-}" = 20 ]; then continue; fi
        px=$((AHX + dx))
        pz=$((AHZ + dz))
        ctl command "execute in minecraft:overworld run setblock $px $AHY $pz naturesaura:aura_bloom" >/dev/null
        ctl wait 30 >/dev/null
        [ "$(block_name "$px" "$AHY" "$pz")" = "naturesaura:aura_bloom" ] || fail "the ancient partner bloom did not place at $px,$AHY,$pz (reads $(block_name "$px" "$AHY" "$pz"))"
        spot "$px" "$AHY" "$pz"
        # Poll briefly: the bloom's generation tick can lag its placement on a
        # hosted run (attempt 30: first partner read 0 after wait 30).
        ah_tries=0
        while [ "$SPOT" != 150000 ] && [ "$ah_tries" -lt 6 ]; do
            ctl wait 10 >/dev/null
            spot "$px" "$AHY" "$pz"
            ah_tries=$((ah_tries + 1))
        done
        [ "$SPOT" = 150000 ] || fail "the ancient partner bloom at $px,$pz read spot $SPOT, expected 150000"
        say "naturesaura drain $px $AHY $pz 70000"
        ctl wait 10 >/dev/null
        spot "$px" "$AHY" "$pz"
        [ "$SPOT" = "$REPLENISH_PARTNER_SPOT" ] || fail "the ancient partner spot at $px,$pz read $SPOT, expected $REPLENISH_PARTNER_SPOT"
    done
done
aura "$AHX" "$AHY" "$AHZ" 25
expect "the ancient radius-25 area before the drain" "$AREA" "$REPLENISH_AREA_BEFORE"
expect "the ancient radius-25 spot count before the drain" "$COUNT" "$REPLENISH_PARTNERS"
ctl command "execute in minecraft:overworld run setblock $AHX $AHY $AHZ naturesaura:ancient_leaves[persistent=true]" >/dev/null
ctl command "execute in minecraft:overworld run setblock $AHCX $AHY $AHZ naturesaura:ancient_leaves[persistent=true]" >/dev/null
ctl wait 10 >/dev/null
expect "the source ancient leaves placed" "$(block_name "$AHX" "$AHY" "$AHZ")" "naturesaura:ancient_leaves"
ancient_aura_of "$AHX" "$AHY" "$AHZ"
expect "the source container before the drain" "$ANCIENT_AURA" "$ANCIENT_FULL"
ancient_aura_of "$AHCX" "$AHY" "$AHZ"
expect "the twin container before the drain" "$ANCIENT_AURA" "$ANCIENT_FULL"
say "naturesaura drain $AHX $AHY $AHZ 2500000"
ctl wait 10 >/dev/null
# Drain to parsed 0: one replenishing passs every effect second moves
# exactly 500; poll the container read itself (bounded: 40 polls x 5 ticks
# = 200 ticks, about ten passes against the four the drain needs).
ah_polls=0
AH_AURA=""
while [ "$AH_AURA" != "0" ] && [ "$ah_polls" -lt 40 ]; do
    ctl wait 5 >/dev/null
    ancient_aura_of "$AHX" "$AHY" "$AHZ"
    AH_AURA=$ANCIENT_AURA
    echo "  drain poll $ah_polls: source container aura ${AH_AURA:-unparsed}" >&2
    ah_polls=$((ah_polls + 1))
done
[ "$AH_AURA" = "0" ] || fail "the source container never drained to 0 within $ah_polls polls (last read ${AH_AURA:-unparsed})"
ancient_aura_of "$AHCX" "$AHY" "$AHZ"
expect "the twin container while the source drained" "$ANCIENT_AURA" "$ANCIENT_FULL"
spot "$AHX" "$AHY" "$AHZ"
[ "$SPOT" -lt 0 ] || fail "the ancient spot read $SPOT after draining, expected negative"
echo "  container drained 2000 -> 0 by replenishing (parsed per pass, $ah_polls polls), twin still $ANCIENT_FULL, spot $SPOT"
# Speed 30, not 1000 or 100: a block's random-tick interval is
# ~1365 / speed ticks (41 at 100, 137 at 30). At 100 the freshly converted
# decayed leaves sometimes ticked to air before the next 5-tick poll (hosted
# run 51677073245 on 26.4.1: source read air, never decayed). At 30 the
# ancient pick lands in ~137 ticks (within the 400-tick window) and decayed
# leaves persist ~137 ticks >> the 5-tick poll gap.
ngr_set_rule random_tick_speed 30
ah_block=""
ah_polls=0
while [ "$ah_polls" -lt "$AH_MAX_POLLS" ]; do
    ah_block=$(block_name "$AHX" "$AHY" "$AHZ")
    echo "  poll $ah_polls: source cell $ah_block (window: $AH_MAX_POLLS polls x 5 ticks = 400 ticks at random_tick_speed 30)" >&2
    [ "$ah_block" = "naturesaura:decayed_leaves" ] && break
    ctl wait 5 >/dev/null
    ah_polls=$((ah_polls + 1))
done
ngr_set_rule random_tick_speed 0
if [ "$SELFTEST" = block-ancientleaves-empty ]; then
    expect "the source cell (selftest: must fail)" "${ah_block:-unfound}" "naturesaura:ancient_leaves"
else
    expect "the emptied source cell became decayed leaves within the poll window" "${ah_block:-unfound}" "naturesaura:decayed_leaves"
    ctl command "execute in minecraft:overworld run tp @s $((AHCX - 2)).5 $AHY $AHZ.5" >/dev/null
    ctl wait 20
    expect "the full twin stayed ancient leaves" "$(block_name "$AHCX" "$AHY" "$AHZ")" "naturesaura:ancient_leaves"
    ancient_aura_of "$AHCX" "$AHY" "$AHZ"
    expect "the twin container after the conversion" "$ANCIENT_AURA" "$ANCIENT_FULL"
fi
ngr_set_rule random_tick_speed 3
echo "  ancient leaves at $AHX,$AHY,$AHZ: container drained to parsed 0 by replenishing, then -> ${ah_block:-unfound} within $ah_polls polls of the 400-tick window at random_tick_speed 30 (persistent=true, template tick inert); full twin stayed naturesaura:ancient_leaves at $ANCIENT_FULL: BlockAncientLeaves container branch as upstream"

echo "== AI: the altar fills an aura-container item in its slot from its own container =="
# The altar's aura-container branch (`BlockEntityNatureAltar.tick`): a
# container stack in the slot takes up to 1000 aura a tick from the altar's
# own container. A fresh altar at AIX, its multiblock built, the radius-20
# area drained to a deficit (so the altar pulls nothing), the container set to
# 401,000, and an empty aura cache (capacity 400,000) put in the slot: once
# the cache is full the container holds exactly the 1,000 that did not fit.
# Without the branch the container stays at 401,000.
AIX=3380
AIY=200
AIZ=40
AI_FILL_START=401000
AI_CACHE_MAX=400000
AI_EXPECT=$((AI_FILL_START - AI_CACHE_MAX))
ctl command "execute in minecraft:overworld run tp @s $((AIX - 2)).5 $AIY $AIZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((AIX - 8)) $((AIY - 1)) $((AIZ - 8)) $((AIX + 8)) $((AIY - 1)) $((AIZ + 8)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((AIX - 8)) $AIY $((AIZ - 8)) $((AIX + 8)) $((AIY + 5)) $((AIZ + 8)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
say "naturesaura altar-build $AIX $AIY $AIZ"
ctl wait 12 >/dev/null
AI_BUILT=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 "frame around" || true)
case "$AI_BUILT" in
    *"placed 48 blocks"*) ;;
    *) fail "the fill altar's frame was not built completely: ${AI_BUILT:-no reply}" ;;
esac
ctl command "execute in minecraft:overworld run setblock $AIX $AIY $AIZ naturesaura:nature_altar" >/dev/null
ctl wait 20 >/dev/null
altar "$AIX" "$AIY" "$AIZ"
expect "the fill altar's completeness" "$COMPLETE" 1
say "naturesaura drain $AIX $AIY $AIZ 1200000"
ctl wait 10 >/dev/null
aura "$AIX" "$AIY" "$AIZ" 20
[ "$AREA" -lt 0 ] || fail "the fill altar's area still holds $AREA aura, expected a deficit"
say "naturesaura altar-aura $AIX $AIY $AIZ $AI_FILL_START"
ctl wait 10 >/dev/null
altar "$AIX" "$AIY" "$AIZ"
expect "the fill altar's container before the fill" "$ALTAR_AURA" "$AI_FILL_START"
ctl command "execute in minecraft:overworld run item replace block $AIX $AIY $AIZ container.0 with naturesaura:aura_cache 1" >/dev/null
ctl wait 10 >/dev/null
altar "$AIX" "$AIY" "$AIZ"
if [ "$SLOT" != "naturesaura:aura_cache x1" ]; then
    # The pin's own container command, if the vanilla item command did not
    # reach the altar's mod container.
    ctl container "$AIX" "$AIY" "$AIZ" naturesaura:aura_cache 1 >/dev/null 2>&1 || true
    ctl wait 10 >/dev/null
    altar "$AIX" "$AIY" "$AIZ"
fi
expect "the cache in the altar's slot" "$SLOT" "naturesaura:aura_cache x1"
ctl wait 420 >/dev/null
altar "$AIX" "$AIY" "$AIZ"
if [ "$SELFTEST" = altar-fill ]; then
    expect "the filled container (selftest: must fail)" "$ALTAR_AURA" "$AI_FILL_START"
else
    expect "the container after the cache filled" "$ALTAR_AURA" "$AI_EXPECT"
    expect "the cache stayed in the slot" "$SLOT" "naturesaura:aura_cache x1"
fi
echo "  altar at $AIX,$AIY,$AIZ: container $AI_FILL_START -> $ALTAR_AURA (the cache's $AI_CACHE_MAX capacity taken at 1000 a tick), area $AREA left it pulling nothing: BlockEntityNatureAltar aura-container branch as upstream"

echo "== AJ: a sneaking player's aura cache repairs the selected carried pickaxe, one damage for exactly 300 aura, and neither an unselected tool nor a released shift key moves anything =="
# The aura cache's own inventory tick (`ItemAuraCache.inventoryTick`): while
# the carrying player sneaks, the first carried rechargeable item answers
# (`Helper.makeRechargeProvider`; armour in any slot, tools only when the
# selected slot matches) and one damage point is repaired for exactly 300 aura
# (`Helper.rechargeAuraItem`). The companion carried item is
# `naturesaura:infused_iron_pickaxe`, a tool, so its capability needs the
# selected slot - which lets this phase prove both gates in one run.
AJX=3680
AJY=200
AJZ=40
AJ_CACHE_SLOT=3
AJ_TOOL_SLOT=5
stack_of() { # stack_of SLOT -- REPLY holds the whole-stack reply
    REPLY=$(ctl command "execute in minecraft:overworld run data get entity @e[type=minecraft:player,x=$AJX,y=$AJY,z=$AJZ,distance=..200,limit=1,sort=nearest] Inventory[{Slot:${1}b}]" 2>&1 || true)
    echo "  data get entity player Inventory[{Slot:${1}b}]: $REPLY" >&2
}
cache_amount_of() { # cache_amount_of -- AJ_CACHE holds the parsed aura_amount (empty when absent)
    stack_of "$AJ_CACHE_SLOT"
    AJ_CACHE=$(sed -n 's/.*aura_amount: \(-\{0,1\}[0-9][0-9]*\).*/\1/p' <<<"$REPLY" | head -1)
}
tool_damage_of() { # tool_damage_of -- AJ_DAMAGE holds the parsed damage (empty when absent)
    stack_of "$AJ_TOOL_SLOT"
    # The reply embeds the stack's NBT as JSON text, so a component key
    # arrives with escaped quotes: `{\"minecraft:damage\": 10}`.
    AJ_DAMAGE=$(sed -n 's/.*minecraft:damage[^0-9]*\([0-9][0-9]*\).*/\1/p' <<<"$REPLY" | head -1)
}
aj_give() { # aj_give -- a 600-aura cache and a damage-10 pickaxe in the two hotbar slots
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.$AJ_CACHE_SLOT with naturesaura:aura_cache[naturesaura:aura_data={aura_amount:600}]" >/dev/null
    ctl command "item replace entity @s hotbar.$AJ_TOOL_SLOT with naturesaura:infused_iron_pickaxe[minecraft:damage=10]" >/dev/null
    ctl wait 4 >/dev/null
}
ctl command "execute in minecraft:overworld run tp @s $((AJX - 2)).5 $AJY $AJZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((AJX - 8)) $((AJY - 1)) $((AJZ - 8)) $((AJX + 8)) $((AJY - 1)) $((AJZ + 8)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((AJX - 8)) $AJY $((AJZ - 8)) $((AJX + 8)) $((AJY + 5)) $((AJZ + 8)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
aj_give
ctl select $((AJ_TOOL_SLOT + 1)) >/dev/null
ctl wait 4 >/dev/null
cache_amount_of
expect "the cache's aura before any tick" "${AJ_CACHE:-absent}" 600
tool_damage_of
expect "the pickaxe's damage before any tick" "${AJ_DAMAGE:-absent}" 10
# The released shift key: the same stacks, the tool selected, twenty ticks.
ctl wait 20 >/dev/null
cache_amount_of
expect "the cache's aura with the shift key released" "${AJ_CACHE:-absent}" 600
tool_damage_of
expect "the pickaxe's damage with the shift key released" "${AJ_DAMAGE:-absent}" 10
# Held shift: two repairs (600 = 2 x 300) on the selected tool.
ctl key shift down >/dev/null
ctl wait 20 >/dev/null
cache_amount_of
tool_damage_of
ctl key shift up >/dev/null
AJ_SNEAK_CACHE=${AJ_CACHE:-absent}
AJ_SNEAK_DAMAGE=${AJ_DAMAGE:-absent}
if [ "$SELFTEST" = cache-item ]; then
    expect "the repaired tool (selftest: must fail)" "${AJ_DAMAGE:-absent}" 10
else
    expect "the cache's aura after two sneaking repairs" "${AJ_CACHE:-absent}" 0
    expect "the pickaxe's damage after two sneaking repairs" "${AJ_DAMAGE:-absent}" 8
fi
# The unselected tool: the cache is selected instead, shift held, twenty ticks.
aj_give
ctl select $((AJ_CACHE_SLOT + 1)) >/dev/null
ctl wait 4 >/dev/null
ctl key shift down >/dev/null
ctl wait 20 >/dev/null
cache_amount_of
tool_damage_of
ctl key shift up >/dev/null
expect "the cache's aura with the tool unselected" "${AJ_CACHE:-absent}" 600
expect "the pickaxe's damage with the tool unselected" "${AJ_DAMAGE:-absent}" 10
echo "  cache 600 -> $AJ_SNEAK_CACHE and pickaxe damage 10 -> $AJ_SNEAK_DAMAGE over the sneaking window (300 paid per repaired point), while the unselected tool kept damage 10 and the cache 600, and the released shift key moved nothing: ItemAuraCache.inventoryTick as upstream"

echo "== AK: the altar's catalyst recipes - a catalyst on a lower gold pillar admits them, and a plain block does not =="
# `BlockEntityNatureAltar.tick` reads a block stack from the four cells one
# above its lower gold pillars (altar ± (2, 1, ±2)) and `getRecipeForInput`
# admits a recipe only when its catalyst stands on one of them. The altar runs
# over a drained area, so its own container neither grows nor shrinks except by
# the recipe; it is set to a known amount, so the fall is exactly the recipe's
# aura.
AKX=3880
AKY=200
AKZ=40
ctl command "execute in minecraft:overworld run tp @s $((AKX - 2)).5 $AKY $AKZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((AKX - 8)) $((AKY - 1)) $((AKZ - 8)) $((AKX + 8)) $((AKY - 1)) $((AKZ + 8)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((AKX - 8)) $AKY $((AKZ - 8)) $((AKX + 8)) $((AKY + 5)) $((AKZ + 8)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
say "naturesaura altar-build $AKX $AKY $AKZ"
ctl wait 12 >/dev/null
AK_BUILT=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 "frame around" || true)
case "$AK_BUILT" in
    *"placed 48 blocks"*) ;;
    *) fail "the catalyst altar's frame was not built completely: ${AK_BUILT:-no reply}" ;;
esac
ctl command "execute in minecraft:overworld run setblock $AKX $AKY $AKZ naturesaura:nature_altar" >/dev/null
ctl wait 20 >/dev/null
altar "$AKX" "$AKY" "$AKZ"
expect "the catalyst altar's completeness" "$COMPLETE" 1
say "naturesaura drain $AKX $AKY $AKZ 1200000"
ctl wait 10 >/dev/null
aura "$AKX" "$AKY" "$AKZ" 20
[ "$AREA" -lt 0 ] || fail "the catalyst altar's area still holds $AREA aura, expected a deficit"
ak_catalyst() { # ak_catalyst BLOCK or "none" -- one catalyst cell, the others plain stone
    local x z
    for x in -2 2; do
        for z in -2 2; do
            ctl command "execute in minecraft:overworld run setblock $((AKX + x)) $((AKY + 1)) $((AKZ + z)) minecraft:stone" >/dev/null
        done
    done
    [ "$1" = none ] || ctl command "execute in minecraft:overworld run setblock $((AKX + 2)) $((AKY + 1)) $((AKZ - 2)) $1" >/dev/null
    ctl wait 4 >/dev/null
}
ak_slot() { # ak_slot ITEM COUNT -- put the stack in the altar's slot
    ctl command "execute in minecraft:overworld run item replace block $AKX $AKY $AKZ container.0 with $1 $2" >/dev/null
    ctl wait 6 >/dev/null
    altar "$AKX" "$AKY" "$AKZ"
    if [ "$SLOT" != "$1 x$2" ]; then
        # The pin's own container command, if the vanilla item command did
        # not reach the altar's mod container.
        ctl container "$AKX" "$AKY" "$AKZ" "$1" "$2" >/dev/null 2>&1 || true
        ctl wait 10 >/dev/null
    fi
}
ak_aura() { # ak_aura AMOUNT -- set the altar's own container
    say "naturesaura altar-aura $AKX $AKY $AKZ $1"
    ctl wait 6 >/dev/null
}
# The crushing catalyst: bone -> six bone meal for exactly 3,000 aura.
ak_catalyst naturesaura:crushing_catalyst
ak_aura 100000
ak_slot minecraft:bone 1
ctl wait 80 >/dev/null
altar "$AKX" "$AKY" "$AKZ"
if [ "$SELFTEST" = altar-catalyst ]; then
    expect "the crushing output (selftest: must fail)" "$SLOT" "minecraft:bone x1"
else
    expect "the crushing recipe's output" "$SLOT" "minecraft:bone_meal x6"
    expect "the crushing recipe's aura" "$ALTAR_AURA" 97000
fi
# The conversion catalyst: apple -> egg for exactly 5,000 aura.
ak_catalyst naturesaura:conversion_catalyst
ak_aura 100000
ak_slot minecraft:apple 1
ctl wait 90 >/dev/null
altar "$AKX" "$AKY" "$AKZ"
expect "the conversion recipe's output" "$SLOT" "minecraft:egg x1"
expect "the conversion recipe's aura" "$ALTAR_AURA" 95000
# The control: the same bone with plain stone on every pillar cell.
ak_catalyst none
ak_aura 100000
ak_slot minecraft:bone 1
ctl wait 80 >/dev/null
altar "$AKX" "$AKY" "$AKZ"
expect "the plain-stone control's slot" "$SLOT" "minecraft:bone x1"
expect "the plain-stone control's aura" "$ALTAR_AURA" 100000
echo "  altar at $AKX,$AKY,$AKZ: crushing catalyst made bone -> bone meal x6 for 3,000 aura, conversion catalyst made apple -> egg for 5,000, plain stone left the bone and the 100,000-aura container untouched: BlockEntityNatureAltar.getRecipeForInput as upstream"

echo "== AL: the altar's last two recipes - block into block for exactly their rounded per-tick totals =="
# The jar's two block-output rows (`infused_iron_block`, `tainted_gold_block`):
# catalyst-free, 700 and 2,625 ticks. Three -400,000 spots inside radius 20
# hold the pull area at -200,000 for the whole window (spread's 500,000 floor
# and balance's 100,000 floor never touch them), so the altar pulls nothing
# and its container moves only by the recipe: 700 x ceil(135000/700) = 135,100
# and 2,625 x ceil(27000/2625) = 28,875 - the rounded totals upstream really
# spends, not the recipes' raw aura.
ALX=3980
ALY=200
ALZ=40
ctl command "execute in minecraft:overworld run tp @s $((ALX - 2)).5 $ALY $ALZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((ALX - 8)) $((ALY - 1)) $((ALZ - 8)) $((ALX + 8)) $((ALY - 1)) $((ALZ + 8)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((ALX - 8)) $ALY $((ALZ - 8)) $((ALX + 8)) $((ALY + 5)) $((ALZ + 8)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
say "naturesaura altar-build $ALX $ALY $ALZ"
ctl wait 12 >/dev/null
AL_BUILT=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 "frame around" || true)
case "$AL_BUILT" in
    *"placed 48 blocks"*) ;;
    *) fail "the block altar's frame was not built completely: ${AL_BUILT:-no reply}" ;;
esac
# Drain before placing the altar: a running altar pulls 300 a tick from a
# positive area and moves the spot amounts the drains set (measured twice
# with the altar placed first: -411,400 and -410,800 against -400,000, even
# with its container held full). Without the altar block nothing pulls.
for off in "0 0" "4 0" "0 4"; do
    set -- $off
    say "naturesaura drain $((ALX + $1)) $ALY $((ALZ + $2)) 400000"
done
ctl wait 10 >/dev/null
ctl command "execute in minecraft:overworld run setblock $ALX $ALY $ALZ naturesaura:nature_altar" >/dev/null
ctl wait 20 >/dev/null
altar "$ALX" "$ALY" "$ALZ"
expect "the block altar's completeness" "$COMPLETE" 1
aura "$ALX" "$ALY" "$ALZ" 20
[ "$AREA" -lt 0 ] || fail "the block altar's area still holds $AREA aura, expected a deficit"
for off in "0 0" "4 0" "0 4"; do
    set -- $off
    spot "$((ALX + $1))" "$ALY" "$((ALZ + $2))"
    expect "the drain spot at +$1,+$2" "$SPOT" -400000
done
al_aura() { # al_aura AMOUNT -- set the altar's own container
    say "naturesaura altar-aura $ALX $ALY $ALZ $1"
    ctl wait 6 >/dev/null
}
al_slot() { # al_slot ITEM -- put one item in the altar's slot and read it back
    ctl command "execute in minecraft:overworld run item replace block $ALX $ALY $ALZ container.0 with $1 1" >/dev/null
    ctl wait 6 >/dev/null
    altar "$ALX" "$ALY" "$ALZ"
    if [ "$SLOT" != "$1 x1" ]; then
        ctl container "$ALX" "$ALY" "$ALZ" "$1" 1 >/dev/null 2>&1 || true
        ctl wait 10 >/dev/null
    fi
    expect "the altar's slot holds $1" "$SLOT" "$1 x1"
}
# Iron block -> infused iron block: 700 ticks, 193 a tick.
al_aura 200000
al_slot minecraft:iron_block
ctl wait 800 >/dev/null
altar "$ALX" "$ALY" "$ALZ"
AL_IRON_SLOT=$SLOT
AL_IRON_AURA=$ALTAR_AURA
if [ "$SELFTEST" = altar-block ]; then
    expect "the iron-block output (selftest: must fail)" "$SLOT" "minecraft:iron_block x1"
else
    expect "the iron-block recipe's output" "$SLOT" "naturesaura:infused_iron_block x1"
    expect "the iron-block recipe's aura" "$ALTAR_AURA" 64900
fi
# Gold block -> tainted gold block: 2,625 ticks, 11 a tick.
al_aura 100000
al_slot minecraft:gold_block
ctl wait 2720 >/dev/null
altar "$ALX" "$ALY" "$ALZ"
AL_GOLD_SLOT=$SLOT
AL_GOLD_AURA=$ALTAR_AURA
expect "the gold-block recipe's output" "$SLOT" "naturesaura:tainted_gold_block x1"
expect "the gold-block recipe's aura" "$ALTAR_AURA" 71125
# The control: an item with no altar recipe (plain stone is NOT one - it is the
# catalyst-free stone -> infused stone recipe's input) ticks through the same
# kind of window and produces nothing.
al_aura 50000
al_slot minecraft:dirt
ctl wait 100 >/dev/null
altar "$ALX" "$ALY" "$ALZ"
expect "the no-recipe control's slot" "$SLOT" "minecraft:dirt x1"
expect "the no-recipe control's aura" "$ALTAR_AURA" 50000
echo "  altar at $ALX,$ALY,$ALZ: iron block -> $AL_IRON_SLOT with the 200,000-aura container at $AL_IRON_AURA (700 x 193 = 135,100), gold block -> $AL_GOLD_SLOT (2,625 x 11 = 28,875, container 100,000 -> $AL_GOLD_AURA), and dirt left the 50,000-aura container untouched: BlockEntityNatureAltar.tick as upstream"

echo "== AM: the altar's gold_powder row - a carried gold leaf crushes into four gold powder =="
# The jar's gold_powder altar row (`gold_leaf` + crushing catalyst -> four
# gold powder, 2,000 aura over 20 ticks = exactly 100 a tick). The row has
# been in the table since the catalyst slice but unreachable: its input item
# was not carried, so no game could hold it. The altar runs over a drained
# area, so its container moves only by the recipe; it is set to a known
# amount, so the fall is exactly the recipe's aura.
AMX=4080
AMY=200
AMZ=40
ctl command "execute in minecraft:overworld run tp @s $((AMX - 2)).5 $AMY $AMZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((AMX - 8)) $((AMY - 1)) $((AMZ - 8)) $((AMX + 8)) $((AMY - 1)) $((AMZ + 8)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((AMX - 8)) $AMY $((AMZ - 8)) $((AMX + 8)) $((AMY + 5)) $((AMZ + 8)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
say "naturesaura altar-build $AMX $AMY $AMZ"
ctl wait 12 >/dev/null
AM_BUILT=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 "frame around" || true)
case "$AM_BUILT" in
    *"placed 48 blocks"*) ;;
    *) fail "the gold-powder altar's frame was not built completely: ${AM_BUILT:-no reply}" ;;
esac
ctl command "execute in minecraft:overworld run setblock $AMX $AMY $AMZ naturesaura:nature_altar" >/dev/null
ctl wait 20 >/dev/null
altar "$AMX" "$AMY" "$AMZ"
expect "the gold-powder altar's completeness" "$COMPLETE" 1
say "naturesaura drain $AMX $AMY $AMZ 1200000"
ctl wait 10 >/dev/null
aura "$AMX" "$AMY" "$AMZ" 20
[ "$AREA" -lt 0 ] || fail "the gold-powder altar's area still holds $AREA aura, expected a deficit"
am_catalyst() { # am_catalyst BLOCK or "none" -- one catalyst cell, the others plain stone
    local x z
    for x in -2 2; do
        for z in -2 2; do
            ctl command "execute in minecraft:overworld run setblock $((AMX + x)) $((AMY + 1)) $((AMZ + z)) minecraft:stone" >/dev/null
        done
    done
    [ "$1" = none ] || ctl command "execute in minecraft:overworld run setblock $((AMX + 2)) $((AMY + 1)) $((AMZ - 2)) $1" >/dev/null
    ctl wait 4 >/dev/null
}
am_slot() { # am_slot ITEM COUNT -- put the stack in the altar's slot and read it back
    ctl command "execute in minecraft:overworld run item replace block $AMX $AMY $AMZ container.0 with $1 $2" >/dev/null
    ctl wait 6 >/dev/null
    altar "$AMX" "$AMY" "$AMZ"
    if [ "$SLOT" != "$1 x$2" ]; then
        # The pin's own container command, if the vanilla item command did
        # not reach the altar's mod container.
        ctl container "$AMX" "$AMY" "$AMZ" "$1" "$2" >/dev/null 2>&1 || true
        ctl wait 10 >/dev/null
    fi
    expect "the altar's slot holds $1" "$SLOT" "$1 x$2"
}
am_aura() { # am_aura AMOUNT -- set the altar's own container
    say "naturesaura altar-aura $AMX $AMY $AMZ $1"
    ctl wait 6 >/dev/null
}
# gold leaf -> four gold powder: 20 ticks, 100 a tick.
am_catalyst naturesaura:crushing_catalyst
am_aura 10000
am_slot naturesaura:gold_leaf 1
ctl wait 30 >/dev/null
altar "$AMX" "$AMY" "$AMZ"
AM_SLOT=$SLOT
AM_AURA=$ALTAR_AURA
if [ "$SELFTEST" = altar-goldleaf ]; then
    expect "the gold-powder output (selftest: must fail)" "$SLOT" "naturesaura:gold_leaf x1"
else
    expect "the gold-powder recipe's output" "$SLOT" "naturesaura:gold_powder x4"
    expect "the gold-powder recipe's aura" "$ALTAR_AURA" 8000
fi
# The control: the same leaf with plain stone on every pillar cell.
am_catalyst none
am_aura 10000
am_slot naturesaura:gold_leaf 1
ctl wait 30 >/dev/null
altar "$AMX" "$AMY" "$AMZ"
expect "the plain-stone control's slot" "$SLOT" "naturesaura:gold_leaf x1"
expect "the plain-stone control's aura" "$ALTAR_AURA" 10000
echo "  altar at $AMX,$AMY,$AMZ: crushing catalyst made gold leaf -> $AM_SLOT for exactly 2,000 aura (20 x 100, container 10,000 -> $AM_AURA), and plain stone left the leaf and the 10,000-aura container untouched: BlockEntityNatureAltar.getRecipeForInput as upstream"

echo "== AN: the altar's breath row - an end-typed aura bottle converts into dragon breath =="
# The jar's breath row (`naturesaura:aura_bottle` carrying
# `naturesaura:aura_bottle_data` `{aura_type: "naturesaura:end"}` + conversion
# catalyst -> dragon breath, 20,000 aura over 80 ticks = exactly 250 a tick).
# The component is the row's whole predicate: an overworld-typed bottle is the
# control, run through the same window with the same catalyst, and must stay
# a bottle with the container untouched. With SHOT_DIR set (the hosted run)
# one frame of the altar is captured after each verdict for the vision read.
AOX=4180
AOY=200
AOZ=40
ctl command "execute in minecraft:overworld run tp @s $((AOX - 2)).5 $AOY $AOZ.5" >/dev/null
ctl wait 40
ctl command "execute in minecraft:overworld run fill $((AOX - 8)) $((AOY - 1)) $((AOZ - 8)) $((AOX + 8)) $((AOY - 1)) $((AOZ + 8)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((AOX - 8)) $AOY $((AOZ - 8)) $((AOX + 8)) $((AOY + 5)) $((AOZ + 8)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
say "naturesaura altar-build $AOX $AOY $AOZ"
ctl wait 12 >/dev/null
AO_BUILT=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 "frame around" || true)
case "$AO_BUILT" in
    *"placed 48 blocks"*) ;;
    *) fail "the breath altar's frame was not built completely: ${AO_BUILT:-no reply}" ;;
esac
ctl command "execute in minecraft:overworld run setblock $AOX $AOY $AOZ naturesaura:nature_altar" >/dev/null
ctl wait 20 >/dev/null
altar "$AOX" "$AOY" "$AOZ"
expect "the breath altar's completeness" "$COMPLETE" 1
say "naturesaura drain $AOX $AOY $AOZ 1200000"
ctl wait 10 >/dev/null
aura "$AOX" "$AOY" "$AOZ" 20
[ "$AREA" -lt 0 ] || fail "the breath altar's area still holds $AREA aura, expected a deficit"
ao_catalyst() { # ao_catalyst BLOCK -- one catalyst cell, the others plain stone
    local x z
    for x in -2 2; do
        for z in -2 2; do
            ctl command "execute in minecraft:overworld run setblock $((AOX + x)) $((AOY + 1)) $((AOZ + z)) minecraft:stone" >/dev/null
        done
    done
    ctl command "execute in minecraft:overworld run setblock $((AOX + 2)) $((AOY + 1)) $((AOZ - 2)) $1" >/dev/null
    ctl wait 4 >/dev/null
}
ao_slot() { # ao_slot ITEM READBACK -- one item (with components) in the altar's slot
    ctl command "execute in minecraft:overworld run item replace block $AOX $AOY $AOZ container.0 with $1 1" >/dev/null
    ctl wait 6 >/dev/null
    altar "$AOX" "$AOY" "$AOZ"
    expect "the altar's slot holds $2" "$SLOT" "$2 x1"
}
ao_aura() { # ao_aura AMOUNT -- set the altar's own container
    say "naturesaura altar-aura $AOX $AOY $AOZ $1"
    ctl wait 6 >/dev/null
}
shot() { # shot NAME -- one frame of the breath altar for the vision read
    # The hosted e2e exports SHOT_DIR (e2e-shots/); a local run without it
    # captures nothing. --offscreen still renders, so the frame is real.
    [ -n "${SHOT_DIR:-}" ] || return 0
    mkdir -p "$SHOT_DIR"
    ctl look-at-block "$AOX" "$AOY" "$AOZ" >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
    ctl screenshot "$SHOT_DIR/$1.png" >/dev/null \
        || echo "  screenshot $1 failed (recorded; no visual claim)" >&2
}
# The end-typed bottle -> dragon breath: 80 ticks, 250 a tick.
ao_catalyst naturesaura:conversion_catalyst
ao_aura 30000
ao_slot 'naturesaura:aura_bottle[naturesaura:aura_bottle_data={aura_type:"naturesaura:end"}]' naturesaura:aura_bottle
ctl wait 100 >/dev/null
altar "$AOX" "$AOY" "$AOZ"
AO_SLOT=$SLOT
AO_AURA=$ALTAR_AURA
if [ "$SELFTEST" = altar-breath ]; then
    expect "the breath output (selftest: must fail)" "$SLOT" "naturesaura:aura_bottle x1"
else
    expect "the breath recipe's output" "$SLOT" "minecraft:dragon_breath x1"
    expect "the breath recipe's aura" "$ALTAR_AURA" 10000
    shot an-breath-end-bottle
fi
# The control: an overworld-typed bottle is not the row's input.
ao_aura 10000
ao_slot 'naturesaura:aura_bottle[naturesaura:aura_bottle_data={aura_type:"naturesaura:overworld"}]' naturesaura:aura_bottle
ctl wait 100 >/dev/null
altar "$AOX" "$AOY" "$AOZ"
expect "the overworld-bottle control's slot" "$SLOT" "naturesaura:aura_bottle x1"
expect "the overworld-bottle control's aura" "$ALTAR_AURA" 10000
shot an-breath-overworld-control
echo "  altar at $AOX,$AOY,$AOZ: end-typed aura bottle -> $AO_SLOT for exactly 20,000 aura (80 x 250, container 30,000 -> $AO_AURA), and an overworld-typed bottle left the bottle and the 10,000-aura container untouched: BlockEntityNatureAltar.getRecipeForInput as upstream"

echo "== AP: golden leaves drive their stage, convert a leaf neighbour and drop gold leaf only at stage 3 =="
# `BlockGoldenLeaves`: a `LeavesBlock` with its own stage 0..3 and
# `randomTicks`. A random tick steps the stage up (0 -> 3) and, from stage 2,
# converts one `Direction.getRandom` neighbour that is a leaf and neither
# ancient nor golden; its loot is a 0.75 chance of the gold leaf gated on
# stage=3. The stage-0 leg is that gate's control: ten breaks drop nothing,
# so the stage-3 leg's at least one gold leaf in ten is the gate, not the
# chance (the chance would fail once in 0.25^10).
APX=4260
APY=200
APZ=40
ctl command "execute in minecraft:overworld run tp @s $((APX - 2)).5 $APY $APZ.5" >/dev/null
ctl wait 20 >/dev/null
ctl command "execute in minecraft:overworld run fill $((APX - 4)) $((APY - 1)) $((APZ - 4)) $((APX + 4)) $((APY - 1)) $((APZ + 4)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((APX - 4)) $APY $((APZ - 4)) $((APX + 4)) $((APY + 5)) $((APZ + 4)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
AP_OFFSETS=("-1 0 0" "1 0 0" "0 0 -1" "0 0 1" "0 -1 0" "0 1 0")
ap_block() { # ap_block X Y Z -- AP_STATE holds the parsed state string
    AP_STATE=$(ctl block "$1" "$2" "$3" | jq -r '.state // empty')
}
ap_stage() { # ap_stage -- AP_STAGE from AP_STATE (empty when absent)
    AP_STAGE=$(sed -n 's/.*stage=\([0-9]*\).*/\1/p' <<<"$AP_STATE")
}
# The drive leg: stage 0 -> 3 and one neighbour converted, at raised speed.
ctl command "gamerule random_tick_speed 0" >/dev/null
for offset in "${AP_OFFSETS[@]}"; do
    set -- $offset
    ctl command "execute in minecraft:overworld run setblock $((APX + $1)) $((APY + $2)) $((APZ + $3)) minecraft:oak_leaves[persistent=true]" >/dev/null
done
ctl command "execute in minecraft:overworld run setblock $APX $APY $APZ naturesaura:golden_leaves[stage=0,persistent=true]" >/dev/null
ctl wait 4 >/dev/null
ap_block "$APX" "$APY" "$APZ"
ap_stage
expect "the golden leaves' placed stage" "$AP_STAGE" 0
ctl command "gamerule random_tick_speed 1000" >/dev/null
AP_DRIVE=none
AP_CONVERTED=0
for _ in $(seq 1 60); do
    ctl wait 5 >/dev/null
    ap_block "$APX" "$APY" "$APZ"
    ap_stage
    AP_DRIVE=$AP_STAGE
    if [ "$AP_STAGE" = 3 ]; then
        AP_CONVERTED=$(for offset in "${AP_OFFSETS[@]}"; do
            set -- $offset
            ctl block $((APX + $1)) $((APY + $2)) $((APZ + $3)) | jq -r '.state // empty'
        done | grep -c '^naturesaura:golden_leaves' || true)
        if [ "$AP_CONVERTED" -ge 1 ]; then
            break
        fi
    fi
done
ctl command "gamerule random_tick_speed 0" >/dev/null
expect "the golden leaves' stage after the random-tick drive" "$AP_DRIVE" 3
[ "$AP_CONVERTED" -ge 1 ] || fail "no oak-leaf neighbour converted after the stage drive (stage=$AP_DRIVE)"
echo "  golden leaves at $APX,$APY,$APZ drove stage 0 -> $AP_DRIVE and converted $AP_CONVERTED oak-leaf neighbour(s) to naturesaura:golden_leaves within the bounded random-tick window"
# Clear the ring for the loot leg: `ctl break` aims at the block in front, and
# a ring left by the drive stands between the player and the target (measured
# red: the break could not reach 4260,200,40 behind its 4259 neighbour).
for offset in "${AP_OFFSETS[@]}"; do
    set -- $offset
    ctl command "execute in minecraft:overworld run setblock $((APX + $1)) $((APY + $2)) $((APZ + $3)) minecraft:air" >/dev/null
done
# The loot gate: stage 3 (0.75) drops at least one in ten breaks; stage 0 none.
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_axe 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
AP_DROPS3=0
for _ in $(seq 1 10); do
    # Air first: vanilla refuses a setblock to the state already there.
    ctl command "execute in minecraft:overworld run setblock $APX $APY $APZ minecraft:air" >/dev/null
    ctl command "execute in minecraft:overworld run setblock $APX $APY $APZ naturesaura:golden_leaves[stage=3,persistent=true]" >/dev/null
    ctl wait 2 >/dev/null
    reply=$(break_block "$APX" "$APY" "$APZ")
    n=$(jq -r '.drops["naturesaura:gold_leaf"] // 0' <<<"$reply")
    AP_DROPS3=$((AP_DROPS3 + n))
done
echo "  golden leaves stage 3: $AP_DROPS3 gold leaf in 10 breaks"
[ "$AP_DROPS3" -ge 1 ] || fail "stage-3 golden leaves dropped no gold leaf in ten breaks"
AP_DROPS0=0
for _ in $(seq 1 10); do
    ctl command "execute in minecraft:overworld run setblock $APX $APY $APZ minecraft:air" >/dev/null
    ctl command "execute in minecraft:overworld run setblock $APX $APY $APZ naturesaura:golden_leaves[stage=0,persistent=true]" >/dev/null
    ctl wait 2 >/dev/null
    reply=$(break_block "$APX" "$APY" "$APZ")
    n=$(jq -r '.drops["naturesaura:gold_leaf"] // 0' <<<"$reply")
    AP_DROPS0=$((AP_DROPS0 + n))
done
echo "  golden leaves stage 0: $AP_DROPS0 gold leaf in 10 breaks"
expect "the stage-0 golden leaves' gold leaf drops" "$AP_DROPS0" 0
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
# One frame of the patch for the vision read, in the same default leg.
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl command "execute in minecraft:overworld run setblock $APX $APY $APZ minecraft:air" >/dev/null
    ctl command "execute in minecraft:overworld run setblock $APX $APY $APZ naturesaura:golden_leaves[stage=3,persistent=true]" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:overworld run tp @s $((APX - 3)).5 $APY $APZ.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl look-at-block "$APX" "$APY" "$APZ" >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
    ctl screenshot "$SHOT_DIR/ap-golden-leaves.png" >/dev/null \
        || echo "  screenshot ap-golden-leaves failed (recorded; no visual claim)" >&2
fi
echo "  golden leaves at $APX,$APY,$APZ: stage 0 -> $AP_DRIVE on random ticks with $AP_CONVERTED neighbour(s) converted, and ten breaks dropped $AP_DROPS3 gold leaf at stage 3 vs $AP_DROPS0 at stage 0: BlockGoldenLeaves.randomTick and its block_state_property loot as upstream"

echo "== AQ: a gold fiber converts a clicked leaf into golden leaves and is spent =="
# `ItemGoldFiber.useOn` calls `BlockGoldenLeaves.convert` on the clicked
# block: a leaf in the merged minecraft:leaves tag that is neither ancient
# nor golden becomes golden leaves keeping its persistent (stage stays the
# block's default 0), and the use then shrinks the held stack by one. The
# copied distance is not asserted in game: vanilla's LeavesBlock tick
# recalculates it from the neighbours right after the write (a lone leaf
# settles at 7), in the Java mod and here alike - the unit test pins the
# copy itself. Stone is not a leaf: the click changes nothing and no fiber
# is spent. The count leg runs in survival because the pin's hand extract
# gives without losing any for a creative player (upstream shrinks the
# stack unconditionally - recorded deviation in notes.md).
AQX=4340
AQY=200
AQZ=40
ctl command "execute in minecraft:overworld run tp @s $((AQX - 2)).5 $AQY $AQZ.5" >/dev/null
ctl wait 20 >/dev/null
ctl command "execute in minecraft:overworld run fill $((AQX - 4)) $((AQY - 1)) $((AQZ - 4)) $((AQX + 8)) $((AQY - 1)) $((AQZ + 4)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((AQX - 4)) $AQY $((AQZ - 4)) $((AQX + 8)) $((AQY + 4)) $((AQZ + 4)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
aq_state() { # aq_state X Y Z -- AQ_STATE holds the parsed state string
    AQ_STATE=$(ctl block "$1" "$2" "$3" | jq -r '.state // empty')
}
aq_prop() { # aq_prop PROPERTY -- the state's value for it
    sed -n "s/.*[][,]$1=\([^],]*\).*/\1/p" <<<"$AQ_STATE"
}
aq_fibers() { # aq_fibers -- the carried gold fiber count
    ctl inventory | jq -r '.counts["naturesaura:gold_fiber"] // 0'
}
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
hold naturesaura:gold_fiber 2
ctl command "execute in minecraft:overworld run setblock $AQX $AQY $AQZ minecraft:oak_leaves[distance=5,persistent=true]" >/dev/null
ctl wait 6 >/dev/null
aq_state "$AQX" "$AQY" "$AQZ"
expect "the source oak leaves" "${AQ_STATE%%\[*}" minecraft:oak_leaves
click "$AQX" "$AQY" "$AQZ"
aq_state "$AQX" "$AQY" "$AQZ"
AQ_FIBERS=$(aq_fibers)
echo "  converted state: $AQ_STATE" >&2
if [ "$SELFTEST" = goldfiber ]; then
    expect "the gold-fiber converted leaf (selftest: must fail)" "${AQ_STATE%%\[*}" minecraft:oak_leaves
else
    expect "the gold-fiber converted leaf" "${AQ_STATE%%\[*}" naturesaura:golden_leaves
    expect "the converted persistent" "$(aq_prop persistent)" true
    expect "the converted stage" "$(aq_prop stage)" 0
    expect "the fibers after the conversion" "$AQ_FIBERS" 1
fi
# The control: stone is not a leaf, so nothing converts and nothing is spent.
hold naturesaura:gold_fiber 2
ctl command "execute in minecraft:overworld run setblock $((AQX + 6)) $AQY $AQZ minecraft:stone" >/dev/null
ctl wait 6 >/dev/null
click "$((AQX + 6))" "$AQY" "$AQZ"
aq_state "$((AQX + 6))" "$AQY" "$AQZ"
expect "the stone control's block" "${AQ_STATE%%\[*}" minecraft:stone
expect "the stone control's fibers" "$(aq_fibers)" 2
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
# One frame of the converted block for the vision read, in the same default leg.
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl command "execute in minecraft:overworld run tp @s $((AQX - 3)).5 $AQY $AQZ.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl look-at-block "$AQX" "$AQY" "$AQZ" >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
    ctl screenshot "$SHOT_DIR/aq-gold-fiber.png" >/dev/null \
        || echo "  screenshot aq-gold-fiber failed (recorded; no visual claim)" >&2
fi
echo "  gold fiber at $AQX,$AQY,$AQZ: clicked oak leaves -> $AQ_STATE (persistent copied, stage 0) with the fiber count 2 -> $AQ_FIBERS, and the stone control was left alone with its fibers kept: ItemGoldFiber.useOn -> BlockGoldenLeaves.convert as upstream"

echo "== AR: the gold powder wire connects only to itself, carries no signal and pops off without support =="
# `BlockGoldPowder` copies redstone wire's connection states, but
# `canConnectTo` is `blockState.getBlock() == this` and it implements no
# signal logic: a lever beside it neither draws a side nor powers a lamp
# through it. Its connections settle one server tick after a change (a block
# Part's host cannot read face sturdiness or collision shapes, so the Part
# queues and the tick drain computes - the nether grass decay's shape).
ARX=4440
ARY=200
ARZ=40
ctl command "execute in minecraft:overworld run tp @s $((ARX - 2)).5 $ARY $ARZ.5" >/dev/null
ctl wait 20 >/dev/null
ctl command "execute in minecraft:overworld run fill $((ARX - 4)) $((ARY - 1)) $((ARZ - 4)) $((ARX + 10)) $((ARY - 1)) $((ARZ + 4)) minecraft:dirt" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run fill $((ARX - 4)) $ARY $((ARZ - 4)) $((ARX + 10)) $((ARY + 6)) $((ARZ + 4)) minecraft:air" >/dev/null
ctl wait 6 >/dev/null
ar_name() { # ar_name X Y Z -- AR_NAME holds the parsed block id
    AR_NAME=$(ctl block "$1" "$2" "$3" | jq -r '.block // .name // empty' | sed 's/\[.*//')
}
ar_state() { # ar_state X Y Z -- AR_STATE holds the parsed state string
    AR_STATE=$(ctl block "$1" "$2" "$3" | jq -r '.state // empty')
}
ar_prop() { # ar_prop PROPERTY -- the state's value for it
    sed -n "s/.*[][,]$1=\([^],]*\).*/\1/p" <<<"$AR_STATE"
}
# One isolated wire on the floor: every side stays none.
ctl command "execute in minecraft:overworld run setblock $ARX $ARY $ARZ naturesaura:gold_powder" >/dev/null
ctl wait 10 >/dev/null
ar_state "$ARX" "$ARY" "$ARZ"
for side in north east south west; do
    expect "the isolated wire's $side" "$(ar_prop "$side")" none
done
# A second wire beside it: each draws a side toward the other.
ctl command "execute in minecraft:overworld run setblock $((ARX + 1)) $ARY $ARZ naturesaura:gold_powder" >/dev/null
ctl wait 10 >/dev/null
ar_state "$ARX" "$ARY" "$ARZ"
expect "the west wire's east" "$(ar_prop east)" side
ar_state "$((ARX + 1))" "$ARY" "$ARZ"
expect "the east wire's west" "$(ar_prop west)" side
# A powered lever beside the first wire and a lamp on the wire's other side:
# the lever is not the wire (no side is drawn toward it) and no signal crosses
# it (the lamp stays unlit).
ctl command "execute in minecraft:overworld run setblock $((ARX - 1)) $ARY $ARZ minecraft:lever[face=floor,facing=east,powered=true]" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((ARX + 2)) $ARY $ARZ minecraft:redstone_lamp[lit=false]" >/dev/null
ctl wait 10 >/dev/null
ar_state "$ARX" "$ARY" "$ARZ"
AR_LEVER_SIDE=$(ar_prop west)
ar_state "$((ARX + 2))" "$ARY" "$ARZ"
AR_LAMP=$(ar_prop lit)
if [ "$SELFTEST" = goldpowder ]; then
    expect "the wire's west toward the powered lever (selftest: must fail)" "$AR_LEVER_SIDE" side
else
    expect "the wire's west toward the powered lever" "$AR_LEVER_SIDE" none
    expect "the lamp beside the powered lever and the wire" "$AR_LAMP" false
fi
# Flipping the lever changes neither the wire's state nor the lamp.
ctl command "execute in minecraft:overworld run setblock $((ARX - 1)) $ARY $ARZ minecraft:lever[face=floor,facing=east,powered=false]" >/dev/null
ctl wait 10 >/dev/null
ar_state "$ARX" "$ARY" "$ARZ"
expect "the wire's west after flipping the lever" "$(ar_prop west)" none
ar_state "$((ARX + 2))" "$ARY" "$ARZ"
expect "the lamp after flipping the lever" "$(ar_prop lit)" false
# The up side: a wire above a full neighbour is reached with `up`. The stone
# and the wire above it stand first, then the beside wire, then a torch is set
# and removed above the beside wire: a direct neighbour change is what makes
# the wire recompute (a wire is not told about a diagonal neighbour -
# upstream's updateIndirectNeighbourShapes has no pin counterpart).
ctl command "execute in minecraft:overworld run setblock $((ARX + 5)) $ARY $ARZ minecraft:stone" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((ARX + 5)) $((ARY + 1)) $ARZ naturesaura:gold_powder" >/dev/null
ctl wait 6 >/dev/null
ar_state "$((ARX + 5))" "$((ARY + 1))" "$ARZ"
echo "  wire above the stone: $AR_STATE" >&2
ctl command "execute in minecraft:overworld run setblock $((ARX + 4)) $ARY $ARZ naturesaura:gold_powder" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((ARX + 4)) $((ARY + 1)) $ARZ minecraft:torch" >/dev/null
ctl command "execute in minecraft:overworld run setblock $((ARX + 4)) $((ARY + 1)) $ARZ minecraft:air" >/dev/null
ctl wait 10 >/dev/null
ar_state "$((ARX + 4))" "$ARY" "$ARZ"
echo "  up-leg state: $AR_STATE" >&2
expect "the wire's east over a full neighbour holding a wire above" "$(ar_prop east)" up
# The item places a wire whose sides are read at placement
# (`getStateForPlacement`); the drain writes them at the next tick.
ctl command "execute in minecraft:overworld run setblock $((ARX + 10)) $ARY $ARZ naturesaura:gold_powder" >/dev/null
ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run tp @s $((ARX + 7)).5 $ARY $ARZ.5" >/dev/null
ctl wait 10 >/dev/null
hold naturesaura:gold_powder 1
ctl place $((ARX + 9)) $ARY $ARZ >/dev/null
ctl wait 10 >/dev/null
ar_state "$((ARX + 9))" "$ARY" "$ARZ"
expect "the item-placed wire" "${AR_STATE%%\[*}" naturesaura:gold_powder
expect "the item-placed wire's east" "$(ar_prop east)" side
# A wire whose support goes pops off at the next tick.
ctl command "execute in minecraft:overworld run setblock $((ARX + 8)) $ARY $ARZ naturesaura:gold_powder" >/dev/null
ctl wait 10 >/dev/null
ar_name "$((ARX + 8))" "$ARY" "$ARZ"
expect "the supported wire" "$AR_NAME" naturesaura:gold_powder
ctl command "execute in minecraft:overworld run setblock $((ARX + 8)) $((ARY - 1)) $ARZ minecraft:air" >/dev/null
AR_POPPED=false
for _ in $(seq 1 20); do
    ctl wait 5 >/dev/null
    ar_name "$((ARX + 8))" "$ARY" "$ARZ"
    if [ "$AR_NAME" = minecraft:air ]; then
        AR_POPPED=true
        break
    fi
done
expect "the wire after its support was removed" "$AR_POPPED" true
echo "  gold powder at $ARX,$ARY,$ARZ: the isolated wire kept none on every side, two wires drew side toward each other, a powered lever beside the wire drew none and left the lamp unlit (flipped back: none, unlit), a wire above a full neighbour drew up, and a wire whose support was removed popped off: BlockGoldPowder's connection states and no signal, as upstream"
# One frame of the wire arrangement for the vision read, in the same leg.
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    # Neutral daylight for the frames. A night capture renders under the blue
    # moonlight lightmap, which lifts the blue channel and crushes the dust's
    # tinted g/b ratio below the parser's window (measured on run 51042606369:
    # strongest wire pixel (66, 55, 33), g/b 1.67, while the stone floor read
    # neutral elsewhere). Noon + clear weather make the lightmap white, so the
    # pixels are the tint itself.
    ctl command "execute in minecraft:overworld run time set noon" >/dev/null
    ctl command "execute in minecraft:overworld run weather clear" >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:overworld run tp @s $((ARX - 2)).5 $ARY $ARZ.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl look-at-block "$ARX" "$ARY" "$ARZ" >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
    ctl screenshot "$SHOT_DIR/ar-gold-powder.png" >/dev/null \
        || echo "  screenshot ar-gold-powder failed (recorded; no visual claim)" >&2
    # The wire's gold tint (`BlockGoldPowder.getBlockColor` -> 0xf4cb42): one
    # wire on a stone floor, seen from above in spectator (no hand, no fall).
    # The frame is parsed: the wire's pixels must carry the multiplier while
    # the stone stays neutral grey - the stone texture is greyscale, so a
    # tinted stone would show the channel gap the check refuses.
    ATGX=$((ARX + 20))
    ATGY=$ARY
    ATGZ=$ARZ
    ctl command "execute in minecraft:overworld run fill $((ATGX - 3)) $((ATGY - 1)) $((ATGZ - 3)) $((ATGX + 3)) $((ATGY - 1)) $((ATGZ + 3)) minecraft:stone" >/dev/null
    ctl command "execute in minecraft:overworld run fill $((ATGX - 3)) $ATGY $((ATGZ - 3)) $((ATGX + 3)) $((ATGY + 5)) $((ATGZ + 3)) minecraft:air" >/dev/null
    ctl command "execute in minecraft:overworld run setblock $ATGX $ATGY $ATGZ naturesaura:gold_powder" >/dev/null
    ctl command "execute in minecraft:overworld run gamemode spectator @s" >/dev/null
    ctl command "execute in minecraft:overworld run tp @s $((ATGX - 2)).5 $((ATGY + 2)) $((ATGZ)).5" >/dev/null
    ctl wait 10 >/dev/null
    ctl look-at-block "$ATGX" "$ATGY" "$ATGZ" >/dev/null 2>&1 || true
    ctl wait 10 >/dev/null
    ctl screenshot "$SHOT_DIR/ar-gold-tint.png" >/dev/null \
        || echo "  screenshot ar-gold-tint failed (recorded; no visual claim)" >&2
    ctl command "execute in minecraft:overworld run gamemode creative @s" >/dev/null
    if [ -f "$SHOT_DIR/ar-gold-tint.png" ]; then
        if [ "$SELFTEST" = goldtint ]; then
            # The inversion: the tinted wire must NOT count as gold. It does,
            # so the check exits 1; the marker tells the hosted leg why.
            if python3 "$PORT/tools/check_gold_tint.py" "$SHOT_DIR/ar-gold-tint.png" no-gold; then
                fail "the wire pixel assertion (selftest: must fail) found no gold to invert"
            fi
            fail "the wire pixel assertion inverted (selftest: must fail): the wire is gold"
        else
            python3 "$PORT/tools/check_gold_tint.py" "$SHOT_DIR/ar-gold-tint.png" gold \
                || fail "the wire's pixel does not carry the gold multiplier"
        fi
    fi
fi

echo "== AS: the aura bottle fills from the area, empties in the window and vacuums a debt; the dispenser fills one too =="
# `ItemAuraBottle.create` (the fill family): the radius-30 area is the aura
# source.
#   area >= 100,000  -> naturesaura:aura_bottle typed with the dimension's
#                       aura type, draining exactly 20,000 from the fullest spot
#   area <= -100,000 -> naturesaura:vacuum_bottle
#   between          -> nothing
# Triggers: the rebottling bottle's right-click in air (legs 1-3) and the empty
# bottle's dispenser behaviour (leg 5). The altar's own 500,000-aura container
# is NOT the source (`ItemAuraBottle` reads the chunk spots), so its parsed
# value is the differential in leg 4: unchanged across a fill.
ASX=4600
ASY=200
ASZ=40
ctl command "execute in minecraft:overworld run tp @s $ASX.5 $ASY $ASZ.5" >/dev/null
ctl wait 20
ctl command "execute in minecraft:overworld run fill $((ASX - 6)) $((ASY - 1)) $((ASZ - 6)) $((ASX + 6)) $((ASY - 1)) $((ASZ + 6)) minecraft:dirt" >/dev/null
ctl command "execute in minecraft:overworld run fill $((ASX - 6)) $ASY $((ASZ - 6)) $((ASX + 6)) $((ASY + 5)) $((ASZ + 6)) minecraft:air" >/dev/null
ctl wait 6
aura "$ASX" "$ASY" "$ASZ" 30
expect "the bottle site's fresh area" "$AREA" 1000000
as_counts() { # as_counts ITEM -- the inventory count of one item id
    ctl inventory | jq -r --arg i "$1" '.counts[$i] // 0'
}
as_read() { # as_read -- AS_TYPE/AS_BOTTLES from the inventory's bottle component
    local reply
    reply=$(ctl command "data get entity @s Inventory" | jq -r '.chat[]')
    echo "  data get entity @s Inventory: $reply" >&2
    # SNBT prints `key: value`, so the colon may carry a space.
    AS_TYPE=$(grep -o 'aura_type:[ ]*"[^"]*"' <<<"$reply" | head -1 | sed 's/aura_type:[ ]*"\(.*\)"/\1/' || true)
    AS_BOTTLES=$(grep -o 'id:[ ]*"naturesaura:aura_bottle"' <<<"$reply" | wc -l || true)
}
# Leg 1: a rich area fills a typed bottle and drains exactly 20,000.
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
hold naturesaura:bottle_two_the_rebottling 2
ctl look 0 -90 >/dev/null
ctl use-item
ctl wait 5
expect "the rebottling bottles left" "$(as_counts naturesaura:bottle_two_the_rebottling)" 1
expect "the aura bottles after one fill" "$(as_counts naturesaura:aura_bottle)" 1
as_read
expect "the filled bottle count in the inventory NBT" "$AS_BOTTLES" 1
if [ "$SELFTEST" = aura-bottle ]; then
    expect "the aura bottle's type (selftest: must fail)" "$AS_TYPE" "naturesaura:end"
else
    expect "the aura bottle's type" "$AS_TYPE" "naturesaura:overworld"
fi
spot "$ASX" "$ASY" "$ASZ"
expect "the spot the fill drained" "$SPOT" -20000
aura "$ASX" "$ASY" "$ASZ" 30
expect "the area after one fill" "$AREA" 980000
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl open-inventory >/dev/null 2>&1 || true
    ctl wait 4
    ctl screenshot "$SHOT_DIR/as-aura-bottle.png" >/dev/null \
        || echo "  screenshot as-aura-bottle failed (recorded; no visual claim)" >&2
    ctl close >/dev/null 2>&1 || true
    ctl wait 2
fi
# Leg 2: the area tuned into (-100,000, 100,000) fills nothing.
say "naturesaura drain $ASX $ASY $ASZ 980000"
ctl wait 10
aura "$ASX" "$ASY" "$ASZ" 30
expect "the area tuned into the empty window" "$AREA" 0
hold naturesaura:bottle_two_the_rebottling 1
ctl use-item
ctl wait 5
expect "the rebottling bottle in the empty window" "$(as_counts naturesaura:bottle_two_the_rebottling)" 1
expect "the aura bottles in the empty window" "$(as_counts naturesaura:aura_bottle)" 1
# Leg 3: a deep debt gives the vacuum bottle, with no aura drained.
say "naturesaura drain $ASX $ASY $ASZ 200000"
ctl wait 10
aura "$ASX" "$ASY" "$ASZ" 30
expect "the area tuned into the vacuum range" "$AREA" -200000
hold naturesaura:bottle_two_the_rebottling 1
ctl use-item
ctl wait 5
expect "the rebottling bottle after the vacuum fill" "$(as_counts naturesaura:bottle_two_the_rebottling)" 0
expect "the vacuum bottles after one vacuum fill" "$(as_counts naturesaura:vacuum_bottle)" 1
# The area, not one spot's share: spread redistributes any spot past its floor
# within the conserved area (its own phase records that), so only the area
# proves the vacuum branch drained nothing.
aura "$ASX" "$ASY" "$ASZ" 30
expect "the area after the vacuum fill (no drain)" "$AREA" -200000
# Leg 4: the altar's own container is not the source. A complete altar at the
# site (its area is negative now, so its tick pulls nothing) keeps its parsed
# 10,000-aura container across one vacuum fill.
ctl command "execute in minecraft:overworld run tp @s $((ASX - 2)).5 $ASY $ASZ.5" >/dev/null
ctl wait 20
ctl command "execute in minecraft:overworld run fill $((ASX - 8)) $((ASY - 1)) $((ASZ - 8)) $((ASX + 8)) $((ASY - 1)) $((ASZ + 8)) minecraft:dirt" >/dev/null
ctl wait 6
ctl command "execute in minecraft:overworld run fill $((ASX - 8)) $ASY $((ASZ - 8)) $((ASX + 8)) $((ASY + 5)) $((ASZ + 8)) minecraft:air" >/dev/null
ctl wait 6
say "naturesaura altar-build $ASX $ASY $ASZ"
ctl wait 12
ctl command "execute in minecraft:overworld run setblock $ASX $ASY $ASZ naturesaura:nature_altar" >/dev/null
ctl wait 20
say "naturesaura altar-aura $ASX $ASY $ASZ 10000"
ctl wait 8
altar "$ASX" "$ASY" "$ASZ"
expect "the altar's completeness" "$COMPLETE" 1
expect "the altar's container before the bottle" "$ALTAR_AURA" 10000
ctl command "clear @s" >/dev/null
hold naturesaura:bottle_two_the_rebottling 1
ctl use-item
ctl wait 5
expect "the vacuum bottles after the altar's fill" "$(as_counts naturesaura:vacuum_bottle)" 1
altar "$ASX" "$ASY" "$ASZ"
expect "the altar's container after the bottle (unchanged)" "$ALTAR_AURA" 10000
# Leg 5: the empty bottle's dispenser behaviour at a fresh area (60 blocks out,
# outside every tuned spot's radius 30).
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ADX=$((ASX + 60))
ADY=$ASY
ADZ=$ASZ
ctl command "execute in minecraft:overworld run tp @s $((ADX + 2)).5 $ADY $ADZ.5" >/dev/null
ctl wait 10
ctl command "execute in minecraft:overworld run fill $((ADX - 3)) $((ADY - 1)) $((ADZ - 3)) $((ADX + 3)) $((ADY - 1)) $((ADZ + 3)) minecraft:dirt" >/dev/null
ctl command "execute in minecraft:overworld run fill $((ADX - 3)) $ADY $((ADZ - 3)) $((ADX + 3)) $((ADY + 4)) $((ADZ + 3)) minecraft:air" >/dev/null
ctl command "execute in minecraft:overworld run setblock $ADX $ADY $ADZ minecraft:dispenser[facing=up]" >/dev/null
ctl command "execute in minecraft:overworld run item replace block $ADX $ADY $ADZ container.0 with minecraft:glass_bottle 1" >/dev/null
ctl wait 6
ctl command "execute in minecraft:overworld run setblock $((ADX + 1)) $ADY $ADZ minecraft:redstone_block" >/dev/null
ctl wait 10
ctl command "execute in minecraft:overworld run tp @s $ADX.5 $((ADY + 1)) $ADZ.5" >/dev/null
ctl wait 12
expect "the dispensed aura bottle" "$(as_counts naturesaura:aura_bottle)" 1
as_read
expect "the dispenser bottle's type" "$AS_TYPE" "naturesaura:overworld"
spot "$ADX" "$((ADY + 1))" "$ADZ"
expect "the spot the dispenser filled from" "$SPOT" -20000
echo "  aura bottle at $ASX,$ASY,$ASZ: a rich area gave a naturesaura:overworld bottle for exactly 20,000 drained (spot 0 -> -20000), an area tuned to 0 gave nothing, a -200,000 area gave naturesaura:vacuum_bottle with no drain, a complete altar's parsed 10,000-aura container stayed 10,000 across the fill, and a dispenser of empty glass bottles dispensed a typed bottle: ItemAuraBottle.create as upstream"
ctl command "gamemode creative @s" >/dev/null

echo "== AT: the aura bottle's overlay is tinted the dimension's aura type, the body stays untinted =="
# `ItemAuraBottle.getItemColor`: `tintIndex > 0 ? ARGB32.opaque(type.getColor()) : 0xFFFFFFFF`.
# The carried item model's `layer0` is the bottle body (untinted white) and
# `layer1` the near-white overlay, coloured by the registered tint source at
# tints index 1 (`NaturesAuraAPI`: overworld 0x89cc37, nether 0x871c0c, end
# 0x302624, other 0x2fa8a0). Both bottles sit on the open inventory's bottom
# row: overworld at hotbar.0 (left), end at hotbar.8 (right, differential).
ATX=$ASX
ATY=$ASY
ATZ=$ASZ
ctl command "execute in minecraft:overworld run tp @s $ATX.5 $ATY $ATZ.5" >/dev/null
ctl wait 10 >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl select 5 >/dev/null
ctl command "item replace entity @s hotbar.0 with naturesaura:aura_bottle[naturesaura:aura_bottle_data={aura_type:\"naturesaura:overworld\"}] 1" >/dev/null
ctl command "item replace entity @s hotbar.8 with naturesaura:aura_bottle[naturesaura:aura_bottle_data={aura_type:\"naturesaura:end\"}] 1" >/dev/null
ctl wait 6 >/dev/null
at_reply=$(ctl command "data get entity @s Inventory" | jq -r '.chat[]')
echo "  data get entity @s Inventory: $at_reply" >&2
expect "the overworld-typed bottle in the inventory NBT" "$(grep -c 'aura_type:[ ]*"naturesaura:overworld"' <<<"$at_reply" || true)" 1
expect "the end-typed bottle in the inventory NBT" "$(grep -c 'aura_type:[ ]*"naturesaura:end"' <<<"$at_reply" || true)" 1
ctl look 0 -90 >/dev/null
ctl wait 6 >/dev/null
if [ -n "${SHOT_DIR:-}" ]; then
    mkdir -p "$SHOT_DIR"
    ctl open-inventory >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    [ "$(ctl screen | jq -r '.screen')" = inventory ] \
        || fail "open-inventory did not open the inventory for the bottle tint frame"
    ctl screenshot "$SHOT_DIR/at-bottle-tint.png" >/dev/null \
        || echo "  screenshot at-bottle-tint failed (recorded; no visual claim)" >&2
    if [ ! -f "$SHOT_DIR/at-bottle-tint.png" ]; then
        fail "the bottle tint screenshot was not written"
    fi
    if [ "$SELFTEST" = bottletint ]; then
        if python3 "$PORT/tools/check_bottle_tint.py" "$SHOT_DIR/at-bottle-tint.png" no-green; then
            fail "the aura bottle pixel assertion (selftest: must fail) found no green overlay to invert"
        fi
        fail "the aura bottle pixel assertion inverted (selftest: must fail): the overworld bottle's overlay is green"
    else
        python3 "$PORT/tools/check_bottle_tint.py" "$SHOT_DIR/at-bottle-tint.png" green \
            || fail "the aura bottle's overlay pixels do not carry the overworld green tint"
    fi
    ctl close >/dev/null 2>&1 || true
    ctl wait 2 >/dev/null
fi
ctl command "clear @s" >/dev/null
ctl command "gamemode creative @s" >/dev/null
echo "  aura bottle tint at $ATX,$ATY,$ATZ: the overworld-typed bottle's overlay layer is the green 0x89cc37 tint over its untinted white body while the end-typed bottle's overlay has no green: ItemAuraBottle.getItemColor as upstream"

echo "PASS: a bloom stores exactly 150,000 aura once, an altar outside its multiblock and an altar in an area with no aura transmute nothing, the complete altar turns an iron ingot into infused iron while the area and its container account for exactly the recipe's 15,040 aura, all five carried recipes craft their declared id and count in a real table with the grid emptied and the distinctive ingredient consumed while two wrong-ingredient controls craft nothing, the load log has no rejected ingredient, all twenty-seven carried items read back, all fourteen carried blocks place and drop per their loot tables with a vanilla stone as the drop differential, unknown ids are refused, a drained spot turns grass into coarse dirt while an undrained spot leaves it grass, the same spot turns runtime-tagged leaves into naturesaura:decayed_leaves while undrained leaves stay vanilla, stone at a drained spot stays stone, and the moss generator generates exactly 5,000 aura per stripped mossy block below the 2,000,000 radius-35 cap, converts without generating at the cap, and generates past the cap with a generator limit remover below it, and the flower generator consumes a fresh poppy for exactly 25,000 aura at the tuned 1,975,000 area, consumes a second poppy without generating at the 2,000,000 cap, and generates its diminished 24,000 past the cap with a generator limit remover below it, and the oak generator downgrades a fancy oak growth to plain oak and generates exactly 100,000 aura for its log at the tuned 1,900,000 area, generates nothing for fifteen growths at the 2,000,000 cap, and generates its 100,000 past the cap with a generator limit remover below it, the grown trees standing throughout, and plant boost bonemeals the sapling on a 600,000 spot (radius-30 area 1,600,000) into an oak log for exactly 3,500 aura per charged pass while the sapling 100 blocks east at spot 0 stays a sapling, and nether decay degrades the glowstone on a drained Nether spot (spot -2,500,000, radius-50 area -1,500,000) to netherrack within one effect second while the glowstone 100 blocks east at spot 0 stays glowstone, and balance moves exactly spot/50 from a rich spot into the deepest debt in its radius-80 area while conserving the area's aura and leaving a sub-100,000 control spot untouched, and spread moves exactly 72% (432,000) out of a 600,000 spot whose radius-25 area deviates by 1,000,000 into its offset spots within one effect second while conserving the radius-25 area and leaving a 400,000 control below its floor untouched, and breathless gives the cow inside a -2,500,000 spot's radius-50 box (area -1,500,000, dist 30) 300 ticks of naturesaura:breathless at amplifier 0 every 100 ticks while the cow 100 blocks east at spot 0 carries none, and explosion destroys the floor cells at and beside a lone -29,000,000 spot's column (radius-85 area -28,000,000 at the gate: chance 0, strength 5, dist 100) within one 40-tick boundary while the patch 200 blocks east at spot 0 stays dirt, and anger sets the wolf inside a -2,500,000 spot's radius-50 box (area -1,500,000, dist 30) on the player — its parsed angry_at is exactly the pin's player reference UUID — while the wolf 100 blocks east at spot 0 carries none, and replenishing drains the ancient leaves on a -2,500,000 Overworld spot passively by exactly 500 aura into the spot within one effect second (radius-25 area 100,000 after the drain, held there by twenty sub-balance partner spots against spread) while the leaves 100 blocks east at spot 0 keep their full 2,000-aura container, and cache recharge stores exactly 6,400 aura (ceil(1600000/250/1)) into the player's aura cache within one effect second at a lone 600,000 spot whose radius-20 area is 1,600,000 while the player stands inside the box inflated by 15, draining the same from the spot, and gains the cache nothing while the player stands 100 blocks east at spot 0, and a plant_boost powder of count 30 placed over a sapling on a 600,000 spot (radius-30 area 1,600,000) keeps that sapling a sapling and its spot at exactly 600,000 through charged passes while the equal sapling 100 blocks east grows and drains multiples of 3,500 (retrieval by hitting the inhibitor is blocked at this pin: no local-player attack targeting for general entities, asserted by the swing changing nothing), and an aged egg (Age 3000, half its lifespan) under an active animal powder hatches into a baby chicken — first parsed Age in the just-hatched band under its exact -24,000 spawn age, baby:true — for exactly 2,000 aura drained from the fullest spot in radius 35 (spot 600,000 -> 598,000) with the egg count falling by exactly one, while the same egg stayed unhatched through a powder-free 200-tick boundary and its control twin 100 blocks east kept its count at spot 0, and ore spawn turns the stone in a tuned spot's cell (radius-30 area 2,200,000, count 3) under an active ore_spawn powder into the first member of a weighted c:ores tag family within one 40-tick boundary — parsed block id asserted against the carried tag files as the oracle, the main spot falling by exactly that family's (20000 - 2*weight) * 2 drain — while the same stone through a powder-free boundary and the stone 100 blocks east at spot 0 both stay minecraft:stone, and ore spawn's nether branch turns the netherrack in a tuned Nether spot's cell (radius-30 area 2,200,000, count 3) under an active ore_spawn powder into the first member of a weighted nether c:ores tag family within one 40-tick boundary — parsed block id asserted against the carried nether tag files as the oracle, the main spot falling by exactly that family's (20000 - 2*weight) * 2 drain — while the same netherrack through a powder-free boundary and the netherrack 100 blocks east at spot 0 both stay minecraft:netherrack, and grass death turns nether grass into netherrack within one effect second at a drained Nether spot (spot -2,500,000, radius-50 area -1,500,000) while the nether grass 100 blocks east at spot 0 stays nether grass, and nether-grass growth turns the open-topped netherrack on a 600,000 Nether spot (radius-30 area 1,600,000) into naturesaura:nether_grass within one 40-tick boundary for exactly 500 drained, while the same cell under stone (face-sturdy-down) stays minecraft:netherrack, under an active nether_grass powder stays minecraft:netherrack with no drain either time, and the netherrack 100 blocks east at spot 0 stays minecraft:netherrack, and a covered nether grass decays to minecraft:netherrack on a random tick at random_tick_speed 1000 in a loaded Nether chunk within a 300-tick window while its open twin stays naturesaura:nether_grass, and bone meal on an open nether grass is consumed exactly and spreads grass blocks above it and its neighbour within bounded uses while a covered twin refuses the meal and spreads nothing, and a decayed leaves vanishes to minecraft:air on a random tick at random_tick_speed 1000 within a 300-tick window while its twin stays naturesaura:decayed_leaves, and an ancient leaves drained to a parsed-empty container by replenishing becomes naturesaura:decayed_leaves on its random tick while its full twin stays naturesaura:ancient_leaves, and an altar over a drained area fills an aura cache in its slot at 1000 aura a tick from its own 401,000-aura container until the cache holds its full 400,000 capacity, keeping exactly the 1,000 that did not fit, and a sneaking player's aura cache repairs the selected carried pickaxe by exactly one damage point for exactly 300 aura (twice, until empty) while an unselected pickaxe and a released shift key repair nothing, and the altar's four catalyst cells admit the jar's catalyst recipes: a crushing catalyst on a lower gold pillar turned bone into six bone meal for exactly 3,000 aura and a conversion catalyst turned an apple into an egg for exactly 5,000, while plain stone on every cell left the bone and the 100,000-aura container untouched, and the altar's two block recipes turned an iron block into an infused iron block and a gold block into a tainted gold block, spending exactly their rounded per-tick totals (700 x 193 = 135,100 and 2,625 x 11 = 28,875) while dirt in the slot left the container untouched, and the altar's gold_powder row turned a carried gold leaf into four gold powder for exactly 2,000 aura (20 x 100) while plain stone left the leaf and the 10,000-aura container untouched, and the altar's breath row turned an end-typed aura bottle into dragon breath for exactly 20,000 aura (80 x 250) while an overworld-typed bottle in the same place was left untouched, and the golden leaves stepped stage 0 -> 3 on random ticks at raised speed and converted an oak-leaf neighbour to naturesaura:golden_leaves, and ten stage-3 breaks dropped a gold leaf (the 0.75 loot) while ten stage-0 breaks dropped none, and a gold fiber turned a clicked oak leaves block into naturesaura:golden_leaves keeping its persistent at stage 0 while spending exactly one fiber, and left stone alone without spending one, and the gold powder wire kept none on every side when isolated, drew side between two adjacent wires, drew none toward a powered lever while the lamp beside the wire stayed unlit (and unlit after the lever flipped back), drew up above a full neighbour holding a wire, and popped off when its support was removed, and the aura bottle filled from a rich area for exactly 20,000 drained while an empty-window area gave nothing and a debt gave a vacuum bottle with no drain, the complete altar's own container unchanged across the fill, and a dispenser of empty glass bottles dispensed a typed bottle, and the aura bottle's overlay layer carried the overworld green tint 0x89cc37 over an untinted body while the end-typed bottle's overlay had no green"
