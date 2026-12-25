# coach

Tells how many seconds of fighting a set of items is worth in this match, and so what to buy. A
second is what `combat` means by it: what a fight costs the other side more than mine, ten seconds
for each health bar. Fights are counted as often as they happen, so every figure is seconds for
each minute of the match. It says how much a purchase changes, not how long anything lasts.
`fighters` turns people into numbers, `combat` runs the fights, `advisor` plans the purchases;
here is what lies between them. Nothing in it knows a champion or an item by name.

- `advise_match(&Sheets, &Typical, &Match) -> Option<Answer>`: the one call the app makes. Only my
  champion is needed; `None` when no sheet describes it. The same match gets the same answer.
- `generate`: makes the `Typical` table of a patch.
- `explain_match`, `appraise_match`, `advise_with`, `worth`, and all of `facts`, `clashes` and
  `tune`: for development.

## What fills in what nobody knows (`known`, `future`)

| Unknown | Filled with |
|---|---|
| Lane | the arrangement of the team that the champions' rates per lane like best |
| Champion | a few of the lane's cast, answers averaged (below) |
| Gold earned | the inventory's price and half a trip's income; else the score; else the lane's average |
| Level | the lane's average, and half of the gold lead as experience |
| Items | the usual build of the champion, bought from the first minute at the average pace |
| When an item was bought | the minute the gold for it was there |
| Runes, shards, spells, ranks | the usual ones of the table |
| Stacks | left to `fighters`, by the minute |
| Towers | as many as usual by this minute |

From there on everyone goes on shopping (`advisor::Timeline`): what they have started first, then
what is left of their usual build.

## The table (`typical`, `typical.json`)

`cargo run --release -p coach -- typical <output>`. For each lane, the five champions that leave
every other one played there closest to one of them, by five measures against two dummies: kind of
damage, range, speed of killing, time to die, control. Then rounds: every champion takes, one at a
time, the item that gives it most for its price against the casts, holding what the round before
says they buy; the first round is against champions with no items.

From the second round on, a champion keeps what it bought in the round before until something is
better by more than 4%, both weighed in the same fights. Many builds are worth the same within a
few parts in a hundred, and which of them came first used to turn with every small thing the others
changed: three builds in four still moved in the last round. None of two equals is favoured, only
the one there was. It stops when fewer than 8% of the builds start differently.

**Ties** (`typical/ties.rs`). A build keeps up to two other orders that start with another item and
come within those 4%, each with a share: the closer to the best, the nearer to being bought as
often as it. The champions drawn for an unknown seat go through them in turns, so that nobody is
planned against a single guess among equals. 165 of 191 builds have at least one.

The table also carries how deadly its own fights are (`deadly`, next section).

## How often each fight happens

`advisor::scene_weights` says how many lane trades, encounters and team fights someone of this lane
gets into each minute. They are counted, not chosen: `coach often <file>` reads matches told kill
by kill and puts the deaths of every player down to one of the three.

- **Lane trade**: only people who share a lane, before minute 15.
- **Encounter**: at most two a side, anywhere else.
- **Team fight**: three or more on some side. Kills less than 20 s apart with somebody in common
  are one fight.

The curves come from 1,452 ranked matches of all ranks and 88,750 kills. Iron to silver
die 45% more in lane than diamond and up, who meet as teams earlier and in greater numbers; one table serves all, because the
app does not ask for a rank and the difference is smaller than that between lanes.
`--tier` prints them for one part of the ladder.

A fight in which nobody dies leaves no trace in such a file. So the deaths a minute are divided by
the chance of dying in one fight of that kind as the simulator has it: the weights are the fights
in which that many people would die. Nobody copies that chance by hand. `typical` measures it every
time it makes a table (`facts/deadly.rs`: 31 line-ups of whoever plays each lane, as far apart in
gold as real teams are, at minutes 5, 15 and 25) and keeps it there, so a change in `combat` reaches
the weights with the next table. `coach facts` prints it. A table without it falls back on
`advisor::stage::deadly`. Runes and spells are left out of that measurement: those the table picks
keep people alive in lane three times as well as those really taken.

| Minute | Top | Jungle | Middle | Bottom | Support |
|---|---|---|---|---|---|
| 5 | 1.17 0.31 0.19 | 0 0.22 0.29 | 0.72 0.26 0.24 | 1.12 0.15 0.29 | 0.83 0.11 0.31 |
| 10 | 1.05 0.42 0.30 | 0 0.31 0.46 | 0.65 0.36 0.37 | 1.01 0.21 0.46 | 0.75 0.16 0.49 |
| 15 | 0.73 0.47 0.35 | 0 0.34 0.55 | 0.45 0.40 0.45 | 0.70 0.24 0.55 | 0.52 0.17 0.58 |
| 20 | 0.11 0.53 0.39 | 0 0.38 0.62 | 0.07 0.45 0.50 | 0.10 0.26 0.62 | 0.08 0.20 0.65 |
| 25 | 0 0.40 0.41 | 0 0.29 0.64 | 0 0.34 0.52 | 0 0.20 0.64 | 0 0.15 0.67 |
| 30 | 0 0.29 0.42 | 0 0.21 0.66 | 0 0.25 0.53 | 0 0.15 0.66 | 0 0.11 0.69 |

Lane trades, encounters and team fights a minute, in an ordinary match. An enemy far ahead in gold
makes encounters more frequent: small-fight kills grow by e for every 43% of the usual gold.

## The judge (`judge`)

For each minute asked about, everyone but me is put on the field once.

- **Lane**: me against whoever is in my lane; bottom and support are fought two against two.
- **Encounter**: five of them, of one or two a side, in the shares they were counted in: a marksman
  is almost never alone against one (0 to 7% of its deaths), but often with somebody against one or
  two. In each, one side finds the other and starts it. Who finds me is drawn by how often people
  of that lane go hunting and by how badly I lose to them alone, e times as likely for every 18 s:
  that explained best who it was in 116 real cases. How far they can get (range, dashes, speed,
  stealth) only made the guess worse, and is no longer looked at. Whom I find, nothing explained.
- **Team fight**: three a side, some of them four, in the shares that give the real mean of the
  minute (3 early, 4 late), everyone taking turns. Never the ten at once.

The fights are always the same ones, so that two purchases are compared in the same place. With
somebody unknown there are always the same few line-ups, however many are missing: in each one
every unknown seat takes another part of its lane's cast. A scene that makes less than 3% of the
minute is not fought.

## What the planner is told (`signals`)

- **Candidates**: a stat is tried with about 1500 gold of its plain component on top of my usual
  items. One that gives less than 6% of what the best stat gives for the same gold is no use to
  me, and an item with 45% of its price or more in such stats is left out. Boots always stay.
- **Situation**: towers, gold lead, and the lead of each enemy we know.
- **Starting item**: chosen here, because `advisor` never weighs starting items.

## Real fights, one by one (`fights`, `clashes`)

`coach fights <folder>` asks the one question that matters: does the simulator know who comes out
ahead? The folder has `.jsonl` files with a fight a line, all ten with level, items and gold at that
moment (`clashes/record.rs`). Fights with a tower, with as many deaths on both sides or with a
finished item no sheet describes are left out, and counted. The margin becomes a chance through a
curve of one parameter, and is held against more gold; against gold, levels and numbers (logistic
regression); and against those three with the margin added. Whole matches are kept out of each fit,
and every doubt is a 95% interval counted by match.

Fights guessed right, of 100, in 65,347 fights of 2,921 public ranked matches:

| Fights | More gold | Simulator | Gold, levels, numbers | And the simulator | Added |
|---|---|---|---|---|---|
| all | 78.2 | 77.0 | 79.2 | 79.8 | +0.6 ±0.2 |
| even numbers | 66.6 | 64.4 | 68.4 | 69.8 | +1.4 ±0.4 |
| 1 x 1 | 68.2 | 69.4 | 69.9 | 72.5 | +2.5 ±0.6 |
| 2 x 2 | 64.3 | 62.4 | 66.5 | 67.2 | +0.7 ±0.7 |
| 3 x 3 | 65.2 | 57.2 | 66.8 | 66.7 | -0.1 ±0.7 |
| 4 x 4 or more | 67.3 | 56.2 | 68.4 | 68.1 | -0.2 ±0.3 |
| uneven | 85.8 | 85.1 | 86.2 | 86.2 | 0.0 ±0.1 |

So it knows something gold does not in duels and pairs, and nothing yet in larger fights. Whoever
is credited with a part in a fight is more often on the side that won it; with only those who stood
near (`--near`), the same for both sides, it adds 0.5 ±0.5 in even fights and 0.2 ±0.3 in all.

`--where` maps the errors. For every item, champion and class: how the fights in which only one side
has it end, less how the simulator says they do, gold, levels and numbers taken out of both.
Supports do not buy what marksmen buy, so *in lane* compares with the others of the same lane, and
*in hand* with the same champion without the item. What is wrong in lane and right in hand is the
champion's error and not the item's. **The map says where to look for a mistake in the sums. It
never becomes a number for an item, a champion or a class.** It is kept in
`target/auditoria/lutas-mapa.json`.

## Against real matches (`facts`)

`coach facts <file>` fights matches that were played over again and holds them against what really
happened: 200 of the file drawn by `--seed`, or `--all`, or one part of the ladder (`--tier`). The
file is a list of matches, each with its ten players and no name of anybody (`facts/record.rs`),
read one at a time; it is somebody's, and stays out of the repository.

- **Who they were**: champion, final items, gold, level, keystone and spells are the real ones. The
  client gets lanes wrong, so Smite makes the jungler and the quest's item the support; a lane
  named twice goes by where the champions are usually played.
- **What they had before the end** (`future/past.rs`): gold and levels come at the lane's rhythm,
  stretched to what this player ended with, and buy the final items one after the other.
- **What they fight**: for each of the ten, the very fights a recommendation for them is made of, as
  often as `advisor` says, in the middle of each third of the match. Who finds whom is weighed
  once, with the model as it is, so that a knob which only says what a death is worth teaches
  nothing here: matches cannot know that.
- **What is compared**: each player's share of the damage, of the damage taken and of the deaths of
  their team; and the kinds of damage where the file tells them. Also deaths and damage a minute by
  lane: deaths fit because the weights were counted from them, damage was fitted by nobody.
- **Damage taken** counts monsters and minions in the file. The jungler, who lives on monsters, is
  left out of it, and the other four are compared with each other. What minions did to them stays
  in, and makes the real shares a little more alike than they were.

The simulator is only worth something if it beats two guesses: the same for everyone, and the
average of the lane in the *other* matches. For deaths there is also what a perfect simulator would
still miss by, since a team dies few times. Champions whose damage is farthest off come last: one
of them seen once is chance, several times is a sheet to look at. All of them are kept in
`target/auditoria/fatos.json`.

## The knobs of the simulator (`tune`)

`coach tune <file or folder>` looks for the values of `combat::KNOBS`, whatever they are, that do
best: with a file of matches, those that bring the shares above closest to the real ones; with a
folder of fights, those whose margin takes most off the surprise of whoever knows gold, levels and
numbers. It never sees a build, and changes nothing: it prints what
it found and a person decides.

1. Sets of knobs are drawn, the best are kept, crossed and shaken a little, less every round. The
   error is the mean of the three measures, each against guessing the same for everyone: 1 is as
   bad as that. A knob moved across its whole range has to win 1% of it.
2. Every knob moved is put back, one at a time, unless that is worse by two standard errors. The
   ones left are walked to their exact place, and one that wins by three on its own is moved.
3. The same search runs again with a part of the matches hidden, each part once. Values are only
   put forward when their gain is also there in the hidden ones, by two standard errors. On matches
   made of noise that still happens about one time in thirty.

For each knob it prints the values that tie with the best one, the others held still (so the real
doubt is wider), and how many matches it would take to tell the best value from one a quarter of
the range away. That figure comes from the same few matches: read it as tens, hundreds or
thousands. A simulator that is often wrong can also win by making everybody alike: compare the
`spread` columns before believing a gain. A best value at the end of its range is a warning too.

The time grows with the matches: about eight seconds for each one with a file, on 12 threads (24 are
drawn), and under one second with a folder (300 are drawn). With a folder, what was found is also
judged on all the matches that were not drawn.

Fights so far change nothing. Only `death_price` moves, from 1 to 0, and what that wins in the
matches it was found in is not there in the hidden ones. On 2,681 matches never searched the margin
then adds a little more (0.0072 instead of 0.0060 off the surprise), but alone it guesses fewer
fights right (76.0 instead of 76.7 of 100).

## Numbers that are a choice

None of them comes from the game's data, and each has its reason where it is written.

| Where | What | Value |
|---|---|---|
| `lineup` | line-ups averaged while somebody is unknown | 5 (3 for the table) |
| `typical/cast.rs` | champions standing for a lane; least share of its games to belong to it | 5; 0.5% |
| `typical/generate.rs` | most rounds after the first; share of builds still moving that ends it | 6; 8% |
| `typical/generate.rs` | how much better a build has to be to replace the one there was | 4% |
| `typical/ties.rs` | other first items kept beside the best | 2 |
| `facts/deadly.rs` | line-ups; how far apart teams and people are in gold | 31; 9%, 13% |
| `clashes/bout.rs` | distance to a fight that is being there | 1800 |
| `clashes/models.rs` | parts the matches are dealt into | 5 |
| `future/past.rs` | last minute a past player still has the starting item | 22 |
| `typical/simple.rs` | minutes the items of a usual build are chosen for | 10, 16, 22, 28, 33 |
| `typical/perks.rs` | minute runes and spells are chosen for | 14 |
| `judge/threat.rs` | seconds of margin that make an enemy e times as likely to find me | 18 s |
| `judge/roster.rs` | encounters fought; least team fights; share of fours too rare to fight | 5; 3; 5% |
| `judge/mod.rs` | share of the minute under which a scene is not fought | 3% |
| `typical/range.rs` | sight; cooldown an ability is there for every fight with | 1200; 20 s |
| `facts/often` | seconds that part two fights; last minute of the lanes | 20 s; 15 |
| `worth.rs` | minute stats are valued at | 14 |
| `signals/candidates.rs` | stat of no use; item of no use; gold tried; minutes ahead | 6%; 45%; 1500; 14 |
| `future/actor.rs` | part of a gold lead that is also a lead in levels; next visit to the shop | half; 1 min |
| `future/shopping.rs` | share of an item in hand from which it is what they are building | 30% |
| `known/earned.rs` | gold of a kill and of an assist over the usual ones; gold gone in potions | 300; 120; 4% |
| `facts/replay.rs` | parts of a match looked at; shortest match; range that stands in front | 1/6, 3/6, 5/6; 12 min; 325 |
| `tune/bench.rs` | what moving a knob over its range has to win; standard errors that are not chance | 1%; 2 |
| `tune/evolve.rs` | standard errors for a knob picked among dozens of values; steps to its exact place | 3; 1/8 to 1/100 of the range |
| `tune/ties.rs` | distance at which a knob is defined; standard errors for it | a quarter; 2.8 |
| `advise.rs` | minute before which not knowing my items means having none | 1.5 |

## Measured (8 threads for an answer, 12 for the table, of 24)

`cargo test --release -p coach --test measure --test measure_doubt -- --ignored --nocapture
--test-threads=1`, over 12 drawn matches at minutes 0, 6, 14 and 22.

| | Everybody known | Only me known |
|---|---|---|
| Whole recommendation | 0.84 s, 1.35 s at most; 4166 questions | 1.2 s, 1.6 s at most; 4095 questions |
| The same without `mimalloc` | 1.17 s, 1.8 s at most | 1.9 s, 2.9 s at most |
| When the last one stands | 101 ms; 231 questions | 175 ms; 206 questions |
| Lost against a search ten times as large | 0.7%, 3.4% at worst | 2.7%, 11.1% at worst |

`mimalloc` is only in the command: with the system's allocator threads wait for each other. The app
decides its own. Nearly all of the time is `combat`'s, about 0.3 ms for an encounter and 0.5 ms for a
team fight, so an answer takes as long as the questions asked. The search asks 4,500 at most: 6,000
lost as little and 3,500 lost twice as much.

The table takes a minute and a half: in the last round 1 of 191 builds starts differently.
`coach worth` for 15 champions takes half a second, `fights` over the whole folder six seconds,
`facts` over 200 matches six.

| Changed | Same first target | Same first purchase | Value lost, mean and worst |
|---|---|---|---|
| Every champion's attributes by up to 1% | 11 of 12 | 12 of 12 | 0.4%, 5.1% |
| The same, with `simulate_steady` | 11 of 12 | 12 of 12 | 0.4%, 4.3% |
| My gold by 20% | 12 of 18 | 3 of 18 | 5.1%, 27.9% |
| The same, my items known | 9 of 18 | 2 of 18 | 2.1%, 14.1% |
| 11 line-ups instead of 5, only me known | 7 of 12 | 9 of 12 | 3.3%, 20.5% |

The first purchase is what the gold in hand can pay for, so another fifth of gold changes it. From
the same inventory, the first *finished* item stays in 9 of 18; in 4 the extra gold finishes another
one at once, as it should; in 5 it changes for no such reason, at a cost of 3.9% on average.

**Why `simulate`**: `simulate_steady` costs about 2.6 times as much and is no steadier: shaken by 1%,
both keep the first item in 11 of 12. Averaging over scenes, line-ups and minutes already does what
it is for.

## Development

    cargo run --release -p coach -- build Kalista bot --vs bot=Draven,sup=Leona --explain
    cargo run --release -p coach -- build Draven bot --minute 15 --vs mid=Syndra+2500
    cargo run --release -p coach -- cases crates/coach/first-look.txt
    cargo run --release -p coach -- typical target/typical/typical.json
    cargo run --release -p coach -- worth crates/coach/first-look.txt
    cargo run --release -p coach -- facts <matches.json>
    cargo run --release -p coach -- fights <folder of fights> --where
    cargo run --release -p coach -- often <matches told kill by kill.json>
    cargo run --release -p coach -- tune <matches.json or folder of fights>

`--vs mid=Syndra+2500` puts her 2500 gold ahead; `--steady` runs every fight with
`simulate_steady`, and `--threads 4` leaves the rest of the machine to others. `worth` takes a file
of cases or a list (`"Kalista bot, Ekko mid"`), tells what 1000 gold of each stat gives a champion in each
scene, and keeps it in `target/auditoria/valor.json`: a strange build is first a strange line
there. The table is read from `target/typical/typical.json`, or from where
`LOLDIFF_TYPICAL` says, and is made on the spot when it is not there. The sheets come from
`target/kits/kits.json` and `target/gear/gear.json`, or from the same two folders where
`LOLDIFF_SHEETS` says; without them the tests skip and say so.
