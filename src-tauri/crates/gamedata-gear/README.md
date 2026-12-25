# gamedata-gear

Turns the game's record of every item, rune, shard and summoner spell into its combat sheet
(`gamedata::gear`). Every number comes from the game; how an effect works is written once, under
the effect's name, in `src/items/recipes`, `src/runes` and `src/spells`. `crates/fighters` then
turns the sheets into what the simulator runs, and never looks at a name.

## Making the sheets

From `src-tauri/`, with the game's files in `target/gear/raw`:

```sh
cargo run -p gamedata-gear -- target/gear/raw target/fonte/base-nova target/gear/gear.json 16.24
```

It also prints what the detectors found: a number of the record that no recipe reads and nobody
explained in `src/detect/explained.txt`, or an explanation that is no longer needed. The few
numbers the record does not hold are in `src/written/list.rs`, each with where it comes from.

## What does not add up between owners

A piece adds up over owners unless it says otherwise in `Piece::shared`:

| In the recipe | Means | Used by |
|---|---|---|
| `.less_after(seconds, share)` | within `seconds` of the first, only `share` of the next one is left | Locket, Redemption, the Heal spell |
| `.one_at_a_time()` | a second owner's does nothing while the first one's holds | auras of one name, Carve, Unmake, Vow, Hatefog, Exhaust, Ignite |

Read whether the game's figure is the part **left** or the part **lost** before using it: Locket's
`DiminishedEffectMulitplier` is what is left, Redemption's `DiminishedEffect` what is lost.
`shared` is about the whole piece, so an item whose damage adds up and whose mark does not (Bloodsong)
gives two pieces. Where no text settles it, `out.review(...)` says what was assumed.

A bonus that decays evenly to nothing is written at the half it averages (`wearing_off`, as in
Stridebreaker's speed). A shield is not: `decays` tells which of them fade.

## Attacks that carry on-hit effects

| Effect | Means |
|---|---|
| `OnHitAgain` | the attack's own target takes the on-hit effects once more, the champion's included |
| `OnHitBeside` | the others the piece hits take them too (Runaan's Hurricane, Statikk Shiv) |
