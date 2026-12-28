# gamedata-kits

Turns the game's record of each champion into its combat sheet (`gamedata::kit`). The automatic
reading (`src/text`, `src/sheet`) comes first; a **complement** says what the files do not say in
numbers about how one champion works.

## Looking at a champion

From `src-tauri/`, with the game's files in `target/kits/raw`:

```sh
cargo run -p gamedata-kits -- show senna          # one sheet, as text
cargo run -p gamedata-kits -- target/kits/raw target/kits/kits.json   # all of them
```

`UNRESOLVED` lines are what could not be read. A `REVIEW complement: ...` line means a piece
names something the game no longer has: fix the name, never type the number. The other `REVIEW`
lines are numbers that cannot be right (`src/review/absurd.rs`): a projectile slower than walking,
an aimed key with no range, a ranged champion's line shorter than the attack, a dash with no length,
a sum with more figures than the key it follows has ranks.

## Writing a complement

Complements live in `src/complement/table/`, split in four runs of the alphabet so that people can
work side by side: `part1` (aatrox–hecarim), `part2` (heimerdinger–mordekaiser), `part3`
(morgana–soraka), `part4` (swain–zyra). Edit only your part: one file per champion, plus its line
in that part's `mod.rs`.

```rust
use gamedata::kit::Trigger::{AnyCast, Attack};

use super::super::super::piece::{every_nth, Num, Piece, Take};

// Three attacks or casts, then the bonus damage.
pub const PIECES: &[Piece] =
    &[every_nth(&[Attack, AnyCast], Num::Said(3), &[Take("P", "ProcDamage")])];
```

The rule: **point at the NAME of the game's value, never copy the number**, so a patch moves it.

- `At` is a key (`"P"`, `"Q"`, `"W"`, `"E"`, `"R"`) or a spell's name.
- `Name` is a data value or calculation, written as a tooltip would: `"Damage"`, `"Ratio*100"`,
  `"spell.ZedE:ShadowHitCDR"`.
- `Num` is where a number comes from: `Of(at, name)`, `Past` (value + 1), `Rest` (1 − value),
  `Inverse` (1 / value), `Ratio(at, a, b)`, `Charges(at)`, `Flight(spell)`, `Cast(spell)` and
  `Casts(first, n, more)` for how long a record's cast takes, `Reach(spell)` and `Width(at)` for how
  far it goes and how wide it is, and `Said(n)` only for a count the
  tooltip writes in words. A time in `Hundredths` is one no file names, and its comment says so.
- `Take(at, name)` is a hit the reading put on an ability; a mechanic that takes it moves it there.

Grepping the champion's `target/kits/raw/characters/<alias>.bin.json` for `DataValues` and
`mSpellCalculations` lists the names.

## Pieces

`Piece` (`src/complement/piece/`, a file for each subject: what counts, what strikes, what the keys
do, what grows over the match, what keeps alive) says when something happens; each builds a
`Mechanic`, which `gamedata::kit::mechanic` divides the same way:

| Piece | For |
| --- | --- |
| `EveryNth`, `every_nth`, `ChargedMarks` | every Nth attack or cast, and the marks a charged attack also leaves |
| `Stored`, `Mark`, `Reset` | stacks or marks on the target |
| `Spreads`; `spreads`, `spreads_every`, `passes_on`, `holds_more` | what goes on to the enemies beside the target: `also` what the target takes too, `only` what it does not, `controls` what holds them |
| `OnLone` | what only a target with none of its team near takes |
| `KeepsMore` | the part of the damage taken that comes back only with two enemies or more around |
| `Later` | what a key does a while after it landed: a second blast, the end of a chain |
| `EnemyStasis`, `Isolates`, `Shatters` | whom it lands on can neither act nor be hurt, fights nobody else, loses its shields |
| `AfterCast`, `Recast`, `RapidFire`, `Magazine`, `Boomerang` | how attacks and casts chain |
| `OnCooldown`, `WhileReady` | at most once per cooldown, or while a key is ready |
| `Stacking`, `StackingToward` | bonuses that build up during the fight, or that a `Takedown` gives; one more for a dash towards an enemy |
| `Counter` | stacks kept from earlier in the match, under a readable name |
| `Proxy`, `Echo` | summons and copies that strike on their own |
| `Execute`, `CritRule`, `Transform`, `Steal`, `Gate`, `Empower`, `AttackIs` | the rest |
| `CostGrows`, `Restores` | a cost dearer with each use; mana or energy that comes back (`nth`: only every Nth hit on the same enemy) |
| `Weaken`, `WeakenWith` | what the target's own stats lose after a key lands; the second only once another key is learned |

`Piece::Goes` (`src/complement/goes.rs`) says where an ability goes and whom it reaches, when the
reading got that wrong:

| Goes | For |
| --- | --- |
| `Aimed`, `Width` | whether it can be dodged, and where its width is written |
| `To`, `State`, `Boost` | whom a heal or shield, a state or a bonus is for (`Whom`) |
| `Either` | a key that helps a friend or hurts an enemy, never both at once: with friends it does each in half of its uses, alone it hurts |
| `Cleanse` | whom the lifting of controls is for |
| `Screens` | a wall against projectiles: the allies behind it take less |
| `Leap` | how far a dash goes and what it is for: free, onto an enemy, to an ally, away |
| `Within` | the part of a help that stays around the champion while the rest reaches farther |
| `Shared` | a state of the enemy that is there for the whole team: see below |

`Piece::Fix` (`src/complement/fix/`, by subject as well) corrects what was read: when a hit counts (`When`), how
often (`Count`, `Times`, `Ramped`), adding or dropping hits, boosts, controls and states,
shreds, refunds, conversions of one stat into another, and forms of a key (`Form`). `OwnBlow` says
that only a takedown made with the key itself brings it back, and `ComesCounted` that the count of
the passive is full when the champion comes into the game. A key listed twice in `counted` counts
for two.

Those of time say what the files keep elsewhere: `CastTime` and `CastTimeBy` (a cast that attack
speed shortens), `LandsAfter` (the area opens or the missile comes down that much later), `Flight`
(a missile that takes a fixed time and not a speed), `NoCast` (a key that stops nobody, whatever
the record of its animation says), `Channeled` and `ChannelsOn` (a channel the records leave to the script; the others
come from `mChannelDuration` and what goes with it), `Over` (hits spread over a channel), `ShieldLasts` and `DashWith` (a dash that comes with each
attack or cast, and how short it is without boots).

`PartAtOnce` splits what lands over time: so much of it is there at once and only the rest takes its
time. `Reaches` gives the reach no record has, and `AimedAs` takes it with the width from another one.
`Ground` is for what works only on whoever stands in it: nobody does to the end, so it lasts what it
takes to walk across it, slowed by it (`src/complement/ground.rs`), and its damage goes on for the
seconds given after.

`Later` moves the hits and controls it names out of the key. With `within` it is on the ground, and
whoever gets that far from it in time takes nothing; without it, it stuck to the target. A hit that
grows with the health missing is one hit (`GrowsTo`, `ByMissingHealth`), not its least and its most.

A fight in normal use adds up only what is `When::Always`: mark alternatives `AtBest`, anything that
needs something first `IfCondition`, and what only wants a friend nearby `WithAlly`, which every
fight but a duel has.

What is there in some fights and not in others also says **what it needs** (`Ability::depends`):
`HitNeeds`, `ControlNeeds` and `BoostNeeds` name a hit, a control or a stat raised and the kind of
thing it takes (`Circumstance`: a wall, the best spot of the area, the distance, another key first, a full
bar...); `HitLacks` and `ControlLacks`, what is there when that does not happen; `RaisesUpTo`, what a
stat raised gets to. Never how often it happens: that is one figure for each kind, the same for every
champion, in `fighters/src/guess.rs`. Without one of these, `IfCondition` counts for nothing and
`AtBest` only where there is no ordinary hit. No guess is needed when the simulator can see it for
itself: another key that has just landed (`Primed`, `Mark`), little health left (`Below`), critical
strikes (`BoostByCrit`).

`TakesLifeSteal` is for a key whose damage heals by the life steal of the champion.

## Aim, recipients and dashes

Read without a complement wherever the files allow it:

- **`aimed`**: a line, a cone or an area put on the ground, that harms somebody and does not home.
  What is clicked on, cast on oneself or around oneself is not (`src/sheet/skillshot.rs`, `aim.rs`):
  a record whose `mCastType` is 7 opens around its caster even if it carries a direction.
- **`target`** of a line that stops at the first enemy is `Single`, still `aimed`: it can be dodged, and
  hits one. The tooltip says so ("the first enemy hit", `src/sheet/stops.rs`), or a complement does
  (`LandsOn`).
- **`width`**: the whole width of a line, the radius of an area. A value the champion names comes
  before the missile's, and that one before the cursor's. Absent when no file names it. On what
  harms nobody and helps several allies it is how far that help reaches: the spell's own `Radius`
  or `AoERadius`, then its aura's, then the range of what opens around its caster.
- **`missile_speed`** and **`range`** (`src/sheet/flight.rs`): a speed of 100 or less belongs to a
  record that only counts something, and 347.8 is what a record carries when none was set. What
  gathers or loses speed flies at its mean. The range is the one the game shows, unless the record
  and its missile agree on a longer one, or a cone opens farther.
- **`lands_after`**: seconds between the cast and what it gives, when the tooltip opens with "After
  @X@ seconds" and that holds for all of it, or when a complement names the delay (`LandsAfter`).
  Help that comes in parts, or that something may hurry, has none. The flight of a missile is not in
  it: that one has a speed.
- **What decays** ("slowing by @X@%, decaying over @Y@ seconds") is written at the half it averages
  (`src/sheet/fades.rs`), slows and speeds alike, for as long as the game gives.
- **`seconds`** (of a shield): how long it stands (`src/text/shields.rs`). Absent when it lasts until
  broken, or when no file tells.
- **`quicker_cast`**: the cast time by the champion's own stats, when attack speed shortens it;
  `cast_time` is then what it takes without any.
- **`helps`**: whom each heal, shield, state or bonus is for, from the words of the tooltip
  (`src/text/whom.rs`). What is not listed is the champion's own.
- **`on_attack`** (of a hit): it goes off as the attack is made ("when Lulu attacks, Pix fires"),
  not as it lands, so what repeats on-hit effects does not repeat it.
- **`dash`**: distance and purpose (`src/sheet/leap.rs`). The distance is absent when it depends on
  something the files do not say.

- **`range`**: what the game displays, or the record's own `castRange` when it displays none. What
  harms enemies or helps friends with no range in any file is written 400 (`src/sheet/numbers.rs`):
  without one it would reach anybody. One that only changes its owner has none.
- **`Invisible`** is only what cannot be aimed at. Camouflage, which hides from who is far, is not
  (`src/text/states.rs`).

## What one champion leaves for another

An enemy in a state the whole team makes use of is written with the `helps` of the ability, to
`Whom::Team`, under the name of the state:

- `Goes::Shared("R", "Airborne")`: the key works only on whoever is in the air (Yasuo), whoever put
  them there. `"Immobilized"` the same (Samira's leap). Controls leave these by themselves.
- `Goes::Shared("Q", "Poisoned")`: the key leaves poison for as long as it hurts or slows
  (Cassiopeia, Singed, Teemo, Twitch). `Fix::OnlyWith("E", value, "Poisoned")` is the hit that
  lands only on the poisoned.
- `Goes::To("P", value, Whom::Team)` on what an `EveryNth` sets off: the attacks of the whole team go
  on with the count the champion starts (Braum).

There is no word yet for a count only some allies go on with (the frost of Sejuani and the melee ones).

## Checking

`cargo test -p gamedata-kits`, then `show` the champion, then generate every sheet again and
compare with the previous `kits.json`: a change to the reader moves many champions at once.
