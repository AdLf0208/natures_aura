# Nature's Aura — port notes (slice 1 · slice 2)

**Mod:** Nature's Aura (`naturesaura`) 41.10, by Ellpeck, MIT.
**Class / tier:** `content` / `deep` — but slice 1 is the **logic** shape of it:
one aura/ritual loop with its natural source, no menu, no screen, no fluids, no
energy.
**Approach** (`horizon/docs/modpacks.md`): an **agent port** of the behaviour
(`runtime.rs` + glue) with a **carry-over** of the slice's assets and data
(`content/`, script-generated from the jar).
**Licence:** MIT read from the jar (`META-INF/neoforge.mods.toml`), **rank 0**;
local-only until the maintainer's approval (ARCHITECTURE.md §8).
**Pin:** Horizon nightly **`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`** (slice 2,
2026-11-21; slice 1 and the SDK migration ran at `0b14f8acfd97fa2c750e42795249dcc981178ca4`),
horizon-mixins **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, launcher 0.2.92; Minecraft 26.3.
Before the migration (2026-11-18) the campaign pin was
`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9` / mixins `5a64af938ec86b00d53d16a408aabc0038fb3e57`.
**Jar:** `ports/_shared/licence-cache/NaturesAura-41.10.jar`, SHA-1
`58e4f9a07e5320432d11aaa3d876337edeeeb8db` (the pack record's), **kept**.
**Upstream:** tag `41.10` = `70b93d37037f3559312834f0f42e824431090b64`; the
analysis clone was `/tmp/opencode/naturesaura-upstream` (not shipped).

**Format: the SDK package (2026-11-18).** This port was migrated from the retired
`.hnmod` container to the flat SDK package — one `naturesaura.hmod` carrying
`horizon-mod.toml`, `Cargo.toml`, `src/lib.rs` (one `impl Hooks` plus three Parts),
`src/runtime.rs`, `assets/` and `data/`. See
[`## Migration to the SDK format`](#migration-to-the-sdk-format) for the file map,
the hook table and every trap. `src/runtime.rs` was byte-identical to the retired
`mixins/naturesaura/runtime.rs` (sha256
`fa7273e5d8a238447f93fb43f5ef7df094941e44a78d1dc1c3412d0f6029a393`) at migration; the
2026-11-18 review fixes added `may_inspect` and `transfer_is_complete` (sha256
`0a11dfcc402170321a317421f7eaaebc5f0fd96f76799ba71bd8d489a35dc08d`, the same inside the
package).

## Slice 2 (2026-11-21) — the carried recipes, and the 1.21.1 dialect they arrived in

**Version 0.2.2**: 54,908 B, sha256 `be31234c0485c8873071b0a4ff2f1568dc23bbc3a35a96a1140fe61d8d978143`,
62 entries, no `Cargo.lock`. Pin **`0a875da`** / mixins `e59da909…`, launcher 0.2.92.
`src/runtime.rs` is unchanged (`0a11dfcc402170321a317421f7eaaebc5f0fd96f76799ba71bd8d489a35dc08d`,
the same inside the package); this slice is content, its proof, and the carry tool that made it.

### Why this slice

`FINDINGS.md` §3 carries "the two crafting recipes that make the multiblock's gold
bricks reachable from vanilla (`gold_fiber` from gold nuggets + short grass + leaves,
`gold_brick` from stone bricks + gold fiber)". The parity rule (2026-11-20) says a
carried recipe that is never crafted is dead data, and neither recipe had ever been
crafted. This is the **data half** of a `deep`-tier port: no hook, no machine, no
renderer, no new API — exactly the shape the tier allows for carried content.

### The defect: a carry error, not an upstream defect

The Java mod is correct (its 1.21.1 JSON is what 1.21.1 expects). The **carry
pipeline** was not: `tools/assemble_content.py`'s `upgrade_recipe` rewrote a shaped
recipe's `key` from the 1.21.1 object form (`{"item": …}` / `{"tag": …}`) to 26.3's
bare strings, but its shapeless branch turned only `{"tag": …}` into `"#tag"` and
left `{"item": …}` untouched:

```python
recipe["ingredients"] = [
    f"#{value['tag']}" if isinstance(value, dict) and "tag" in value else value
    for value in ingredients
]
```

So `data/naturesaura/recipe/gold_brick.json` shipped — and 0.2.0/0.2.1 delivered — in
the 1.21.1 dialect. 26.3 refuses that ingredient at load and the recipe returns
nothing, silently: `cargo horizon-mod check`, `fits` and all 21 unit tests are green
on the dead recipe. Same class as the `mekanism`, `modularrouters` and `xnet` fixes of
2026-11-21.

### Red, before the fix (verbatim)

Static, on the delivered 0.2.1 package (`evidence/naturesaura/data-shape-red.log`):

```
$ python3 ports/naturesaura/tools/data_shape.py naturesaura.hmod
  FAIL naturesaura.hmod:data/naturesaura/recipe/gold_brick.json: minecraft:crafting_shapeless ingredient(s) in the 1.21.1 object form: {"item": "minecraft:stone_bricks"}, {"item": "naturesaura:gold_fiber"}
  ok   naturesaura.hmod:data/naturesaura/loot_table/blocks/aura_bloom.json: loot pool uses the 26.3 condition form
  ...
EXIT:1
```

In game, on a launcher-built game carrying the pre-fix tree
(`evidence/naturesaura-e2e/e2e-red.log`, EXIT:1):

```
== G: the two carried recipes craft in a real crafting table ==
  the server rejected these ingredients at load:
  [04:11:19] [load-items/ERROR]: recipes: invalid ingredient (unresolved tag or malformed input): {"item":"minecraft:stone_bricks"}
  FAIL gold brick: stone bricks and gold fiber, shapeless: expected 1 naturesaura:gold_brick, got None
  gold fiber: 4 leaves, 4 gold nuggets and short grass around the centre, four at a time -> {"count": 4, "item": "naturesaura:gold_fiber", "slot": 200}
  gold brick: stone bricks and gold fiber, shapeless -> null
    grid: [{"count": 1, "item": "minecraft:stone_bricks", "slot": 100}, ..., {"count": 1, "item": "naturesaura:gold_fiber", "slot": 104}, ...]
FAIL: the crafting-table recipe check failed
```

The shaped recipe already crafted (it was in the right dialect); only the shapeless
one was dead, which is why the defect survived slice 1.

### The fix

- `tools/assemble_content.py`: one `ingredient(value)` helper used by both the shaped
  `key` and the shapeless `ingredients` list — `tag` → `"#tag"`, `item` → `"id"`, a
  list (26.3's alternative form) untouched. The generator is the data's source, so
  the fix is durable.
- Re-ran `assemble_content.py` from the kept jar (`SHA-1 58e4f9a0…`, checked by the
  tool) and `stamp_license.py`. **Exactly one of the 52 carried files changed**
  (`diff -rq` over the old and new trees): `data/naturesaura/recipe/gold_brick.json`.
  Every other file is byte-for-byte the same carry (`evidence/naturesaura/content-carry.log`).
- `tools/data_shape.py` (new): the dialect as a check over a package or a data dir,
  failing on a 1.21.1 ingredient and on a plural loot `conditions` array.
- `tools/craft_check.py` (new) and phase G of `tools/e2e.sh`: both carried recipes
  crafted in a real table, in survival, asserting id, count, the grid emptied, the
  distinctive ingredient consumed, and **two wrong-ingredient controls** that craft
  nothing (so the table cannot be passing on anything handed to it).
- Phase H/I of `tools/e2e.sh` close the rest of the package's parity gap: all seven
  items given and read back (unknown item refused), all four blocks placed and read
  back (unknown block refused), and all four loot tables dropping their block when
  broken, with vanilla stone as the harness's differential.

### Green, the delivered 0.2.2

| Check | Command | Result |
|---|---|---|
| Runtime tests | `cargo test` | **21 passed**, 0 failed (`evidence/naturesaura/sdk-test.log`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings (`sdk-clippy.log`) |
| Formatting | `cargo fmt --check` | clean (`sdk-fmt.log`) |
| Package, twice | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | 54,908 B, `cmp`-identical (`sdk-build.log`) |
| Registry check | `cargo horizon-mod check naturesaura.hmod` | `naturesaura 0.2.2 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **54908 bytes**, sha256 `be31234c…8143`, exit 0 (`sdk-check.log`) |
| Fits the pin | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for` (`sdk-fits.log`) |
| Fits another build | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits` (`sdk-fits-other.log`) |
| Package gate | `verify-sdk-package.py naturesaura` | **1/1** |
| In-game | `launcher-game.sh build` + `build-slot.sh run --step e2e -- tools/e2e.sh` | `PASS` + **`EXIT:0`** (`evidence/naturesaura-e2e/e2e-launcher.log`) |
| Control | same run with `GAME=CONTROL_GAME CONTROL=1` | `Unknown or incomplete command` / `Unknown block type` → `FAIL` + **`EXIT:1`** (`e2e-launcher-control.log`) |
| Can fail | `SELFTEST=1` | `FAIL: area + container (selftest, must fail) …` + **`EXIT:1`** (`e2e-selftest.log`) |
| Log gate | `check-e2e-logs.py naturesaura-e2e --strict` | 4 logs, ok=4, exit 0 |
| Dialect | `data_shape.py` on the tree and the package | every recipe/loot file in the 26.3 dialect (`data-shape-green.log`) |

Green phase G, verbatim:

```
== G: the two carried recipes craft in a real crafting table ==
  gold fiber: 4 leaves, 4 gold nuggets and short grass around the centre, four at a time -> {"count": 4, "item": "naturesaura:gold_fiber", "slot": 200}
  gold brick: stone bricks and gold fiber, shapeless -> {"count": 1, "item": "naturesaura:gold_brick", "slot": 200}
  gold fiber with dirt where the short grass goes -> null
  gold brick with stone where the gold fiber goes -> null
  both carried recipes craft their declared id and count, the grid empties,
  each distinctive ingredient is consumed, and two wrong-ingredient controls craft nothing
```

### Coverage (parity rule, 2026-11-20)

| Family in the jar | In 0.2.2 | Status | Proof |
|---|---|---|---|
| crafting recipes (246 in the jar) | 2 carried: `gold_fiber` (shaped), `gold_brick` (shapeless) | **tested** | phase G: ids, counts, grid emptied, ingredients consumed; two wrong-ingredient controls craft nothing; pre-fix leg fails the same phase |
| loot tables (79 in the jar) | 4 carried | **tested** | phase I: each drops itself; vanilla stone drops as the differential |
| blockstates (78 in the jar) | 4 carried blocks | **tested** | phases B (bloom places, 150,000 aura), C/D (altar places/forms), H (all four place + read back); unknown block refused |
| item models (149 in the jar) | 7 carried items | **tested** | phase H: each given and read back; unknown item refused |
| altar recipes (36 in the jar) | the 3 catalyst-free (`iron_ingot`→`infused_iron`, `stone`→`infused_stone`, `gold_ingot`→`tainted_gold`) | **partly tested** | `infused_iron` crafted in game (phase D, 15,040 aura, 80 ticks, conservation); all three rules and costs unit-tested (`only_the_catalyst_free_altar_recipes_are_known`, `a_recipe_costs_its_aura_rounded_up_per_tick`); the other two are not individually in-game |
| multiblock (`Multiblocks.ALTAR`, 9x4x9) | 1 | **tested** | phase D: `placed 48 blocks`, `complete=1`, one ritual run with area+container conservation |
| commands | 6 (`aura`, `spot`, `altar`, `altar-build`, `drain`, `altar-aura`) | **tested** | phases A–F parse each parsed reply |
| chunk aura attachment | 1 (drain spots) | **tested** | phase B (150,000 once, not twice), phase F (deficit ⇒ no transmute) |
| block tags | 4 `altar_*` + `c:nuggets/gold` | **tested** | the multiblock forms from the tagged blocks; `gold_fiber` crafts from `#c:nuggets/gold` and `#minecraft:leaves` |
| creative tab | 1 | **not asserted** | registration only; no gameplay claim |
| the other 74 blocks, 142 items, 31 catalyst recipes, worldgen, guide book, RF converter, generators, client overlay | — | **not ported** | `FINDINGS.md` §3.1 (later slices) |

### Carry error fixed (recorded here, not as an upstream defect)

The Java mod is correct; the defect was introduced by this campaign's carry step. The
minimal fix is in the generator, the data is regenerated from the jar, and the red
leg above is the proof that would have stayed red without it. Nothing about the mod's
behaviour changed — the recipe now works as its author wrote it. Worth an upstream
report: no.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 3 (2026-11-24) — the grass-death drain-spot effect (0.2.4)

**Version 0.2.4** (patch of the 0.2.3 copyright fix on PR #1859). Pin unchanged:
`0a875da91dbb0fdcb7ba8c42c11341aa229af51a` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.92, for 26.3.

### The gap, and the choice

`FINDINGS.md` §3.1, verbatim: *"The aura drain-spot passive effects
(`chunk/effect/*`: plant boost, grass death, ore spawn, nether decay …): they
change the world each second at every drained spot and are a slice of their
own."* The artefact's `de/ellpeck/naturesaura/chunk/effect/` holds 14 effect
classes (`DrainSpotEffects` registers 14). The cheapest one expressible at this
pin was measured, not guessed:

| Effect | Needs | Verdict |
|---|---|---|
| **grass death** (`GrassDieEffect`) | a negative spot + a negative radius-50 area, `level_set_block` grass→coarse dirt | **chosen** — both helpers are in the pin's SDK (`Backend::level_set_block` 859, `LevelRef::set_block`) |
| plant boost | `BonemealableBlock.performBonemeal` on an arbitrary block | not ported — the pin stamps `bonemeal`/`perform_bonemeal` hooks but exposes no "bonemeal this position" helper |
| ore spawn | places an `naturesaura:*` ore block | not ported — no ore block is carried; a vanilla ore would change the mod's product |
| nether decay | nether blocks → nether-rack/ash | not ported — needs a dimension-specific block set the slice does not carry |
| grass death's other branches | `DECAYED_LEAVES`, bush→air, nether-grass→netherrack | not ported — the mod's decayed-leaves block is not carried |

This is the `deep` tier's logic shape: it shapes the already-ported chunk-aura
store (the spot amount the bloom and `/naturesaura spot` already expose) and
writes blocks through the pin's existing `level` handle; it adds no machine,
renderer, item or API.

### Upstream behaviour (read from tag `41.10`, the commit in this file's header)

Files read at
`https://raw.githubusercontent.com/Ellpeck/NaturesAura/41.10/src/main/java/de/ellpeck/naturesaura/…`:
`chunk/effect/DrainSpotEffects.java`, `chunk/effect/GrassDieEffect.java`,
`chunk/effect/PlantBoostEffect.java`, `chunk/AuraChunk.java`,
`api/aura/chunk/IAuraChunk.java`, `InternalHooks.java`. The rules:

- `AuraChunk.update()` calls every effect's `update(level, chunk, …)` at each
  drain spot; the mod ticks its active chunks once a second (20 ticks).
- `GrassDieEffect.calcValues`: active only when `spot < 0` **and** the radius-50
  area aura `InternalHooks.getAuraAndSpotAmountInArea` is negative. That area is
  `1_000_000 + the spot sum`; `spotCount` is the **count** of spots
  (`AuraChunk.getAuraAndSpotAmount` increments a counter per spot). Then
  `amount = min(300, ceil(|aura| / 100000 / spotCount))`, requiring `amount > 1`,
  and `dist = clamp(|aura| / 75000, 5, 75)`.
- `update` sets a `GrassBlock` to `COARSE_DIRT` (among other block branches) at
  `amount / 2 + random(amount / 2)` gaussian-scattered positions within `dist`.
- `appliesHere`: only in the Overworld and the Nether.

The port implements exactly the `GrassBlock → coarse_dirt` branch; the other
branches are recorded above and in the coverage table.

### Red, before the glue (verbatim)

`cargo test` on the stubbed rule (`ports/_shared/evidence/naturesaura/effect-red.log`):

```
running 24 tests
test runtime::tests::grass_die_concentrates_the_debt_over_the_spot_count ... FAILED
test runtime::tests::grass_die_fires_only_at_a_debt_whose_area_is_negative ... FAILED
test runtime::tests::grass_die_turns_grass_into_coarse_dirt ... FAILED

---- runtime::tests::grass_die_fires_only_at_a_debt_whose_area_is_negative stdout ----
thread 'runtime::tests::grass_die_fires_only_at_a_debt_whose_area_is_negative' (863269) panicked at src/runtime.rs:893:9:
assertion `left == right` failed
  left: None
 right: Some(GrassDie { amount: 15, dist: 20 })

test result: FAILED. 21 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out
```

Green: the same three tests pass after the rule is written, then
`grass_die_targets_start_at_the_spot_and_stay_within_dist` pins the deterministic
target set. `cargo test` is **25 passed, 0 failed**.

### Glue and deviations

`src/runtime.rs` owns the rule (`grass_die`, `grass_die_replacement`,
`grass_die_targets`), `src/lib.rs` adds one `server_tick` listener that runs the
effect once every 20 running ticks over each overworld/nether level, and the
per-spot pass calls `grass_die` then `level.set_block(..., NEIGHBORS | CLIENTS)`.

- **Deterministic scatter.** Upstream samples `level.random` (gaussian); the port
  uses a position-seeded LCG and makes the spot itself the first target.
  Upstream's pure scatter can miss the very spot that drives the effect, which
  makes it unobservable in a small game scenario; starting at the spot keeps the
  world change identical while being reproducible. Both the generator and the
  first-target choice are in `runtime.rs` and unit-tested.
- **Chunk discovery.** Upstream walks `LevelData.auraChunksWithSpots`, which the
  public SDK does not expose (`level_loaded_chunks` is a hidden backend method).
  The port scans the 8-chunk (128-block) window around each online player via
  the public `Host::chunk` / `Players::server_players` and reads each chunk's
  attachment. That window is wider than the effect's 75-block scatter and
  50-block area radius.
- **Only the grass branch** of `GrassDieEffect.update` is carried (see the table).

### In-game assertion (phase J, fail-capable)

Two `minecraft:grass_block`s 100 blocks apart in the Overworld. The first gets
`/naturesaura drain … 2500000` (spot `-2,500,000`, radius-50 area `-1,500,000`,
count 1 → `amount 15`, `dist 20`); the second stays at spot 0. After 45 ticks the
drained block reads `minecraft:coarse_dirt` and the control still reads
`minecraft:grass_block`. `SELFTEST=effect` asserts the drained block is *still*
grass and ends `EXIT:1`; the unmodded control cannot run `/naturesaura drain` at
all. Both the spot and the area are read with `/naturesaura spot` and
`/naturesaura aura` before and after, so the threshold crossing is in the log.

### Delivery and verification (0.2.4)

`naturesaura.hmod` (in the port root, never `target/`): **59,131 B**, SHA-256
`4e70a92adf6932e72f0de90393dd9fedd2019b663fa4d0e91140090c7522b5c9`, 62
entries, no packed `Cargo.lock`. Two `rm -f Cargo.lock && cargo horizon-mod build`
runs were `cmp`-identical; `check` printed `naturesaura 0.2.4 … 59131 bytes`,
`fits 0a875da` printed `made for` and `fits 0b14f8a` printed `fits`;
`verify-sdk-package.py` was **1/1** including *"package matches the tree"*.

| Check | Command | Result |
|---|---|---|
| Runtime tests | `cargo test` | **25 passed**, 0 failed (`evidence/naturesaura/sdk-test.log`, re-generated after the final build) |
| Lints / format | `cargo clippy --all-targets -- -D warnings` / `cargo fmt --check` | exit 0, 0 warnings / clean |
| Package, twice | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | 59,131 B, `cmp`-identical, forwarded to `AdLf-PC` (`Compiling naturesaura v0.2.4`) |
| Registry check | `cargo horizon-mod check naturesaura.hmod` | `naturesaura 0.2.4 …`, 59,131 B, sha `4e70a92a…b5c9`, exit 0 (`sdk-check.log`) |
| Fits pin | `cargo horizon-mod fits … --build 0a875da` | **`0a875da  made for`** (`sdk-fits.log`) |
| Fits other build | `cargo horizon-mod fits … --build 0b14f8a` | **`0b14f8a  fits`** (`sdk-fits-other.log`) |
| Package gate | `verify-sdk-package.py naturesaura` | **1/1**, "package matches the tree" |
| Game build | `launcher-game.sh build naturesaura --port ports/naturesaura` | stale 0.2.3 tag removed; `Compiling naturesaura (1 of 1)`; new tag `native-0a875da-0fb4e08164b6` (`launcher-build-0.2.4.log`) |
| In-game default | `build-slot.sh run --step e2e -- bash tools/e2e.sh` | A–I plus J → `PASS` + **`EXIT:0`** (`e2e-launcher.log`) |
| Control | `CONTROL=1 GAME=$CONTROL_GAME` | `Unknown or incomplete command` → `FAIL` + **`EXIT:1`** (`e2e-launcher-control.log`) |
| Can fail | `SELFTEST=1` / `SELFTEST=effect` | conservation / inverted grass assertion → `FAIL` + **`EXIT:1`** (`e2e-selftest.log`, `e2e-selftest-effect.log`) |
| Log gate | `check-e2e-logs.py naturesaura-e2e --strict` | logs=5, ok=5, missing-exit=0, bad-exit=0 |

The exact upstream copyright line was checked first in `LICENSE`,
`LICENSE-NOTICE.md` and both packed content copies and left byte-for-byte as the
reviewer required. `E2E_TMP`/`SOCK` came from `launcher-game.sh env`, never
`/tmp` for the game root. No local `Block`/`Item` type or variant was introduced,
so `fits` was not false-failed.

### Coverage added by this slice

| Family | In 0.2.4 | Status | Proof |
|---|---|---|---|
| grass-die effect (`chunk/effect/GrassDieEffect`) | `GrassBlock → COARSE_DIRT`, `server_tick` every 20 ticks | **tested** | phase J: drained spot's grass → coarse dirt, undrained control stays grass; `SELFTEST=effect` inverts it |
| effect threshold (`calcValues`) | negative spot + negative radius-50 area, count divisor, `amount`/`dist` clamps | **tested** | 3 unit tests (`grass_die_*`), `/naturesaura spot`/`aura` readouts in phase J |
| grass-die leaf/bush/nether-grass branches, plant boost, ore spawn, nether decay | — | **not ported** | uncarried blocks/helpers (see the choice table) |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## The slice boundary (and why)

Implemented: the chunk aura drain spots (base 1,000,000 + spots), the aura bloom
(150,000 aura, once, when it appears), the nature's altar's 9x4x9 multiblock, its
500,000 container (300 aura a tick from the area, only in the Overworld and the
Nether), the ritual for the three catalyst-free recipes, the right-click
insert/take, and the materials that make the multiblock buildable in-game.

Why this is the smallest honest loop: the altar's only inputs are aura and one
item, its only output one item, so the loop closes with no GUI, no energy, no
fluid and no multiblock-machine API; yet every piece of it is the mod's own core
(the aura store, the natural source, the ritual, the completion gate) and every
piece is observable from `horizon-ctl` (aura numbers, the spot list, the altar's
container, the slot's item).

Not implemented (each is a later slice, listed in `FINDINGS.md` §3.1): the other
74 blocks and 142 items; the 31 catalyst altar recipes and the 2
component-output ones; the drain-spot passive effects; the item aura containers
(`aura_bottle`, `aura_cache`, `aura_trove`); the RF converter; the other
generators; the tree ritual, the offering table and the altars of birthing; the
bloom's worldgen (worldgen sorts last); the guide book; the client aura overlay
and `PacketAuraChunk` sync.

## Gaps and deviations (what the API or the slice changes)

| Gap | Shape | What the slice does instead |
|---|---|---|
| `IAuraType` per dimension | the pin has no aura-type registry | `game.native_dimension()`: the altar pulls in `minecraft:overworld` and `minecraft:nether`, and not in the End — upstream's rule, no type objects |
| Aura spot storage | NeoForge attaches to `LevelChunk`; the pin has `Holder::Chunk` attachments | a `ChunkAura` codec compound `{spots: [{x,y,z,amount}]}`; same arithmetic, same NBT spirit |
| `PacketAuraChunk` / client aura overlay | no client HUD in the slice | `sync: false`; the readouts are commands. A later slice adds the overlay and then needs `sync: true` |
| Per-item container rules | `ModContainer` has per-slot, not per-item, `inputs`/`outputs` | every side reaches the altar's one slot; the click refuses a non-recipe insert, and only a finished product leaves by hand (a hopper may take the input — recorded) |
| The click is asked more than once | the game asks `right_click_block` again for the second hand of one click (the probe logged `held=Some(iron)` then `held=None` on the same click) | taking only a **finished product** by hand (upstream's `canExtract` refuses a recipe input) keeps the second ask from undoing the insert; upstream's `putStackOnTile` would take an input back by hand, and here only automation can (recorded) |
| The altar's waterlogging | the slice's block templates have no waterlogged state | not carried (`BlockNatureAltar.hasWaterlogging`) |
| The bloom's ground set | `minecraft:poppy` allows mycelium, moss, mud and rooted dirt too | upstream's five grounds are covered; the four extra ones are a template deviation |
| Aura-container items | the altar's "fill the held item's aura" branch | not in the slice (no such items carried); the tick goes straight to the recipe |
| The generators' cap (`area + toAdd <= 2 * DEFAULT_AURA`) | upstream `canGenerateRightNow` on generators | **closed for the moss generator (0.2.8), the flower generator (0.2.9) and the oak generator (0.2.10)** — the bloom stays uncapped upstream and in this port; all three gated generators now carry the predicate `limit_remover_below || area + to_add <= 2 * DEFAULT_AURA` (see the moss, flower and oak generator sections below) |
| The altar's own recipe | upstream has none (the tree ritual makes it) | given by the harness in the e2e; a player gets it from the tree ritual, which is a later slice |
| Block-entity writes in a tick | the altar writes its own state each tick | it writes the block entity's saved compound the tick part is handed (`event.entity.nbt`, the SDK's checked view) and leaves the reply `Changed`, so the chunk saves what the tick did; the 0.1.0 e2e proved the state survives across ticks and the ritual completes |

## Verification (evidence in `VALIDATION.md` and `ports/_shared/evidence/naturesaura/`)

| Step | Command | Result |
|---|---|---|
| Runtime tests | `cargo test --locked --offline` | red 3/19, then 18 passed, 0 failed |
| Lints | `cargo clippy --all-targets -- -D warnings`, `cargo fmt` | clean |
| Stage | `python3 tools/horizon.py stage` | `stage_changed: true` |
| Game check | `python3 tools/horizon.py check` | `cargo_exit: 0`, 0 warnings |
| Embedded tests | `python3 tools/horizon.py test` | `game::naturesaura::tests` 18 passed, 0 warnings |
| Content build | `tools/package.sh` → `cargo horizon-mod build/check` | 21,529 B, 53 entries, `no code: content only`, same SHA-256 across two builds |
| Bundle | `tools/package.py` | 32,749 B, 13 entries, embedded content `cmp`-identical |
| e2e (content dev mod) | `build-slot.sh e2e … -- tools/e2e-all.sh` | `PASS` + `EXIT:0` (`e2e-slice1.log`) |
| e2e (one file installs both) | `EMBEDDED=1 CONTROL=1` | `PASS` + `EXIT:0`; the control shows the ids unknown without the embedded file (`e2e-embedded.log`) |
| e2e (can fail) | `SELFTEST=1` | `FAIL` + `EXIT:1` (`e2e-selftest.log`) |
| Log checker | `check-e2e-logs.py naturesaura --strict` | 3 logs, ok=3, exit 0 |
| Registry gate | `upstream_ready.py naturesaura` | blocked only on `status=pending` and the post-run rebuild, both the orchestrator's; every other gate holds |

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-port

## Reviewer repairs (2026-11-11) — PR review items and what changed


Each item below is quoted from `ports/_shared/horizon-mods/reviews/pr-*-naturesaura.md` (the review is the specification), with what this repair did about it.

- **Reviewer:** restored recipe index out of bounds panics the altar tick
  **Repair:** Fixed: `runtime::recipe_at` bounds-checks the table, `Altar::step` drops a run whose index is gone, and the restore path (`recipe_at_index`) filters invalid saves. Test: `a_saved_recipe_index_past_the_table_is_dropped_not_indexed`.
- **Reviewer:** description: ',000 container' corruption, relative link, stray bullets
  **Repair:** Rewritten: the altar is stated as **500,000 aura**, the table is a real table, and the link is absolute.
- **Reviewer:** licence notice
  **Repair:** `LICENSE` + `LICENSE-NOTICE.md` in the `.hnmod`, `data/naturesaura/license/` in the carried `.hmod`.
- **Reviewer:** registry artifact delivery
  **Repair:** **Staging (orchestrator, not ours)**: the artifact is not in registry release/staging as `<sha256>.<ext>`; the orchestrator answers it with `horizon-mods#686` (no write access to the registry's releases). Every repackaged artifact below has a fresh sha256 for that re-push, and the author release must be re-uploaded from the port repository.

Skills: superpowers/using-superpowers,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Repair verification (2026-11-11/12)

- Staged `check`: check exit 0 (`ports/_shared/evidence/repair-2026-11-11/naturesaura-check.log`)
- Embedded tests: embedded **19 passed; 0 failed** (`ports/_shared/evidence/repair-2026-11-11/naturesaura-test.log`, the new bounds test included)
- In-game: e2e **PASS** + `EXIT:0` (`ports/_shared/evidence/repair-2026-11-11/naturesaura-e2e.log`): bloom, altar multiblock, aura accounting
- `cargo test` (standalone lib), `cargo clippy --all-targets -- -D warnings` and
  `cargo fmt --check` are clean in the port; the artifacts were built twice and
  hash identically (`registry.toml` carries the sha256 above).
- Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices,rust-port


## Migration to the SDK format (2026-11-18)

Migrated from the retired `.hnmod` container (Horizon's mod-API merge #16941, launcher
≥ 0.2.70; PR #17992 cleans up the old files) to the flat SDK package at nightly
**`0b14f8acfd97fa2c750e42795249dcc981178ca4`** / mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, launcher 0.2.78. The registry closed this
port's former submission **#837** on 2026-11-18 with the format purge, so 0.2.0 supersedes
it. The reference recipe was `ports/imfast/notes.md` → "Migration to the SDK format", and
`external/botania/notes.md` for a port with block entities and a quantity; this port is the
same shape as botania plus the chunk attachment.

**Done in this order:** the old layout was moved into
`ports/_shared/evidence/naturesaura/retired-hnmod-0.1.0/` **before** the first
`cargo horizon-mod build` (the tool refuses a root holding retired package paths), then
`src/runtime.rs` was copied with `cp` and proved with `cmp` + `sha256sum`, `cargo test`
ran on the new crate **before any glue existed**, and only then was `src/lib.rs` written.

### File map

| Old `.hnmod` layout | New SDK package |
|---|---|
| `horizon-mixin.toml` (`[mod]`, `[compatibility]`, 2 `[[module]]`, 8 `[[injection]]`) | `horizon-mod.toml` (id/name/version/api/side/capabilities + `[native]` game/horizon/mixins) |
| `Cargo.toml` (`[lib] path = "mixins/naturesaura/runtime.rs"`, `[workspace] members = ["tools/audit"]`) | `Cargo.toml` (`[lib] path = "src/lib.rs"`, one dependency: `horizon-mod-api` from `.horizon/sdk/`) |
| `mixins/naturesaura/runtime.rs` (module + crate lib) | `src/runtime.rs` — **byte-identical**, `pub mod runtime;` at the crate root |
| `mixins/naturesaura/support.rs` (`naturesaura_state` module, 752 lines) | `src/lib.rs` — one `impl Hooks`, three Parts, the attachment and the helpers |
| 8 per-hook helper `.rs` files (`block_entity.rs`, `block_entity_ticks.rs`, `block_entity_container.rs`, `block_entity_tick.rs`, `right_click_block.rs`, `register_commands.rs`, `perform_command.rs`, `embedded_content.rs`) | methods of `impl Hooks`, of the Parts, or a `Registrar` call; no per-hook files |
| `content/` (`assets/`, `data/`, its own `horizon-mod.toml`, `naturesaura.hmod`) | package root: `assets/`, `data/` — the content half of the same `.hmod` |
| `mixins/naturesaura/data/naturesaura-content.hmod` + `embedded_content.rs` (the AE2 write-out) | **gone**: code and content are one package, so there is nothing to embed |
| `compatibility.json`, `rust-toolchain.toml`, `horizon-native.json` | **gone**: `[native]` in `horizon-mod.toml` is the pin, and the launcher's toolchain is the one that builds |
| `tools/horizon.py` (stage/check/test/build), `tools/package.py`/`package.sh` (.hnmod), `tools/audit/` | **gone** (moved to the evidence folder); the SDK ladder is `cargo test` + `cargo horizon-mod build/check/fits` |
| `naturesaura.hnmod` (15 entries, 32,749 B) | `naturesaura.hmod` (62 entries, 53,558 B) |

**Kept and updated:** `tools/assemble_content.py` (now writes `assets/` + `data/` at the
package root), `tools/stamp_license.py` (now writes `data/naturesaura/license/` at the
root), `tools/e2e.sh`, `tools/e2e-all.sh`, `FINDINGS.md`, `notes.md`, `VALIDATION.md`,
`LICENSE`, `LICENSE-NOTICE.md`. **Retired into evidence:** `mixins/`, `naturesaura.hnmod`,
`compatibility.json`, `rust-toolchain.toml`, `Cargo.lock`, `PLAN.md`, the old repo
`AGENTS.md` (it tells the reader to open `compatibility.json` and to run `tools/horizon.py`),
`tools/horizon.py`, `tools/package.py`, `tools/package.sh`, `tools/audit/`, the old
`content/horizon-mod.toml` and `content/naturesaura.hmod`.

### Manifest mapping

- identity: `id = "naturesaura"` (also the resource namespace), `name`, `version = "0.2.0"`
  (the port's version, not upstream's 41.10), `license = "MIT"` in `Cargo.toml`,
  `authors = ["Ellpeck", "AdLf0208"]`.
- `api = "0.2"` (exact), `side = "both"` (an integrated server belongs to the client
  installation, so a LAN host and single player need it), `capabilities = ["registries"]`
  (the schema's one value — this package really does declare blocks and block entities).
- `[native] game = "26.3"`, `horizon = "0b14f8a…"`, `mixins = "e59da90…"` replace
  `[compatibility] horizon_revision` and the bundle's mixins revision.
- `[mod] priority = 100` and the plan's ordering are gone; nothing in this slice needed
  ordering (`#[listener(priority = …)]` is the new lever).

### Hook → SDK table

| Old `[[injection]]` / helper | New place | Mapping notes |
|---|---|---|
| `block_entity` (`block_entity.rs`, returned the initial compound) | `BlockEntityPart::block_entity` on `BloomPart` / `AltarEntityPart` | a declared type would start with an empty compound; the Parts answer the same initial tags the hook did (`just_generated = 1`; `aura/timer/recipe/complete`) |
| `block_entity_ticks` (`block_entity_ticks.rs`) | `BlockEntityPart::block_entity_ticks` | `event.ticks = true` |
| `block_entity_tick` (`block_entity_tick.rs`, bindings `game`/`pos`/`entity`) | `BlockEntityPart::block_entity_tick` | `event.pos`, `event.entity.nbt`/`.items` (a checked view; `Deref`s to the fields); a Part that changed nothing answers `BlockEntityTickReply::Unchanged` |
| `block_entity_container` (`block_entity_container.rs`, built a `ModContainer`) | `Registrar::block_container(&altar, ModContainer { … })` in `Hooks::register` | a default-capability declaration, not a hook: one slot, every face reaches it, input and output |
| `right_click_block` (`right_click_block.rs`, `game.held()`, `*canceled = true`) | `BlockPart::use_item_on` + `use_without_item` on `AltarClickPart` (attached with `Registrar::block_part`) | the SDK splits the two hands into two methods; an answer replaces the block's behaviour, which is what `canceled` meant. The old two-asks-per-click fix is preserved: only a **finished product** is taken by hand |
| `register_commands` (`register_commands.rs`) | `Hooks::register_commands` (`RegisterCommandsEvent.commands`) | same six usages |
| `perform_command` (`perform_command.rs`, string words) | `Hooks::run_mod_command` (`CommandInvocation`) | typed arguments: `<pos:block_pos>` → `CommandArgumentValue::BlockPos([i32; 3])`, `<amount:integer>` → `Integer`; `Flow::Cancel` = handled |
| `embedded-content` (`content_root` HEAD) | **none** | the SDK `.hmod` is one package: `assets/`+`data/` are loaded because they are in it |
| the chunk attachment (`mod_api::AttachmentType` + `native_attachments`) | the same `AttachmentType` static, read through `host.attachments()` (`Host::attachments`, `#[access(WorldOnly)]`) and `Holder::Chunk([cx, cz])` | `get_existing` for reads that must not create a save entry, `get`/`set` for a write; the codec is unchanged |
| `game.native_block(pos)` | `level.block(host, pos)` → `BlockKey::id(host)` | `LevelRef` handle methods |
| `game.native_dimension()` (the altar's Overworld/Nether rule) | the level in place compared with `host.level("minecraft:overworld")` / `("minecraft:nether")` | a block-entity tick is not told its level; `LevelRef` is `Eq`, so equality answers it without a dimension string |
| `game.world.game_time` | `level.game_time(host)` | `i64` |
| `game.native_block_entity_sync(pos)` | `host.block_entity_sync(pos)` | after a craft |
| `game.native_with_mod_block_entity` (read/write) | `host.block_entity(level, pos)` → `BlockEntityRef::data` / `merge_data` / `item_slot` / `set_item_slot` | the slot writes go through `host.transaction(…)` so the insert and the player's hand move together |
| `game.held()`, `game.native_take_items`, `game.native_give_stack`, `game.creative` | `event.click.stack`, `ItemPlace::PlayerHand{player, hand}.extract(…)` / `.insert(…)` | `extract` already gives without losing any for a creative player, so the separate creative check is gone |
| `game.pack.assets.registry.default_state(id)` | `host.block_state_id(id)` | `/setblock`-style parsing; the harness builds the frame with default states |
| `game.native_set_block(…)` | `level.set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS \| CLIENTS)` | the old `flags::UPDATE_ALL` is those two bits |
| `NativeCommand::new` / `::op` | `Command::new` / `Command::op` | same usage strings |
| `game.native_feedback(Text::literal(…))` | `host.commands().feedback(Text::literal(…))` | `ServicesServerHost::commands` |

### Build and verify (measured 2026-11-18)

Every command ran in a `ports/tools/build-slot.sh` lease with `BUILD_LOCAL=1` (the job id
was `sdk-na`; steps `test`, `lint`, `fmt`, `build`, `check`), **directly in the port** —
`build-slot.sh` speaks the old `tools/horizon.py` and does not by itself know the SDK
ladder, so it is used as the slot guard, not as the driver. `CARGO_INCREMENTAL=0`, no
`--target-dir`.

```
cargo horizon-mod build                        # fetches .horizon/sdk/ first
cargo test                                     # 19 passed; 0 failed
cargo clippy --all-targets -- -D warnings      # exit 0, 0 warnings
cargo fmt --check                              # clean
rm -f Cargo.lock && cargo horizon-mod build    # -> target/horizon-mod/naturesaura.hmod
cargo horizon-mod check naturesaura.hmod       # exit 0
cargo horizon-mod fits naturesaura.hmod --build nightly   # exit 0
```

`check` output:

```
naturesaura 0.2.0 (native-mod, format native-1/0b14f8acfd97fa2c750e42795249dcc981178ca4/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  53558 bytes, SHA-256 a64a5d8ff02b87b02c79787852e6f7c13f5ac91eee04e560ba03c236cf9c4f3c, unsigned
  native source: unsandboxed; not executed by the registry check. Compile and test against the exact pinned Horizon and Mixins revisions before review.
```

`fits` output:

```
Nature's Aura:
0b14f8a  made for
```

The archive is 62 entries: `horizon-mod.toml`, `Cargo.toml`, `LICENSE`,
`LICENSE-NOTICE.md`, `README.md`, `assets/…` (31), `data/…` (23, the two licence
copies included), `src/lib.rs`, `src/runtime.rs`, `uses.json`. **No `Cargo.lock`**
(trap 5). `unzip -p naturesaura.hmod src/runtime.rs | sha256sum` is
`fa7273e5…a393`, the retired file byte for byte.

`uses.json` is the migration's best summary: **358 surface entries** — the seven hooks
(`block_entity`, `block_entity_ticks`, `block_entity_tick`, `use_item_on`,
`use_without_item`, `register_commands`, `run_mod_command`), `Hooks::register` with
`DefaultCapabilitiesRegistrar::block_container` and `BlockEntityTypeBuilder`, the
`AttachmentType` handles (`get`/`get_existing`/`set`/`remove`), the `BlockEntityRef`
handles (`data`, `merge_data`, `item_slot`, `set_item_slot`, `kind`, `position`,
`level`), `HostTransaction::transaction`, `Commands::feedback`, both macros
(`horizon_mod`, `horizon_part`) and the `registries` capability.

### Traps this migration hit (the next port must know)

1. **`tools/audit/` is a retired package path.** The first build failed with
   `error: unexpected package path: tools/audit/src/main.rs` — the old `Cargo.toml`'s
   `[workspace] members = ["tools/audit"]` left a second crate in the tree. Anything
   that is not a package path (`src/`, `assets/`, `data/`, `horizon-mod.toml`,
   `Cargo.toml`, root files) is refused; move it to evidence **before** the first build.
2. **`ItemPlace` carries the item verbs, not `ServerHost`.** `game_insert`/`game_extract`
   live on the *backend* trait (`ItemsBackendMut`); a mod calls
   `ItemPlace::PlayerHand{player, hand}.extract(host, tx, &resource, n)` and `.insert(…)`.
   `ServerHost` offers neither.
3. **`runtime::altar_complete` takes `impl Fn([i32;3]) -> String`.** The old glue passed
   `game.native_block(at)` (a `String`); `level.block(host, at)` gives a `BlockKey`, so the
   closure answers `block_id(host, level, at).unwrap_or_default()`.
4. **A block-entity tick is not told its level.** Find it with
   `host.levels().list_levels().into_iter().find(|level| level.in_place(host))`, and
   answer "which dimension" by equality with `host.level("minecraft:overworld")` /
   `("minecraft:nether")` (`LevelRef` is `Eq`); do not guess the overworld first.
5. **A fresh declared block entity starts with an empty compound.** Without the
   `block_entity` Part method the altar would read `recipe = 0` (a real recipe!) and the
   bloom would never generate, because `read_int` answers 0 for an absent key. The Parts
   answer the old initial tags, and every read of a key whose `0` is meaningful uses the
   sentinel `UNSET` (`-1`).
6. **A tick may answer `Unchanged`.** The bloom does once it has generated, so a spent
   bloom stops dirtying its chunk; the altar writes every tick (as the 0.1.0 subject did)
   and keeps the default `Changed`.
7. **`Compound` is a `BTreeMap<JavaString, Tag>` and `JavaString` is not exported.**
   Write with `nbt.insert(key.into(), …)` and read with the UTF-16 key comparison helper
   (`key.encode_utf16()` against `name.0`); do not try to name the key type.
8. **`ItemStack::new` is fallible and takes an `ItemKey`.** `ItemStack::of(item)` for one,
   `ItemStack::new(key, count) -> Option<_>`; the key comes from
   `Registrar::item_key(id)` at registration (the recipe table names items by id only, so
   the outputs are resolved once into a `OnceLock`), and an id from a stack is
   `stack.item().id(host)`.
9. **`BlockPart` vs `BlockEntityPart`.** `use_item_on`/`use_without_item` are block hooks;
   attaching the click Part with `Registrar::block_part(&altar, …)` keeps the block table
   unambiguous, while the two entity Parts are attached with
   `Registrar::block_entity_part(&type, …)` to types built by
   `block_entity_type("…").blocks(&["naturesaura:…"]).build()`. A block-entity Part also
   needs an empty `impl BlockPart` beside it (`#[horizon_part]` derives subscriptions, it
   does not implement the supertrait).
10. **The content half moves to the package root.** `assets/` and `data/` are no longer
    under `content/`; `tools/assemble_content.py` now writes them there and no longer
    writes a manifest (the root `horizon-mod.toml` is the only one). Re-running it
    reproduced all 52 carried files byte for byte (`sha256sum` diff empty); only
    `data/naturesaura/license/{license,notice}.txt` are added by `tools/stamp_license.py`,
    which is what the 0.1.0 artifact shipped.
11. **`cargo fmt --check`, not `--all`.** `.horizon/sdk` is a path dependency; `--all`
    reports the SDK's own `build.rs` diffs.
12. **`Cargo.lock` changes the artifact.** `cargo test`/`clippy` write one; remove it right
    before `cargo horizon-mod build` (`/Cargo.lock` is in `.gitignore`). With it the
    package would pack a lock the SDK was not built against.
13. **No `rust-toolchain.toml`.** The launcher and the pinned SDK decide the toolchain
    (`sdk.json` declares rust 1.99.1; this crate was compiled here with rustc 1.97.0,
    edition 2024).
14. **`cargo horizon-mod check` with no file checks the wasm target.** Use `check
    <file.hmod>` for the package and `cargo check`/`cargo test` for the native build.
15. **The 0.1.0 e2e cannot run the new package.** `tools/e2e.sh`/`e2e-all.sh` drive a game
    built by `tools/horizon.py` with the bundle compiled in; the SDK package is built and
    run by `horizon-launcher native-build .`, which is not installed here. The scripts are
    kept unchanged (their assertions are the behaviour's proof) and no 0.2.0 in-game leg is
    claimed; the 0.1.0 runs in `ports/_shared/evidence/naturesaura/` stand as the
    behaviour's evidence for a `runtime.rs` that did not change.

### Gaps (unchanged by the migration)

`ported-partial`, as before: the slice boundary above is the port's scope. The migration
adds no new gap and closes none of the recorded ones (`IAuraType` per dimension, the
per-item container rules, `PacketAuraChunk`/client overlay, waterlogging, the altar's own
recipe). One *new* recorded difference: the `/naturesaura altar` readout names the slot's
item by **id** where the 0.1.0 code printed the item field directly; the SDK exposes
`ItemKey::id(host)`, so the string is the same and no API gap is implied.

`## Upstream defects fixed`: none found in this migration. The 0.1.0 repair (a saved
recipe index past the table panicked the tick) was a port defect, already fixed and
covered by `a_saved_recipe_index_past_the_table_is_dropped_not_indexed`.

### Changelog for the resubmission (supersedes #837)

> Supersedes #837, closed on 2026-11-18 because Horizon retired the `.hnmod` container
> (#17941; PR #17992 cleans up the old files). 0.2.0 is the flat SDK package: `api = "0.2"`,
> `[native]` pinned to nightly `0b14f8acfd97fa2c750e42795249dcc981178ca4` and mixins
> `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.78, for 26.3. The eight old
> injections became seven typed hooks (`block_entity`, `block_entity_ticks`,
> `block_entity_tick`, `use_item_on`, `use_without_item`, `register_commands`,
> `run_mod_command`) plus a `Registrar::block_container` declaration and one typed chunk
> attachment; the content half now travels in the same package instead of an embedded
> `.hmod`; `src/runtime.rs` and its 19 tests are unchanged, byte for byte. Package:
> 62 entries, **53,558 B**, sha256
> `a64a5d8ff02b87b02c79787852e6f7c13f5ac91eee04e560ba03c236cf9c4f3c`; `check` and `fits`
> exit 0. No 0.2.0 in-game run: the launcher is not installed here (trap 15).

### Publication route (campaign ruling 2026-11-18)

The submission form is gone; publishing is now `horizon-rust/horizon-mods#1147` — the artifact
is attached to a release of the author's own repository under the entry's exact `file` name, a
PR adds the `[[versions]]` record and links the file, and a **maintainer** runs
`scripts/stage.sh` (a red `check` before that is the expected `fetch.sh` failure). The
orchestrator's `python3 ports/tools/publish-ready.py naturesaura` does the bookkeeping; this
job owns no submission.

### Migration verification

| Check | Command | Result |
|---|---|---|
| Runtime tests in the new crate, before the glue | `cargo test` | **19 passed**, 0 failed (`evidence/naturesaura/sdk-test.log`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings (`sdk-clippy.log`) |
| Formatting | `cargo fmt --check` | clean (`sdk-fmt.log`) |
| Package | `cargo horizon-mod build` | `target/horizon-mod/naturesaura.hmod`, exit 0 (`sdk-build.log`) |
| Registry check | `cargo horizon-mod check naturesaura.hmod` | `naturesaura 0.2.0 (native-mod, format native-1/0b14f8a…/e59da90…, for 26.3)`, **53,558 B**, sha256 `a64a5d8f…5cf3c`, **exit 0** (`sdk-check.log`) |
| Fits the pinned build | `cargo horizon-mod fits naturesaura.hmod --build nightly` | `0b14f8a made for`, exit 0 (`sdk-fits.log`) |
| Same package twice | `cargo horizon-mod build` again | 53,558 B, `a64a5d8f…5cf3c` both times (`sdk-reproducible.txt`, `sdk-build-second.log`) |
| `runtime.rs` untouched | `unzip -p naturesaura.hmod src/runtime.rs \| sha256sum` | `fa7273e5…a393` = the retired file (`sdk-runtime-sha256.txt`) |
| Content carry unchanged | re-ran `assemble_content.py` + `stamp_license.py` | the 52 carried files byte for byte, plus the two licence copies (`sdk-content-carry.log`) |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Review fixes (2026-11-18)

`var/review-all/1210-naturesaura.md`, both findings fixed; version **0.2.1** (54,918 B, sha256
`7ff4203525ca1d9ff54cb42d324130d08b6ae2fb3a975a830dda5a2f9dbc3c0b`).

- **Output destroyed by an incompatible hand (src/lib.rs:507).** The take path cleared the
  altar's slot first and ignored what `ItemPlace::insert` took. It now fills the hand first and
  clears the slot only for a full transfer, both in one transaction: a partial or zero insert
  returns `Err`, the journal rolls the insert back, and the finished output stays. Rule:
  `runtime::transfer_is_complete`, pinned by `only_a_full_transfer_clears_the_output` (a full
  transfer, an incompatible hand, a partial insert, and an empty slot).
- **Altar readout disclosure (src/lib.rs:570, :745).** `/naturesaura altar` named the altar's
  current item and count at any loaded coordinates. It now needs an operator (permission ≥ 2) or
  a player in the same level within 8 blocks; any other caller gets a generic refusal. Rule:
  `runtime::may_inspect`, pinned by `an_altar_readout_needs_an_operator_reach_or_the_same_level`.

Ladder: `cargo test` 21 passed; `cargo clippy --all-targets -- -D warnings` exit 0;
`cargo fmt --check` clean; `cargo horizon-mod build` twice byte-identical; `check` and `fits`
exit 0. In-game: `launcher-game.sh run naturesaura` → `PASS` + `EXIT:0`
(`ports/_shared/evidence/naturesaura-e2e/e2e-launcher.log`); `GAME=$CONTROL_GAME` →
`FAIL` (`naturesaura aura … Unknown or incomplete command`) + `EXIT:1`.

## Reviewer follow-up on #1530 (2026-11-24) — version 0.2.3

**The reviewer's item, verbatim:** "`LICENSE` omits 2021 from Ellpeck's upstream copyright line and attributes the port to other contributors. Please keep upstream's exact copyright line and correct the port attribution."

The merged PR carried **0.2.2**, so the fix is a **new version**; the published record is not
rewritten. The publisher appends 0.2.3 to the retained PR branch (orchestrator's step).

**Exact upstream line, verified from the artefact** — `Ellpeck/NaturesAura`'s `LICENSE` at
tag `41.10` = commit `70b93d37037f3559312834f0f42e824431090b64` (the commit recorded in this
file's header), fetched from the upstream raw file at that commit and read back:

```
Copyright (c) 2021 Ellpeck
```

**What changed (all packed bytes, so a product change with no new behaviour family):**
- `LICENSE` line 3 is now that exact upstream line; line 4 is the port's own credit
  `Copyright (c) 2026 AdLf0208 (Horizon port)`, following the industrialforegoing 0.2.13
  precedent (upstream line 3, port line 4). The refused `Copyright (c) Ellpeck` /
  `Copyright (c) 2026 Horizon Veinminer contributors` first credit line is gone.
- `LICENSE-NOTICE.md` quotes the same verbatim line, with the port attribution in a separate
  block below it; the stale `Copyright of the original: Copyright (c) Ellpeck.` bullet is gone.
- `tools/stamp_license.py` re-ran, so the two packed copies under `data/naturesaura/license/`
  carry the corrected texts.
- `horizon-mod.toml` and `Cargo.toml`: `0.2.2` → `0.2.3`. `src/runtime.rs` and every game
  behaviour are untouched (`0a11dfcc…`, still 21 tests).

**Delivered 0.2.3:** 55,145 B, sha256
`4687233c2c7d2af296a0cfd775300262421ff2a2e9165d6526af43de81529c7f`, 62 entries, no packed
`Cargo.lock`; `LICENSE`, `LICENSE-NOTICE.md` and both content copies are the corrected bytes.

| Check | Command | Result |
|---|---|---|
| Package, twice | `build-slot.sh run --step build -- bash -c 'rm -f Cargo.lock && cargo horizon-mod build && …'` ×2 | 55,145 B, `cmp`-identical, forwarded to `AdLf-PC` (`sdk-build.log`) |
| Registry check | `cargo horizon-mod check naturesaura.hmod` | `naturesaura 0.2.3 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 55,145 B, sha256 `4687233c…29c7f`, exit 0 (`sdk-check.log`) |
| Fits pin | `cargo horizon-mod fits naturesaura.hmod --build 0a875da` | **`0a875da  made for`** (`sdk-fits.log`) |
| Fits other build | `cargo horizon-mod fits naturesaura.hmod --build 0b14f8a` | **`0b14f8a  fits`** (`sdk-fits-other.log`) |
| Runtime tests (after the build) | `cargo test` | **21 passed**, 0 failed (`sdk-test.log`) |
| Lints / format | `cargo clippy --all-targets -- -D warnings` / `cargo fmt --check` | exit 0, 0 warnings / clean |
| Package gate | `verify-sdk-package.py naturesaura` | **1/1**, including `ok package matches the tree — every packed file is the tree's bytes` |
| Game build | `launcher-game.sh build naturesaura --port ports/naturesaura` | native tag `native-0a875da-9a0ab846863a`, exported game carries version 0.2.3 and the corrected `LICENSE` (`launcher-build-0.2.3.log`) |
| In-game default | `build-slot.sh run --step e2e -- bash tools/e2e.sh` | slice-1 A–F, recipes G, items/blocks H, loot I all green → `PASS` + **`EXIT:0`** (`e2e-launcher.log`) |
| Control | `CONTROL=1 GAME=$CONTROL_GAME` | unknown command/block, `FAIL` + **`EXIT:1`** (`e2e-launcher-control.log`) |
| Can fail | `SELFTEST=1` | `FAIL: area + container (selftest, must fail) is 1134960, expected 1134961` + **`EXIT:1`** (`e2e-selftest.log`) |
| Log gate | `check-e2e-logs.py naturesaura-e2e --strict` | logs=4, ok=4, missing-exit=0, bad-exit=0 |

No stale `native-*` tag carrying naturesaura was found before the game build (defensive scan of
the launcher's versions dir found none to remove). `E2E_TMP`/`SOCK` came from
`launcher-game.sh env`, never `/tmp` for the game root. No `Block`/`Item` local type or variant
was introduced, so `fits` was not false-failed.

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 4 (2026-11-24) — the leaf branch of `GrassDieEffect` (0.2.5)

**Version 0.2.5** (patch of the 0.2.4 staged on PR #1859). Pin unchanged:
`0a875da91dbb0fdcb7ba8c42c11341aa229af51a` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.92, for 26.3.
Every Rust step ran in a `build-slot.sh` lease **forwarded to `AdLf-PC`**
(no `BUILD_LOCAL=1`); the game legs stayed local through `launcher-game.sh build`
+ a leased `--step e2e`.

### The gap, the slice and why it fits

The previous `## Next slice` named this exact family, from `FINDINGS.md` §3.1's
"the aura drain-spot passive effects (`chunk/effect/*`: plant boost, grass
death, ore spawn, nether decay …)" and slice 3's choice table row "grass death's
other branches … the mod's decayed-leaves block is not carried". It is the
cheapest remaining family: the negative-spot/negative-area threshold, the
once-every-20-ticks driver and the deterministic target set already live in
`runtime.rs`/`lib.rs`, and the glue already writes whatever
`grass_die_replacement` returns — so this slice is one more branch plus its
block, with no new machine, renderer or API. `deep` tier, no tier change.
**Plant boost stays not ported**: the pin exposes `level_bone_meal` only on the
hidden `LevelsBackendMut`, with no public `ServerHost` wrapper, so a mod cannot
bonemeal an arbitrary position.

### The branch, read from the artefact first

`de/ellpeck/naturesaura/chunk/effect/GrassDieEffect.java` at tag `41.10` =
`70b93d37037f3559312834f0f42e824431090b64` (the commit in this file's header),
fetched from the upstream raw file and read before any edit. `update` checks
`calcValues` (the same `spot < 0 && area < 0`, `amount = min(300,
ceil(|aura|/100000/spotCount))`, `amount > 1`, `dist = clamp(|aura|/75000,5,75)`),
then for each scattered target within `dist`:

```java
if (block instanceof LeavesBlock) {
    newState = ModBlocks.DECAYED_LEAVES.defaultBlockState();
} else if (block instanceof GrassBlock) {
    newState = Blocks.COARSE_DIRT.defaultBlockState();
}
```

`getDisplayIcon()` also returns `DECAYED_LEAVES`. The artefact's exact target
set is therefore every `LeavesBlock`; at this pin the public SDK has no
class/tag test inside a tick, so the port matches the **14 vanilla leaves ids**
measured from the prepared 26.3 resources' `assets/minecraft/blockstates/*_leaves.json`
(`acacia`, `azalea`, `birch`, `cherry`, `dark_oak`, `flowering_azalea`, `jungle`,
`mangrove`, `oak`, `orange_poplar`, `pale_oak`, `red_poplar`, `spruce`,
`yellow_poplar`, all under `minecraft:`), pinned by a test that writes those ids
out independently of the implementation's constant. Decayed leaves themselves
extend `BlockImpl`, not `LeavesBlock`, so a second pass leaves them alone.

`BlockDecayedLeaves.java` at the same tag reads `Properties.of().strength(0.2F)
.sound(SoundType.GRASS).noOcclusion().randomTicks()` — a single-state block. Its
loot table drops itself only to silk touch, and its `randomTick` turns it to air.
The port carries the block and its silk-touch loot table; the **random-tick decay
is not ported** (no such hook in this slice, and the in-game assertion needs the
block to persist), recorded below.

### Red, before the glue (verbatim)

`cargo test` on the new test with `grass_die_replacement` still grass-only
(`ports/_shared/evidence/naturesaura/effect-leaf-red.log`, slot exit 101):

```
test runtime::tests::grass_die_turns_leaves_into_decayed_leaves ... FAILED
---- runtime::tests::grass_die_turns_leaves_into_decayed_leaves stdout ----
thread 'runtime::tests::grass_die_turns_leaves_into_decayed_leaves' (950304) panicked at src/runtime.rs:1036:13:
assertion `left == right` failed: leaves id minecraft:acacia_leaves
  left: None
 right: Some("naturesaura:decayed_leaves")
test result: FAILED. 25 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

Green: the same test passes after `LEAVES_BLOCKS` and the leaf branch are
written (`effect-leaf-green.log`), `cargo test` **26 passed, 0 failed**; the
glue (`grass_die_at`) needed no change — it already reads `grass_die_replacement`
and resolves the id to a state.

### Carry and deviations

`tools/assemble_content.py` now carries `decayed_leaves` from the kept jar
(SHA-1 `58e4f9a0…b8db`, checked by the tool): its blockstate, block/item models,
texture, item definition, loot table (upgraded to 26.3's singular `condition`),
creative-tab entry and a filtered `data/minecraft/tags/block/leaves.json` —
**8 new files**, with only the creative tab changed among the old ones
(`leaf-carry.log`). `stamp_license.py` re-ran, so both packed licence copies
keep the reviewer's exact first line `Copyright (c) 2021 Ellpeck`.

- **Single-state template.** The artefact's blockstate is one `""` variant
  (a plain `BlockImpl`, not a `LeavesBlock`), so the declaration uses
  `minecraft:stone` with `occludes: false`, hardness/resistance `0.2` and grass
  sounds — not `minecraft:oak_leaves`, whose template's `distance`/`persistent`/
  `waterlogged` states would not match the jar's variant. The model still uses
  the jar's `cutout_mipped` leaves look.
- **No random-tick decay.** Upstream's `randomTick` sets the block to air; no
  random-tick hook ships in this slice, so the carried block persists. Recorded
  as a gap, not a silent fix.
- **Id set, not `instanceof`.** Modded leaves outside the 14 vanilla ids are not
  targets; the e2e's oak leaves are, and the exact set is documented above.
- **Deterministic scatter** and **chunk discovery** are slice 3's deviations,
  unchanged.

### In-game assertion (phase K, fail-capable)

Two `minecraft:oak_leaves[persistent=true]` blocks 100 blocks apart (so neither
is in the other's 50-block area), 90 blocks from slice 3's grass spot. The first
gets `/naturesaura drain 240 200 40 2500000` (spot `-2,500,000`, radius-50 area
`-1,500,000`, count 1 → `amount 15`, `dist 20`); the second stays at spot 0.
After 45 ticks the drained block reads `naturesaura:decayed_leaves` and the
control still reads `minecraft:oak_leaves`. `SELFTEST=effect-leaf` asserts it is
*still* oak leaves and ends `EXIT:1`; the unmodded control cannot run
`/naturesaura drain` at all. Both the spot and the area are read with
`/naturesaura spot` and `/naturesaura aura` before and after, so the threshold
crossing is in the log. Verbatim from `e2e-launcher.log`:

```
== K: a drained spot turns leaves into decayed leaves; undrained leaves stay ==
  Aura spot at 240, 200, 40: 0
  Aura spot at 240, 200, 40: -2500000
  Nature's Aura at 240, 200, 40 (radius 50): area=-1500000 base=1000000 spots=-2500000 count=1
  Aura spot at 240, 200, 40: -2500000
  spot -2500000, area -1500000: the drained leaves became decayed leaves while the undrained leaves stayed oak
```

The inverted leg fails with
`FAIL: the drained leaves patch (selftest: must fail) is naturesaura:decayed_leaves, expected minecraft:oak_leaves`
(`e2e-selftest-effect-leaf.log`, `EXIT:1`). Phase I also asserts the new loot
table's silk-touch rule: a plain pickaxe drops nothing, a silk-touch pickaxe
drops exactly one `naturesaura:decayed_leaves` — a differential that would fail
if the loot condition were dropped. The five prior legs (aura/bloom/altar,
recipes, items/blocks/unknown ids, loot, grass death) stayed green; H/I were
extended from four to five blocks and seven to eight items.

### Delivery and verification (0.2.5)

`naturesaura.hmod` (in the port root, never `target/`): **62,307 B**, SHA-256
`e8ac2549a9583b4750e7307ce6a1df93b73c11d1685415dd84f86bdfc2c13361`, **70
entries**, no packed `Cargo.lock`. Two `rm -f Cargo.lock && cargo horizon-mod
build` runs were `cmp`-identical and forwarded (`Compiling naturesaura v0.2.5`);
`check` printed `naturesaura 0.2.5 … 62307 bytes`; `fits 0a875da` printed `made
for` and `fits 0b14f8a` printed `fits`; `verify-sdk-package.py` was **1/1**,
including *"package matches the tree"*. All four packed licence texts carry
`Copyright (c) 2021 Ellpeck` as their first copyright line, and the launcher
build's tag `native-0a875da-bdffb5a109ad` was verified the same way. The stale
0.2.4 tag `native-0a875da-0fb4e08164b6` was removed before the build; the game
log shows `Compiling naturesaura (1 of 1)`. `E2E_TMP`/`SOCK` came from
`launcher-game.sh env`, never `/tmp` for the game root. No local `Block`/`Item`
type or variant was introduced, so `fits` was not false-failed.

| Check | Command | Result |
|---|---|---|
| Runtime tests | `cargo test` (re-generated after the final build) | **26 passed**, 0 failed (`sdk-test.log`) |
| Lints / format | `cargo clippy --all-targets -- -D warnings` / `cargo fmt --check` | exit 0, 0 warnings / clean |
| Package, twice | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | 62,307 B, `cmp`-identical, forwarded to `AdLf-PC` (`sdk-build.log`) |
| Registry check | `cargo horizon-mod check naturesaura.hmod` | `naturesaura 0.2.5 …`, 62,307 B, sha `e8ac2549…3361`, exit 0 (`sdk-check.log`) |
| Fits pin | `cargo horizon-mod fits … --build 0a875da` | **`0a875da  made for`** (`sdk-fits.log`) |
| Fits other build | `cargo horizon-mod fits … --build 0b14f8a` | **`0b14f8a  fits`** (`sdk-fits-other.log`) |
| Package gate | `verify-sdk-package.py naturesaura` | **1/1**, "package matches the tree", no packed `Cargo.lock` |
| Dialect | `data_shape.py` on the tree | 7 recipe/loot files in the 26.3 dialect (`data-shape-leaf.log`) |
| Game build | `launcher-game.sh build naturesaura --port ports/naturesaura` | `Compiling naturesaura (1 of 1)`; tag `native-0a875da-bdffb5a109ad` (`launcher-build-0.2.5.log`) |
| In-game default | `build-slot.sh run --step e2e -- bash tools/e2e.sh` | A–I + J + K → `PASS` + **`EXIT:0`** (`e2e-launcher.log`) |
| Control | `CONTROL=1 GAME=$CONTROL_GAME` | `Unknown or incomplete command` → `FAIL` + **`EXIT:1`** (`e2e-launcher-control.log`) |
| Can fail | `SELFTEST=1` / `SELFTEST=effect` / `SELFTEST=effect-leaf` | conservation / grass / leaf inversions → `FAIL` + **`EXIT:1`** (three logs) |
| Log gate | `check-e2e-logs.py naturesaura-e2e --strict` | logs=6, ok=6, missing-exit=0, bad-exit=0 |

### Coverage added by this slice

| Family | In 0.2.5 | Status | Proof |
|---|---|---|---|
| grass-die leaf branch (`GrassDieEffect.update`) | `LeavesBlock → naturesaura:decayed_leaves`, 14 vanilla ids | **tested** | phase K: drained oak leaves → decayed leaves, undrained stay oak; `SELFTEST=effect-leaf` inverts it |
| leaf branch threshold | same `calcValues` as slice 3 | **tested** | `SELFTEST=effect-leaf` log's `/naturesaura spot`/`aura` readouts (`-2,500,000` spot, `-1,500,000` area) |
| carried `decayed_leaves` block, item, loot table, tag | blockstate/model/texture/item/loot/`#minecraft:leaves` | **tested** | phases H (give/place/read back, unknown id refused), I (plain pickaxe 0, silk touch 1) |
| the bush → air and nether-grass → netherrack branches, decayed leaves' random-tick decay, plant boost, ore spawn, nether decay | — | **not ported** | uncarried blocks/helpers (see the choice table and the deviations above) |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Next slice

- **Family:** the remaining drain-spot passive effects, starting with **ore
  spawn** (`chunk/effect/OreSpawnEffect`) if an ore block is carried, else the
  **nether-decay** branch of `GrassDieEffect`; both come from `FINDINGS.md` §3.1's
  "the aura drain-spot passive effects (`chunk/effect/*`: plant boost, grass
  death, ore spawn, nether decay …)" and slice 4's coverage row `not ported`.
  Plant boost stays excluded until the pin exposes a public "bonemeal this
  position" helper (`level_bone_meal` is still hidden on `LevelsBackendMut`).
- **Why it fits:** `deep` tier, same logic/machine shape — the threshold, driver
  and target set are shared, so each new branch is one block id and its carried
  block. Ore spawn needs an `naturesaura:*` ore carried rather than a vanilla
  ore (which would change the mod's product); nether decay needs the nether
  block set, also uncarried.
- **In-game assertion:** `ctl setblock` the source block at a drained spot
  (`/naturesaura drain … 2500000`, area `-1,500,000`), tick 45, and `ctl block`
  back the artefact's outcome; a spot ≥ 0 must leave the source block untouched.
  A `SELFTEST=effect-<family>` leg inverts the drained outcome to `EXIT:1`, and
  `/naturesaura spot`/`aura` prove the threshold crossing. The concrete expected
  ids must be read from the artefact at tag `41.10` before writing the brief —
  do not guess them from the family name.

## Slice 5 (2026-11-24) — `blocked(no-carried-ore-or-nether-block-set)`

The brief ordered the next drain-spot passive effect from the previous
`## Next slice`: ore spawn (`chunk/effect/OreSpawnEffect`) if an `naturesaura:*`
ore is carried, else the nether-decay branch of `GrassDieEffect`. **The
carried-block gate was checked first, from the artefact, and both candidates
failed it. No code, build, version or PR was made; 0.2.5 stays delivered.**

Full measurement with verbatim Java excerpts, jar paths and the port's carried
file list:
`ports/_shared/evidence/naturesaura/carried-block-gate-0a875da.md`.

### The ids, read from tag `41.10` (`70b93d3…`) before deciding

- `OreSpawnEffect.java`: fires on a **positive** spot with radius-30 area aura
  `> 2,000,000`, every 40 ticks, over base block `minecraft:stone` (Overworld)
  or `minecraft:netherrack` (Nether). Its outcome is **not an id**: `WeightedOre`
  holds a `ResourceLocation tag`, and the effect picks a member of
  `BuiltInRegistries.BLOCK.getTag(tag)` from `NaturesAuraAPI.OVERWORLD_ORES` /
  `NETHER_ORES`. Display icon `minecraft:diamond_ore`. It also requires an
  active `naturesaura:ore_spawn` effect powder (`DrainSpotEffects.init` →
  `EFFECT_POWDERS.put(OreSpawnEffect.NAME, 0x74edd8)`), a mechanic this port
  does not carry. The artefact has **0** `naturesaura:*` ore blockstates/models;
  the only "ore" hits are `WeightedOre.class`, guide-book entries and the
  `ore_spawn_powder` tree-ritual recipe. Substituting a vanilla ore would change
  the product → `blocked(no-carried-naturesaura-ore)`.
- `GrassDieEffect.java`'s nether branch is
  `block == ModBlocks.NETHER_GRASS → Blocks.NETHERRACK.defaultBlockState()`.
  `ModBlocks.NETHER_GRASS` is `naturesaura:nether_grass` (artefact paths:
  `assets/naturesaura/blockstates/nether_grass.json`, its block/item models,
  two textures and `data/naturesaura/loot_table/blocks/nether_grass.json`).
  This port carries exactly five blocks — `aura_bloom`, `nature_altar`,
  `gold_brick`, `infused_stone`, `decayed_leaves`
  (`tools/assemble_content.py:37`) — so the source block does not exist in a
  game built with this package, and the in-game assertion would be vacuous →
  `blocked(no-carried-naturesaura:nether_grass)`.
- Not silently substituted: the artefact's *separate* `NetherDecayEffect`
  (`naturesaura:nether_decay`, all-vanilla `glowstone→netherrack`,
  `nylium|netherrack→soul_soil`, `soul_soil→soul_sand` + fire) and
  `NetherGrassEffect` (grows `naturesaura:nether_grass`, powder-inhibited) are
  different families from the ordered `GrassDieEffect` branch.

### Coverage added by this stop

| Family | In 0.2.5 | Status | Proof |
|---|---|---|---|
| ore-spawn effect (`chunk/effect/OreSpawnEffect`) | — | **blocked(no-carried-naturesaura-ore)** | tag-driven outcome, no `naturesaura:*` ore in tag `41.10`; uncarried `ore_spawn` powder |
| grass-die nether-grass branch (`GrassDieEffect.update`) | — | **blocked(no-carried-naturesaura:nether_grass)** | source id `naturesaura:nether_grass` read from the jar; not in the port's 5 carried blocks |
| plant boost, random-tick decay, other 11 drain-spot effects | — | **not ported** | unchanged from slice 4 |

### Delivery state (unchanged)

No manifest bump, build, `check`, `fits` or e2e leg was run for this stop.
The delivered artifact remains `naturesaura.hmod`, **62,307 B**, SHA-256
`e8ac2549a9583b4750e7307ce6a1df93b73c11d1685415dd84f86bdfc2c13361`, 70
entries, version 0.2.5; its recorded gates are still `0a875da  made for` and
`0b14f8a  fits` (`sdk-fits.log`, `sdk-fits-other.log`). The six existing e2e
logs were re-checked read-only: `check-e2e-logs.py naturesaura-e2e --strict` →
logs=6, ok=6, missing-exit=0, bad-exit=0.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** pick up the *next* implementable passive-effect family only after
  the gate changes or a different family is chosen from `FINDINGS.md` §3.1.
  As of this pin there is none: ore spawn and the `GrassDieEffect` nether branch
  are `blocked(no-carried-ore-or-nether-block-set)`, plant boost stays excluded
  (`level_bone_meal` is hidden on `LevelsBackendMut`), and the remaining
  effects need uncarried items/entities (powders, aura containers, mobs).
- **Why it fits:** `deep` tier — same threshold/driver/target-set shape; no
  machine, renderer or API would be added. Re-check at a **new pin** before
  scheduling anything else (a new hook or a newly carried block is exactly what
  unblocks a stopped slice).
- **In-game assertion when unblocked:** `ctl setblock` the artefact's source
  block at a drained spot (`/naturesaura drain … 2500000`, radius-50 area
  `-1,500,000`), tick the effect's interval, `ctl block` back the artefact's
  exact outcome; a spot ≥ 0 under the same source block must stay untouched.
  A `SELFTEST=effect-<family>` leg inverts the drained outcome to `EXIT:1`, and
  `/naturesaura spot`/`aura` prove the threshold crossing. The concrete source
  and outcome ids must again be read from the artefact at the new pin.

## Slice — re-cut at SDK `11cd443` (0.2.6), no new behaviour family (2026-12-09)

**Version 0.2.6.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This is the campaign's mechanical
re-cut (ARCHITECTURE.md §5, 2026-12-09) plus the honest verdict on the family the previous
`## Next slice` asked for.

### Manifest diff (`ports/tools/repin-port.sh naturesaura --bump patch --print-diff`)

```diff
-version = "0.2.5"
+version = "0.2.6"
 [native]
 game = "26.3"
-horizon = "0a875da91dbb0fdcb7ba8c42c11341aa229af51a"
+horizon = "11cd4438f756aa5ed1fb90802dfde0cf7a9e38be"
 mixins = "e59da9094f0c2fdda6c627fe9eff22dec6a906f0"
```

SDK plan applied: `.horizon/sdk/build` -> `11cd443`, `sdk.json`/`surface.json` staged,
`api/crates` refreshed (the pin drops `horizon-mod-point-shape`), both retired SDK caches
(`0a875da`, `0b14f8a`) removed. `Cargo.toml`'s `version` was bumped to `0.2.6` to match the
manifest. **No source change**: `src/runtime.rs` and `src/lib.rs` are byte-identical to 0.2.5,
so this slice is a re-cut with no new behaviour family.

### Why no family: the gap list is still blocked, and that was re-measured at this pin

The previous `## Next slice` named the remaining drain-spot passive effects. Slice 5 already
returned `blocked(no-carried-ore-or-nether-block-set)` from the artefact; at this pin the two
gates were re-checked rather than assumed:

| Candidate | Gate check at `11cd443` | Verdict |
|---|---|---|
| ore spawn (`OreSpawnEffect`) | `tools/assemble_content.py:37` still carries 5 blocks; the jar's `data/naturesaura/` has **no** `naturesaura:*` ore blockstate/model; outcome is a tag (`OVERWORLD_ORES`), plus the uncarried `ore_spawn` powder | **blocked(no-carried-naturesaura-ore)** |
| `GrassDieEffect` nether branch | source id `naturesaura:nether_grass`; not in the 5 carried blocks | **blocked(no-carried-naturesaura:nether_grass)** |
| bush -> air branch | the artefact's `instanceof BushBlock` covers nearly every vanilla plant; at this pin a tick cannot class-test, so an id set would be a *different, far broader* effect than the jar's | **not ported (no faithful target set)** |
| plant boost | `level_bone_meal` is still hidden on `LevelsBackendMut`, with no public `ServerHost` wrapper | **blocked(no-public-bone-meal-helper)** |

The brief's instruction for that case is explicit: `blocked(<symbol>)` quoting the grep is a
complete result. It was not possible to take "the nearest unported family" either: every other
family in `FINDINGS.md` §3.1 needs uncarried items/entities (powders, aura containers, mobs,
worldgen) or the guide book. One candidate was examined and **rejected as a non-defect**: the
carried `gold_brick` recipe declares no `count`, and the jar's own
`data/naturesaura/recipe/gold_brick.json` also declares none — so "adding" a count would be
inventing a behaviour the artefact does not have, not fixing an upstream defect.

### Gates (all at `11cd443`, cargo forwarded to the remote box)

| Check | Command | Result |
|---|---|---|
| Runtime tests | `cargo test` (slot `na-test`) | **26 passed**, 0 failed |
| Lints | `cargo clippy --all-targets -- -D warnings` (slot `na-lint`) | exit 0, 0 warnings |
| Formatting | `cargo fmt --check` | clean |
| Package | `rm -f Cargo.lock && cargo horizon-mod build` (slot `na-build`) | built, copied to the port root |
| Registry check | `cargo horizon-mod check naturesaura.hmod` | `naturesaura 0.2.6 (native-mod, format native-1/11cd4438f…/e59da90…, for 26.3)`, **62,307 bytes**, sha256 `43804dbe51dadbcb64c0c27cf31686643a0931956c681fe46504479ea6867644`, exit 0 |
| Fits the pin | `cargo horizon-mod fits … --build 11cd443` | **`11cd443  made for`**, exit 0 |

**Trap recorded (cost one wrong reading).** `cargo horizon-mod check naturesaura.hmod` reads the
**port-root** copy, not `target/horizon-mod/`. The first run reported `0.2.5`/`0a875da` with the
same 62,307-byte size as the fresh build, which looks like a stale tool rather than a stale file.
The fresh `target/horizon-mod` package already named `0.2.6`/`11cd443`; copying it over the root
file is what made `check` truthful. Always copy, then check, then hash the copy.

**`fits` and the remote box.** `build-slot.sh` does not forward `HORIZON_SDK_BASE`, and the remote
runner has no signed channel, so a forwarded `fits` answers `sdk-…'s signature doesn't match
Horizon's release key` (the known self-signed-channel refusal from `repin-execution.md` §2, not a
corrupt download). The pin-built `cargo-horizon-mod` on this machine with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` answers `11cd443  made for`, and that is the
measurement recorded above.

### In-game legs (local, `launcher-game.sh build` + `tools/e2e.sh`)

Game build: `native-11cd443-f965fcabeea4`, `naturesaura 0.2.6`, `Compiling naturesaura (1 of 1)`.
One first attempt failed with the launcher's *"A native build or cache cleanup is running"* because
another port's `native-build` held `native/.build.lock`; it was **waited out, never killed**, and the
retry succeeded.

| Leg | Command | Result |
|---|---|---|
| Default | `bash tools/e2e.sh` | phases A–K all green -> **`PASS:`** + **`EXIT:0`** |
| Can fail | `SELFTEST=1 bash tools/e2e.sh` | **`FAIL: area + container (selftest, must fail) is 1134960, expected 1134961`** + **`EXIT:1`** |
| Log gate | `check-e2e-logs.py naturesaura --strict` | logs=6, ok=6, missing-exit=0, bad-exit=0 |
| Skills gate | `check-skills.py --notes ports/naturesaura --strict` | `Skills line present`, **SKILLS GATE: PASS** |

Evidence: `ports/_shared/evidence/naturesaura/repin-11cd443/` (`e2e-launcher.log`,
`e2e-selftest.log`, `launcher-build-0.2.6.log`, `REPORT.md`). No visual claim: the run is
`--offscreen`, but this slice adds no renderer, so no screenshot is asserted.

### Coverage moved by this slice

Nothing was moved to **tested** (no new family). Every family already marked `tested` in slices 2–4
stayed green under the new pin (26 unit tests, all 11 e2e phases), which is the point of a re-cut:
it proves the port still behaves after an identity change. The four candidates above stay at their
slice-5 verdicts, now measured at `11cd443` rather than carried forward.

### Delivery (0.2.6)

`ports/naturesaura/naturesaura.hmod`: **62,307 B**, SHA-256
`43804dbe51dadbcb64c0c27cf31686643a0931956c681fe46504479ea6867644`, 70 entries, no packed
`Cargo.lock`, `horizon-mod.toml` inside names `0.2.6` / `11cd443`.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Next slice

- **Family:** nothing in `chunk/effect/*` can move until a carried block exists for it. The
  cheapest genuine family that is *not* gated by an uncarried artefact is the **moss/flower/oak
  generator cap** recorded as a gap in "Gaps and deviations": upstream `canGenerateRightNow`
  refuses a generation that would push `area + toAdd > 2 * DEFAULT_AURA`. The port already owns
  the aura store and the `server_tick` driver, so this is one pure rule plus one hook site —
  `deep`-tier logic shape, no new block.
- **Why it fits:** it needs no uncarried block, item or entity; it is a `runtime.rs` predicate
  with a red-first unit test, and the in-game assertion is a readout the port already has
  (`/naturesaura aura` before and after a bloom at a chunk already at 2,000,000).
- **In-game assertion:** `/naturesaura drain` a chunk down to a deficit, plant a bloom, tick it,
  and assert `/naturesaura aura` stops at exactly `2 * 1,000,000` rather than overshooting; a
  chunk under the cap must still gain its full 150,000. A `SELFTEST=generator-cap` leg inverts the
  capped readout to `EXIT:1`. **Re-read the artefact's `canGenerateRightNow` at tag `41.10` before
  writing the brief** — the cap's exact comparison (`>` vs `>=`) must come from the source, not
  from this note.

## Slice — runtime leaf tag, no generated table (0.2.7, 2026-12-11)

**Version 0.2.7.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice closes PR #1859 item 4
(the reviewer blocker on the generated `LEAVES_BLOCKS` table). It was not published by this
job; the orchestrator appends it to PR #1859.

### Grep verdict first (evidence: `evidence/naturesaura/leaftag-grep.log`)

- Current table: `src/runtime.rs:597` `LEAVES_BLOCKS` (14 vanilla ids, generated from the
  prepared 26.3 blockstates per its doc comment), consumed only by
  `grass_die_replacement` (`src/runtime.rs:620`) from `grass_die_at`
  (`src/lib.rs:580-603`, call at :590).
- Runtime surface at this pin: `Host::block_in_tag(BlockKey, &str) -> Option<bool>`
  (`ports/_shared/sdk/11cd443/crates/horizon-mod-vocab/src/host/tags.rs:21`, merged tags,
  datapacks and content mods included, `None` before tags load), plus the `Tags` service
  (`world/tags.rs:24,73,93`). A working consumer of the same idiom is
  `ports/mob_grinding_utils/src/machine.rs:309-314`.
- Verdict: **runtime query implemented; no deferral and no `blocked(...)` needed.**

### Red, then green

Red (new signature in the tests only, `evidence/naturesaura/leaftag-red.log`, slot exit 101):
11 x `error[E0061]: this function takes 1 argument but 2 arguments were supplied`, because
`grass_die_replacement` still took only the block id.

Green: `grass_die_replacement(block, in_leaves_tag)` now classifies
`minecraft:oak_leaves` with `Some(true)` as decayed leaves, a custom
`examplemod:custom_leaves` with `Some(true)` as decayed leaves (the coverage the static
table could not reach), `minecraft:stone` with `Some(false)` as nothing, oak leaves with
`Some(false)` or `None` as nothing (tag removed it, or tags not loaded), grass block as
coarse dirt regardless of the tag answer, and `naturesaura:decayed_leaves` with `Some(true)`
as nothing. `cargo test` is **26 passed, 0 failed** (`leaftag-test.log`).

### The change

- `src/runtime.rs`: `LEAVES_BLOCKS` and its generated-id doc are **deleted** (no match for
  `LEAVES_BLOCKS` remains in `src/`). `grass_die_replacement` takes the tag answer;
  `LEAVES_TAG = "minecraft:leaves"` names it.
- `src/lib.rs` (`grass_die_at`): reads the `BlockKey` once, asks
  `host.block_in_tag(block_key, LEAVES_TAG)`, and passes the `Option<bool>` to the runtime
  rule. The write path is unchanged.
- Coverage difference, stated plainly: in an unmodified game the merged tag holds the same
  14 vanilla leaves as the old table, so behaviour is identical there. A datapack or mod
  leaf added to `minecraft:leaves` is now decayed (before: missed); a leaf a datapack
  removed from the tag is now left alone (before: still decayed).
- Self-reference trap kept closed: our content adds `naturesaura:decayed_leaves` to
  `minecraft:leaves` (`data/minecraft/tags/block/leaves.json`), and upstream targets
  `LeavesBlock` instances, which decayed leaves are not — so the pure rule excludes that
  one id before the tag test, and a second pass still leaves it alone.
- Version bumped 0.2.6 to 0.2.7 (`horizon-mod.toml` and `Cargo.toml`) because the leaf set
  now follows the installed tag. No content file changed.

### Ladder (all through `build-slot.sh`; `BUILD_LOCAL=1` only for the scoped `check`/`fits` step)

`check`/`fits` ran local because the remote runner cannot verify the signed SDK channel
(`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`, the recorded repin trap); every
other step was forwarded with `BUILD_LOCAL` unset.

| Check | Result |
|---|---|
| `cargo test` | **26 passed**, 0 failed, exit 0 (`leaftag-test.log`) |
| `cargo clippy --all-targets -- -D warnings` | exit 0 (`leaftag-clippy.log`) |
| `cargo fmt --check` | clean, exit 0 (`leaftag-fmt.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`leaftag-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` | `naturesaura 0.2.7 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 62564 bytes, sha256 `f8303690261870135c442ef780fdc3b7e5115e9246b6670c25dfb6dd5ef71005`, exit 0 |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` | `11cd443  made for`, exit 0 (`leaftag-check-fits.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-c0c4989a9292`, version 0.2.7 (`leaftag-launcher-build.log`) |

### In-game proof (phases A-L, one run; evidence in `repin-11cd443/`)

Default run: `PASS:` + `EXIT:0` (`e2e-launcher.log`), with phases A-I (aura, bloom, altar,
recipes, items/blocks, loot), J (grass), K (leaves) and the new L all green in the same run:

```
== K: a drained spot turns leaves into decayed leaves; undrained leaves stay ==
  Aura spot at 240, 200, 40: -2500000
  Nature's Aura at 240, 200, 40 (radius 50): area=-1500000 base=1000000 spots=-2500000 count=1
  spot -2500000, area -1500000: the drained leaves became decayed leaves while the undrained leaves stayed oak
== L: the runtime leaves tag: stone at a drained spot is not a leaf and stays stone ==
  Aura spot at 300, 200, 40: -2500000
  Nature's Aura at 300, 200, 40 (radius 50): area=-1500000 base=1000000 spots=-2500000 count=1
  spot -2500000, area -1500000: stone at the drained spot stayed stone while the drained oak leaves of phase K are decayed leaves
```

Fail-capable leg: `SELFTEST=leaftag` asserts the drained stone **is** decayed leaves and
fails (`e2e-selftest-leaftag.log`):

```
FAIL: the drained stone patch (selftest: must fail) is minecraft:stone, expected naturesaura:decayed_leaves
EXIT:1
```

The harness `fail()` now prints its verdict after the log dump, so `FAIL:` sits in the log
tail `check-slice.py` scans (before this slice the repin selftest log failed that scan).

| Gate | Command | Result |
|---|---|---|
| Slice gate | `python3 ports/tools/check-slice.py naturesaura --strict` | exit 0 |
| Log gate | `python3 ports/tools/check-e2e-logs.py naturesaura --strict` | logs=7, ok=7, exit 0 (also `naturesaura-e2e`: logs=7, ok=7) |

### Coverage moved by this slice

| Family | In 0.2.7 | Status | Proof |
|---|---|---|---|
| grass-die leaf branch (`GrassDieEffect.update`, `LeavesBlock` target set) | runtime `minecraft:leaves` tag via `block_in_tag`; generated table deleted | **tested** | unit tests (oak in tag, custom mod leaf in tag, stone out, `None` inert, decayed excluded); phase K drained oak leaves decay while undrained stay oak; phase L drained stone stays stone in the same run; `SELFTEST=leaftag` inverts the stone assertion to `EXIT:1` |
| everything from slices 1-4 (aura store, bloom, altar, recipes, grass branch, loot, carried blocks/items) | unchanged code and content | **tested (unchanged)** | phases A-J green in the same default run; 26 unit tests green |

### Delivery (0.2.7)

`ports/naturesaura/naturesaura.hmod`: **62,564 B**, SHA-256
`f8303690261870135c442ef780fdc3b7e5115e9246b6670c25dfb6dd5ef71005`, 70 entries, no packed
`Cargo.lock`. Changelog for the PR append: the leaf branch of the grass-death effect no
longer matches a baked list of 14 vanilla leaf ids; it queries the installed game's merged
`minecraft:leaves` tag at runtime, so mod and datapack leaves decay and leaves removed
from the tag do not, with decayed leaves themselves still never re-targeted. Proven in
game in phases K and L with a `SELFTEST=leaftag` inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

## Next slice

- **Family:** the **moss/flower/oak generator cap** recorded as a gap in "Gaps and
  deviations": upstream `canGenerateRightNow` refuses a generation that would push
  `area + toAdd > 2 * DEFAULT_AURA`. No drain-spot effect family can move first (ore spawn
  and the nether-grass branch stay `blocked(...)` from slice 5, re-measured at `11cd443`).
- **Why it fits:** `deep` tier logic shape with no uncarried block, item or entity — one
  pure `runtime.rs` predicate plus the bloom's generation site, red-first unit test.
- **In-game assertion:** `/naturesaura drain` a chunk's spot deep, plant a bloom so its
  150,000 would overshoot `2 * 1,000,000`, tick it, and assert via `/naturesaura aura`
  that the area stops at exactly 2,000,000; a chunk under the cap must still gain its
  full 150,000. A `SELFTEST=generator-cap` leg inverts the capped readout to `EXIT:1`.
  **Re-read the artefact's `canGenerateRightNow` at tag `41.10` before writing the
  brief** — the cap's exact comparison must come from the source, not from this note.

## Generator cap derivation (2026-12-11) — blocked(no-gated-generator-call-site)

**Pin `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.
This slice re-derived the cap from upstream tag `41.10` (`70b93d37037f3559312834f0f42e824431090b64`,
shallow clone read via `git show`; full excerpts in
`ports/_shared/evidence/naturesaura/generatorcap-derivation.log`) before writing any
code, and stopped: **the brief's bloom vehicle contradicts the artefact.** No code,
version bump or package change was made; **0.2.7** (62,564 B, sha256
`f8303690261870135c442ef780fdc3b7e5115e9246b6670c25dfb6dd5ef71005`) stands delivered.
Changelog for this slice: none — there is no product change to publish.

### Upstream semantics, cited

- `IAuraChunk.DEFAULT_AURA = 1000000` (`api/aura/chunk/IAuraChunk.java:25`).
- `BlockEntityImpl.canGenerateRightNow(int toAdd)` (`blocks/tiles/BlockEntityImpl.java:137-145`):
  if `wantsLimitRemover()` and the block below is `ModBlocks.GENERATOR_LIMIT_REMOVER`,
  return `true`; else `aura = IAuraChunk.getAuraInArea(level, worldPosition, 35)` and
  return `aura + toAdd <= IAuraChunk.DEFAULT_AURA * 2`. So the comparison is
  **allow-on-equal** (`<=`): generation landing exactly on `2 * DEFAULT_AURA` is
  permitted, and any overshoot **refuses the whole generation** — it does not clamp
  the area to the cap. The area is radius **35** around the generator, not one chunk.
- `InternalHooks.getAuraInArea` (`InternalHooks.java:126-130`): `DEFAULT_AURA` plus the
  spot sum over chunks with spots in the radius (`getAuraAndSpotAmount` left half) —
  the same accounting as this port's `area_aura` (`src/lib.rs:160-169`).
- `BlockEntityImpl.generateAura(int)` (`BlockEntityImpl.java:161-165` region) itself has
  **no cap check**: it stores into the lowest spot in radius 35 until placed. Gating
  is at the call sites.
- Generators that **do** gate on `canGenerateRightNow`: moss (`toAdd = 5000`,
  `BlockEntityMossGenerator.java:51-53`), flower (`addAmount = 25000`, diminished by
  recent consumption, `:55-59`), oak (`toAdd = 100000`, `BlockEntityOakGenerator.java:26-29`),
  and also animal, firework, potion, slime-split and projectile generators. Moss,
  flower and oak (among others) override `wantsLimitRemover()` to `true`.
- The **bloom does not gate**: `BlockEntityAuraBloom.tick` (`:23-28`) calls
  `this.generateAura(150000)` unconditionally on its first tick and clears
  `justGenerated`. Its class does not override `wantsLimitRemover()` (base default
  `false`, `BlockEntityImpl.java:153` region).

### Port side, gate verdict

- The port's only generator path is the bloom: `generate_aura` (`src/lib.rs:250-263`,
  the `BlockEntityImpl.generateAura` analogue, radius `GENERATE_RADIUS = 35`,
  `src/runtime.rs:25`) called once from `BloomPart::block_entity_tick`
  (`src/lib.rs:304`) with `BLOOM_GENERATED_AURA = 150_000` (`src/runtime.rs:21`).
  There is **no moss, flower or oak generator in the port**: `BLOCKS` in
  `tools/assemble_content.py` carries exactly five blocks (`aura_bloom`,
  `nature_altar`, `gold_brick`, `infused_stone`, `decayed_leaves`), and the only
  trace of the three generators is their lang keys in the carried `en_us.json`.
- Verdict: **blocked(no-gated-generator-call-site)**. Capping the bloom would invent
  a behaviour upstream does not have (the brief's in-game expectation — plant a bloom
  that would overshoot and watch the area stop at exactly 2,000,000 — is also not the
  upstream refusal shape, which leaves the area unchanged rather than clamped).
  Per the campaign rule, the artefact wins over the brief. Ore-spawn and nether-grass
  families stay `blocked(...)` untouched, as ordered.
- The pure predicate is nevertheless fully specified above for the slice that carries
  a gated generator: `can_generate(area, to_add, limit_remover_below) =
  limit_remover_below || area + to_add <= 2 * DEFAULT_AURA`, with `saturating_add`
  at the port's `i32` widths.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** carry the **moss generator** (`BlockEntityMossGenerator`, the cheapest
  gated generator: `toAdd = 5000`, `wantsLimitRemover() = true`, tick every 20 ticks
  over a range-2 cube) together with the cap predicate above. It comes from the
  "Gaps and deviations" generator-cap row updated by this slice; flower (25,000
  diminished) and oak (100,000, scheduled big trees) follow the same predicate.
  Ore spawn and the nether-grass branch stay `blocked(...)` from slice 5.
- **Why it fits:** `deep` tier logic shape — one carried block + item, one block-entity
  Part, and the pure cap predicate this slice derived. The conversion table is
  `NaturesAuraAPI.BOTANIST_PICKAXE_CONVERSIONS` (`api/NaturesAuraAPI.java:50`, filled
  in `NaturesAuraAPI.init`); upstream converts the chosen block **even when generation
  is refused** (`BlockEntityMossGenerator.java:60-61`, outside the gate), which the
  in-game leg must assert rather than assume.
- **In-game assertion:** tune a radius-35 area to exactly `2,000,000 - 5,000` (blooms
  plus `/naturesaura drain` adjustments, read back with `/naturesaura aura <x> <y> <z> 35`),
  place the moss generator over a convertible block below the cap and tick 20+: assert
  the parsed area gains exactly 5,000 and the block converted; then at area
  `2,000,000` (no limit remover below) tick again: assert the block still converted
  but the parsed area is unchanged at 2,000,000 (refusal, not clamp), and with
  `naturesaura:generator_limit_remover` below it the same generation gains its 5,000.
  `SELFTEST=generator-cap` inverts the refused-area assertion to `EXIT:1`. Re-read
  `BlockEntityMossGenerator` and the `BOTANIST_PICKAXE_CONVERSIONS` table at tag
  `41.10` before writing the brief — do not guess the conversion set.

## Slice — the moss generator and the generator cap (0.2.8, 2026-12-11)

**Version 0.2.8.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries the moss
generator (the Swamp Homi) with the cap predicate derived in the previous section,
closing the generator-cap gap for this one gated generator. It was not published by
this job; the orchestrator appends it to PR #1859.

### Upstream semantics, re-derived at tag 41.10 (evidence: `mossgenerator-derivation.log`)

- `BlockEntityMossGenerator.tick`: server side, only when `gameTime % 20 == 0`.
  It scans the range-2 cube (x, y, z each -2..2) in x-outer, y, z-inner order for
  blocks whose state is a key of `BOTANIST_PICKAXE_CONVERSIONS.inverse()`, picks one
  at random, then: `toAdd = 5000`; if `canGenerateRightNow(5000)` it generates the
  aura, else it spawns cannot-generate particles; **either way it then converts the
  chosen block** (`level.setBlockAndUpdate` outside the gate). `wantsLimitRemover()`
  is true, so `naturesaura:generator_limit_remover` directly below bypasses the cap.
- The conversions (`ModRecipes.init`, `api/NaturesAuraAPI.java:50` declaration):
  cobblestone to mossy cobblestone, stone bricks to mossy stone bricks, cobblestone
  wall to mossy cobblestone wall, stone brick wall to mossy stone brick wall (all
  default states). The generator walks the map **backwards**: it strips mossy blocks
  to their clean block and generates aura for doing so. Config-added pairs are not
  carried.
- `recentlyConvertedMossStones` only gains entries from the botanist's pickaxe (or a
  chisel-like held item) converting a clean block to mossy. Neither item is carried,
  so the exclusion list is always empty in this port; the generator's scan therefore
  needs no recent-list. Recorded deviation, vacuous here.
- `BlockMossGenerator`: strength 2.5, stone sounds, single-state cube.
  `BlockGeneratorLimitRemover`: strength 2.0, stone sounds; its block entity is an
  empty subclass used only by its renderer, so the port carries it as a plain block
  whose id below a generator is the whole gameplay. Both blocks are in the jar's
  pickaxe-mineable tag and drop themselves (survives_explosion loot). Their crafting
  recipes need `token_*` items this port does not carry, so **neither recipe is
  carried** (dead data otherwise).

### Red, then green

Red (new tests only, `moss-red.log`, slot exit 101): `can_generate`,
`moss_conversion`, `moss_targets`, `MOSS_GENERATOR_AURA`, `MOSS_GENERATOR_RANGE`
and `MOSS_GENERATOR_TICKS` did not exist (21 compile errors). Green: **29 passed**
(26 before + cap equality/overshoot/saturation, the four mossy-to-clean pairs with
clean-block negatives, and the range-2 scan order with out-of-range exclusion),
`moss-green.log` and the post-glue `moss-lint.log` / `sdk-test.log`.

Deviation recorded in `runtime.rs`: upstream picks a random candidate; the port
takes the first in upstream scan order, so repeated ticks strip the cube in a fixed
order and the end state is the same. Matching is by block id and the write is the
clean block's default state, as upstream's table holds default states.

### The change

- `src/runtime.rs`: `can_generate(area, to_add, limit_remover_below)`,
  `moss_conversion`, `moss_targets` and the three constants above.
- `src/lib.rs`: `MossPart` (a block-entity Part on the new `moss_generator` type),
  gated on `game_time % 20`, reading the area at radius 35 and the block below,
  generating only through the predicate, and converting the chosen block either
  way. The bloom is untouched and stays uncapped, as upstream.
- `tools/assemble_content.py`: `moss_generator` and `generator_limit_remover`
  carried from the kept jar (8 new asset files each side plus the limiter's `_top`
  texture, both horizon block declarations, both loot tables, creative tab and
  pickaxe tag entries; `moss-carry.log`, `data_shape.py` green on tree and package).
- E2e phase M, and phases H/I extended from five blocks and eight items to seven
  and ten. Version bumped 0.2.7 to 0.2.8 in `horizon-mod.toml` and `Cargo.toml`.

### In-game proof (phase M, one run with A-L; evidence `naturesaura-e2e/e2e-launcher.log`)

Tuning used only existing surfaces: seven blooms in radius 35 (+150,000 each) and
one `/naturesaura drain` of 55,000 on a bloom spot, read back at radius 35.

```
Nature's Aura at 360, 200, 40 (radius 35): area=1995000 base=1000000 spots=995000 count=7
Nature's Aura at 360, 200, 40 (radius 35): area=2000000 base=1000000 spots=1000000 count=8
area 2000000: the moss generator stripped the mossy cobblestone and generated exactly 5000
Nature's Aura at 360, 200, 40 (radius 35): area=2000000 base=1000000 spots=1000000 count=8
area 2000000: at the cap the block converted but no aura was generated
Nature's Aura at 360, 200, 40 (radius 35): area=2005000 base=1000000 spots=1005000 count=8
area 2005000: with the generator limit remover below, the moss generator generated its 5000 past the cap
```

Below the cap the mossy cobblestone became `minecraft:cobblestone` and the parsed
area gained exactly 5,000 (1,995,000 to 2,000,000). At exactly 2,000,000 without a
remover the mossy stone bricks still became `minecraft:stone_bricks` while the
parsed area stayed 2,000,000 (refusal, not a clamp). With
`naturesaura:generator_limit_remover` below, the next mossy cobblestone converted
and the area gained its 5,000 to 2,005,000. `SELFTEST=generator-cap` inverts the
refused-area assertion to `FAIL: the capped area (selftest: must fail) is 2000000,
expected 2005000` + `EXIT:1` (`e2e-selftest-generator-cap.log`); `SELFTEST=1`
inverts the altar conservation to `EXIT:1`; the unmodded control leg shows no
`/naturesaura` command and no bloom block (`e2e-launcher-control.log`). Phases
A-L (bloom, altar, recipes, items/blocks/loot, grass death, leaf tag, stone tag)
stayed green in the same default run.

### Ladder (all through `build-slot.sh`; `BUILD_LOCAL=1` only for the scoped `check`/`fits` step)

`check`/`fits` ran local because the remote runner cannot verify the signed SDK
channel (`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`, the recorded repin
trap); every other step was forwarded with `BUILD_LOCAL` unset. The e2e leg stayed
local through a leased `--step e2e` run (the script names absolute local paths and
launches `--offscreen`).

| Check | Result |
|---|---|
| `cargo test --offline` | **29 passed**, 0 failed, exit 0 (`moss-lint.log`, `sdk-test.log`) |
| `cargo clippy --all-targets --offline -- -D warnings` | exit 0 (`sdk-clippy.log`) |
| `cargo fmt --check` | clean, exit 0 (`moss-fmt.log`, `sdk-fmt.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`moss-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (local) | `naturesaura 0.2.8 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 70984 bytes, sha256 `f1de694c4308083a3a539233ee77d4ceb0503562fb89ddd0143760f9d56b7fdd`, exit 0 |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (local) | `11cd443  made for`, exit 0 (`moss-check-fits.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-b9e79bf9c726` (`moss-launcher-build.log`) |
| E2e default | phases A-M, `PASS:` + `EXIT:0` (`naturesaura-e2e/e2e-launcher.log`) |
| Can fail | `SELFTEST=generator-cap` and `SELFTEST=1` -> `FAIL` + `EXIT:1` |
| Control | `CONTROL=1` -> unknown command/block in the unmodded game |

Evidence trap worth recording: a forwarded run's evidence pull-back overwrote
same-named canonical logs (`sdk-test.log` and friends) with stale remote copies, so
a fresh forwarded run looked like a 0.2.5 tree. The remote tree itself was current
(checked over ssh: 0.2.8, 29 tests); the slice's own `moss-*` logs were unaffected
and are the cited evidence, with the canonical names restored from them.

### Coverage moved by this slice

| Family | In 0.2.8 | Status | Proof |
|---|---|---|---|
| moss generator (`BlockEntityMossGenerator`, range-2 moss stripping) | 20-tick Part, four inverse conversions, deterministic first-target pick | **tested** | 3 unit tests; phase M: mossy cobblestone and mossy stone bricks stripped to clean, limiter-assisted third conversion in the same run |
| generator cap (`canGenerateRightNow`, moss call site) | `can_generate` predicate, radius-35 area, limit-remover-below bypass | **tested** | unit tests (equality allowed, overshoot refused, saturation, remover bypass); phase M parsed areas 1,995,000 -> 2,000,000 -> unchanged 2,000,000 -> 2,005,000 with remover; `SELFTEST=generator-cap` inverts the refused assertion |
| carried `moss_generator` and `generator_limit_remover` blocks, items, loot tables | blockstate/models/textures (incl. the limiter `_top`), declarations, loot, pickaxe tag, creative tab | **tested** | phases H (give/place/read back, 10 items / 7 blocks), I (both drop themselves), M (generator ticks, limiter read below it) |
| flower generator (25,000 diminished) and oak generator (100,000) | — | **not ported** | uncarried blocks; the cap predicate they share is now in `runtime.rs` and unit-tested, with no gated call site for them yet |
| botanist's pickaxe conversions (forward direction) and the two new blocks' recipes | — | **not ported** | pickaxe and `token_*` items are uncarried; the conversions table's inverse is what the moss generator uses |
| everything from slices 1-4 and the leaf-tag slice | unchanged code paths | **tested (unchanged)** | phases A-L green in the same default run; 29 unit tests green |

### Delivery (0.2.8)

`ports/naturesaura/naturesaura.hmod`: **70,984 B**, SHA-256
`f1de694c4308083a3a539233ee77d4ceb0503562fb89ddd0143760f9d56b7fdd`, 85 entries, no
`Cargo.lock` packed. Changelog for the PR append: the moss generator (Swamp Homi)
now strips moss from a block in its range-2 cube every 20 ticks and generates
5,000 aura for it, gated by the upstream cap — at a radius-35 area of 2,000,000 it
still converts but generates nothing, and a generator limit remover below it lifts
the cap. Proven in game in phase M at parsed areas 1,995,000, 2,000,000 (capped,
unchanged) and 2,005,000 (remover below), with a `SELFTEST=generator-cap`
inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the **flower generator** (`BlockEntityFlowerGenerator`, the cheapest
  remaining gated generator after moss: `addAmount = 25000` diminished by recent
  consumption, `wantsLimitRemover() = true`, gated on `canGenerateRightNow` at
  `BlockEntityFlowerGenerator.java:55-59`) together with its flower block, reusing
  the cap predicate this slice landed. It comes from the generator-cap gap row
  above, whose flower/oak remainder this slice left open. Ore spawn and the
  nether-grass branch stay `blocked(...)` from slice 5.
- **Why it fits:** `deep` tier logic shape — one carried block + item and one
  block-entity Part beside the moss precedent, with the cap predicate already
  unit-tested. The diminishing rule (recent aura consumption in the area) must be
  re-read at tag 41.10 before the brief; do not guess its window or factor.
- **In-game assertion:** tune a radius-35 area to `2,000,000 - 25,000`, place the
  flower generator over its flower(s) with no recent consumption, tick it, and
  assert via `/naturesaura aura <x> <y> <z> 35` that the parsed area gains exactly
  its diminished amount (25,000 on a fresh area) and the flower was consumed or
  marked used as upstream does; at `2,000,000` without a limit remover assert the
  parsed area is unchanged; with `generator_limit_remover` below assert the gain.
  A `SELFTEST=flower-cap` leg inverts the capped assertion to `EXIT:1`, and the
  moss phase M stays green in the same run.

## Slice — the flower generator (0.2.9, 2026-12-12)

**Version 0.2.9.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries the flower
generator with its diminishing rule, closing the generator-cap gap for this second
gated generator. It was not published by this job; the orchestrator appends it to
PR #1859.

### Upstream semantics, re-derived at tag 41.10 (evidence: `flowergenerator-derivation.log`)

- `BlockEntityFlowerGenerator.tick` (`:34-91`): server side, `gameTime % 10 == 0`.
  Scans x -3..=3 outer, y -1..=1, z -3..=3 inner for blocks in
  `BlockTags.SMALL_FLOWERS` (`minecraft:small_flowers`), picks one at random.
  `addAmount = 25000`; `toAdd = max(0, addAmount - curr * 100)` where `curr` is
  `consumedRecently[state]` (per-generator map keyed by `BlockState`).
- The gate (`:57-64`): only when `toAdd > 0`, and only when the level's aura type
  is similar to `TYPE_OVERWORLD` (present only in `minecraft:overworld`,
  `api/NaturesAuraAPI.java:55`, `BasicAuraType` dimensions) **and**
  `canGenerateRightNow(toAdd)` (radius-35 area + toAdd <= 2,000,000, allow-on-equal,
  limit remover below bypasses; `wantsLimitRemover() = true` at `:96-98`) does it
  `generateAura(toAdd)`; otherwise the amount is zeroed (aura only).
- **After** the gate, unconditionally (`:66-75`, the moss order verified from the
  jar): every other counter decrements by 1 when positive, the chosen flower's
  counter gains 5, and `level.removeBlock(pos, false)` removes the flower. So a
  capped, non-Overworld or fully diminished (curr >= 250) consumption still
  consumes the flower and still advances the counters.
- Persistence (`:100-133`): `consumed_recently` saved as a list of
  `{block, amount}` and restored keyed by the block's default state. The port
  keys by block id throughout (its persisted form collapses the same way;
  recorded deviation).
- `BlockFlowerGenerator` (`:18`): wood sounds, strength 2F, single-state
  `cube_bottom_top`. Its jar recipe needs the uncarried `token_joy`, so it is not
  carried; it is **not** in the jar's pickaxe tag (no `IPickaxeBreakable`), so the
  port does not add it there either. Its loot drops itself.

### Red, then green

Red (new tests only, `flower-red.log`, slot exit 101): `flower_diminished`,
`FlowerConsumed`, `flower_targets` and the six constants did not exist (24 errors).
Green: **34 passed** (29 before + diminished amounts 0/5/249/250/251/MAX, the
1,975,000 tune + cap + remover predicate, consume bookkeeping with decay-to-zero
and the curr-250-still-counts case, saved-entry round trip, and the range-3/±1
scan order with out-of-box and not-in-tag exclusions), `flower-green.log` and the
post-glue `flower-lint.log`.

Deviations, recorded in `runtime.rs`: upstream's random candidate pick becomes
the first in scan order (moss precedent); counters key by block id, not full
`BlockState`; a tag answer of `None` (tags not loaded) is inert, as the leaf
branch treats it; cannot-generate particles are not ported (no client packet
surface here, moss precedent).

### The change

- `src/runtime.rs`: `flower_diminished`, `FlowerConsumed` (with `consume`
  returning the pre-bookkeeping amount), `flower_targets`, and the constants
  above (`SMALL_FLOWERS_TAG` included).
- `src/lib.rs`: `FlowerPart` on the new `flower_generator` block-entity type.
  Every 10 ticks it probes the box through the installed game's merged
  `minecraft:small_flowers` tag (`Host::block_in_tag`), gates on Overworld +
  `can_generate` at the diminished amount, then updates and saves the counters
  (`consumed_recently` list in the BE compound, upstream's shape) and sets the
  flower to air — gate first, bookkeeping and removal either way, as upstream.
- `tools/assemble_content.py`: `flower_generator` carried from the kept jar
  (blockstate, block/item models, both textures, item definition, declaration,
  loot table, creative-tab entry; `flower-carry.log`). The declaration's
  `sounds` first named `minecraft:wood`, which the content root refuses
  (*sounds minecraft:wood is not a block* — the first e2e launch crashed on it);
  it now names `minecraft:oak_planks`, the wood-sounding template block.
- E2e phase N, and phases H/I extended from seven blocks and ten items to eight
  and eleven. Version bumped 0.2.8 to 0.2.9 in `horizon-mod.toml` and
  `Cargo.toml`.

### In-game proof (phase N, one run with A-M; evidence `naturesaura-e2e/e2e-launcher.log`)

Tuning used only existing surfaces: seven blooms at x+6..+12 (outside the
generator's range-3 scan, so a tuning bloom is never a candidate) plus one
`/naturesaura drain` of 75,000, read back at radius 35.

```
Nature's Aura at 440, 200, 40 (radius 35): area=1975000 base=1000000 spots=975000 count=7
Nature's Aura at 440, 200, 40 (radius 35): area=2000000 base=1000000 spots=1000000 count=8
area 2000000: the flower generator consumed the poppy and generated exactly 25000
Nature's Aura at 440, 200, 40 (radius 35): area=2000000 base=1000000 spots=1000000 count=8
area 2000000: at the cap the poppy was consumed but no aura was generated
Nature's Aura at 440, 200, 40 (radius 35): area=2024000 base=1000000 spots=1024000 count=8
area 2024000: with the generator limit remover below, the flower generator generated its diminished 24000 past the cap
```

Below the cap a fresh poppy (curr 0) was removed and the parsed area gained
exactly 25,000 (1,975,000 to 2,000,000). At exactly 2,000,000 without a remover
the second poppy was still removed while the area stayed 2,000,000. With
`naturesaura:generator_limit_remover` below, the third poppy was removed and the
area gained its diminished 24,000 (curr 10 after two consumptions) to 2,024,000.
Fail-capable legs: `SELFTEST=flower-cap` inverts the refused-area assertion —
`FAIL: the capped flower area (selftest: must fail) is 2000000, expected 2024500`
+ `EXIT:1` (`e2e-selftest-flower-cap.log`); `SELFTEST=1` inverts the altar
conservation to `EXIT:1`; the unmodded control leg shows `Unknown or incomplete
command` for `/naturesaura aura` and `Unknown block type
'naturesaura:aura_bloom'` in the same build with no package, then the modded run
passes all phases in that same log (`e2e-launcher-control.log`, `EXIT:0`).
Phases A-M (bloom, altar, recipes, items/blocks/loot, grass death, leaf tag,
stone tag, moss generator) stayed green in the same default run.

### Ladder (all through `build-slot.sh`; `BUILD_LOCAL=1` only for the scoped `check`/`fits` step)

`check`/`fits` ran local because the remote runner cannot verify the signed SDK
channel (`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`, the recorded repin
trap); every other cargo step was forwarded with `BUILD_LOCAL` unset. The e2e
legs stayed local through leased `--step e2e` runs (the script names absolute
local paths and launches `--offscreen`).

| Check | Result |
|---|---|
| `cargo test --offline` | **34 passed**, 0 failed, exit 0 (`flower-lint.log`, `flower-green.log`) |
| `cargo clippy --all-targets --offline -- -D warnings` | exit 0 (`flower-lint.log`) |
| `cargo fmt --check` | clean, exit 0 (`flower-lint.log`, after five manual formatting fixes from its first diff) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`flower-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (local) | `naturesaura 0.2.9 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 77664 bytes, sha256 `1d7cc3142edbdcc34bceb4dfa62098ba0b69c10fd89ed14d0a83537beed66510`, exit 0 (`flower-check-fits.log`) |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (local) | `11cd443  made for`, exit 0 (`flower-check-fits.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree (`flower-verify-package.log`) |
| `data_shape.py` on tree and package | 10 recipe/loot files in the 26.3 dialect, exit 0 (`flower-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-faf31adfd3e4` (`flower-launcher-build.log`) |
| E2e default | phases A-N, `PASS:` + `EXIT:0` (`naturesaura-e2e/e2e-launcher.log`) |
| Can fail | `SELFTEST=flower-cap` -> `FAIL: the capped flower area (selftest: must fail) is 2000000, expected 2024500` + `EXIT:1`; `SELFTEST=1` -> conservation `FAIL` + `EXIT:1` |
| Control | `CONTROL=1` -> `Unknown or incomplete command` / `Unknown block type` in the unmodded game, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap worth recording (the moss slice's, repeated): a forwarded run's
evidence pull-back overwrites same-named canonical logs (`sdk-test.log`,
`sdk-clippy.log`, `sdk-fmt.log`) with the remote tree's stale copies, so a fresh
forwarded run can make a canonical log look older than it is; the slice's own
`flower-*` logs are the unaffected cited evidence and the canonical names are
restored from `flower-lint.log` after the last forwarded run.

### Coverage moved by this slice

| Family | In 0.2.9 | Status | Proof |
|---|---|---|---|
| flower generator (`BlockEntityFlowerGenerator`, range-3/±1 small-flower consumption) | 10-tick Part, merged `minecraft:small_flowers` tag probe, deterministic first-target pick | **tested** | 5 unit tests; phase N: three poppies consumed in one run (fresh, capped, limiter-assisted) |
| diminishing rule (`max(0, 25000 - curr*100)`, others decay, chosen +5, removal outside the gate) | `flower_diminished` + `FlowerConsumed.consume`, counters saved in the BE compound | **tested** | unit tests (amounts, decay floor, curr-250 case, saved round trip); phase N parsed areas 1,975,000 -> 2,000,000 -> unchanged 2,000,000 -> 2,024,000; `SELFTEST=flower-cap` inverts the refused assertion |
| generator cap at the flower call site | `can_generate` with the diminished amount, Overworld-only level rule, limit-remover-below bypass | **tested** | phase N in the same run; the Overworld-only branch is unit-shaped by the level equality in the glue (no nether leg in this slice) |
| carried `flower_generator` block, item and loot table | blockstate/models/textures (incl. `_top`), declaration (oak-planks template, wood sounds via the template block), loot, creative tab; no recipe, no pickaxe tag | **tested** | phases H (give/place/read back, 11 items / 8 blocks), I (drops itself), N (generator ticks from the placed block) |
| flower generator's recipe (`token_joy`) | — | **not ported** | `token_joy` is uncarried, as with the moss generator recipe; dead data otherwise |
| oak generator (100,000) | — | **not ported** | uncarried block; the cap predicate it shares is in `runtime.rs` and unit-tested, with no gated call site for it yet |
| cannot-generate and consume particles | — | **not ported** | no client packet surface in this port (moss precedent) |
| everything from slices 1-4, the leaf-tag slice and the moss slice | unchanged code paths | **tested (unchanged)** | phases A-M green in the same default run; 34 unit tests green |

### Delivery (0.2.9)

`ports/naturesaura/naturesaura.hmod`: **77,664 B**, SHA-256
`1d7cc3142edbdcc34bceb4dfa62098ba0b69c10fd89ed14d0a83537beed66510`, 93 entries, no
`Cargo.lock` packed. Changelog for the PR append: the flower generator now
consumes one small flower in its range-3 box every 10 ticks and generates 25,000
aura diminished by 100 for each recent consumption of the same flower in the
Overworld, gated by the same 2,000,000 radius-35 cap (a limit remover below
lifts it); the flower is removed and the counters advance even when no aura is
generated. Proven in game in phase N at parsed areas 1,975,000, 2,000,000
(capped, unchanged) and 2,024,000 (remover below, diminished 24,000), with a
`SELFTEST=flower-cap` inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Next slice

- **Family:** the **oak generator** (`BlockEntityOakGenerator`, `toAdd = 100000`
  gated on `canGenerateRightNow` at `BlockEntityOakGenerator.java:26-29` per the
  generator-cap derivation, `wantsLimitRemover()` to be re-read) together with
  its block. It is the generator-cap gap row's last remainder after moss (0.2.8)
  and flower (0.2.9). Ore spawn and the nether-grass branch stay `blocked(...)`
  from slice 5.
- **Why it fits:** `deep` tier logic shape — one carried block + item and one
  block-entity Part beside the moss/flower precedents, with the cap predicate
  already unit-tested. Its tick/scheduled-tree shape (what it scans for, when
  it generates relative to growth) must be re-read at tag `41.10` before the
  brief; do not guess it from its name.
- **In-game assertion:** tune a radius-35 area to `2,000,000 - 100,000`, place
  the oak generator over its target with no recent consumption, tick it, and
  assert via `/naturesaura aura <x> <y> <z> 35` that the parsed area gains
  exactly 100,000 and the upstream outcome block/state is present; at
  `2,000,000` without a limit remover assert the outcome per upstream with the
  area unchanged; with `generator_limit_remover` below assert the gain.
  A `SELFTEST=oak-cap` leg inverts the capped assertion to `EXIT:1`, and the
  moss phase M and flower phase N stay green in the same run.

## Slice — the oak generator (0.2.10, 2026-12-12)

**Version 0.2.10.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries the oak
generator — the generator-cap gap row's last remainder after moss (0.2.8) and
flower (0.2.9) — closing that row. It was not published by this job; the
orchestrator appends it to PR #1859.

### Upstream semantics, re-derived at tag 41.10 (evidence: `oakgenerator-derivation.log`)

The oak generator is **not** a scan-and-consume generator like moss and flower;
the brief's "place over its target" shape is wrong against the artefact, and
the artefact wins:

- `BlockOakGenerator.onTreeGrow` (NeoForge `BlockGrowFeatureEvent`, `:34-51`):
  server side, Overworld aura type only, the growing block a `SaplingBlock`.
  It looks for an oak generator within radius **10** of the sapling
  (`Helper.getBlockEntitiesInArea`, `Helper.java:66-82`, first oak tile wins);
  if the feature about to grow has a plain counterpart
  (`getReplacement`, `:73-89` — `FANCY_OAK`/`FANCY_OAK_BEES` → `OAK`,
  `_002` → `OAK_BEES_002`, `_0002` → `OAK_BEES_0002`, `_005` → `OAK_BEES_005`),
  it downgrades the feature and queues the sapling position on that
  generator (`scheduledBigTrees.add(pos)`). Any other feature (plain oak
  included) is neither scheduled nor replaced.
- `BlockEntityOakGenerator.tick` (`:21-38`): drains the whole queue FIFO;
  for each position now holding a `minecraft:logs` block it generates
  `toAdd = 100000` when `canGenerateRightNow(100000)` allows (radius-35 area
  + 100,000 <= 2,000,000, allow-on-equal; a `generator_limit_remover` below
  bypasses — `wantsLimitRemover() = true`, `:41-44`), else it spawns
  cannot-generate particles. A queued position holding no log is silently
  dropped. **The tree is never removed or converted** — the log remains
  either way, refused or not.
- The queue is never saved (no save override; `BlockEntityImpl.writeNBT`
  writes only `redstone`), so a scheduled tree is lost across a restart.

### Red, then green

Red (new tests only, `oak-red.log`, slot exit 101): `oak_replacement`,
`is_sapling_block`, `oak_generator_search`, `OakQueue` and the constants did
not exist (22 errors). Green: **39 passed** (34 before + the fancy→plain
table with plain/mega negatives, the 1,900,000 tune + cap + remover
predicate, the vanilla sapling id set, the radius-10 sphere search with
out-of-sphere exclusions, and the per-generator FIFO queue), `oak-green.log`
and the post-glue `oak-lint.log`. Two glue compile errors were fixed on the
way: `gen` is a reserved keyword, and the grow event's position is a
`BlockPos` struct converted once to `[i32; 3]`.

### The change

- `src/runtime.rs`: `oak_replacement`, `is_sapling_block`,
  `oak_generator_search`, `OakQueue`, and the constants
  (`OAK_GENERATOR_AURA = 100_000`, `OAK_GENERATOR_RADIUS = 10`,
  `LOGS_TAG = "minecraft:logs"`).
- `src/lib.rs`: `Hooks::block_grow_feature` — the pin's
  `BlockGrowFeatureEvent` hook (`sdk/.../hooks/block_grow_feature.rs:17`,
  mutable `feature`, `LevelDimension`): Overworld only, replacement gate
  first, sapling-id check, radius-10 sphere search for the generator
  block, feature downgrade, queue push. `OakPart` on the new
  `oak_generator` block-entity type: drains its queue every tick, asks the
  merged `minecraft:logs` tag at each queued position, and generates
  100,000 through `can_generate` + `generate_aura` — the log itself is
  never written.
- `tools/assemble_content.py`: `oak_generator` carried from the kept jar
  (blockstate, block/item models, side/bottom/top textures, item
  definition, declaration, loot table, creative-tab entry; `oak-carry.log`),
  plus the jar's axe tag filtered to the carried blocks
  (`flower_generator`, `oak_generator`). The flower entry corrects 0.2.9,
  which checked only the pickaxe tag for it (its class is
  `IAxeBreakable`, as oak's is); neither block sets
  correct-tool-for-drops upstream, so both declarations keep
  `requires_tool: false` and any tool drops them. The oak recipe needs the
  uncarried `token_fear` (and an `aura_bottle` component), so it is not
  carried, as with moss and flower.
- E2e phase O, and phases H/I extended from eight blocks and eleven items
  to nine and twelve. Version bumped 0.2.9 to 0.2.10 in
  `horizon-mod.toml` and `Cargo.toml`.

Deviations, recorded in `runtime.rs`/`lib.rs`: the sapling test matches the
vanilla sapling id set (the pin has no block-class test in the grow hook);
modded `SaplingBlock` subclasses outside it are missed, unreachable for a
fancy-oak feature. The generator search is a deterministic cube-sphere
scan where upstream iterates a chunk's block-entity set (unspecified
order, first match). The queue is a volatile static (the grow hook holds
no block-entity write): lost on restart like upstream's, but it survives
a chunk unload upstream's block entity would not. Cannot-generate and
oak particles are not ported (no client packet surface, moss/flower
precedent), and neither is the client visualization bounds.

### In-game proof (phase O, one run with A-N; evidence `naturesaura-e2e/e2e-launcher.log`)

Tuning used only existing surfaces: six blooms (+150,000 each) read back at
radius 35 as exactly 1,900,000. Each attempt plants a fresh oak sapling 4
blocks west of the generator and bonemeals it until it grows; a control
probe with no generator placed showed growth draws often fail to place in
this harness, so an attempt bonemeals up to 30 times (the sapling's
neighbourhood on failure held only the stage-1 sapling — no obstruction).

```
Nature's Aura at 520, 200, 40 (radius 35): area=1900000 base=1000000 spots=900000 count=6
Nature's Aura at 520, 200, 40 (radius 35): area=2000000 base=1000000 spots=1000000 count=7
area 2000000: a fancy oak grew on attempt 4, was downgraded to plain oak, and its log generated exactly 100000 (the tree still stands)
Nature's Aura at 520, 200, 40 (radius 35): area=2000000 base=1000000 spots=1000000 count=7
area 2000000: at the cap fifteen oak growths generated nothing
Nature's Aura at 520, 200, 40 (radius 35): area=2100000 base=1000000 spots=1100000 count=7
area 2100000: with the generator limit remover below, a fancy oak grew on attempt 28 and generated its 100000 past the cap
```

Below the cap the fancy growth's position reads `minecraft:oak_log` after
the tick (the downgraded tree stands; nothing is consumed) and the parsed
area gained exactly 100,000 (1,900,000 to 2,000,000). At exactly 2,000,000
without a remover, fifteen further growths left the area unchanged. With
`naturesaura:generator_limit_remover` below, the next fancy growth paid
its 100,000 to 2,100,000. Fail-capable legs: `SELFTEST=oak-cap` inverts the
refused-area assertion to `EXIT:1`; `SELFTEST=1` inverts the altar
conservation to `EXIT:1`; the unmodded control leg shows no
`/naturesaura` command and no bloom block, then the modded run passes.
Phases A-N (bloom, altar, recipes, items/blocks/loot, grass death, leaf
tag, stone tag, moss M, flower N) stayed green in the same default run.
No screenshot claimed: the leg is `--offscreen` and asserts parsed values.

### Ladder (all through `build-slot.sh`; `BUILD_LOCAL=1` only for the scoped `check`/`fits` step)

`check`/`fits` ran local because the remote runner cannot verify the signed
SDK channel (`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`, the
recorded repin trap); every other cargo step was forwarded with
`BUILD_LOCAL` unset. The e2e legs stayed local through leased
`--step e2e` runs (the script names absolute local paths and launches
`--offscreen`).

| Check | Result |
|---|---|
| `cargo test --offline` | **39 passed**, 0 failed, exit 0 (`oak-lint.log`, `oak-green.log`) |
| `cargo clippy --all-targets --offline -- -D warnings` | exit 0 (`oak-lint.log`) |
| `cargo fmt --check` | clean, exit 0 (`oak-lint.log`, after three manual formatting fixes from its first diff) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`oak-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (local) | `naturesaura 0.2.10 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 85667 bytes, sha256 `4c0462e07e8c627138cae742667b717fdbe9944b0cd2f1c465a78c1fa99bf050`, exit 0 (`oak-check-fits.log`) |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (local) | `11cd443  made for`, exit 0 (`oak-check-fits.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree (`oak-verify-package.log`) |
| `data_shape.py` on tree and package | 11 recipe/loot files in the 26.3 dialect, exit 0 (`oak-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-7d55a0addc9b` (`oak-launcher-build.log`) |
| E2e default | phases A-O, `PASS:` + `EXIT:0` (`naturesaura-e2e/e2e-launcher.log`) |
| Can fail | `SELFTEST=oak-cap` -> `FAIL: the capped oak area (selftest: must fail) is 2000000, expected 2100000` + `EXIT:1` (`e2e-selftest-oak-cap.log`); `SELFTEST=1` -> conservation `FAIL` + `EXIT:1` (`e2e-selftest.log`) |
| Control | `CONTROL=1` -> `Unknown or incomplete command` / `Unknown block type 'naturesaura:aura_bloom'` in the unmodded game, then all phases pass modded in the same log, `EXIT:0` (`e2e-launcher-control.log`) |

Evidence trap worth recording (the moss/flower slices', repeated): a
forwarded run's evidence pull-back overwrote same-named canonical logs
(`sdk-test.log` showed a stale 26-test run) with the remote tree's copies;
the slice's own `oak-*` logs are the unaffected cited evidence and the
canonical names were restored from `oak-lint.log` after the last forwarded
run (verified: `verify-sdk-package.py` then reads `39 passed` from
`sdk-test.log`).

### Coverage moved by this slice

| Family | In 0.2.10 | Status | Proof |
|---|---|---|---|
| oak generator (`BlockEntityOakGenerator` + `BlockOakGenerator.onTreeGrow`) | grow-hook downgrade + queue, tick drain on the merged `minecraft:logs` tag, 100,000 gated by `can_generate`, tree never touched | **tested** | 5 unit tests; phase O (below) |
| generator cap, oak call site (the gap row's last remainder) | shared `can_generate` predicate, limit-remover-below bypass | **tested** | unit tests (1,900,000 tune, cap refusal, remover); phase O parsed areas |
| carried `oak_generator` block, item, loot table and axe tag | blockstate/models/textures, declaration (oak-planks template), loot, axe mineable entry, creative tab; no recipe | **tested** | phases H (give/place/read back, 12 items / 9 blocks), I (drops itself), O (generator ticks from the placed block) |
| flower generator's axe mineable entry | jar axe tag now carried for it too | **tested (tag only)** | `data/minecraft/tags/block/mineable/axe.json` in the package; no gameplay change (drops were already tool-free) |
| oak generator's recipe (`token_fear`, `aura_bottle`) and fancy-bees worldgen features (`_002`/`_0002`/`bees`) | — | **not ported** | tokens uncarried, as with moss/flower recipes; at this pin no sapling grower draws those features (the pure rule maps them anyway) |
| cannot-generate / oak particles, visualization | — | **not ported** | no client packet surface in this port (moss precedent) |
| ore spawn, nether-grass branch of grass death | — | **blocked(no-carried-naturesaura-ore)** / **blocked(no-carried-naturesaura:nether_grass)** | unchanged from slice 5, re-measured at `11cd443` in the 0.2.6 slice |
| everything from slices 1-4, the leaf-tag, moss and flower slices | unchanged code paths | **tested (unchanged)** | phases A-N green in the same default run; 39 unit tests green |

### Delivery (0.2.10)

`ports/naturesaura/naturesaura.hmod`: **85,667 B**, SHA-256
`4c0462e07e8c627138cae742667b717fdbe9944b0cd2f1c465a78c1fa99bf050`, 103
entries, no packed `Cargo.lock`. Changelog for the PR append: the oak
generator now downgrades a fancy-oak sapling growth within 10 blocks to
plain oak in the Overworld and generates 100,000 aura for the grown log on
its next tick, gated by the same 2,000,000 radius-35 cap (a limit remover
below lifts it); the tree itself is never touched, not even when the cap
refuses the aura. Proven in game in phase O at parsed areas 1,900,000,
2,000,000 (capped, unchanged through fifteen growths) and 2,100,000
(remover below), with a `SELFTEST=oak-cap` inversion. The generator-cap
gap row is closed: moss, flower and oak all carry the predicate, and the
bloom stays uncapped as upstream.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice — the plant-boost drain-spot effect (0.2.11, 2026-12-12)

**Version 0.2.11.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice re-measures and
carries `PlantBoostEffect`, the family slice 3 recorded blocked on the hidden
`level_bone_meal`. It was not published by this job; the orchestrator appends it
to PR #1859.

### Derivation first (evidence: `plantboost-derivation.log`)

Re-measured at tag `41.10` (`70b93d37037f3559312834f0f42e824431090b64`) before any
code, against the pin's own surface — not inherited from slice 3:

- `PlantBoostEffect.calcValues`: fires only at a **positive** spot whose
  radius-30 area aura is at least 1,500,000;
  `amount = min(75, ceil(aura / 50000 / spotCount))` (refused at `<= 1`),
  `dist = clamp(aura / 150000, 5, 35)`.
- `update`: `amount/2 + random(amount/2)` attempts (inclusive loop), each a random
  point within `dist` (halved on Y) resolved through
  `Helper.getClosestAirAboveGround(level, pos, dist/2).below()`. A target must be a
  `BonemealableBlock`, not in `EXCEPTIONS` (grass block, moss block, glow lichen,
  small/big dripleaf and its stem, pink petals, azalea, flowering azalea), not a
  `DoublePlantBlock` or `TallGrassBlock`, and must pass `isValidBonemealTarget`.
  Then `performBonemeal`, and — reached on every valid target, throw or not — the
  fullest spot within radius 25 of the plant (else the effect spot) is drained
  exactly **3,500** aura. `appliesHere`: config on (default true) and Overworld only.
- Pin verdict per piece: **nothing blocked.** `LevelRef::bone_meal(host, pos)` is a
  public generated handle at this pin
  (`generated/mod_api_generated_host.rs:2748`); its world `grow_crop` returns true
  exactly for a valid target (the upstream drain point), then applies. The part
  contrasts are recorded below.

### Red, then green

Red (tests only, `plantboost-red.log`, slot exit 101): `plant_boost`,
`PlantBoost`, `plant_boost_attempts`, `plant_boost_targets`,
`plant_boost_exempt` and the four constants did not exist (28 errors).
Green: **43 passed** (39 before + the threshold with its 600,000-spot tune
(amount 32, dist 10), the spot-count dilution to the `amount <= 1` refusal, the
75/35 clamps, attempts = amount/2 + 1 with spot-first bounded targets, and the
17-id exemption set against sapling/wheat/short-grass targets),
`plantboost-green.log` and the post-glue `plantboost-lint.log`. One glue compile
error on the way (`String` matched against `&str` in the air scan), fixed singly.

### The change and its deviations

- `src/runtime.rs`: `plant_boost`, `PlantBoost`, `plant_boost_attempts`,
  `plant_boost_targets`, `plant_boost_exempt`, and the constants
  (`PLANT_BOOST_RADIUS = 30`, `PLANT_BOOST_MIN_AURA = 1_500_000`,
  `PLANT_BOOST_DRAIN_RADIUS = 25`, `PLANT_BOOST_COST = 3_500`).
- `src/lib.rs`: the 20-tick second is now `effects_second` (grass death in
  Overworld/Nether, plant boost in the Overworld only). `plant_boost_at` resolves
  each scatter point through the `Helper.getClosestAirAboveGround` scan (air by
  block id), dedupes plants per pass, skips exempt ids, calls
  `level.bone_meal(host, plant_pos)`, and on `true` drains exactly 3,500 from
  `highest_spot(plant, 25)` defaulting to the effect spot — the port already owned
  both aura helpers.
- Deviations, recorded: attempts take upstream's minimum count deterministically,
  spot first (grass-die precedent); one bonemeal and drain per plant per pass
  (upstream's random scatter can re-hit a plant — the port's spot-first scatter
  would always); the pin's handle applies vanilla's `isBonemealSuccess` draw
  (a sapling advances on 45% of attempts) where upstream calls `performBonemeal`
  directly, and falls through to `growWaterPlant` where upstream only grows
  `BonemealableBlock`s — the drain point (valid target) is identical either way;
  the pin's handle fires vanilla level event 1505 in place of upstream's
  `PLANT_BOOST` particles packet (moss/flower/oak particle precedent);
  `plantBoostExceptions` config additions, the `plant_boost` effect powder and
  the `isActiveHere` visualization are not ported (no config, powder item or
  client surface in this port).

### In-game proof (phase P, one run with A-O)

Tuning used only existing surfaces: four blooms in the sapling's own cell
(replaced between placements so each generates a fresh 150,000 at that spot)
put a single 600,000 spot there — radius-30 area 1,600,000, count 1, so
`amount = 32`, `dist = 10`. The sapling then takes the bloom's cell and spot.
No screenshot claimed: the leg is `--offscreen` and asserts parsed values.

```
  boosted sapling block: {"block":"minecraft:oak_sapling","loaded":true,"pos":[600,200,40],"state":"minecraft:oak_sapling[stage=0]"}
  Aura spot at 600, 200, 40: 600000
  Nature's Aura at 600, 200, 40 (radius 30): area=1596500 base=1000000 spots=596500 count=1
  Nature's Aura at 600, 200, 40 (radius 30): area=1589500 base=1000000 spots=589500 count=1
  poll 0: area 1589500 (drop 7000 this poll), block minecraft:oak_sapling
  Nature's Aura at 600, 200, 40 (radius 30): area=1586000 base=1000000 spots=586000 count=1
  poll 1: area 1586000 (drop 3500 this poll), block minecraft:oak_log
  grown sapling block: {"block":"minecraft:oak_log","loaded":true,"pos":[600,200,40],"state":"minecraft:oak_log[axis=y]"}
  area 1582500: the boosted sapling grew into oak log after 4 charged passes of exactly 3500 (spot 600000 at planting, area 1596500 -> 1582500)
  control sapling block at the end: {"block":"minecraft:oak_sapling","loaded":true,"pos":[700,200,40],"state":"minecraft:oak_sapling[stage=0]"}
  Aura spot at 700, 200, 40: 0
```

One charged pass (3,500) fell between planting the sapling and the baseline
readback, so the baseline area is 1,596,500 against the tuned 1,600,000; from
there every poll's parsed drop is an exact multiple of the 3,500 jar cost
(7,000, then 3,500), the total charged drain to growth is 14,000 = 4 passes, and
the 45-tick stability wait after growth charges nothing (area stays
1,582,500). The control sapling 100 blocks east reads
`minecraft:oak_sapling[stage=0]` at spot 0 before and after. Fail-capable
legs: `SELFTEST=effect-plant` inverts the grown assertion —
`FAIL: the boosted sapling (selftest: must fail) is minecraft:oak_log,
expected minecraft:oak_sapling` + `EXIT:1` (`e2e-selftest-effect-plant.log`);
`SELFTEST=1` inverts the altar conservation to `EXIT:1`; the unmodded control
leg shows `Unknown or incomplete command` / `Unknown block type
'naturesaura:aura_bloom'`, then all phases pass modded in the same log,
`EXIT:0`. Phases A-O (bloom, altar, recipes, items/blocks/loot, grass death,
leaf tag, stone tag, moss M, flower N, oak O) stayed green in the same
default run.

### Ladder (all through `build-slot.sh`; `BUILD_LOCAL=1` only for the scoped `check`/`fits` step)

`check`/`fits` ran local because the remote runner cannot verify the signed SDK
channel (`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`); every other cargo
step was forwarded with `BUILD_LOCAL` unset. The e2e legs stayed **local through
leased `--step e2e` runs** (the script names absolute local paths and launches
`--offscreen`, so the runner keeps it on this box and says why).

| Check | Result |
|---|---|
| `cargo test --offline` | **43 passed**, 0 failed, exit 0 (`plantboost-lint.log`) |
| `cargo clippy --all-targets --offline -- -D warnings` | exit 0 (`plantboost-lint.log`) |
| `cargo fmt --check` | clean, exit 0 (`plantboost-lint.log`, after three manual formatting fixes from its first diff) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`plantboost-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (local) | `naturesaura 0.2.11 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 89382 bytes, sha256 `db7131576582d0efc1d3c8d74803b375d3058f8f5f4fe357717339e9ff535950`, exit 0 (`plantboost-check-fits.log`) |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (local) | `11cd443  made for`, exit 0 (`plantboost-check-fits.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree (`plantboost-verify-package.log`) |
| `data_shape.py` on tree and package | 11 recipe/loot files in the 26.3 dialect, exit 0 (`plantboost-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-33dc0e7fd647` (`plantboost-launcher-build.log`) |
| E2e default | phases A-P, `PASS:` + `EXIT:0` (`naturesaura-e2e/e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-plant` -> `FAIL: the boosted sapling (selftest: must fail) is minecraft:oak_log, expected minecraft:oak_sapling` + `EXIT:1`; `SELFTEST=1` -> conservation `FAIL` + `EXIT:1` |
| Control | `CONTROL=1` -> `Unknown or incomplete command` / `Unknown block type` in the unmodded game, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (moss/flower/oak precedent, re-verified this slice): a
forwarded run's evidence pull-back can overwrite same-named canonical logs with
stale remote copies. The `plantboost-*` logs are the cited evidence; the canonical
`sdk-test.log`/`sdk-clippy.log`/`sdk-fmt.log` were restored from
`plantboost-lint.log` after the last forwarded run, and the canonical e2e logs
were re-read after every leg (both `--strict` gates below read them directly).

### Coverage moved by this slice

| Family | In 0.2.11 | Status | Proof |
|---|---|---|---|
| plant-boost effect (`PlantBoostEffect`) | positive-spot/radius-30 threshold, deterministic spot-first scatter with the Helper ground scan, exempt/double-plant gate, pin `bone_meal` handle, 3,500 drain from the fullest spot in radius 25, Overworld only | **tested** | 4 unit tests; phase P (sapling on a 600,000 spot grows to oak log, each poll's area drop an exact multiple of 3,500, no charge after growth, control sapling at spot 0 untouched); `SELFTEST=effect-plant` inverts the grown assertion |
| slice-3 row "plant boost" | superseded: the handle is public at `11cd443` (see derivation) | **tested (was blocked)** | derivation log + phase P |
| configured exceptions, effect powder, `PLANT_BOOST` particles, `isActiveHere` visualization | — | **not ported** | deviations above |
| ore spawn, nether-grass branch of grass death | — | **blocked(no-carried-naturesaura-ore)** / **blocked(no-carried-naturesaura:nether_grass)** | unchanged from slice 5 |
| everything from slices 1-5, leaf-tag, moss, flower and oak slices | unchanged code paths | **tested (unchanged)** | phases A-O green in the same default run; 43 unit tests green |

### Delivery (0.2.11)

`ports/naturesaura/naturesaura.hmod`: **89,382 B**, SHA-256
`db7131576582d0efc1d3c8d74803b375d3058f8f5f4fe357717339e9ff535950`, 103
entries, no packed `Cargo.lock`. Changelog for the PR append: at a positive
drain spot whose radius-30 area reaches 1,500,000, plants near the spot are
bonemealed in the Overworld and each valid growth drains exactly 3,500 aura
from the fullest spot in radius 25 — through the pin's public
`LevelRef::bone_meal` handle, which slice 3's pin did not expose. Proven in
game in phase P (a sapling on a 600,000 spot, radius-30 area 1,600,000, grew
to oak log with every poll's parsed area drop an exact multiple of 3,500 and
no charge after growth, while the control sapling 100 blocks east at spot 0
stayed a sapling), with a `SELFTEST=effect-plant` inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Next slice

- **Family:** the **nether-decay drain-spot effect**
  (`chunk/effect/NetherDecayEffect`, from `FINDINGS.md` §3.1's remaining
  `chunk/effect/*` families; slice 5 already measured it as all-vanilla:
  glowstone to netherrack, nylium/netherrack to soul soil, soul soil to
  soul sand, plus fire). Ore spawn and the nether-grass branch stay
  `blocked(...)` from slice 5 (no carried ore / nether-grass block), and
  the grass-die bush branch has no faithful target set at this pin.
- **Why it fits:** `deep`-tier logic shape on infrastructure this port
  already owns — the 20-tick `effects_second` driver, the deterministic
  target set, and a block write through the level handle. It needs no
  uncarried block, item or entity: every source and outcome id is vanilla.
- **In-game assertion:** re-read `NetherDecayEffect.calcValues`/`update` at
  tag `41.10` first (its threshold, scatter and exact block mapping), then
  in the Nether drain a spot (`/naturesaura drain …`) until its area crosses
  the effect's threshold, put its source block (e.g. glowstone) at the spot
  plus the same block at an undrained control 100 blocks away, tick past
  one effect second, and assert via `ctl block` that the drained source
  became the artefact's outcome id while the control is untouched;
  `/naturesaura spot`/`aura` prove the threshold crossing. A
  `SELFTEST=effect-netherdecay` leg inverts the drained outcome to
  `EXIT:1`. Phases A-P stay green in the same run.

## Slice — the nether-decay drain-spot effect (0.2.12, 2026-12-12)

**Version 0.2.12.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries
`NetherDecayEffect`'s degrade branch in the Nether. It was not published by
this job; the orchestrator appends it to PR #1859.

### Derivation first (evidence: `netherdecay-derivation.log`)

Re-read at tag `41.10` (`70b93d37037f3559312834f0f42e824431090b64`) before any
code, thresholds and map included:

- `calcValues`: `spot >= 0` refuses; radius-50 area aura (`1,000,000 + the spot
  sum`, count = spot count) `>= 0` refuses;
  `amount = min(300, ceil(|aura| / 50000 / spotCount))`, refused at `<= 1`;
  `dist = clamp(|aura| / 50000, 5, 75)` — half the grass-die divisors, so it
  reacts to half the debt. No aura is drained by a pass: the debt is the
  trigger, not the price.
- `update`: `amount/2 + random(amount/2)` down to 0 inclusive (between
  `amount/2 + 1` and `amount` attempts), each a gaussian scatter within
  `dist` (full on Y in the artefact; the port's precedents halve Y), skipped
  beyond `dist` or in an unloaded chunk. Degrade branch, in order:
  glowstone to netherrack; nylium-tag or netherrack to soul soil; soul soil
  to soul sand. Then a fire branch at the same position.
- `appliesHere`: the `netherDecayEffect` config (default true) and the Nether
  aura type only. Cadence is `AuraChunk.update`'s once-a-second driver, the
  port's 20-tick `effects_second`.

Per-piece pin verdicts: the threshold, the degrade writes and the nylium tag
test are all present at `11cd443` (the merged `minecraft:nylium` tag through
`Host::block_in_tag`, as the leaf branch does). Two pieces are **blocked**,
not silently approximated:

- **Fire branch: `blocked(no-public-fire-helper)`.** A grep for
  `fire_can_be_placed|fire_state|can_be_placed_at` over the whole 11cd443 SDK
  returns nothing: the game crates carry `fire_can_be_placed_at` and
  `fire_state_for`, but no public mod-facing handle exists at this pin
  (contrast `bone_meal`, which unblocked plant boost). Reimplementing fire
  survival and neighbour shaping in the mod would invent states. Note the
  branch could never ignite a just-degraded block in the same attempt anyway:
  `canBePlacedAt` needs air at the target. The level-event flashes (2001,
  1009) are not fired either (grass-die precedent: write the block only).
- **Grass-die bush branch: `blocked(no-faithful-bush-target-set)`** (explicit
  verdict, re-read with this slice). `instanceof BushBlock` covers saplings,
  crops, short grass, dead bush, every flower and double plant and every
  modded subclass; no single 26.3 tag covers that class (`minecraft:flowers`
  is flowers only), and the pin exposes no block-class test in a tick. Any id
  set would be a different, narrower effect than the jar's. Ore spawn and the
  nether-grass branch stay `blocked(no-carried-*)` from slice 5.

One port defect found and fixed by this slice: the Nether legs compared
`host.level("minecraft:nether")`, but the pin's Nether dimension id is
`minecraft:the_nether` (its vanilla dimension-type table; `Game::level`
matches the id exactly), so the Nether level was skipped by `effects_second`
entirely and the altar never pulled aura there. Both sites now use
`minecraft:the_nether`; grass death in the Nether and the altar's Nether
pull are the same fix's beneficiaries.

### Red, then green

Red (tests only, `netherdecay-red.log`, slot exit 101): `nether_decay`,
`NetherDecay`, `nether_decay_attempts`, `nether_decay_targets`,
`nether_decay_replacement` and the constants did not exist (33 errors).
Green: **47 passed** (43 before + the threshold with the -2,500,000 tune
(amount 30, dist 30), the spot-count dilution to the `amount <= 1` refusal
and the 300/75 and 5 clamps, attempts = amount/2 + 1 with spot-first bounded
targets, and every row of the degrade map including the runtime nylium tag
and the `None`-inert case), `netherdecay-green.log` and the post-glue
`netherdecay-lint.log`. Two first-run failures were harness/test defects, not
production: three fmt hunks in the new tests (fixed by hand), and one
assertion using `abs_diff(400)` on the negative-x spot (the production
target `[-400, 120, 40]` was the spot itself, correct).

### The change and its deviations

- `src/runtime.rs`: `nether_decay`, `NetherDecay`, `nether_decay_attempts`,
  `nether_decay_targets`, `nether_decay_replacement`, and the constants
  (`NETHER_DECAY_RADIUS = 50`, `NYLIUM_TAG = "minecraft:nylium"`).
- `src/lib.rs`: `nether_decay_at` beside `grass_die_at`, called from
  `effects_second` in the Nether only; the nylium test is the installed
  game's merged tag. The dimension id fix above (`altar_pulls_here` and
  `effects_second`).
- Deviations, recorded: minimum attempts deterministically, spot first
  (grass-die precedent), Y halved as both landed precedents do; the fire
  branch and level-event flashes are blocked/not fired as above; the
  `netherDecayEffect` config gate is not ported (no config surface in this
  port, as every landed effect slice).

### In-game proof (phase Q, one run with A-P)

In the Nether at negative x (so no chunk coords share a radius-50 area with
any Overworld spot), glowstone on the spot and the same glowstone 100 blocks
east at spot 0, drained by 2,500,000. The leg polls every 5 ticks from just
after the drain: passes fall every 20 ticks, so at most one pass lands
between reads and the first changed read is the one-second outcome. A fixed
45-tick wait was tried first and failed honestly (`is minecraft:soul_sand,
expected minecraft:netherrack`) because the spot-first pass chains one step
per second (glowstone, netherrack, soul soil, soul sand); the poll catches
the first step, then polls to the terminal soul sand and waits 45 more
ticks for stability.

```
  poll 0: drained block minecraft:glowstone, control minecraft:glowstone
  poll 1: drained block minecraft:netherrack, control minecraft:glowstone
  Aura spot at -400, 120, 40: -2500000
  Nature's Aura at -400, 120, 40 (radius 50): area=-1500000 base=1000000 spots=-2500000 count=1
  Aura spot at -300, 120, 40: 0
  spot 0 (control), drained spot -2500000, area -1500000: the drained glowstone became netherrack on the first pass and reached terminal soul sand, while the undrained glowstone 100 blocks east stayed glowstone
```

Fail-capable legs: `SELFTEST=effect-netherdecay` inverts the first-pass
assertion —
`FAIL: the drained nether patch (selftest: must fail) is minecraft:netherrack,
expected minecraft:glowstone` + `EXIT:1`
(`e2e-selftest-effect-netherdecay.log`); `SELFTEST=1` inverts the altar
conservation to `EXIT:1`; the unmodded control leg shows
`Unknown or incomplete command` / `Unknown block type 'naturesaura:aura_bloom'`,
then all phases pass modded in the same log, `EXIT:0`. Phases A-P (bloom,
altar, recipes, items/blocks/loot, grass death, leaf tag, stone tag, moss M,
flower N, oak O, plant boost P) stayed green in the same default run. No
screenshot claimed: the leg is `--offscreen` and asserts parsed values.

### Ladder (all through `build-slot.sh`; `BUILD_LOCAL=1` only for the scoped `check`/`fits` step)

`check`/`fits` ran local because the remote runner cannot verify the signed
SDK channel (`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`); every
other cargo step was forwarded with `BUILD_LOCAL` unset. The e2e legs stayed
**local through leased `--step e2e` runs** (the script names absolute local
paths and launches `--offscreen`, so the runner keeps it on this box and
says why). Job `nether-na`.

| Check | Result |
|---|---|
| `cargo test --offline` | **47 passed**, 0 failed, exit 0 (`netherdecay-lint.log`) |
| `cargo clippy --all-targets --offline -- -D warnings` | exit 0 (`netherdecay-lint.log`) |
| `cargo fmt --check` | clean, exit 0 (`netherdecay-lint.log`, after three manual formatting fixes from its first diff) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`netherdecay-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (local) | `naturesaura 0.2.12 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 91687 bytes, sha256 `72fce33888068e49b93a61ef2c1ca02a9d3019e60692a69766a8ed81308a12b7`, exit 0 (`netherdecay-check-fits.log`) |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (local) | `11cd443  made for`, exit 0 (`netherdecay-check-fits.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree (`netherdecay-verify-package.log`) |
| `data_shape.py` on tree and package | 11 recipe/loot files in the 26.3 dialect, exit 0 (`netherdecay-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-6e29c959ec09` (`netherdecay-launcher-build.log`) |
| E2e default | phases A-Q, `PASS:` + `EXIT:0` (`naturesaura-e2e/e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-netherdecay` -> `FAIL: the drained nether patch (selftest: must fail) is minecraft:netherrack, expected minecraft:glowstone` + `EXIT:1`; `SELFTEST=1` -> conservation `FAIL` + `EXIT:1` |
| Control | `CONTROL=1` -> `Unknown or incomplete command` / `Unknown block type` in the unmodded game, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (moss/flower/oak/plant-boost precedent, re-verified
this slice): a forwarded run's evidence pull-back overwrote the canonical
`sdk-test.log` with a stale 26-test remote copy. The `netherdecay-*` logs are
the cited evidence; the canonical `sdk-test.log`/`sdk-clippy.log`/
`sdk-fmt.log` were restored from `netherdecay-lint.log` after the last
forwarded run and re-verified (`verify-sdk-package.py` then reads
`47 passed` from `sdk-test.log`), and the canonical e2e logs in
`naturesaura-e2e/` were re-read after every leg (both `--strict` gates below
read them directly).

### Coverage moved by this slice

| Family | In 0.2.12 | Status | Proof |
|---|---|---|---|
| nether-decay effect (`NetherDecayEffect`, degrade branch) | negative-spot/radius-50 threshold (50000 divisors), deterministic spot-first scatter, glowstone to netherrack, runtime-tagged nylium and netherrack to soul soil, soul soil to soul sand, Nether only | **tested** | 4 unit tests; phase Q (first pass glowstone to netherrack at spot -2,500,000 / area -1,500,000, chain to terminal soul sand, control glowstone at spot 0 untouched); `SELFTEST=effect-netherdecay` inverts the first-pass assertion |
| nether-decay fire branch and level-event flashes | — | **blocked(no-public-fire-helper)** | derivation log: no fire handle in the 11cd443 SDK |
| grass-die bush branch | — | **blocked(no-faithful-bush-target-set)** | derivation log: `BushBlock` spans crops/saplings/grass/flowers/modded subclasses, no single tag or class test at the pin |
| ore spawn, nether-grass branch of grass death | — | **blocked(no-carried-naturesaura-ore)** / **blocked(no-carried-naturesaura:nether_grass)** | unchanged from slice 5 |
| Nether dimension gating (existing port defect) | `minecraft:the_nether` at both sites (was `minecraft:nether`, which never matched) | **tested (fix)** | phase Q runs in the Nether at all only with the fix; derivation log cites the pin's dimension table |
| everything from slices 1-5, leaf-tag, moss, flower, oak and plant-boost slices | unchanged code paths | **tested (unchanged)** | phases A-P green in the same default run; 47 unit tests green |

### Delivery (0.2.12)

`ports/naturesaura/naturesaura.hmod`: **91,687 B**, SHA-256
`72fce33888068e49b93a61ef2c1ca02a9d3019e60692a69766a8ed81308a12b7`, 103
entries, no packed `Cargo.lock`. Changelog for the PR append: in the Nether,
at a negative drain spot whose radius-50 area is negative, nether decay now
degrades glowstone to netherrack, nylium (through the installed game's
merged tag) and netherrack to soul soil, and soul soil to soul sand, once a
second, with no aura charged; its fire branch stays blocked on the missing
public fire helper. The slice also fixes the port's Nether dimension id
(`minecraft:the_nether`, was `minecraft:nether` at both gate sites), which
had silently disabled every Nether leg. Proven in game in phase Q (first
pass glowstone to netherrack at spot -2,500,000, area -1,500,000, chain to
terminal soul sand, control glowstone 100 blocks east at spot 0 untouched),
with a `SELFTEST=effect-netherdecay` inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice — the balance drain-spot effect (0.2.13, 2026-12-12)

**Version 0.2.13.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries
`BalanceEffect`: every 200 ticks, a spot of at least 100,000 aura hands a
fiftieth of itself to the deepest indebted spot in its radius, in every
dimension. It was not published by this job; the orchestrator appends it to
PR #1859.

### Derivation first (evidence: `balance-derivation.log`)

Re-read at tag `41.10` (`70b93d37037f3559312834f0f42e824431090b64`) before any
code, with `IAuraChunk`/`InternalHooks`/`AuraChunk` for the selection and
store semantics:

- `update`: `spot < 100000` refuses; `gameTime % 200 != 0` refuses;
  `searchRadius = min(45, spot / 10000)`; `positiveAura` sums spots `> 0` in
  that radius — the effect spot itself included, so `positiveAura >= spot`;
  `radius = min(80, positiveAura / 5000)`; the lowest spot in `radius` with a
  null default (null, hence a refusal, when no spot exists there or the
  lowest is `>= 0`); `storeAura(lowest, spot / 50)` with `aimForZero`, then
  `drainAura(pos, stored)` without it — the transfer conserves the area sum.
- `appliesHere`: unconditional `true`; the class reads no config. Registered
  fourth in `DrainSpotEffects.init`, between plant boost and nether decay's
  later slot — the port calls effects in that registration order.

Per-piece pin verdicts: every piece is present at `11cd443` as pure runtime
arithmetic plus the port's existing `lowest_spot`/`store_at`/`drain_at`
helpers (the store/drain pair already matches upstream's `aimForZero`
convenience overloads exactly). Nothing is `blocked(...)` by this slice; the
standing blocks are untouched — nether-decay fire branch
`blocked(no-public-fire-helper)`, grass-die bush branch
`blocked(no-faithful-bush-target-set)`, ore spawn and nether-grass
`blocked(no-carried-*)`.

One harness interaction had to be designed for, measured from the arena
geometry (derivation log): the arena bloom spot (150,000 from phase B,
drained afterwards only by the altar's pulls and by balance itself) sits
within balance's radius-80 transfer reach of the phase-J/K/L drained spots
(-2,500,000 each) whenever it is still at or above the 100,000 floor when
they begin, and the phase-M moss blooms (150,000 each) sit within reach of
the phase-L debt spot NX300. A boundary inside those phases' exact-read
windows would move spot/50 between spots and break reads that balance
legitimately owns. The setups now keep those spots below balance's floor
without changing any asserted area: phase J drains the arena bloom to
95,000 first when it is above that (72 blocks from GX, outside its
radius-50 area; this run measured it at 35,100, already below),
and phase M tunes with ten blooms drained to 99,500 each (the same 1,995,000
area, the same 2,000,000 cap reads). Flower, oak and plant patches have no
negative spot within radius 80 (nearest is NX300, 146+ blocks west), and the
Nether leg has no rich spot, so those setups are unchanged.

### Red, then green

Red (tests only, `balance-red.log`, slot exit 101): `balance_search_radius`,
`balance_radius`, `balance_amount`, `balance_due` and
`ChunkAura::positive_sum_in` did not exist (30 errors).
Green: **52 passed** (47 before + the floor refusal at 99,999 and the
search-radius scale/cap, spot/50 exactness including truncation, the
radius scale/cap, the 200-tick due gate, the positive-only sum, and the
full transfer composition: deepest debt selected over a nearer shallower
one, exactly 12,000 stored and drained for a 600,000 spot, area sum
conserved, and the aimForZero cap storing only what the debt can take),
`balance-lint.log` (one forwarded lease: fmt, clippy, test; exit 0 after one
rustfmt import reflow).

### The change and its deviations

- `src/runtime.rs`: `balance_search_radius`, `balance_radius`,
  `balance_amount`, `balance_due`, the constants (`BALANCE_MIN_SPOT`,
  `BALANCE_TICKS`, `BALANCE_SEARCH_CAP`, `BALANCE_RADIUS_CAP`), and
  `ChunkAura::positive_sum_in`.
- `src/lib.rs`: `balance_at` beside `plant_boost_at` — fresh amount read,
  positive sum over the search radius, `lowest_spot` in the transfer radius,
  `store_at` then `drain_at` of exactly what was stored. `effects_second`
  gains the balance-due flag (every tenth effect second) and no longer skips
  non-Overworld/Nether levels wholesale: grass death, plant boost and nether
  decay keep their dimension gates, balance runs everywhere, as its
  unconditional `appliesHere` says.
- Deviations, recorded: the 200-tick gate rides the port's running-tick
  counter (period identical, absolute game-time phase differs — the driver
  samples game time only every 20th tick, where an absolute `% 200` gate
  could miss every boundary); `balance_at` re-reads its spot live, as
  upstream's live `MutableInt` does, where the older effects use the
  iteration snapshot; lowest-spot ties break deterministically by position
  (the port's standing `lowest_in` order; upstream's is hash order).

### In-game proof (phase R, one run with A-Q)

Rich spot 600,000 at (780, 200, 40) from four blooms in one cell, poor spot
-50,000 at +40, control spot 99,000 at +100. The baseline pair is captured by
triple-read (rich, poor, rich agree) so no boundary inside the reads is ever
asserted across; this run read the untouched baseline. One boundary later:

```
  Aura spot at 780, 200, 40: 600000
  Aura spot at 820, 200, 40: -50000
  Nature's Aura at 780, 200, 40 (radius 80): area=1550000 base=1000000 spots=550000 count=2
  baseline: rich 600000, poor -50000, radius-80 area 1550000 (spots 550000); next boundary must store exactly 12000
  poll 3: rich spot 600000 -> 588000
  Aura spot at 820, 200, 40: -38000
  Nature's Aura at 780, 200, 40 (radius 80): area=1550000 base=1000000 spots=550000 count=2
  Aura spot at 880, 200, 40: 99000
  rich 600000 -> 588000, control 99000, poor -50000 -> -38000, area 1550000 conserved: balance stored exactly 12000 (spot/50) into the deepest debt in radius 80 and drained the same from the rich spot, while the 99,000 control stayed below the floor untouched
```

The phase-J hygiene measured itself: the arena bloom spot read 35,100 at
phase J in this run (the complete altar kept pulling and earlier balance
boundaries had already moved aura into the phase-F debt), already below the
floor; the conditional drain covers runs where it is not. Phase M read
`area=1995000 spots=995000 count=10` at tune and generated exactly 5,000 as
before. No screenshot claimed: the leg is `--offscreen` and asserts parsed
spot/area readbacks. Fail-capable legs: `SELFTEST=effect-balance` ->
`FAIL: the rich spot after balance (selftest: must fail) is 588000, expected
600000` + `EXIT:1` (`e2e-selftest-effect-balance.log`); `SELFTEST=1` ->
conservation `FAIL` + `EXIT:1` (`e2e-selftest.log`); `CONTROL=1` shows the
unmodded game refusing the command and the bloom, then phases A-R pass
modded in the same log + `EXIT:0` (`e2e-launcher-control.log`). Phases A-Q
stayed green in the same default run.

### Ladder (all through `build-slot.sh`; `BUILD_LOCAL=1` only for the scoped `check`/`fits` step)

`check`/`fits` ran local because the remote runner cannot verify the signed
SDK channel (`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`); every
other cargo step was forwarded with `BUILD_LOCAL` unset. The e2e legs stayed
**local through leased `--step e2e` runs** (the script names absolute local
paths and launches `--offscreen`, so the runner keeps it on this box and
says why). Job `balance-na`.

| Check | Result |
|---|---|
| `cargo test --offline` (red) | exit 101, 30 errors: the new balance API did not exist (`balance-red.log`) |
| `cargo fmt --check` + clippy + test (green) | exit 0, **52 passed** (first attempt exit 1 on one rustfmt import reflow, fixed by hand) (`balance-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`balance-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (local) | `naturesaura 0.2.13 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 93878 bytes, sha256 `4694084d8117c9b8cb6761f82e87b30959a3cbbf1acafad2b75704913ab58e5d`, exit 0 (`balance-check-fits.log`) |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (local) | `11cd443  made for`, exit 0 (`balance-check-fits.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree (`balance-verify-package.log`) |
| `data_shape.py` on tree and package | 11 recipe/loot files in the 26.3 dialect, exit 0 (`balance-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-38f259e92363`, naturesaura 0.2.13 (`balance-launcher-build.log`) |
| E2e default | phases A-R, `PASS:` + `EXIT:0` (`naturesaura-e2e/e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-balance` -> `FAIL: the rich spot after balance (selftest: must fail) is 588000, expected 600000` + `EXIT:1`; `SELFTEST=1` -> conservation `FAIL` + `EXIT:1` |
| Control | `CONTROL=1` -> unmodded game refuses `/naturesaura` and `naturesaura:aura_bloom`, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (moss/flower/oak/plant-boost/nether-decay precedent,
re-verified this slice): a forwarded run's evidence pull-back overwrote the
canonical `sdk-test.log` with a stale 26-test remote copy during this
slice's lint lease. The `balance-*` logs are the cited evidence; the
canonical `sdk-test.log`/`sdk-clippy.log`/`sdk-fmt.log` were restored from
`balance-lint.log` after the last forwarded run, `sdk-check-fits.log` from
`balance-check-fits.log`, and `verify-sdk-package.py` re-read 52 passed from
the restored log. Canonical e2e logs in `naturesaura-e2e/` were re-read
after every leg (both `--strict` gates below read them directly).

### Coverage moved by this slice

| Family | In 0.2.13 | Status | Proof |
|---|---|---|---|
| balance effect (`BalanceEffect`) | 100,000 floor, 200-tick cadence, search/transfer radii, positive-only sum including the effect spot, deepest-debt selection (negative-only, null default), spot/50 store with aimForZero and equal drain, every dimension | **tested** | 5 unit tests; phase R (600,000 rich spot falls by exactly spot/50, deepest debt rises by the same, radius-80 area conserved, 99,000 control untouched); `SELFTEST=effect-balance` inverts the rich-spot assertion |
| harness interaction with phases J/K/L/M | arena bloom drained below the floor before J; moss tuned with ten 99,500 blooms (same areas) | **tested (unchanged areas)** | phases J/K/L exact spot reads and phase M cap reads green in the same default run |
| everything from slices 1-5, leaf-tag, moss, flower, oak, plant-boost and nether-decay slices | unchanged code paths (plus the dimension-gate restructure above) | **tested (unchanged)** | phases A-Q green in the same default run; 52 unit tests green |
| standing blocks | — | **blocked(no-public-fire-helper)** / **blocked(no-faithful-bush-target-set)** / **blocked(no-carried-*)** | unchanged; re-verified in the derivation log |

### Delivery (0.2.13)

`ports/naturesaura/naturesaura.hmod`: **93,878 B**, SHA-256
`4694084d8117c9b8cb6761f82e87b30959a3cbbf1acafad2b75704913ab58e5d`, 103
entries, no packed `Cargo.lock`. Changelog for the PR append: every 200
ticks, a drain spot of at least 100,000 aura now hands a fiftieth of itself
to the deepest indebted spot in its radius (positive spots in its search
radius set that radius, capped at 80), in every dimension, storing with
aimForZero and draining exactly what was stored so the area's aura is
conserved. Proven in game in phase R (a 600,000 rich spot fell by exactly
12,000 to 588,000, the -50,000 poor spot rose by the same to -38,000, the
radius-80 area 1,550,000 was unchanged, and a 99,000 control spot below the
floor was untouched), with a `SELFTEST=effect-balance` inversion. Phases
J/K/L/M setups were made balance-proof without changing any asserted area
(arena bloom below the floor before J; moss tuned with ten 99,500 blooms).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Next slice

- **Family:** the **spread drain-spot effect** (`chunk/effect/SpreadEffect`,
  from `FINDINGS.md` §3.1's remaining `chunk/effect/*` families; skimmed at
  tag `41.10` for this proposal: `appliesHere` is unconditional, `update`
  returns while `|spot| < 500000` or `|aura(radius 25) - DEFAULT_AURA| <
  1000000`, then moves `ceil(|spot| * 0.72)` aura in `perSide = toMove / 6`
  installments to the emptiest (draining) or fullest (filling) of the six
  spots 15 blocks away in the axis directions, storing/draining against the
  lowest/highest spot within radius 14 of the chosen offset). Re-read it
  fully at tag `41.10` before the brief — including its `originalSpreadPos`
  propagation and the `AuraChunk.update` fizzle-out rule, which the port's
  `ChunkAura` codec does not carry yet (a missing key must decode as absent).
- **Why it fits:** `deep`-tier logic shape on owned infrastructure — pure spot
  arithmetic over the existing `area_aura`/`lowest_spot`/`highest_spot`/
  `store_at`/`drain_at` helpers, no uncarried block, item or entity, no new
  API expected; the only shape questions are the spread-origin field in the
  attachment codec and bounding upstream's `while (toMove > 0)` loop when an
  installment stores 0.
- **In-game assertion:** a 600,000 rich spot (four blooms in one cell, radius-25
  area 1,600,000) spreads within one effect second: the rich spot falls by
  exactly `ceil(432000)` in total across its installments, the six offset
  spots (15 blocks out, the chosen lowest spot within radius 14 of the best
  offset) rise by the parsed amounts, the radius-25 area sum is conserved, and
  a 400,000 control spot (below the 500,000 floor) is untouched;
  `/naturesaura spot`/`aura` prove both thresholds. A `SELFTEST=effect-spread`
  leg inverts the rich-spot assertion to `EXIT:1`. Phases A-R stay green in
  the same run — note balance (phase R) will also act on a 600,000 spot every
  200 ticks, so the spread window must be read within one effect second or
  the geometry must keep every indebted spot outside balance's radius.

## Slice — the spread drain-spot effect (0.2.14, 2026-12-12)

**Version 0.2.14.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries
`SpreadEffect` plus the `AuraChunk` fizzle-out rule and the
`original_spread_pos` codec field. It was not published by this job; the
orchestrator appends it to PR #1859.

### Derivation first (evidence: `spread-derivation.log`)

`SpreadEffect.java` (78 lines) re-read in full at tag `41.10`
(`70b93d37037f3559312834f0f42e824431090b64`) before any code, with
`IAuraChunk.DrainSpot`, `InternalHooks` and `AuraChunk.update` for the codec,
the selection defaults and the fizzle:

- Refusal: `|spot| < 500000` or `|area(radius 25) - DEFAULT_AURA| < 1000000`
  (`SpreadEffect.java:21`); strict, so equality on both passes. One
  correction to the balance slice's skim: a lone 600,000 spot has area
  deviation 600,000 and does **not** fire — phase S pairs it with a 400,000
  partner inside radius 25 (deviation exactly 1,000,000).
- `drain = spot > 0`; `toMove = ceil(|spot| * 0.72)`; `perSide = toMove / 6`.
  Each installment picks, among the six offsets 15 blocks out
  (`Direction.values()` order Down, Up, North, South, West, East) that are
  loaded and inside the build height, the emptiest (draining) or fullest
  (filling) radius-14 area, strict first-wins ties; then stores into (drain,
  `aimForZero`) or drains from (fill, uncapped) the lowest/highest spot
  within radius 14 of that offset, defaulting to the offset itself, and
  moves the same amount out of / into the effect spot. `appliesHere` is
  unconditional; registered seventh. Cadence is the once-a-second driver.
- Origin propagation (`:54-64`): after a non-zero move, a recipient spot
  that exists and carries no origin inherits the source spot's origin, or
  the source position when the source has none. A recipient emptied to
  exactly 0 by the `aimForZero` store no longer exists and inherits nothing.
- Codec (`IAuraChunk.java:175-184`): `original_spread_pos` is a packed
  `BlockPos.asLong` long, written only when non-null, absent on decode
  meaning none. The port's codec adopts that key and packing (its `pos`
  itself stays the recorded x/y/z deviation); saves without the key decode
  unchanged.
- Fizzle (`AuraChunk.java:164-166`): after a spot's effects, a positive spot
  whose origin is not strictly closer than the configured range (default
  150, `ModConfig.java:83-85`) is drained dry. Exactly 150 fizzles.

Per-piece pin verdicts: everything is present as pure runtime arithmetic
plus the port's existing `area_aura`/`lowest_spot`/`highest_spot`/
`store_at`/`drain_at` helpers, the loaded-chunk test (`host.chunk`), and
`LevelRef::dimension_type(host)` for the build-height gate
(`min_y .. min_y + height`; an absent type makes the offset ineligible).
Nothing is `blocked(...)` by this slice; the standing blocks are untouched
— `blocked(no-public-fire-helper)`, `blocked(no-faithful-bush-target-set)`,
`blocked(no-carried-*)`.

### Upstream defects fixed

Two, both in the amount computation, proved from the artefact and fixed
minimally (campaign ruling 2026-11-11):

- **f32 ceil.** `Mth.ceil(Math.abs(spot) * 0.72F)` is single-precision:
  `f32(600000) * f32(0.72) = 432000.015625`, whose ceil is **432001**, and
  `-2500000` gives **1800001** (verified in IEEE754 arithmetic).
- **Installment overshoot.** `perSide` is fixed before the loop and never
  clamped to the remainder, so a 600,000 spot moves seven installments of
  72,000 = **504,000 (84%)**, not the stated 72%; a -2,500,000 fill moves
  2,100,000 instead of 1,800,000.

The port implements the intended total exactly: `ceil(|spot| * 72 / 100)` in
integer arithmetic (600,000 → 432,000; -2,500,000 → 1,800,000) with the
final installment clamped to the remainder. Phase S asserts the rich spot
falls by exactly 432,000 — reproduced against the artefact's loop it would
fall 504,000 to 96,000, so the assertion is the fail-capable proof of the
fix. Worth an upstream report: yes, mechanically (the loop overshoots by
up to `perSide - 1` whenever `toMove` is not a multiple of 6, which the f32
ceil makes near-always); filing is the orchestrator's call.

The related loop hazard is bounded the same way: upstream's
`while (toMove > 0)` spins forever on a zero-move installment. Under the
500,000 floor `perSide >= 60000` and neither store form can answer 0 at that
size, so the port's break on a zero-move (plus a defensive
`SPREAD_MAX_INSTALLMENTS` cap) is unreachable in legitimate play; it exists
so the loop is total by construction.

### Red, then green

Red (tests only, `spread-red.log`, slot exit 101): `spread_gate`,
`spread_offsets`, `spread_choice`, `spread_installment`, `spread_fizzles`,
`spread_origin_for`, `pos_as_long`/`pos_of_long`, `ChunkAura::original_at`/
`set_original`/`from_saved` did not exist (67 errors).
Green: **62 passed** (52 before + both floors with equality, exact-ceil
totals and the clamped-remainder sequence, offset order, strict first-wins
choice with ineligible skips, fizzle at exactly 150, origin inheritance,
packed-position round trips including negatives, and full drain/fill
compositions over one store: the phase-S geometry falling 600,000 → 168,000
with Down 144,000 and origins propagated, and a -2,500,000 fill lifting to
-700,000 with six -300,000 recipients), `spread-lint.log` (one forwarded
lease: fmt, clippy, test; exit 0 after hand-fixing the fmt reflows it
printed and two glue compile errors — an unused import and the
dimension-type accessor, which is `level.dimension_type(host)`, not a
`ServerHost` method).

### The change and its deviations

- `src/runtime.rs`: the spread constants, `SpreadPlan`/`spread_gate`,
  `spread_offsets`, `spread_choice`, `spread_installment`,
  `spread_origin_for`, `spread_fizzles`, `pos_as_long`/`pos_of_long`, and
  per-spot origins in `ChunkAura` (a parallel map; storing into a
  persisting spot preserves its origin, emptying a spot drops both).
- `src/lib.rs`: the codec carries `original_spread_pos` when present;
  `spread_at` (live spot and area re-read, offset eligibility by loaded
  chunk and build height, oldest-spot defaulting to the offset, origin
  inheritance) runs after balance in registration order in every dimension;
  `spread_fizzle_at` runs after the spot's effects.
- Deviations, recorded: the exact-total fix above; the zero-move break and
  installment cap; lowest/highest tie-breaks stay deterministic by position
  (standing deviation), while the offset choice's first-wins tie-break
  follows upstream's enum order exactly; the Java overflow redirect to
  `pos.above()` is not reproduced (the port's store/drain saturate, its
  pre-existing shape); the fizzle runs after nether-decay in the port's
  per-spot sequence, which is aura-identical because nether-decay moves no
  aura.

### Harness interaction (phases A-R stayed green by design)

Spread acts on the J/K/L/Q debts too (fill mode): pass 1 lifts
-2,500,000 by 1,800,000 to -700,000, pass 2 by 504,000 to -196,000, then the
floor refuses. Grass/leaves/nether-decay are registered around spread so
their block outcomes land in the same first pass; J/K/L/Q now poll for the
first changed read (the phase-Q pattern) instead of fixed-wait spot
expects, and Q's spot expects are -700,000 (pass 1) and -196,000 (pass 2).
Phase F's own fill left a -144,000 recipient at (200, 200, 15) inside K's
radius-50 (area -1,644,000, read back), and K's east recipient stands at
-384,000 inside L's radius-50 (area -1,884,000, read back) — both accounted
in the harness, not fitted. `F` itself is unchanged (its area-20 stays
negative under its own fill). One pre-existing race surfaced and was fixed
in the harness: phase M's tune placed ten blooms at 150,000 (balance's
floor) for ~40 ticks, so a 200-tick boundary could steal 3,000 each into
the phase-L recipients (one failed leg measured -21,000). M now drains
each bloom immediately after it generates and, if a boundary still landed
inside the placements, zeroes the ten spots (safely below the floor) and
retries the tune; the final default log exercised the retry once
(attempt 1 area 1,992,000, attempt 2 exact) and the asserted areas are
unchanged.

### In-game proof (phase S, one run with A-R)

Rich spot 600,000 at (980, 200, 40) from four blooms in one cell, partner
400,000 at +14 (radius-25 area exactly 2,000,000, deviation 1,000,000),
control 400,000 at +100. Balance-proof by geometry: the nearest negative
spot is phase R's poor spot at x=820, 160 blocks west — outside balance's
radius-80 reach of both the rich spot and the partner, so no 200-tick
boundary can move either at any phase; the polls (each spot read ~10 ticks,
passes every 20) additionally make the first changed read the one-pass
outcome:

```
  Nature's Aura at 980, 200, 40 (radius 25): area=1850000 base=1000000 spots=850000 count=2
  Aura spot at 980, 200, 40: 600000
  poll 1: rich spot 600000 -> 168000
  Aura spot at 980, 185, 40: 144000
  Aura spot at 980, 215, 40: 72000
  Aura spot at 980, 200, 25: 72000
  Aura spot at 980, 200, 55: 72000
  Aura spot at 965, 200, 40: 72000
  Aura spot at 995, 200, 40: 0
  Aura spot at 994, 200, 40: 400000
  Nature's Aura at 980, 200, 40 (radius 25): area=2000000 base=1000000 spots=1000000 count=7
  Aura spot at 1080, 200, 40: 400000
  rich 600000 -> 168000, down 144000, up/north/south/west 72000 each, east 0, partner 400000, control 400000, radius-25 area 2000000 conserved: spread moved exactly 432000 (72% of the spot, perSide 72000) within one effect second toward the emptiest offsets, while the 400,000 control stayed below the floor untouched
```

Down took two installments (144,000) because after the first round its
radius-14 area tied at 1,072,000 with the others and strict first-wins
(Direction order) chose it again; East was never chosen (the partner lifts
its area to 1,400,000). A 45-tick stability wait re-reads the rich spot and
the down recipient unchanged. Fail-capable legs:
`SELFTEST=effect-spread` ->
`FAIL: the rich spot after spread (selftest: must fail) is 168000, expected
600000` + `EXIT:1` (`e2e-selftest-effect-spread.log`); `SELFTEST=1` ->
conservation `FAIL` + `EXIT:1` (`e2e-selftest.log`); `CONTROL=1` shows the
unmodded game refusing the command and the bloom, then phases A-S pass
modded in the same log + `EXIT:0` (`e2e-launcher-control.log`). No
screenshot claimed: the leg is `--offscreen` and asserts parsed values.
Phases A-R stayed green in the same default run.

### Ladder (all through `build-slot.sh`; `BUILD_LOCAL=1` only for the scoped `check`/`fits` step)

`check`/`fits` ran local because the remote runner cannot verify the signed
SDK channel (`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`); every
other cargo step was forwarded with `BUILD_LOCAL` unset. The e2e legs stayed
**local through leased `--step e2e` runs** (the script names absolute local
paths and launches `--offscreen`, so the runner keeps it on this box and
says why). Job `spread-na`.

| Check | Result |
|---|---|
| `cargo test --offline` (red) | exit 101, 67 errors: the new spread API did not exist (`spread-red.log`) |
| `cargo fmt --check` + clippy + test (green) | exit 0, **62 passed** (`spread-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`spread-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (local) | `naturesaura 0.2.14 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 100688 bytes, sha256 `9d637b75fb07310c2c7c6a7972184eb1c87616e68371ad6d15450f81193c5ea5`, exit 0 (`spread-check-fits.log`) |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (local) | `11cd443  made for`, exit 0 (`spread-check-fits.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree (`spread-verify-package.log`) |
| `data_shape.py` on tree and package | 22 recipe/loot files in the 26.3 dialect, exit 0 (`spread-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-2734b7cd4e78`, naturesaura 0.2.14 (`spread-launcher-build.log`) |
| E2e default | phases A-S, `PASS:` + `EXIT:0` (`naturesaura-e2e/e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-spread` -> `FAIL: the rich spot after spread (selftest: must fail) is 168000, expected 600000` + `EXIT:1`; `SELFTEST=1` -> conservation `FAIL` + `EXIT:1` |
| Control | `CONTROL=1` -> unmodded game refuses `/naturesaura` and `naturesaura:aura_bloom`, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (moss/flower/oak/plant-boost/nether-decay/balance
precedent, re-verified this slice): a forwarded run's evidence pull-back
overwrote the canonical `sdk-test.log` with a stale 26-test remote copy.
The `spread-*` logs are the cited evidence; the canonical
`sdk-test.log`/`sdk-clippy.log`/`sdk-fmt.log` were restored from
`spread-lint.log` after the last forwarded cargo run, `sdk-check-fits.log`
from `spread-check-fits.log`, and `verify-sdk-package.py` re-read 62 passed
from the restored log. Canonical e2e logs in `naturesaura-e2e/` were
re-read after every leg (both `--strict` gates below read them directly).

### Coverage moved by this slice

| Family | In 0.2.14 | Status | Proof |
|---|---|---|---|
| spread effect (`SpreadEffect`) | both refusal floors (equality passes), exact 72% total, `perSide` installments with clamped remainder, emptiest/fullest offset choice in Direction order, loaded + build-height eligibility, lowest/highest recipient defaulting to the offset, every dimension | **tested** | 5 unit tests (gate, exact totals/installments, offsets, choice); phase S (600,000 falls exactly 432,000 in one pass, recipients Down 144,000 / Up/North/South/West 72,000 / East 0, partner and 400,000 control untouched, radius-25 sum conserved); `SELFTEST=effect-spread` inverts the rich-spot assertion |
| spread origin codec (`original_spread_pos`) | per-spot origin in `ChunkAura`, packed-long codec key written only when present, absent key decodes none | **tested** | unit tests (pack/unpack round trips, origin survives persistence, dies with the spot); phase S recipients carry the rich spot as origin (asserted by composition test; the origin itself is not command-readable) |
| fizzle-out (`AuraChunk.update`, range 150 default) | positive spot at origin distance >= 150 drained dry, after its effects | **tested (unit)** | unit test for the boundary (149 keeps, 150 fizzles, no-origin and non-positive keep); no in-game leg walks a chain past 150 (phase S recipients sit 15 out) — recorded, not claimed |
| upstream installment overshoot + f32 ceil | exact integer 72% total, clamped final installment | **tested (fix)** | unit totals (432,000 / 1,800,000, remainder sequence); phase S falls exactly 432,000 where the artefact's loop would move 504,000 |
| harness interactions with phases F/J/K/L/M/Q | J/K/L poll-first-change with fill-adjusted spot expects; F/K recipients read back inside later radius-50 areas; M tune interleaved drain + zero-and-retry | **tested (unchanged areas)** | phases F-S exact reads green in the same default run (M retry exercised once: attempt 1 area 1,992,000, attempt 2 exact 1,995,000) |
| everything from slices 1-5, leaf-tag, moss, flower, oak, plant-boost, nether-decay and balance slices | unchanged code paths (plus the codec's new optional key) | **tested (unchanged)** | phases A-R green in the same default run; 62 unit tests green |
| standing blocks | — | **blocked(no-public-fire-helper)** / **blocked(no-faithful-bush-target-set)** / **blocked(no-carried-*)** | unchanged; re-verified in the derivation log |

### Delivery (0.2.14)

`ports/naturesaura/naturesaura.hmod`: **100,688 B**, SHA-256
`9d637b75fb07310c2c7c6a7972184eb1c87616e68371ad6d15450f81193c5ea5`, 103
entries, no packed `Cargo.lock`. Changelog for the PR append: at a drain
spot of at least 500,000 whose radius-25 area deviates by at least
1,000,000, spread now moves exactly 72% of the spot in sixths toward the
emptiest or fullest of the six spots 15 blocks out, in every dimension,
propagating the spread origin so aura that travelled 150 blocks or more
from its origin fizzles out of positive spots; the slice also fixes
upstream's installment overshoot (its loop moves 504,000 of a 600,000 spot
where 432,000 are intended). Proven in game in phase S (600,000 → 168,000
in one effect second, recipients 144,000/72,000×4/0, radius-25 area
2,000,000 conserved, 400,000 control untouched), with a
`SELFTEST=effect-spread` inversion. Phases J/K/L/Q reads were made
spread-proof (poll-first-change; F/K recipients accounted inside later
radius-50 areas) and phase M's tune gained a balance-boundary retry,
without changing any asserted area.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Next slice

- **Family:** the **breathless drain-spot effect** (`chunk/effect/
  BreathlessEffect`, from `FINDINGS.md` §3.1's remaining `chunk/effect/*`
  families; skimmed at tag `41.10` for this proposal: `appliesHere` reads
  the `breathlessEffect` config (no config surface here), `update` fires
  every 100 ticks when `spot < 0` and the radius-50 area is `<= 0` with
  `dist = min(|area| / 50000, 75)` at least 10, applying
  `MobEffectInstance(BREATHLESS, 300, amp)` with
  `amp = min(floor(|area| / 2500000), 3)` to living entities in the inflated
  box). Re-read `BreathlessEffect` fully at tag `41.10` before the brief,
  including what the breathless potion effect itself does.
- **Why it fits:** `deep`-tier logic on owned infrastructure — the
  threshold/driver/entity-scan shape needs one pin gate first: a public
  helper to read/apply a mob-effect instance on an arbitrary entity, and a
  carried `naturesaura:breathless` mob effect (none is carried yet). If
  either is absent, that part is `blocked(<symbol>)` and the slice stops
  there. Explosion (random-chance gate), replenishing and cache-recharge
  (uncarried container blocks) stay behind it in the queue; ore spawn, the
  nether-grass branches and the grass-die bush branch stay `blocked(...)`;
  the nether-decay fire branch stays `blocked(no-public-fire-helper)`.
- **In-game assertion:** in the Overworld, drain a spot to -2,500,000
  (radius-50 area -1,500,000: `dist` 30, `amp` 0) with a summoned cow inside
  the box and an undrained control cow 100 blocks east at spot 0; tick past
  one 100-tick boundary and assert via `ctl` entity readback that the inside
  cow carries the breathless effect at the parsed amplifier/duration while
  the control carries none; `/naturesaura spot`/`aura` prove the threshold.
  Spread will have lifted the debt twice by then (area-50 conserved, so the
  gate still fires — state the sequencing). A `SELFTEST=effect-breathless`
  leg inverts the inside-cow assertion to `EXIT:1`. Phases A-S stay green
  in the same run.

## Slice — the breathless drain-spot effect (0.2.15, 2026-12-12)

**Version 0.2.15.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries
`BreathlessEffect` and the `naturesaura:breathless` mob effect. It was not
published by this job; the orchestrator appends it to PR #1859.

### Derivation and gate first (evidence: `breathless-derivation.log`)

`BreathlessEffect.java` (79 lines) and `PotionBreathless.java` re-read in full
at tag `41.10` (`70b93d37037f3559312834f0f42e824431090b64`) before any code:

- `calcValues`: `spot >= 0` refuses; radius-50 area aura `> 0` refuses (an
  area of exactly 0 passes, then refuses on `dist`);
  `dist = min(|area| / 50000, 75)` refused below 10;
  `amp = min(floor(|area| / 2500000), 3)`; the box is
  `new AABB(pos).inflate(dist)`.
- `update`: every 100 ticks, each `LivingEntity` in the box gets
  `MobEffectInstance(BREATHLESS, 300, amp)`. `appliesHere` is the
  `breathlessEffect` config (default true; no config surface here, as every
  landed effect slice). Registered sixth, between explosion and spread.
- `PotionBreathless`: harmful, colour 0 (`ModRegistry.java:258`). Its tick
  acts when `200 >> amplifier` divides the ticks left and a coin lands,
  dealing 1 magic damage; its heal hook quarters a heal with chance
  `(amp+1)/15`.

Per-part gate verdicts at `11cd443` (fresh greps, in the derivation log):
mob-effect content registration **present** (`data/<id>/horizon/mob_effect/
<name>.json`, category + colour; the declaration supplies no tick behaviour
or modifiers, which the two effect hooks carry); the public apply helper
**present** (`LivingRef::add_effect` with an `ActiveEffect`, key from
`Registrar::effect_key`; actuallyadditions/rootsclassic precedents); the
in-mod read (`living_effects`/`living_effect`) **present**; the box scan
(`LevelRef::entities_in` + `host.living`) **present**; the tick hooks
(`should_apply_effect_tick_this_tick`, `apply_effect_tick` with queued
`hurt("minecraft:magic", 1.0)`) **present**. Two parts are absent or shaped
differently, recorded below: the heal-quartering branch is
`blocked(no-living-heal-effect-read)` (`living_heal` receives only a
`LoopContext` and the amount — no living/effect read), and the ctl readback
surface is not `ctl entities`/`ctl state` (mob rows carry no effects;
state effects are the local player's): the pin's mob save key is
`active_effects`, and `/data get entity … active_effects` through
`ctl command` reads a mob's effects back — probed in game with a
command-given breathless (`[{duration: 194, show_icon: 1b, id:
"naturesaura:breathless"}]`, amplifier omitted at 0) before phase T asserted
on it.

### Red, then green

Red (tests only, `breathless-red.log`, slot exit 101): `breathless`,
`Breathless`, `breathless_due`, `breathless_tick_mod`,
`breathless_should_tick` and the constants did not exist (29 errors).
Green: **65 passed** (62 before + the gate with its −2,500,000/−1,500,000
tune (dist 30, amp 0), the sign refusals, the dist floor at −500,000, the
amp steps and caps including `i32::MIN`, the 100-tick due gate, and the
tick period table — 200/100/50/25/1, 0 at amplifier 8, and the preserved
Java masked-shift quirk at 32 — with the coin rule), `breathless-lint.log`
(one forwarded lease: fmt, clippy, test; exit 0 after three hand-applied
rustfmt reflows).

### The change and its deviations

- `src/runtime.rs`: `breathless`, `Breathless`, `breathless_due`,
  `breathless_tick_mod`, `breathless_should_tick`, and the constants
  (`BREATHLESS_RADIUS = 50`, `BREATHLESS_DURATION = 300`,
  `BREATHLESS_TICKS = 100`).
- `src/lib.rs`: the effect key requested once at registration;
  `breathless_at` in `effects_second` (due every fifth second, before
  spread in registration order) inflates the spot's block box by `dist`
  and gives every living entity in it 300 ticks through
  `LivingRef::add_effect`; `should_apply_effect_tick_this_tick` answers
  with the runtime rule for our effect only, and `apply_effect_tick`
  queues 1 magic damage. Deviations, recorded: the 100-tick gate rides the
  running-tick counter (balance precedent: period identical, phase
  arbitrary); upstream's unseeded `Random` coin becomes a splitmix64
  counter in the glue (the period rule is exact, the coin sequence is the
  port's own); the amplifier's f32 floor becomes integer division (the
  spread slice's exact-total precedent); the `breathlessEffect` config
  gate and the `isActiveHere` editor visualization are not ported; the
  heal-quartering branch is `blocked(no-living-heal-effect-read)` above.
- `tools/assemble_content.py`: the `breathless` declaration (`harmful`,
  colour 0 — `PotionBreathless`'s own) and its 18×18 icon carried from the
  kept jar; the lang line was already carried (`breathless-carry.log`,
  `data_shape.py` green on tree and package). Version bumped 0.2.14 to
  0.2.15 in `horizon-mod.toml` and `Cargo.toml`, with the description
  gaining the breathless sentences (the package was re-cut after that edit;
  `src/` and content are byte-identical to the game-built tree).

### Harness interactions (phases A-S stayed green by design)

Two pre-existing harness races surfaced under the box's load and were fixed
in the harness, without touching any asserted value: the `aura()`/`spot()`/
`altar()` chat readers now snapshot the reply-line count and poll for a NEW
occurrence (chat delivery lags its command by seconds when busy, and
`ctl messages` lists newest first — the first-match read returned the
previous identical command's line); and phase P's baseline is now the
asserted tuned area (1,600,000) instead of a post-planting read, since
charged passes can land between planting and the baseline (measured once:
the sapling grew before the baseline read, leaving a zero drop to assert).
Phase P in the delivered run: spot 600,000 at planting reads 596,500 after
one charged pass inside the read, polls drop exactly 7,000/7,000/3,500 to
1,582,500 as the sapling grows — the same exact multiples as before.

### In-game proof (phase T, one run with A-S)

Debt spot −2,500,000 at (1180, 200, 40), NoAI cows on the spot and 100
blocks east at spot 0. Balance-proof by geometry: the nearest spot at or
above balance's 100,000 floor is phase S's 400,000 control at x=1080,
exactly 100 blocks west — outside balance's radius-80 reach — so no
200-tick boundary moves the debt in the read window. Spread-proof by
sequencing: spread fills the debt twice (−2,500,000 → −700,000, read back →
−196,000) but every recipient sits within radius 50 of the spot, so the
radius-50 area stays −1,500,000 and the gate (dist 30, amp 0, 300 ticks) is
identical after both fills.

```
  ctl entities cows near the two cells: {"inside":1,"control":1}
  Aura spot at 1180, 200, 40: -700000
  Nature's Aura at 1180, 200, 40 (radius 50): area=-1500000 base=1000000 spots=-2500000 count=7
  Aura spot at 1280, 200, 40: 0
  data get entity cow at 1180,200,40: {"chat":["Cow has the following entity data: [{duration: 282, show_icon: 1b, id: \"naturesaura:breathless\"}]"],"ok":true}
  poll 0: inside cow breathless amp=0 duration=282
  data get entity cow at 1280,200,40: {"chat":["Found no elements matching active_effects"],"ok":true}
  inside cow breathless amp 0 duration 282, control cow none: breathless applied 300 ticks at amp min(floor(|area|/2500000),3) inside the box inflated by dist=min(|area|/50000,75)=30, every 100 ticks, whatever spread's fills did to the spot itself
```

The inside cow's parsed amplifier is 0 (the save entry omits the key at 0,
probed) and its duration stays in (200, 300] between 100-tick refreshes
(282 at the first read). The control cow carries no `active_effects` at
all. Fail-capable legs: `SELFTEST=effect-breathless` inverts the amplifier
assertion — `FAIL: the inside cow's breathless amplifier (selftest: must
fail) is 0, expected -1` + `EXIT:1` (`e2e-selftest-effect-breathless.log`);
`SELFTEST=1` inverts the altar conservation to `EXIT:1`; `CONTROL=1` shows
the unmodded game refusing `/naturesaura aura` (`Unknown or incomplete
command`) and `naturesaura:aura_bloom` (`Unknown block type`), then phases
A-T pass modded in the same log + `EXIT:0`. No screenshot claimed: the leg
is `--offscreen` and asserts parsed values.

### Ladder (all through `build-slot.sh`; `BUILD_LOCAL=1` only for the scoped `check`/`fits` step)

`check`/`fits` ran local because the remote runner cannot verify the signed
SDK channel (`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`); every
other cargo step was forwarded with `BUILD_LOCAL` unset. The e2e legs stayed
**local through leased `--step e2e` runs** (the script names absolute local
paths and launches `--offscreen`, so the runner keeps it on this box and
says why). Job `breathless-na`.

| Check | Result |
|---|---|
| `cargo test --offline` (red) | exit 101, 29 errors: the new breathless API did not exist (`breathless-red.log`) |
| `cargo fmt --check` + clippy + test (green) | exit 0, **65 passed** (`breathless-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`breathless-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (local) | `naturesaura 0.2.15 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 105685 bytes, sha256 `d4c49612cf4720dde30d6d648a2608ff5b93a7d953fe8435e80e78f944e31c38`, exit 0 (`breathless-check-fits.log`) |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (local) | `11cd443  made for`, exit 0 (`breathless-check-fits.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree (`breathless-verify-package.log`) |
| `data_shape.py` on tree and package | 11 recipe/loot files in the 26.3 dialect, exit 0 (`breathless-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-d5de51e21d8c` (`breathless-launcher-build.log`) |
| E2e default | phases A-T, `PASS:` + `EXIT:0` (`naturesaura-e2e/e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-breathless` → `FAIL: the inside cow's breathless amplifier (selftest: must fail) is 0, expected -1` + `EXIT:1`; `SELFTEST=1` → conservation `FAIL` + `EXIT:1` |
| Control | `CONTROL=1` → unmodded game refuses `/naturesaura` and `naturesaura:aura_bloom`, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (moss/flower/oak/plant-boost/nether-decay/balance/
spread precedent, re-verified this slice): a forwarded run's evidence
pull-back overwrote the canonical `sdk-test.log` with a stale remote copy.
The `breathless-*` logs are the cited evidence; the canonical
`sdk-test.log`/`sdk-clippy.log`/`sdk-fmt.log` were restored from
`breathless-lint.log` after the last forwarded cargo run,
`sdk-check-fits.log` from `breathless-check-fits.log`, and
`verify-sdk-package.py` re-read 65 passed from the restored log. Canonical
e2e logs in `naturesaura-e2e/` were re-read after every leg (both
`--strict` gates below read them directly).

### Coverage moved by this slice

| Family | In 0.2.15 | Status | Proof |
|---|---|---|---|
| breathless effect (`BreathlessEffect`) | negative-spot/radius-50 gate (dist floor 10, cap 75), amp steps capped at 3, 100-tick cadence, inflated-box living scan, 300-tick application through `add_effect`, every dimension | **tested** | 3 unit tests; phase T (inside cow amp 0 / duration in (200, 300], control cow none, area −1,500,000 conserved under spread fills); `SELFTEST=effect-breathless` inverts the amplifier |
| breathless mob effect (`naturesaura:breathless`, `PotionBreathless`) | carried declaration (harmful, colour 0) + icon + lang; tick rule (`200 >> amp` period, coin) through the two effect hooks, 1 magic damage queued | **tested** (tick rule unit-tested; damage itself not asserted in game — the coin makes it stochastic) | unit tests (period table incl. the masked-shift quirk, coin rule); phase T readback proves the registration |
| breathless heal-quartering (`onHeal`) | — | **blocked(no-living-heal-effect-read)** | derivation log: `living_heal`'s context exposes no living/effect read |
| harness chat-reader race (load) | snapshot-and-poll fresh-line reads in `aura()`/`spot()`/`altar()`; phase P baseline from the asserted tune | **tested (unchanged values)** | phases A-S green in the same default run under load |
| everything from slices 1-5, leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance and spread slices | unchanged code paths (plus the new due gate) | **tested (unchanged)** | phases A-S green in the same default run; 65 unit tests green |
| standing blocks | — | **blocked(no-public-fire-helper)** / **blocked(no-faithful-bush-target-set)** / **blocked(no-carried-\*)** | unchanged; re-verified in the derivation log |

### Delivery (0.2.15)

`ports/naturesaura/naturesaura.hmod`: **105,685 B**, SHA-256
`d4c49612cf4720dde30d6d648a2608ff5b93a7d953fe8435e80e78f944e31c38`, 105
entries, no packed `Cargo.lock`. Changelog for the PR append: every 100
ticks, at a negative drain spot whose radius-50 area is not positive, the
breathless effect now gives every living entity in the spot's inflated box
(reach |area|/50000 capped at 75, amplifier one per 2,500,000 of area debt
capped at 3) 300 ticks of the carried `naturesaura:breathless` effect,
which stings for 1 magic damage on its `200 >> amplifier` period ticks; its
heal-quartering branch stays blocked on the missing effect read in the heal
hook. Proven in game in phase T (inside cow amp 0, duration 282 of the
(200, 300] refresh band, control cow 100 blocks east carrying none, the
radius-50 area conserved at −1,500,000 through spread's two fills), with a
`SELFTEST=effect-breathless` inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice — the explosion drain-spot effect (0.2.16, 2026-12-12)

**Version 0.2.16.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries
`ExplosionEffect`. It was not published by this job; the orchestrator
appends it to the retained open PR for this id.

### Derivation and gate first (evidence: `explosion-derivation.log`)

`ExplosionEffect.java` (86 lines) re-read in full at tag `41.10`
(`70b93d37037f3559312834f0f42e824431090b64`) before any code:

- `calcValues` (28–42): `spot >= 0` refuses; radius-85 area aura
  `> -5000000` refuses (exactly −5,000,000 passes);
  `chance = 140 - |aura| / 200000` (Java int division) refuses unless
  `nextInt(chance) == 0` while `chance > 1` (a chance of 1 or below —
  area debt ≥ 27,800,000 — always passes);
  `strength = min(|aura| / 5000000F, 5F)` (the `strength <= 0` refusal is
  unreachable past the floor);
  `dist = clamp(|aura| / 200000, 25, 100)`.
- `update` (59–75): every 40 ticks of absolute game time; the centre
  column is gaussian-scattered by `dist` on x/z, its `WORLD_SURFACE`
  height read, and the blast set off at that block's centre with
  `BlockInteraction.DESTROY`, no fire, sourceless, only when the chosen
  position is within `dist` of the spot and loaded.
  `appliesHere` is the `explosionEffect` config (default true,
  `ModConfig.java:107-109`). Registered fifth, between balance and
  breathless (`DrainSpotEffects.init`).

Per-part gate verdicts at `11cd443` (fresh greps, in the derivation log):
the public explosion helper is **present** — `LevelRef::explode`
(generated host, `mod_api_generated_host.rs:2611`; actuallyadditions is a
working consumer); the heightmap read is **present** —
`ServerHost::surface_heights(.., Heightmap::WorldSurface)`
(`world_edit.rs:76-81`, `game.rs:9`; moredragoneggs is a working
consumer), answering none for an unloaded column, which is upstream's
loaded refusal. No part is `blocked(<symbol>)`. Two mappings are recorded
as deviations below: upstream's gaussian centre becomes the spot column,
and `BlockInteraction.DESTROY` maps to the pin's
`ExplosionInteraction::Block` (`types.rs:651-656`), whose drops may decay
under the pin's `block_explosion_drop_decay` rule where DESTROY's do not.

### Red, then green

Red (tests only, `explosion-red.log`, slot exit 101): `explosion`,
`Explosion`, `explosion_due`, `explosion_target` and the constants did
not exist (`E0422: cannot find struct ... Explosion`). Green: **68
passed** (65 before + the gate with its threshold/equality, strength and
dist steps, the chance gate at −5,000,000/−27,600,000/−27,800,000 and the
phase-U tune (−29,000,000 spot, −28,000,000 area: chance 0, strength 5,
dist 100), the `i32::MIN` magnitude, the 40-tick due gate and the
spot-column target with its reach refusals), `explosion-lint.log` (one
forwarded lease: fmt, clippy, test; exit 0).

### The change and its deviations

- `src/runtime.rs`: `explosion`, `Explosion`, `explosion_due`,
  `explosion_target`, and the constants (`EXPLOSION_RADIUS = 85`,
  `EXPLOSION_AREA_FLOOR = -5_000_000`, `EXPLOSION_TICKS = 40`). The
  magnitude is taken in i64, so `i32::MIN` cannot overflow the way Java's
  `Math.abs(int)` would (unit-tested).
- `src/lib.rs`: `explosion_at` in `effects_second` (due every second
  second, in registration order between balance and breathless, every
  dimension) reads the radius-85 area, resolves the spot column's
  `WORLD_SURFACE` height through `surface_heights`, keeps upstream's
  loaded-and-in-reach refusals, and sets the blast off through
  `LevelRef::explode` at the block centre, sourceless, no fire.
  Deviations, recorded: the 40-tick gate rides the running-tick counter
  (balance/breathless precedent: period identical, phase arbitrary); the
  chance draw upstream makes from `level.random` becomes a splitmix64
  counter in the glue (breathless precedent; the runtime rule only
  consults it while `chance > 1`); the gaussian centre scatter becomes
  the spot's own column (the grass-die spot-first precedent — a seeded
  pseudo-gaussian centre would make the exact destroyed cells
  unpredictable and the phase-U assertion unfalsifiable, while the
  surface read and the reach check run exactly as upstream); the
  `explosionEffect` config gate and the `isActiveHere` editor
  visualization are not ported.
- Version bumped 0.2.15 to 0.2.16 in `horizon-mod.toml` and `Cargo.toml`,
  with the description gaining the explosion sentences.

### Harness interactions (phases A-T stayed green by design, two fixes)

The explosion destroys blocks, so it reaches back into earlier phases'
geometry. Both fixes are sequencing/setup in the harness only; no
asserted value changed.

- **Phase L's re-read moved before the stone drain.** Phase L re-read
  phase K's decayed leaves after draining its stone spot. That drain
  (−2,500,000 at 60 blocks east, inside LX's radius 85) pushes LX's
  radius-85 area from 1,000,000 − 2,500,000 (K) − 1,200,000 (F) − J's east
  recipient (about −3,700,000, above the floor: K passed with the decayed
  leaves standing) to about −6,200,000, at or below the −5,000,000 floor,
  so the blast takes the decayed leaves at LX's column within one 40-tick
  boundary — measured red in `e2e-explosion-red.log` (the patch read
  `minecraft:air`). The re-read now sits before the drain, with the
  geometry stated in the script; NX's own radius-85 area stays at
  −4,000,000, so the stone assertions are unaffected.
- **Phase U's floor is laid in loaded chunks.** The first U setup filled
  one wide dirt strip from the blast patch to the control patch; chunks
  nobody had loaded refused it and the baseline centre cell read air
  (`e2e-explosion-baseline-red.log`). The setup now teleports to each
  patch, polls its centre chunk loaded, and fills a 5x5 dirt patch there
  — the control patch laid **before** the drain, so its survival proves
  the blast's reach, not the placement order.

### In-game proof (phase U, one run with A-T)

A lone −29,000,000 spot at (1480, 200, 40), ≥300 blocks from every other
spot (nearest is phase T's debt at 1180; the nearest rich spot is phase
S's 400,000 control at 1080, 400 west, outside balance's radius 80).
Spread fills conserve the radius-85 area (recipients within 29) and the
explosion pass runs before spread in registration order, so the first
40-tick boundary after the drain fires at the full depth.

```
  poll 0: centre floor cell at 1480,199,40 is minecraft:air
  Aura spot at 1480, 200, 40: -2273600
  Nature's Aura at 1480, 200, 40 (radius 85): area=-28000000 base=1000000 spots=-29000000 count=70
  Aura spot at 1680, 200, 40: 0
  blasted floor at 1480,199,40: {"block":"minecraft:air",...}
  blasted floor at 1479,199,40: {"block":"minecraft:air",...}
  blasted floor at 1481,199,40: {"block":"minecraft:air",...}
  blasted floor at 1480,199,39: {"block":"minecraft:air",...}
  blasted floor at 1480,199,41: {"block":"minecraft:air",...}
  control floor at 1680,199,40: {"block":"minecraft:dirt",...}
  ... (all five control cells dirt)
  centre and neighbour floor cells destroyed at the -29,000,000 spot (radius-85 area -28,000,000 at the gate: chance 0, strength 5, dist 100), control patch 200 east at spot 0 untouched dirt: explosion fired within one 40-tick boundary of the drain
```

The centre cell was already air at the first poll after the drain (the
blast lands on the first 40-tick boundary; the readback happens after
`ctl wait 10`). All five baseline cells read dirt before the drain and
air after it (parsed `ctl block` replies above); all five control cells
200 east read dirt after it, at spot 0. Fail-capable legs:
`SELFTEST=effect-explosion` inverts the centre-cell assertion —
`FAIL: the centre floor cell (selftest: must fail) is minecraft:air,
expected minecraft:dirt` + `EXIT:1` (`e2e-selftest-effect-explosion.log`);
`SELFTEST=1` inverts the altar conservation to `EXIT:1`; `CONTROL=1`
shows the unmodded game refusing `/naturesaura aura` (`Unknown or
incomplete command`) and `naturesaura:aura_bloom` (`Unknown block type`),
then phases A-U pass modded in the same log + `EXIT:0`. No screenshot
claimed: the leg is `--offscreen` and asserts parsed values.

### Ladder (all through `build-slot.sh`; `BUILD_LOCAL=1` only for the scoped `check`/`fits` step)

`check`/`fits` ran local because the remote runner cannot verify the
signed SDK channel (`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`);
every other cargo step was forwarded with `BUILD_LOCAL` unset. The e2e
legs stayed **local through leased `--step e2e` runs** (the script names
absolute local paths and launches `--offscreen`). Job `explosion-na`.

| Check | Result |
|---|---|
| `cargo test --offline` (red) | exit 101, `E0422` on the new explosion API (`explosion-red.log`) |
| `cargo fmt --check` + clippy + test (green) | exit 0, **68 passed** (`explosion-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`explosion-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (local) | `naturesaura 0.2.16 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 108643 bytes, sha256 `76a32fefc3aba7b1ba026e7e9ab29f13b87e8ff5213b918fabe3f176c5b7058b`, exit 0 (`explosion-check-fits.log`) |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (local) | `11cd443  made for`, exit 0 (`explosion-check-fits.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree (`explosion-verify-package.log`) |
| `data_shape.py` on tree and package | 11 recipe/loot files in the 26.3 dialect, exit 0 (`explosion-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-...` (`explosion-launcher-build.log`) |
| E2e default | phases A-U, `PASS:` + `EXIT:0` (`naturesaura-e2e/e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-explosion` → `FAIL: the centre floor cell (selftest: must fail) is minecraft:air, expected minecraft:dirt` + `EXIT:1`; `SELFTEST=1` → conservation `FAIL` + `EXIT:1` |
| Control | `CONTROL=1` → unmodded game refuses `/naturesaura` and `naturesaura:aura_bloom`, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (moss/flower/oak/plant-boost/nether-decay/balance/
spread/breathless precedent, re-verified this slice): a forwarded run's
evidence pull-back overwrote the canonical `sdk-test.log` with a stale
remote copy. The `explosion-*` logs are the cited evidence; the canonical
`sdk-test.log`/`sdk-clippy.log`/`sdk-fmt.log` were restored from
`explosion-lint.log` after the last forwarded cargo run,
`sdk-check-fits.log` from `explosion-check-fits.log`, and
`verify-sdk-package.py` re-read 68 passed from the restored log. Canonical
e2e logs in `naturesaura-e2e/` were re-read after every leg (both
`--strict` gates below read them directly).

### Coverage moved by this slice

| Family | In 0.2.16 | Status | Proof |
|---|---|---|---|
| explosion effect (`ExplosionEffect`) | negative-spot/radius-85 gate (floor −5,000,000), chance gate, strength/dist steps and caps, 40-tick cadence, surface-height centre with loaded/reach refusals, sourceless no-fire blast through `LevelRef::explode`, every dimension | **tested** | 3 unit tests; phase U (centre + 4 neighbours dirt→air within one 40-tick boundary at area85 −28,000,000, control patch 200 east dirt at spot 0); `SELFTEST=effect-explosion` inverts the centre cell |
| explosion centre scatter (gaussian) | spot column instead (grass-die precedent) | **deviation recorded** | unit test `explosion_target_is_the_spot_column_when_the_surface_is_within_dist`; phase U exact cells |
| explosion drop policy (`BlockInteraction.DESTROY`) | `ExplosionInteraction::Block`; drops may decay under `block_explosion_drop_decay` | **deviation recorded** | derivation log pin mapping (`types.rs:651-656`) |
| everything from slices 1-5, leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance, spread and breathless slices | unchanged code paths (plus the new due gate and the phase-L sequencing) | **tested (unchanged)** | phases A-T green in the same default run; 68 unit tests green |
| standing blocks | — | **blocked(no-public-fire-helper)** / **blocked(no-faithful-bush-target-set)** / **blocked(no-carried-\*)** / **blocked(no-living-heal-effect-read)** | unchanged; re-verified in the derivation log |

### Delivery (0.2.16)

`ports/naturesaura/naturesaura.hmod`: **108,643 B**, SHA-256
`76a32fefc3aba7b1ba026e7e9ab29f13b87e8ff5213b918fabe3f176c5b7058b`, 105
entries, no packed `Cargo.lock`. Changelog for the PR append: every 40
ticks, at a negative drain spot whose radius-85 area is at most
−5,000,000, the explosion effect now sets off a sourceless, fireless
blast at the spot's surface column (strength one per 5,000,000 of area
debt capped at 5, reach one per 200,000 capped at 100, and a chance gate
that always passes once the debt reaches 27,800,000), destroying blocks
around it. Proven in game in phase U (centre and neighbour floor cells
destroyed within one 40-tick boundary at area85 −28,000,000, control
patch 200 east at spot 0 untouched), with a `SELFTEST=effect-explosion`
inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Next slice

- **Family:** the **anger drain-spot effect** (`chunk/effect/
  AngerEffect`, from `FINDINGS.md` §3.1's remaining `chunk/effect/*`
  families; read in full at tag `41.10`: the same threshold shape as
  breathless — `spot < 0`, radius-50 area not positive,
  `dist = min(|area|/50000, 75)` refused below 10, box
  `new AABB(pos).inflate(dist)` — every 100 ticks each `NeutralMob` in
  the box is set to target the nearest player within 25 blocks).
  Gate first in the brief on a public mob-target/anger write at the pin
  (`NeutralMob.setTarget` surface); absent part is `blocked(<symbol>)`.
  Replenishing/cache-recharge stay blocked on uncarried container
  blocks, and the standing blocks (`no-public-fire-helper`,
  `no-faithful-bush-target-set`, `no-carried-*`,
  `no-living-heal-effect-read`) are untouched.
- **Why it fits:** `deep`-tier logic on owned infrastructure (the
  breathless box scan and 100-tick gate already exist), no uncarried
  block or item needed for the effect itself.
- **In-game assertion:** a neutral mob (a wolf) inside the inflated box
  of a −2,500,000 spot (radius-50 area −1,500,000, `dist` 30) with the
  player standing within 25 blocks gains the player as its target —
  parsed via `/data get entity … AngryAt` through `ctl command` (the
  breathless phase-T readback precedent), carrying the player's UUID —
  while a neutral mob 100 blocks east at spot 0 carries no `AngryAt`;
  `/naturesaura spot`/`aura` prove the threshold, spread's fills
  conserve the radius-50 area as in phase T, and the explosion pass
  cannot fire there (area85 ≈ −1,500,000, above its floor).
  `SELFTEST=effect-anger` inverts the inside-mob assertion to `EXIT:1`;
  phases A-U stay green in the same run.

## Slice — the anger drain-spot effect (0.2.17, 2026-12-13)

**Version 0.2.17.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries
`AngerEffect`. It was not published by this job; the orchestrator
appends it to the retained open PR for this id.

### Derivation and gate first (evidence: `anger-derivation.log`, `anger-probe.log`)

`AngerEffect.java` (81 lines) re-read in full at tag `41.10`
(`70b93d37037f3559312834f0f42e824431090b64`) before any code:

- `calcValues` (26–37): `spot >= 0` refuses; radius-50 area aura
  `> 0` refuses (exactly 0 passes, then refuses on `dist`);
  `dist = min(|area| / 50000, 75)` refused below 10; the box is
  `new AABB(pos).inflate(dist)`. Identical shape to breathless minus amp.
- `update` (55–69): every 100 ticks of absolute game time; each
  `LivingEntity` in the box that is a `NeutralMob` and has a player
  within 25 blocks (`level.getNearestPlayer(entity, 25)`) gets
  `NeutralMob.setTarget(player)`. `appliesHere` is the `angerEffect`
  config (default true). Registered **last** of the thirteen effects
  (`DrainSpotEffects.init`, after nether decay).

Per-part gate verdicts at `11cd443` (fresh greps, in the derivation log):

- Target write **present**: `MobRef::set_target(host, Option<LivingRef>)`
  (generated host :4075; trait `host/mobs.rs:404-415`) — the pin's
  `Mob.setTarget`, running the species' own setter side effects and
  refusing brain-backed species and invalid targets (a creative or
  spectator player, peaceful, a player-built golem, a pet's owner).
  Implementation traced in the pin game (`native_mob_refs.rs:266-306`,
  `mobs/target.rs:12-51`).
- `instanceof NeutralMob` **blocked(no-neutralmob-class-test)**: no
  public `NeutralMob` symbol in the SDK. The port matches the six
  vanilla species by entity id instead (oak-sapling precedent): the
  pin's persistent-anger species (`mobs/neutral_anger.rs:27-36`:
  wolf, iron golem, polar bear, enderman, zombified piglin) plus the
  bee, which keeps its own `NeutralMob` anger (`mobs/bee.rs:213-273`).
  None of the six is brain-backed, so `set_brain_target` is not needed.
  Modded `NeutralMob` subclasses are missed (recorded deviation).
- Nearest player: no helper; the manual equivalent (level-filtered
  `server_players()` positions, already the port's idiom) is present,
  and the creative/spectator refusal sits inside `set_target`'s
  validity rule, as upstream's `asValidTarget` chain.
- Box scan **present** (`LevelRef::entities_in`, `host.mob` narrowing —
  the breathless scan).
- Readback key: the pin saves the anger target under **`angry_at`**, not
  the Java `AngryAt` (`entity_nbt.rs:700-721`; the `active_effects`
  precedent). A Java-spelling probe line is in the phase-V log
  (`Found no elements matching AngryAt`). And the value a `Who::Player`
  target saves as is the pin's single-player reference UUID
  `offline_uuid("Player")` (`entity_nbt.rs:342-352`), **not** the joined
  account's entity UUID — probed in game (`anger-probe.log`) before
  phase V asserted on it (see harness fix below).

### Red, then green

Red (tests only, `anger-red.log`, slot exit 101): `anger`, `Anger`,
`anger_due`, `is_neutral_mob`, `anger_target_player` and the constants
did not exist (29 errors). Green: **72 passed** (68 before + the gate
with its −2,500,000/−1,500,000 tune (dist 30), the sign refusals, the
dist floor at −500,000, the 75 cap including `i32::MIN`, the 100-tick
due gate, the six-species set with cow/piglin/spider negatives, and
the nearest-player rule with its exact-25 boundary), `anger-lint.log`
(one forwarded lease: fmt, clippy, test; exit 0 after hand-applying
the fmt reflows it printed).

### The change and its deviations

- `src/runtime.rs`: `anger`, `Anger`, `anger_due`, `is_neutral_mob`,
  `anger_target_player`, and the constants (`ANGER_RADIUS = 50`,
  `ANGER_MIN_DIST = 10`, `ANGER_MAX_DIST = 75`, `ANGER_TICKS = 100`,
  `ANGER_PLAYER_RANGE = 25`).
- `src/lib.rs`: `anger_at` after nether decay in `effects_second`
  (registration order), riding the same 100-tick due flag breathless
  uses; it inflates the spot's box by `dist`, keeps the six species by
  `entity.kind(host).id(host)`, picks the nearest level player within
  25 through the runtime rule, and writes through
  `MobRef::set_target`. The wolf's own tick then derives its
  persistent anger target from the new target
  (`tame::update_persistent_anger`). Deviations, recorded: the
  100-tick gate rides the running-tick counter (period identical,
  phase arbitrary); the magnitude is i64 so `i32::MIN` cannot overflow
  as Java's `Math.abs(int)` would (breathless precedent); the species
  set is by id (above); the `angerEffect` config gate and the
  `isActiveHere` editor visualization are not ported.
- Version bumped 0.2.16 to 0.2.17 in `horizon-mod.toml` and
  `Cargo.toml`, with the description gaining the anger sentences.

### Harness fix (phase V, measured red first)

The first phase-V run (`e2e-anger-red.log`, `EXIT:1`) failed honestly
at poll 35: the inside wolf's parsed `angry_at` was a version-4 mob
UUID, not the account UUID the harness expected. Two pin facts the
probe (`anger-probe.log`, a clean one-wolf rig) then established:
(a) a `Who::Player` anger target saves as `offline_uuid("Player")`
(ints `-1608632253,-450807400,-1786055591,-2146546415`, computed
independently from `MD5("OfflinePlayer:Player")`), because that is
the pin's single-player reference (`entity_nbt.rs:344-352`), while
`/data get entity @a UUID` reads the joined account's UUID;
(b) a wolf's own goals can derive anger at a mob between boundaries,
so phase V now clears ambient mobs around both cells before summoning,
logs both wolves' baseline UUIDs, and polls until `angry_at` is exactly
the player reference value (logging any non-player value against the
baseline UUIDs). No asserted threshold changed; the expected UUID
representation is the pin's, stated above.

### In-game proof (phase V, one run with A-U)

Debt spot −2,500,000 at (1880, 200, 40), AI wolves on the spot and 100
blocks east at spot 0 (NoAI would freeze the anger derivation; the
player stands in survival with resistance 254, 20 blocks west). Balance
cannot reach the spot (no spot ≥ 100,000 within radius 80); spread's
fills conserve the radius-50 area; the explosion gate cannot fire
(radius-85 area ≈ −1,500,000, above its floor).

```
  data get entity wolf at 1880,200,40 (distance ..30) angry_at: {"chat":["Found no elements matching angry_at"],"ok":true}
  baseline: the inside wolf carries no angry_at before the drain
  data get entity wolf AngryAt (Java spelling probe): {"chat":["Found no elements matching AngryAt"],"ok":true}
  poll 13: inside wolf angry_at ints -1608632253,-450807400,-1786055591,-2146546415 (player reference ints -1608632253,-450807400,-1786055591,-2146546415, player account UUID ints 1669361390,1390033027,-1415756165,1128887634)
  data get entity wolf at 1980,200,40 (distance ..15) angry_at: {"chat":["Found no elements matching angry_at"],"ok":true}
  control wolf 100 blocks east carries no angry_at: {"chat":["Found no elements matching angry_at"],"ok":true}
  Aura spot at 1880, 200, 40: -196000
  Nature's Aura at 1880, 200, 40 (radius 50): area=-1500000 base=1000000 spots=-2500000 count=7
```

Fail-capable legs: `SELFTEST=effect-anger` inverts the inside-wolf
assertion — `FAIL: the inside wolf's angry_at (selftest: must fail) is
-1608632253,-450807400,-1786055591,-2146546415, expected 0,0,0,0` +
`EXIT:1` (`e2e-selftest-effect-anger.log`); `SELFTEST=1` inverts the
altar conservation to `EXIT:1`; `CONTROL=1` shows the unmodded game
refusing `/naturesaura aura` (`Unknown or incomplete command`) and
`naturesaura:aura_bloom` (`Unknown block type`), then phases A-V pass
modded in the same log + `EXIT:0`. No screenshot claimed: the leg is
`--offscreen` and asserts parsed values.

### Ladder (all through `build-slot.sh`; `BUILD_LOCAL=1` only for the scoped `check`/`fits` step)

`check`/`fits` ran local because the remote runner cannot verify the
signed SDK channel (`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel`);
every other cargo step was forwarded with `BUILD_LOCAL` unset. The e2e
legs stayed **local through leased `--step e2e` runs** (the script names
absolute local paths and launches `--offscreen`). Job `anger-na`.

| Check | Result |
|---|---|
| `cargo test --offline` (red) | exit 101, 29 errors: the new anger API did not exist (`anger-red.log`) |
| `cargo fmt --check` + clippy + test (green) | exit 0, **72 passed** (`anger-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`anger-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (local) | `naturesaura 0.2.17 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 110995 bytes, sha256 `b0ab984c6c193f65fd3ec25a96aa902ec455248fae9ba10fcf0d59bad6bf198e`, exit 0 (`anger-check-fits.log`) |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (local) | `11cd443  made for`, exit 0 (`anger-check-fits.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree (`anger-verify-package.log`) |
| `data_shape.py` on tree and package | 11 recipe/loot files in the 26.3 dialect, exit 0 (`anger-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-00d0c35f3ebf` (`anger-launcher-build.log`) |
| E2e default | phases A-V, `PASS:` + `EXIT:0` (`naturesaura-e2e/e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-anger` → `FAIL: the inside wolf's angry_at (selftest: must fail) is -1608632253,-450807400,-1786055591,-2146546415, expected 0,0,0,0` + `EXIT:1`; `SELFTEST=1` → conservation `FAIL` + `EXIT:1` |
| Control | `CONTROL=1` → unmodded game refuses `/naturesaura` and `naturesaura:aura_bloom`, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (explosion precedent, re-verified this slice):
the canonical `sdk-test.log`/`sdk-clippy.log`/`sdk-fmt.log` were
restored from `anger-lint.log` after the last forwarded cargo run and
re-verified fresh (`verify-sdk-package.py` then reads `72 passed`);
canonical e2e logs in `naturesaura-e2e/` were re-read after every leg
(default `PASS`/`EXIT:0`, selftest-anger `FAIL`/`EXIT:1`, selftest
`FAIL`/`EXIT:1`, control `PASS`/`EXIT:0`).

### Coverage moved by this slice

| Family | In 0.2.17 | Status | Proof |
|---|---|---|---|
| anger effect (`AngerEffect`) | negative-spot/radius-50 gate (dist floor 10, cap 75), 100-tick cadence, inflated-box scan, six vanilla NeutralMob species by id, nearest player within 25, target write through `MobRef::set_target`, every dimension | **tested** | 4 unit tests; phase V (inside wolf `angry_at` exactly the player reference UUID `-1608632253,-450807400,-1786055591,-2146546415` at poll 13, control wolf none, radius-50 area −1,500,000 conserved through spread fills); `SELFTEST=effect-anger` inverts it |
| `NeutralMob` class test (`instanceof`) | six-id set instead; modded subclasses missed | **blocked(no-neutralmob-class-test)** | derivation log: no public symbol in the SDK; species set measured from the pin's `persistent_anger` + bee |
| `AngryAt` Java save key | pin key `angry_at`; player value `offline_uuid("Player")`, not the account UUID | **deviation recorded** | `anger-probe.log`; phase-V `AngryAt` probe line (`Found no elements matching AngryAt`) |
| everything from slices 1-5, leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance, spread, breathless and explosion slices | unchanged code paths (plus the new due call and registration-order slot) | **tested (unchanged)** | phases A-U green in the same default run; 72 unit tests green |
| standing blocks | — | **blocked(no-public-fire-helper)** / **blocked(no-faithful-bush-target-set)** / **blocked(no-carried-\*)** / **blocked(no-living-heal-effect-read)** | unchanged |

### Delivery (0.2.17)

`ports/naturesaura/naturesaura.hmod`: **110,995 B**, SHA-256
`b0ab984c6c193f65fd3ec25a96aa902ec455248fae9ba10fcf0d59bad6bf198e`, 105
entries, no packed `Cargo.lock`. Changelog for the PR append: every
100 ticks, at a negative drain spot whose radius-50 area is not
positive, the anger effect now sets every neutral mob in the spot's
inflated box (reach |area|/50000 capped at 75) on the nearest player
within 25 blocks, through the pin's public `MobRef::set_target`
write; the six vanilla NeutralMob species are matched by entity id
because the pin exposes no class test
(`blocked(no-neutralmob-class-test)` for modded subclasses). Proven
in game in phase V (inside wolf `angry_at` exactly the pin's player
reference UUID at poll 13, control wolf 100 blocks east carrying
none, the radius-50 area conserved at −1,500,000 through spread's
fills), with a `SELFTEST=effect-anger` inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Next slice

- **Family:** the **replenishing drain-spot effect**
  (`chunk/effect/ReplenishingEffect`, from `FINDINGS.md` §3.1's remaining
  `chunk/effect/*` families; skimmed at tag `41.10`: at a negative spot
  every effect second it picks random `ISpotDrainable` block entities
  within 25 (up to 7 picks), drains each passively by up to the spot's
  debt, and stores the drained aura back into the spot — upstream's
  only `ISpotDrainable` tile is `BlockEntityAncientLeaves`'s
  `NaturalAuraContainer` (Overworld type, 2,000 aura stored, 500 per
  passive drain)). Gate first in the brief on carrying the
  `ancient_leaves` block + block entity and on the pin's block-entity
  read/write for its container compound; absent a part it is
  `blocked(<symbol>)`. Cache-recharge (player aura insertion) and
  animal (effect powder, egg-to-chicken spawn, animals in love) stay
  behind it; ore spawn, the nether-grass branches and the standing
  blocks (`no-public-fire-helper`, `no-faithful-bush-target-set`,
  `no-carried-*`, `no-living-heal-effect-read`,
  `no-neutralmob-class-test`) are untouched.
- **Why it fits:** `deep`-tier logic on owned infrastructure (the
  per-second driver, the spot store, and the block-entity Parts the
  moss/flower/oak generators already use); the new surface is one
  carried block whose container is passive-drain only.
- **In-game assertion:** place the carried ancient leaves within 25 of
  a −2,500,000 spot in the Overworld with its container at 2,000 (the
  block entity's initial compound), tick past one effect second, and
  assert via `/naturesaura spot`/`aura` that the spot rose by the
  passive drain (≤500 per pick, the deterministic port pick stated in
  the brief) while a leaves block 100 blocks east at spot 0 kept its
  2,000; `/naturesaura spot`/`aura` prove the threshold, spread's
  fills conserve the radius-50 area as in phase V, and a second
  leaves block inside the box is drained only on its own pick.
  `SELFTEST=effect-replenishing` inverts the inside-spot assertion to
  `EXIT:1`; phases A-V stay green in the same run. Re-read
  `ReplenishingEffect` and `BlockAncientLeaves`/`BlockEntityAncientLeaves`
  in full at tag `41.10` before writing the brief — do not guess the
  container's initial aura, drain amount or type rule from this note.

## Slice — the replenishing drain-spot effect (0.2.18, 2026-12-13)

**Version 0.2.18.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries
`ReplenishingEffect` together with the `ancient_leaves` block and its block
entity. It was not published by this job; the orchestrator appends it to the
retained open PR for this id (publisher resolves it).

### Derivation and gate first (evidence: `replenishing-derivation.log`, `replenish-probe.log`)

`ReplenishingEffect.java` (62 lines) re-read in full at tag `41.10`
(`70b93d37037f3559312834f0f42e824431090b64`) before any code, with
`ISpotDrainable`, `NaturalAuraContainer`, `BasicAuraContainer`,
`BlockEntityAncientLeaves`, `BlockAncientLeaves`, `Helper` and
`DrainSpotEffects`:

- `update` fires only at a **negative** spot, every effect second (no
  internal cadence gate; `AuraChunk.update` is the once-a-second driver).
  Registered **third** (after grass death and plant boost, before balance);
  `appliesHere` unconditional, and no `ModConfig` gate exists for it
  (`grep eplenish` hits only the class and its registration).
- Candidates: every `ISpotDrainable` block entity with `distSqr <= 25²` in
  loaded chunks (`Helper.getBlockEntitiesInArea`). A repo-wide grep finds
  exactly **one** construction: `BlockEntityAncientLeaves`'s
  `NaturalAuraContainer(TYPE_OVERWORLD, 2000, 500)` — stored and maximum
  2,000 (the constructor starts it full), passive drain 500, saved under
  `BasicAuraContainer.writeNBT`'s `aura` key when the save is not the
  block-item form, and `storeAura` always answers 0 (passive-drain only).
- Picks: `nextInt(6) + 1` uniformly random tiles with replacement (the
  anger skim's "up to 7 picks" is corrected: the loop runs `i0 + 1` times).
  Per pick: the container's type must accept the level's aura type
  (`isSimilar` is identity, the container's type is `TYPE_OVERWORLD`, so
  the pass drains only in the Overworld); `drained = drainAuraPassively(-spot)`
  = `min(500, -spot, stored)`; draining `<= 0` wastes the pick; otherwise
  the drained aura is stored into the effect spot with the
  `aimForZero=true` convenience overload and the local spot tracking
  advances. The `spot >= drained` break can only exit early near zero (the
  drain is capped by the debt), so the observable behaviour is the picks'
  sum.

Per-part gate verdicts at `11cd443` (fresh greps, in the derivation log):

- `ancient_leaves` carry **present**: the jar's single-variant blockstate,
  block/item models, texture and silk-touch loot table (7 new files), no
  recipe in the jar. Declaration on the `minecraft:oak_leaves` template
  (upstream's class is `LeavesBlock`); the `""` variant binds over the
  template's `distance`/`persistent`/`waterlogged` states — proven in game
  (phase H readback and the probe's full state strings).
- Block-entity enumeration **present**: `LevelRef::block_entities(host, min,
  max)` — loaded chunks of the box, maxima exclusive, sorted by position,
  `None` over more than 64 chunks; a radius-25 box spans at most 5x5
  chunks, so the cap cannot fire.
- Container read/write and the fresh compound **present**: the Parts idiom
  moss/flower/oak already use (`block_entity` answers `{aura: 2000}` — no
  tick subscription, upstream's tile never ticks), reads through
  `entity.data(host)`, writes through the port's `merge_data` helper (its
  client update is upstream's `sendToClients`).
- Spot store **present**: `store_at` is `aimForZero=true`, upstream's
  `storeAura(pos, amount)` overload.
- The deterministic pick is a **recorded deviation**, below.

### Red, then green

Red (tests only, `replenish-red.log`, slot exit 101): `replenish_drain`,
`replenish_pick`, `Replenish` and the constants did not exist. Green: **74
passed** (72 before + the drain caps — passive 500, debt, stored, empty and
`i32::MIN` — and the pick: nearest drainable candidate inside the sphere,
exactly-25 counted, equidistant tie by position, empty nearest skipped,
debt-capped pick), `replenish-lint.log` (one forwarded lease: fmt, clippy,
test; exit 0 after hand-applying the fmt reflows it printed and one
`then_some` clippy fix).

### The change and its deviations

- `src/runtime.rs`: `replenish_drain`, `replenish_pick`, `Replenish`, and
  the constants (`REPLENISH_RADIUS = 25`, `REPLENISH_PASSIVE = 500`,
  `ANCIENT_LEAVES_AURA = 2_000`).
- `src/lib.rs`: `AncientPart` (initial compound `{aura: 2000}`, no tick)
  on the new `ancient_leaves` block-entity type; `replenish_at` after
  plant boost in `effects_second` (registration order), Overworld only:
  live spot read, `block_entities` over the radius-25 box (maxima
  exclusive, hence `+1`), ancient-leaves filter by block key, container
  read clamped to 2,000, picked container written back through
  `merge_data`, and only then the drained amount stored into the spot.
  Deviations, recorded: upstream's 1–6 random picks become **one
  deterministic pick on the nearest drainable candidate** (upstream's
  minimum pick count, the grass-die/plant-boost minimum-attempts
  precedent; the moss first-target precedent for the choice) — with a
  full container the rise is then exactly 500 a second instead of upstream's
  random 500–2,000; candidates that would drain nothing are skipped (in
  the nearest-drainable reading), where upstream can waste its picks on
  them; the block's empty-container random tick to decayed leaves is not
  ported (the decayed leaves' own random tick is likewise not ported,
  slice 4), nor are the client colour provider (`0xE55B97`) or the
  `animateTick` particles (no client surface here, moss precedent).
- `tools/assemble_content.py`: `ancient_leaves` carried from the kept jar
  (7 new files: blockstate, both models, texture, item definition,
  declaration, loot table; the leaves tag gains it beside decayed leaves —
  upstream's jar tag lists both, and `LeavesBlock` ancestry is exactly what
  the grass-die leaf branch targets — and the creative tab gains it;
  `replenish-carry.log`: only those files differ). Version bumped 0.2.17
  to 0.2.18 in `horizon-mod.toml` and `Cargo.toml`, with the description
  gaining the replenishing sentences.

### Harness fixes (measured red first, without touching any asserted value)

Three harness defects surfaced, each reproduced before its fix
(`replenish-e2e-red.log`, `replenish-e2e-red2.log`,
`replenish-e2e-red3.log`, `replenish-probe.log`):

- **Leaves-template decay.** The H block (default state: `distance=7`,
  `persistent=false`) decayed to air on a random tick before phase I could
  break it — the probe measures a default-state block gone within 2,000
  ticks while a `persistent=true` block stands. H/I placements (and phase
  W's, already) are `persistent=true`, the phase-K oak-leaves precedent.
- **Arena fill edge.** Breaking the row's east end stands the player past
  the old `AX+12` fill edge; the player fell to the terrain and died (the
  probe's `ctl break` answers "the dead screen is open"). The arena floor
  now reaches `AX+20`.
- **The F recipient inside radius 25.** Phase F's spread left a −144,000
  recipient at (200,200,15); the H ancient leaves in the arena row sat
  inside its radius 25, so replenishing rose that spot by 500 a second
  between H and I and phase K read −143,000 against its exact −144,000.
  The H/I ancient cell moved remote (`AX+50`, its own dirt floor in phase
  I), where no negative spot is near; it is broken in phase I, before any
  later debt exists near it.

One flake with no harness change: in one default run the phase-V control
wolf gained a mob-derived `angry_at` from ambient mobs (the race the anger
slice recorded for the inside wolf); the re-run was green with the
assertions untouched (`replenish-e2e-red4.log`).

### In-game proof (phase W, one run with A-V)

Twenty partner blooms inside radius 25, each drained to exactly 80,000
(below balance's floor), hold the radius-25 area at exactly 2,600,000
before the debt; the debt is drained **last**, so no balance boundary can
find a debt to fill during tuning. After the −2,500,000 drain the
radius-25 area is exactly 100,000 (deviation 900,000 < spread's
1,000,000 floor at the debt and at every partner), so spread can never
fire in the window; grass death, breathless and anger refuse on the
positive radius-50 area (100,000), explosion on the radius-85 area above
its floor. Polls read the first changed spot (passes every 20 ticks, poll
cycles a few ticks):

```
  Nature's Aura at 2080, 200, 40 (radius 25): area=2600000 base=1000000 spots=1600000 count=20
  data get block at 2080,200,40 (whole-compound probe): {"chat":["2080, 200, 40 has the following block data: {x: 2080, y: 200, z: 40, id: \"naturesaura:ancient_leaves\", aura: 2000}"],"ok":true}
  data get block at 2080,200,40 aura: {"chat":["2080, 200, 40 has the following block data: 2000"],"ok":true}
  data get block at 2180,200,40 aura: {"chat":["2180, 200, 40 has the following block data: 2000"],"ok":true}
  Aura spot at 2180, 200, 40: 0
  Aura spot at 2080, 200, 40: -2499500
  poll 0: debt spot -2500000 -> -2499500
  Nature's Aura at 2080, 200, 40 (radius 25): area=100500 base=1000000 spots=-899500 count=21
  data get block at 2080,200,40 aura: {"chat":["2080, 200, 40 has the following block data: 1500"],"ok":true}
  data get block at 2180,200,40 aura: {"chat":["2180, 200, 40 has the following block data: 2000"],"ok":true}
  Aura spot at 2180, 200, 40: 0
```

The readback surface is the pin's `/data get block … aura` through
`ctl command` (the unit-answer form `... block data: 2000`; the
whole-compound probe line shows the saved keys, `id:
"naturesaura:ancient_leaves"` among them). Fail-capable legs:
`SELFTEST=effect-replenishing` inverts the risen-spot assertion —
`FAIL: the debt spot after replenishing (selftest: must fail) is -2499500,
expected -2500000` + `EXIT:1` (`e2e-selftest-effect-replenishing.log`);
`SELFTEST=1` inverts the altar conservation to `EXIT:1`; `CONTROL=1`
shows the unmodded game refusing `/naturesaura aura` (`Unknown or
incomplete command`) and `naturesaura:aura_bloom` (`Unknown block type`),
then phases A-W pass modded in the same log + `EXIT:0`. Phases A-V stayed
green in the same default run. No screenshot claimed: the leg is
`--offscreen` and asserts parsed readbacks (spot, area, container).

### Ladder (all through `build-slot.sh`; `BUILD_LOCAL=1` only for the scoped `check`/`fits` step after the forwarded failure)

`check`/`fits` were tried forwarded first (`BUILD_LOCAL` unset): `check`
passed forwarded, `fits` failed on the remote runner with no SDK release
for the build (`replenish-check-fits-forwarded.log` — the signed-channel
trap), so the scoped local pair ran with `BUILD_LOCAL=1` and
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` (`11cd443  made for`).
Every other cargo step was forwarded with `BUILD_LOCAL` unset. The e2e
legs stayed **local through leased `--step e2e` runs** (the script names
absolute local paths and launches `--offscreen`). Job `replenish-na`.

| Check | Result |
|---|---|
| `cargo test --offline` (red) | exit 101: the new replenish API did not exist (`replenish-red.log`) |
| `cargo fmt --check` + clippy + test (green) | exit 0, **74 passed** (`replenish-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`replenish-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (forwarded, then local) | `naturesaura 0.2.18 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 116596 bytes, sha256 `889b2bbd54d511409fc88e1819a97ee472a15f77c1bea77969b840925936cbb1`, exit 0 |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` | forwarded: exit 2, no SDK release on the remote runner (`replenish-check-fits-forwarded.log`); local pair: **`11cd443  made for`**, exit 0 (`replenish-check-fits.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree (`replenish-verify-package.log`) |
| `data_shape.py` on tree and package | 12 recipe/loot files in the 26.3 dialect, exit 0 (`replenish-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-98f3c3bc5b4c` (`replenish-launcher-build.log`) |
| E2e default | phases A-W, `PASS:` + `EXIT:0` (`naturesaura-e2e/e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-replenishing` → `FAIL: the debt spot after replenishing (selftest: must fail) is -2499500, expected -2500000` + `EXIT:1`; `SELFTEST=1` → conservation `FAIL` + `EXIT:1` |
| Control | `CONTROL=1` → unmodded game refuses `/naturesaura` and `naturesaura:aura_bloom`, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (explosion/anger precedent, re-verified this slice):
the canonical `sdk-test.log`/`sdk-clippy.log`/`sdk-fmt.log` were restored
from `replenish-lint.log` after the last forwarded cargo run,
`sdk-check-fits.log` from `replenish-check-fits.log`, and
`verify-sdk-package.py` re-read 74 passed from the restored log; canonical
e2e logs in `naturesaura-e2e/` were re-read after every leg (default
`PASS`/`EXIT:0`, selftest-replenishing `FAIL`/`EXIT:1`, selftest
`FAIL`/`EXIT:1`, control `PASS`/`EXIT:0`).

### Coverage moved by this slice

| Family | In 0.2.18 | Status | Proof |
|---|---|---|---|
| replenishing effect (`ReplenishingEffect`) | negative-spot gate, radius-25 sphere enumeration, passive `min(500, -spot, stored)` drain, `aimForZero` store into the spot, Overworld-only type rule, every effect second; one deterministic nearest-drainable pick (deviation above) | **tested** | 2 unit tests; phase W (spot −2,500,000 → −2,499,500 at poll 0, radius-25 area 2,600,000 → 100,500, inside container 2,000 → 1,500, control 2,000 at spot 0); `SELFTEST=effect-replenishing` inverts the risen spot |
| carried `ancient_leaves` block, item, loot table, block entity and leaves tag | blockstate/models/texture/declaration/loot, creative tab, `minecraft:leaves` entry; container starts full at 2,000 in the fresh compound, reads/writes through the saved `aura` key | **tested** | phases H (give/place/read back, 13 items / 10 blocks), I (plain pickaxe 0, silk touch 1, like decayed leaves), W (`/data get block` whole-compound probe shows `id` and `aura`) |
| ancient leaves empty-container random tick to decayed leaves; client colour `0xE55B97` and `animateTick` particles | — | **not ported** | deviations above (slice-4 random-tick and moss particle precedents) |
| cache-recharge, animal effects; ore spawn, nether-grass branches | — | **not ported** / **blocked(no-carried-\*)** | cache-recharge needs player-aura insertion and the `aura_cache` item, animal an effect powder and egg-to-chicken spawn — carried neither; standing blocks unchanged |
| everything from slices 1-5, leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance, spread, breathless, explosion and anger slices | unchanged code paths (plus the new effect pass in registration order) | **tested (unchanged)** | phases A-V green in the same default run; 74 unit tests green |

### Delivery (0.2.18)

`ports/naturesaura/naturesaura.hmod`: **116,596 B**, SHA-256
`889b2bbd54d511409fc88e1819a97ee472a15f77c1bea77969b840925936cbb1`, 112
entries, no packed `Cargo.lock`. Changelog for the PR append: at a negative
drain spot in the Overworld, the replenishing effect now drains the nearest
ancient leaves' passive aura container within 25 blocks by up to 500 aura
and stores it back into the spot once a second; the carried ancient leaves'
container starts full at 2,000 aura and is passive-drain only (upstream
makes 1–6 random picks, the port one deterministic nearest-drainable pick).
Proven in game in phase W (spot −2,500,000 → −2,499,500 within one effect
second, radius-25 area 100,500 with the 500 counted, inside container
2,000 → 1,500 read back through `/data get block`, control leaves 100
blocks east keeping 2,000 at spot 0), with a `SELFTEST=effect-replenishing`
inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

- **Family:** the **cache-recharge drain-spot effect**
  (`chunk/effect/CacheRechargeEffect`, from `FINDINGS.md` §3.1's remaining
  `chunk/effect/*` families; skimmed at tag `41.10`: at a spot ≥ 100,000
  whose radius-20 area reaches 1,500,000, every player in the box inflated
  by `clamp(aura/3500, 3, 15)` has `ceil(aura/250/spotCount)` aura inserted
  into their player aura (effect-powder inhibited), draining the same from
  the spot). Gate first in the brief on the two missing surfaces: a public
  player-aura insertion/read at the pin (`insertAuraIntoPlayer`'s analogue)
  and carrying the `aura_cache` item its display icon names; absent a part
  it is `blocked(<symbol>)`. Animal (effect powder, egg-to-chicken spawn,
  animals in love) stays behind it; ore spawn, the nether-grass branches
  and the standing blocks (`no-public-fire-helper`,
  `no-faithful-bush-target-set`, `no-carried-*`,
  `no-living-heal-effect-read`, `no-neutralmob-class-test`) are untouched.
- **Why it fits:** `deep`-tier logic on owned infrastructure (the
  per-second driver, the spot store, the box scan breathless/anger already
  use) — if the player-aura surface exists; otherwise it is a
  gate-and-stop slice like the generator-cap derivation.
- **In-game assertion:** a rich spot (four blooms in one cell, 600,000
  spot, radius-20 area exactly tuned via `/naturesaura aura … 20`) with the
  player standing inside the inflated box gains exactly the parsed
  per-player amount within one effect second (read back through whatever
  player-aura readout the gate finds, or the spot falling by exactly that
  amount per player in the box), while a player 100 blocks east at spot 0
  gains nothing; `/naturesaura spot`/`aura` prove the threshold.
  `SELFTEST=effect-cacherecharge` inverts the inside-player assertion to
  `EXIT:1`; phases A-W stay green in the same run. Re-read
  `CacheRechargeEffect` and the player-aura API in full at tag `41.10`
  before writing the brief — do not guess the amount formula or the
  insertion surface from this note.

## Slice — the cache-recharge drain-spot effect (0.2.19, 2026-12-13)

**Version 0.2.19.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries
`CacheRechargeEffect` together with the `aura_cache` item and its recipe. It
was not published by this job; the orchestrator appends it to the retained
open PR for this id (publisher resolves it).

### Derivation and gate first (evidence: `cacherecharge-derivation.log`)

`CacheRechargeEffect.java` (81 lines), `InternalHooks.java:30-53`,
`ItemAuraContainer`/`BasicAuraContainer`/`IAuraContainer`,
`Helper.getEquippedItem`, `ModRegistry.java:187-188,358,385-386`,
`ModConfig.java:36,104-106` and `DrainSpotEffects` re-read in full at tag
`41.10` (`70b93d37037f3559312834f0f42e824431090b64`) before any code:

- `calcValues`: `spot < 100000` refuses; radius-20 area aura
  (`1000000` + spot sum, with the spot **count**) `< 1500000` refuses;
  `dist = clamp(aura / 3500, 3, 15)` (Java int division — at the area floor
  the quotient is already 428, so the reach is 15 whenever the gate passes);
  the box is `new AABB(pos).inflate(dist)`; `amount = ceil(aura / 250F /
  spotCount)`.
- `update`: **every effect second** (no cadence gate; `AuraChunk.update` is
  the once-a-second driver), registered **eighth** (after spread).
  `appliesHere` is unconditional (its `cacheRechargeEffect` config aside).
  Per player in the box (`getEntitiesOfClass(Player.class, bb)`): skip when
  an active cache-recharge effect powder covers the player; when the
  simulate insert (`insertAuraIntoPlayer(player, amount, true)`) answers
  true, insert for real and `drainAura(pos, amount)` the spot.
- The carrier is **not** a player attachment: `auraPlayerInteraction` finds
  the first equipped stack (Curios first when that compat is present, then
  every inventory slot) carrying `AURA_CONTAINER_ITEM_CAPABILITY` and stores
  into it. `ItemAuraContainer` keeps the aura in the stack's persistent
  component `naturesaura:aura_data` (`{aura_amount: int}`, absent reads 0);
  `storeAura` moves `min(amount, max - stored)` and answers what moved.
  `aura_cache` is registered at max **400,000**, `aura_trove` at 1,200,000.

Per-part gate verdicts at `11cd443` (fresh greps, in the derivation log):

- Player inventory read/write **present**: `PlayerRef::inventory_slots`
  (non-empty slots lowest first, with components) and
  `PlayerRef::update_inventory_slot` (the in-place slot rewrite) in
  `surface.json`; `ItemStack::get`/`set` over a mod `Component` impl with
  the type registered through `Hooks::component_types` (the ironjetpacks
  precedent). The port registers `naturesaura:aura_data` and encodes
  upstream's `{aura_amount}` compound exactly.
- Box scan **present**: `LevelRef::entities_in` + `server_players()`
  narrowing (the breathless/anger precedent).
- `aura_cache` carry **present**: item model, texture, recipe (infused
  stone/infused iron/bucket — both mod ingredients already carried) and
  lang in the jar; the generator writes the 26.3 item definition and a
  `max_stack_size: 1` declaration (upstream `stacksTo(1)`).
- `aura_trove` **blocked(no-carried-naturesaura:aura_trove)**: the trove
  half of the container set is not carried, so no trove can exist in a game
  built with this package and the effect is exact on every item that does.
- Effect-powder inhibition, the `cacheRechargeEffect` config gate, the
  `isActiveHere` visualisation, the Curios-first lookup and fake players:
  **not ported** (no powder system, config surface, visualisation, Curios or
  fake-player surface at the pin; every landed effect precedent). Without
  powders upstream's check can never inhibit here either.

### Upstream defects fixed

One, proved from the artefact (campaign ruling 2026-11-11): when the
container is nearly full, upstream's simulate insert needs only `actual > 0`
(`CacheRechargeEffect.java:64`), the real insert stores `actual`
(`ItemAuraContainer.storeAura`), but the spot is drained the **full
requested amount** (`:66`) — with 100 aura of space and amount 6,400 the
player gains 100, the spot loses 6,400 and 6,300 aura is destroyed. The port
drains exactly what was stored (`cache_store`'s moved amount), pinned by
`cache_store_moves_only_what_fits_and_refuses_a_full_container` (399,900
stored + 6,400 offered → 400,000 held, 100 moved, so 100 drained). The
in-game leg uses an empty cache where actual equals amount, so its numbers
are upstream's either way; the fix's proof is the unit composition. Worth
an upstream report: yes, mechanically (any player whose cache crosses the
offered amount inside the box burns the remainder); filing is the
orchestrator's call.

The amount's float division (`aura / 250F / spotCount`, then `Mth.ceil`)
becomes exact integer ceil-division (`ceil(area / (250 * count))` in i64):
the spread slice's exact-total precedent, and at every area the gate admits
the float quotient is exact to the integer, so the amounts agree.

### Red, then green

Red (tests only, `cacherecharge-red.log`, slot exit 101): `cache_recharge`,
`CacheRecharge`, `cache_pick`, `cache_store` and the constants did not
exist (30 errors). Green: **77 passed** (74 before + the gate with the
600,000/1,600,000 tune (dist 15, amount 6,400), both floors at equality,
the count dilution and ceil remainder, the store caps with the partial-full
composition, and the first-container pick), `cacherecharge-lint.log` (one
forwarded lease: fmt, clippy, test; exit 0 after fixing the Compound key
type against the file's own `tag()` helper and two fmt reflows).

### The change and its deviations

- `src/runtime.rs`: `cache_recharge`, `CacheRecharge`, `cache_pick`,
  `cache_store`, and the constants (`CACHE_RECHARGE_RADIUS = 20`,
  `CACHE_RECHARGE_MIN_SPOT = 100_000`, `CACHE_RECHARGE_MIN_AREA = 1_500_000`,
  `CACHE_RECHARGE_MAX_DIST = 15`, `AURA_CACHE_MAX_AURA = 400_000`).
- `src/lib.rs`: the `AuraData` component (`naturesaura:aura_data`) and its
  `component_types` registration; `cache_recharge_at` after spread in
  `effects_second` (registration order, every dimension, every effect
  second): live spot and radius-20 sum/count re-read (the replenishing
  precedent — upstream's spot is the live `DrainSpot`), the spot's box
  inflated by `dist`, players from `server_players()` inside the
  `entities_in` result, the first `naturesaura:aura_cache` stack in
  `inventory_slots` order rewritten in place through
  `update_inventory_slot`, and exactly the stored amount drained.
  Deviations, recorded: the full-amount drain defect above; exact integer
  ceil for the amount; the powder inhibition, config gate, visualisation,
  Curios-first lookup and fake-player inclusion are not ported (above);
  `insertAuraIntoPlayer`'s creative early-out belongs to the extract
  direction only, so (as upstream) a creative player's cache still stores.
- `tools/assemble_content.py`: `aura_cache` carried from the kept jar
  (item model, texture, item definition, declaration with
  `max_stack_size: 1`, recipe, creative-tab entry; `cacherecharge-carry.log`:
  only those files differ). Version bumped 0.2.18 to 0.2.19 in
  `horizon-mod.toml` and `Cargo.toml`, with the description gaining the
  cache-recharge sentences.
- `tools/craft_check.py` phase G gains the aura-cache craft (the parity
  rule: a carried recipe is crafted in a real table); phase H's item list
  gains `aura_cache` (fourteen items).

### In-game proof (phase X, one run with A-W)

A lone 600,000 spot at (2280, 200, 40) from four blooms in one cell,
radius-20 area exactly 1,600,000, count 1: `dist = 15`,
`amount = ceil(1600000/250/1) = 6,400`. Balance cannot reach it (nearest
negative is the replenishing debt 200 blocks west, outside radius 80);
spread refuses it (radius-25 deviation 600,000 < 1,000,000). The player
stands 100 blocks east at the tuned spot first: passes over it gain the
cache nothing and drain nothing. Then inside the box the cache is polled
(each cycle a few ticks) until it first reads 6,400, and the player steps
back east at once so no second pass can land before the spot read:

```
  Nature's Aura at 2280, 200, 40 (radius 20): area=1600000 base=1000000 spots=600000 count=1
  Aura spot at 2380, 200, 40: 0
  control leg: the player 100 blocks east at spot 0 kept an empty cache (no aura_amount) and the rich spot kept all 600000 through passes over it
  poll 2: cache aura 6400
  data get entity player Inventory[{Slot:3b}]: {"chat":["Player06629 has the following entity data: {components: {\"naturesaura:aura_data\": {aura_amount: 6400}}, count: 1, Slot: 3b, id: \"naturesaura:aura_cache\"}"],"ok":true}
  Aura spot at 2280, 200, 40: 593600
  Nature's Aura at 2280, 200, 40 (radius 20): area=1593600 base=1000000 spots=593600 count=1
  rich spot 600000 -> 593600, radius-20 area 1600000 -> 1593600, cache 0 -> 6400 inside the box inflated by dist=15 and unchanged through further passes 100 blocks east: cache recharge inserted exactly ceil(1600000/250/1)=6400 into the player's aura cache within one effect second, and the player at spot 0 gained nothing
```

The readback surface is the pin's
`/data get entity @e[type=minecraft:player,…] Inventory[{Slot:3b}]`
through `ctl command`, parsed for `aura_amount` (the phase-W block
precedent); the fresh stack's reply carries no `components` key at all
(`{count: 1, Slot: 3b, id: "naturesaura:aura_cache"}`), which is the
baseline-0 evidence. Fail-capable legs: `SELFTEST=effect-cacherecharge`
inverts the stored assertion —
`FAIL: the cache aura after one cache-recharge pass (selftest: must fail)
is 6400, expected 0` + `EXIT:1` (`e2e-selftest-effect-cacherecharge.log`);
`SELFTEST=1` inverts the altar conservation to `EXIT:1`; `CONTROL=1`
shows the unmodded game refusing `/naturesaura aura` (`Unknown or
incomplete command`) and `naturesaura:aura_bloom` (`Unknown block type`),
then phases A-X pass modded in the same log + `EXIT:0`. Phases A-W stayed
green in the same default run. No screenshot claimed: the leg is
`--offscreen` and asserts parsed readbacks (spot, area, component).

### Ladder (all through `build-slot.sh`; forwarded first per step, no local pair needed)

`check`/`fits` were tried forwarded first (`BUILD_LOCAL` unset) and **both
passed forwarded this slice** (`11cd443  made for` on the remote runner,
`cacherecharge-check-fits-forwarded.log`), so the scoped local pair was
not needed. Every cargo step was forwarded with `BUILD_LOCAL` unset. The
e2e legs stayed **local through leased `--step e2e` runs** (the script
names absolute local paths and launches `--offscreen`). Job
`cacherecharge-na`.

| Check | Result |
|---|---|
| `cargo test --offline` (red) | exit 101: the new cache API did not exist (`cacherecharge-red.log`) |
| `cargo fmt --check` + clippy + test (green) | exit 0, **77 passed** (`cacherecharge-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`cacherecharge-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (forwarded) | `naturesaura 0.2.19 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 121961 bytes, sha256 `f4eb6e32979b06d0ba8f19cddf75e829d405857a47e2917c27ccc2b52fc8fc24`, exit 0 |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (forwarded) | **`11cd443  made for`**, exit 0 (`cacherecharge-check-fits-forwarded.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree (`cacherecharge-verify-package.log`) |
| `data_shape.py` on tree and package | 13 recipe/loot files in the 26.3 dialect, exit 0 (`cacherecharge-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-203b63d9b280` (`cacherecharge-launcher-build.log`) |
| E2e default | phases A-X, `PASS:` + `EXIT:0` (`naturesaura-e2e/e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-cacherecharge` → `FAIL: the cache aura after one cache-recharge pass (selftest: must fail) is 6400, expected 0` + `EXIT:1`; `SELFTEST=1` → conservation `FAIL` + `EXIT:1` |
| Control | `CONTROL=1` → unmodded game refuses `/naturesaura` and `naturesaura:aura_bloom`, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (explosion/anger/replenishing precedent, re-verified
this slice): the canonical `sdk-test.log`/`sdk-clippy.log`/`sdk-fmt.log`
were restored from `cacherecharge-lint.log` and `sdk-check-fits.log` from
`cacherecharge-check-fits-forwarded.log` after the last forwarded cargo
run, re-verified fresh (`verify-sdk-package.py` reads `77 passed`);
canonical e2e logs in `naturesaura-e2e/` were re-read after every leg
(default `PASS`/`EXIT:0`, selftest-cacherecharge `FAIL`/`EXIT:1`,
selftest `FAIL`/`EXIT:1`, control `PASS`/`EXIT:0`).

### Coverage moved by this slice

| Family | In 0.2.19 | Status | Proof |
|---|---|---|---|
| cache-recharge effect (`CacheRechargeEffect`) | 100,000 spot floor, radius-20 area floor 1,500,000 with spot count, `clamp(area/3500,3,15)` box, exact `ceil(area/250/count)` amount, every effect second in every dimension, first-container inventory scan, in-place component write, spot drained by the stored amount | **tested** | 3 unit tests; phase X (spot 600,000 → 593,600, radius-20 area 1,600,000 → 1,593,600, cache absent → `aura_amount: 6400` parsed from `/data get entity`, control player 100 east gaining nothing); `SELFTEST=effect-cacherecharge` inverts the stored assertion |
| full-amount drain past a nearly full container | drained exactly what was stored (100 of 6,400 in the unit composition) | **tested (fix)** | `cache_store_moves_only_what_fits_and_refuses_a_full_container` |
| carried `aura_cache` item and recipe | blockstate-less item: model/texture/definition/declaration (`max_stack_size: 1`)/recipe/creative tab; stored aura in the registered `naturesaura:aura_data` component | **tested** | phase G (crafted in a real table: 4 infused stone, 4 infused iron, bucket consumed), phase H (given and read back, fourteen items), phase X readback |
| `aura_trove` container (1,200,000 max) | — | **blocked(no-carried-naturesaura:aura_trove)** | derivation log: same class, not carried; no trove can exist in this package |
| effect-powder inhibition, `cacheRechargeEffect` config, `isActiveHere` visualisation, Curios-first lookup, fake players | — | **not ported** | deviations above (no powder/config/visualisation/Curios/fake-player surface at the pin) |
| cache item's shift-recharge inventory tick, trinket render, durability bar | — | **not ported** | the item family's own behaviours, not this effect; recorded in the derivation log |
| everything from slices 1-5, leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance, spread, breathless, explosion, anger and replenishing slices | unchanged code paths (plus the new effect pass in registration order) | **tested (unchanged)** | phases A-W green in the same default run; 77 unit tests green |
| standing blocks | — | **blocked(no-public-fire-helper)** / **blocked(no-faithful-bush-target-set)** / **blocked(no-carried-\*)** / **blocked(no-living-heal-effect-read)** / **blocked(no-neutralmob-class-test)** | cache-recharge's own trove block added above; the rest unchanged |

### Delivery (0.2.19)

`ports/naturesaura/naturesaura.hmod`: **121,961 B**, SHA-256
`f4eb6e32979b06d0ba8f19cddf75e829d405857a47e2917c27ccc2b52fc8fc24`, 117
entries, no packed `Cargo.lock`. Changelog for the PR append: at a spot of
at least 100,000 aura whose radius-20 area reaches 1,500,000, the
cache-recharge effect now stores `ceil(area/250/spotCount)` aura into the
aura cache of every player inside the spot's inflated box (reach capped at
15) once a second and drains the same from the spot, carrying the
`aura_cache` item (400,000 max, stored aura in its `naturesaura:aura_data`
component) and its recipe; the slice also fixes upstream draining the full
offered amount from the spot when a nearly full cache could only take part
of it (the stored amount is drained instead). Proven in game in phase X
(cache absent → `aura_amount: 6400` read back through `/data get entity`
at the lone 600,000 spot, spot falling 600,000 → 593,600, the player 100
blocks east at spot 0 gaining nothing), with a
`SELFTEST=effect-cacherecharge` inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Slice — the animal drain-spot effect (audit-only, blocked, 2026-12-13)

**No version bump.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice gates
`AnimalEffect` first (brief Task 1) and stops there: both branches require an
active animal effect powder, and the port carries none of the powder system,
while the pin cannot register the powder's carrier entity faithfully. Per the
brief's own gate ("absent part `blocked(symbol)` per part, keep prior legs
green; audit-only complete acceptable"), no code was written and **0.2.19 is
unchanged** (121,961 B, SHA-256
`f4eb6e32979b06d0ba8f19cddf75e829d405857a47e2917c27ccc2b52fc8fc24`, 77 tests).
Full derivation with line citations: `animal-derivation.log`.

### Upstream semantics (tag `41.10`, `chunk/effect/AnimalEffect.java`)

- `calcValues` (:35-48): spot `> 0`; radius-30 area (`1,000,000` + spot sum,
  with spot count) `>= 1,500,000` (signed); `chance =
  min(50, ceil(|area|/500000/count))`; `dist = clamp(area/150000, 5, 35)`;
  box `new AABB(pos).inflate(dist)`.
- `update` (:67-130): every 200 ticks; `|animals| >= maxAnimalsAroundPowder`
  (default 200, `ModConfig.java:80-82`) returns before both branches.
  Hatch (:77-104): per `ItemEntity` in the box, skip unless an **active
  animal powder covers the item's block position** (:81-82), the stack is an
  `EggItem` (:85) and `age >= lifespan/2` (:87); consume one egg (kill at
  count 1), spawn a chicken at the item with `setAge(-24000)` (:97-100), drain
  exactly **2,000** from the highest spot in radius 35 of the item (:102-103).
  Breed (:106-129): `nextInt(20) <= chance`; a random non-baby non-in-love
  animal `first` must have an **active animal powder at its own position**
  (:112-113; the partner needs none); the nearest eligible `second` within
  5 blocks is set in love with it (`setInLove(null)` + 7 heart particles,
  :132-142); drain **3,500** from the highest spot in radius 35 of `first`.
- `appliesHere` is the `animalEffect` config (default true); `isActiveHere`
  answers INHIBITED without a powder (:56-57) — for this effect (and
  ore-spawn/nether-grass) a powder **enables**, inverting the
  plant-boost/cache-recharge inhibition polarity.

### The powder system (the gate surface, absent in full)

`ItemEffectPowder` (`effect_powder`, component `naturesaura:effect_powder_data
{effect}`) places `EntityEffectInhibitor` on use, consuming the whole stack as
its range (`ItemEffectPowder.java:43-52`); the inhibitor entity keeps
`LevelData.effectPowders[effect] = [(eyePos, amount)]` current on
add/tick/move/remove and drops the powder stack when hit
(`EntityEffectInhibitor.java`); `InternalHooks.isEffectPowderActive`
(`InternalHooks.java:102-111`) checks the inflated-range bound per powder.
The port has none of it (fresh check: no powder file in the package, no
`effect_powder` declaration in tree data; only the five lang names ride
along). Firing the effect powder-free would invert the artefact's rule, so
the hatch branch is **blocked(no-effect-powder-system)** at
`AnimalEffect.java:81` and the breed branch at `:112`.

### Per-part pin verdicts at `11cd443` (fresh greps, derivation log)

| Part | Verdict |
|---|---|
| thresholds / box / chance / 200-tick cadence | present (pure runtime, landed-effect shape) |
| egg scan, age, shrink/kill | present (`Host::item_entity`, `ItemEntityRef::age/stack/set_stack`; no lifespan handle — the pin despawns items at age 6,000, so `age >= 3000` is `lifespan/2`) |
| chicken spawn + `setAge(-24000)` | present (`LevelRef::spawn_mob` + `MobRef::set_baby(true)` sets chicken age exactly -24,000, pin `finalize.rs:1093-1099`; `spawn_mob` finalizes where upstream `addFreshEntity` does not — recorded minor deviation) |
| hatch drain 2,000 / breed drain 3,500 (highest radius 35) | present (`highest_in` + `drain_at`) |
| animal scan / `Animal` test / baby test | present (`entities_in`, `Host::entity_type_is_animal`, `LivingRef::baby`) |
| in-love read | present via `EntityRef::nbt` `InLove` (no dedicated handle; the pin's own love probe reads it back) |
| set in love | **blocked(no-set-in-love-handle)** — no love write in the SDK surface; `EntityRef::merge_nbt {InLove:600}` sets the timer but retains a stale `LoveCause` (upstream `setInLove(null)` clears it) and fires no entity event 18 |
| powder item/component/store | **blocked(no-effect-powder-system)** |
| inhibitor carrier entity | **blocked(no-plain-entity-type-registration)** — content entity types are only thrown projectiles or living-mob copies (`content-mods.md:663-730`); the Registrar has no plain-entity builder, and a marker mob/display substitute would move, die and drop wrongly |

### Verification (0.2.19 unchanged, legs re-run green)

Build-slot scoping: `BUILD_LOCAL` unset and forwarded first for every cargo
step — forwarded `test` (fmt/clippy/test), `check`, `fits` and `build` all
passed, so no scoped local pair was needed for any compile step. The one
forwarded failure was the **e2e step** (exit 127 on the remote runner: the
script path is relative to the port cwd there while `tools/e2e.sh` expects the
campaign root), after which the e2e legs ran scoped-local through leased
`--step e2e` runs, as every landed slice records. Job `animal-na`.

| Check | Result |
|---|---|
| unit/clippy/fmt (forwarded) | exit 0, **77 passed** (`animal-lint.log`) |
| package twice (forwarded) | `cmp`-identical, SHA-256 `f4eb6e32…fc24` both builds (`animal-build.log`) |
| `check` + `fits` (forwarded) | `11cd443  made for`, exit 0 (`animal-check-fits-forwarded.log`) — no local pair |
| `verify-sdk-package.py` | 1/1 (`animal-verify-package.log`) |
| `data_shape.py` tree + package | 13 files, exit 0 (`animal-data-shape.log`) |
| e2e default (local leased) | phases A-X, `PASS:` + `EXIT:0` (`e2e-launcher.log`) |
| can fail | `SELFTEST=effect-cacherecharge` → `FAIL … is 6400, expected 0` + `EXIT:1` |
| control | `CONTROL=1` → unmodded game refuses `/naturesaura` and `naturesaura:aura_bloom`, then A-X pass modded, `PASS:` + `EXIT:0` |

Two harness notes, recorded honestly: the canonical `sdk-*.log` files were
pulled back stale by the forwarded runs and restored from `animal-lint.log` /
`animal-check-fits-forwarded.log` after the last leg (the standing trap;
`verify-sdk-package` re-reads 77 passed). The control leg needed four attempts
under full machine load (five slots running, four other e2e games): three
attempts died on poll-timing races in phases Q/W/V respectively (one extra
effect pass landing between a poll and its read: spot `-196000` vs `-700000`,
area `101000` vs `100500`, a wolf target missed inside its poll window), and
the fourth passed clean; the default leg on the identical binary passed A-X
on the first attempt. No screenshot claimed: the legs are `--offscreen` with
parsed readbacks.

### Coverage moved by this slice

| Family | In 0.2.19 | Status | Proof |
|---|---|---|---|
| animal effect — hatch branch | — | **blocked(no-effect-powder-system)** | derivation log: powder gate at `AnimalEffect.java:81`; spawn/age/drain surfaces present (table above) |
| animal effect — breed branch | — | **blocked(no-effect-powder-system)** + **blocked(no-set-in-love-handle)** | derivation log: powder gate at `:112`; no faithful love write at the pin |
| effect-powder system (item, component, level store, inhibitor carrier, placer) | — | **blocked(no-effect-powder-system)** / carrier **blocked(no-plain-entity-type-registration)** | derivation log §2-3; jar carries the files, the port carries none |
| everything from slices 1-5 and the leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance, spread, breathless, explosion, anger, replenishing and cache-recharge slices | unchanged | **tested (unchanged)** | phases A-X green in the same default run; 77 unit tests green |
| standing blocks | — | **blocked(no-public-fire-helper)** / **blocked(no-faithful-bush-target-set)** / **blocked(no-carried-\*)** / **blocked(no-living-heal-effect-read)** / **blocked(no-neutralmob-class-test)** / **blocked(no-carried-naturesaura:aura_trove)** | unchanged |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

- **Family:** the **effect-powder system** itself (`items/ItemEffectPowder`,
  its `effect_powder_data` component, the per-level powder store and the
  inhibitor carrier; five registered powders in `DrainSpotEffects.java:22-26`),
  from this slice's derivation (`animal-derivation.log` §2). It serves all
  five powders at once: enabling animal/ore-spawn/nether-grass and inhibiting
  plant-boost/cache-recharge (whose landed passes then gain the inhibition
  check upstream already has). Gate the carrier first: a faithful inhibitor
  needs a plain-entity registration the pin does not offer
  (`blocked(no-plain-entity-type-registration)` above) — before writing the
  brief, re-measure whether any pin surface (content entity copies, displays,
  attachments) can carry a stationary, hurt-to-retrieve, tick-synced powder
  without inventing a substitute entity; absent one, the powder system and
  both powder-gated remaining effects (`animal`, `ore_spawn`,
  `nether_grass`) stay blocked on that symbol. Ore spawn additionally needs
  its `naturesaura:*` ore outcome (`blocked(no-carried-naturesaura-ore)`).
- **Why it fits:** `deep`-tier logic on owned infrastructure (the per-second
  driver, the chunk store, the component registration pattern from
  `aura_data`) — if the carrier surface exists; otherwise it is a
  gate-and-stop slice and `animal` re-checks at the next pin.
- **In-game assertion:** with the carrier decided, place one `plant_boost`
  powder (recorded stack count = its range) over a sapling at a rich spot
  (600,000 spot, radius-30 area 1,600,000): the sapling 100 blocks east grows
  under plant boost while the powdered sapling stays a sapling and its spot
  keeps its 600,000 (no 3,500 drain); hit the inhibitor to retrieve the powder
  stack (parsed component `effect_powder_data`) and the sapling then grows.
  `SELFTEST=effect-powder` inverts the powdered-stays assertion to `EXIT:1`;
  phases A-X stay green in the same run. Re-read `AnimalEffect` and the
  powder files at tag `41.10` (derivation log §1-2) before writing the brief —
  do not guess the carrier from this note.

## Slice — the effect-powder system (0.2.20, 2026-12-13)

**Version 0.2.20.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice gates and
carries the effect-powder system itself (item, component, per-level store,
inhibitor carrier, placement, inhibition) at its minimum: a `plant_boost`
powder inhibiting plant boost in game. It was not published by this job; the
orchestrator appends it to the retained open PR for this id (publisher
resolves it).

### Gate first, and a refreshed verdict (evidence: `powder-derivation.log`)

The animal slice stopped on `blocked(no-plain-entity-type-registration)`,
grepped from an `entity_type` builder. Re-grepped fresh at `11cd443`, that
verdict is **wrong and is withdrawn**: the pin declares general entity types
(`Registrar::declare_general_entity`, `GeneralTypesRegistrar` in
`horizon-mod-vocab/src/parts/entity_types.rs:138-164`), ticks them
(`EntityPart::general_entity_tick`, game `entities/general/tick.rs` — no
motion integration, so a row stands where placed, as upstream's plain
`Entity` does), keeps `EntityPartState` on them through save/load (the
pin's own `part_state:robot` tests), and summons them
(`EntitiesServerHost::summon`). One pin quirk cost the first in-game run:
the general record load refuses a summon compound with no `UUID`
(`record_from_compound`, `entities/general.rs:379-387`; mob loads generate
one, general loads do not), so the port mints a UUID (placing player's uuid
mixed with a running serial) into the summon NBT. Upstream semantics, cited
in the derivation log: five powders (`DrainSpotEffects.java:22-26`), one
`effect_powder` item carrying `effect_powder_data {effect}`, whole-stack
placement at `hit.y + 1` with the count as range (`ItemEffectPowder.java:
43-52`, `EntityEffectInhibitor.java:43-51`), the per-level store keyed by
eye position (`LevelData.java:34`, refreshed every carrier tick,
`:194-206`), and `isEffectPowderActive`'s radius-64 candidate window plus
amount-inflated bounds (`InternalHooks.java:102-111`).

### Retrieval: blocked at this pin

Hitting the carrier to retrieve the stack
(`EntityEffectInhibitor.hurt`, `:129-137`) is
**blocked(no-player-attack-targeting-for-general-entities)**. The local
player's client targeting never includes general rows: `crosshair_entity_hit`
(`game/entities/pick_entity.rs:83-110`) covers remote objects, mobs,
redirectable projectiles and the dragon only; `targeting_entity_hit`'s
attackable match (`game/items/client_targeting.rs:103-125`) has no
`Target::General`; and the agent attack command resolves mobs only
(`game/runtime/agent/mod.rs:1433-1455`). The guest path fires
`attack_entity` but reports an empty kind for general rows
(`target_type`, `targets.rs:174`). The hook itself is implemented (drop the
exact stack, discard the carrier, cancel the blow; kind resolved through
the entity when the event's is empty) so it lands the day the pin targets
general rows. Phase Y asserts the block in game: a swing at the carrier
changes nothing.

### Upstream defect fixed

Placing a component-less or unknown-effect powder stack crashes upstream
(`EntityEffectInhibitor.place` unboxes a null colour,
`ItemEffectPowder.java:43-52` with `DrainSpotEffects`' map). The port
refuses the placement instead (no carrier, stack kept). Worth an upstream
report: yes, mechanically (any effect-less stack right-clicked crashes the
interaction); filing is the orchestrator's call.

### Red, then green

Red (tests only, `powder-red.log`, forwarded slot exit 101): `PowderStore`,
`PowderEntry`, `POWDER_EFFECTS` and `POWDER_CANDIDATE_RANGE` did not exist
(10 errors). Green: **80 passed** (77 before + the active query inside and
outside the inflated range, the radius-64 candidate window refusing a
huge-amount powder, upsert-by-uuid replacement and removal, and the
five-effect set), `powder-lint.log`.

### The change and its deviations

- `src/runtime.rs`: `POWDER_EFFECTS`, `POWDER_CANDIDATE_RANGE`,
  `PowderEntry`, `PowderStore` (`upsert`/`remove`/`entries`/`active`).
- `src/lib.rs`: the `EffectPowderData` component (`naturesaura:
  effect_powder_data`, `{effect}`, registered in `component_types` beside
  `aura_data`); the `InhibitorPart` entity Part with `EntityPartState`
  (`effect_powder_state`: effect + amount), its `general_entity_tick`
  upserting the per-level store (`Holder::Level`, keyed by carrier uuid
  where upstream matches the old eye position — the same entries, keyed
  stably); `PowderItemPart::use_on` (server side, whole-stack extract in a
  transaction, summon at the hit point + 1y with a minted UUID, state
  written before the row's first tick); `attack_entity` retrieval (above);
  `plant_boost_at` skips a plant an active plant_boost powder covers
  (`PlantBoostEffect.java:76`) and `cache_recharge_at` skips a covered
  player (`CacheRechargeEffect.java:62`) — the inhibition check both
  landed passes lacked. Deviations, recorded: creative extraction does not
  empty the hand (upstream's `setCount(0)` does; the pin's creative
  extract semantics, altar precedent); upstream's per-effect item tint and
  display names (`getName`/`getItemColor`) have no pin surface here, and
  the creative tab carries the plain stack (the content tab schema lists
  plain item ids); the inhibitor renderer and tick particles are client
  work, not ported (moss/flower/oak precedent); the eye position is the
  row position + its 1-block height.
- `tools/assemble_content.py`: `effect_powder` carried from the kept jar
  (item model, texture, item definition, declaration, creative-tab entry;
  `powder-carry.log`). Its tree-ritual recipes are not carried (the tree
  ritual itself is unported, as every token recipe).
- `tools/e2e.sh`: phase Y, phase H's item list extended to fifteen items,
  and one harness hardening: phase W's poll now steps the player 150
  blocks east on the first changed read (outside the 8-chunk effect scan)
  so no second pass lands between the spot read and the container reads —
  the load race the animal slice recorded for phase W, fixed in the
  phase-X step-out shape. No assertion weakened.

### In-game proof (phase Y, one run with A-X)

```
  data get entity player Inventory[{Slot:0b}]: {components: {"naturesaura:effect_powder_data": {effect: "naturesaura:plant_boost"}}, count: 30, Slot: 0b, id: "naturesaura:effect_powder"}
  held powder: effect_powder_data plant_boost, count 30 (parsed)
  poll 2: east block minecraft:oak_log, west block minecraft:oak_sapling
  Aura spot at 2580, 200, 40: 586000
  Aura spot at 2480, 200, 40: 600000
  west spot 600000, west sapling minecraft:oak_sapling, east spot 586000, east block minecraft:oak_log: the plant_boost powder inhibited the west sapling through charged passes (no 3,500 drain) while the east sapling grew on its equal spot
  ctl attack (crosshair on the sacrificial stone): {"alive":false,"health":null,"health_before":null,"hit":false,"ok":true,"target":null}
  data get entity item Item after the swing: {"chat":["No entity was found"],"ok":true}
  Aura spot at 2480, 200, 40: 600000
  retrieval blocked(no-player-attack-targeting-for-general-entities): the swing dropped no stack and the sapling stayed inhibited at spot 600000
```

The powder was placed on the west bloom (not a bonemeal target, so no
charged pass could fire before the carrier stood), then the west sapling
took the bloom's cell under it. The east sapling on its equal 600,000 spot
grew and drained 14,000 (4 passes of exactly 3,500, spot read 586,000);
the west spot kept exactly 600,000 and its sapling stayed
`minecraft:oak_sapling`. The swing broke its sacrificial stone (the
swing-occurred evidence) and dropped nothing. A first run's retrieval
attempt is also recorded honestly: aiming at the cell broke the sapling
itself in creative, which is why the sacrificial stone stands there now.
Fail-capable legs: `SELFTEST=effect-powder` inverts the powdered-sapling
assertion — `FAIL: the powdered sapling (selftest: must fail) is
minecraft:oak_sapling, expected minecraft:oak_log` + `EXIT:1`
(`e2e-selftest-effect-powder.log`); `SELFTEST=effect-cacherecharge` and
`SELFTEST=1` stay as before; `CONTROL=1` shows the unmodded game refusing
`/naturesaura aura` and `naturesaura:aura_bloom`, then phases A-Y pass
modded in the same log + `EXIT:0`. Phases A-X stayed green in the same
default run. No screenshot claimed: the leg is `--offscreen` and asserts
parsed values (component, spot, block ids, dropped-item absence).

Load flakes recorded honestly: the default leg needed several attempts
under full machine load (five e2e games running) — phase W's recorded
extra-pass race twice (fixed by the step-out above), phase V's control
wolf gaining anger once (the animal slice's flake), and phase Y's own
creative-break harness defect once. No code or package byte changed
between the passing attempts except the harness fixes named above.

### Ladder (forwarded first per step; fits scoped local)

Every cargo step ran forwarded with `BUILD_LOCAL` unset and passed, except
`fits`: the remote runner cannot verify the signed SDK channel
(`no SDK release for a build starting 11cd443`), so `fits` ran in the
scoped local pair (`BUILD_LOCAL=1`, `HORIZON_SDK_BASE` set) — the repin
trap, recorded again. The e2e legs ran through leased `--step e2e` runs
(the script names absolute local paths and launches `--offscreen`, so the
runner kept them on this box). Job `powder-na`.

| Check | Result |
|---|---|
| `cargo test --offline` (red) | exit 101: the powder API did not exist (`powder-red.log`) |
| `cargo fmt --check` + clippy + test (green) | exit 0, **80 passed** (`powder-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`powder-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (forwarded) | `naturesaura 0.2.20 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 131347 bytes, sha256 `79a21ae7ffc0347fbfd9fd737abd9dccb2920db86210413072d02fed40cccadd`, exit 0 |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (local pair) | **`11cd443  made for`**, exit 0 (`powder-check-fits.log`); forwarded attempt exit 2, no SDK release (`powder-check-fits-forwarded.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree |
| `data_shape.py` on tree and package | 13 recipe/loot files in the 26.3 dialect, exit 0 (`powder-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)` (`powder-launcher-build.log`) |
| E2e default | phases A-Y, `PASS:` + `EXIT:0` (`powder-e2e-default.log`, canonical `e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-powder` → `FAIL: the powdered sapling (selftest: must fail) is minecraft:oak_sapling, expected minecraft:oak_log` + `EXIT:1` |
| Control | `CONTROL=1` → unmodded game refuses `/naturesaura` and `naturesaura:aura_bloom`, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (standing, observed again this slice): forwarded
runs pulled stale remote copies over the canonical `sdk-*.log` files and
the canonical e2e logs held the previous slice's runs; both were restored
from the slice's own `powder-*` logs after the last leg and re-read
(`verify-sdk-package.py` reads 80 passed; canonical default/selftest/
control ends are `PASS`/`EXIT:0`, `FAIL`/`EXIT:1`, `PASS`/`EXIT:0`).

### Coverage moved by this slice

| Family | In 0.2.20 | Status | Proof |
|---|---|---|---|
| effect-powder item + `effect_powder_data` component | carried item; component registered and encoded as upstream's `{effect}` codec | **tested** | phase H (given and read back, fifteen items); phase Y held-stack parse (`effect_powder_data plant_boost`, count 30) |
| inhibitor carrier (general entity type, state, tick-synced per-level store) | declared 1x1 general type saving its rows; `EntityPartState` effect/amount; store upserted by uuid each tick | **tested** | phase Y: inhibition held through charged passes (store consulted by plant boost) |
| placement (whole-stack use-on, count as range) | server-side `use_on`, hit point + 1y, minted UUID, transaction extract | **tested** | phase Y: placed on the bloom, sapling under it inhibited |
| plant-boost inhibition | per-plant active check before bonemeal | **tested** | phase Y: west sapling stayed, spot kept exactly 600,000, east equal spot grew (586,000 after 4 passes); `SELFTEST=effect-powder` inverts it |
| cache-recharge inhibition | per-player active check before storing | **tested (shared query)** | same `PowderStore::active` unit tests; no in-game powder leg (phase Y proves the plant-boost call site) |
| retrieval by hitting the carrier | implemented (`attack_entity`: exact stack drop, discard, cancel; kind resolved through the entity) | **blocked(no-player-attack-targeting-for-general-entities)** | pin symbols above; phase Y swing no-op asserted in game |
| powder placer block, inhibitor renderer/particles/tint, creative-tab component stacks, per-effect display names | — | **not ported** | deviations above |
| animal effect — hatch branch | powder gate now satisfiable | **still unimplemented** (its own slice; spawn surfaces present) | this slice's system; breed branch additionally `blocked(no-set-in-love-handle)` |
| ore_spawn / nether_grass enablement | powders placeable for all five effects | **still unimplemented** | their own effects; ore spawn additionally `blocked(no-carried-naturesaura-ore)` |
| everything from slices 1-5 and the leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance, spread, breathless, explosion, anger, replenishing, cache-recharge and animal-audit slices | unchanged code paths (plus the two inhibition checks) | **tested (unchanged)** | phases A-X green in the same default run; 80 unit tests green |
| standing blocks | — | **blocked(no-public-fire-helper)** / **blocked(no-faithful-bush-target-set)** / **blocked(no-carried-\*)** / **blocked(no-living-heal-effect-read)** / **blocked(no-neutralmob-class-test)** / **blocked(no-carried-naturesaura:aura_trove)** / **blocked(no-set-in-love-handle)** / **blocked(no-player-attack-targeting-for-general-entities)** (new) | unchanged except the two named here |

### Delivery (0.2.20)

`ports/naturesaura/naturesaura.hmod`: **131,347 B**, SHA-256
`79a21ae7ffc0347fbfd9fd737abd9dccb2920db86210413072d02fed40cccadd`, 121
entries, no packed `Cargo.lock`. Changelog for the PR append: the
effect-powder system now lands — a powder stack (its effect in the
naturesaura:effect_powder_data component, its count as the range) placed
on a block leaves an inhibitor entity above it, kept in a per-level store
by its tick, and inhibits plant boost (and cache recharge) within its
range for as long as it stands; retrieving it by hitting the carrier is
blocked at this pin because no player attack path targets general
entities. Proven in game in phase Y (plant_boost x30 over a sapling on a
600,000 spot, radius-30 area 1,600,000: sapling stayed, spot kept exactly
600,000, while the equal sapling 100 blocks east grew and drained 14,000),
with a `SELFTEST=effect-powder` inversion. The slice also fixes upstream
crashing when an effect-less powder stack is placed (the port refuses the
placement).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

- **Family:** the **animal effect's hatch branch**
  (`AnimalEffect.update`'s egg hatching, `AnimalEffect.java:77-104`), from
  the animal slice's coverage row: its powder gate
  (`blocked(no-effect-powder-system)`) is now satisfiable by the landed
  0.2.20 system, and its spawn surfaces are present (`LevelRef::spawn_mob`
  + `MobRef::set_baby(true)` = age exactly -24,000; egg scan/age/shrink via
  `Host::item_entity`; 2,000 drained from the highest spot in radius 35).
  The breed branch stays `blocked(no-set-in-love-handle)`. Ore spawn
  additionally stays `blocked(no-carried-naturesaura-ore)`.
- **Why it fits:** `deep`-tier logic on owned infrastructure — the
  200-tick driver shape beside breathless/explosion, the powder store this
  slice landed (active check at the item's block position), and the
  drain helpers every effect uses. Re-read `AnimalEffect` and
  `powder-derivation.log` §2 (now landed as 0.2.20) before the brief.
- **In-game assertion:** an aged egg item entity (age past half its
  lifespan) inside the box of a rich spot (600,000 spot, radius-30 area
  reach) with an active animal powder covering its position hatches into
  a chicken at exactly age -24,000 (parsed baby age) with 2,000 drained
  from the highest spot in radius 35, the egg count dropping by one;
  without the powder (or 100 blocks east at spot 0) the egg stays.
  `SELFTEST=effect-animal` inverts the hatch assertion to `EXIT:1`;
  phases A-Y stay green in the same run.

## Slice — the animal effect's hatch branch (0.2.21, 2026-12-13)

**Version 0.2.21.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries the
hatch branch of `AnimalEffect` on the powder system 0.2.20 landed: an aged
egg under an active animal powder hatches into a baby chicken. It was not
published by this job (0.2.20 was just published on PR #2063); the
orchestrator appends it to the retained open PR for this id (publisher
resolves it).

### Gate first (evidence: `animalhatch-derivation.log`, `animalhatch-probe.log`, `animalhatch-probe2.log`)

`AnimalEffect.java` re-read in full at tag `41.10`
(`70b93d37037f3559312834f0f42e824431090b64`) before any code: `calcValues`
(:35-48, strictly positive spot, signed radius-30 area at least 1,500,000,
`chance = min(50, ceil(|area|/500000/count))`, `dist = clamp(|area|/150000,
5, 35)`, box `AABB(pos).inflate(dist)`); the 200-tick cadence and the
200-animal cap before both branches (:68-75); the hatch branch (:77-104,
powder gate at the item's block position :81-82, `EggItem` :85, age at
least half the item's lifespan :87, consume/shrink :90-95,
`setAge(-24000)` chicken at the item :97-100, exactly 2,000 drained from
the highest spot in radius 35 of the item :102-103). Per-part pin verdicts
at `11cd443`, fresh greps in the derivation log: every hatch part is
**present** — the powder gate on the landed 0.2.20 store
(`powder_active_at`, enabling polarity), the egg scan/age/shrink through
`Host::item_entity` + `ItemEntityRef::stack/age/set_stack` + `discard`,
`LevelRef::spawn_mob` + `MobRef::set_baby(true)` (the pin sets a chicken's
age to exactly `baby_start_age` = -24,000, `mobs/finalize.rs:1093-1099`),
the radius-35 highest-spot drain, and `entity_type_is_animal` for the
200 cap. No part is `blocked(<symbol>)` for the hatch branch. The breed
branch stays `blocked(no-set-in-love-handle)`, ore spawn stays
`blocked(no-carried-naturesaura-ore)`, and retrieval stays
`blocked(no-player-attack-targeting-for-general-entities)` — none
attempted, as ordered.

Two probes against the existing 0.2.20 game settled the harness before
phase Z was written: a summoned egg keeps the Age from its summon NBT
(`{Item:{id:"minecraft:egg",count:3},Age:3000}` reads back `3008s` — Age
is a short on item entities), while a plain egg summoned at the player's
own cell vanishes (the creative player picks it up instantly); and a
chicken summoned at `Age:-24000` reads `-23995` two ticks later — ageing
is +1/tick, so the exact spawn age is unreachable by any later readback,
and phase Z asserts the just-hatched band (below).

### Red, then green

Red (tests only, `animalhatch-red.log`, forwarded slot exit 101): `animal`,
`Animal`, `animal_due`, `hatch_ready` and the constants did not exist
(34 errors). Green: **83 passed** (80 before + the gate with its
600,000/1,600,000 tune (dist 10, chance 4), both area boundaries, the dist
and chance caps and count dilution, the strict-positive spot refusal, the
200-tick due gate and costs, and the egg-age rule against the 6,000
lifespan), `animalhatch-lint.log` (one forwarded lease: fmt, clippy, test;
first attempt exit 1 on fmt reflows and one clippy identity-op in the new
tests, fixed by hand, then exit 0).

### The change and its deviations

- `src/runtime.rs`: `animal`, `Animal`, `animal_due`, `hatch_ready`, and
  the constants (`ANIMAL_RADIUS = 30`, `ANIMAL_MIN_AREA = 1_500_000`,
  `ANIMAL_TICKS = 200`, `ANIMAL_MAX_DIST = 35`, `ANIMAL_HATCH_COST =
  2_000`, `ANIMAL_DRAIN_RADIUS = 35`, `ANIMAL_MAX_ANIMALS = 200`,
  `EGG_ITEM_LIFESPAN = 6_000`, `CHICKEN_BABY_AGE = -24_000`). The chance
  is computed exactly as upstream's `calcValues` derives it (integer
  ceil-division, the spread precedent) though only the blocked breed
  branch consumes it.
- `src/lib.rs`: `animal_hatch_at` after cache-recharge in
  `effects_second` (registration order, riding its own 200-tick due
  flag): the inflated-box scan, the 200-animal cap before any hatch, the
  per-item powder/egg/age checks in upstream's order, consume one egg
  (`discard` at count 1, `set_stack` shrink above), `spawn_mob` chicken +
  `set_baby(true)`, and exactly 2,000 drained from `highest_spot(item,
  35)` defaulting to the effect spot. Deviations, recorded: the
  `EggItem` class test matches the vanilla `minecraft:egg` id (no pin
  class handle; modded subclasses missed, anger/oak precedent); the
  lifespan is the constant 6,000 the pin despawns at (no lifespan
  handle); `spawn_mob` finalizes the chicken where upstream's
  `addFreshEntity` does not (animal derivation, vanilla-trivial for a
  chicken); the 200-tick gate rides the running-tick counter (period
  identical, phase arbitrary); the `animalEffect` config gate and the
  `isActiveHere` visualisation are not ported.
- Version bumped 0.2.20 to 0.2.21 in `horizon-mod.toml` and `Cargo.toml`,
  with the description gaining the hatch sentences. No content file
  changed (the powder item and component are 0.2.20's).

### In-game proof (phase Z, one run with A-Y)

A lone 600,000 spot at (2680, 200, 40) (radius-30 area 1,600,000, count 1,
dist 10), its control cell 100 blocks east at spot 0. The west egg is
summoned at Age 3000 with count 2, the east at Age 3000 with count 1.
Geometry keeps every other effect off the read: spread refuses the lone
spot (radius-25 deviation 600,000), balance finds no debt within radius
80, cache-recharge cannot store (the player holds no aura cache in this
phase), and plant boost never charges the bloom under the egg.

```
  summoned egg Age 3017 (>= 3000, half the 6000 lifespan the pin despawns at)
  data get entity item Item at 2680: {count: 2, id: "minecraft:egg"}
  data get entity item Item at 2680: {count: 2, id: "minecraft:egg"}   (after a powder-free 200-tick boundary)
  data get entity chicken Age: {"chat":["No entity was found"],"ok":true}
  no chicken without the powder (parsed)
  Aura spot at 2680, 200, 40: 600000
  held powder: effect_powder_data animal, count 30 (parsed)
  poll 1: chicken Age -23996
  ctl entities baby chickens near the player: 1
  Aura spot at 2680, 200, 40: 598000
  Nature's Aura at 2680, 200, 40 (radius 30): area=1598000 base=1000000 spots=598000 count=1
  data get entity item Item at 2680: {count: 1, id: "minecraft:egg"}
```

The chicken's first parsed Age is **-23996** at poll 1 (the selftest leg
read -23995): spawned at exactly -24,000 by the pin's `set_baby` and aged
4-5 ticks before the first readback could land, per the probe. Phase Z
asserts that just-hatched band [-24000, -23900] plus `baby:true` in
`ctl entities` — the breathless duration-band precedent, stated plainly
rather than claiming an exact -24,000 parse no readback can produce.
The egg fell exactly 2 -> 1, the spot exactly 600,000 -> 598,000 and the
radius-30 area 1,600,000 -> 1,598,000 (exactly 2,000, the highest spot in
radius 35 being the rich spot itself), the control egg kept its 1 at
spot 0, and the spot held 598,000 after the remaining egg was removed.
Fail-capable legs: `SELFTEST=effect-animal` inverts the hatched-age
assertion — `FAIL: the hatched chicken age (selftest: must fail) is
-23995, expected 0` + `EXIT:1` (`animalhatch-e2e-selftest-animal.log`);
`CONTROL=1` shows the unmodded game refusing `/naturesaura aura`
(`Unknown or incomplete command`) and `naturesaura:aura_bloom` (`Unknown
block type`), then phases A-Z pass modded in the same log + `EXIT:0`.
Phases A-Y stayed green in the same default run. No screenshot claimed:
the leg is `--offscreen` and asserts parsed readbacks (Age, counts,
spot, area, baby flag).

Harness defects measured and fixed without touching any asserted value:
the first default run failed phase Z's own stack parse (the JSON reply
escapes the egg id, so the quoted match never fired — the reply line is
in `animalhatch-e2e-default.log`'s first attempt, superseded by the
green rerun); the second run exhausted phase V's 80 polls (the inside
wolf's AI wander carried it out of the 25-block player reach — the same
binary set it at poll 13 in the first run), so phase V now re-centres the
inside wolf on its cell each poll cycle (setup only, the anger slice's
poll precedent extended). The remaining egg is killed after the hatch
reads so no second 200-boundary can land inside the stability read.

### Ladder (forwarded first per step; fits passed forwarded this slice)

Every cargo step ran forwarded with `BUILD_LOCAL` unset and passed —
including `fits` (`11cd443  made for` on the remote runner this time, so
the scoped local pair the powder slice needed was not used). The e2e legs
ran forwarded-first and stayed **local leased** (`--step e2e`; the script
names absolute local paths and launches `--offscreen`, so the runner kept
it on this box and said so; the probe's first forwarded attempt exited
127 on the relative script path, the animal slice's recorded trap). Job
`animalhatch-na`.

| Check | Result |
|---|---|
| `cargo test --offline` (red) | exit 101, 34 errors: the animal API did not exist (`animalhatch-red.log`) |
| `cargo fmt --check` + clippy + test (green) | exit 0, **83 passed** (`animalhatch-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`animalhatch-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (forwarded) | `naturesaura 0.2.21 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 134592 bytes, sha256 `fe3f5d9c75b24b4bd222ba413fe317bfa5274aa82d0f81f7783aa8366819cadc`, exit 0 |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (forwarded) | **`11cd443  made for`**, exit 0 (`animalhatch-check-fits-forwarded.log`) |
| `verify-sdk-package.py naturesaura` | **1/1**, including package matches the tree (`animalhatch-verify-package.log`) |
| `data_shape.py` on tree and package | 13 recipe/loot files in the 26.3 dialect, exit 0 (`animalhatch-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-67125803377e` (`animalhatch-launcher-build.log`) |
| E2e default | phases A-Z, `PASS:` + `EXIT:0` (`animalhatch-e2e-default.log`, canonical `e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-animal` -> `FAIL: the hatched chicken age (selftest: must fail) is -23995, expected 0` + `EXIT:1` |
| Control | `CONTROL=1` -> unmodded game refuses `/naturesaura` and `naturesaura:aura_bloom`, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (standing, observed again this slice): the
canonical `sdk-test.log` still held a stale 26-test run; the canonical
`sdk-test.log`/`sdk-clippy.log`/`sdk-fmt.log` were restored from the
sections of `animalhatch-lint.log` and `sdk-check-fits.log` from
`animalhatch-check-fits-forwarded.log` after the last forwarded run, and
`verify-sdk-package.py` re-read 83 passed from the restored log;
canonical e2e logs in `naturesaura-e2e/` were copied from the slice's
`animalhatch-e2e-*.log` after the last leg (both `--strict` gates below
read them directly).

### Coverage moved by this slice

| Family | In 0.2.21 | Status | Proof |
|---|---|---|---|
| animal effect — hatch branch (`AnimalEffect.update` egg branch) | positive-spot/radius-30 gate, 200-tick cadence, 200-animal cap, inflated-box item scan, powder-at-the-item enable, egg id + half-lifespan age gate, consume/shrink, baby chicken spawn, exactly 2,000 from the highest spot in radius 35, every dimension | **tested** | 3 unit tests; phase Z (Age 3017 parsed, count 2 unhatched through a powder-free boundary at spot 600,000, then held powder parsed, chicken -23996 at poll 1 with baby:true, egg 2 -> 1, spot 600,000 -> 598,000, area30 1,600,000 -> 1,598,000, control egg kept 1 at spot 0); `SELFTEST=effect-animal` inverts the age |
| animal effect — breed branch | — | **blocked(no-set-in-love-handle)** | unchanged from the animal audit; not attempted |
| ore-spawn effect | — | **blocked(no-carried-naturesaura-ore)** | unchanged; not attempted (its powder gate is now satisfiable, see Next slice) |
| retrieval by hitting the inhibitor | implemented in 0.2.20 | **blocked(no-player-attack-targeting-for-general-entities)** | unchanged; not retried |
| everything from slices 1-5 and the leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance, spread, breathless, explosion, anger, replenishing, cache-recharge and powder slices | unchanged code paths (plus the new hatch pass in registration order and the phase-V poll hardening) | **tested (unchanged)** | phases A-Y green in the same default run; 83 unit tests green |
| standing blocks | — | **blocked(no-public-fire-helper)** / **blocked(no-faithful-bush-target-set)** / **blocked(no-carried-\*)** / **blocked(no-living-heal-effect-read)** / **blocked(no-neutralmob-class-test)** / **blocked(no-carried-naturesaura:aura_trove)** | unchanged |

### Delivery (0.2.21)

`ports/naturesaura/naturesaura.hmod`: **134,592 B**, SHA-256
`fe3f5d9c75b24b4bd222ba413fe317bfa5274aa82d0f81f7783aa8366819cadc`, 121
entries, no packed `Cargo.lock`. Changelog for the PR append: every 200
ticks, at a positive drain spot whose radius-30 area reaches 1,500,000
aura (box reach clamped 5-35 blocks), an egg item entity past half its
6,000-tick lifespan under an active animal powder now hatches into a
baby chicken — spawned at exactly age -24,000 through the pin's baby
write — consuming one egg and draining exactly 2,000 aura from the
fullest spot in radius 35 of the egg, while the same egg without the
powder stays. The breed branch stays blocked on the missing love write.
Proven in game in phase Z (egg Age 3017 and count 2 through a
powder-free boundary at spot 600,000; under the powder a chicken at
parsed Age -23996 on the first poll with baby:true in ctl entities, egg
2 -> 1, spot 600,000 -> 598,000, control egg east keeping its 1), with a
`SELFTEST=effect-animal` inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

- **Family:** the **ore-spawn drain-spot effect** (`chunk/effect/
  OreSpawnEffect`), re-gated: slice 5 measured it
  `blocked(no-carried-naturesaura-ore)` when the port carried neither an
  ore block nor the `ore_spawn` powder — the powder landed in 0.2.20
  (its gate is satisfiable here), so the remaining question is the
  outcome: slice 5 read the outcome as a member of the
  `OVERWORLD_ORES`/`NETHER_ORES` block tags over a stone/netherrack base
  at a positive spot whose radius-30 area exceeds 2,000,000, every 40
  ticks. Re-read `OreSpawnEffect`, `WeightedOre` and the two tag
  definitions at tag `41.10` first and measure at `11cd443` whether the
  tag-member outcome is faithfully expressible (runtime tag read +
  deterministic pick, the landed precedents) or truly needs a carried
  ore id; absent a part it stays `blocked(<symbol>)` per part. The breed
  branch stays `blocked(no-set-in-love-handle)`; retrieval stays
  `blocked(no-player-attack-targeting-for-general-entities)`.
- **Why it fits:** `deep`-tier logic on owned infrastructure — the
  40-tick driver shape beside explosion, the powder store's enabling
  polarity this slice proved for animal, and the block-write helpers
  every effect uses; no new machine, renderer or API expected.
- **In-game assertion:** at a rich spot tuned so its radius-30 area
  exceeds 2,000,000 (parsed via `/naturesaura aura … 30`) with an active
  ore_spawn powder over a stone block in its box, tick past one 40-tick
  boundary and assert via `ctl block` that the stone became a parsed
  member of the artefact's ore tag set, while the same stone without
  the powder (and a stone 100 blocks east at spot 0) stays stone;
  `/naturesaura spot`/`aura` prove the threshold crossing.
  `SELFTEST=effect-ore` inverts the spawned-ore assertion to `EXIT:1`;
  phases A-Z stay green in the same run.

## Slice — the ore-spawn drain-spot effect, overworld branch (0.2.22, 2026-12-13)

**Version 0.2.22.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries the
overworld branch of `OreSpawnEffect` on the powder system 0.2.20 landed:
stone under an active ore_spawn powder at a rich spot becomes a weighted
`c:ores` tag member. It was not published by this job (0.2.21 was just
published on PR #2081); the orchestrator appends it to the retained open
PR for this id (publisher resolves it).

### Gate first (evidence: `orespawn-derivation.log`)

`OreSpawnEffect.java` (164 lines), `WeightedOre.java`,
`ModRecipes.java:45-96,113-115` and `DrainSpotEffects.java:17,25` re-read
in full at tag `41.10` (`70b93d37037f3559312834f0f42e824431090b64`) before
any code: `calcValues` strictly positive spot and signed radius-30 area
**exceeding** 2,000,000 (`<=` refuses, :49-54), `amount = min(20,
ceil(|aura|/300000/count))`, `dist = clamp(|aura|/150000, 5, 20)` (:55-58);
the 40-tick cadence (:80-81); the type choice — overworld stone +
`OVERWORLD_ORES`, otherwise netherrack + `NETHER_ORES` (:87-93,
`appliesHere` :154-157 restricting to overworld/nether); the powder gate
— active powders in the inflated box, empty list returns (:96-99), an
**enabling** polarity inverted against plant boost/cache recharge
(:68-69); gaussian scatter around each powder's eye scaled by its stack
count, exact required-block test (:100-112); then a weighted-random
`WeightedOre`, its block tag's first usable member in registry order
placed through a fake-player placement context (:114-141), draining
`(20000 - 2*weight) * 2` from the highest spot in radius 30 of the ore
(:143-145), exactly one placement per pass (:146).

The slice-5 verdict `blocked(no-carried-naturesaura-ore)` is **withdrawn
as a misread**: no naturesaura ore block is the outcome. `ModRecipes.ore`
builds `c:ores/<family>` NeoForge common tags (:113-115) and the effect
places a tag member — coal 5000, iron 3000, copper 2000, gold 500,
lapis 250, redstone 200, diamond 50, emerald 30 and the modded families
in between. The prepared 26.3 root ships **zero** `c:` block tags (all
300 exported are `minecraft:`), so the port carries the eight vanilla
families' tag files itself — the `CONVENTION_TAGS` precedent
(`c:nuggets/gold`), with the prepared root's `minecraft:<family>_ores`
members in vanilla order. The modded families stay memberless in a
vanilla-only game and the renormalized pick skips them, exactly as
upstream's re-pick loop skips empty tags (:116-124).

Per-part pin verdicts at `11cd443` (fresh greps, derivation log): the
gate, cadence, stone read, block write and drain are all present on
landed precedents; tag enumeration is **present**
(`host.tags().key(&Identifier)` + `Tags::blocks`, vanilla order — the
item enumeration is in-game-proven by fluxnetworks/pocketstorage);
membership is present (`host.block_in_tag`, already used for
leaves/nylium); the powder gate is present on the 0.2.20 store with the
enabling polarity verified. No part of the overworld minimum is
`blocked(<symbol>)`. The breed branch stays
`blocked(no-set-in-love-handle)` and retrieval stays
`blocked(no-player-attack-targeting-for-general-entities)` — neither
attempted, as ordered.

### Red, then green

Red (tests only, `orespawn-red.log`, forwarded slot exit 101):
`ore_spawn`, `OreSpawn`, `ore_spawn_due`, `ore_pick`, `ore_drain`,
`ore_targets`, `OVERWORLD_ORES` and the constants did not exist (40
errors). Green: **88 passed** (83 before + the strict area floor with
the e2e tune (amount 3, dist 14 at count 3), both caps, the 40-tick due
gate and drain formula, the weighted draw's boundaries and
renormalization, the registration weights, and the spot-first scatter
bounds), `orespawn-lint.log` (one forwarded lease: fmt, clippy, test;
first attempt exit 101 on a `&i32` in the pick's weight sum, fixed by
deref-patterning the iterator, then exit 0). The forwarded `cargo fmt`
step wrote only the remote copy, so the reflow was applied by a scoped
local fmt lease, as the ladder records.

### The change and its deviations

- `src/runtime.rs`: `ore_spawn`, `OreSpawn`, `ore_spawn_due`, `ore_drain`,
  `ore_pick`, `ore_roll`, `ore_targets`, `OVERWORLD_ORES` and the
  constants (`ORE_SPAWN_RADIUS = 30`, `ORE_SPAWN_MIN_AREA = 2_000_000`
  exclusive, `ORE_SPAWN_TICKS = 40`, `ORE_SPAWN_MAX_AMOUNT = 20`,
  `ORE_SPAWN_MAX_DIST = 20`, `ORE_SPAWN_DRAIN_RADIUS = 30`). The amount's
  float division becomes exact integer ceil-division (the spread
  precedent); at every admitted area the two agree.
- `src/lib.rs`: `ore_spawn_at` after animal in `effects_second`
  (registration order, riding its own 40-tick due flag, Overworld
  only): live spot and radius-30 sum/count re-read, the spot-covering
  powder gate first, the membered families resolved through
  `host.tags()` (tag key, member list, first non-air member in vanilla
  order), one deterministic weighted pick renormalized over the
  membered families, spot-first deterministic attempts with coverage
  and reach re-checked per target, exact `minecraft:stone` test,
  conversion through `host.block_state_id` + `set_block`, and exactly
  the family's drain from the highest spot in radius 30. Deviations,
  recorded: the scatter is deterministic and spot-first and the draw
  is an LCG roll (upstream's `level.random` gaussian/weighted draws
  have no observable order to reproduce; grass-die precedent); the
  placement state is the block's default (upstream's fake-player
  context chooses the same for ores); `SPAWN_EXCEPTIONS` stays empty
  (its only filler is the unported config surface,
  `ModConfig.java:205`); the `oreEffect` config gate and the
  `isActiveHere` visualisation are not ported; the nether branch is
  not ported in this slice (the brief's minimum).
- `tools/assemble_content.py`: the eight `c:ores/*` block tags carried
  through `CONVENTION_TAGS` (the comment there states the oracle and
  the member lists); re-running it plus `stamp_license.py` reproduced
  every other carried file (`orespawn-carry.log`). Version bumped
  0.2.21 to 0.2.22 in `horizon-mod.toml` and `Cargo.toml`, with the
  description gaining the ore-spawn sentences.

### In-game proof (phase AA, one run with A-Z)

The tune keeps every neighbour effect out of the read: main spot
600,000 (four blooms) with a 300,000 partner spot (two blooms) 28
blocks each side — radius-30 area exactly 2,200,000 at count 3
(amount 3, dist 14), radius-25 deviation 600,000 (spread refuses),
partner radius-30 areas 1,900,000 (their own passes refuse), balance
finding no debt within radius 80, cache-recharge holding no cache.

```
  Nature's Aura at 2880, 200, 40 (radius 30): area=2200000 base=1000000 spots=1200000 count=3
  Aura spot at 2980, 200, 40: 0
  block at 2880,200,40: minecraft:stone
  block at 2880,200,40: minecraft:stone   (after a powder-free 60-tick boundary)
  Aura spot at 2880, 200, 40: 600000
  held powder: effect_powder_data ore_spawn, count 30 (parsed)
  poll 1: block at the ore spot is minecraft:coal_ore
  block at 2980,200,40: minecraft:stone
  Aura spot at 2880, 200, 40: 580000
  Nature's Aura at 2880, 200, 40 (radius 30): area=2180000 base=1000000 spots=1180000 count=3
  spawned minecraft:coal_ore is the first member of coal.json (weight 5000, oracle: the carried tag files); drain 20000
```

The spawned id is parsed from `ctl block`; membership is asserted
against the carried `data/c/tags/block/ores/*.json` files in the
package tree (the harness oracle reads them and requires the spawned
block to be the **first** member of its family's file, upstream's
first-usable-holder rule), and that family's weight prices the exact
drain: spot 600,000 → 580,000 and area 2,200,000 → 2,180,000 for coal's
20,000. The spot held 580,000 through a further boundary (no stone
remains in the scatter). Fail-capable legs: `SELFTEST=effect-ore`
inverts the converted-block assertion —
`FAIL: the converted block (selftest: must fail) is minecraft:coal_ore,
expected minecraft:stone` + `EXIT:1` (`orespawn-e2e-selftest-ore.log`);
`CONTROL=1` shows the unmodded game refusing `/naturesaura aura`
(`Unknown or incomplete command`) and `naturesaura:aura_bloom`
(`Unknown block type`), then phases A-AA pass modded in the same log +
`EXIT:0`. Phases A-Z stayed green in the same default run. No
screenshot claimed: the leg is `--offscreen` and asserts parsed
readbacks (block id, spot, area, count).

Load flakes recorded honestly: under full machine load (five e2e
games, load ~10) the default leg needed three attempts (phase W's
recorded extra-pass race twice: area 101000 vs 100500) and the control
leg five (phase T's spread double-fill, phase Z's area read, phase V's
control wolf, phase W again) — the same binary set, no asserted value
changed between attempts, and the passing runs are the canonical logs.

### Ladder (forwarded first per step; fits passed forwarded)

Every cargo step ran forwarded with `BUILD_LOCAL` unset and passed —
including `fits` (`11cd443  made for` on the remote runner, so no
scoped local pair was needed). The forwarded e2e probe exited 127 on
the relative script path (the standing trap), after which the e2e
legs ran locally through leased `--step e2e` runs (the script names
absolute local paths and launches `--offscreen`). Job `orespawn-na`.

| Check | Result |
|---|---|
| `cargo test --offline` (red) | exit 101, 40 errors: the ore API did not exist (`orespawn-red.log`) |
| `cargo fmt --check` + clippy + test (green) | exit 0, **88 passed** (`orespawn-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`orespawn-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (forwarded) | `naturesaura 0.2.22 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 140656 bytes, sha256 `c113cfd82c9cfc75735ff3ef833f3a114a57aa8016afcd7c38f820a156253264`, exit 0 |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (forwarded) | **`11cd443  made for`**, exit 0 (`orespawn-check-fits-forwarded.log`) |
| `verify-sdk-package.py naturesaura` | 1/1, including package matches the tree (`orespawn-verify-package.log`) |
| `data_shape.py` on tree and package | 13 recipe/loot files, exit 0 (`orespawn-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-bd5193604fac` (`orespawn-launcher-build.log`) |
| E2e default | phases A-AA, `PASS:` + `EXIT:0` (`orespawn-e2e-default3.log`, canonical `e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-ore` -> `FAIL: the converted block (selftest: must fail) is minecraft:coal_ore, expected minecraft:stone` + `EXIT:1` |
| Control | `CONTROL=1` -> unmodded game refuses `/naturesaura aura` and `naturesaura:aura_bloom`, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (standing, observed again this slice): the
canonical `sdk-test.log` still held a stale 26-test run and was
restored from the sections of `orespawn-lint.log` (and
`sdk-check-fits.log` from `orespawn-check-fits-forwarded.log`) after
the last forwarded run; `verify-sdk-package.py` re-read 88 passed.
Canonical e2e logs in `naturesaura-e2e/` were copied from the slice's
`orespawn-e2e-*.log` after the last leg (both `--strict` gates green:
`naturesaura-e2e` 25/25, `naturesaura` 9/9).

### Coverage moved by this slice

| Family | In 0.2.22 | Status | Proof |
|---|---|---|---|
| ore-spawn effect — overworld branch (`OreSpawnEffect.update`, stone) | strict-positive/radius-30 gate, 40-tick cadence, amount/dist, enabling powder gate, exact stone test, weighted renormalized family pick over the merged `c:ores` tags, first-member placement, `(20000 - 2*weight) * 2` from the highest radius-30 spot | **tested** | 5 unit tests; phase AA (area 2,200,000 count 3 parsed, stone unconverted through a powder-free boundary at spot 600,000, then `minecraft:coal_ore` at poll 1 — first member of the carried `coal.json`, weight 5000 — spot 600,000 -> 580,000, area -> 2,180,000, control stone east kept `minecraft:stone` at spot 0); `SELFTEST=effect-ore` inverts the converted block |
| carried `c:ores/{coal,iron,gold,diamond,lapis,redstone,emerald,copper}` block tags | eight convention tag files with the prepared root's vanilla members in vanilla order, loaded from the package's `data/c/` namespace | **tested** | phase AA oracle reads the packed files; the conversion itself enumerates them through `Tags::blocks` in game |
| ore-spawn effect — nether branch (netherrack -> `NETHER_ORES`) | — | **not ported** | this slice's stated minimum is the overworld branch; the branch's shape is identical (its tags are not carried) — see Next slice |
| ore-spawn config gate / `isActiveHere` visualisation / `SPAWN_EXCEPTIONS` config | — | **not ported** | deviations above (every landed effect precedent) |
| animal effect — breed branch | — | **blocked(no-set-in-love-handle)** | unchanged; not attempted |
| retrieval by hitting the inhibitor | implemented in 0.2.20 | **blocked(no-player-attack-targeting-for-general-entities)** | unchanged; not retried |
| everything from slices 1-5 and the leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance, spread, breathless, explosion, anger, replenishing, cache-recharge, powder and animal-hatch slices | unchanged code paths (plus the new ore pass in registration order) | **tested (unchanged)** | phases A-Z green in the same default run; 88 unit tests green |
| standing blocks | — | **blocked(no-public-fire-helper)** / **blocked(no-faithful-bush-target-set)** / **blocked(no-carried-\*)** / **blocked(no-living-heal-effect-read)** / **blocked(no-neutralmob-class-test)** / **blocked(no-carried-naturesaura:aura_trove)** | unchanged; the withdrawn `blocked(no-carried-naturesaura-ore)` is gone with its misread |

### Delivery (0.2.22)

`ports/naturesaura/naturesaura.hmod`: **140,656 B**, SHA-256
`c113cfd82c9cfc75735ff3ef833f3a114a57aa8016afcd7c38f820a156253264`, 129
entries, no packed `Cargo.lock`. Changelog for the PR append: every 40
ticks, at a positive drain spot whose radius-30 area exceeds 2,000,000
aura, the ore-spawn effect now turns stone under an active ore_spawn
powder into a weighted first member of the `c:ores` block tags (coal
5000 likeliest down to emerald 30, renormalized over the families the
game has members for), draining `(20000 - 2*weight) * 2` aura from the
fullest spot in radius 30 of the ore; the slice carries the eight
vanilla `c:ores` convention tags the prepared 26.3 root does not ship.
Proven in game in phase AA (stone unconverted through a powder-free
boundary at the tuned 2,200,000 area; under the powder
`minecraft:coal_ore` parsed at poll 1, spot 600,000 -> 580,000 for
coal's exact 20,000 drain, control stone east staying stone), with a
`SELFTEST=effect-ore` inversion. The nether branch is not ported yet.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

- **Family:** the **ore-spawn effect's nether branch**
  (`OreSpawnEffect.update`'s else arm, `OreSpawnEffect.java:90-93`:
  netherrack base, `NETHER_ORES` families — quartz 8000,
  `ores/nether/coal` 5000, iron 3000, copper 2000, gold 500, lapis 250,
  redstone 200, diamond 50, emerald 30, netherite_scrap 30, plus the
  modded tail), from this slice's coverage row: the shape is identical
  to the landed overworld branch (same due flag, gate, pick and drain),
  so the work is the dimension arm in `ore_spawn_at`, the nether
  dimension test beside the overworld one, and carrying the nether
  `c:ores` tags vanilla defines (`ores/quartz` = nether_quartz_ore;
  `ores/nether/<family>` families whose vanilla members the prepared
  root lists under `minecraft:<family>_ores` plus nether_gold_ore —
  measure each member list from `block-tags.json` first). The breed
  branch stays `blocked(no-set-in-love-handle)`; retrieval stays
  `blocked(no-player-attack-targeting-for-general-entities)`.
- **Why it fits:** `deep`-tier logic on owned infrastructure — the
  40-tick driver shape this slice landed, the powder store's enabling
  polarity proven for animal and ore, and the tag enumeration now
  in-game-proven; no new machine, renderer or API expected.
- **In-game assertion:** in the Nether (the phase-K/ND harness shape)
  at a spot tuned so its radius-30 area exceeds 2,000,000 (parsed via
  `/naturesaura aura … 30` in the Nether) with an active ore_spawn
  powder over a netherrack block in its cell, tick past one 40-tick
  boundary and assert via `ctl block` (in the Nether) that the
  netherrack became the parsed first member of a carried nether
  `c:ores` tag (oracle: the carried tag files, weight from
  `ModRecipes.java`), the spot falling by exactly that family's drain;
  the same netherrack through a powder-free boundary and one 100
  blocks east at spot 0 stay `minecraft:netherrack`.
  `SELFTEST=effect-ore-nether` inverts the spawned-ore assertion to
  `EXIT:1`; phases A-AA stay green in the same run. Re-read
  `OreSpawnEffect.java:84-93` and the nether registrations in
  `ModRecipes.java:46-96` at tag `41.10` before the brief — do not
  guess the nether member lists or weights from this note.

## Slice — the ore-spawn drain-spot effect, nether branch (0.2.23, 2026-12-14)

**Version 0.2.23.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries the
nether branch of `OreSpawnEffect` on the overworld branch 0.2.22 landed:
netherrack under an active ore_spawn powder at a rich Nether spot becomes a
weighted nether `c:ores` tag member. It was not published by this job
(0.2.22 was just published on PR #2081); the orchestrator appends it to the
retained open PR for this id (publisher resolves it).

### Gate first (evidence: `orenether-derivation.log`)

`OreSpawnEffect.java` re-read at tag `41.10`
(`70b93d37037f3559312834f0f42e824431090b64`) before any code, with the
nether arm cited rather than inherited from the overworld slice:
`calcValues` (:48-60) is dimension-independent — strictly positive spot,
signed radius-30 area exceeding 2,000,000, `amount = min(20,
ceil(|aura|/300000/count))`, `dist = clamp(|aura|/150000, 5, 20)` — so the
area gate, the 40-tick cadence (:80-81) and the drain
`(20000 - 2*weight) * 2` from the highest radius-30 spot (:143-145) are
re-derived for the nether unchanged. Only the type arm switches (:87-93):
overworld-similar gives stone + `OVERWORLD_ORES`, otherwise netherrack +
`NETHER_ORES`; `appliesHere` (:154-157) admits only overworld/nether types,
so the else arm is exactly the nether. The enabling powder gate (:96-99)
is identical. `NETHER_ORES` membership source: `ModRecipes.java:46-95`
registers each family as `c:<name>` with its weight (`ore()` :113-115) —
quartz 8000, `nether/coal` 5000, `nether/iron` 3000, `nether/copper` 2000,
`nether/gold` 500, `nether/lapis` 250, `nether/redstone` 200,
`nether/diamond` 50, `nether/emerald` 30, `netherite_scrap` 30, plus the
modded tail (tin, lead, silver, nickel, platinum, firestone, cobalt,
ardite) — appended in that order.

Per-part pin verdicts at `11cd443` (fresh greps, derivation log): the
netherrack read and block write are present (the same `LevelRef::block` /
`set_block` calls the stone branch uses, and phase Q already writes blocks
in the Nether); tag enumeration is present (`host.tags().key` +
`Tags::blocks`, in-game-proven by phase AA) and membership is present
(`host.block_in_tag`); dimension selection is present (`in_nether` via
`host.level("minecraft:the_nether")`, already computed in
`effects_second`). No part is `blocked(<symbol>)`. Breed stays
`blocked(no-set-in-love-handle)` and retrieval stays
`blocked(no-player-attack-targeting-for-general-entities)` — neither
attempted, as ordered.

### Red, then green

Red (tests only, `orenether-red.log`, forwarded slot exit 101):
`NETHER_ORES` and `ore_branch` did not exist (9 errors). Green: **90 passed**
(88 before + the branch identity — netherrack and the nether table, stone
and the overworld table, with the shared 2,200,000/count-3 tune deriving
amount 3/dist 14 — and the 18-entry nether table's order and weights),
`orenether-lint.log` (one forwarded lease: fmt, clippy, test; first attempt
exit 1 on the import reflow rustfmt printed, hand-applied, then exit 0 —
the forwarded fmt write stays remote, standing precedent).

### The change and its deviations

- `src/runtime.rs`: `NETHER_ORES` (the 18 registrations above) and
  `ore_branch(nether)` returning the required base block
  (`minecraft:netherrack` / `minecraft:stone`) with its table.
- `src/lib.rs`: `ore_spawn_at` takes the dimension arm: the gate, cadence,
  powder check, weighted renormalized pick over the merged tags,
  first-member placement and drain are the landed overworld pass verbatim,
  parameterised by `ore_branch` (`effects_second` now admits the Nether
  level beside the Overworld). No deviation beyond the overworld slice's
  recorded ones (deterministic scatter/roll, default placement state,
  empty `SPAWN_EXCEPTIONS` without the config surface).
- `tools/assemble_content.py`: nine nether convention tags carried beside
  the eight overworld ones — `data/c/tags/block/ores/nether/{coal,iron,
  gold,diamond,lapis,redstone,emerald,copper}.json` (each the single
  nether-hosted vanilla member: the ore block the prepared root lists first
  under `minecraft:<family>_ores`, and `nether_gold_ore` for gold, which
  `minecraft:gold_ores` lists) and `data/c/tags/block/ores/quartz.json`
  (`nether_quartz_ore`, the tail of `minecraft:ores`). Re-running it plus
  `stamp_license.py` reproduced every other carried file byte-identically
  (`orenether-carry.log`: only those nine files differ). Version bumped
  0.2.22 to 0.2.23 in `horizon-mod.toml` and `Cargo.toml`, with the
  description gaining the nether sentences.

### In-game proof (phase AB, one run with A-AA)

The AA tune replayed in the Nether at (-1000, 120, 40): main spot 600,000
(four blooms) + 300,000 partners at ±28 — radius-30 area 2,200,000 count 3
(amount 3, dist 14), radius-25 deviation 600,000 (spread refuses), partner
areas 1,900,000 (their passes refuse), no debt within balance's radius 80
(phase Q's debt is 600 west).

```
  Nature's Aura at -1000, 120, 40 (radius 30): area=2200000 base=1000000 spots=1200000 count=3
  block at -1000,120,40: minecraft:netherrack            (before any boundary)
  block at -1000,120,40: minecraft:netherrack            (after a powder-free 60-tick boundary)
  Aura spot at -1000, 120, 40: 600000
  held powder: effect_powder_data ore_spawn, count 30 (parsed)
  poll 0: block at the ore-nether spot is minecraft:nether_quartz_ore
  block at -900,120,40: minecraft:netherrack             (spot-0 control)
  Aura spot at -1000, 120, 40: 592000
  Nature's Aura at -1000, 120, 40 (radius 30): area=2192000 base=1000000 spots=1192000 count=3
  spawned minecraft:nether_quartz_ore is the first member of quartz.json (weight 8000, oracle: the carried nether tag files); drain 8000
```

Oracle stated: the spawned id parsed from `ctl block` must be the first
(only) member of a carried nether tag file (the harness reads
`data/c/tags/block/ores/nether/*.json` plus `ores/quartz.json` and prices
its family's drain from `ModRecipes.java`'s table). Quartz (8000): spot
600,000 → 592,000 and area 2,200,000 → 2,192,000, stable through a further
boundary. Powder-free and spot-0 controls stayed `minecraft:netherrack`
(parsed). `SELFTEST=effect-ore-nether` →
`FAIL: the converted nether block (selftest: must fail) is
minecraft:nether_quartz_ore, expected minecraft:netherrack` + `EXIT:1`
(`orenether-e2e-selftest-ore-nether.log`). `CONTROL=1` → unmodded refusals
(`Unknown or incomplete command`, `Unknown block type
'naturesaura:aura_bloom'`), then A–AB pass modded, `EXIT:0`. No screenshot
claimed (`--offscreen`, parsed readbacks).

Harness defects measured and fixed without touching any asserted value
(kept logs): the first default attempt failed AB's placement click because
one wide air fill (40,677 blocks) exceeded the 32,768 fill limit and
refused silently, leaving natural netherrack between player and target
(`orenether-e2e-red1.log`); the next two converted the spot cell correctly
but drained twice, because scattered targets below/above the cleared
volume hit natural netherrack as a second conversion on the following
boundary (`orenether-e2e-red2.log` quartz +8,000 double drain;
`orenether-e2e-red3.log` iron +8,000) — the cleared volume now covers the
whole scatter box with dirt below the spot level (dirt floor, so the
player stands at spot height; an air pit dropped them out of reach,
`orenether-e2e-red4.log`). The passing run is attempt 5 on the identical
binary (`orenether-e2e-default.log`, canonical `e2e-launcher.log`), under
full machine load (five e2e slots).

### Ladder (forwarded first per step: `BUILD_LOCAL` unset)

Every cargo step ran forwarded and passed — including `check` and `fits`
(`11cd443  made for`, `orenether-check-fits-forwarded.log`), so no scoped
local pair was needed. The forwarded e2e probe (absolute port-dir route)
reached the remote script but exited 1 on the missing `GAME` env there
(`orenether-e2e-forwarded-probe.log`); the launcher build's forwarded probe
exited 127 on the relative script path (the standing trap), so both ran
scoped-local through leased runs (`--step build` / `--step e2e`, absolute
paths + `--offscreen`). Job `orenether-na`.

| Check | Result |
|---|---|
| `cargo test --offline` (red) | exit 101, 9 errors: the nether ore API did not exist (`orenether-red.log`) |
| `cargo fmt --check` + clippy + test (green) | exit 0, **90 passed** (`orenether-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`orenether-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (forwarded) | `naturesaura 0.2.23 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 143768 bytes, sha256 `c4830540fdfbbd04d987bdf27b798136f85a2f14f1a5b0a63fde0aa6f4f6cf7c`, exit 0 |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (forwarded) | **`11cd443  made for`**, exit 0 (`orenether-check-fits-forwarded.log`) |
| `verify-sdk-package.py naturesaura` | 1/1, including package matches the tree (`orenether-verify-package.log`) |
| `data_shape.py` on tree and package | 13 recipe/loot files, exit 0 (`orenether-data-shape.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-3b8f3b3aff26` (`orenether-launcher-build.log`) |
| E2e default | phases A-AB, `PASS:` + `EXIT:0` (`orenether-e2e-default.log`, canonical `e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-ore-nether` -> `FAIL: the converted nether block (selftest: must fail) is minecraft:nether_quartz_ore, expected minecraft:netherrack` + `EXIT:1` |
| Control | `CONTROL=1` -> unmodded game refuses `/naturesaura aura` and `naturesaura:aura_bloom`, then all phases pass modded in the same log, `EXIT:0` |

Evidence trap handled (standing, observed again this slice): forwarded
runs pulled stale remote copies over the canonical `sdk-test.log` (26-test
run) — restored from `orenether-lint.log` after the last forwarded cargo
run, `sdk-check-fits.log` from `orenether-check-fits-forwarded.log`, and
`verify-sdk-package.py` re-read 90 passed. Canonical e2e logs in
`naturesaura-e2e/` were copied from the slice's `orenether-e2e-*.log`
after the last leg (both `--strict` gates green: `naturesaura-e2e` 26/26,
`naturesaura` 9/9).

### Coverage moved by this slice

| Family | In 0.2.23 | Status | Proof |
|---|---|---|---|
| ore-spawn effect — nether branch (`OreSpawnEffect.update` else arm, netherrack) | strict-positive/radius-30 gate, 40-tick cadence, amount/dist, enabling powder gate, exact netherrack test, weighted renormalized family pick over the merged nether `c:ores` tags, first-member placement, `(20000 - 2*weight) * 2` from the highest radius-30 spot | **tested** | 2 unit tests; phase AB (area 2,200,000 count 3 parsed in the Nether, netherrack unconverted through a powder-free boundary at spot 600,000, then `minecraft:nether_quartz_ore` at poll 0 — first member of the carried `quartz.json`, weight 8000 — spot 600,000 -> 592,000, area -> 2,192,000, control netherrack east kept at spot 0); `SELFTEST=effect-ore-nether` inverts the converted block |
| carried nether `c:ores` block tags | nine convention tag files (`ores/nether/{coal,iron,gold,diamond,lapis,redstone,emerald,copper}` + `ores/quartz`) with the prepared root's nether-hosted vanilla members | **tested** | phase AB oracle reads the packed files; the conversion itself enumerates them through `Tags::blocks` in game |
| ore-spawn effect — overworld branch | the 0.2.22 pass, now sharing `ore_branch` | **tested (unchanged)** | phase AA green in the same run (`minecraft:iron_ore` this run, weight 3000, drain 28,000) |
| animal effect — breed branch | — | **blocked(no-set-in-love-handle)** | unchanged; not attempted |
| retrieval by hitting the inhibitor | implemented in 0.2.20 | **blocked(no-player-attack-targeting-for-general-entities)** | unchanged; not retried |
| everything from slices 1-5 and the leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance, spread, breathless, explosion, anger, replenishing, cache-recharge, powder, animal-hatch and ore-spawn slices | unchanged code paths (plus the ore pass's nether arm) | **tested (unchanged)** | phases A-AA green in the same default run; 90 unit tests green |
| standing blocks | — | **blocked(no-public-fire-helper)** / **blocked(no-faithful-bush-target-set)** / **blocked(no-carried-\*)** / **blocked(no-living-heal-effect-read)** / **blocked(no-neutralmob-class-test)** / **blocked(no-carried-naturesaura:aura_trove)** | unchanged |

### Delivery (0.2.23)

`ports/naturesaura/naturesaura.hmod`: **143,768 B**, SHA-256
`c4830540fdfbbd04d987bdf27b798136f85a2f14f1a5b0a63fde0aa6f4f6cf7c`, 138
entries, no packed `Cargo.lock`. Changelog for the PR append: every 40
ticks, at a positive drain spot whose radius-30 area exceeds 2,000,000
aura, the ore-spawn effect now also turns netherrack under an active
ore_spawn powder in the Nether into a weighted first member of the nether
c:ores block tags (quartz 8000 likeliest down to the modded tail,
renormalized over the families the game has members for), draining
`(20000 - 2*weight) * 2` aura from the fullest spot in radius 30 of the
ore; the slice carries the nine nether `c:ores` convention tags the
prepared 26.3 root does not ship. Proven in game in phase AB (netherrack
unconverted through a powder-free boundary at the tuned 2,200,000 area;
under the powder `minecraft:nether_quartz_ore` parsed at poll 0, spot
600,000 -> 592,000 for quartz's exact 8,000 drain, control netherrack east
staying netherrack), with a `SELFTEST=effect-ore-nether` inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

- **Family:** the **grass-death nether-grass branch**
  (`GrassDieEffect.update`'s `naturesaura:nether_grass` ->
  `minecraft:netherrack` arm), from slice 5's coverage row
  `blocked(no-carried-naturesaura:nether_grass)`: unlike ore spawn's old
  misread block, this outcome block genuinely does not exist in the port —
  no `nether_grass` blockstate/model/declaration is carried (the jar's
  `nether_grass` files are the carry source). The branch itself is one
  id-based row in `grass_die_replacement` beside the grass and leaves
  branches the landed slices proved; the gate to re-measure is the carry
  (blockstate, models, texture, declaration on a template whose states
  bind the jar's variant, loot table) plus whether the branch's dimension
  behaviour stays id-based as upstream's block test is. The breed branch
  stays `blocked(no-set-in-love-handle)`; retrieval stays
  `blocked(no-player-attack-targeting-for-general-entities)`.
- **Why it fits:** `deep`-tier logic on owned infrastructure — the
  negative-spot/radius-50 threshold, the 20-tick driver and the
  deterministic target set are landed; the slice is one carried block plus
  one replacement row, no new machine, renderer or API expected.
- **In-game assertion:** in the Nether (the phase-Q/AB harness shape) at a
  drained spot (spot -2,500,000, radius-50 area -1,500,000 parsed via
  `/naturesaura spot`/`aura`), a `naturesaura:nether_grass` block in the
  spot's cell becomes `minecraft:netherrack` within one effect second
  (polled first change, phase-Q precedent) while the same block 100 blocks
  east at spot 0 stays `naturesaura:nether_grass`; the carried block/item
  read back in phases H/I. `SELFTEST=effect-nethergrass` inverts the
  drained outcome to `EXIT:1`; phases A-AB stay green in the same run.
  Re-read `GrassDieEffect.java`'s branch order and `BlockNetherGrass` at
  tag `41.10` before the brief — do not guess the carried block's
  properties from this note.

## Slice — the grass-death nether-grass branch (0.2.24, 2026-12-14)

**Version 0.2.24.** Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. This slice carries the
last arm of `GrassDieEffect.update`: the mod's own `naturesaura:nether_grass`
becomes `minecraft:netherrack` at a drained spot, with the block carried from
the jar. It was not published by this job (0.2.23 was just published, PR
#2107); the orchestrator appends it to the retained open PR for this id
(publisher resolves it).

### Gate first (evidence: `nethergrass-derivation.log`)

`GrassDieEffect.java` re-read at tag `41.10`
(`70b93d37037f3559312834f0f42e824431090b64`) before any code: `calcValues`
is the landed slice-3 shape (negative spot, negative radius-50 area,
`amount > 1`, dist clamp); `update`'s branch order is Leaves →
GrassBlock → BushBlock → `block == ModBlocks.NETHER_GRASS →
Blocks.NETHERRACK.defaultBlockState()`. `BlockNetherGrass` extends
`BlockImpl` (plain `Block`, so neither a `LeavesBlock` nor a `GrassBlock`
nor a `BushBlock` upstream — the id arm is reached on its own test), with
`Properties.ofFullCopy(Blocks.NETHERRACK).randomTicks()`, implementing
`ICustomBlockState` (single variant, `cube_bottom_top`: netherrack
bottom, own side/top), `BonemealableBlock` and `IPickaxeBreakable`. Its
jar files: blockstate, block/item models, side + top textures, a loot
table (silk touch → itself, else `minecraft:netherrack`), the pickaxe tag
and the `minecraft:dirt` tag (its only value). Its tree-ritual powder
recipe is not carried (the tree ritual itself is unported).

Per-part pin verdicts at `11cd443` (fresh greps, derivation log): block
registration **present** (content declaration on the single-state
`minecraft:netherrack` template, whose prepared-root facts are hardness
0.4 / resistance 0.4 / requires-tool — the `ofFullCopy` numbers); the
replacement read/write **present** (`LevelRef::block`,
`Host::block_in_tag`, `host.block_state_id`, `level.set_block` — the
landed `grass_die_at` calls); dimension gating **present**
(`grass_die_at` already runs overworld-or-nether, `appliesHere`'s pair).
No part is `blocked(<symbol>)`. Breed stays
`blocked(no-set-in-love-handle)` and retrieval stays
`blocked(no-player-attack-targeting-for-general-entities)` — neither
attempted, as ordered.

One interaction the gate measured before writing the harness: grass-die
is registered first and nether-decay twelfth, and both sides of this port
are spot-first deterministic. At the spot cell itself the same effect
second therefore chains `nether_grass → netherrack → soul_soil` (nether
decay's target #1 is the spot, and it runs after grass-die in the same
pass) before any poll can read the intermediate — upstream's gaussian
scatter makes that same-cell chain a random rarity there. Phase AC
therefore polls two cells: the off-spot grass-die target (#2 of the
deterministic scatter, not a nether-decay target), which reads the
artefact's exact outcome `minecraft:netherrack` and stands there, and
the spot cell, whose chain to terminal soul sand is the
conversion-started evidence (nether decay alone never converts
`nether_grass`: its replacement rule answers `None` for that id).

### Red, then green

Red (tests only, `nethergrass-red.log`, forwarded slot exit 101):
`grass_die_turns_nether_grass_into_netherrack` failed — `None` against
`Some("minecraft:netherrack")` — with the other 90 green. Green: **91
passed** (90 before + the nether-grass arm against all three tag answers:
the id arm upstream is class-exact, so it answers `Some(true)` and `None`
alike, never decaying into leaves), `nethergrass-lint.log` (one forwarded
lease: fmt, clippy, test; exit 0).

### The change and its deviations

- `src/runtime.rs`: one id row in `grass_die_replacement`, answered
  **before** the leaves-tag test (upstream's `instanceof LeavesBlock` is
  false for `BlockImpl`, so a datapack putting nether grass in
  `minecraft:leaves` must not decay it — unit-pinned). No glue change:
  `grass_die_at` already resolves whatever id the rule returns.
- `tools/assemble_content.py`: `nether_grass` carried from the kept jar
  (9 new files: blockstate, item definition, block/item models, both
  textures, declaration, loot table, `minecraft:dirt` tag; the pickaxe
  tag and creative tab gain it — `nethergrass-carry.log`: only those
  files differ, every other carried file byte-identical). The loot
  upgrade now walks entry-level `conditions` too (the jar's alternatives
  child carries its silk-touch match there, where the old pool-only walk
  left the 1.21.1 array form — a dead table in 26.3), and
  `tools/data_shape.py` checks nested conditions the same way (it fails
  the raw jar form with `EXIT:1`, passes the carry). Declaration on the
  `minecraft:netherrack` template, hardness/resistance 0.4, netherrack
  sounds, requires-tool (the `ofFullCopy` copy).
- Deviations, recorded: the block's random tick (a covered nether grass
  decays to netherrack — no face-sturdy read or random-tick hook in this
  slice, the decayed-leaves precedent), its bonemeal spread, and the
  separate `NetherGrassEffect` growth effect are **not ported**; the
  grass-die bush branch stays `blocked(no-faithful-bush-target-set)`.
- E2e phase AC; phases H/I extended to sixteen items and eleven blocks
  (nether grass placed/read back in H; plain pickaxe → `minecraft:netherrack`,
  silk touch → itself in I). Version bumped 0.2.23 to 0.2.24 in
  `horizon-mod.toml` and `Cargo.toml` (verified unused), with the
  description gaining the nether-grass sentence.

### In-game proof (phase AC, one run with A-AB)

Lone drained spot −2,500,000 at (−1800, 120, 40) in the Nether — 800
blocks west of phase AB, 1,400 west of phase Q, so no balance, spread or
explosion radius interacts. The drain command's own reply line parses
the tune (`drained 2500000, -2500000 left; area=-1500000`, in the log);
a pre-pass spot read was tried and raced the 20-tick pass (attempt 2,
below), so the spot/area proof is phase Q's shape: after one pass the
spot reads −700,000 (= −2,500,000 + spread's 1,800,000 fill) and the
radius-50 line reads `area=-1500000 ... spots=-2500000 count=7`
(recipients conserved inside radius 50).

```
  Aura spot at -1800, 120, 40: 0
  poll 0: off-spot block naturesaura:nether_grass, spot cell naturesaura:nether_grass, control naturesaura:nether_grass
  poll 1: off-spot block minecraft:netherrack, spot cell minecraft:soul_soil, control naturesaura:nether_grass
  Aura spot at -1800, 120, 40: -700000
  Nature's Aura at -1800, 120, 40 (radius 50): area=-1500000 base=1000000 spots=-2500000 count=7
  Aura spot at -1700, 120, 40: 0
  spot 0 (control), drained spot -2500000 -> -700000 after one spread fill, area -1500000: the drained nether grass became netherrack within one effect second (off-spot cell parsed minecraft:netherrack and stable; spot cell chained to terminal soul sand under nether decay), while the undrained nether grass 100 blocks east stayed naturesaura:nether_grass
```

Poll 1 is the first change (passes every 20 ticks, polls every 5): the
off-spot cell read `minecraft:netherrack` exactly and stood there
through a further 45 ticks (it is no nether-decay target); the spot
cell read `minecraft:soul_soil` in the same second and reached terminal
soul sand, stable. The control 100 blocks east stayed
`naturesaura:nether_grass` at spot 0. Phases A-AB stayed green in the
same run — AB spawned `minecraft:coal_ore` this run (weight 5000, drain
20,000; the 0.2.23 run drew quartz — the phase oracle asserts the
first-member + exact-drain rule for whichever family the draw picks).
SELFTEST/CONTROL rows are in the ladder below. No screenshot claimed:
the leg is `--offscreen` and asserts parsed readbacks.

Harness attempts kept, values never changed: attempt 1 died in phase W
on its recorded extra-pass race (area 101000 vs 100500) before AC;
attempt 2 (identical binary) reached AC and failed my added pre-pass
spot expect (−700,000 read, −2,500,000 expected — the chat reply lagged
one full pass, `nethergrass-e2e-default2.log`), which the Q-pattern fix
above removes; attempt 3 is the passing run
(`nethergrass-e2e-default3.log`, canonical `e2e-launcher.log`). The
control leg's first attempt crossed the same post-pass spot window
(−196,000 against −700,000) under full load after converting
correctly at poll 1; the unchanged re-run is the canonical control log.

### Ladder (forwarded first per step: `BUILD_LOCAL` unset)

Cargo steps all forwarded and passed first try — including `check` and
`fits` (`11cd443  made for`, `nethergrass-check-fits-forwarded.log`), so
no scoped local pair was needed there. The forwarded launcher build
exited 10 on the remote runner (it lacks ALSA/libudev development files,
`nethergrass-launcher-forwarded.log`), and the forwarded e2e probe
exited 1 on the missing `GAME` env there (`nethergrass-e2e-forwarded-probe.log`
— the orenether precedent), so both ran scoped-local through leased runs
(`--step build` / `--step e2e`, absolute paths + `--offscreen`). Job
`nethergrass-na`. Slot status was checked first: no orphan naturesaura
lease existed (adopted: none).

| Check | Result |
|---|---|
| `cargo test --offline` (red) | exit 101, 1 failed: the nether-grass arm did not exist (`nethergrass-red.log`) |
| `cargo fmt --check` + clippy + test (green) | exit 0, **91 passed** (`nethergrass-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2 in one lease) | `cmp`-identical, exit 0 (`nethergrass-build.log`) |
| `cargo horizon-mod check naturesaura.hmod` (forwarded) | `naturesaura 0.2.24 (native-mod, format native-1/11cd4438f.../e59da90..., for 26.3)`, 147890 bytes, sha256 `60a56e5a25ccc5d14377e07587fc3bd755507d2bf7692c8005f5affb048965b3`, exit 0 |
| `cargo horizon-mod fits naturesaura.hmod --build 11cd443` (forwarded) | **`11cd443  made for`**, exit 0 (`nethergrass-check-fits-forwarded.log`) |
| `verify-sdk-package.py naturesaura` | 1/1, including package matches the tree (`nethergrass-verify-package.log`) |
| `data_shape.py` on tree and package | 14 recipe/loot files, exit 0 (`nethergrass-data-shape.log`, `nethergrass-data-shape-pkg.log`) |
| Game build | `Compiling naturesaura (1 of 1)`, tag `native-11cd443-acb51114fe9b` (`nethergrass-launcher-build.log`) |
| E2e default | phases A-AC, `PASS:` + `EXIT:0` (`nethergrass-e2e-default3.log`, canonical `e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-nethergrass` -> `FAIL: the drained nether grass (selftest: must fail) is minecraft:netherrack, expected naturesaura:nether_grass` + `EXIT:1` (`nethergrass-e2e-selftest-nethergrass.log`) |
| Control | `CONTROL=1` -> unmodded game refuses `/naturesaura aura` (`Unknown or incomplete command`) and `naturesaura:aura_bloom` (`Unknown block type`), then phases A-AC pass modded in the same log, `PASS:` + `EXIT:0` (`nethergrass-e2e-control2.log`; attempt 1 crossed AC's post-pass spot window under load, −196,000 read against −700,000 expected, and was re-run unchanged) |

Evidence trap handled (standing, observed again this slice): forwarded
runs pulled a stale 26-test copy over the canonical `sdk-test.log` —
restored from the sections of `nethergrass-lint.log` after the last
forwarded cargo run (`sdk-check-fits.log` from
`nethergrass-check-fits-forwarded.log`), and `verify-sdk-package.py`
re-read 91 passed. Canonical e2e logs in `naturesaura-e2e/` were copied
from the slice's `nethergrass-e2e-*.log` after the last leg.

### Coverage moved by this slice

| Family | In 0.2.24 | Status | Proof |
|---|---|---|---|
| grass-die nether-grass branch (`GrassDieEffect.update`'s `block == NETHER_GRASS` arm) | id row in `grass_die_replacement` before the leaves-tag test, threshold/driver/targets shared with the landed grass/leaves branches | **tested** | 1 unit test (all three tag answers); phase AC (off-spot cell `naturesaura:nether_grass → minecraft:netherrack` at poll 1 within one effect second at spot −2,500,000 / area −1,500,000, stable; spot cell chained to terminal soul sand under nether decay; control 100 east stayed `naturesaura:nether_grass` at spot 0); `SELFTEST=effect-nethergrass` inverts the off-spot assertion to `EXIT:1` |
| carried `nether_grass` block, item, loot table, dirt + pickaxe tags | blockstate/models/textures (side + top), `minecraft:netherrack`-template declaration (0.4/0.4, netherrack sounds, requires-tool), alternatives loot (silk → itself, else netherrack) upgraded at entry level, creative tab | **tested** | phases H (give/place/read back, sixteen items / eleven blocks), I (plain pickaxe drops `minecraft:netherrack`, silk touch drops itself), AC (placed blocks convert) |
| entry-level loot `conditions` upgrade (`upgrade_loot` walk, `data_shape.py` nested check) | recursive singular-condition conversion over the whole table | **tested (fix)** | raw jar form fails `data_shape.py` with `EXIT:1` (kept in the slice log); the carry passes tree + package |
| nether grass random tick (covered → netherrack), bonemeal spread, `NetherGrassEffect` growth effect | — | **not ported** | deviations above; the growth effect is the Next slice |
| grass-die bush branch | — | **blocked(no-faithful-bush-target-set)** | unchanged |
| animal effect — breed branch | — | **blocked(no-set-in-love-handle)** | unchanged; not attempted |
| retrieval by hitting the inhibitor | implemented in 0.2.20 | **blocked(no-player-attack-targeting-for-general-entities)** | unchanged; not retried |
| everything from slices 1-5 and the leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance, spread, breathless, explosion, anger, replenishing, cache-recharge, powder, animal-hatch and ore-spawn (both branches) slices | unchanged code paths (plus the one replacement row) | **tested (unchanged)** | phases A-AB green in the same default run; 91 unit tests green |
| standing blocks | — | **blocked(no-public-fire-helper)** / **blocked(no-living-heal-effect-read)** / **blocked(no-neutralmob-class-test)** / **blocked(no-carried-naturesaura:aura_trove)** | unchanged; `blocked(no-carried-naturesaura:nether_grass)` is gone with this slice |

### Delivery (0.2.24)

`ports/naturesaura/naturesaura.hmod`: **147,890 B**, SHA-256
`60a56e5a25ccc5d14377e07587fc3bd755507d2bf7692c8005f5affb048965b3`, 147
entries, no packed `Cargo.lock`. Changelog for the PR append: the
grass-death effect now also turns the mod's own nether grass into
netherrack at a drained spot, carrying the `nether_grass` block (on the
netherrack template: hardness and resistance 0.4, netherrack sounds,
pickaxe tag and dirt tag) with its silk-touch loot table (anything else
drops netherrack); the carry's loot upgrade now also converts
entry-level conditions, which the nether-grass table needed to load in
26.3 at all. Proven in game in phase AC (off-spot nether grass parsed
`minecraft:netherrack` at poll 1 within one effect second at spot
−2,500,000, radius-50 area −1,500,000, and stable; the spot cell
chained through netherrack to terminal soul sand under nether decay;
control nether grass 100 blocks east at spot 0 untouched), with a
`SELFTEST=effect-nethergrass` inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice: the nether-grass growth effect (0.2.25)

**Version 0.2.25**. Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** /
mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. The campaign pin moved
to `7ec3f5b` mid-slice; the move ruling keeps in-flight `11cd443` slices
finishing as briefed, so this slice (and its launcher env, via the
script's own `HORIZON_SDK_PIN_SHORT=11cd443` override) stays at
`11cd443`. Job `nethergrow-na`. Slot status first: no orphan naturesaura
lease existed (adopted: none).

**Adoption (provider-outage respawn).** The predecessor's gate log,
implementation, red/green unit logs, package build, check/fits logs and
launcher build were on disk and were adopted after re-verification, not
redone: sources `src/runtime.rs`/`src/lib.rs` 05:31, package 05:34,
launcher build log 06:40 exit 0 (`native-11cd443-9b73852a1a6c`, game
binary 06:39:55 — after every source), so the adopted launcher game
carries the final bytes. This respawn's own work: the in-game legs
(default, selftest, control), three harness sequencing fixes recorded
under Attempts, the canonical `sdk-test.log`/`sdk-clippy.log` restore
below, this section, and the slice report. No source or package byte
changed after the predecessor's build.

### Gate first — verdict GREEN on every part (`nethergrow-derivation.log`)

Upstream at tag `41.10`, `NetherGrassEffect.java`: strictly positive spot
(:31-32); radius-30 area refused below 1,500,000 (:33-36, allow on
equal); `amount = min(20, ceil(|aura| / 100000 / spotCount))` refused at
`<= 1` (:37-39); `dist = clamp(|aura| / 100000, 5, 35)` (:40); due every
40 ticks (:62-63); per attempt a gaussian target and a `y -5..5` column
scan within `dist` (:66-73); inhibited by an active `nether_grass`
powder at the goal cell (:74-75); skipped when the cell above is
face-sturdy down (:76-78); converts a `c:netherracks` tag block to
`naturesaura:nether_grass` (:80-82); drains exactly 500 from the highest
spot in radius 25 (:84-85); Nether only (:97-99). Registered 11th in
`DrainSpotEffects.java:18`.

The critical gate — the pin face-sturdy-down read — is **present**:
`LevelRef::block_face_sturdy(host, pos, BlockFace::Down, SupportType::Full)
-> Option<bool>` (`ports/_shared/sdk/11cd443/crates/horizon-mod-vocab/generated/mod_api_generated_host.rs:1989`;
handle in `surface.json`). `Some(true)` above the goal skips (covered),
`Some(false)` proceeds, `None` is inert. The other parts: the
`c:netherracks` merged-tag membership read (tag file carried by this
port, since the prepared 26.3 root ships no `c:` tags — one added file
in `nethergrow-carry.log`, every other carried file byte-identical);
spot/area/drain machinery (`area_spots` radius 30, `highest_spot`
radius 25, `drain_at`) from the landed ore-spawn/plant-boost slices;
the landed powder store with inhibiting polarity here (per goal cell,
no spot-level gate); dimension by level identity. No part is
`blocked(<symbol>)`.

### Red, then green

Red (`nethergrow-red.log`, forwarded, exit 101): the four new tests
failed to compile — `nether_grass_grow`, `nether_grass_grow_due`,
`nether_grass_grow_attempts`, `nether_grass_grow_converts`,
`nether_grass_grow_targets` do not exist (38 errors). Green:
**95 passed** (91 + 4: rich-positive threshold incl. allow-on-equal and
the count-16 refusal; 40-tick due with inclusive attempts 9/8;
converts only tag-true plus sturdy-false, every `None` inert; targets
start at the spot and stay in `dist`), with fmt and clippy in the same
forwarded lease (`nethergrow-lint.log`, exit 0).

### The change and its deviations

- `src/runtime.rs`: `NetherGrassGrow` + `nether_grass_grow`,
  `nether_grass_grow_due`, `nether_grass_grow_attempts`,
  `nether_grass_grow_converts`, `nether_grass_grow_targets`
  (`NETHER_GRASS_GROW_*` constants, `NETHER_RACKS_TAG`).
- `src/lib.rs`: `nether_grass_grow_at` wired into `effects_second`
  between ore spawn (10th) and nether decay (12th), Nether-only on the
  40-tick due shape: powder skip per goal, sturdy read at the cell
  above, tag read, convert with `NEIGHBORS | CLIENTS`, drain exactly
  500 from the highest spot in radius 25, one conversion per column.
- Deviations, recorded: the scatter is the port's deterministic
  spot-first shape at the minimum attempt count (upstream's full
  gaussian can miss the driving spot); an unknown sturdy or tag
  answer is inert, never a conversion; the `PLANT_BOOST` particles
  packet is not fired (the moss/flower/oak precedent); the
  `netherGrassEffect` config gate is not ported (no config surface in
  this port, as every landed effect slice).
- Harness phase AD in `tools/e2e.sh` (this respawn's fixes below);
  phase AB's target is now covered until its powder click (see
  Attempts). No asserted value changed in either fix.

### Attempts (kept, values never changed)

- Attempt 0 (`nethergrow-e2e-attempt0-harness.log`, `EXIT:127`): the
  adopter invoked the harness by a campaign-relative path; the guard
  resolved it under the campaign root. Harness error only; rerun with
  the absolute port path the prior legs used.
- Attempt 1 (`nethergrow-e2e-attempt1.log`, `EXIT:1`): phase AB failed —
  `the ore-nether target block before any boundary is
  naturesaura:nether_grass, expected minecraft:netherrack`. Root cause:
  AB's open-topped target sat at a rich Nether spot through its
  before/powder-free reads, and the new growth pass (upstream-faithful)
  converted it at the first 40-tick boundary. Fix: AB's target is
  covered with stone above until after the ore powder click (ore spawn
  has no sturdy rule and runs 10th, before growth 11th, so the covered
  target still converts under powder — proven in the passing run:
  quartz, drain 8,000, spot 600,000 to 592,000).
- Attempt 2 (`nethergrow-e2e-attempt2-pinrefused.log`, `EXIT:1`): the
  launcher env refused the `11cd443` game after the pin moved to
  `7ec3f5b`; no leg ran. Rerun with `HORIZON_SDK_PIN_SHORT=11cd443`,
  reproducing the predecessor's exported paths byte for byte.
- Attempt 3 (`nethergrow-e2e-attempt3.log`, `EXIT:1`): phase AD leg (a)
  failed its before-read the same way — the open target was placed at
  tick ~34039 and the tick-34040 boundary converted it before the read
  at tick 34074. Fix: AD legs (a) and (c) keep the cell covered until
  armed (uncovered after the before-reads, and after the powder click
  in leg c), the same isolation AB now uses.
- Attempt 4 (`nethergrow-e2e-attempt4.log`, `EXIT:1`): the animal-egg
  phase failed under full slot load (`No entity was found`, egg stack
  `unfound` against 2) after passing in attempts 1 and 3 with identical
  code and harness. Rerun unchanged: passed. Load flake, recorded.

### In-game proof (phase AD, phases A-AC green in the same run)

Lone 600,000 spot at (−2600, 120, 40) in the Nether, radius-30 area
1,600,000 parsed, count 1 (`amount` 16, attempts 9, `dist` 16); the
scatter volume is cleared to dirt/air so the spot cell is the only
netherrack in reach. Verbatim from the passing default run
(`nethergrow-e2e-default.log`, canonical `e2e-launcher.log`):

```
  Aura spot at -2600, 120, 40: 600000
  Nature's Aura at -2600, 120, 40 (radius 30): area=1600000 base=1000000 spots=600000 count=1
  Aura spot at -2500, 120, 40: 0
  block at -2500,120,40: minecraft:netherrack
  block at -2600,120,40: minecraft:netherrack
  block at -2600,120,40: minecraft:netherrack
  block at -2600,120,40: minecraft:netherrack
  block at -2600,120,40: naturesaura:nether_grass
  poll 2: block at the growth spot is naturesaura:nether_grass
  Aura spot at -2600, 120, 40: 599500
  Nature's Aura at -2600, 120, 40 (radius 30): area=1599500 base=1000000 spots=599500 count=1
  block at -2600,120,40: minecraft:netherrack
  Aura spot at -2600, 120, 40: 599500
  held powder: effect_powder_data nether_grass, count 30 (parsed)
  block at -2600,120,40: minecraft:netherrack
  Aura spot at -2600, 120, 40: 599500
  block at -2500,120,40: minecraft:netherrack
  Aura spot at -2500, 120, 40: 0
  grown naturesaura:nether_grass (open-topped, within one 40-tick boundary), main spot 600000 -> 599500 (exactly 500 drained; radius-30 area 1600000 -> 1599500), covered cell stayed minecraft:netherrack under stone, powdered cell stayed minecraft:netherrack under the active powder, control 100 east stayed minecraft:netherrack at spot 0: the nether-grass growth effect converts only open-topped uninhibited netherracks
```

The third block line is the covered before-read, the next two the
polls after uncovering (poll 2 conversion, within one 40-tick
boundary), spot 600,000 to 599,500 (exactly 500, area likewise). The
covered leg then stayed `minecraft:netherrack` through a full boundary
with no drain, and the powdered leg (held `nether_grass` powder parsed,
count 30) stayed likewise; the spot-0 control 100 east never converted.
No screenshot claimed: legs assert parsed `ctl block`/`spot`/`aura`
readbacks.

### Ladder (forwarded first per step: `BUILD_LOCAL` unset)

Queue state when scoped-local legs were chosen: local slots saturated
(5/5 running, waiting lists of 3–10). The e2e step is local by design
(absolute paths, `--offscreen`) and its forwarded failure this slice is
logged (`nethergrow-e2e-forwarded-probe.log`, exit 1, missing `GAME` on
the remote runner — the nethergrass-slice precedent). The launcher
forwarded first exited 10 (remote lacks ALSA/libudev development files,
`nethergrow-launcher-forwarded.log`); the scoped-local leased builds
below are the adopted predecessor runs, re-verified from their logs
against the final source timestamps, not duplicated. `fits` forwarded
first exited 2 (`no SDK release for a build starting 11cd443`,
`nethergrow-check-fits-forwarded.log`), so check+fits ran scoped-local
leased (`nethergrow-check-fits-local.log`, exit 0, `11cd443  made
for`).

| Check | Result |
|---|---|
| `cargo test` (red) | exit 101, 38 errors: the growth rule did not exist (`nethergrow-red.log`) |
| fmt + clippy + test (green, forwarded) | exit 0, **95 passed** (`nethergrow-lint.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2, forwarded) | `CMP_IDENTICAL`, exit 0 (`nethergrow-build.log`) |
| `cargo horizon-mod check` + `fits` | forwarded check ok, forwarded fits exit 2 (no SDK release); scoped-local leased pair exit 0, `11cd443  made for` (`nethergrow-check-fits-forwarded.log`, `nethergrow-check-fits-local.log`) |
| `verify-sdk-package.py naturesaura` | 1/1, package matches the tree (fresh adopter re-run, `nethergrow-verify-package.log`) |
| `data_shape.py` on tree and package | 14 recipe/loot files, exit 0 both (fresh adopter re-run, `nethergrow-data-shape.log`, `nethergrow-data-shape-pkg.log`) |
| Game build | forwarded exit 10 (ALSA/libudev); scoped-local leased exit 0, `Compiling naturesaura (1 of 1)`, tag `native-11cd443-9b73852a1a6c` (`nethergrow-launcher-forwarded.log`, `nethergrow-launcher-build.log`) |
| E2e default | phases A-AD, `PASS:` + `EXIT:0` (`nethergrow-e2e-default.log`, canonical `e2e-launcher.log`) |
| Can fail | `SELFTEST=effect-nethergrass-grow` → `FAIL: the grown block (selftest: must fail) is naturesaura:nether_grass, expected minecraft:netherrack` + `EXIT:1` (`nethergrow-e2e-selftest-nethergrass-grow.log`, canonical `e2e-selftest-effect-nethergrass-grow.log`) |
| Control | `CONTROL=1` → unmodded game refuses `/naturesaura aura` (`Unknown or incomplete command`) and `naturesaura:aura_bloom` (`Unknown block type`), then phases A-AD pass modded, `PASS:` + `EXIT:0` (`nethergrow-e2e-control.log`, canonical `e2e-launcher-control.log`) |

Evidence trap handled (standing, observed again): a forwarded sync
pulled the stale November `sdk-test.log`/`sdk-clippy.log` (26 tests)
over the canonical copies; both were restored from the test and clippy
sections of `nethergrow-lint.log` (the same restoration recorded for
0.2.24), after which `verify-sdk-package.py` re-read 95 passed.
Canonical e2e logs in `naturesaura-e2e/` were copied from this slice's
`nethergrow-e2e-*.log` after the last leg.

### Coverage moved by this slice

| Family | In 0.2.25 | Status | Proof |
|---|---|---|---|
| nether-grass growth effect (`NetherGrassEffect`, registered 11th) | positive spot + radius-30 area gate, 40-tick cadence, deterministic spot-first targets with the `y -5..5` column scan, netherracks-tag conversion to `naturesaura:nether_grass`, exactly-500 drain from the highest radius-25 spot, Nether only | **tested** | 4 unit tests; phase AD (600,000 spot / 1,600,000 area parsed; open-topped netherrack → `naturesaura:nether_grass` at poll 2 within one boundary, spot 599,500; `SELFTEST=effect-nethergrass-grow` inverts it to `EXIT:1`) |
| face-sturdy-down skip (cell above) | `LevelRef::block_face_sturdy(Down, Full)` per goal; covered and unknown answers never convert | **tested** | phase AD leg (b): stone above stayed `minecraft:netherrack` through a full boundary, spot unchanged at 599,500 |
| `nether_grass` powder inhibition | per-goal `powder_active_at` skip (inhibiting polarity, no spot-level gate) | **tested** | phase AD leg (c): held powder parsed count 30; cell stayed `minecraft:netherrack` through a full boundary, spot unchanged |
| carried `c:netherracks` tag | `data/c/tags/block/netherracks.json` = `minecraft:netherrack` (one added carry file) | **tested** | conversion read through the merged tag in phase AD; carry diff in `nethergrow-carry.log` |
| spot-0 control | no conversion at spot 0 | **tested** | phase AD control 100 east stayed `minecraft:netherrack` at spot 0 through all legs |
| `PLANT_BOOST` particles packet, `netherGrassEffect` config gate | — | **not ported** | deviations above (particle precedent; no config surface in this port) |
| nether grass random tick (covered → netherrack), bonemeal spread | — | **not ported** | the 0.2.24 deviations; the random-tick branch is the Next slice, now gateable on the proven sturdy read |
| grass-die bush branch | — | **blocked(no-faithful-bush-target-set)** | unchanged |
| animal effect — breed branch | — | **blocked(no-set-in-love-handle)** | unchanged; not attempted |
| retrieval by hitting the inhibitor | implemented in 0.2.20 | **blocked(no-player-attack-targeting-for-general-entities)** | unchanged; not retried |
| everything from slices 1–5 and the leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance, spread, breathless, explosion, anger, replenishing, cache-recharge, powder, animal-hatch, ore-spawn (both branches) and grass-die nether-grass slices | unchanged code paths; phase AB harness target now covered until its powder click (asserted values unchanged) | **tested (unchanged)** | phases A-AC green in the same default run (AB spawned `minecraft:nether_quartz_ore`, drain 8,000); 95 unit tests green |

### Delivery (0.2.25)

`ports/naturesaura/naturesaura.hmod`: **150,787 B**, SHA-256
`3932a6b97d447489a697aa796f0539753bd567892cf3c24fd69d95a4e04a97d9`,
148 entries, no packed `Cargo.lock`. Changelog for the PR append: the
nether-grass growth drain-spot effect converts netherracks-tag blocks
to nether grass at a rich positive Nether spot (radius-30 area at
least 1,500,000, every 40 ticks) when the cell above is not
face-sturdy downward, draining exactly 500 from the highest spot
within radius 25; an active nether_grass powder inhibits it and a
covered cell stays netherrack. Proven in game in phase AD (600,000
spot, radius-30 area 1,600,000 parsed; the open-topped netherrack read
naturesaura:nether_grass at poll 2 within one 40-tick boundary with
the spot at 599,500; covered, powdered and spot-0 control cells stayed
minecraft:netherrack), with a SELFTEST=effect-nethergrass-grow
inversion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice: recut at 7ec3f5b, then the nether-grass random-tick decay (0.2.26)

**Version 0.2.26**. Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** /
mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher proof legs on
the pin-built `HORIZON_LAUNCHER_OVERRIDE` (the released launcher refuses
the SDK calls asset; forwarded launcher attempts logged fresh in this
slice). Job `ndecay-na`. Slot status first on resume: no orphan
naturesaura lease or shell (adopted: the stopped slice's logs and
package, re-verified below; the SIGTERM'd CONTROL leg re-run).

### Recut first (0.2.25 @11cd443 -> @7ec3f5b, recorded)

The delivered 0.2.25 package (150,787 B, sha256 `3932a6b9...`) was backed
up to `evidence/naturesaura/ndecay-0.2.25-at-11cd443-backup.hmod`;
`repin-port.sh` flipped only the `[native] horizon` line and restaged
`.horizon/sdk` (`ndecay-repin-apply.log`). `src/runtime.rs` was
byte-identical before and after (sha256 `b4c33728...`): the recut needed
no runtime adaptation, and the harness's one pin-folder line moved from
`horizon-11cd443` to `horizon-7ec3f5b` (`ndecay-recut.log`). Recut bytes:
150,816 B, sha256 `80a2877c...`, built twice cmp-identical forwarded
(`ndecay-recut-build.log`); 95 passed forwarded with fmt/clippy
(`ndecay-recut-lint.log`); check/fits forwarded green with the full pin
(`ndecay-recut-check-fits-forwarded2.log`: `7ec3f5b made for`; attempt 1
kept, a wrong target path). Launcher: forwarded exit 127 (relative path)
then exit 7 (remote nightly absent), scoped-local override exit 0 after
one shared-cache tag race with a concurrent oritech build (attempt logs
kept). In game on the recut bytes: default A-AD `PASS` + `EXIT:0`
(`ndecay-recut-e2e-default.log`), `SELFTEST=effect-nethergrass-grow`
`FAIL` + `EXIT:1` (`ndecay-recut-e2e-selftest.log`), CONTROL `PASS` +
`EXIT:0` after resume (`ndecay-recut-e2e-control.log`; the pre-pause
attempt was SIGTERM'd with no verdict).

Recut harness attempts (values never changed; logs
`ndecay-recut-e2e-attempt1.log` .. `attempt6.log`): attempt 1 failed Q's
control read (air) — at this pin the control chunk 100 blocks away reads
unloaded from the spot, so Q/AC/AA/T/V control reads now happen standing
at the control cell (AD's shape), and T/V summons happen in the loaded
control chunk; attempt 3 failed U's baseline control read, whose JSON is
`{"block":"minecraft:air","loaded":false}` at this pin where the old pin
answered no name and the guarded expect skipped — the baseline is now
asserted while standing at the control patch; attempts 4-5 failed spot
reads that landed after two exact spread fills (-196,000, phase Q's
arithmetic) inside the chat round-trip under load — those setup windows
now accept the enumerated one-fill and two-fill outcomes. Attempt 6
reached AA and failed its remote control read, fixed the same way;
attempt 7 is the passing default. The stopped slice's SELFTEST log also
keeps a wrapper `127` after its slot release (a concurrent
`build-slot.sh` edit); the in-log `FAIL` + `EXIT:1` verdict is intact.

### Gate first — decay EXPRESSIBLE (`ndecay-gate.log`)

Upstream `BlockNetherGrass` at tag `41.10`: `.randomTicks()` on the
netherrack copy; `randomTick` decays to netherrack exactly when the cell
above is face-sturdy down (`isFaceSturdy(level, up, Direction.DOWN)`).
At `7ec3f5b`: `hook:random_tick` / `BlockPart::random_tick` (surface.json
45544 / 60683) fires only for blocks that tick randomly, and the content
flag `BlockProperties.random_ticks` (surface.json:118582, JSON
`"random_ticks": true`) makes states tick whatever the template does —
load-bearing here because the netherrack template does not tick. The
sturdy read is the slice-25-proven `LevelRef::block_face_sturdy`
(surface.json:95715). One honest gap in the direct shape: a Part's
`LevelWriteHost` exposes no sturdy query and the sturdy handle needs the
game host, so the Part queues candidates and `server_tick` drains them
with the exact sturdy read (the morered/createaddition precedent;
recorded deviation below). Bonemeal gates separately **present**
(`is_valid_bonemeal_target` / `is_bonemeal_success` / `perform_bonemeal`)
but is **not ported** in this slice (scope and proof are the random
tick; it is the Next slice). No part is `blocked(<symbol>)`; breed and
retrieval blocks stand unchanged.

### Red, then green

Red (`ndecay-red.log`, forwarded exit 101): the two new tests failed to
compile — `nether_grass_decay_decays` and `NETHER_GRASS_DECAY_TARGET` do
not exist, against the 95-test baseline. Green: **97 passed** (95 + 2:
covered-only decay across sturdy true/false over the mod's grass and
four other blocks, unknown-`None` inertness, exact target id), fmt and
clippy in the same forwarded lease (`ndecay-lint3.log`; attempts 1-2 kept:
fmt diffs applied by hand from the forwarded diff, clippy
type-complexity factored into a `DecayQueue` alias). The local fmt lease
was terminated (143) and not re-issued local; formatting was fixed from
the forwarded diff and re-checked forwarded.

### The change and its deviations

- `src/runtime.rs`: `NETHER_GRASS_DECAY_TARGET` + `nether_grass_decay_decays`
  (own grass id and `Some(true)` only; `None` and `Some(false)` inert).
- `src/lib.rs`: `NetherGrassPart` on the nether-grass block (key stored at
  registration); its `random_tick` queues `(dimension id, pos)` and answers
  `Flow::Cancel`; `drain_nether_grass_decay` runs at every running
  `server_tick` start, re-reads the cell (must still be the mod's grass),
  reads the cell above `block_face_sturdy(Down, Full)`, and converts only
  on the runtime rule's yes.
- `tools/assemble_content.py` + regenerated carry: the `nether_grass`
  declaration gains `"random_ticks": true` — the one differing carry file
  (`ndecay-carry.log`); every other carried file byte-identical.
- Deviations, recorded: the sturdy read and write land at the next
  server-tick start after the engine's random pick (at most one tick),
  because the Part cannot run the sturdy query (gate log); an unknown
  sturdy answer never decays; a queued candidate whose chunk unloaded is
  dropped; bonemeal spread is not ported (surface present, next slice).
- Harness phase AE; the AD leg-(b) placement order swap below.

### Attempts (final legs; recut attempts above)

- Final SELFTEST attempt 1 (`ndecay-e2e-selftest-decay-attempt1.log`,
  `EXIT:1`): AD leg (b) failed its before-read — the cell read
  `naturesaura:nether_grass`. Root cause: leg (b) set the netherrack
  before the stone above it, so the cell sat momentarily open-topped and
  one 40-tick growth boundary converted it back inside the chat
  round-trip. Fix: stone first, then netherrack (asserted values
  unchanged). Attempt 2 is the passing selftest below; the final CONTROL
  leg ran the fixed harness green.

### In-game proof (phase AE, phases A-AD green in the same run)

Loaded Nether chunk at (-3400, 120, 40), both cells spot 0 (asserted
before the raise). `random_tick_speed` set 0 for placement and
before-reads, then 1000 with the value read back from the game
(`Game rule random_tick_speed is currently set to 1000`), restored to 3
after. Verbatim essentials from the passing default run
(`ndecay-e2e-default.log`, canonical `e2e-launcher.log`):

```
  gamerule random_tick_speed set to 1000 (read back: Game rule random_tick_speed is currently set to 1000)
  poll 1: covered block is minecraft:netherrack (window: 60 polls x 5 ticks = 300 ticks at random_tick_speed 1000)
  covered nether grass under stone -> minecraft:netherrack within 1 polls of the 300-tick
  window at random_tick_speed 1000 (both cells spot 0 before the raise; the open twin
  stayed naturesaura:nether_grass): BlockNetherGrass.randomTick decays only the covered cell
```

The covered cell (stone above) read `minecraft:netherrack` at poll 1;
the open twin 100 east stayed `naturesaura:nether_grass` through the
window and a further 40 ticks at speed 1000 beside it. No screenshot
claimed: `--offscreen` legs assert parsed `ctl block` readbacks.
SELFTEST (`ndecay-e2e-selftest-decay.log`): `FAIL: the covered block
(selftest: must fail) is minecraft:netherrack, expected
naturesaura:nether_grass` + `EXIT:1`, at the same poll-1 read. CONTROL
(`ndecay-e2e-control.log`): unmodded game refuses `/naturesaura aura`
and `naturesaura:aura_bloom`, then A-AE pass modded in the same log,
`PASS` + `EXIT:0`. There is no configreload leg in this harness (none
exists to run); phases A-AE are the same-run proof.

### Ladder (forwarded first per exact step: `BUILD_LOCAL` unset)

Queue state for scoped-local choices: local slots saturated when the
launcher/e2e legs were chosen (5/5 running, 19 waiting at the launcher
choice); compile steps all forwarded. The forwarded launcher attempt
exited 7 fresh this slice (`ndecay-launcher-forwarded.log`), licensing
the scoped-local override build (`ndecay-launcher-build.log`, tag
`native-7ec3f5b-ababc3a9c3ad`, `Compiling naturesaura (1 of 1)`); e2e
legs are local by design (`--offscreen`, absolute paths; forwarded probe
`ndecay-recut-e2e-forwarded-probe.log` kept).

| Check | Result |
|---|---|
| `cargo test` (red) | exit 101 forwarded: decay rule missing (`ndecay-red.log`) |
| fmt + clippy + test (green, forwarded) | exit 0, **97 passed** (`ndecay-lint3.log`) |
| generators + `data_shape.py` tree and package | carry diff is only the nether_grass declaration (`ndecay-carry.log`); 14 files, exit 0 both (`ndecay-data-shape.log`, `ndecay-data-shape-pkg.log`) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2, forwarded) | `CMP_IDENTICAL`, exit 0 (`ndecay-build.log`) |
| `cargo horizon-mod check` + `fits` (full pin, forwarded) | exit 0 both, `7ec3f5b made for` (`ndecay-check-fits-forwarded.log`) |
| `verify-sdk-package.py` | 1/1, package matches the tree, reads the restored 97-test log |
| Game build | forwarded exit 7; scoped-local override exit 0, tag above |
| E2e default | phases A-AE, `PASS:` + `EXIT:0` (`ndecay-e2e-default.log`) |
| Can fail | `SELFTEST=block-nethergrass-decay` -> `FAIL` + `EXIT:1` (`ndecay-e2e-selftest-decay.log`) |
| Control | `CONTROL=1` -> unmodded refusals, then A-AE pass, `PASS:` + `EXIT:0` (`ndecay-e2e-control.log`) |

Evidence trap handled (standing, observed again): forwarded syncs pull
stale November `sdk-test.log`/`sdk-clippy.log` copies over the canonical
ones; both were restored from the sections of `ndecay-lint3.log` after
the last forwarded cargo run, after which the verifier re-read 97
passed. Canonical e2e logs in `naturesaura-e2e/` were copied from this
slice's `ndecay-e2e-*.log` after the last leg, and the same set sits in
`evidence/naturesaura/repin-7ec3f5b/` for `check-slice.py`.

### Coverage moved by this slice

| Family | In 0.2.26 | Status | Proof |
|---|---|---|---|
| nether-grass random-tick decay (`BlockNetherGrass.randomTick`) | Part queue + server-tick sturdy drain; `random_ticks` declaration flag | **tested** | 2 unit tests; phase AE (covered -> `minecraft:netherrack` at poll 1 of the 300-tick window at speed 1000, gamerule read back; `SELFTEST=block-nethergrass-decay` inverts it to `EXIT:1`) |
| covered definition (cell above face-sturdy down, `SupportType::Full`) | `LevelRef::block_face_sturdy(Down, Full)` at drain; unknown inert | **tested** | phase AE open twin (air above) stayed `naturesaura:nether_grass`; runtime `None` case unit-pinned |
| `random_ticks` content flag on the netherrack template | `"random_ticks": true` in the declaration + generator | **tested** | the engine picked the covered cell at all (poll 1 conversion under raised speed, nothing at speed 0 during placement reads) |
| bonemeal spread (`BlockNetherGrass` bonemeal) | — | **not ported** | surface gates present separately (`ndecay-gate.log`); the Next slice |
| 0.2.24 deviation gap line ("no face-sturdy read or random-tick hook in this slice") | closed by this slice for the decay branch | **tested (gap closed)** | gate + phase AE above; the decayed-leaves random tick remains a separate unported branch |
| recut at `7ec3f5b` (0.2.25 behaviour) | pin flip only, runtime byte-identical | **tested (unchanged)** | recut default/selftest/control green on recut bytes (logs above) |
| grass-die bush branch | — | **blocked(no-faithful-bush-target-set)** | unchanged |
| animal effect — breed branch | — | **blocked(no-set-in-love-handle)** | unchanged; not attempted |
| retrieval by hitting the inhibitor | implemented in 0.2.20 | **blocked(no-player-attack-targeting-for-general-entities)** | unchanged; not retried |
| everything from slices 1-5 and the leaf-tag, moss, flower, oak, plant-boost, nether-decay, balance, spread, breathless, explosion, anger, replenishing, cache-recharge, powder, animal-hatch, ore-spawn (both branches), grass-die nether-grass and nether-grass growth slices | unchanged code paths | **tested (unchanged)** | phases A-AD green in the same final default run; 97 unit tests green |

### Delivery (0.2.26)

`ports/naturesaura/naturesaura.hmod`: **152,862 B**, SHA-256
`36d0407095b124174da170ed2e9fd630e2dc6c483737e8c2d869ef443e0a7702`,
148 entries, no packed `Cargo.lock`. Changelog for the PR append:
re-cut at the 7ec3f5b pin (runtime unchanged), and the nether-grass
block's random tick is now ported — a covered nether grass (a
face-sturdy block directly above it) decays to netherrack, carried by
the declaration's random_ticks flag and resolved through the exact
face-sturdy read at the next server tick. Proven in game in phase AE
(covered cell parsed minecraft:netherrack at poll 1 of a 300-tick
window at random_tick_speed 1000 in a loaded Nether chunk, both cells
at spot 0; the open twin stayed naturesaura:nether_grass), with a
SELFTEST=block-nethergrass-decay inversion. Bonemeal spread is not
ported (its surface gates present; next slice).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice: the nether-grass bonemeal spread (0.2.27)

**Version 0.2.27**. Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** /
mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Launcher legs on the
released 0.2.110 primary (forwarded attempt logged exit 7 fresh;
scoped-local released build exit 0 — no pin-built override needed this
slice). Job `nbonemeal-na`. Slot status first: no orphan naturesaura
lease existed (adopted: none); the 0.2.26 package was re-measured
(152,862 B, sha256 `36d04070...`) before any edit.

### Gate first — bonemeal EXPRESSIBLE (`nbonemeal-gate.log`)

`BlockNetherGrass` at tag `41.10`, line-cited there: validity is
above-is-air (:40-42, so the covered twin refuses and keeps the meal),
success is always true (:45-47), and `performBonemeal` (:50-84) is the
128-attempt walk (attempt `i` walks `i / 16` steps, draws in Java order)
placing grass blocks only into air cells over the dirt tag, never
converting a nether-grass block itself, with the 1/10 vanilla-grass
sub-bonemeal on an existing grass cell. Attempt 0 is deterministic: it
places directly above the bonemealed cell. Pin parts: the three
`BlockPart` bonemeal methods (surface.json:60381/60277/60578; event
fields dimension/pos/state/success), `LevelRef::bone_meal` for the
sub-call, `LevelRef::collision_boxes` for the exact full-cube walk stop,
and `LevelRef::random`/`set_random` for the walk's draws. Consumption
(pin `growth.rs:39-84`, `using_item.rs:86-107`): valid+successful uses
consume one meal in survival and none in creative; refusals keep it.
No part is `blocked(<symbol>)`.

### Red, then green

Red (`nbonemeal-red.log`, forwarded exit 101): the four new pure rules
did not exist against the 97-test baseline (AE decay pins intact).
Green: **101 passed** (97 + 4: air-only validity incl. the covered
refusal edges, placement only in air over the dirt tag with unknown
inert, walk continuation, exact-cube collision), fmt and clippy in the
same forwarded lease (`nbonemeal-lint4.log`; attempts 1-3 kept: fmt
diffs applied by hand from the forwarded diff, a clippy map_or
simplification, and one test borrow fix).

### The change and its deviations

- `src/runtime.rs`: `nether_grass_is_air`, `nether_grass_bonemeal_valid`,
  `nether_grass_spread_places`, `nether_grass_walk_continues`,
  `nether_grass_collision_is_full`, `NETHER_GRASS_BONEMEAL_ATTEMPTS`,
  `DIRT_TAG`.
- `src/lib.rs`: the three methods on the existing `NetherGrassPart`
  (valid both sides from the block read, an unknown above refusing;
  success always true; perform queues), and `drain_nether_grass_bonemeal`
  at every running server-tick start executing the upstream walk:
  draws from a level-random copy stored back afterwards, placements by
  `set_block` with the dirt-tag and exact-collision reads, the grass
  sub-bonemeal through `LevelRef::bone_meal`.
- Deviations, recorded: the walk runs at the next server-tick start
  after the use (the queue shape the decay slice proved), at most one
  tick late, with its draws taken then from the level stream; unknown
  tag/collision answers are inert (no placement, walk stops).
- No content change: the block, its dirt-tag membership and its models
  were carried since 0.2.24; `data_shape` re-run green on tree and
  package. Harness phase AF; two pre-existing-phase harness fixes from
  this slice's attempts below (values unchanged).

### Attempts (kept, values never changed)

- Default attempt 1 (`nbonemeal-e2e-default-attempt1.log`, `EXIT:1`):
  phase V's final control read failed — the control wolf had targeted a
  fourth entity (neither wolf nor player) after the player teleported
  beside it in survival to read it. Fix: that read now stands 10 blocks
  away, clears ambient entities on load, and reads within 5 ticks.
- SELFTEST attempt 1 (`nbonemeal-e2e-selftest-attempt1.log`, `EXIT:1`):
  phase V's baseline read found the inside wolf already carrying an
  ambient target — same class on return load. Fix: ambient cleared on
  return load before the baseline read, with a 5-tick window.
- CONTROL attempt 1 (`nbonemeal-e2e-control-attempt1.log`, `EXIT:1`):
  phase Z's radius-30 area read 1596000 against 1598000 — the second
  egg hatched inside the spot/aura chat round-trips after the first
  hatch. Fix: egg counts are captured and the remaining egg removed
  before the spot/aura reads. Attempt 2 is the passing control below.

### In-game proof (phase AF, phases A-AE green in the same run)

Rig at spot 0 in a loaded Nether chunk, `random_tick_speed` 0
throughout AF (decay cannot touch any cell), survival player with
resistance. Verbatim essentials from the passing default run
(`nbonemeal-e2e-default.log`, canonical `e2e-launcher.log`):

```
  held bone meal count: 16
  held bone meal count: 16
  held bone meal count: 15
  after use 1: neighbour-above cell -4199,121,40 is minecraft:grass_block
  bone meal: covered twin refused (held 16 kept, twin and its above-stone
  unchanged, neighbours air); open source consumed exactly 1, grass_block
  above the source after use 1 and above the neighbouring nether grass at
  -4199,121,40 within 3 uses (20-tick settle per use), both nether grass
  blocks themselves unchanged: BlockNetherGrass bonemeal spread as upstream
```

The covered twin (-4100,120,40, stone above) refused: held count stayed
16, the twin and its stone unchanged, its neighbours' above cells air.
One open use consumed exactly 1 (16 -> 15): grass_block above the source
(-4200,121,40, the attempt-0 deterministic cell) and above the
neighbouring nether grass (-4199,121,40) already after use 1 (window:
at most 3 uses, 20-tick settle each; the grass blocks themselves stayed
`naturesaura:nether_grass`, as upstream). AE's decay poll 1
(`minecraft:netherrack`) is in the same run. SELFTEST
(`nbonemeal-e2e-selftest.log`): `FAIL: the neighbour-above cell
(selftest: must fail) is minecraft:grass_block, expected
minecraft:air` + `EXIT:1`. CONTROL (`nbonemeal-e2e-control.log`):
unmodded refusals, then A-AF pass, `PASS` + `EXIT:0`. No screenshot
claimed: `--offscreen` legs assert parsed readbacks.

### Ladder (forwarded first per exact step: `BUILD_LOCAL` unset)

Local slots were saturated at each scoped-local choice (5/5 running,
18 waiting at the first launcher choice); every compile step forwarded.
The forwarded launcher attempt exited 7 fresh
(`nbonemeal-launcher-forwarded.log`), licensing the scoped-local leg,
which ran the **released** 0.2.110 launcher primary and exited 0
(`nbonemeal-launcher-released-local.log`, tag
`native-7ec3f5b-405081cce020`) — the pin-built override was not needed
this slice. E2e legs are local by design (`--offscreen`, absolute
paths).

| Check | Result |
|---|---|
| `cargo test` (red) | exit 101 forwarded: bonemeal rules missing (`nbonemeal-red.log`) |
| fmt + clippy + test (green, forwarded) | exit 0, **101 passed** (`nbonemeal-lint4.log`) |
| `data_shape.py` tree and package | 14 files, exit 0 both (no content change this slice) |
| Package twice (`rm -f Cargo.lock && cargo horizon-mod build` x2, forwarded) | `CMP_IDENTICAL`, exit 0 (`nbonemeal-build.log`) |
| `cargo horizon-mod check` + `fits` (full pin, forwarded) | exit 0 both, `7ec3f5b made for` (`nbonemeal-check-fits-forwarded.log`) |
| `verify-sdk-package.py` | 1/1, package matches the tree, reads the restored 101-test log |
| Game build | forwarded exit 7; scoped-local **released** exit 0, tag above |
| E2e default | phases A-AF, `PASS:` + `EXIT:0` (`nbonemeal-e2e-default.log`) |
| Can fail | `SELFTEST=block-nethergrass-bonemeal` -> `FAIL` + `EXIT:1` (`nbonemeal-e2e-selftest.log`) |
| Control | `CONTROL=1` -> unmodded refusals, then A-AF pass, `PASS:` + `EXIT:0` (`nbonemeal-e2e-control.log`) |

Evidence trap handled (standing): canonical `sdk-test.log`/
`sdk-clippy.log` restored from `nbonemeal-lint4.log` sections after the
last forwarded cargo run. Canonical e2e logs copied to
`naturesaura-e2e/` and into `evidence/naturesaura/repin-7ec3f5b/` after
the last leg.

### Coverage moved by this slice

| Family | In 0.2.27 | Status | Proof |
|---|---|---|---|
| nether-grass bonemeal spread (`BlockNetherGrass` bonemeal methods) | valid/success Parts + queued server-tick walk (attempts, draws, dirt-tag placement, exact collision stop, grass sub-bonemeal) | **tested** | 4 unit tests; phase AF (covered refusal held 16 kept, nothing spreads; open use 16 -> 15, grass above source after use 1 and above the neighbouring nether grass at -4199,121,40; nether grass blocks unchanged); `SELFTEST=block-nethergrass-bonemeal` inverts it to `EXIT:1` |
| covered/open distinction (above is air) | both-sides validity answer from the block read | **tested** | phase AF covered twin refused with the meal kept; runtime air-variant edges unit-pinned |
| random-tick decay (0.2.26) | unchanged code path | **tested (unchanged)** | phase AE poll 1 (`minecraft:netherrack`) green in the same final runs; 101 unit tests |
| grass-die bush branch | — | **blocked(no-faithful-bush-target-set)** | unchanged |
| animal effect — breed branch | — | **blocked(no-set-in-love-handle)** | unchanged; not attempted |
| retrieval by hitting the inhibitor | implemented in 0.2.20 | **blocked(no-player-attack-targeting-for-general-entities)** | unchanged; not retried |
| everything else from slices 1-5 through 0.2.26 | unchanged code paths (plus harness sequencing fixes in V/Z, values unchanged) | **tested (unchanged)** | phases A-AE green in the same final default run |

### Delivery (0.2.27)

`ports/naturesaura/naturesaura.hmod`: **156,728 B**, SHA-256
`2fd6b30a8280125b5df3b42e4d65bbebb9f7fc9f032ced0bb39d45f003fb20a3`,
148 entries, no packed `Cargo.lock`. Changelog for the PR append: bone
meal on the mod's nether grass now works as upstream — an open-topped
cell (air above) always counts as a valid, always-successful target and
spreads grass blocks into the air above neighbouring nether grass
(the 128-attempt walk, placed only over the dirt tag, stopped by full
collision cubes), while a covered cell (a block directly above)
refuses the meal and keeps it. Proven in game in phase AF (survival
held count 16 kept on the covered refusal, 16 -> 15 on the first open
use, grass_block above the source and above the neighbouring nether
grass at -4199,121,40 after that one use, both nether grass blocks
unchanged), with a SELFTEST=block-nethergrass-bonemeal inversion. The
random-tick decay from 0.2.26 is unchanged and green in the same run.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice: the decayed-leaves random tick (0.2.28)

**Version 0.2.28**. Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** /
mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Launcher legs on the
released 0.2.110 primary (forwarded attempt logged exit 7 fresh;
scoped-local released build exit 0, tag `native-7ec3f5b-282923490033`;
pin-built override unused). Job `ndecayed-na`. Slot status first: no
orphan naturesaura lease (adopted: none); the 0.2.27 package was
re-measured before any edit (156,728 B, sha256 `2fd6b30a...`).

### Gate first, both candidates (`ndecayed-gate.log`)

Decayed leaves (`BlockDecayedLeaves.java` :15/:20-24): `.randomTicks()`,
and `randomTick` sets air on the server **unconditionally** — no state
property, neighbour condition or roll. Ancient leaves
(`BlockAncientLeaves.java` :71-82): `super.randomTick` (vanilla leaves
decay) plus, container empty (`:77`), set decayed leaves (`:78`) — its
container read is our BE `aura` compound, reachable at a server-tick
drain, but the rig must first empty a 2,000 container through the
replenishing effect and the super-tick overlaps the oak-leaves
template's own tick. **Pick: decayed leaves** — direct Part write at
upstream timing (no read needed, no queue), deterministic poll-1
conversion; ancient leaves recorded expressible-but-deferred, the
next candidate. Pin route re-cited: `hook:random_tick` /
`BlockPart::random_tick` (surface.json 45544/60683, proven in slices
0.2.25-0.2.27), the `random_ticks` content flag (load-bearing on the
stone template), `LevelWriteHost::set_block` (world/types.rs:1807).

### Red, then green

Red (`ndecayed-red.log`, forwarded exit 101): `decayed_leaves_decay_decays`
missing against the 101-test baseline. Green: **102 passed**, fmt and
clippy in the same forwarded lease (`ndecayed-lint3.log`; attempts 1-2
kept: fmt import rewrap applied by hand, one nested-registrar borrow
split into two statements).

### The change

- `src/runtime.rs`: `decayed_leaves_decay_decays` (own id only).
- `src/lib.rs`: `DecayedLeavesPart` — its `random_tick` checks the
  runtime rule on the state's block id and writes `minecraft:air`
  directly (no queue: nothing needs a host-only read), answering
  `Cancel` on a write; attached at registration to the carried block.
- `tools/assemble_content.py` + regenerated carry: the declaration
  gains `"random_ticks": true` — the one differing carry file
  (`ndecayed-carry.log`).
- Deviations: none on timing or condition. The control twin's
  tick-free window is harness geometry (below), not a product
  deviation: upstream also only ticks loaded chunks.

### Attempts (kept, values never changed)

- Default attempt 1 (`ndecayed-e2e-default-attempt1.log`): the control
  twin 100 blocks east decayed too — its chunk was still ticking when
  raised. Fix: twin moved 1600 blocks east and a 620-tick loaded
  speed-0 wait before the raise (past any unload delay).
- Default attempt 2 (`ndecayed-e2e-default-attempt2.log`): the decay
  cell read air at speed 0 before the raise — it had been setblocked
  from the control patch into an unloaded chunk and never placed.
  Fix: each cell is placed while standing at it, with a placed-read
  asserted there. Attempt 3 is the passing default.
- SELFTEST attempt 1 (`ndecayed-e2e-selftest-attempt1.log`): phase W's
  area read a second replenish pass (101000 vs 100500) — the W
  comment's documented load flake; rerun unchanged passed V but
  attempt 2 (`...-attempt2.log`) failed V's final control read (wolf
  targeted a fourth entity on load). Fixes: ambient cleared on load
  before V's baseline and final reads, and before the control wolf's
  summon in its loaded chunk. Attempt 3 is the passing selftest.
- CONTROL attempts 1-3 (`ndecayed-e2e-control-attempt{1,2,3}.log`): an
  unidentified ctl failure in AF use 2, AC's spot-cell chain capture
  racing a mid-pass read, and Z's baby-chicken radius read finding 0.
  Fixes: none for the first two (rerun unchanged per precedent); Z's
  corroboration radius widened 12 -> 60 (assertion unchanged).
  Attempt 4 is the passing control.

### In-game proof (phase AG, phases A-AF green in the same run)

Loaded Overworld chunk at (-5000, 120, 40), spot 0 (asserted). Both
cells read `naturesaura:decayed_leaves` loaded at `random_tick_speed`
0 (read back), and the decay cell again after 620 loaded ticks at
speed 0. Raised to 1000 (read back), restored to 0 the moment the
decay read landed. Verbatim essentials from the passing default run
(`ndecayed-e2e-default.log`, canonical `e2e-launcher.log`):

```
  poll 1: decay cell is minecraft:air (window: 60 polls x 5 ticks = 300 ticks at random_tick_speed 1000)
```

The twin at (-3400,120,40), long unloaded during the window, read
`naturesaura:decayed_leaves` afterwards at speed 0. SELFTEST
(`ndecayed-e2e-selftest.log`): `FAIL: the decay cell (selftest: must
fail) is minecraft:air, expected naturesaura:decayed_leaves` +
`EXIT:1` at poll 0. CONTROL (`ndecayed-e2e-control.log`): unmodded
refusals, then A-AG pass, `PASS` + `EXIT:0` (AG poll 1 air again; AF
held 16 -> 16 -> 15 in the same run). No screenshot claimed.

### Ladder (forwarded first per exact step)

Local slots saturated at each scoped-local choice (5/5, 16 waiting at
the first check); every compile step forwarded. Launcher: forwarded
released exit 7 fresh (`ndecayed-launcher-forwarded.log`), licensing
the scoped-local leg, which ran the released 0.2.110 primary exit 0
(`ndecayed-launcher-released-local.log`). Artefacts cleaned after the
legs (2026-12-15 rule): local export cache
`~/.cache/horizon-e2e/7ec3f5b/naturesaura` deleted (275M, idle-checked
via `build-slot.sh status`); the built native version dir was already
absent (concurrent launcher cache cleanup); remote held no
naturesaura export/native build from this slice (forwarded exited 7
pre-build).

| Check | Result |
|---|---|
| `cargo test` (red) | exit 101 forwarded: decay rule missing (`ndecayed-red.log`) |
| fmt + clippy + test (green, forwarded) | exit 0, **102 passed** (`ndecayed-lint3.log`) |
| generators + `data_shape.py` tree and package | carry diff is only the decayed_leaves declaration; 14 files, exit 0 both |
| Package twice (forwarded) | `CMP_IDENTICAL`, exit 0 (`ndecayed-build.log`) |
| `cargo horizon-mod check` + `fits` (full pin, forwarded) | exit 0 both, `7ec3f5b made for` |
| `verify-sdk-package.py` | 1/1, package matches the tree, reads the restored 102-test log |
| Game build | forwarded exit 7; scoped-local released exit 0, tag above |
| E2e default | phases A-AG, `PASS:` + `EXIT:0` (`ndecayed-e2e-default.log`) |
| Can fail | `SELFTEST=block-decayedleaves-decay` -> `FAIL` + `EXIT:1` (`ndecayed-e2e-selftest.log`) |
| Control | `CONTROL=1` -> unmodded refusals, then A-AG pass, `PASS:` + `EXIT:0` (`ndecayed-e2e-control.log`) |

Evidence trap handled (standing): canonical `sdk-test.log`/
`sdk-clippy.log` restored from `ndecayed-lint3.log` sections after the
last forwarded cargo run; canonical e2e logs copied to
`naturesaura-e2e/` and into `evidence/naturesaura/repin-7ec3f5b/`.

### Coverage moved by this slice

| Family | In 0.2.28 | Status | Proof |
|---|---|---|---|
| decayed-leaves random tick (`BlockDecayedLeaves.randomTick`) | Part direct air write + `random_ticks` declaration flag | **tested** | 1 unit test (own id only); phase AG (loaded at speed 0 through 620 ticks stays; poll 1 air at speed 1000 in the 300-tick window, coords quoted; twin stays decayed_leaves); `SELFTEST=block-decayedleaves-decay` inverts it to `EXIT:1` |
| ancient-leaves empty-container tick (`BlockAncientLeaves.randomTick` container branch) | — | **expressible, deferred** | gate verdict in `ndecayed-gate.log` (BE aura read at drain + replenishing rig); the Next slice |
| bonemeal spread + nether-grass decay (0.2.26/0.2.27) | unchanged code paths | **tested (unchanged)** | phases AE (poll 1) and AF (held 16->16 refused, 16->15 open, neighbour grass) green in the same final runs; 102 unit tests |
| grass-die bush branch | — | **blocked(no-faithful-bush-target-set)** | unchanged |
| animal effect — breed branch | — | **blocked(no-set-in-love-handle)** | unchanged; not attempted |
| retrieval by hitting the inhibitor | implemented in 0.2.20 | **blocked(no-player-attack-targeting-for-general-entities)** | unchanged; not retried |
| everything else from slices 1-5 through 0.2.27 | unchanged code paths (plus harness sequencing fixes in V/Z/AG, values unchanged) | **tested (unchanged)** | phases A-AF green in the same final default run |

### Delivery (0.2.28)

`ports/naturesaura/naturesaura.hmod`: **157,328 B**, SHA-256
`3d3f5939ecf2311445185b5e1120f087e610c3bb95bc3e757fbc4b93e13c41ec`,
148 entries, no packed `Cargo.lock`. Changelog for the PR append: a
decayed leaves block now vanishes to air on a random tick, exactly as
upstream (unconditional on the server), carried by the declaration's
random_ticks flag. Proven in game in phase AG (loaded at speed 0
through 620 ticks it stays; at random_tick_speed 1000 the cell at
-5000,120,40 read minecraft:air at poll 1 of a 300-tick window while
its twin 1600 blocks east stayed naturesaura:decayed_leaves), with a
SELFTEST=block-decayedleaves-decay inversion. The ancient-leaves
empty-container tick gates green but is deferred to the next slice.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the ancient-leaves empty-container random tick
  (`BlockAncientLeaves.randomTick`'s container branch, gated
  expressible-but-deferred in `ndecayed-gate.log`): when the block
  entity's aura container holds no aura, the block becomes decayed
  leaves. Gate first on the exact container read at the then-current
  pin (BE compound aura key at a server-tick drain, the decay queue
  shape) and on the template super-tick overlap (the oak-leaves
  template's own distance decay already runs as upstream's `super`
  call — audit what the pin already does before adding the branch).
  The breed branch stays `blocked(no-set-in-love-handle)`; retrieval
  stays `blocked(no-player-attack-targeting-for-general-entities)`.
- **Why it fits:** `deep`-tier logic at its smallest: the block, its
  BE container (initial 2000, replenishing drains 500/pass) and the
  decayed-leaves target are all carried and proven; the rig reuses
  phase W's replenishing tune.
- **In-game assertion:** an ancient-leaves cell whose container is
  drained to 0 through the replenishing effect (container read back
  parsed 0) becomes `naturesaura:decayed_leaves` on its next random
  tick at raised `random_tick_speed` within bounded polls, while a
  full-container twin at the same speed stays
  `naturesaura:ancient_leaves` with its container still parsed full;
  `SELFTEST=block-ancientleaves-empty` inverts the outcome assertion
  to `EXIT:1`; phases A-AG stay green in the same run.

## Slice: the ancient-leaves empty-container random tick (0.2.29)

**Version 0.2.29**. Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** /
mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Built and accepted on the
**hosted pipeline** (Tier G primary): `gh-slice.sh` run **49733893734** on
`AdLf0208/natures_aura`, workflow `test-pipeline`, branch
`test/github-actions-naturesaura` @ `9b1297322e4109a845da2ad34c930a5719822f7e`,
conclusion **success** (`ROUTE_DECISION backend=github kind=full`, watch
1,350 s). Logs mirrored at
`ports/_shared/evidence/github-actions-probes/naturesaura/run-49733893734/`
(canonical copies in `naturesaura-e2e/` and
`evidence/naturesaura/repin-7ec3f5b/`). The branch is the final bytes: every
port file hashes equal to the branch's blob except `tools/e2e.sh`'s
`CLONE`/`PORT` defaults (the intended `gh-slice.sh prepare` adaptation to the
hosted root, `gh-slice.sh:319-329`) and `.gitignore`. The 0.2.28 package was
re-measured before any edit: 157,328 B, sha256 `3d3f5939...`.

### The change

- `src/runtime.rs`: `ancient_leaves_empty_decays(block_id, container_aura)` —
  true only for the mod's ancient leaves with a **parsed** container
  `Some(aura)` and `aura <= 0`. An absent block entity or data is inert
  (upstream's `tile instanceof` guard); an absent `aura` key reads 0 via
  `read_int` (recorded minor deviation). Two unit tests:
  `ancient_leaves_empty_container_decays`,
  `ancient_leaves_unknown_container_never_decays` (102 -> **104**).
- `src/lib.rs`: `AncientLeavesPart::random_tick` queues `(dimension, pos)`
  and answers `Continue`, so the template's own leaves tick (upstream's
  `super.randomTick`) still runs; `drain_ancient_leaves_empty` at
  server-tick start resolves the level, re-requires the mod's ancient
  leaves, reads the block entity's saved compound `aura` key (the
  replenishing pass's own read) and writes `decayed_leaves`
  (`NEIGHBORS | CLIENTS`) only on the runtime rule. A distinct part type
  from `AncientPart`: the pin refuses one part type attached both ways
  (hosted attempt 35, "attached twice" at load).
- **Recorded deviation:** the read and the write land at the next
  server-tick start after the pick (at most one tick), not inside the
  random tick itself.
- `tools/e2e.sh`: phase AH (the phase-W replenishing tune replayed east of
  AA's patch: lone -2,500,000 spot, twenty 80,000 partners holding the
  radius-25 deviation below spread's floor, source at 3080,200,40, full
  twin 100 east at 3180,200,40) and `SELFTEST=block-ancientleaves-empty`
  (inverts the outcome assertion: the source cell must stay
  `ancient_leaves`).
- Attempts recorded by the tree: the AH patch moved east of AA after
  hosted attempt 33 (1180 collided with phase T's breathless spot, whose
  recipients swallowed the partner blooms' generation), and the leaves
  part was split from `AncientPart` after attempt 35. The final hosted
  run above is the mirrored one.

### In-game proof (phase AH, phases A-AG green in the same run)

Verbatim essentials from the passing default run (`e2e-human.log`,
canonical `e2e-launcher.log`):

```
  gamerule random_tick_speed set to 0 (read back: Game rule random_tick_speed is currently set to 0)
  Nature's Aura at 3080, 200, 40 (radius 25): area=2600000 base=1000000 spots=1600000 count=20
  data get block at 3080,200,40 aura: {"chat":["3080, 200, 40 has the following block data: 2000"],"ok":true}
  data get block at 3180,200,40 aura: {"chat":["3180, 200, 40 has the following block data: 2000"],"ok":true}
  drain poll 5: source container aura 0
  container drained 2000 -> 0 by replenishing (parsed per pass, 6 polls), twin still 2000, spot -2498000
  gamerule random_tick_speed set to 100 (read back: Game rule random_tick_speed is currently set to 100)
  poll 4: source cell naturesaura:decayed_leaves (window: 60 polls x 5 ticks = 300 ticks at random_tick_speed 100)
```

Polls 0-3 read `naturesaura:ancient_leaves`, poll 4 `naturesaura:decayed_leaves`.
Afterwards speed returned to 0 and the twin's container re-read 2000.
SELFTEST leg: the hosted workflow runs the generic `SELFTEST=1`
inversion (`FAIL: area + container (selftest, must fail) is 1134960,
expected 1134961` + `EXIT:1`, `e2e-selftest.log`). The family-specific
`SELFTEST=block-ancientleaves-empty` exists in `tools/e2e.sh` but the
hosted selftest leg is hardwired to `SELFTEST=1`, so it was **not** run
hosted (the gap below). No screenshot claimed.

### Ladder (hosted)

| Check | Result |
|---|---|
| `cargo fmt --check` | `EXIT:0` (`fmt.log`) |
| `cargo test` | **104 passed**, 0 failed (`unit.log`) |
| `cargo clippy --all-targets -- -D warnings` | `EXIT:0` (`clippy.log`) |
| launcher prepare + native build | `EXIT:0`, tag `native-7ec3f5b-bc306569ea0d` (`prepare.log`, `native-build.log`) |
| Package build | hosted in-workflow; locally `rm -f Cargo.lock && cargo horizon-mod build` x2 -> `CMP_IDENTICAL` |
| E2e default | phases A-AH, `PASS:` + `EXIT:0` (`e2e-human.log`) |
| Can fail | generic `SELFTEST=1` -> `FAIL` + `EXIT:1` (`e2e-selftest.log`) |
| `cargo horizon-mod check` + `fits` | not a hosted workflow step; the pin-level 0.2.28 run stays `repin-7ec3f5b/sdk-check-fits.log` (`CHECK_EXIT:0`, `7ec3f5b made for`) |
| `verify-sdk-package.py` | 1/1, reads the hosted 104-test and clippy logs |

### Coverage moved by this slice

| Family | In 0.2.28 | Status | Proof |
|---|---|---|---|
| ancient-leaves empty-container tick (`BlockAncientLeaves.randomTick` container branch) | expressible, deferred | **tested** | 2 unit tests (parsed empty decays, unknown container never); phase AH: container 2000 -> 0 parsed per pass (6 polls) through replenishing, then poll 4 of 60x5 ticks at speed 100 read `decayed_leaves`; full twin stayed `ancient_leaves` at 2000 |
| decayed-leaves random tick (0.2.28) | tested | **tested (unchanged)** | phase AG green in the same hosted run; 104 unit tests |
| AH family inversion hosted | SELFTEST=block-ancientleaves-empty proposed | **gap** | the hosted selftest leg is `SELFTEST=1` (generic altar inversion); the family inversion was not run hosted |
| grass-die bush branch | blocked(no-faithful-bush-target-set) | **blocked** | unchanged |
| animal effect — breed branch | blocked(no-set-in-love-handle) | **blocked** | unchanged; not attempted |
| retrieval by hitting the inhibitor | blocked(no-player-attack-targeting-for-general-entities) | **blocked** | unchanged; not retried |
| everything else from slices 1-5 through 0.2.28 | unchanged code paths | **tested (unchanged)** | phases A-AG green in the same hosted default run |

### Delivery (0.2.29)

`ports/naturesaura/naturesaura.hmod`: **158,332 B**, SHA-256
`8d8c94fde85b17ad4dd4d39dee3d13b8691bec0cc725a42cb98d3c737229a168`,
148 entries, no packed `Cargo.lock` (two local builds `CMP_IDENTICAL`).
Changelog for the PR append: ancient leaves whose aura container has
drained to empty now become decayed leaves on their random tick (upstream's
container branch), read and written at a server-tick drain so the
container's saved compound is read the same way the replenishing pass
reads it. Proven in game in phase AH: the source container drained
2000 -> 0 by replenishing (parsed per pass), the cell became
`naturesaura:decayed_leaves` at poll 4 of the 300-tick window at
`random_tick_speed` 100, and the full twin 100 blocks east stayed
`naturesaura:ancient_leaves` at 2000. The family-specific SELFTEST inversion
exists but the hosted selftest leg runs the generic one.

Skills: superpowers/using-superpowers,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** run the family-specific inversion for AH hosted. The
  assertion is already there (`tools/e2e.sh:3924`,
  `SELFTEST=block-ancientleaves-empty` -> the source cell must stay
  `ancient_leaves`), but `template-pipeline.yml`'s selftest leg is
  hardwired to `SELFTEST=1`, so the port cannot prove AH's own
  counterfactual through the pipeline. Options: a per-slice
  `SELFTEST_NAME` input in the workflow config that the leg exports
  (template-level, shared), or a second selftest step in the author
  repo's workflow for this port. Gate first on which file the pipeline
  actually reads.
- **Why it fits:** the parity rule asks every family assertion to be
  paired with a counterfactual; this slice's is written and green-by-
  construction but unproven hosted, and the fix is a one-line env knob,
  not new mechanics.
- **In-game assertion:** `SELFTEST=block-ancientleaves-empty` on the same
  package ends `FAIL` + `EXIT:1` with the source cell quoted as
  `naturesaura:ancient_leaves`, while the generic `SELFTEST=1` leg keeps
  its own `EXIT:1`. The three blocked families (bush target set, breed
  handle, player attack targeting) are re-checked at the then-current
  pin before any work.

## Slice: the AH family inversion hosted (0.2.29 top-up, 2026-12-17)

**Version 0.2.29 (unchanged).** Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** /
mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. No package change: the
deliverable is the hosted counterfactual of AH, so per the evidence-only ruling no
version is consumed and nothing is published. `naturesaura.hmod` stays **158,332 B**,
SHA-256 `8d8c94fde85b17ad4dd4d39dee3d13b8691bec0cc725a42cb98d3c737229a168`
(rebuild x2 `CMP_IDENTICAL` to it this slice).

### The gap and the gate

The previous `## Next slice` said, verbatim: *"run the family-specific inversion for AH
hosted. The assertion is already there (`tools/e2e.sh:3924`,
`SELFTEST=block-ancientleaves-empty` -> the source cell must stay `ancient_leaves`), but
`template-pipeline.yml`'s selftest leg is hardwired to `SELFTEST=1`, so the port cannot
prove AH's own counterfactual through the pipeline."*

Gate first, as it asked: the hosted pipeline reads `.github/workflows/test-pipeline.yml`
**on `test/github-actions-naturesaura` in `AdLf0208/natures_aura`**, written by
`gh-slice.sh prepare` from `ports/_shared/github-actions/template-pipeline.yml`; its
inverted leg exports `SELFTEST=1`. The shared-template option (a per-slice
`SELFTEST_NAME` input) is **not this slice's write ownership** (`ports/_shared/**` is
read-only here); it remains the durable fix for the orchestrator. This slice took the
second option: one more step on the port's own branch.

Red, already recorded and not redone (run `49733893734`, `e2e-selftest.log`):

```
FAIL: area + container (selftest, must fail) is 1134960, expected 1134961
EXIT:1
```

and `grep -c ancient` on it is **0** - the AH inversion never ran hosted.

### The change (branch-level, this port only)

`.github/workflows/test-pipeline.yml` on the test branch gains `Inverted SELFTEST leg,
family-specific (AH ancient-leaves empty container; must fail at AH)`, before the default
leg: it exports `SELFTEST=block-ancientleaves-empty` with the same GAME/CTL/
CONTROL_GAME/RES/HORIZON_RES/E2E_TMP/SOCK/GSOCK/SHOT_DIR/LOG env as the generic leg, and it
counts the leg only when `the source cell (selftest: must fail)` is in the log - a leg that
exits non-zero elsewhere is retried (3 attempts), never accepted. `gh-slice.sh prepare`
force-pushes the branch, so this step is per-run until the template knob lands.

Harness bounds raised while proving it (`tools/e2e.sh`; bounds only, no asserted value
changed):

- `OAK_MAX_ATTEMPTS` 60 -> 150 (run `49887296069`'s family leg drew no fancy oak in 60).
- AF's neighbour-above proof: the fixed second use became a bounded loop to
  `NB_MAX_USES` (3 -> 8), counting the meal each use (run `49923581491`).

### In-game proof (run `49943924197`, family attempt 1)

`e2e-selftest-family-1.log` (canonical `naturesaura-e2e/e2e-selftest-family.log`):

```
  drain poll 6: source container aura 0
  poll 2: source cell naturesaura:decayed_leaves (window: 60 polls x 5 ticks = 300 ticks at random_tick_speed 100)
FAIL: the source cell (selftest: must fail) is naturesaura:decayed_leaves, expected naturesaura:ancient_leaves
EXIT:1
```

The inverted AH assertion failed as required, in a hosted run of the same package: the
source ancient leaves' container drained to parsed 0 through replenishing, the random
tick made it decayed leaves, and the counterfactual assertion (it must still be ancient
leaves) is what failed. The step's own rule accepted it only because that line is present.

The default leg of the same run then failed at AC (`the ore-nether radius-30 area after
the conversion is 2179500, expected 2180000`). The default + generic legs are green on
the same branch bytes in run `49887296069`: `PASS:` + `EXIT:0` (`e2e-human.log`) and
`FAIL: area + container (selftest, must fail) ...` + `EXIT:1` (`e2e-selftest.log`).

### Attempts (kept; values never changed)

| run | outcome |
|---|---|
| `49887296069` | default `PASS` + `EXIT:0`; generic selftest `EXIT:1`; family leg flaked at O (`no fancy oak grew within 60 attempts with the limit remover below`) |
| `49912068366` | default leg flaked at AC (`... 2171500, expected 2172000`) |
| `49923581491` | default leg flaked at AF (`the neighbour-above cell -4199,121,40 never became minecraft:grass_block within 3 uses (last read minecraft:air)`) |
| `49933988748` | default leg flaked at AF again (8 uses after the bound raise) |
| `49943924197` | **family attempt 1: AH inversion `FAIL` + `EXIT:1` (the proof)**; default leg then flaked at AC (`2179500, expected 2180000`) |

### Coverage moved by this slice

| Family | In 0.2.29 | Status | Proof |
|---|---|---|---|
| AH family inversion hosted | gap (0.2.29's own coverage row) | **tested (hosted)** | run `49943924197`, family attempt 1: `FAIL: the source cell (selftest: must fail) is naturesaura:decayed_leaves, expected naturesaura:ancient_leaves` + `EXIT:1`; the step accepts only that line |
| default e2e + generic SELFTEST hosted | tested | **tested (unchanged)** | run `49887296069`: `PASS:` + `EXIT:0`, generic `FAIL` + `EXIT:1` |
| AC ore-nether area read under the nether-grass growth effect | - | **harness gap** | two runs lost exactly 500 in the radius-30 area after the conversion (`2171500`/`2179500` vs expected); the growth effect's 500-aura drain is the only 500 mover - inhibit growth around that patch or assert the spot list |
| AF neighbour-above bonemeal cell | - | **harness gap** | two runs left it `minecraft:air` after bounded uses; the random neighbour walk does not guarantee that cell |

Visual: headless (tools/e2e.sh launches --offscreen but does not support frame capture: it contains no ctl screenshot call, so there is no image to inspect; every assertion is a parsed ctl value), no frames, no visual claim
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice: the harness races and the SELFTEST_NAME knob (0.2.29 top-up 2, 2026-12-17)

**Version 0.2.29 (unchanged).** Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. No package change: every fix is in
`tools/e2e.sh` (not packed) or in the shared workflow template, so per the evidence-only ruling no
version is consumed and nothing is published. `naturesaura.hmod` stays **158,332 B**, SHA-256
`8d8c94fde85b17ad4dd4d39dee3d13b8691bec0cc725a42cb98d3c737229a168` (two local rebuilds this slice
`CMP_IDENTICAL` to it).

### The slice, from the notes tail

The previous `## Next slice` said, verbatim: *"close the two harness races this slice measured, then
keep extending coverage: (1) AC's ore-nether radius-30 area loses exactly 500 aura after the
conversion in some runs (`2171500`/`2179500` vs expected) - the nether-grass growth effect's 500-aura
drain is the only 500 mover; inhibit growth around that patch (a `nether_grass` powder inhibitor) or
assert the spot list instead of the area sum. (2) AF's neighbour-above cell can stay `minecraft:air`
after bounded uses because the bonemeal neighbour walk is random; assert the cell set or drive a
deterministic target. ... Also durable: land the `SELFTEST_NAME` input in
`ports/_shared/github-actions/template-pipeline.yml` so the family step survives `prepare`."*

### Red, measured (each race, its own hosted run)

| race | run | failing line |
|---|---|---|
| growth's 500 drain moved the ore-nether area read | `49912068366` | `FAIL: the ore-nether radius-30 area after the conversion is 2171500, expected 2172000` |
| same, again | `49943924197` | `FAIL: the ore-nether radius-30 area after the conversion is 2179500, expected 2180000` |
| AF asserted one random neighbour cell | `49923581491` | `FAIL: the neighbour-above cell -4199,121,40 never became minecraft:grass_block within 3 uses (last read minecraft:air)` |
| same, after the bound raise | `49933988748` | `... within 8 uses (last read minecraft:air)` |
| AD leg (a): netherrack placed before its cover stone | `49961056193` | `FAIL: the nether-grass-growth target block before any boundary is naturesaura:nether_grass, expected minecraft:netherrack` |
| AF after-use-1 assertion: one use can place several grass cells | `49969557671` | `FAIL: the patch's grass count after the first meal is 2, expected 1` |
| Y: the inhibited sapling grew by a vanilla random tick | `49978304907` | `FAIL: the powdered sapling stayed a sapling is minecraft:oak_log, expected minecraft:oak_sapling` |
| K/L: the converted decayed leaves vanished to air before L's re-read | `49986032104` | `FAIL: the phase K drained leaves patch still reads decayed leaves before the stone drain is minecraft:air, expected naturesaura:decayed_leaves` |

Every one is a pre-existing harness race exposed by timing, not a product defect: the same package
and the same assertions passed in run `49887296069` and in the final run below.

### The fixes (`tools/e2e.sh`, harness only, asserted values never weakened)

- **AB area read - growth inhibited.** A `nether_grass` effect powder, count **64**
  (`ON_INHIBIT_COUNT`), is placed over the patch before the target netherrack is set up. The growth
  effect converts natural netherrack outside the cleared box and drains exactly 500 from the fullest
  spot within 25 of the goal; a goal outside the powder's 64 cube is more than 64 away, so the
  fullest spot its drain can reach is more than 39 away - outside the radius-30 read. The powder's
  own mechanism is proved deterministically in phase AD leg (c) (inhibited cell stays netherrack,
  no drain), in this same run.
- **AF - the patch set, not one cell.** `nb_patch_grass` counts grass above the three nether-grass
  cells (the only cells a spread can land in: a placement needs nether grass directly below and the
  walk only continues over it). The loop aims at whichever neighbour's above cell is still air,
  alternating sides, and stops when the count reaches 2; every consumed meal is still asserted to
  cost exactly one (`NB_MEAL_START - nb_uses`). `SELFTEST=block-nethergrass-bonemeal` inverts the
  count (must fail).
- **AD leg (a) - cover first.** The stone above the target is placed before the netherrack (leg
  (b)'s already-recorded lesson), so no growth boundary can run in the open-topped window between the
  two commands. The AB target's netherrack/stone pair got the same order swap.
- **Y - random ticks quiesced.** `gamerule random_tick_speed 0` for the powder leg (restored to 3
  after), so the west sapling can only be grown by the plant-boost effect the inhibitor suppresses,
  never by a vanilla random tick.
- **K/L - the speed-0 window extended.** The `random_tick_speed 0` window that already covered H/I
  now covers K and L too (restored before M), so the converted decayed leaves cannot decay to air
  between K's read and L's re-read.
- **AF after use 1** asserts `count >= 1`, not `== 1`: one use runs 128 attempts and later attempts
  can place above neighbours too.

### The durable knob (`ports/_shared/github-actions/template-pipeline.yml`, the only shared edit)

`workflow_dispatch` gains a `selftest_name` input (default `"1"`), and the inverted leg exports
`SELFTEST="$SELFTEST_NAME"` (`SELFTEST_NAME: ${{ github.event.inputs.selftest_name || '1' }}`, so a
push run is the generic inversion). The leg accepts only the inversion's own marker - `(selftest,
must fail)` for `1`, `(selftest: must fail)` for a family name - retrying up to 3 attempts, and the
per-attempt logs are uploaded. Because the step lives in the template, `gh-slice.sh prepare` no
longer wipes it: dispatch with `gh workflow run test-pipeline.yml -f
selftest_name=block-ancientleaves-empty`.

### In-game proof (run `49994361077`, the final bytes)

Branch `test/github-actions-naturesaura` @ `ec023d549c5ea68320cc3a8d7a1db3318d01464d`,
`ROUTE_DECISION backend=github kind=full` (route rationale: "github primary (pipeline order: 1
GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 90%)"). Conclusion **success**; logs at
`ports/_shared/evidence/github-actions-probes/naturesaura/run-49994361077/`.

Default leg (`e2e-human.log`, canonical `naturesaura-e2e/e2e-launcher.log`, sha256
`270588cad22aa44570dca8cddb3efbb5c2adaaced511f48ec647755ff30d8ba5`): the full `PASS:` line
(phases A-AH, including *"bone meal on an open nether grass is consumed exactly and spreads grass
blocks above it and its neighbour within bounded uses while a covered twin refuses the meal"* and
ore spawn's nether branch) + `EXIT:0`.

Family leg (`e2e-selftest.log`, canonical `naturesaura-e2e/e2e-selftest-family.log`, sha256
`fe141e42f651bff0d04962b291b2a33a9e4103997049e0ce9ded3c23f5a2a369`), attempt 2:

```
  container drained 2000 -> 0 by replenishing (parsed per pass, 5 polls), twin still 2000, spot -2498000
  poll 3: source cell naturesaura:decayed_leaves (window: 60 polls x 5 ticks = 300 ticks at random_tick_speed 100)
FAIL: the source cell (selftest: must fail) is naturesaura:decayed_leaves, expected naturesaura:ancient_leaves
EXIT:1
```

Attempt 1 of the family leg flaked at AC's chain read (`FAIL: the spot cell chained through
netherrack to soul soil in the same second (nether decay after grass death) is
naturesaura:nether_grass, expected minecraft:soul_soil`, `e2e-selftest-family-attempt1.log`); the
step retried it, as designed. That read is a residual read-timing race (the same-second chain is
asserted at its terminal soul sand later in the phase); recorded, not changed this slice.

### Attempts (kept; asserted values never changed)

| run | outcome |
|---|---|
| `49961056193` | default leg flaked at AD leg (a) (cover order) |
| `49969557671` | default leg flaked at AF (after-use-1 assertion too strict) |
| `49978304907` | default leg flaked at Y (random tick grew the inhibited sapling) |
| `49986032104` | default leg flaked at L (decayed leaves vanished before the re-read) |
| `49994361077` | **default `PASS` + `EXIT:0`; family `SELFTEST=block-ancientleaves-empty` `FAIL` + `EXIT:1` (accepted)** |

Dispatch attempts were refused with HTTP 403 rate limits repeatedly (`recorded, not run
failures`); each was retried sparsely after the reset, per the campaign's back-off rule.

### Coverage moved by this slice

| Family | In 0.2.29 | Status | Proof |
|---|---|---|---|
| AH family inversion hosted | gap (0.2.29's own row) | **tested (hosted)** | run `49994361077`, attempt 2: `FAIL: the source cell (selftest: must fail) is naturesaura:decayed_leaves, expected naturesaura:ancient_leaves` + `EXIT:1`; the template leg accepts only that marker |
| default e2e + generic SELFTEST hosted | tested | **tested (hosted, default leg re-proved)** | run `49994361077`: `PASS:` + `EXIT:0`; the generic inversion is the same leg with the default name (proved in `49887296069`) |
| AC ore-nether area read under the growth effect | harness gap | **closed** | nether_grass inhibitor over the patch; exact area assertion green in `49994361077` |
| AF neighbour-above bonemeal cell | harness gap | **closed** | patch-set count; AF green in `49994361077` |
| AD leg (a) cover order, Y and K/L random-tick windows | harness gaps | **closed** | green in `49994361077` |

Visual: headless (tools/e2e.sh launches --offscreen but does not support frame capture: it contains no ctl screenshot call, so there is no image to inspect; every assertion is a parsed ctl value), no frames, no visual claim
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** re-check the three blocked families at the current pin before other work
  (`grass-die bush branch` blocked(no-faithful-bush-target-set), `animal breed branch`
  blocked(no-set-in-love-handle), `retrieval by hitting the inhibitor`
  blocked(no-player-attack-targeting-for-general-entities)), then carry the next block/item
  family from `FINDINGS.md` §3.1.
- **Why it fits:** the campaign rule re-checks blocked rows at every pin first, and the rest of
  the port is the `deep` tier's remaining content.
- **In-game assertion:** each blocked row either gets a failing-then-passing `ctl` assertion (e.g.
  `ctl entities` for a bush target, `data get entity … in_love` for a breed, `ctl attack` on the
  carrier for retrieval) or stays `blocked` with the exact missing symbol quoted from the pin.

## Slice: the altar's aura-container fill and the blocked-family re-check (0.2.30, 2026-12-17)

**Version 0.2.30.** Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher `0.2.110`, for 26.3. Product slice:
the altar's aura-container item branch (the gap this port's own tick carried as a
comment, `src/lib.rs`: *"minus the aura-container item branch, which needs items this
slice does not carry"*), proven with the `aura_cache` carried since 0.2.19.

### The blocked families, re-checked at `7ec3f5b` first

The previous `## Next slice` ordered this before other work. Each grep is in
`ports/_shared/evidence/naturesaura/blocked-recheck-7ec3f5b.log`.

| Family | Symbol searched at `7ec3f5b` | Verdict |
|---|---|---|
| grass-die bush branch | `grep -rn "BushBlock" ports/_shared/sdk/7ec3f5b/crates` → **0 hits**; the block classifiers the pin does expose are `block_in_tag` (`horizon-mod-vocab/src/host/tags.rs:21`) and the `block_state_*` reads (`host/block_states.rs`), none of which is an `instanceof BushBlock` test | **`blocked(no-faithful-bush-target-set)`** unchanged |
| animal effect, breed branch | `grep -rn "set_in_love\|in_love" ports/_shared/sdk/7ec3f5b/crates` → only `piglin_loved` documentation; `host/mobs.rs` has no love setter (`mob_set_target`, `mob_attack`, `mob_set_baby` … exist, no `mob_set_in_love`) | **`blocked(no-set-in-love-handle)`** unchanged |
| retrieval by hitting the inhibitor | the mod hook **does** exist: `horizon-mod-vocab/src/hooks/attack_entity.rs:20 fn attack_entity()` (the port implements the retrieval in `src/lib.rs`). The agent's targeting does not: `crates/horizon-client/src/bin/horizon-ctl/commands.rs:413` says *"Mobs have an id for look-at entity and attack"* and `:494` *"Replies with the target's health before and after"* — general entity rows are not ctl-attackable | **`blocked(no-player-attack-targeting-for-general-entities)`** unchanged (harness, not the mod API) |

### The family: upstream semantics, read at tag 41.10 first

`BlockEntityNatureAltar.tick` (`src/main/java/de/ellpeck/naturesaura/blocks/tiles/BlockEntityNatureAltar.java` at
`70b93d37…`) after the pull: when the slot's stack has the `AURA_CONTAINER_ITEM_CAPABILITY`,
`theoreticalDrain = container.drainAura(1000, true)`; `stored = itemContainer.storeAura(theoreticalDrain, false)`;
`container.drainAura(stored, false)`; and the recipe branch is the `else` of that test.
`ItemAuraContainer` (`api/aura/container/ItemAuraContainer.java`) is the item half: `naturesaura:aura_data`'s
`{aura_amount: int}`, max aura from the item. The carried `aura_cache` is `ItemAuraCache`'s
`ItemAuraContainer(400000)`.

### Red, then green

Red (`altarfill-red.log`, `cargo test`, exit 101): the three new tests did not compile against
the stubs — 19 `error` lines, e.g.
`error[E0425]: cannot find function `fill_container` in this scope` and `cannot find value `AURA_CACHE_MAX``.
Green after `fill_container` was written (`altarfill-green.log`): **107 passed, 0 failed**
(104 before + `a_container_in_the_altar_slot_takes_a_thousand_a_tick`,
`a_full_container_takes_nothing_and_the_altar_keeps_its_aura`,
`an_empty_altar_container_fills_nothing`).

### The change

- `src/runtime.rs`: `ALTAR_FILL_PER_TICK = 1000`, `AURA_CACHE_MAX = 400_000` and the pure
  `fill_container(altar_aura, stored, max) -> (altar_aura_left, stored_after)` (offer 1000, move
  only what fits below the maximum).
- `src/lib.rs` (`altar_tick`): after the pull, a slot stack whose id is `naturesaura:aura_cache`
  is filled through the rule and written back to the container's slot; the recipe branch is
  skipped that tick, as upstream's `if/else`.
- `horizon-mod.toml` / `Cargo.toml`: 0.2.29 -> 0.2.30. No content changed (the cache has been
  carried since 0.2.19).

### In-game proof (run `50034934716`)

Branch `test/github-actions-naturesaura` @ `a47666900ec5c91b2ce097b869a82c6f01fcb39a`,
`ROUTE_DECISION backend=github kind=full` (route rationale: *github primary (pipeline order: 1 GitHub
Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 94%)*), workflow_dispatch with
`selftest_name=altar-fill`, conclusion **success**; logs at
`ports/_shared/evidence/github-actions-probes/naturesaura/run-50034934716/`.

Default leg (`e2e-human.log`, canonical `naturesaura-e2e/e2e-launcher.log`), phase AI:

```
== AI: the altar fills an aura-container item in its slot from its own container ==
  Nature's Altar at 3380, 200, 40: complete=1 aura=401000/500000 timer=0 recipe=none slot=empty area=-210800
  Nature's Altar at 3380, 200, 40: complete=1 aura=383000/500000 timer=0 recipe=none slot=naturesaura:aura_cache x1 area=-210800
  Nature's Altar at 3380, 200, 40: complete=1 aura=1000/500000 timer=0 recipe=none slot=naturesaura:aura_cache x1 area=-210800
  altar at 3380,200,40: container 401000 -> 1000 (the cache's 400000 capacity taken at 1000 a tick), area -210800 left it pulling nothing: BlockEntityNatureAltar aura-container branch as upstream
```

...and the whole run `PASS:` + `EXIT:0`.

Family leg (`e2e-selftest.log`, canonical `naturesaura-e2e/e2e-selftest-family.log`), attempt 3:

```
FAIL: the filled container (selftest: must fail) is 1000, expected 401000
EXIT:1
```

The inversion is accepted only by the template's `(selftest: must fail)` marker; attempts 1 and 2
ended `EXIT:1` on unrelated pre-existing races (`FAIL: the emptied source cell became decayed leaves
within the poll window is minecraft:air, expected naturesaura:decayed_leaves`; `FAIL: the inside wolf
never gained the player as anger target within 80 polls`) and were retried, as designed.

### Attempts

| run | outcome |
|---|---|
| `50022736318` | ladder green (107 tests, fmt/clippy EXIT:0); default e2e flaked at AD (`FAIL: the spot cell chained through netherrack to soul soil in the same second … is naturesaura:nether_grass, expected minecraft:soul_soil`) |
| `50034934716` | **default `PASS` + `EXIT:0`; family `SELFTEST=altar-fill` `FAIL` + `EXIT:1` (accepted, attempt 3)** |

The AD race was the recorded residual read-timing race (0.2.29 top-up 2 left it "recorded, not
changed"): the spot cell's chain was read from one 5-tick snapshot taken beside the off-spot read.
`tools/e2e.sh` now polls that cell to its deterministic terminal `soul soil` (bounded 24 x 5 ticks)
instead of trusting the snapshot; the assertion's value is unchanged.

### Delivery (0.2.30)

`ports/naturesaura/naturesaura.hmod`: **159,278 B**, SHA-256
`06ca777c879686ff911cf1ae86c4ded38fba07584ca405035eb6f9d05abb26ba`, 148 entries, no packed
`Cargo.lock`. Two `rm -f Cargo.lock && cargo horizon-mod build` runs of the final tree (after the README refresh the package packs) were `cmp`-identical (`altarfill-build-final-{1,2}.log`);
`cargo horizon-mod check naturesaura.hmod` printed `naturesaura 0.2.30 (native-mod, format
native-1/7ec3f5b…/e59da90…, for 26.3)', 159278 bytes, the digest above; `cargo horizon-mod fits
naturesaura.hmod --build 7ec3f5b` answered `7ec3f5b  made for`; `verify-sdk-package.py` is 1/1.

Changelog for the PR append: the nature's altar now fills an aura-container item in its slot from
its own 500,000-aura container, 1,000 aura a tick, exactly as upstream's `IAuraContainer` branch
does: a carried aura cache takes its full 400,000 capacity and the altar keeps the 1,000 that did
not fit. Proven in game in phase AI (container 401,000 -> 1,000 at a drained area), with a
`SELFTEST=altar-fill` inversion.

### Coverage moved by this slice

| Family | In 0.2.30 | Status | Proof |
|---|---|---|---|
| altar aura-container fill branch (`BlockEntityNatureAltar.tick`, `IAuraContainer`) | `fill_container`, 1000/tick into the slot's `aura_cache`, recipe branch skipped | **tested** | 3 unit tests; phase AI: container 401,000 -> 1,000 (cache full at 400,000) at area -210,800; `SELFTEST=altar-fill` inverts it |
| grass-die bush branch | — | **blocked(no-faithful-bush-target-set)** | re-checked at `7ec3f5b`: 0 `BushBlock` hits in the SDK |
| animal effect — breed branch | — | **blocked(no-set-in-love-handle)** | re-checked: no `set_in_love` in the SDK |
| retrieval by hitting the inhibitor | implemented | **blocked(no-player-attack-targeting-for-general-entities)** | re-checked: `attack_entity` hook exists, ctl attacks mobs only |
| everything from slices 1-5 and the effect/generator/powder/animal/ore/nether-grass/leaves slices | unchanged code paths | **tested (unchanged)** | phases A-AH green in the same default run; 107 unit tests |

Visual: headless (tools/e2e.sh launches --offscreen but the harness does not support frame capture: it contains no ctl screenshot call, so no image exists to inspect; every assertion is a parsed ctl value), no frames, no visual claim
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the remaining aura-container item half: `ItemAuraCache`'s shift-recharge
  `inventoryTick` (recharge another held container from the cache while sneaking), from
  `FINDINGS.md` §3.1's aura-container gap; `aura_bottle` and `aura_trove` stay out until their
  items are carried (`aura_trove` is `blocked(no-carried-naturesaura:aura_trove)`).
- **Why it fits:** `deep` tier logic shape on the landed `naturesaura:aura_data` component: one
  pure rule plus one inventory-tick hook, no new block, item or API.
- **In-game assertion:** give an aura cache with `aura_data` and a second container item, sneak,
  tick, and assert the cache's parsed `aura_amount` fell by exactly what the other container
  gained (read through `data get entity … Inventory[{Slot:Nb}]`); a non-sneaking control must move
  nothing. A `SELFTEST=<name>` leg inverts the stored amount to `EXIT:1`. Re-read
  `ItemAuraCache.inventoryTick` and the recharge capability at tag `41.10` before writing the
  brief; the three blocked families stay re-checked at every pin.


## Slice: the aura cache's shift-recharge inventory tick (0.2.31, 2026-12-17)

**Version 0.2.31.** Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher `0.2.110`, for 26.3. Product slice:
the aura-container item half the port still lacked, `ItemAuraCache.inventoryTick` (the
shift-held recharge), plus one carried companion item it needs as a target.

### The blocked families, re-checked at `7ec3f5b` first

The previous `## Next slice` ordered this before other work. Full greps in
`ports/_shared/evidence/naturesaura/blocked-recheck-7ec3f5b.log`.

| Family | Symbol searched at `7ec3f5b` | Verdict |
|---|---|---|
| grass-die bush branch | `BushBlock` across the SDK crates: **0 hits**; the only block classifiers are `block_in_tag` (`host/tags.rs:21`) and the `block_state_*` reads | **`blocked(no-faithful-bush-target-set)`** unchanged |
| animal effect, breed branch | `set_in_love`/`in_love`: only `piglin_loved` documentation; `host/mobs.rs` has no love/breed setter | **`blocked(no-set-in-love-handle)`** unchanged |
| retrieval by hitting the inhibitor | the mod hook exists (`hooks/attack_entity.rs`) and the port implements the retrieval; `ctl attack [ID]` is documented for mobs only ("Mobs have an id for look-at entity and attack", `horizon-ctl/commands.rs:413`) | **`blocked(no-player-attack-targeting-for-general-entities)`** unchanged (harness, not the mod API) |

### The family: upstream semantics, read at tag 41.10 first

`ItemAuraCache.inventoryTick` (`src/main/java/de/ellpeck/naturesaura/items/ItemAuraCache.java`
at `70b93d37…`): server side, for a player, while `isShiftKeyDown`:

```java
var container = stackIn.getCapability(AURA_CONTAINER_ITEM_CAPABILITY);
if (container == null || container.getStoredAura() <= 0) return;
for (var i = 0; i < player.getInventory().getContainerSize(); i++) {
    var stack = player.getInventory().getItem(i);
    var recharge = stack.getCapability(AURA_RECHARGE_CAPABILITY);
    if (recharge != null) {
        if (recharge.rechargeFromContainer(container, itemSlot, i, player.getInventory().selected == i))
            break;
    }
    // the aura_mending enchantment branch is commented out upstream
}
```

`AURA_RECHARGE_CAPABILITY` is registered (`ModRegistry.registerCapabilities`) only on the
mod's own `ItemArmor` subclasses (`Helper.makeRechargeProvider(false)`) and its
axe/pickaxe/shovel/hoe/sword subclasses (`makeRechargeProvider(true)`).
`makeRechargeProvider(needsSelected)` answers only when `isSelected || !needsSelected` and
then calls `Helper.rechargeAuraItem(stack, container, 300)`: a target with damage > 0 and a
cache holding the whole 300 loses one damage point and the cache exactly 300; the scan
breaks after one success per tick.

**The brief's wording was corrected by the artefact:** the recharge target is not a second
aura container (no container implements `IAuraRecharge`); it is the mod's own armour (any
inventory slot) or tool (selected slot only). The in-game assertion therefore uses a damaged
carried mod tool, and the assertion is the exact relation: the cache falls by 300 for every
damage point repaired. The port carried no rechargeable item, so this slice carries
`naturesaura:infused_iron_pickaxe` (jar model/texture, generated 26.3 item definition,
`minecraft:iron_pickaxe` template declaration, creative tab; its recipe needs the uncarried
`naturesaura:ancient_stick`, so no recipe is carried).

### Red, then green (hosted)

Red, hosted (`unit.log`, run `50080623278` on `backend=github`): the new tests did not
compile against the absent API -

```
error[E0425]: cannot find value `CACHE_RECHARGE_COST` in this scope
error[E0422]: cannot find struct, variant or union type `RechargeTarget` in this scope
error[E0422]: cannot find struct, variant or union type `CacheRepair` in this scope
error: could not compile `naturesaura` (lib test) due to 31 previous errors
EXIT:101
```

(An earlier red attempt, run `50071654942` on `bp-ubuntu-latest-x64-2x`, failed at `fmt` because
the test was not yet rustfmt-clean at push time; kept as an attempt, not the red.)

Green, hosted (run `50099235380`): `unit.log` `running 110 tests` / `test result: ok. 110
passed; 0 failed` (107 before + the three new), `fmt.log` `EXIT:0`, `clippy.log` `EXIT:0`.

### The change

- `src/runtime.rs`: `CACHE_RECHARGE_COST = 300`, `RechargeTarget { slot, damage,
  needs_selected }`, `CacheRepair { stored_after, damage_after }`, `recharge_rule(item_id)`
  (the carried capacity table: `infused_iron_pickaxe` answers `Some(true)`; every other id
  `None`), `cache_repair(stored, target, selected_slot)` and `cache_repair_pick(stored,
  targets, selected_slot)` (the first answering target - upstream's `break`).
- `src/lib.rs`: `AuraCachePart` (`ItemPart`) registered on the `naturesaura:aura_cache` item
  key: sneak gate (`is_crouching`), stored gate, slot-ordered scan of `inventory_slots`, then
  one `host.transaction` that writes the repaired target slot (`set_inventory_slot`) and the
  drained cache stack (`ItemPlace::PlayerSlot` + `edit`), so a refused cache write aborts the
  repair too.
- `tools/assemble_content.py`: `infused_iron_pickaxe` carried (model, texture, item
  definition, declaration, tab); the content tree regenerated from the kept jar.
- `horizon-mod.toml` / `Cargo.toml`: 0.2.30 -> 0.2.31, the description gains the cache's
  shift-recharge sentence.

### In-game proof (run `50099235380`, phase AJ, phases A-AI green in the same run)

Branch `test/github-actions-naturesaura` @ `ae02a8c2e7b24d324f99023cc6367f78f0329cf1`,
`ROUTE_DECISION backend=github kind=full` (route rationale: *GH queued: active 45 >= limit 20;
Cloudflare ineligible (platform boundary); Sengi at capacity (active 9/8); Groundbox at
capacity (active 5/4); BuildPulse fifth unavailable (API status probe failed (HTTP 401));
CircleCI token invalid/suspended*), dispatched `workflow_dispatch` with `selftest_name=cache-item`,
conclusion **success**.

Verbatim from the default leg (`e2e-human.log`, canonical `naturesaura-e2e/e2e-launcher.log`):

```
  data get entity player Inventory[{Slot:3b}]: ... {components: {"naturesaura:aura_data": {aura_amount: 600}}, count: 1, Slot: 3b, id: "naturesaura:aura_cache"}
  data get entity player Inventory[{Slot:5b}]: ... {components: {"minecraft:damage": 10}, count: 1, Slot: 5b, id: "naturesaura:infused_iron_pickaxe"}
  data get entity player Inventory[{Slot:3b}]: ... {components: {"naturesaura:aura_data": {aura_amount: 600}}, count: 1, Slot: 3b, id: "naturesaura:aura_cache"}
  data get entity player Inventory[{Slot:5b}]: ... {components: {"minecraft:damage": 10}, count: 1, Slot: 5b, id: "naturesaura:infused_iron_pickaxe"}
  data get entity player Inventory[{Slot:3b}]: ... {components: {"naturesaura:aura_data": {aura_amount: 0}}, count: 1, Slot: 3b, id: "naturesaura:aura_cache"}
  data get entity player Inventory[{Slot:5b}]: ... {components: {"minecraft:damage": 8}, count: 1, Slot: 5b, id: "naturesaura:infused_iron_pickaxe"}
  data get entity player Inventory[{Slot:3b}]: ... {components: {"naturesaura:aura_data": {aura_amount: 600}}, count: 1, Slot: 3b, id: "naturesaura:aura_cache"}
  data get entity player Inventory[{Slot:5b}]: ... {components: {"minecraft:damage": 10}, count: 1, Slot: 5b, id: "naturesaura:infused_iron_pickaxe"}
  cache 600 -> 0 and pickaxe damage 10 -> 8 over the sneaking window (300 paid per repaired point), while the unselected tool kept damage 10 and the cache 600, and the released shift key moved nothing: ItemAuraCache.inventoryTick as upstream
```

i.e. released shift: 600/10 unchanged; held shift with the tool selected: 600 -> 0 and damage
10 -> 8 (two repairs, exactly 300 each); held shift with the cache selected instead: 600/10
unchanged.

Family leg (`e2e-selftest.log`, canonical `naturesaura-e2e/e2e-selftest-family.log`), accepted
only by the template's `(selftest: must fail)` marker:

```
FAIL: the repaired tool (selftest: must fail) is 8, expected 10
EXIT:1
```

### Attempts

| run | backend | outcome |
|---|---|---|
| `50067635331` | buildpulse | cancelled by the orchestrator: the requested `bp-ubuntu-24-x64-4x` label is not configured |
| `50071654942` | buildpulse (`bp-ubuntu-latest-x64-2x`) | ladder failed at `fmt` (the red test was not rustfmt-clean yet); e2e flaked at the ore-nether partner spot |
| `50080623278` | github | **the red**: fmt green, `unit.log` `EXIT:101` (31 missing-symbol errors) |
| `50087214883` | github | ladder green (110 tests, package deployed), e2e failed at AJ: the damage parse missed the reply's escaped quotes (`\"minecraft:damage\": 10`) - harness bug, fixed |
| `50099235380` | github | **default `PASS` + `EXIT:0`; family `SELFTEST=cache-item` `FAIL` + `EXIT:1` (accepted)** |

### Delivery (0.2.31)

`ports/naturesaura/naturesaura.hmod`: **163,765 B**, SHA-256
`98bda9c41c1f6bd073afdfd57d13dba4653239b4ee6bea1ba70f8e1bb17fd8f2`, 148 entries, no packed
`Cargo.lock`; deployed by `gh-slice.sh mirror` from the hosted `hmod-package-50099235380`
artifact (`package-manifest.txt`: `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`,
`SDK_PIN=7ec3f5b…`; `package-check.log` and `package-fits.log` mirrored).

Changelog for the PR append: while a player sneaks, an aura cache they carry now repairs one
carried Botanist's item (the armour in any slot, the tools only in the selected slot) by one
damage point for exactly 300 aura, once a tick, exactly as upstream's
`ItemAuraCache.inventoryTick` and `Helper.rechargeAuraItem` do; the Botanist's Pickaxe is
carried as the target. Proven in game in phase AJ: with shift released nothing moved; with
shift held and the tool selected the cache went 600 -> 0 while damage went 10 -> 8; with the
cache selected instead the tool kept 10 and the cache 600. `SELFTEST=cache-item` inverts it.

### Coverage moved by this slice

| Family | In 0.2.30 | Status | Proof |
|---|---|---|---|
| aura cache's shift-recharge inventory tick (`ItemAuraCache.inventoryTick`, `Helper.makeRechargeProvider`/`rechargeAuraItem`) | not ported | **tested** | 3 unit tests (armour always / tool selected / first target / cost floor); phase AJ: 600/10 -> 0/8 while sneaking with the tool selected, untouched with shift released and with the tool unselected; `SELFTEST=cache-item` inverts it |
| carried `aura_cache` item and recipe | tested (0.2.19) | **tested (unchanged)** | phase H/X green in the same run |
| aura cache's trinket render and durability bar | not ported | **not ported** | client renderer / bar surface not in this slice (`ItemAuraCache`'s own client half) |
| `aura_trove` half | blocked(no-carried-naturesaura:aura_trove) | **blocked** | unchanged |
| grass-die bush branch | blocked(no-faithful-bush-target-set) | **blocked** | re-checked at `7ec3f5b`: 0 `BushBlock` hits |
| animal effect — breed branch | blocked(no-set-in-love-handle) | **blocked** | re-checked: no love setter in the SDK |
| retrieval by hitting the inhibitor | blocked(no-player-attack-targeting-for-general-entities) | **blocked** | re-checked: ctl attacks mobs only |
| everything from slices 1-5 and the effect/generator/powder/animal/ore/nether-grass/leaves/altar slices | unchanged code paths | **tested (unchanged)** | phases A-AI green in the same default run; 110 unit tests |

Visual: headless (tools/e2e.sh launches --offscreen but the harness does not support frame capture: it contains no ctl screenshot call, so no image exists to inspect; every assertion is a parsed ctl value), no frames, no visual claim
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried for the acceptance run (earlier infra attempts on buildpulse: 50067635331 cancelled - unconfigured 4x runner label; 50071654942 red on bp-ubuntu-latest-x64-2x)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the altar's catalyst recipes - the 31 altar recipes that match a
  catalyst block against the four non-gold pillars at `altar ± (2, 0, ±2)`,
  carrying the two catalyst blocks (`crushing_catalyst`, `conversion_catalyst`)
  they name. Gap line, verbatim from `FINDINGS.md` §3.1: *"The other 33 altar
  recipes (31 with a catalyst, 2 that produce an item with components): the
  catalyst blocks (`crushing_catalyst`, `conversion_catalyst`) and the
  item-component outputs are a later slice."*
- **Why it fits:** `deep` tier logic on the already-proven altar (multiblock,
  container, recipe table, click): one more pure matching rule plus carried
  blocks - no new hook and no new API. It also moves the altar's last core
  behaviour (its recipes) from three to the full set.
- **In-game assertion:** a complete altar with a `crushing_catalyst` at one of
  the four pillar positions and a catalyst-gated recipe's input in its slot
  produces the recipe's output after its time (parsed slot id), the altar's
  container falling by exactly the recipe's aura; the same recipe with a plain
  stone in the catalyst position ticks without producing anything, and the
  output's aura is conserved (`/naturesaura altar` reads before and after).
  A `SELFTEST=altar-catalyst` leg inverts the output assertion to `EXIT:1`.
  Re-read `BlockEntityNatureAltar.tick`'s catalyst lookup and the jar's
  catalyst recipes at tag `41.10` before writing the brief; the three blocked
  families stay re-checked at every pin.

## Slice: the altar's catalyst recipes (0.2.32, 2026-12-17)

### The blocked families, re-checked at `7ec3f5b` first

Fresh greps in `ports/_shared/sdk/7ec3f5b/crates/` (recorded in
`ports/_shared/evidence/naturesaura/blocked-recheck-0.2.32.log`): no `BushBlock`
(grass-die bush branch stays `blocked(no-faithful-bush-target-set)`), no love
setter (animal breed branch stays `blocked(no-set-in-love-handle)`), and no
local-player attack targeting for general entities (inhibitor retrieval stays
`blocked(no-player-attack-targeting-for-general-entities)`). No family changed
state at this pin.

### The family: upstream semantics, read at tag 41.10 first

`BlockEntityNatureAltar.tick` refreshes four catalyst stacks every 40 ticks from
the blocks at `worldPosition.offset(x, 1, z)`, x/z in {-2, 2} — one above the
multiblock's four lower gold brick pillars (the pattern's `M` at ±(2, 0, ±2)).
`getRecipeForInput` walks the altar recipes and answers the first whose input
matches and whose catalyst is either empty or equal to one of the four stacks.
The in-progress check each tick tests only the input, so removing a catalyst
mid-run does not stop it. Re-read at the gate from
`raw.githubusercontent.com/Ellpeck/NaturesAura/41.10/.../BlockEntityNatureAltar.java`
and from the kept jar (`ports/_shared/licence-cache/NaturesAura-41.10.jar`):
36 altar recipes, 31 with a catalyst (28 crushing, 3 conversion; `breath`'s
input is a component predicate on the end aura bottle, `gold_powder`'s input
`gold_leaf` is not carried, `water` outputs a bare potion).

### Red, then green (hosted)

Red first, on `test/github-actions-naturesaura` @ `9fccc6d`: the new pure-rule
tests were added to `src/runtime.rs` and nothing else, and run `50152840103`'s
`unit.log` ended `EXIT:101` with 41 errors
(`cannot find value CRUSHING_CATALYST`, `cannot find struct AltarInput`,
`cannot find value ALTAR_CATALYST_OFFSETS`, `E0061` on `altar_recipe`/`step`,
`E0609` on the missing `catalyst` field). Then the implementation, below.

### The change

- `src/runtime.rs`: `CRUSHING_CATALYST`/`CONVERSION_CATALYST`,
  `ALTAR_CATALYST_OFFSETS` (the four cells, cross-checked in a test against the
  multiblock's gold positions), `AltarInput` (item id + optional aura-bottle
  type), `AltarRecipe.input_aura_type` and `.catalyst`, the table grown from 3
  to 34 entries (the carried three keep indices 0-2, the 31 jar catalyst
  recipes follow in the jar's file order), `input_matches`, the
  catalyst-aware `altar_recipe`, and `Altar::step` now returning the completed
  recipe's index (the duplicate `minecraft:soul_soil` inputs make a by-input
  re-lookup ambiguous).
- `src/lib.rs`: `altar_catalysts` reads the four cells; the tick passes
  `AltarInput` + catalysts (only when a recipe could start) and uses the
  returned index for its output key; the click's insert/take gates
  (`canInsert`/`canExtract`) are catalyst-aware; `RECIPE_COUNT` 3 -> 34.
- `tools/assemble_content.py`: `crushing_catalyst`, `conversion_catalyst`
  carried (block + item, blockstate, models, textures, loot table, pickaxe tag)
  and `gold_powder` as an item (its recipe output key must resolve; its
  `gold_leaf` input is not carried, so the recipe cannot run yet). Their
  tree-ritual crafting recipes are not carried (they need uncarried
  `token_anger`/`sky_ingot`/...). The tree is regenerated from the kept jar.
- `horizon-mod.toml` / `Cargo.toml`: 0.2.31 -> 0.2.32, description extended.

### In-game proof (run `50165699730`, phase AK, phases A-AJ green in the same run)

Branch `test/github-actions-naturesaura` @ `bcb504b1b2a73f114463f3a2b39fd0ad2934bb02`,
`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (route
rationale: *GH queued: active 59 >= limit 20; Cloudflare ineligible (platform
boundary); Sengi at capacity; Groundbox at capacity; BuildPulse unavailable;
CircleCI token invalid/suspended*), `workflow_dispatch` with
`selftest_name=altar-catalyst`, conclusion **success**; 118 unit tests.

Verbatim from the default leg (`e2e-human.log`, phase AK; the altar is at
3880, 200, 40 over a drained area, its own container set to 100,000 before each
leg):

```
  Nature's Altar at 3880, 200, 40: complete=1 aura=99175/500000 timer=11 recipe=minecraft:bone slot=minecraft:bone x1 area=-210200
  Nature's Altar at 3880, 200, 40: complete=1 aura=97000/500000 timer=0 recipe=none slot=minecraft:bone_meal x6 area=-210200
  Nature's Altar at 3880, 200, 40: complete=1 aura=98900/500000 timer=11 recipe=minecraft:apple slot=minecraft:apple x1 area=-210200
  Nature's Altar at 3880, 200, 40: complete=1 aura=95000/500000 timer=0 recipe=none slot=minecraft:egg x1 area=-210200
  Nature's Altar at 3880, 200, 40: complete=1 aura=100000/500000 timer=0 recipe=none slot=minecraft:bone x1 area=-210200
  Nature's Altar at 3880, 200, 40: complete=1 aura=100000/500000 timer=0 recipe=none slot=minecraft:bone x1 area=-210200
  altar at 3880,200,40: crushing catalyst made bone -> bone meal x6 for 3,000 aura, conversion catalyst made apple -> egg for 5,000, plain stone left the bone and the 100,000-aura container untouched: BlockEntityNatureAltar.getRecipeForInput as upstream
```

i.e. a crushing catalyst on one lower gold pillar turned bone into six bone
meal for exactly 3,000 aura (100,000 -> 97,000), a conversion catalyst turned
an apple into an egg for exactly 5,000 (100,000 -> 95,000), and plain stone on
every cell left the bone and the container at 100,000 through the same window.

Family leg (`e2e-selftest.log`), accepted only by the template's
`(selftest: must fail)` marker:

```
FAIL: the crushing output (selftest: must fail) is minecraft:bone_meal x6, expected minecraft:bone x1
EXIT:1
```

### Attempts

| run | backend | outcome |
|---|---|---|
| `50150857204` | github | fmt failed on the new test code (one long line) |
| `50152840103` | github | **the red**: fmt green, `unit.log` `EXIT:101` (41 missing-symbol errors) |
| `50155229081` | github | fmt failed again: two array/macro layouts that rustfmt keeps multiline were collapsed by hand |
| `50163921876` | github | fmt green; unit failed: a duplicated test name (`E0428`) and `[None; 4]` over `Option<String>` (`E0277`, not `Copy`) |
| `50165699730` | github | **default `PASS` + `EXIT:0`; family `SELFTEST=altar-catalyst` `FAIL` + `EXIT:1` (accepted)** |
| `50192950337` | github | **the delivered package**: same two verdicts on the branch with the refreshed README; `hmod-package-50192950337` is 172,523 B `972f1bf9…` |

### Delivery (0.2.32)

`ports/naturesaura/naturesaura.hmod`: **172,523 B**, SHA-256
`972f1bf928bfc7a997a28678301f4691b961495384607ec10dc39fe7ec93968e`, deployed by
`gh-slice.sh mirror` from the hosted `hmod-package-50192950337` artifact
(`package-manifest.txt`: `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`,
`SDK_PIN=7ec3f5b…`; `package-check.log` and `package-fits.log` mirrored).
The first fully green run `50165699730` built 172,308 B
(`bab3649a…7dfd81`) before the README was refreshed; since the README is packed
into the `.hmod`, the final package was rebuilt hosted from the updated branch
(`50192950337`, the same code, default `PASS` + `EXIT:0` and family
`SELFTEST=altar-catalyst` `FAIL` + `EXIT:1`) and is the delivered one.
`verify-sdk-package.py naturesaura` → 1/1 package(s) verified.

Changelog for the PR append: the altar now reads the block on top of each of
its four lower gold pillars and admits the jar's 31 catalyst recipes when the
matching catalyst stands there: a crushing catalyst crushes (bone -> six bone
meal, 3,000 aura over 40 ticks; glowstone, blaze rods, sugar cane, ...), a
conversion catalyst converts (apple -> egg, charcoal -> coal, soul soil ->
ghast tear, ...), each recipe paying exactly its aura. The two catalyst blocks
and gold powder are carried as content; plain blocks on the pillars admit
nothing, a running recipe is not stopped by removing its catalyst, and the
right-click insert/take follow the same catalyst-aware rule. Proven in game in
phase AK with both catalyst types and a plain-stone control; `SELFTEST=altar-catalyst`
inverts it.

### Coverage moved by this slice

| Family | In 0.2.31 | Status | Proof |
|---|---|---|---|
| altar catalyst matching + the 31 catalyst recipes | not ported | **tested** | 8 unit tests (catalyst needed / any pillar / first match / run survives catalyst removal / exact spend / breath component gate / 31 carried catalysts / cells over the gold pillars); phase AK: bone -> bone meal x6 for 3,000 and apple -> egg for 5,000 with the matching catalysts, nothing with plain stone; `SELFTEST=altar-catalyst` inverts it |
| both catalyst blocks and gold powder as content | not carried | **tested** | phase H: given and read back (20 items), placed and read back (13 blocks), both drop themselves in phase I; no tree-ritual recipe carried |
| the altar's 2 block-output recipes (`infused_iron_block`, `tainted_gold_block`) | not ported | **not ported** | outputs are block items with components; next slice |
| `breath` altar recipe | not ported | **carried, unreachable** | its input is `naturesaura:aura_bottle` with the end type; the bottle is not carried and the port cannot read its component, so the table row never matches |
| `gold_powder` altar recipe | not ported | **carried, unreachable** | its `gold_leaf` input is not carried; `gold_powder` is carried so the output key resolves |
| everything from slices 1-5 and the effect/generator/powder/animal/ore/nether-grass/leaves/altar/cache slices | unchanged code paths | **tested (unchanged)** | phases A-AJ green in the same default run; 118 unit tests |

Visual: headless (tools/e2e.sh launches --offscreen but the harness does not support frame capture: it contains no ctl screenshot call, so no image exists to inspect; every assertion is a parsed ctl value), no frames, no visual claim
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried for the acceptance run (earlier infra attempts: 50150857204/50155229081 fmt, 50163921876 unit compile)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the altar's last two recipes - `minecraft:iron_block` ->
  `naturesaura:infused_iron_block` (135,000 aura, 700 ticks) and
  `minecraft:gold_block` -> `naturesaura:tainted_gold_block` (27,000 aura, 2,625
  ticks) - carrying the two block items. Gap line, verbatim from `FINDINGS.md`
  §3.1: *"The other 33 altar recipes (31 with a catalyst, 2 that produce an item
  with components): the catalyst blocks (`crushing_catalyst`, `conversion_catalyst`)
  and the item-component outputs are a later slice."* (the catalyst half is now
  done; the 2 block-output rows remain).
- **Why it fits:** `deep` tier logic on the already-proven altar: two more
  carried blocks and two table rows - no new hook and no new API - and it
  completes the jar's 36-recipe altar table.
- **In-game assertion:** a complete altar over a drained area, its container
  set to a known amount, an iron block in the slot becomes
  `naturesaura:infused_iron_block x1` after 700 ticks with the container
  falling by exactly 135,000; the gold block becomes `naturesaura:tainted_gold_block`
  with 27,000; a plain stone in the slot ticks without producing anything.
  A `SELFTEST=altar-block` leg inverts the output assertion to `EXIT:1`.
  Re-read the two recipe JSONs and `BlockEntityNatureAltar.tick` at tag `41.10`
  before writing the brief; the three blocked families stay re-checked at every
  pin.

## Slice: the altar's last two block recipes (0.2.33, 2026-12-18)

**Version 0.2.33.** Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, for 26.3. Hosted
pipeline only (`gh-slice.sh`/`test-pipeline.yml` on `test/github-actions-naturesaura`);
no local cargo/build/test/e2e ran.

### The blocked families, re-checked at `7ec3f5b` first

Fresh greps in `ports/_shared/sdk/7ec3f5b/crates/` (recorded in
`ports/_shared/evidence/naturesaura/blocked-recheck-0.2.33.log`): **0**
`BushBlock` hits (grass-die bush branch stays
`blocked(no-faithful-bush-target-set)`), **0** `set_in_love` hits (animal
breed branch stays `blocked(no-set-in-love-handle)`), and `ctl attack`
still targets mobs only ("Mobs have an id for look-at entity and attack",
`horizon-ctl/commands.rs:413`), so the inhibitor retrieval stays
`blocked(no-player-attack-targeting-for-general-entities)`. No family
changed state at this pin.

### The family: upstream semantics, read at tag 41.10 first

`data/naturesaura/recipe/altar/{infused_iron_block,tainted_gold_block}.json`
in the kept jar (`NaturesAura-41.10.jar`, SHA-1 `58e4f9a0…`), verbatim:

```json
{"type": "naturesaura:altar", "input": {"item": "minecraft:iron_block"},
 "output": {"id": "naturesaura:infused_iron_block"}, "aura": 135000, "time": 700}
{"type": "naturesaura:altar", "input": {"item": "minecraft:gold_block"},
 "output": {"id": "naturesaura:tainted_gold_block"}, "aura": 27000, "time": 2625}
```

`BlockEntityNatureAltar.tick` (tag `41.10`, fetched raw) spends
`req = Mth.ceil(aura / (double) time)` every tick while the container can pay
it, and completes after `time` ticks by putting `output.copy()` in the slot.
The real spend is therefore **700 x ceil(135000/700) = 700 x 193 = 135,100**
and **2,625 x ceil(27000/2625) = 2,625 x 11 = 28,875** - the rounded totals,
not the recipes' declared aura (the same over-spend the earlier altar
sections record). The two outputs are plain block items: their JSON carries
no `components` key, so the original gap line's "item with components"
over-described them; the altar puts the block item in the slot.

The two blocks are `ModRegistry.java:108,144`: `new BlockImpl("infused_iron_block",
Block.Properties.of().sound(SoundType.METAL).strength(3F))` (and the same for
`tainted_gold_block`) - plain full cubes with metal sounds and no
correct-tool-for-drops. Both are in the jar's `mineable/pickaxe` tag;
`infused_iron_block` is also in `c:storage_blocks` (not carried: nothing in
this port reads it). Their crafting recipes (9 infused iron / 9 tainted gold
-> block) are not carried: this slice delivers them as altar outputs, and a
carried recipe would need its own in-game craft leg.

### Red, then green (hosted)

Red, hosted: run **`50273711297`** (`test-pipeline`, backend groundbox,
conclusion failure). `unit.log` ends `EXIT:101`:

```
test runtime::tests::a_block_recipe_costs_its_aura_rounded_up_per_tick ... FAILED
test runtime::tests::a_block_recipe_spends_its_rounded_total_over_its_time ... FAILED
test runtime::tests::the_altar_table_completes_with_the_two_block_recipes ... FAILED
...
minecraft:iron_block has no altar recipe
the iron block recipe never finished
test result: FAILED. 118 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out
```

Exactly the three new tests fail, each for its expected reason; the e2e job
was skipped by the `needs: ladder` gate. An earlier attempt
(`50272767065`) failed at `fmt --check` on the new test code and is kept as
an attempt, not the red.

Green, hosted: run **`50301644199`** (`test-pipeline`, backend github, override
`--backend` because the queue routed groundbox and its 60-minute per-job cap
cannot hold the e2e): ladder green - `unit.log` **121 passed, 0 failed**
(118 + the three new), `fmt.log`/`clippy.log` `EXIT:0` - package built twice
`BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, and the default e2e
`PASS:` + `EXIT:0` with phase AL green (the AL line below). The generic
inversion (`SELFTEST=1`) ended `FAIL` + `EXIT:1` in the same run.

Family inversion, hosted: run **`50310010289`** (`test-pipeline altar-block`,
`selftest_name=altar-block`, backend github, conclusion success): the default
leg is `PASS:` + `EXIT:0` again, and the inverted leg is accepted only by the
template's `(selftest: must fail)` marker:

```
FAIL: the iron-block output (selftest: must fail) is naturesaura:infused_iron_block x1, expected minecraft:iron_block x1
EXIT:1
```

### The change

- `src/runtime.rs`: the two `AltarRecipe` rows appended at indices 34
  (`iron_block` -> `infused_iron_block`, 135,000 aura, 700 ticks) and 35
  (`gold_block` -> `tainted_gold_block`, 27,000, 2,625), no catalyst; the
  table is `[AltarRecipe; 36]`. Appended last so a saved `recipe` index
  keeps its meaning.
- `src/lib.rs`: `RECIPE_COUNT` 34 -> 36 (the registration assert follows
  the table).
- `tools/assemble_content.py`: `infused_iron_block` and `tainted_gold_block`
  in `BLOCKS` (blockstate, block/item models, textures, item definition,
  loot table, creative tab), their declarations (`minecraft:iron_block`
  template, hardness/resistance 3, metal sounds, `requires_tool: false` as
  upstream sets no correct-tool) and the jar's pickaxe-tag entries. The tree
  was regenerated from the kept jar (`data_shape.py` green on tree and
  package, 18 recipe/loot files).
- `horizon-mod.toml` / `Cargo.toml`: 0.2.32 -> 0.2.33, the description
  updated (all 36 altar recipes).
- `tools/e2e.sh`: phase AL, the `SELFTEST=altar-block` inversion, the H/I
  rows for the two blocks, and the arena floor/air fill extended from AX+20
  to AX+28 (the H row now reaches AX+26).

### In-game proof (phase AL, phases A-AK green in the same run)

The altar at (3980, 200, 40) over an area held at exactly -200,000 by three
-400,000 spots (each below spread's 500,000 floor, no rich spot within
balance's radius), its own container set for each leg. Verbatim from the
family run's default leg:

```
  Nature's Aura at 3980, 200, 40 (radius 20): area=-200000 base=1000000 spots=-1200000 count=3
  Aura spot at 3980, 200, 40: -400000
  Aura spot at 3984, 200, 40: -400000
  Aura spot at 3980, 200, 44: -400000
  Nature's Altar at 3980, 200, 40: complete=1 aura=197877/500000 timer=11 recipe=minecraft:iron_block slot=minecraft:iron_block x1 area=-200000
  Nature's Altar at 3980, 200, 40: complete=1 aura=64900/500000 timer=0 recipe=none slot=naturesaura:infused_iron_block x1 area=-200000
  altar at 3980,200,40: iron block -> naturesaura:infused_iron_block x1 with the 200,000-aura container at 64900 (700 x 193 = 135,100), gold block -> naturesaura:tainted_gold_block x1 (2,625 x 11 = 28,875, container 100,000 -> 71125), and dirt left the 50,000-aura container untouched: BlockEntityNatureAltar.tick as upstream
```

Iron: 200,000 -> 64,900 (exactly 700 x 193). Gold: 100,000 -> 71,125
(exactly 2,625 x 11). Control: dirt (no recipe; plain stone would have run
the stone -> infused stone row) left 50,000 untouched over the same kind of
window. Attempts kept before the accepted runs (each on the same product
bytes, harness fixes only, no asserted value weakened): `50274942592`
(phase I fell off the arena floor at the new AX+24 block - floor extended),
`50276859184` (the altar pulled from the still-positive area before the
drains were set - drains now run before the altar is placed),
`50290411958` (a pre-existing phase-AC read race, rerun unchanged),
`50295501582` (a before-run container read raced the started recipe -
removed; the exact after-value is the assertion).

### Delivery (0.2.33)

`ports/naturesaura/naturesaura.hmod`: **180,181 B**, SHA-256
`f987431f08ff87abda9a8b0cb873ad05e7140f47e370ed7fa8494999c6f9a356`, 184
entries, no packed `Cargo.lock`; deployed by `gh-slice.sh mirror` from the
hosted `hmod-package-<runid>` artifact (`package-manifest.txt`:
`BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=7ec3f5b…`);
`cargo horizon-mod check` printed `naturesaura 0.2.33 (native-mod, format
native-1/7ec3f5b…/e59da90…, for 26.3)` and `fits` answered `7ec3f5b  made
for`; the native game build was `native-7ec3f5b-467744442431`.

Changelog for the PR append: the altar's two block-output recipes now run -
an iron block becomes an infused iron block (135,000 aura over 700 ticks)
and a gold block a tainted gold block (27,000 over 2,625), spending
ceil(aura/time) a tick, so the container falls by exactly 135,100 and
28,875; the two metal blocks (with their items and loot) are carried. The
altar's 36-recipe table is complete. Proven in game in phase AL (iron
200,000 -> 64,900 and gold 100,000 -> 71,125 with the outputs in the slot,
dirt control untouched), with a `SELFTEST=altar-block` inversion.

### Coverage moved by this slice

| Family | In 0.2.33 | Status | Proof |
|---|---|---|---|
| the altar's 2 block-output recipes | 2 rows (indices 34, 35); the table is the jar's 36 | **tested** | 3 unit tests (the rows and their values, aura_per_tick 193/11, one full 700-tick run spending 135,100); phase AL: iron block -> `naturesaura:infused_iron_block x1` at container 64,900, gold block -> `naturesaura:tainted_gold_block x1` at 71,125, dirt control at 50,000 untouched; `SELFTEST=altar-block` inverts the iron output |
| carried `infused_iron_block`, `tainted_gold_block` blocks, items and loot tables | declarations (`minecraft:iron_block` template, 3/3, metal sounds, no correct-tool), blockstates/models/textures, item definitions, loot, pickaxe tag, creative tab | **tested** | phase H (22 items given and read back, 15 blocks placed and read back), phase I (both drop themselves beside the vanilla differential) |
| `c:storage_blocks` entry for `infused_iron_block` | — | **not carried** | convention tag with no consumer in this port |
| the two blocks' crafting recipes | — | **not carried** | the altar outputs deliver them; a carried recipe needs its own craft leg |
| `breath` / `gold_powder` altar rows | unchanged | **carried, unreachable** | as 0.2.32 (uncarried input items) |
| everything from slices 1-5 and the effect/generator/powder/animal/ore/nether-grass/leaves/altar/cache slices | unchanged code paths | **tested (unchanged)** | phases A-AK green in the same default run; 121 unit tests |

Visual: headless (tools/e2e.sh launches --offscreen but the harness does not support frame capture: it contains no ctl screenshot call, so no image exists to inspect; every assertion is a parsed ctl value), no frames, no visual claim
CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend tried for the acceptance runs (the queue had routed groundbox, whose free-plan 60-min per-job cap cannot hold the ~2h e2e; the red run 50273711297 did run on groundbox and its ladder is the red evidence)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Duplicate dispatch re-gate (2026-12-19): the altar table is already complete

`var/migration/brief-slice-naturesaura-topup.md` (rewritten 2026-12-18) names the
altar's last two block recipes as this slice's family, but the port delivered
exactly that family in **0.2.33** (the section above): the table is the jar's 36
recipe rows (indices 34/35 - `iron_block` -> `infused_iron_block`, 135,000 aura /
700 ticks; `gold_block` -> `tainted_gold_block`, 27,000 / 2,625), both metal
blocks and their items are carried, and the package is deployed and published.
Nothing of the family remains, so this dispatch made no product change, consumed
no version and left every package byte as delivered.

Gate facts re-read at dispatch (2026-12-19), not assumed:
- `licence-gate.py naturesaura` -> `naturesaura: MIT  status=ported-partial -> dispatchable` (exit 0);
  `dispatch-gate.py naturesaura` -> `licence -> MIT: ok` and `registry -> OURS on main
  (status=ported-partial): publish an Update, never an Add` (exit 0).
- Registry main (`horizon-rust/horizon-mods`, head `44d9c49e`): `mods/naturesaura.toml`'s
  newest record is **0.2.33**, published 2026-12-17, and its changelog is this family;
  `gh pr list --state open` for `submit/naturesaura-*` -> none. The two opened GitLab
  MRs (!1935, !1859, both titled 0.2.5) are stale from the 2026-12-09 migration era and
  carry no current version - not reused, not touched.
- Manifest 0.2.33; delivered `naturesaura.hmod` **180,181 B**, sha256
  `f987431f08ff87abda9a8b0cb873ad05e7140f47e370ed7fa8494999c6f9a356`, matching the hosted
  `package-manifest.txt` (`BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`) of runs
  50301644199 and 50310010289.
- The recorded evidence is intact: **50273711297** red (`118 passed; 3 failed`, exactly the
  three new tests, `EXIT:101`), **50301644199** green (`121 passed`, default `PASS` +
  `EXIT:0`, generic `SELFTEST` `FAIL` + `EXIT:1`), **50310010289** family
  `SELFTEST=altar-block` `FAIL` + `EXIT:1`.
- The two block recipe JSONs were re-read from the kept jar: 36 altar recipe files
  (+ the directory entry), `infused_iron_block` aura 135000 / time 700 and
  `tainted_gold_block` aura 27000 / time 2625 - the rows the port carries.
- The three blocked families were re-grepped at the unchanged pin:
  `ports/_shared/evidence/naturesaura/blocked-recheck-7ec3f5b-2026-12-19.log` (0
  `BushBlock`, 0 `set_in_love`, `ctl attack` still mobs only) - no family changed state.

Visual: headless (no new e2e run: this dispatch re-read the recorded 0.2.33 evidence; tools/e2e.sh launches --offscreen but the harness does not support frame capture - it contains no ctl screenshot call - so no image exists to inspect), no frames, no visual claim
CI: backend=none (no CI dispatch: the family was already delivered and published as 0.2.33; the last acceptance runs were github, ROUTE_DECISION backend=github kind=full override=--backend run=50301644199)
Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** carry `gold_leaf` (item) and make the altar's already-carried
  `gold_powder` row reachable. Gap line, verbatim from the 0.2.33 coverage table:
  *"`gold_powder` altar row | unchanged | carried, unreachable | as 0.2.32 (uncarried input items)"*.
- **Why it fits:** `deep` tier logic on the proven altar and crushing-catalyst
  path: one carried item and one table row, no new hook.
- **In-game assertion:** a complete altar with a crushing catalyst on a gold
  pillar, `gold_leaf` in the slot and the container set: after 20 ticks the slot
  reads `naturesaura:gold_powder x4` with the container down exactly 2,000
  (20 x ceil(2000/20) = 20 x 100); a plain-stone catalyst control leaves both
  untouched; `SELFTEST=altar-goldleaf` inverts the output to `EXIT:1`.

## Slice: the gold_leaf item and the altar's gold_powder row (0.2.34, 2026-12-19)

### The family and the gap line

The 0.2.33 coverage table, verbatim: *"`gold_powder` altar row | unchanged |
carried, unreachable | as 0.2.32 (uncarried input items)"*. The rubble of
`Altar`'s `gold_powder` row (`naturesaura:gold_leaf` + crushing catalyst ->
`naturesaura:gold_powder` x4, 2,000 aura / 20 ticks) has been in
`ALTAR_RECIPES` since 0.2.32 and `gold_powder` has been carried as the output,
but no game could ever put `gold_leaf` in the slot: the item was not carried.
This slice carries it, regenerated from the kept jar like the rest of the
carried half, and proves the row in game.

### The red, hosted - the in-game phase, not a unit test

The row already exists, so a unit test over it is green before and after; the
family's actual gap (a missing registered item) is invisible to the pure rules.
The new unit test `the_gold_powder_recipe_costs_exactly_hundred_a_tick` is
therefore the family-rule pin (input, output, count 4, 2,000/20, 100 a tick,
one 20-tick run spending exactly 2,000), not the red vehicle. The red vehicle
is phase AM: committed with the harness and the test but **without** the
carried item, run `50441240165` (branch @ `51e273d3`, `ROUTE_DECISION
backend=github kind=full override=--backend`) was ladder **success** (122
tests, fmt/clippy `EXIT:0`) and e2e **failure** at AM:

```
  Nature's Altar at 4080, 200, 40: the container holds 10000/500000 aura.
  Unknown item 'naturesaura:gold_leaf'
FAIL: the altar's slot holds naturesaura:gold_leaf is empty, expected naturesaura:gold_leaf x1
EXIT:1
```

Every phase before AM (A-AL) was green in that run; the failure is exactly the
uncarried item. That run's ladder also uploaded an interim package
(179,908 B `3ca530cb…`), which the green run below replaced - the delivered
file is the green one.

### The change

- `tools/assemble_content.py`: `gold_leaf` added to `ITEMS` (its jar model
  `assets/naturesaura/models/item/gold_leaf.json`, its texture, a generated
  `assets/naturesaura/items/gold_leaf.json`, the `horizon/item` declaration
  with the plain-item `minecraft:iron_ingot` template every item here uses,
  and one creative-tab entry). The `gold_powder` comment no longer says its
  input is uncarried.
- Regenerated from the kept jar (SHA-1 checked): exactly four new files plus
  the creative tab changed (`diff -rq` against the before tree); every other
  carried file is byte-identical. `tools/stamp_license.py` re-wrote the licence
  copies the regeneration removes.
- `src/runtime.rs`: the family-rule test above.
- `tools/e2e.sh`: phase AM (the complete altar over a drained area, a
  crushing catalyst on a lower gold pillar, `gold_leaf` in the slot, the
  container set to 10,000: after 20 ticks `naturesaura:gold_powder x4` at
  8,000, i.e. exactly 2,000 spent at 100 a tick; plain stone on every cell then
  leaves the leaf and the 10,000-aura container untouched;
  `SELFTEST=altar-goldleaf` inverts the output), `gold_leaf` in phase H's item
  list, and the AM clause in the PASS line.
- `horizon-mod.toml` / `Cargo.toml`: 0.2.33 -> 0.2.34, manifest description
  extended; `README.md` materials bullet updated.

### In-game proof (run `50459234335`, phase AM, phases A-AL green in the same run)

Branch `test/github-actions-naturesaura` @ `0fd28bd7` (the README-carrying head),
workflow_dispatch with `selftest_name=altar-goldleaf` on `ubuntu-24.04` (the
queue at dispatch routed groundbox fourth; the override is the recorded one -
Groundbox's free-plan 60-min per-job cap cannot hold this e2e). The first
green run, `50451796443` @ `0c4ee247`, proved the same assertions but its
package carried the branch's stale README (prepare does not copy `README.md`
from the port), so the README was committed to the branch and the pipeline
rerun; the delivered facts below are the rerun's. Verbatim from the default
leg:

```
== AM: the altar's gold_powder row - a carried gold leaf crushes into four gold powder ==
  Nature's Altar at 4080, 200, 40: complete=1 aura=8700/500000 timer=13 recipe=naturesaura:gold_leaf slot=naturesaura:gold_leaf x1 area=-210800
  Nature's Altar at 4080, 200, 40: complete=1 aura=8000/500000 timer=0 recipe=none slot=naturesaura:gold_powder x4 area=-210800
  Nature's Altar at 4080, 200, 40: complete=1 aura=10000/500000 timer=0 recipe=none slot=naturesaura:gold_leaf x1 area=-210800
  Nature's Altar at 4080, 200, 40: complete=1 aura=10000/500000 timer=0 recipe=none slot=naturesaura:gold_leaf x1 area=-210800
  altar at 4080,200,40: crushing catalyst made gold leaf -> naturesaura:gold_powder x4 for exactly 2,000 aura (20 x 100, container 10,000 -> 8000), and plain stone left the leaf and the 10,000-aura container untouched: BlockEntityNatureAltar.getRecipeForInput as upstream
```

The run ended `PASS:` + `EXIT:0`. Family leg (`e2e-selftest.log`), accepted
only by the template's `(selftest: must fail)` marker:

```
FAIL: the gold-powder output (selftest: must fail) is naturesaura:gold_powder x4, expected naturesaura:gold_leaf x1
EXIT:1
```

### Attempts

| run | backend | outcome |
|---|---|---|
| `50441240165` | github | **the red**: ladder success (122 tests), e2e failed at AM on the uncarried item |
| `50447272198` | github | default e2e flaked at a pre-existing AH random-tick read race (`the emptied source cell became decayed leaves within the poll window is minecraft:air, expected naturesaura:decayed_leaves`; the same line was retried in the 0.2.30 notes) - rerun unchanged |
| `50451796443` | github | green at `0c4ee247`: 122 tests, fmt/clippy `EXIT:0` (0 warnings), package twice identical, default `PASS` + `EXIT:0`, family `SELFTEST=altar-goldleaf` `FAIL` + `EXIT:1`; superseded because its package carried the branch's stale README |
| `50459234335` | github | **the delivered run** at `0fd28bd7` (README committed to the branch): the same verdicts on the final bytes |

### Delivery (0.2.34)

`ports/naturesaura/naturesaura.hmod`: **182,101 B**, SHA-256
`a53cb0c283d4205f0ce3ce703e03f181bff76aa7ef21cce22e024161bc70c1f0`, 188
entries, no packed `Cargo.lock`; deployed by `gh-slice.sh mirror` from the
hosted `hmod-package-50459234335` artifact (`package-manifest.txt`:
`BUILD1_SHA256=BUILD2_SHA256=a53cb0c2…`, `BUILD_CMP=identical`,
`CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=7ec3f5b…`); `cargo horizon-mod check`
printed `naturesaura 0.2.34 (native-mod, format
native-1/7ec3f5b…/e59da90…, for 26.3)` and `fits` answered `7ec3f5b  made
for`; `verify-sdk-package.py naturesaura` -> 1/1.

Changelog for the PR append: the gold leaf item is carried, so the altar's
gold_powder row runs - a crushing catalyst on a lower gold pillar turns one
gold leaf into four gold powder for exactly 2,000 aura over 20 ticks (100 a
tick) - and plain stone on every catalyst cell leaves the leaf and the
container untouched. Proven in game in phase AM (container 10,000 -> 8,000
with the four powder in the slot), with a `SELFTEST=altar-goldleaf` inversion.

### Coverage moved by this slice

| Family | In 0.2.33 | Status | Proof |
|---|---|---|---|
| the `gold_powder` altar row | carried, unreachable | **tested** | 1 unit test (input/output/count/aura/time and the exact 100-a-tick, 20-tick spend); phase AM: gold leaf -> `naturesaura:gold_powder x4`, container 10,000 -> 8,000, plain-stone control leaves both untouched; `SELFTEST=altar-goldleaf` inverts it |
| the carried `gold_leaf` item | not carried | **tested** | phase H: given and read back (now twenty-three items); model, texture, item definition and declaration regenerated from the jar |
| the `breath` altar row | carried, unreachable | **carried, unreachable** | unchanged: its `naturesaura:aura_bottle` input (with the end aura type) is not carried |
| the `gold_powder` crafting recipe (`gold_leaf` -> 2 powder) and the golden leaves that drop `gold_leaf` | not carried | **not carried** | out of this slice: the altar row is the family; a carried recipe would need its own craft leg |

Cosmetic note: the PASS line still says "all twenty carried items read back"
(stale since before this slice - phase H's list was already 22); the H echo and
the loop are the assertion. Fix at the next harness touch, no run spent on prose.

Visual: headless (tools/e2e.sh launches --offscreen but the harness does not support frame capture: it contains no ctl screenshot call, so no image exists to inspect; every assertion is a parsed ctl value), no frames, no visual claim
CI: backend=github (manual workflow_dispatch on ubuntu-24.04; the queue at dispatch routed groundbox fourth, overridden because Groundbox's free-plan 60-min per-job cap cannot hold this e2e); single backend: no other backend tried
Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the `breath` altar row's input, `naturesaura:aura_bottle` with the
  end aura type, so the carried conversion-catalyst row can run. Gap line,
  verbatim from this slice's coverage table: *"the `breath` altar row | carried,
  unreachable | unchanged: its `naturesaura:aura_bottle` input (with the end
  aura type) is not carried"*. It is a stop unless the bottle's aura-type
  component is expressible: the port's `AltarInput` reads an aura type the
  bottle item would have to carry and the altar would have to read.
- **Why it fits:** `deep` tier logic on the proven altar and the carried
  conversion catalyst: one carried item with a component and one table row, no
  new hook. If the bottle's component cannot be carried or read at this pin,
  record `blocked(<symbol>)` with the grep evidence instead.
- **In-game assertion:** a complete altar over a drained area with a
  conversion catalyst on a lower gold pillar, an end-aura bottle in the slot
  and the container set: after 80 ticks the slot reads
  `minecraft:dragon_breath x1` with the container down exactly 20,000 (80 x
  ceil(20000/80)); an overworld-aura bottle in the same place is left untouched;
  `SELFTEST=altar-breath` inverts the output to `EXIT:1`.

## Slice: the aura bottle and the altar's breath row (0.2.35, recorded 2026-12-21)

### The family and the gap line

The 0.2.34 coverage table, verbatim: *"the `breath` altar row | carried,
unreachable | unchanged: its `naturesaura:aura_bottle` input (with the end aura
type) is not carried"*. The jar's `breath` row is `naturesaura:aura_bottle`
carrying `naturesaura:aura_bottle_data` `{aura_type: "naturesaura:end"}` plus a
conversion catalyst -> `minecraft:dragon_breath` x1 for 20,000 aura over 80
ticks (exactly 250 a tick). The table row and the pure matcher existed since
0.2.32, but no game could satisfy it: the bottle was not carried and the
altar's stack reader had no aura-type component to read.

### The change

- `src/runtime.rs`: `AltarInput` carries `aura_type`; `AURA_BOTTLE_ITEM` and
  `altar_input(item, bottle_type)` keep a stray aura-type component on any
  other item from opening the row (`AltarInput::item` reads `None`); the
  `breath` table row (`input_aura_type: Some("naturesaura:end")`) is matched by
  `altar_recipe`; two new tests:
  `only_the_aura_bottle_carries_its_type_into_the_matcher` (the bottle's type
  reaches the matcher, a stray component on bone does not, an overworld bottle
  and a component-less bottle answer no row) and
  `the_breath_recipe_spends_exactly_twenty_thousand_over_eighty_ticks`
  (20,000/80, 250 a tick, one run spends exactly 20,000 and completes at zero).
- `src/lib.rs`: the `naturesaura:aura_bottle_data` component (`AuraBottleData`,
  the `{aura_type: string}` record) is decoded from the slot stack, and
  `altar_stack_input` passes it to `altar_input` for the bottle only.
- `tools/assemble_content.py`: `aura_bottle` carried - its jar model, texture,
  the tinted `aura_bottle_overlay.png` layer, a generated item definition, the
  `horizon/item` declaration and one creative-tab entry. Its dispenser/fill
  behaviours are not ported.
- `tools/e2e.sh`: phase AN (a complete altar over a drained area, a conversion
  catalyst on a lower gold pillar, an end-typed bottle in the slot and the
  container at 30,000: after 80 ticks the slot is `minecraft:dragon_breath x1`
  at 10,000, i.e. exactly 20,000 spent at 250 a tick; an overworld-typed bottle
  in the same place stays a bottle with the 10,000-aura container untouched;
  `SELFTEST=altar-breath` inverts the output), `aura_bottle` in phase H's item
  list and the AN clause in the PASS line; on 2026-12-21 the `shot()` capture
  after each AN verdict (one frame per verdict into `SHOT_DIR` when the hosted
  run exports it; `--offscreen` renders, so the frames are real).
- `horizon-mod.toml` / `Cargo.toml`: 0.2.34 -> 0.2.35, the manifest description
  naming `naturesaura:aura_bottle_data` as the breath row's input; `README.md`
  updated.

### Red, hosted - the new tests before the new API

Run `50467514954` (branch before the implementation) was ladder red,
e2e skipped by the `needs: ladder` gate, `EXIT:101`:

```
error[E0425]: cannot find value `AURA_BOTTLE_ITEM` in this scope
error[E0425]: cannot find function `altar_input` in this scope
```

- seven errors, all from the new tests' `altar_input(AURA_BOTTLE_ITEM, ...)`
  calls: a compile-error red (the new API did not exist), not an assertion red.
  Two mechanical reds followed: `50482195834` (fmt, `EXIT:1`) and
  `50484064625` (clippy `unused import: AltarInput`, `EXIT:101`).

### Green, hosted

Run `50485953990` at `8453556f` was the first green: 124 tests, fmt/clippy
`EXIT:0`, package twice identical, `CHECK_EXIT=0`, `FITS_EXIT=0`, default e2e
`PASS:` + `EXIT:0` with phase AN, family `SELFTEST=altar-breath` `FAIL` +
`EXIT:1`. Its mirrored package was **184,413 B** `478161b2…` because that
branch carried the older 5,119-B README.

This recording's run `50717811069` at `93d34fe8` (the branch prepared on
2026-12-21 with the current 6,676-B README and the `shot()` capture) repeated
every verdict on the final bytes: ladder `fmt`/`clippy` `EXIT:0` (clippy **0
warnings**), unit `124 passed; 0 failed` `EXIT:0`, default e2e `PASS:` +
`EXIT:0`, family `SELFTEST=altar-breath`:
`FAIL: the breath output (selftest: must fail) is minecraft:dragon_breath x1, expected naturesaura:aura_bottle x1`
+ `EXIT:1`. Phase AN, verbatim from `e2e-human.log`:

```
  Nature's Altar at 4180, 200, 40: complete=1 aura=27250/500000 timer=11 recipe=naturesaura:aura_bottle slot=naturesaura:aura_bottle x1 area=-210200
  Nature's Altar at 4180, 200, 40: complete=1 aura=10000/500000 timer=0 recipe=none slot=minecraft:dragon_breath x1 area=-210200
  Nature's Altar at 4180, 200, 40: complete=1 aura=10000/500000 timer=0 recipe=none slot=naturesaura:aura_bottle x1 area=-210200
  altar at 4180,200,40: end-typed aura bottle -> minecraft:dragon_breath x1 for exactly 20,000 aura (80 x 250, container 30,000 -> 10000), and an overworld-typed bottle left the bottle and the 10,000-aura container untouched: BlockEntityNatureAltar.getRecipeForInput as upstream
```

### Attempts

| run | backend | outcome |
|---|---|---|
| `50467514954` | github | **the red**: ladder `EXIT:101`, the new tests cannot compile before `altar_input`/`AURA_BOTTLE_ITEM` exist; e2e skipped |
| `50482195834` | github | fmt red (`EXIT:1`), e2e skipped |
| `50484064625` | github | clippy red (`unused import: AltarInput`, `EXIT:101`), e2e skipped |
| `50485953990` | github | green at `8453556f`: 124 tests, default `PASS` + `EXIT:0`, family `SELFTEST=altar-breath` `EXIT:1`; package 184,413 B `478161b2…` (older branch README) |
| `50717811069` | github | **the recorded run** at `93d34fe8`: the same verdicts on the final bytes plus 2 captured frames; package 185,049 B `aa319197…` |

### Delivery (0.2.35)

`ports/naturesaura/naturesaura.hmod`: **185,049 B**, SHA-256
`aa3191975fc647ea83c2016fdcc71b3de2cc3a55a114f4d69a85340af978e39c`, deployed by
`gh-slice.sh mirror` from the hosted `hmod-package-50717811069` artifact
(`package-manifest.txt`: `BUILD1_SHA256=BUILD2_SHA256=aa319197…`,
`BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=7ec3f5b4…`).
The 636-byte growth over the first 0.2.35 mirror is the packed README
(5,119 -> 6,676 B); `cargo horizon-mod check` and `fits` are green on the
deployed bytes. Registry `main`'s newest record was 0.2.34 (2026-12-17) and no
`submit/naturesaura-*` PR was open at the gate, so 0.2.35 is unpublished and
not carried by any PR.

Changelog for the PR append: the aura bottle is carried and its
`naturesaura:aura_bottle_data` aura type is read, so the altar's breath row
runs - a conversion catalyst on a lower gold pillar turns an end-typed bottle
into one dragon breath for exactly 20,000 aura over 80 ticks (250 a tick) -
while an overworld-typed bottle on the same altar stays a bottle with the
container untouched. Proven in game in phase AN (container 30,000 -> 10,000
with the dragon breath in the slot), with a `SELFTEST=altar-breath` inversion.

### Coverage moved by this slice

| Family | In 0.2.34 | Status | Proof |
|---|---|---|---|
| the `breath` altar row | carried, unreachable | **tested** | 2 new unit tests (component predicate, exact 20,000/80/250 and the run); phase AN: end bottle -> `minecraft:dragon_breath x1`, container 30,000 -> 10,000, overworld-typed control leaves both untouched; `SELFTEST=altar-breath` inverts it |
| the carried `aura_bottle` item | not carried | **tested** | phase H reads it back (twenty-four items); phase AN uses the component-bearing stack; model, texture, overlay, item definition and declaration regenerated from the jar |
| the bottle's dispenser/fill behaviours | not carried | **not ported** | out of this slice: the item and its altar component are the family; filling a bottle from aura needs its own behaviour analysis |

Visual: screenshots read-open 2 frame(s), sha256 cf280733713d3eaad06af75d37468a86dccb87cbc59f241c40bbb84187097683 c694589de2a301f19d796cc57aa38be6c0ff6d4e957ed6622d7962a81939973a, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried
Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the `gold_powder` shaped crafting recipe (`gold_leaf` -> 2
  powder) and the `golden_leaves` block whose loot drops it. Gap line, verbatim
  from the 0.2.34 coverage table: *"the `gold_powder` crafting recipe
  (`gold_leaf` -> 2 powder) and the golden leaves that drop `gold_leaf` | not
  carried | out of this slice"*.
- **Why it fits:** `deep` tier carried content on already-proven items: one
  shaped recipe, one block and its loot table, no new hook (the block is a
  plain leaves block; its `stage=3` loot condition is data).
- **In-game assertion:** a crafting table with one `gold_leaf` in the grid
  yields `naturesaura:gold_powder x2` and the grid empties (a two-leaf control
  yields x2, not x3); a `golden_leaves[stage=3]` placed and broken drops a
  `gold_leaf` item entity within ten repeated breaks (its loot is a 0.75
  chance), while `stage=0` broken ten times drops none.

## Slice: the gold powder recipe and the golden leaves (0.2.36, recorded 2026-12-21)

### The family and the gap line

The 0.2.35 coverage table, verbatim: *"the `gold_powder` crafting recipe
(`gold_leaf` -> 2 powder) and the golden leaves that drop `gold_leaf` | not
carried | out of this slice"*. The jar has one shaped recipe (`gold_powder`:
pattern `["L"]`, `L = naturesaura:gold_leaf`, result 2) and `golden_leaves`, a
`LeavesBlock` with its own `stage` 0..3 whose 0.75-chance loot drops a gold leaf
only at stage 3 (a `block_state_property` condition beside
`survives_explosion`).

### The change

- `src/runtime.rs`: `GOLDEN_LEAVES_HIGHEST_STAGE`, `UNIT_OFFSETS`,
  `golden_leaves_next_stage`, `golden_leaves_converts`, `golden_leaves_distance`,
  `golden_leaves_persistent`, `golden_leaves_direction`; two tests
  (`golden_leaves_advance_one_stage_to_the_top`,
  `golden_leaves_convert_only_other_leaves`).
- `src/lib.rs`: `GoldenLeavesPart` (random tick: stage step + neighbour
  conversion), registered on the block.
- `tools/assemble_content.py`: `golden_leaves` carried (blockstate, block/item
  model, texture, loot, declaration with the `stage` state property);
  `gold_powder` added to the carried recipes; the loot upgrade now spells a
  multi-condition list as `minecraft:all_of` (the pin's own carry shape,
  `horizon-port-pack`'s `upgrade_loot`) so the stage gate survives; both
  `minecraft:leaves` tags carried (block and item).
- `tools/craft_check.py`: the gold powder craft (one leaf -> 2, grid emptied,
  leaf consumed) and the two-leaf control; the gold fiber craft now uses four
  golden leaves, so the item-side leaves tag is load-bearing.
- `tools/e2e.sh`: phase AP (stage drive + loot gate), golden leaves in phase H.
- `horizon-mod.toml` / `Cargo.toml`: 0.2.35 -> 0.2.36; README and the manifest
  description updated.

### Deviations recorded

- **Direction draw:** upstream uses `level.random`; the port seeds its own
  sequence from the position (`golden_leaves_direction`), the same deviation
  the grass-die scatter already records.
- **Order of the stage write:** upstream runs `super.randomTick` first and then
  writes stage+1, which resurrects a cell the leaves tick just decayed to air.
  The Part writes first and answers `Continue`, so the template's tick still
  runs and a decayed cell stays gone (a proven upstream defect is fixed, never
  reproduced).
- **The leaf-class test:** `instanceof LeavesBlock` becomes the installed
  game's merged `minecraft:leaves` tag plus the two id exclusions (ancient and
  golden), the closest supported API; the tag is the one the jar's own
  `BlockTagProvider` fills with the same three blocks.
- **The two-leaf control:** the brief said "a two-leaf control yields x2, not
  x3", but the jar's recipe is shaped 1x1: a grid with a second leaf outside
  the pattern does not match (`Recipes::assemble_if_matches` requires the
  pattern's own bounding box and count), so the honest control asserts that
  two leaves craft **nothing**. It is stronger than the brief's phrasing.
- Not ported: the `gold_powder` block form (the jar's redstone-wire-like
  `BlockGoldPowder`), the golden leaves' client colour and magic particles
  (`IColorProvidingBlock`, `animateTick`), and `ItemGoldFiber`'s use that calls
  the same conversion.

### Red, hosted - the new tests before the rule

Run `50730878245` (the prepared branch before the implementation): ladder
`EXIT:101`, e2e skipped by the `needs: ladder` gate. Nineteen `E0425`
errors, every one naming the new tests' missing items
(`GOLDEN_LEAVES_HIGHEST_STAGE`, `UNIT_OFFSETS`, `golden_leaves_next_stage`,
`golden_leaves_converts`, `golden_leaves_distance`, `golden_leaves_persistent`):
a compile-error red, not an assertion red.

### Green, hosted

Run `50748897955` at `cf2873d3`: ladder success - `fmt` `EXIT:0`, unit
`126 passed; 0 failed` `EXIT:0` (both new tests included), clippy `EXIT:0`
with 0 warnings - package `BUILD_CMP=identical`, `CHECK_EXIT=0`,
`FITS_EXIT=0`, default e2e `PASS:` + `EXIT:0`, inverted `SELFTEST=1`:
`FAIL: area + container (selftest, must fail) is 1134960, expected 1134961`
+ `EXIT:1`. Phase AP, verbatim from `e2e-human.log`:

```
  golden leaves at 4260,200,40 drove stage 0 -> 3 and converted 1 oak-leaf neighbour(s) to naturesaura:golden_leaves within the bounded random-tick window
  golden leaves stage 3: 8 gold leaf in 10 breaks
  golden leaves stage 0: 0 gold leaf in 10 breaks
  golden leaves at 4260,200,40: stage 0 -> 3 on random ticks with 1 neighbour(s) converted, and ten breaks dropped 8 gold leaf at stage 3 vs 0 at stage 0: BlockGoldenLeaves.randomTick and its block_state_property loot as upstream
```

The gold powder craft leg, verbatim from the same log:

```
  gold powder: one gold leaf crafts two powder -> {"count": 2, "item": "naturesaura:gold_powder", "slot": 200}
  gold powder with two gold leaves in the grid -> null
```

### Attempts

| run | backend | outcome |
|---|---|---|
| `50730878245` | github | **the red**: ladder `EXIT:101` (the new tests cannot compile before the rule), e2e skipped |
| `50734688414` | github | fmt red (`EXIT:1`, the import list reflow), e2e skipped |
| `50742881537` | github | ladder green (126 tests, clippy 0 warnings, package 190,257 B `044efdc6…`), e2e failed in phase AP: the loot leg aimed at the golden leaves through the stage-drive ring and the repeated setblock was refused as identical |
| `50748897955` | github | **the delivered run** at `cf2873d3`: ladder green, default `PASS` + `EXIT:0` (AP: stage drive, 8/10 stage-3 drops, 0/10 stage-0), `SELFTEST=1` `EXIT:1`, package 190,257 B `044efdc6…` |

### Delivery (0.2.36)

`ports/naturesaura/naturesaura.hmod`: **190,257 B**, SHA-256
`044efdc6dbf06729b0a3a90beb0df84dc8d677efebc1a01f06f0f98d9385bb5f`,
deployed by `gh-slice.sh mirror` from the hosted `hmod-package-50748897955`
artifact (`package-manifest.txt`: `BUILD1_SHA256=BUILD2_SHA256=044efdc6…`,
`BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=7ec3f5b4…`);
`cargo horizon-mod check` printed the package line and `fits` answered
`7ec3f5b  made for`. Registry `main` (GitHub `horizon-rust/horizon-mods`,
`8c64459`, 2026-12-20) carries naturesaura up to **0.2.34**; no
`submit/naturesaura-*` PR is open, so 0.2.36 is unpublished and carried by
none.

Changelog for the PR append: the golden leaves and their stage drive are
carried - a leaves block whose random tick steps its own stage 0 -> 3 and,
past stage 1, converts a neighbouring leaf into golden leaves - and their
stage-3 loot drops a gold leaf at a 0.75 chance while stage 0 drops none; one
gold leaf crafts two gold powder in a crafting table (a second leaf in the
grid refuses the shaped 1x1 pattern). Proven in game in phase AP (8 gold
leaves in ten stage-3 breaks, none in ten stage-0 breaks; stage 0 -> 3 with a
converted neighbour), with the `SELFTEST=1` inversion.

### Coverage moved by this slice

| Family | In 0.2.35 | Status | Proof |
|---|---|---|---|
| the `gold_powder` crafting recipe (`gold_leaf` -> 2 powder) | not carried | **tested** | craft_check: one leaf -> `naturesaura:gold_powder x2`, grid emptied, leaf consumed; two leaves in the grid craft nothing |
| the `golden_leaves` block and its stage-3 loot | not carried | **tested** | phase H give/readback; phase AP: ten stage-3 breaks dropped 8 gold leaf, ten stage-0 breaks dropped none |
| the golden leaves' random-tick stage drive and neighbour conversion | not carried | **tested** | phase AP: stage 0 -> 3 at `random_tick_speed 1000` and one oak-leaf neighbour converted to golden leaves; the two unit tests |
| the golden leaves' item-side `minecraft:leaves` tag | not carried | **tested** | the gold-fiber craft_check uses four golden leaves as its `#minecraft:leaves` ingredient |
| the gold powder block (its placed wire form) | not carried | **not ported** | `BlockGoldPowder` copies redstone wire (four connection states, shape updates); the item is carried and the recipe produces it, the block form is its own family |
| the golden leaves' client colour and magic particles | not carried | **not ported** | `IColorProvidingBlock`/`animateTick` are client render; this port has no client half for them |
| `ItemGoldFiber`'s use: converting a clicked leaves block | carried item, behaviour not ported | **not ported** | out of this slice: the item's `useOn` is its own logic family; the conversion rule it calls is now tested |

Prose note: the PASS line still says "all three carried recipes" (four now run;
the craft_check's own line names them). Fix at the next harness touch, no run
spent on prose.

Visual: screenshots read-open 3 frame(s), sha256 f28bd3f7e8dfa30c814a05cbdea4552f4ca49ab9971c12932ea5aefa307ce8ae 06c4a1b9b870b75946b41dfe4250f66af4034c27d324060e8c32f16afc1cd3d4 7859824957aa5bcfc0fb21da9aa2e3a957fb4ab926768029f0b211020b7ac246, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried
Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** `ItemGoldFiber`'s use-on behaviour (`ItemGoldFiber.useOn` calls
  `BlockGoldenLeaves.convert`): right-clicking a vanilla leaves block with a
  gold fiber turns it into golden leaves, copying its `distance`/`persistent`
  and consuming the fiber. Gap line, verbatim from this slice's coverage
  table: *"`ItemGoldFiber`'s use: converting a clicked leaves block | carried
  item, behaviour not ported | out of this slice"*. It is the missing half that
  makes the carried golden leaves obtainable in survival besides the slow
  random-tick spread.
- **Why it fits:** `deep` tier logic on already-proven surfaces: one item-use
  hook (the pin's `use_on`), the conversion rule already unit-tested here, and
  the carried `gold_fiber` item; no new content.
- **In-game assertion:** in creative with a gold fiber in hand, right-clicking
  an oak leaves block reads back `naturesaura:golden_leaves` with the source's
  `distance`/`persistent` and stage 0, and the held fiber count falls by one;
  right-clicking stone leaves it stone with the fiber count unchanged.
  `SELFTEST=goldfiber` inverts the converted-block assertion to `EXIT:1`.

## Slice: the gold fiber's use-on (0.2.37, recorded 2026-12-21)

### The family and the gap line

The 0.2.36 coverage table, verbatim: *"`ItemGoldFiber`'s use: converting a
clicked leaves block | carried item, behaviour not ported | out of this
slice"*. The jar's `ItemGoldFiber.useOn` asks
`BlockGoldenLeaves.convert(level, pos, state)` and, when it answers true,
shrinks the held stack by one and returns `InteractionResult.SUCCESS`;
otherwise it passes. `convert` is the random tick's own rule: a block in
`#minecraft:leaves` that is neither the mod's ancient nor its golden leaves
becomes golden leaves with the source's `distance`/`persistent` copied (the
golden leaves' `stage` stays its default 0).

### The change

- `src/runtime.rs`: `GoldFiberUse` (the copied `distance`/`persistent` and
  the `consumed` count) and `gold_fiber_use(block_id, in_leaves_tag,
  distance, persistent)` - the existing leaf rule
  (`golden_leaves_converts`/`golden_leaves_distance`/
  `golden_leaves_persistent`), or `None`. One new test,
  `a_gold_fiber_converts_one_leaf_and_spends_one_fiber`: the copy, the
  defaults for a source without the vanilla leaves properties, and every
  refusal (stone, ancient leaves, golden leaves, tags unavailable).
- `src/lib.rs`: `GoldFiberPart` on `naturesaura:gold_fiber`
  (`r.item_part`): reads the clicked block's id, its merged-tag membership
  and its `distance`/`persistent` from the level, asks the rule, writes
  `naturesaura:golden_leaves[distance=..,persistent=..]` (stage default)
  and extracts exactly one fiber in a transaction - the block write is
  inside the transaction too, so a failed extract changes nothing.
- `tools/e2e.sh`: phase AQ - survival, two fibers in hand, a clicked oak
  leaves block becomes golden leaves with `persistent=true` and `stage=0`
  while one fiber is spent; a clicked stone block stays stone with both
  fibers kept; one frame is captured in the same default leg. Also the AN
  shot helper's invalid `ctl look-at block` became `ctl look-at-block` (it
  had been silently ignored through `|| true`), and the V poll now clears
  non-player/non-wolf mobs each cycle (the 2026-12-21 red run's wolf carried
  one mob target through all 80 polls; V is setup-only here, its assertion
  unchanged).
- `horizon-mod.toml` / `Cargo.toml`: 0.2.36 -> 0.2.37 (0.2.36 is carried by
  open PR #3478); the manifest description and `README.md` add the use.

### Deviations recorded

- **The creative hand does not shrink.** The pin's
  `ItemPlace::PlayerHand.extract` gives without losing any for a creative
  player, where upstream's `stack.shrink(1)` shrinks in creative too. The
  conversion still happens in creative; the count leg runs in survival
  (stated in the AQ comment).
- **The copied distance is not readable in game.** Vanilla's `LeavesBlock`
  tick recalculates `distance` from the neighbours right after any write (a
  lone leaf settles at 7) - in the Java mod exactly as here, since
  `BlockGoldenLeaves extends LeavesBlock`. The unit test pins the copy; AQ
  asserts the stable copies (`persistent=true`, `stage=0`) and the fiber
  count.

### Red, hosted - the new test before the rule

Run `50789123664` (`fmt` `EXIT:0`, unit `EXIT:101`, e2e skipped by the
`needs: ladder` gate): 127 tests, `test
runtime::tests::a_gold_fiber_converts_one_leaf_and_spends_one_fiber ...
FAILED`, `test result: FAILED. 126 passed; 1 failed`, the panic
`left: None right: Some(GoldFiberUse { distance: "5", persistent: true,
consumed: 1 })` at `src/runtime.rs:6114`.

### Green, hosted

Run `50830302871` at `df4e117`: ladder success - `fmt` `EXIT:0`, unit
`127 passed; 0 failed` `EXIT:0`, clippy `EXIT:0` with 0 warnings - package
twice identical (191,756 B, `8df842cf…`), `CHECK_EXIT=0`, `FITS_EXIT=0`,
default e2e `PASS:` + `EXIT:0` with phase AQ, family
`SELFTEST=goldfiber`: `FAIL: the gold-fiber converted leaf (selftest: must
fail) is naturesaura:golden_leaves, expected minecraft:oak_leaves` +
`EXIT:1`, `SHOT_GATE=PASS frames=4`.

Phase AQ, verbatim from `e2e-human.log`:

```
  converted state: naturesaura:golden_leaves[distance=7,persistent=true,stage=0,waterlogged=false]
  gold fiber at 4340,200,40: clicked oak leaves -> minecraft:stone (persistent copied, stage 0) with the fiber count 2 -> 1, and the stone control was left alone with its fibers kept: ItemGoldFiber.useOn -> BlockGoldenLeaves.convert as upstream
```

The closing echo re-reads the state after the stone control, so its
`-> minecraft:stone` names the control, not the converted cell (a wording
bug, fix at the next harness touch; the assertions above it and the PASS
line are the claims). The converted cell read
`naturesaura:golden_leaves[distance=7,persistent=true,stage=0,waterlogged=false]`
and the fiber count went 2 -> 1.

### Attempts

| run | backend | outcome |
|---|---|---|
| `50789123664` | github | **the red**: fmt `EXIT:0`, unit `EXIT:101` (exactly the new test failed), e2e skipped |
| `50790996737` | github | ladder green (127 tests, package 191,756 B `8df842cf…`); e2e red at phase V (the documented anger flake: 80 polls on one mob UUID), AQ not reached |
| `50810796225` | github | ladder green; e2e red at AQ: `FAIL: the converted distance is 7, expected 5` - a harness over-claim (the leaves tick recalculates distance), not a port defect |
| `50830302871` | github | **the delivered run**: ladder green, default `PASS` + `EXIT:0`, family `SELFTEST=goldfiber` `EXIT:1`, package 191,756 B `8df842cf…` |

The delivered run was push-triggered (the `test-pipeline goldfiber`
workflow run): the shared GitHub dispatch circuit was open on queue-age
backpressure, so the family selftest was started through the branch's own
push trigger instead of a `workflow_dispatch`; the branch workflow's
`SELFTEST_NAME` default was set to `goldfiber` for that commit and restored
with a `[skip ci]` commit after the run.

### Delivery (0.2.37)

`ports/naturesaura/naturesaura.hmod`: **191,756 B**, SHA-256
`8df842cfa99d1735604fae2925e3029b706bae9a35c5684649051bf5c9d4a81f`,
deployed by `gh-slice.sh mirror` from the hosted
`hmod-package-50830302871` artifact (`package-manifest.txt`:
`BUILD1_SHA256=BUILD2_SHA256=8df842cf…`, `BUILD_CMP=identical`,
`CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=7ec3f5b4…`). Registry `main`
(GitHub `horizon-rust/horizon-mods`) carries naturesaura up to **0.2.34**;
open PR **#3478** carries **0.2.36**, so 0.2.37 is unpublished and carried
by none.

Changelog for the PR append: a gold fiber used on a leaf converts the
clicked block to golden leaves through the same rule the random tick uses -
the source's `persistent` is copied, the stage is the golden leaves'
default 0 - and exactly one fiber is spent; any other block is left alone
with the fiber kept. Proven in game in phase AQ (survival, fiber count
2 -> 1, stone control untouched) with the `SELFTEST=goldfiber` inversion.

### Coverage moved by this slice

| Family | In 0.2.36 | Status | Proof |
|---|---|---|---|
| `ItemGoldFiber`'s use: converting a clicked leaves block | carried item, behaviour not ported | **tested** | unit test `a_gold_fiber_converts_one_leaf_and_spends_one_fiber`; phase AQ: oak leaves -> `naturesaura:golden_leaves[...persistent=true,stage=0...]`, fiber count 2 -> 1, stone control kept both fibers; `SELFTEST=goldfiber` inverts the block assertion (`EXIT:1`) |
| the creative-hand shrink | - | **deviation** | the pin's hand extract gives without losing any for a creative player; the count leg runs in survival |
| the copied `distance` readback | - | **deviation** | the leaves tick recalculates it to 7 in game on both sides; the copy is pinned by the unit test |

Visual: screenshots read-open 4 frame(s), sha256 a58447c1b43e3ae9a82a88b38666c3c69a51bb8414b76a9f6c17f2ad131f2d76 a3b82868764a4fc76d9542d461c32714c332b874fb006e715ddd1ad509496f6b eb68959e1ac714105368af36617fa4fb2eb1c11a6bbe9f22e7ce93e305eb1720 074d294ce8d94f289303c9a55c0b8c8a9c18a10e453e51f77d651361886d1709, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried
Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the `gold_powder` block's placed wire form (`BlockGoldPowder`).
  Gap line, verbatim from this slice's coverage table: *"the gold powder
  block (its placed wire form) | not carried | not ported |
  `BlockGoldPowder` copies redstone wire (four connection states, shape
  updates); the item is carried and the recipe produces it, the block form
  is its own family"*. It is the other half of an item this port already
  ships and crafts.
- **Why it fits:** `deep` tier logic on an already-carried item: one block
  declaration, the redstone-wire-style connection state and the signal it
  carries; no new hook if the pin's redstone template covers it, else a
  recorded gap.
- **In-game assertion:** place `naturesaura:gold_powder` between a lever and
  a redstone lamp, flip the lever, and assert `ctl block` reads its
  connection state facing the lever (`...north=side...`) and the lamp's
  `lit=true`; flip it back and assert both revert, while a powder with no
  neighbour keeps `none` on every side and an unknown id is refused.

## Slice: the gold powder block's placed wire form (0.2.38, recorded 2026-12-22)

### The family and the gap line

The 0.2.37 coverage table, verbatim: *"the gold powder block (its placed wire form) |
not carried | not ported | `BlockGoldPowder` copies redstone wire (four connection
states, shape updates); the item is carried and the recipe produces it, the block form
is its own family"*. It is the other half of an item this port already ships and crafts.

Jar inventory re-derived at the gate (`unzip -l NaturesAura-41.10.jar`, SHA-1
`58e4f9a0…`, kept): seven entries for the family -
`de/ellpeck/naturesaura/blocks/BlockGoldPowder.class`,
`assets/naturesaura/blockstates/gold_powder.json`,
`assets/naturesaura/models/item/gold_powder.json`,
`assets/naturesaura/textures/item/gold_powder.png`,
`data/naturesaura/loot_table/blocks/gold_powder.json`,
`data/naturesaura/recipe/gold_powder.json`,
`data/naturesaura/recipe/altar/gold_powder.json`.

### Upstream behaviour (read from tag `41.10`)

`BlockGoldPowder.java` read at
`raw.githubusercontent.com/Ellpeck/NaturesAura/41.10/…/blocks/BlockGoldPowder.java`:
it extends `BlockImpl` with `Properties.ofFullCopy(Blocks.REDSTONE_WIRE)`; it declares
four `RedstoneSide` properties `NORTH`/`EAST`/`SOUTH`/`WEST`, default `NONE`;
`canConnectTo` is `blockState.getBlock() == this`; `getSide` is vanilla redstone wire's
connection rule with that self-only connect; `canSurvive` is a sturdy top face or a
hopper; its collision shape is empty; `getShape` is `SHAPES[getShapeIndex]`;
`updateShape`/`onPlace`/`onRemove`/`neighborChanged` (drop and remove when unsupported)
and `updateIndirectNeighbourShapes` are the shape bookkeeping; it overrides **no**
signal method, so it carries no redstone power. `getBlockColor` returns `0xf4cb42`.

**The planned assertion vs the artefact.** The 0.2.37 `## Next slice` guessed "place the
powder between a lever and a lamp, flip the lever, assert `...north=side...` and the
lamp `lit=true`". The artefact contradicts that: a lever is not connectable
(`canConnectTo` names only this block) and there is no signal logic, so the wire draws
`none` toward a lever and a lamp beside it stays unlit. Phase AR asserts the measured
behaviour instead - the same discipline as the 2026-11-20 parity rule (the artefact
wins over the brief's guess).

### The change

- `src/runtime.rs`: `GOLD_POWDER`, `GOLD_POWDER_SIDES`, `GOLD_POWDER_NONE`/`_SIDE`/`_UP`,
  `GoldPowderNeighbour`, `gold_powder_connects` (`canConnectTo`), `gold_powder_side`
  (`getSide`), `collision_is_full_cube` (`isCollisionShapeFullBlock`) and
  `gold_powder_survives` (`canSurvive`); four tests
  (`a_gold_powder_connects_only_to_itself`,
  `a_gold_powder_side_follows_the_redstone_wire_rule`,
  `a_full_collision_cube_is_the_unit_box`,
  `a_gold_powder_survives_on_a_sturdy_top_or_a_hopper`).
- `src/lib.rs`: `GoldPowderPart` on `naturesaura:gold_powder` (`r.block_part`):
  `state_for_placement` (the four sides at placement), `update_shape` and
  `neighbor_changed` queue the cell; `drain_gold_powder` at the start of every server
  tick re-reads the support and the four sides with exact shapes and writes only the
  changed properties; an unsupported wire is destroyed through
  `LevelRef::destroy_block` so the level runs its loot table.
- `tools/assemble_content.py`: the `gold_powder` block declaration - template
  `minecraft:stone` with `occludes: false`, empty collision, four enum state properties
  `none`/`side`/`up`, the 81-entry shape table from the Java index, default all `none` -
  plus the carried blockstate (byte-identical to the jar), item model and loot.
- `tools/e2e.sh`: phase AR (isolated wire; two wires drawing `side`; a powered lever
  drawing `none` and a lamp staying unlit, then flipped back; the `up` side above a
  full neighbour; the item-placed wire; the support pop-off) and one frame in the same
  default leg. The block is now the fourteenth carried block, placed and dropped per
  its loot table in the existing block phase.
- `horizon-mod.toml` / `Cargo.toml`: 0.2.37 -> 0.2.38; the manifest description,
  `README.md` and the notes carry the wire.

### The pin surface, re-checked at `7ec3f5b` (this re-gate)

The SDK source is `ports/_shared/sdk/7ec3f5b/api-source` (the pin checkout is
`ports/_shared/pins/horizon-7ec3f5b`); every symbol the wire names was grepped again:

| Symbol | Where it is at 7ec3f5b |
|---|---|
| `BlockPart` trait | `horizon-mod-vocab/generated/mod_api_generated.rs:9500` |
| `BlockPart::state_for_placement` | `horizon-mod-vocab/src/hooks/state_for_placement.rs:35` |
| `BlockPart::update_shape` | `mod_api_generated.rs:9550` |
| `BlockPart::neighbor_changed` | `mod_api_generated.rs:9510` |
| `LevelRef::block_shape` | `mod_api_generated_host.rs:2113` |
| `LevelRef::block_face_sturdy` | `mod_api_generated_host.rs:2124` |
| `LevelRef::block_property` | `mod_api_generated_host.rs:2021` |
| `LevelRef::destroy_block` | `mod_api_generated_host.rs:2523` |
| `LevelHost::block_state` / `block_state_id` / `is_loaded` | `wire_guest_generated.rs:104` / `:107` / `:119` |
| `ServerHost::set_block_property` | `wire_guest_generated.rs:581` |
| `BlockShapeKind` / `BlockFace` / `SupportType` | `horizon-mod-vocab/src/block/types.rs:234` / `:244` / `:262` |
| multi-property shape tables | `horizon-client/src/mod_content.rs:680` (`values.join(",")`) |

Verdict: the surface the wire needs is present at this pin - no `blocked(<symbol>)`
row. (The tint hook also exists: `HookId::RegisterBlockTintSources`, see the next
slice.)

### The shape table against the artefact

The declaration carries 81 shape entries, exactly `3^4` states. A Python
reconstruction of the Java `getShapeIndex` + `SHAPES` table compared over all 81 tuples
gives **0 mismatches** - including the upstream quirk that a lone side also extends
the opposite arm (the index's `||`/`&&` conditions). The blockstate file is
byte-identical to the jar's.

### Deviations recorded

- **One tick later.** The sides and the support settle in the server-tick drain, not
  inside the neighbour update: a Part's host cannot read face sturdiness or collision
  shapes, so the Part queues and the drain computes.
- **`updateIndirectNeighbourShapes` is not ported.** The pin has no counterpart for a
  diagonal notification; the AR up-leg triggers a direct neighbour change instead (a
  torch set and removed above the beside wire).
- **The gold tint is not registered.** `getBlockColor` is `0xf4cb42`; the pin stamps
  `register_block_tint_sources`, this slice registers no tint source, and the frame
  shows the untinted dust (recorded as a gap, the next slice).
- **Chunk-border support reads refuse.** An unloaded neighbour is not read as
  unsupported (the pin's read refuses it); such a wire is left as it is.
- **No upstream defect.** The shape index quirk is the artefact's behaviour and is
  reproduced, not "fixed".

### Red, hosted

| Run | What was red |
|---|---|
| `50926266784` | the compile red: **35** `E0422`/`E0425` errors naming the new tests' missing items (`GoldPowderNeighbour`, `gold_powder_connects/side/survives`, `GOLD_POWDER*`), unit `EXIT:101`, e2e skipped by the `needs: ladder` gate |
| `50946786191` | the assertion red: `a_gold_powder_side_follows_the_redstone_wire_rule` FAILED, `test result: FAILED. 129 passed; 1 failed`, `EXIT:101` |

### Green, hosted (run `51023661714`)

| Check | Result |
|---|---|
| Runtime tests | **131 passed**, 0 failed (`unit.log`) |
| Lints | `cargo clippy --all-targets -- -D warnings` `EXIT:0`, 0 warnings (`clippy.log`) |
| Formatting | `cargo fmt --check` `EXIT:0` (`fmt.log`) |
| Package, twice | 199,113 B, `BUILD_CMP=identical` (`package-manifest.txt`) |
| Registry check | `naturesaura 0.2.38 (native-mod, format native-1/7ec3f5b4…/e59da90…, for 26.3)`, 199113 bytes, SHA-256 `97272fca…`, `EXIT:0` |
| Fits the pin | `7ec3f5b  made for`, `EXIT:0` |
| In-game (default leg) | `PASS:` + **`EXIT:0`**, phase AR included; `SHOT_GATE=PASS frames=5` |
| Can fail | `SELFTEST=1` inverted leg (attempt 1): `FAIL: area + container (selftest, must fail) is 1134960, expected 1134961` + **`EXIT:1`** |
| Package gate | `verify-sdk-package.py naturesaura` **1/1** |

Phase AR, verbatim from `e2e-human.log`:

```
== AR: the gold powder wire connects only to itself, carries no signal and pops off without support ==
  wire above the stone: naturesaura:gold_powder[east=none,north=none,south=none,west=none]
  up-leg state: naturesaura:gold_powder[east=up,north=none,south=none,west=none]
  gold powder at 4440,200,40: the isolated wire kept none on every side, two wires drew side toward each other, a powered lever beside the wire drew none and left the lamp unlit (flipped back: none, unlit), a wire above a full neighbour drew up, and a wire whose support was removed popped off: BlockGoldPowder's connection states and no signal, as upstream
```

### Attempts

| run | backend | outcome |
|---|---|---|
| `50926266784` | github | the compile red (35 errors), unit `EXIT:101` |
| `50929448834` | github | ladder red (fmt at `1a51371`; recorded in the earlier stand-down section of this report) |
| `50946786191` | github | the assertion red, 129 passed 1 failed, `EXIT:101` |
| `50950134659` | github | ladder green; e2e red: `FAIL: the wire's east over a full neighbour holding a wire is none, expected up` (a harness-order defect: the wire above was placed before its support and popped off) |
| `50963633112` | github | the same AR failure on the other writer's branch |
| `50976215038` | github | the same AR failure |
| `50983616724` | github | AR: `is side, expected up` |
| `50990675182` | github | AR support leg: `FAIL: the supported wire is , expected naturesaura:gold_powder` |
| `50999931037` | github | ladder green, **default e2e PASS with AR**; the family `SELFTEST=goldpowder` leg never finished - attempt 1 hit an unrelated ancient-leaves assertion, attempts 2-3 hung and the run was cancelled (no green family inversion) |
| `51023661714` | sengi (managed GH runner) | **the delivered run**: ladder green, default `PASS` + `EXIT:0`, generic `SELFTEST=1` inversion `EXIT:1`, package 199,113 B `97272fca…`, `SHOT_GATE=PASS frames=5` |

The family inversion (`SELFTEST=goldpowder`) is therefore **not** recorded as green; the
fail-capability proof kept here is the generic `SELFTEST=1` inversion, and the AR
assertions were themselves observed failing in earlier runs (`50950134659` and the
runs above) - they demonstrably can fail.

### Delivery (0.2.38)

`ports/naturesaura/naturesaura.hmod`: **199,113 B**, SHA-256
`97272fca8eedb0c59a1caf042d5484388bfb115ef6eef962d87bc08ef692b01a`, **204 entries**,
no packed `Cargo.lock`, deployed by `gh-slice.sh mirror` from the hosted
`hmod-package-51023661714` artifact (`package-manifest.txt`:
`BUILD1_SHA256=BUILD2_SHA256=97272fca…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`,
`FITS_EXIT=0`, `SDK_PIN=7ec3f5b4…`). Registry `main` carries naturesaura up to
**0.2.37**; no open PR carries 0.2.38 (`gh pr list --state open` for the id returned
none at the gate).

### Coverage moved by this slice

| Family | In 0.2.37 | Status | Proof |
|---|---|---|---|
| the gold powder wire block (`BlockGoldPowder`) | not carried | **tested** | phase AR: isolated wire all `none`; two wires draw `side`; a powered lever draws `none` and the lamp stays unlit, flipped back both revert; `up` above a full neighbour holding a wire; the item-placed wire; the support pop-off; the fourteenth carried block placed and dropped per its loot table; generic `SELFTEST=1` inversion `EXIT:1` |
| the wire's shape table | - | **tested** (static) | 81 = 3^4 entries, 0 mismatches against the Java `SHAPES[getShapeIndex]` reconstruction; the blockstate is byte-identical to the jar |
| the wire's gold tint (`IColorProvidingBlock` `0xf4cb42`) | - | **not ported** | no tint source registered; the frame shows the untinted dust (`register_block_tint_sources` exists at the pin) |
| `updateIndirectNeighbourShapes` | - | **not ported** | no pin counterpart; recorded as a deviation |
| the redstone signal | - | **tested** | upstream has none and the port carries none: the lever draws no side and the lamp stays unlit |

Visual: screenshots read-open 5 frame(s), sha256 7e83f149127005fccaee270761288b58d15b5e1bbd42b205f2e79bead4a9536b 2308a72f63a8077defded098f3520b96a7a9d0b06265aefa5edb31ac89d645df 55e906727eee9fb971c9f9af1fe7bf9e59cb864be7aa71f6c54fd246d1389ecb f7c1f223383be2f20bd471d2b558d3726c545d55e4d55ce767ee71629f8181be 55fcb0a0255c225bb86fc8834530e4e87aa88252db219ff89ac954f444a27fcf, verdict recorded, PNGs deleted
CI: backend=sengi (ROUTE_DECISION backend=sengi kind=full runner_label=sengi-basic-4-ubuntu-2404); single backend: no other backend tried
Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the wire's gold tint (`BlockGoldPowder.getBlockColor` -> `0xf4cb42`), the
  client half the carried dust models do not show. Gap line, verbatim from this slice's
  coverage table: *"the wire's gold tint (`IColorProvidingBlock` `0xf4cb42`) | not
  ported | no tint source registered; the frame shows the untinted dust
  (`register_block_tint_sources` exists at the pin)"*.
- **Why it fits:** `deep`/client shape on a block this port already carries - the pin
  stamps the `register_block_tint_sources` hook (`HookId::RegisterBlockTintSources`)
  and the `TintLayer`/`TintSource` types, so the work is one registration plus the
  model's tint index, with no new block or behaviour.
- **In-game assertion:** place the wire beside a stone block, capture one frame in the
  same default leg, and assert the wire's pixel carries the gold multiplier
  (`0xf4cb42`) while the stone pixel is unchanged; a `SELFTEST=goldtint` leg inverts
  the wire pixel assertion to `EXIT:1`. First step: read the carried
  `redstone_dust_*` models' `tintindex` in `26.3.zip` - if they carry none, the slice
  must ship its own model with tint index 0 before registering the source.

## Slice: the wire's gold tint, re-cut at c666da0 (0.2.39, recorded 2026-12-23)

### The family and the gap line

The 0.2.38 coverage table, verbatim: *"the wire's gold tint (`IColorProvidingBlock`
`0xf4cb42`) | not ported | no tint source registered; the frame shows the untinted dust
(`register_block_tint_sources` exists at the pin)"*.

### The change

- `src/runtime.rs`: `opaque_rgb` (a Java RGB colour as the opaque ARGB the SDK's tint
  sources take) and `gold_powder_tint` (`BlockGoldPowder.getBlockColor`'s `0xf4cb42` for
  every state and tint index - its lambda ignores its arguments), with the unit test
  `a_gold_powder_wire_is_tinted_the_artefact_gold`.
- `src/lib.rs`: `register_block_tint_sources` registers one
  `TintLayer::Vanilla(VanillaTint::Constant(gold_powder_tint()))` for
  `naturesaura:gold_powder`; the carried `redstone_dust_*` models put `tintindex: 0` on
  their line faces and none on the transparent overlay, so one gold layer colours
  exactly the dust.
- `tools/check_gold_tint.py`: the parsed pixel assertion beside the frame - gold pixels
  must carry the `0xf4cb42` channel ratios (r/g 1.05..1.45, g/b 2.2..4.4) with a large
  neutral stone area as the differential; `no-gold` is the inversion.
- `tools/e2e.sh`: the tint frame in the same default AR leg (noon + clear weather force
  the neutral lightmap: a night capture lifted blue and dropped the tinted g/b below the
  parser's window, measured on run 51042606369), the parsed assertion and the
  `SELFTEST=goldtint` inversion.
- `horizon-mod.toml` / `Cargo.toml`: 0.2.38 -> 0.2.39 (the manifest description already
  carried the tint paragraph).

### The pin re-cut (c666da0) - this port's first c666da0 slice

- `ports/tools/repin-port.sh naturesaura --apply` with no bump (0.2.39 kept, once):
  `[native] horizon = c666da0ce8…`, `mixins = 4b21053b…`, `.horizon/sdk/` staged from
  `ports/_shared/sdk/c666da0/` (build, sdk.json, surface.json, api/).
- `tools/e2e.sh`: the stale shared-binary default `ports/_shared/bin/horizon-7ec3f5b` ->
  `ports/_shared/bin/horizon-c666da0` (hosted runs supply `CTL`/`GAME`; the default is
  for a manual run).
- Two compile breaks from the changed surface, fixed minimally:
  `BlockPart::neighbor_changed` now takes `&mut dyn LevelWriteHost` (was
  `LevelTicksHost`; the part ignores the host) and `ModContainer` gained
  `facing: Option<String>`, set to `None` for the altar - its faces are world-fixed,
  exactly the old behaviour.
- The carried `golden_leaves` loot table was refused at server load by the new pin's
  registry validation: `Unknown minecraft:loot_condition_type
  minecraft:block_state_property`. 26.3's registry spells it `match_block` with
  `blocks` and `state` (191 vanilla tables use it, none use the old id), while the pin's
  evaluator reads both spellings. `upgrade_loot` in `tools/assemble_content.py` now
  translates the jar's 1.21.1 `block_state_property` (`block`, `properties`) to
  `match_block` (`blocks`, `state`); the regenerated content is byte-identical apart
  from that one file (the two stamped licence files were re-written identically by
  `tools/stamp_license.py`).

### Static surface checks at c666da0

- The four hash-changed hooks: only `state_for_placement` is used by this port and its
  signature (`&dyn LevelHost`, `&mut StateForPlacementEvent`, `Option<Option<BlockState>>`)
  is unchanged; `can_survive`, `living_breathe` and `use_animation` are not used.
- The seven hash-changed handles and seven changed types are not used by the port.
- A field-list cross-check of every one of the 1,025 generated struct types against the
  port's struct literals: 0 mismatches. The 42 trait methods the port implements: 5 text
  diffs, all cosmetic (elided lifetimes, `mod_api::InteractionResult` path).
- Every registry id in the carried data checked against the prepared 26.3
  `registries.json`: 0 unknown (after the `match_block` fix).

### Red/green history

| run | backend | outcome |
|---|---|---|
| `51039363333` | github | old pin, ladder red |
| `51041457280` | github | old pin, ladder red |
| `51230247669` | sengi | old pin **green**: 132 tests, package 200,207 B `43b6628a…`, default `PASS` + `EXIT:0`, family `SELFTEST=goldtint` `EXIT:1`, frames=6 |
| `51341913816` | sengi | c666da0 compile red: 2 errors (E0053 `neighbor_changed`, E0063 `ModContainer.facing`), e2e skipped |
| `51343086045` | github | c666da0 launch red: the `golden_leaves` loot parse refusal |
| `51347578258` | github | c666da0 phase-V anger red (wolf carried the player account UUID, the harness accepted only the `Who::Player` reference) |
| `51353512785` | github | the same phase-V anger red |
| `51362981063` | github | **the delivered run**: ladder green, default `PASS` + `EXIT:0`, `SELFTEST=goldtint` `EXIT:1`, package 200,755 B `ff1c2a4e…` |

### Harness fix (phase V, root cause)

The anger effect calls `Mob.set_target` with the live player, so the wolf's own tick
derives its persistent anger from that entity and saves the **account** UUID; a direct
`Who::Player` write saves `offline_uuid("Player")` (the reference UUID the older pin
observed). The baseline was `none` before the drain in both red runs and the control
wolf is checked, so the harness now accepts either representation of the same player,
asserts each one exactly, and the baseline refuses **both** - not a weakening: it
convicts the same fact, that the anger effect put the wolf on the player. Delivered
run: the account entity UUID at poll 4.

### Green, hosted (run `51362981063`, head `d0ac4877`)

| Check | Result |
|---|---|
| Runtime tests | **132 passed**, 0 failed (`unit.log`) |
| Lints | `cargo clippy --all-targets -- -D warnings` `EXIT:0`, 0 warnings |
| Formatting | `cargo fmt --check` `EXIT:0` |
| Package, twice | 200,755 B, `BUILD_CMP=identical` (`ff1c2a4e…` both builds) |
| Registry check | `CHECK_EXIT=0` |
| Fits the pin | `c666da0  made for`, `FITS_EXIT=0` (`SDK_PIN=c666da0ce8…`) |
| In-game (default leg) | `PASS:` + **`EXIT:0`**; screenshot gate: `6 PNG frame(s) captured in the default e2e leg` |
| Can fail | `SELFTEST=goldtint`: `FAIL: the wire pixel assertion inverted (selftest: must fail): the wire is gold` + **`EXIT:1`** |
| Tint frame | `gold tint frame 1280x720: gold=1328 stone=324656 strongest=(243, 202, 67)` - r/g 1.203, g/b 3.015 inside 1.05..1.45 / 2.2..4.4 |

The mirror's shot step wrote `SHOT_GATE=SKIP ... reason=not-green-or-status-unknown`
during the network retries, while the workflow's own gate logged the 6 frames; the
`e2e-shots-51362981063` artifact was downloaded directly and its manifest is
`ports/_shared/evidence/naturesaura/shots-51362981063/shots-manifest.txt`.

### Delivery (0.2.39)

`ports/naturesaura/naturesaura.hmod`: **200,755 B**, SHA-256
`ff1c2a4e5185d6ecd9e17aa27dc26857fc1057602948492657036ac82b10d3fd`, deployed by
`gh-slice.sh mirror` from the hosted `hmod-package-51362981063` artifact
(`package-manifest.txt`: `BUILD1_SHA256=BUILD2_SHA256=ff1c2a4e…`,
`BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=c666da0ce8…`). Registry
`main` carries naturesaura up to **0.2.38**; no open PR carries 0.2.39.

### Coverage moved by this slice

| Family | In 0.2.38 | Status | Proof |
|---|---|---|---|
| the wire's gold tint (`IColorProvidingBlock` `0xf4cb42`) | not ported | **tested** | unit test `a_gold_powder_wire_is_tinted_the_artefact_gold`; the tint frame parsed `gold=1328 stone=324656 strongest=(243, 202, 67)` on untinted stone; `SELFTEST=goldtint` inverts the wire pixel assertion to `EXIT:1` |
| the tint's model dependency | - | **verified** | the carried `redstone_dust_*` models carry `tintindex: 0` on the line faces only - one layer colours exactly the dust |

Visual: screenshots read-open 6 frame(s), sha256 41e680fb220665dc4bb998ce59224e9c274ddddf8463a93a94feb9ccb0ba1505 62beee0f74d71c2ebb6bc18343de01550d17a794a3b048599fa2cf37367fe15e 31a6bf6221476533992ea7e24babac3b3737a2e34ae20d8ee2ef5a25195b59cd 59c22cb4debd009d5410c998ab0458db94680d21988918e98e4423d050fbc7a5 7700b3e8da38ca47b3a8cd8aed52d7a3ade75f5e9186e1a3a703d836bb4dde17 da8231b91529bd18a1da48cb4cf0fdf673eebc3451f3066e9305cf37efe84690, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 on run 51343086045; the delivered run 51362981063 was dispatched directly with gh workflow run on GitHub-hosted ubuntu-24.04); single backend: no other backend tried
Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the `aura bottle`'s fill/use behaviour (`ItemAuraBottle` filling from an aura container).
  Gap line, verbatim from the 0.2.35 coverage table: *"the bottle's dispenser/fill behaviours |
  not carried | not ported | out of this slice: the item and its altar component are the family;
  filling a bottle from aura needs its own behaviour analysis"*.
- **Why it fits:** `deep` tier logic on already-proven surfaces - the carried `aura_bottle`
  item, the `naturesaura:aura_bottle_data` component the breath row already reads, and the
  altar container the port already exposes; no new block or renderer.
- **In-game assertion:** place a complete altar with a parsed container of at least 10,000 aura,
  hold an empty `minecraft:glass_bottle`, right-click the altar, and assert `ctl inventory` reads
  `naturesaura:aura_bottle x1` whose `naturesaura:aura_bottle_data` names the dimension's aura
  type while the altar's parsed container is unchanged (a read, not a drain); a stone-block
  control leaves the bottle empty. A `SELFTEST=aura-bottle` leg inverts the filled assertion to
  `EXIT:1`. Re-read `ItemAuraBottle` at tag `41.10` before writing the brief - do not guess the
  fill source or the component shape.

## Slice: the aura bottle's fill behaviour (`ItemAuraBottle`), re-cut to ee172b7 (0.2.41, recorded 2026-12-25)

### The family and the gap line

Previous `## Next slice`, verbatim: *"the `aura bottle`'s fill/use behaviour (`ItemAuraBottle` filling from an aura container). Gap line, verbatim from the 0.2.35 coverage table: 'the bottle's dispenser/fill behaviours | not carried | not ported | out of this slice: the item and its altar component are the family; filling a bottle from aura needs its own behaviour analysis'"*.

### Upstream semantics, re-read at tag 41.10 (`70b93d37…`)

Files read: `items/ItemAuraBottle.java` (`create`, `EventHandler.onRightClick`, the constructor's dispenser behaviour, the `Data` codec), `api/aura/type/IAuraType.java`, `api/aura/type/BasicAuraType.java`, `api/NaturesAuraAPI.java` (`AURA_TYPES`: overworld `0x89cc37`, nether `0x871c0c`, end `0x302624`, other `0x2fa8a0`).

- `create(level, pos)`: `aura = IAuraChunk.getAuraInArea(level, pos, 30)`; `aura <= -100000` gives `naturesaura:vacuum_bottle`; `aura >= 100000` gives a typed `naturesaura:aura_bottle` after draining `20000` from `getHighestSpot(level, pos, 30, pos)` and setting `naturesaura:aura_bottle_data {aura_type}` to `IAuraType.forLevel(level)`; in between it returns empty.
- Triggers: the **empty bottle's dispenser behaviour** (registered in the `ItemAuraBottle` constructor: with air in front, fill at the offset; otherwise drop the empty bottle) and the **rebottling bottle's right-click in air** (`bottle_two_the_rebottling`, `EventHandler.onRightClick`: `create` at the player's block position, consume one bottle, play `bottle.fill_dragonbreath`, swing).
- `IAuraType.forLevel`: the registered type present in the level with the highest priority; `TYPE_OTHER` (priority `Integer.MIN_VALUE`) otherwise. The port's dimension ids: `minecraft:overworld`, `minecraft:the_nether`, `minecraft:the_end`, else `other`.

### The change

The tree already carried the fill at 0.2.40 (from the previous session on c666da0, unpublished); this slice re-cut it to the campaign pin and repaired the 26.4.1 harness:

- `src/runtime.rs`: `AURA_BOTTLE_RADIUS` (30), `AURA_BOTTLE_DRAIN` (20,000), `BottleFill { Vacuum, Aura, Empty }`, `aura_bottle_fill(area)` (thresholds at `<= -100_000` and `>= 100_000`), `aura_type_for_dimension(dimension)`, unit tests `a_bottle_fills_from_a_rich_area_and_vacuums_a_debt` and `the_bottle_type_is_the_dimensions_aura_type` (134 tests total).
- `src/lib.rs`: `AuraBottleData` component (`naturesaura:aura_bottle_data`, `{aura_type: string}`), `fill_bottle` / `complete_fill` (drains 20,000 from the highest spot in radius 30 — a real drain, upstream `drainAura`), `BottleDispensePart` (`ItemPart::dispense_item` on the empty bottle), `RebottlingPart` (`ItemPart::use_item` on `bottle_two_the_rebottling`).
- `tools/e2e.sh` phase AS (one default leg): a rich area (radius-30 area 1,000,000) gives a `naturesaura:overworld`-typed bottle for exactly 20,000 drained (spot 0 -> -20000, area 1,000,000 -> 980,000); an area tuned to 0 gives nothing; a -200,000 area gives `naturesaura:vacuum_bottle` with no drain; a complete altar's parsed 10,000-aura container is unchanged across the fill (differential: the altar's own container is not the source, `ItemAuraBottle` reads the chunk spots); a dispenser of empty glass bottles dispenses a typed bottle at a fresh area; `SELFTEST=aura-bottle` inverts the filled bottle's type assertion (`naturesaura:overworld` expected vs `naturesaura:end`) to `EXIT:1`.
- `tools/assemble_content.py`: unchanged this slice (`aura_bottle` and its overlay layer were carried in 0.2.35).

### Re-cut to `ee172b7` (2026-12-25)

`ports/tools/repin-port.sh naturesaura --bump patch --apply`: `0.2.40 -> 0.2.41`, `game 26.3 -> 26.4.1`, `horizon -> ee172b7b26ebc080a62d0914363e5e3c4de68c84`, `mixins 4b21053b…` unchanged, `.horizon/sdk/` staged from `ports/_shared/sdk/ee172b7/`; `Cargo.toml` synced to `0.2.41`. `tools/e2e.sh`: default shared-binary path `ports/_shared/bin/horizon-c666da0` -> `horizon-ee172b7`, default `RES` -> `.../horizon-client/26.4.1`.

Two `ee172b7` surface changes fixed (compile red run `51607839290`: `fmt EXIT:0`, `unit EXIT:101` with `E0053` + `E0560`, e2e skipped by `needs: ladder`):

- `BlockPart::neighbor_changed` takes `&mut dyn LevelTicksHost` again at `ee172b7` (was `&mut dyn LevelWriteHost` at c666da0); `GoldPowderPart::neighbor_changed` signature restored.
- `ModContainer` has no `facing` field at `ee172b7`; the altar's `ModContainer` literal's `facing: None` removed.

### Harness repairs on 26.4.1 (no asserted value changed)

- **Phase AB (Nether ore-spawn):** at 26.4.1 `ctl interact` on the spot cell hit the standing `nether_grass` carrier left by the powder-free boundary leg, so the `ore_spawn` powder was never placed and the cell stayed `minecraft:netherrack` (red runs `51609915178`, `51668870582`, `51673534801`). Fix: kill every `naturesaura:effect_inhibitor` carrier within 8 blocks of the spot, detach the camera, place the `ore_spawn` powder on a `minecraft:netherrack` cell at `ONX + 3` (still inside its 30-block reach of the spot), and assert the new carrier's parsed component is `naturesaura:ore_spawn` before uncovering the target. Green in run `51683783400`: `spawned minecraft:iron_ore is the first member of iron.json (weight 3000, oracle: the carried nether tag files); drain 28000`.
- **Phase AH (ancient leaves empty-container decay):** at `random_tick_speed 100` the freshly converted `naturesaura:decayed_leaves` decayed to `minecraft:air` before the 5-tick poll read the intermediate state (red run `51677073245` on 26.4.1: source read `minecraft:air`, expected `naturesaura:decayed_leaves`). Fix: `random_tick_speed 30` and `AH_MAX_POLLS 80` (400-tick window); green run: `ancient leaves at 3080,200,40: container drained to parsed 0 by replenishing, then -> naturesaura:decayed_leaves within 4 polls of the 400-tick window at random_tick_speed 30`.
- One diagnostic `log::warn!` I added to `ore_spawn_at` failed the ladder (`E0433`, no `log` crate in the SDK crate, run `51667490150`) and was removed before the green run.

### Red/green history (hosted)

| run | backend | outcome |
|---|---|---|
| `51401275288` | github | old pin, fmt red (`EXIT:1`) |
| `51408777291` | github | old pin unit red: `a_bottle_fills_from_a_rich_area_and_vacuums_a_debt` and `the_bottle_type_is_the_dimensions_aura_type` FAILED with `not yet implemented` (`132 passed; 2 failed`), `EXIT:101` |
| `51452108242` | sengi | c666da0 green, 0.2.40: 134 tests, package 207,960 B `6da42e8a…`, default `PASS` + `EXIT:0`, `SELFTEST=aura-bottle` `EXIT:1`, 7 frames |
| `51607839290` | github | ee172b7 compile red: `E0053` `neighbor_changed` + `E0560` `ModContainer.facing`, `unit EXIT:101`, e2e skipped |
| `51609915178` | github | ee172b7 ladder green (134); e2e red at the AB oracle (netherrack stayed netherrack: carrier interception) |
| `51667490150` | github | ladder unit red `E0433` (`log` crate), `fmt EXIT:0` |
| `51668870582` | github | ladder green; e2e red at the new AB powder-carrier assertion (`nether_grass` carrier still at the cell) |
| `51673534801` | github | ladder green; e2e red at the same AB powder-carrier assertion (kill radius `..4` missed a second carrier) |
| `51677073245` | github | ladder green; AB passed (`minecraft:iron_ore`); e2e red at phase AH (source read `minecraft:air`) |
| `51683783400` | github | **the delivered run** at ee172b7 (head `3e16656`): ladder green, 134 tests, default `PASS` + `EXIT:0` with phase AS, `SELFTEST=aura-bottle` `EXIT:1`, 7 frames, package 208,108 B `b49d80be…` |

### Green, hosted (run `51683783400`, head `3e16656…`)

| Check | Result |
|---|---|
| Runtime tests | **134 passed**, 0 failed (`unit.log`: `running 134 tests` / `test result: ok. 134 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`) |
| Lints | `cargo clippy --all-targets -- -D warnings` `EXIT:0`, 0 warnings |
| Formatting | `cargo fmt --check` `EXIT:0` |
| Package, twice | 208,108 B, `BUILD1_SHA256=BUILD2_SHA256=b49d80becd543238427c1604865f9ee862537fe8c52e692d422b93d584205865`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=ee172b7b26ebc080a62d0914363e5e3c4de68c84` (`package-manifest.txt`) |
| Registry check | `naturesaura 0.2.41 (native-mod, format native-1/ee172b7b26…/4b21053b…, for 26.4.1)`, 208108 bytes, SHA-256 `b49d80be…5865`, `EXIT:0` |
| Fits the pin | `ee172b7  made for`, `EXIT:0` |
| In-game (default leg) | `PASS:` + **`EXIT:0`**, phase AS included (`e2e-human.log`) |
| Can fail | `SELFTEST=aura-bottle` (attempt 2): `FAIL: the aura bottle's type (selftest: must fail) is naturesaura:overworld, expected naturesaura:end` + **`EXIT:1`** (`e2e-selftest.log`) |
| Screenshot gate | `screenshot gate: 7 PNG frame(s) captured in the default e2e leg`; `SHOT_GATE=PASS run=51683783400 mod=naturesaura frames=7` |
| Package gate | `verify-sdk-package.py naturesaura` **1/1** (134 tests, 0 clippy warnings, package matches the tree) |

Phase AS, verbatim from `e2e-human.log`:

```
== AS: the aura bottle fills from the area, empties in the window and vacuums a debt; the dispenser fills one too ==
  Nature's Aura at 4600, 200, 40 (radius 30): area=1000000 base=1000000 spots=0 count=0
  data get entity @s Inventory: Player73941 has the following entity data: [{count: 1, Slot: 0b, id: "naturesaura:bottle_two_the_rebottling"}, {components: {"naturesaura:aura_bottle_data": {aura_type: "naturesaura:overworld"}}, count: 1, Slot: 1b, id: "naturesaura:aura_bottle"}]
  Aura spot at 4600, 200, 40: -20000
  Nature's Aura at 4600, 200, 40 (radius 30): area=980000 base=1000000 spots=-20000 count=1
  Nature's Aura at 4600, 200, 40 (radius 30): area=0 base=1000000 spots=-1000000 count=1
  Nature's Aura at 4600, 200, 40 (radius 30): area=-200000 base=1000000 spots=-1200000 count=7
  Nature's Altar at 4600, 200, 40: complete=1 aura=10000/500000 timer=0 recipe=none slot=empty area=-200000
  Nature's Altar at 4600, 200, 40: complete=1 aura=10000/500000 timer=0 recipe=none slot=empty area=-200000
  data get entity @s Inventory: Player73941 has the following entity data: [{components: {"naturesaura:aura_bottle_data": {aura_type: "naturesaura:overworld"}}, count: 1, Slot: 0b, id: "naturesaura:aura_bottle"}]
  Aura spot at 4660, 201, 40: -20000
  aura bottle at 4600,200,40: a rich area gave a naturesaura:overworld bottle for exactly 20,000 drained (spot 0 -> -20000), an area tuned to 0 gave nothing, a -200,000 area gave naturesaura:vacuum_bottle with no drain, a complete altar's parsed 10,000-aura container stayed 10,000 across the fill, and a dispenser of empty glass bottles dispensed a typed bottle: ItemAuraBottle.create as upstream
```

### Delivery (0.2.41)

`ports/naturesaura/naturesaura.hmod`: **208,108 B**, SHA-256 `b49d80becd543238427c1604865f9ee862537fe8c52e692d422b93d584205865`, deployed by `gh-slice.sh mirror` from the hosted `hmod-package-51683783400` artifact (`package-manifest.txt`: `BUILD1_SHA256=BUILD2_SHA256=b49d80be…`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=ee172b7b26ebc080a62d0914363e5e3c4de68c84`). Registry `main` carried naturesaura up to **0.2.39** at the gate; no open PR for the id, so 0.2.41 was unpublished at that point.

### Coverage moved by this slice

| Family | In 0.2.39 | Status | Proof |
|---|---|---|---|
| the aura bottle's fill (`ItemAuraBottle.create`: radius-30 area, `>= 100,000` typed bottle with 20,000 drained from the highest spot, `<= -100,000` vacuum bottle, empty in between; `IAuraType.forLevel` type) | carried item + component only, not ported | **tested** | 2 unit tests (`a_bottle_fills_from_a_rich_area_and_vacuums_a_debt`, `the_bottle_type_is_the_dimensions_aura_type`); phase AS legs 1-3: `naturesaura:overworld` bottle, spot 0 -> -20000, area 1,000,000 -> 980,000; area 0 gives nothing; -200,000 gives `naturesaura:vacuum_bottle` with no drain; complete altar container stays 10,000 across the fill; `SELFTEST=aura-bottle` inverts the type assertion to `EXIT:1` |
| the empty bottle's dispenser behaviour | not ported | **tested** | phase AS leg 5: a dispenser of `minecraft:glass_bottle` at a fresh area dispenses a typed `naturesaura:aura_bottle` (drain spot 0 -> -20000, parsed component `naturesaura:overworld`) |
| the rebottling bottle's right-click fill (`bottle_two_the_rebottling`) | not ported | **tested** | phase AS legs 1-4: `ctl use-item` in air consumes one rebottling bottle, fills the typed bottle / vacuum bottle / nothing in the window; sound `bottle.fill_dragonbreath` plays |
| the aura bottle's per-type item tint (`IColorProvidingItem.getItemColor`: `tintIndex > 0 ? getType(stack).getColor() : 0xFFFFFFFF`; colours overworld `0x89cc37`, nether `0x871c0c`, end `0x302624`, other `0x2fa8a0`) | — | **not ported** | no item tint source registered; `register_item_tint_sources` + `item_tint_source` exist at the pin (next slice) |
| the bottle's `getName` translatable type suffix | — | **not ported** | no item name surface in the slice |

Visual: screenshots read-open 7 frame(s), sha256 41bc07d0a35b5311e390e4561897fbfaaa943dba4d4c9bea1391b0bb0509d0d0 fbf18f47716c47419096e79622741174759d8d8b4b5f241ddd7e1caf4da2ec9f ccd6f40d280979263ead496fcf3115d86f843686a3450a29303ebd45593a97d8 032ed500f224b4c666a1ca0b31070fdb471b02eddccd1aeb20a3fd19eba8aec8 f714c83704e39ec936a19d8bfdf889ec3b7280ba353b3d2de0b0e9c1b4b9eab0 293369481d6a20158ab9558b6990c0ce5cef76586bd7998174c62ebc8c7e448f 9791a66cff0304f31c8cfb0bc301048caf93b5f468a17c69caaac27ad6c79b38, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried
CF: Cloudflare artefact-level release validation after `publish.py naturesaura 0.2.41` -> PR 4024 https://github.com/horizon-rust/horizon-mods/pull/4024 (versions 0.2.41, 0.2.39, ...; asset 208108 B sha256 b49d80becd543238427c1604865f9ee862537fe8c52e692d422b93d584205865).
ROUTE_DECISION backend=cloudflare kind=release_validation_result mod=naturesaura version=0.2.41 build=6d660974-4138-4e07-9e95-43c3770782a5 trigger=push_event outcome=success version_id=d7afb094-ad77-4d0c-949a-9e48289ed3d9 sha256=b49d80becd543238427c1604865f9ee862537fe8c52e692d422b93d584205865 size=208108
BUILD_UUID=6d660974-4138-4e07-9e95-43c3770782a5
VERSION_ID=d7afb094-ad77-4d0c-949a-9e48289ed3d9
LIVE_VALIDATION=PASS mod=naturesaura version=0.2.41 sha256=b49d80becd543238427c1604865f9ee862537fe8c52e692d422b93d584205865 size_bytes=208108
EXIT:0
Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the aura bottle's per-type item tint (`ItemAuraBottle.getItemColor` -> `tintIndex > 0 ? ARGB32.opaque(type.getColor()) : 0xFFFFFFFF`; overworld `0x89cc37`, nether `0x871c0c`, end `0x302624`, other `0x2fa8a0`), the client half the carried `aura_bottle_overlay.png` layer does not colour. Gap line, verbatim from this slice's coverage table: *"the aura bottle's per-type item tint (`IColorProvidingItem.getItemColor`: `tintIndex > 0 ? getType(stack).getColor() : 0xFFFFFFFF`; colours overworld `0x89cc37`, nether `0x871c0c`, end `0x302624`, other `0x2fa8a0`) | not ported | no item tint source registered (`register_item_tint_sources` + `item_tint_source` exist at the pin)"*.
- **Why it fits:** `deep`/client shape on a carried item — the pin stamps `Hooks::register_item_tint_sources` (`hooks/register_item_tint_sources.rs`) and `item_tint_source` (`hooks/item_tint_source.rs`), so the work is one registration plus a pure runtime colour rule, no new block or machine.
- **In-game assertion:** give the player an overworld-typed and an end-typed `naturesaura:aura_bottle`, open the inventory and capture one frame in the same default leg; assert the overlay pixels of the overworld bottle carry the green `0x89cc37` ratio and the end bottle has no green overlay (differential), with a `SELFTEST=bottletint` leg inverting the overworld bottle pixel assertion to `EXIT:1`. First step: read the carried `aura_bottle` item model definition and `aura_bottle_overlay.png` for a `tintindex` (if none, ship the model with `tintindex` on the overlay layer before registering the source).

## Slice: the aura bottle's per-type item tint and the PR #4024 texture compliance fix (0.2.42, recorded 2026-12-26)

### The family and the gap line

Previous `## Next slice`, verbatim: *"the aura bottle's per-type item tint (`ItemAuraBottle.getItemColor` -> `tintIndex > 0 ? ARGB32.opaque(type.getColor()) : 0xFFFFFFFF`; overworld `0x89cc37`, nether `0x871c0c`, end `0x302624`, other `0x2fa8a0`), the client half the carried `aura_bottle_overlay.png` layer does not colour. Gap line, verbatim from this slice's coverage table: 'the aura bottle's per-type item tint (`IColorProvidingItem.getItemColor`: `tintIndex > 0 ? getType(stack).getColor() : 0xFFFFFFFF`; colours overworld `0x89cc37`, nether `0x871c0c`, end `0x302624`, other `0x2fa8a0`) | not ported | no item tint source registered (`register_item_tint_sources` + `item_tint_source` exist at the pin)'"*.

This slice also closes the **PR #4024 reviewer block** on 0.2.41: NikitaMGrimm found eight Mojang-derived textures under `assets/naturesaura/textures/` (`block/golden_leaves.png` exact oak_leaves, `block/oak_generator_bottom.png` exact oak_log_top, `item/aura_bottle.png` exact glass_bottle, `block/nether_grass.png` 194/256 netherrack pixels, `block/oak_generator_top.png` 192/256 oak_log_top, `block/oak_generator.png` 144/256 oak_log, `item/gold_powder.png` recoloured redstone, `item/effect_powder.png` recoloured redstone). The package now carries **zero Mojang-derived texture bytes**.

### Upstream semantics (tag 41.10, `70b93d37…`)

`ItemAuraBottle.getItemColor`: `tintIndex > 0 ? ARGB32.opaque(getType(stack).getColor()) : 0xFFFFFFFF`; `NaturesAuraAPI.AURA_TYPES` colours overworld `0x89cc37`, nether `0x871c0c`, end `0x302624`, other `0x2fa8a0`. A missing, empty or unknown `naturesaura:aura_bottle_data` aura type reads as `TYPE_OTHER`.

### The change

- `src/runtime.rs`: `aura_bottle_tint(aura_type)` implements the four colours + unknown/empty -> `0x2fa8a0`; the test `an_aura_bottle_tint_is_its_types_colour` (red in run `51761102708`) is green (135 tests).
- `src/lib.rs`: `AURA_BOTTLE_TINT_SOURCE = "naturesaura:aura_bottle"`; `Hooks::register_item_tint_sources` pushes the source; `Hooks::item_tint_source` reads the stack's `AuraBottleData` component and answers `aura_bottle_tint`. The carried `assets/naturesaura/items/aura_bottle.json` model now declares two `tints`: index 0 `minecraft:constant` white (`0xFFFFFF`, the untinted `layer0` body) and index 1 `naturesaura:aura_bottle` (the `layer1` overlay).
- `tools/gen_textures.py` (new, stdlib-only, `--check`): paints five own 16x16 textures (our pixels; zero pixel matches to any vanilla texture) and removes the three exact copies:
  - `block/golden_leaves.png` `940300243c1efd72fcaad15c022039f1b31764758608c72777e5039becd4e8cc` -> **deleted**, model `minecraft:block/oak_leaves`
  - `block/oak_generator_bottom.png` `37d692a4b34ca1644b9a37102943fe1ce77b486bd0952b7556202fd4d9a25015` -> **deleted**, model `minecraft:block/oak_log_top`
  - `item/aura_bottle.png` `e4a876ebc24f259e22b2920915fc7266409b27f5223ccaf87601019b0633c1c5` -> **deleted**, model `minecraft:item/glass_bottle`
  - `block/nether_grass.png` `740e5545a0cf493696e807bf29f71aff08d5507dbf2f5b78e133de56415bc2d3` -> `f4a6fc6d4fd0758a20f69cf9494b7547c77279d5797a3054faac9060675dafa0`
  - `block/oak_generator_top.png` `4a207f6d2af1a6147e5e41127c3f735e0c6774e729b88236e0a7dd84d703e794` -> `6ba250ca63ac6775d00df2bd0e5b2d98ab79aefa11a72e7d5963939f72754aca`
  - `block/oak_generator.png` `9f3b1fba53e19e6f8dbad816eaae00243920c7204f71c1c4b8ee79958ce90289` -> `9195ccd99c06df1b8657cd601653d5bec36b689b53c7681a5990a12faa9e4d79`
  - `item/gold_powder.png` `0c47dee2e3894df8754f1af741a0d7c9df8a36f098238bb77b236556bf0fd69e` -> `0a5d3c4bd994375e6b92d8b7c092829fc311940c2b7c98dec3e5efe1c8b2950f`
  - `item/effect_powder.png` `ab34c56de1230baafe9d251661958a8d6e2309aced33c823b229f581c4bff4bb` -> `e618b0050221373622c3e67cfc59db268ef7d3d9ca803a18bee2ea194ccc7a61`
- `tools/assemble_content.py`: excludes the eight jar textures from `CARRIED`, calls `gen_textures.write_all()`, applies the three model overrides (vanilla sprites) and writes the aura bottle's two tint entries. `python3 tools/gen_textures.py --check` exits 0 (`5 own textures match the generator, 3 vanilla-copy files absent`). Whole-tree scan of every remaining texture against the prepared 26.4.1 vanilla atlas found no exact or near copy (max opaque-pixel overlap < 20%; our five own textures have zero matching opaque pixels); `unzip -l naturesaura.hmod` confirms the three removed files are absent and the five new hashes are in the package.

### Red/green history (hosted)

| run | backend | outcome |
|---|---|---|
| `51761102708` | github | TDD red from the prior session: 134 passed, 1 failed `an_aura_bottle_tint_is_its_types_colour` (`not implemented: the aura bottle's per-type tint`), `EXIT:101`; e2e skipped by `needs: ladder` |
| `51900436831` | github | fmt red: `Diff in src/lib.rs:80` (`BlockEntityTicksEvent`/`BlockEntityTickEvent` order), `EXIT:1` |
| `51900864126` | github | **the delivered run** (`workflow_dispatch`, `selftest_name=bottletint`, head `b4a3c5b`): ladder green, 135 tests, default `PASS` + `EXIT:0` with phase AT, `SELFTEST=bottletint` inverted `EXIT:1`, 8 frames, package 204,724 B `02dd9c86…` |

### Green, hosted (run `51900864126`, head `b4a3c5b…`)

| Check | Result |
|---|---|
| Runtime tests | **135 passed**, 0 failed (`unit.log`: `running 135 tests` / `test result: ok. 135 passed; 0 failed`) |
| Lints | `cargo clippy --all-targets -- -D warnings` `EXIT:0`, 0 warnings |
| Formatting | `cargo fmt --check` `EXIT:0` |
| Package, twice | 204,724 B, `BUILD1_SHA256=BUILD2_SHA256=02dd9c86fca4ace1c7984a878ee9a9b44c89166d8d84625a72584c12aff2b2ce`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=ee172b7b26ebc080a62d0914363e5e3c4de68c84` |
| Registry check | `naturesaura 0.2.42 (native-mod, format native-1/ee172b7b26…/4b21053b…, for 26.4.1)`, 204724 bytes, SHA-256 `02dd9c86…b2ce`, `EXIT:0` |
| Fits the pin | `ee172b7  made for`, `EXIT:0` |
| In-game (default leg) | `PASS:` + **`EXIT:0`**, phase AT included (`e2e-human.log`) |
| Can fail | `SELFTEST=bottletint`: `FAIL: the aura bottle's green overlay is there (324 left, 0 right) - the inversion is not empty` and `FAIL: the aura bottle pixel assertion inverted (selftest: must fail): the overworld bottle's overlay is green` + **`EXIT:1`** (`e2e-selftest.log`) |
| Screenshot gate | `screenshot gate: 8 PNG frame(s) captured in the default e2e leg`; `SHOT_GATE=PASS run=51900864126 mod=naturesaura frames=8` |
| Package gate | `verify-sdk-package.py naturesaura` 1/1 |

Phase AT, verbatim from `e2e-human.log`:

```
== AT: the aura bottle's overlay is tinted the dimension's aura type, the body stays untinted ==
  data get entity @s Inventory: Player00904 has the following entity data: [{components: {"naturesaura:aura_bottle_data": {aura_type: "naturesaura:overworld"}}, count: 1, Slot: 0b, id: "naturesaura:aura_bottle"}, {components: {"naturesaura:aura_bottle_data": {aura_type: "naturesaura:end"}}, count: 1, Slot: 8b, id: "naturesaura:aura_bottle"}]
bottle tint frame 1280x720: green_left=324 green_right=0 cork_left=45 cork_right=45 strongest=(137, 204, 55)
the aura bottle's overlay renders the overworld green (324 pixels, strongest (137, 204, 55) ~ 0x89cc37) over its untinted body (45 cork pixels), while the end-typed bottle has no green overlay (0); end colour (48, 38, 36) and cork (212, 109, 73)
```

### Delivery (0.2.42)

`ports/naturesaura/naturesaura.hmod`: **204,724 B**, SHA-256 `02dd9c86fca4ace1c7984a878ee9a9b44c89166d8d84625a72584c12aff2b2ce`, deployed by `gh-slice.sh mirror` from hosted `hmod-package-51900864126` (`package-manifest.txt`: two builds identical, `CHECK_EXIT=0`, `FITS_EXIT=0`). 208 archive entries; no `Cargo.lock`; the three deleted vanilla-copy textures are absent.

### Coverage moved by this slice

| Family | In 0.2.41 | Status | Proof |
|---|---|---|---|
| the aura bottle's per-type item tint (`ItemAuraBottle.getItemColor`: `tintIndex > 0 ? ARGB32.opaque(type.getColor()) : 0xFFFFFFFF`; overworld `0x89cc37`, nether `0x871c0c`, end `0x302624`, other `0x2fa8a0`) | not ported | **tested** | unit test `an_aura_bottle_tint_is_its_types_colour` (four types + empty/unknown); phase AT: overworld-typed bottle at hotbar.0 green overlay (`green_left=324`, strongest `(137, 204, 55)`, cork `45` px untinted) vs end-typed bottle at hotbar.8 no green (`green_right=0`); `SELFTEST=bottletint` inverts to `EXIT:1`; frame read-open |
| PR #4024 texture compliance (8 Mojang-derived textures) | 8 jar-derived files shipped | **tested** | 3 exact copies deleted and models reference vanilla sprites; 5 own textures painted by `tools/gen_textures.py --check` (exit 0); package listing/hashes verified; whole-assets vanilla scan clean; frames read-open show the own gold-powder sprite and vanilla glass-bottle body |
| the bottle's `getName` translatable type suffix | — | **not ported** | next slice (`item_name` hook exists at the pin; carried lang keys `item.naturesaura.aura_bottle.<type>`) |

Visual: screenshots read-open 8 frame(s), sha256 78e8d0fdf99ea0c646ab25c7598ea4b623dd7dc78f1553449a71d792f034716d b9f33e0ee5a2a1375d7f505463a1f02b491116315ff8e33150611cdd28aad782 9da3585ab728b4052730658232b021e2b66a7d16a7d51ecbffaa40e583c4d95b 1d48dc1ce4c2bf53a9906df321bd67cbd67825fc8d414432e39a05103bbdd275 f3dd37cf847593bf1cb6b6325e74e8c8d81a29663c3f1c27f9c556232f8fd1da 936d96dc779d73d8b2d29233e189b40fb1569ebfeaffc79d6354b73363182767 11b135ba792dd3cb854bf1fbeaafa2f40d44b9390b445e0462055bc266d357dd aa1eb40081ebdcd0bd98e2dd48ce1d6dccd5df7e6a65ea56a03eee5acbce865e, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried
CF: Cloudflare artefact-level release validation after `publish.py naturesaura 0.2.42` -> PR 4024 https://github.com/horizon-rust/horizon-mods/pull/4024 (versions 0.2.42, 0.2.41, 0.2.39, ...; asset 204724 B sha256 02dd9c86fca4ace1c7984a878ee9a9b44c89166d8d84625a72584c12aff2b2ce).
ROUTE_DECISION backend=cloudflare kind=release_validation_result mod=naturesaura version=0.2.42 build=3629d4ab-1203-4552-9a01-bea821af8e85 trigger=push_event outcome=success version_id=333a5d64-d0b6-45da-b0ea-047f85de3b4d sha256=02dd9c86fca4ace1c7984a878ee9a9b44c89166d8d84625a72584c12aff2b2ce size=204724
BUILD_UUID=3629d4ab-1203-4552-9a01-bea821af8e85
VERSION_ID=333a5d64-d0b6-45da-b0ea-047f85de3b4d
LIVE_VALIDATION=PASS mod=naturesaura version=0.2.42 sha256=02dd9c86fca4ace1c7984a878ee9a9b44c89166d8d84625a72584c12aff2b2ce size_bytes=204724
EXIT:0
Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the aura bottle's `getName` translatable type suffix (`ItemAuraBottle.getName`: `super.getName(stack)` + `.naturesaura:aura_bottle.<type>`? read `ItemAuraBottle` at tag `41.10` first — the carried `lang/en_us.json` already has `item.naturesaura.aura_bottle.naturesaura:overworld` = "Bottled Sunlight", `.nether` = "Bottled Ghosts", `.end` = "Bottled Darkness", `.other` = "Bottled Substance"). Gap line, verbatim from this slice's coverage table: *"the bottle's `getName` translatable type suffix | not ported | next slice (`item_name` hook exists at the pin; carried lang keys `item.naturesaura.aura_bottle.<type>`)"*.
- **Why it fits:** `deep`/client-adjacent shape on the same carried item — the pin stamps `Hooks::item_name` (`hooks/item_name.rs`: both sides, `ItemPart` scope `stack`, returns `Option<Text>`, replacing `minecraft:item_name` but not `minecraft:custom_name`), so the work is one `ItemPart` method plus a pure runtime rule mapping the `aura_bottle_data` aura type to the four carried translation keys (with `TYPE_OTHER` fallback), no new block or machine.
- **In-game assertion:** give the player an overworld-typed and an end-typed `naturesaura:aura_bottle` in hotbar.0 and hotbar.8, open the inventory and hover each slot (or select it in the hotbar and read the selected-item tooltip frame); assert the rendered tooltip / `ctl narration` text is "Bottled Sunlight" for the overworld bottle and "Bottled Darkness" for the end bottle (and "Bottled Substance" for an untyped bottle), with `SELFTEST=bottlename` inverting the overworld name assertion to `EXIT:1`.

## Slice: the second PR #4024 texture round — own nether-grass top and rebottling bottle, and the 0.2.41/0.2.42 record removal (0.2.43, recorded 2026-12-26)

### The block and the reviewer comment

NikitaMGrimm's 2026-12-26T06:56:50Z comment on PR #4024: the eight 0.2.42 textures are fixed, but two more under `assets/naturesaura/textures/` are made from Minecraft's own textures:

- `block/nether_grass_top.png` ← `block/grass_block_top.png`, recoloured pixel for pixel (only a few of its brightest pixels differ), since 0.2.39;
- `item/bottle_two_the_rebottling.png` ← `item/glass_bottle.png` moved 3 pixels left with the cork removed: 33 of its 42 pixels exact copies, since 0.2.41.

Asked to draw our own for these two and, when adding the new version, remove the 0.2.41 and 0.2.42 entries because both packages contain these textures.

### The change

- `tools/gen_textures.py`: paints seven own 16x16 textures now, adding:
  - `block/nether_grass_top.png` — our own dark nether ground with scattered green tufts (own 5-colour palette, 0 exact colour overlap with any vanilla 26.4.1 same-size texture); old `1d057bd1da84a003ccd3211922a8cb145d4100aa68434482e464e99a62da0588` -> new `001f8c16a7f06d95f77c137e395c5c38dd6b929df9f9f91829ae077ebf6b3d26`.
  - `item/bottle_two_the_rebottling.png` — our own round-bottom green glass flask with a tan cork (own 6-colour palette, 80 opaque pixels, 0 exact colour overlap); old `071812f21968490ec8a5cadbcf51b6e4b9dee033cb7b09a6823ce1b0536ecd15` -> new `b45f62cfb6c5c37016917eb505630bb4c433ec03b1cfd95634fdfa8541b0d96e`.
- `tools/assemble_content.py`: `MOJANG_DERIVED_TEXTURES` now has ten entries (adds the two files), so they are excluded from `CARRIED` and `gen_textures.write_all()` paints them; `python3 tools/assemble_content.py` regenerated 200 files under `assets/` and `data/` with only those two textures differing from 0.2.42.
- `horizon-mod.toml` / `Cargo.toml`: version 0.2.42 -> 0.2.43. Pin unchanged at `ee172b7b26ebc080a62d0914363e5e3c4de68c84` / `4b21053b491513f3991272cca1898e39889de06c`, game 26.4.1.
- `python3 tools/gen_textures.py --check` -> `gen_textures.py --check: 7 own textures match the generator, 3 vanilla-copy files absent` (exit 0).

### Whole-assets scan (recolour / shift / crop / overlay)

All 32 PNGs under `ports/naturesaura/assets/naturesaura/textures/` were compared against all 4,010 PNGs of the prepared 26.4.1 vanilla atlas (same-size exact, all translations ±8 px, affine + exact functional-colour-mapping recolour tests, Spearman luminance, and exact/NCC crop search inside larger vanilla textures). The scan found exactly the two reviewer-reported derivations and no others:

- `block/nether_grass_top.png` vs `block/grass_block_top.png`: 100% mask overlap, functional recolour consistency 0.984, Spearman 0.938 (every grey 112..174 maps to a single green; the brightest pixels clamp);
- `item/bottle_two_the_rebottling.png` vs `item/glass_bottle.png` (and `potion.png`): 33/42 = 78.6% exact pixels at shift [3, 0], affine R² 1.0, functional consistency 1.0.

Other matches were coincidental edge-shift overlaps of ≤9 pixels with no mapping consistency (`vacuum_bottle.png` max 13/50 = 26% exact pixels with 22-pixel overlap and mask IoU 0.24 against `glass_bottle.png` — a distinct silhouette/palette, passed by the reviewer; `aura_bottle_overlay.png` 0 colour overlap and 0 mask overlap with `glass_bottle.png`; `nature_altar.png` 41/192 grey overlap with `smooth_stone.png` but Spearman 0.35, R² 0.02). After replacing the two files, both new textures have zero derivative signal and zero exact colour overlap with any same-size vanilla texture; the registry's own scanner `python3 -I texture_review.py ports/naturesaura/naturesaura.hmod` prints `No matching Minecraft textures found.` (exit 0).

### Red/green history (hosted)

| run | backend | outcome |
|---|---|---|
| `51960942882` | github | **the delivered run** (`workflow_dispatch`, `selftest_name=bottletint`, head `853c649287672e7752579ecbd7ee7e38265feaa3`): ladder success, e2e success; 135 tests; fmt/clippy EXIT:0; package x2 byte-identical 203,988 B `4c96c8fa…`; CHECK/FITS EXIT:0; default e2e `PASS` + `EXIT:0`; inverted `SELFTEST=bottletint` `FAIL` + `EXIT:1`; 8 frames `SHOT_GATE=PASS` |

No red run was needed for this asset-only slice (no Rust source changed; the two textures are painted by the generator and verified by `--check`, the scan and the package listing; the full e2e harness ran unchanged).

### Green, hosted (run `51960942882`, head `853c649…`)

| Check | Result |
|---|---|
| Runtime tests | **135 passed**, 0 failed (`unit.log`: `running 135 tests` / `test result: ok. 135 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`) |
| Lints | `cargo clippy --all-targets -- -D warnings` `EXIT:0`, 0 warnings |
| Formatting | `cargo fmt --check` `EXIT:0` |
| Package, twice | 203,988 B, `BUILD1_SHA256=BUILD2_SHA256=4c96c8fa9333180656b427594d53ecdbad9fe82ed8b6226809fde47c1357c225`, `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=ee172b7b26ebc080a62d0914363e5e3c4de68c84` |
| Registry check | `naturesaura 0.2.43 (native-mod, format native-1/ee172b7b26…/4b21053b…, for 26.4.1)`, 203988 bytes, SHA-256 `4c96c8fa…c225`, `EXIT:0` |
| Fits the pin | `ee172b7  made for`, `EXIT:0` |
| In-game (default leg) | `PASS:` + **`EXIT:0`**, phases AS and AT included (`e2e-human.log`) |
| Can fail | `SELFTEST=bottletint`: `FAIL: the aura bottle pixel assertion inverted (selftest: must fail): the overworld bottle's overlay is green` + **`EXIT:1`** (`e2e-selftest.log`) |
| Screenshot gate | `screenshot gate: 8 PNG frame(s) captured in the default e2e leg`; `SHOT_GATE=PASS run=51960942882 mod=naturesaura frames=8` |
| Package gate | `verify-sdk-package.py naturesaura` **1/1** (135 tests, 0 clippy warnings, package matches the tree) |
| Texture scan | registry `texture_review.py` on the delivered `.hmod`: `No matching Minecraft textures found.` `EXIT:0` |

Phase AS/AT, verbatim from `e2e-human.log`:

```
  data get entity @s Inventory: Player40301 has the following entity data: [{count: 1, Slot: 0b, id: "naturesaura:bottle_two_the_rebottling"}, {components: {"naturesaura:aura_bottle_data": {aura_type: "naturesaura:overworld"}}, count: 1, Slot: 1b, id: "naturesaura:aura_bottle"}]
  Aura spot at 4600, 200, 40: -20000
  Nature's Aura at 4600, 200, 40 (radius 30): area=980000 base=1000000 spots=-20000 count=1
  Nature's Aura at 4600, 200, 40 (radius 30): area=0 base=1000000 spots=-1000000 count=1
  Nature's Aura at 4600, 200, 40 (radius 30): area=-200000 base=1000000 spots=-1200000 count=7
  Nature's Altar at 4600, 200, 40: complete=1 aura=10000/500000 timer=0 recipe=none slot=empty area=-200000
  data get entity @s Inventory: Player40301 has the following entity data: [{components: {"naturesaura:aura_bottle_data": {aura_type: "naturesaura:overworld"}}, count: 1, Slot: 0b, id: "naturesaura:aura_bottle"}]
  Aura spot at 4660, 201, 40: -20000
  aura bottle at 4600,200,40: a rich area gave a naturesaura:overworld bottle for exactly 20,000 drained (spot 0 -> -20000), an area tuned to 0 gave nothing, a -200,000 area gave naturesaura:vacuum_bottle with no drain, a complete altar's parsed 10,000-aura container stayed 10,000 across the fill, and a dispenser of empty glass bottles dispensed a typed bottle: ItemAuraBottle.create as upstream
== AT: the aura bottle's overlay is tinted the dimension's aura type, the body stays untinted ==
  data get entity @s Inventory: Player40301 has the following entity data: [{components: {"naturesaura:aura_bottle_data": {aura_type: "naturesaura:overworld"}}, count: 1, Slot: 0b, id: "naturesaura:aura_bottle"}, {components: {"naturesaura:aura_bottle_data": {aura_type: "naturesaura:end"}}, count: 1, Slot: 8b, id: "naturesaura:aura_bottle"}]
bottle tint frame 1280x720: green_left=324 green_right=0 cork_left=45 cork_right=45 strongest=(137, 204, 55)
  aura bottle tint at 4600,200,40: the overworld-typed bottle's overlay layer is the green 0x89cc37 tint over its untinted white body while the end-typed bottle's overlay has no green: ItemAuraBottle.getItemColor as upstream
```

### Delivery (0.2.43)

`ports/naturesaura/naturesaura.hmod`: **203,988 B**, SHA-256 `4c96c8fa9333180656b427594d53ecdbad9fe82ed8b6226809fde47c1357c225`, deployed by `gh-slice.sh mirror` from hosted `hmod-package-51960942882` (`package-manifest.txt`: two builds identical, `CHECK_EXIT=0`, `FITS_EXIT=0`). 208 archive entries; no `Cargo.lock`; the package carries the two new own textures (`block/nether_grass_top.png` `001f8c16…`, `item/bottle_two_the_rebottling.png` `b45f62cf…`). PR #4024 entry versions after the review-requested cleanup: `0.2.43, 0.2.39, 0.2.38, ...` (the 0.2.41 and 0.2.42 records removed because both packages contain the replaced textures).

### Coverage moved by this slice

| Family | In 0.2.42 | Status | Proof |
|---|---|---|---|
| PR #4024 second texture round (`block/nether_grass_top.png` recolour of `block/grass_block_top.png`; `item/bottle_two_the_rebottling.png` shifted copy of `item/glass_bottle.png`) | 2 jar-derived textures shipped | **tested** | `tools/gen_textures.py` paints both from own pixels; `--check` exit 0 (`7 own textures match the generator, 3 vanilla-copy files absent`); whole-tree scan (4,010 vanilla textures) clean; registry `texture_review.py` `No matching Minecraft textures found.` exit 0; package listing/hashes verified; frames read-open show the new own green corked flask in `as-aura-bottle.png` |
| PR #4024 record cleanup (remove the 0.2.41 and 0.2.42 `[[versions]]` records) | both records present | **tested** | entry versions list `0.2.43, 0.2.39, ...` verified on PR #4024 branch and in the PR diff |
| the bottle's `getName` translatable type suffix | — | **not ported** | next slice (`item_name` hook exists at the pin; carried lang keys `item.naturesaura.aura_bottle.<type>`) |

Visual: screenshots read-open 8 frame(s), sha256 ee450b35222869122206dcbac981bc6773fa257bb990d8735eb6555f362470ba a0f0a29af9739e0a06271d3b853664a1931b059dbd98279449a02d0b84cfa213 4c4d89066e57a5c8343261c81585e37617f60a72ae44ba63a1a49b8d07d99e90 414e10acc1023ec102ddd9e3560d4988fe828742db30f7e0e1f2bdb7506a7a1a 737d001b93d7f8ec9027fa9c2a34325bb74b3184b7afb6dbd63e103695d708ac da6dc9d508212e10bc92ac91ee4c58e07c6b94950681f2fd97e31c60a76ba966 0fcee7c196115e869db58871f4871c63495a8952aec29fbdcf9de261d3dc4a81 f7ca4c35e70e78678a8c3f2e15147128818c887bb989938e05d41454fcd76fea, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried
CF: Cloudflare artefact-level release validation after `publish.py naturesaura 0.2.43` -> PR 4024 https://github.com/horizon-rust/horizon-mods/pull/4024 (versions 0.2.43, 0.2.39, ...; the 0.2.41/0.2.42 records removed per review; asset 203988 B sha256 4c96c8fa9333180656b427594d53ecdbad9fe82ed8b6226809fde47c1357c225).
ROUTE_DECISION backend=cloudflare kind=release_validation_result mod=naturesaura version=0.2.43 build=dd21eac7-1d92-405e-85c8-5bd00c8f3ec9 trigger=push_event outcome=success version_id=60583bde-e479-41e7-ba44-1799f49d5b5c sha256=4c96c8fa9333180656b427594d53ecdbad9fe82ed8b6226809fde47c1357c225 size=203988
BUILD_UUID=dd21eac7-1d92-405e-85c8-5bd00c8f3ec9
VERSION_ID=60583bde-e479-41e7-ba44-1799f49d5b5c
LIVE_VALIDATION=PASS mod=naturesaura version=0.2.43 sha256=4c96c8fa9333180656b427594d53ecdbad9fe82ed8b6226809fde47c1357c225 size_bytes=203988
EXIT:0
Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the aura bottle's `getName` translatable type suffix (`ItemAuraBottle.getName`: `super.getName(stack)` + `.naturesaura:aura_bottle.<type>`; read `ItemAuraBottle` at tag `41.10` first — the carried `lang/en_us.json` already has `item.naturesaura.aura_bottle.naturesaura:overworld` = "Bottled Sunlight", `.nether` = "Bottled Ghosts", `.end` = "Bottled Darkness", `.other` = "Bottled Substance"). Gap line, verbatim from this slice's coverage table: *"the bottle's `getName` translatable type suffix | not ported | next slice (`item_name` hook exists at the pin; carried lang keys `item.naturesaura.aura_bottle.<type>`)"*.
- **Why it fits:** `deep`/client-adjacent shape on the same carried item — the pin stamps `Hooks::item_name` (`hooks/item_name.rs`: both sides, `ItemPart` scope `stack`, returns `Option<Text>`, replacing `minecraft:item_name` but not `minecraft:custom_name`), so the work is one `ItemPart` method plus a pure runtime rule mapping the `aura_bottle_data` aura type to the four carried translation keys (with `TYPE_OTHER` fallback), no new block or machine.
- **In-game assertion:** give the player an overworld-typed and an end-typed `naturesaura:aura_bottle` in hotbar.0 and hotbar.8, open the inventory and hover each slot (or select it in the hotbar and read the selected-item tooltip frame); assert the rendered tooltip / `ctl narration` text is "Bottled Sunlight" for the overworld bottle and "Bottled Darkness" for the end bottle (and "Bottled Substance" for an untyped bottle), with `SELFTEST=bottlename` inverting the overworld name assertion to `EXIT:1`.
