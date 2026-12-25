# coach

Tells how many seconds of fighting a set of items is worth in this match, and so what to buy. A
second is what `combat` means by it: what a fight costs the other side more than mine, ten seconds
for each health bar. It says how much a purchase changes, not how long anything lasts.
`fighters` turns people into numbers, `combat` runs the fights, `advisor` plans the purchases;
here is what lies between them. Nothing in it knows a champion or an item by name.

- `advise_match(&Sheets, &Typical, &Match) -> Option<Answer>`: the one call the app makes. Only my
  champion is needed; `None` when no sheet describes it. The same match gets the same answer.
- `generate`: makes the `Typical` table of a patch.
- `explain_match`, `appraise_match`, `advise_with`, and all of `facts` and `tune`: for development.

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

## The judge (`judge`)

For each minute asked about, everyone but me is put on the field once.

- **Lane**: me against whoever is in my lane; bottom and support are fought two against two.
- **Encounter**: me alone against the enemies who can find me: `reach` (range, dashes, speed,
  control and stealth against my own way out, all from the sheet) times how badly I lose to them.
  Up to three, weighted; the first one left out is subtracted, so nobody comes in with a jump.
- **Team fight**: five against five.

With somebody unknown there are always the same few line-ups, however many are missing: in each
one every unknown seat takes another part of its lane's cast.

An encounter is of one of two kinds, in the shares `advisor` gives them. Some would happen
anyway: those are weighed as above. The others are there because somebody strong is hunting, and
are fought against whoever brings them. Hunters come with everything ready, as the fight itself
starts; whoever runs has what happens to be ready.

## What the planner is told (`signals`)

- **Candidates**: a stat is tried with about 1500 gold of its plain component on top of my usual
  items. One that gives less than 6% of what the best stat gives for the same gold is no use to
  me, and an item with 45% of its price or more in such stats is left out. Boots always stay.
- **Situation**: towers, gold lead, and every enemy we know with their lead and reach.
- **Starting item**: chosen here, because `advisor` never weighs starting items.

## Against real matches (`facts`)

`coach facts <file>` fights matches that were played over again and holds them against what really
happened. The file is a list of matches, each with its ten players and no name of anybody
(`facts/record.rs`); it is somebody's, and stays out of the repository.

- **Who they were**: champion, final items, gold, level, keystone and spells are the real ones. The
  client gets lanes wrong, so Smite makes the jungler and the quest's item the support; a lane
  named twice goes by where the champions are usually played.
- **What they had before the end** (`future/past.rs`): gold and levels come at the lane's rhythm,
  stretched to what this player ended with, and buy the final items one after the other.
- **What they fight**: the lane, everyone found alone by whoever would find them, and the team
  fight, in the middle of each third of the match, with the weights `advisor` gives the scenes.
  Who finds whom is weighed once, with the model as it is, so that a knob which only says what a
  death is worth teaches nothing here: matches cannot know that.
- **What is compared**: each player's share of the damage, of the damage taken and of the deaths of
  their team; and the kinds of damage where the file tells them. How often people fight and for
  how long is not something a fight simulator can know.
- **Damage taken** counts monsters and minions in the file. The jungler, who lives on monsters, is
  left out of it, and the other four are compared with each other. What minions did to them stays
  in, and makes the real shares a little more alike than they were.

The simulator is only worth something if it beats two guesses: the same for everyone, and the
average of the lane in the *other* matches. For deaths there is also what a perfect simulator would
still miss by, since a team dies few times. Champions whose damage is farthest off come last: one
of them seen once is chance, several times is a sheet to look at. All of them are kept in
`target/auditoria/fatos.json`.

## The knobs of the simulator (`tune`)

`coach tune <file> [seed]` looks for the values of `combat::KNOBS`, whatever they are, that bring
those shares closest to the real ones. It never sees a build, and changes nothing: it prints what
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

The time grows with the matches: about six seconds for each one, on 12 threads.

## Numbers that are a choice

None of them comes from the game's data, and each has its reason where it is written.

| Where | What | Value |
|---|---|---|
| `lineup` | line-ups averaged while somebody is unknown | 5 (3 for the table) |
| `typical/cast.rs` | champions standing for a lane; least share of its games to belong to it | 5; 0.5% |
| `typical/generate.rs` | rounds after the first; share of builds still moving that ends it early | 3; 8% |
| `typical/simple.rs` | minutes the items of a usual build are chosen for | 10, 16, 22, 28, 33 |
| `typical/perks.rs` | minute runes and spells are chosen for | 14 |
| `judge/threat.rs` | seconds of margin that make an enemy e times the threat; most of them | 5 s; 3 |
| `judge/reach.rs` | sight; chase; a second of control; not being seen | 1200; 2.5 s; 330; 300 units |
| `judge/reach.rs` | cooldown an ability is there for every fight with | 20 s |
| `signals/candidates.rs` | stat of no use; item of no use; gold tried; minutes ahead | 6%; 45%; 1500; 14 |
| `future/actor.rs` | part of a gold lead that is also a lead in levels; next visit to the shop | half; 1 min |
| `future/shopping.rs` | share of an item in hand from which it is what they are building | 30% |
| `known/earned.rs` | gold of a kill and of an assist over the usual ones; gold gone in potions | 300; 120; 4% |
| `facts/replay.rs` | parts of a match looked at; shortest match; range that stands in front | 1/6, 3/6, 5/6; 12 min; 325 |
| `tune/bench.rs` | what moving a knob over its range has to win; standard errors that are not chance | 1%; 2 |
| `tune/evolve.rs` | standard errors for a knob picked among dozens of values; steps to its exact place | 3; 1/8 to 1/100 of the range |
| `tune/ties.rs` | distance at which a knob is defined; standard errors for it | a quarter; 2.8 |
| `advise.rs` | minute before which not knowing my items means having none | 1.5 |

## Measured (release, 12 of 24 threads for the table, 8 for an answer)

These figures are from before `combat` gave its fights an end: they wait for its knobs to settle.

`cargo test --release -p coach --test measure -- --ignored --nocapture --test-threads=1`, over 12
drawn matches at minutes 0, 6, 14 and 22. The table takes about four and a half minutes.

| | Everybody known | Only me known |
|---|---|---|
| Whole recommendation | 0.9 s, 1.5 s at most; 7384 questions | 3.0 s, 4.9 s at most; 7586 questions |
| When the last one stands | 69 ms; 272 questions | 226 ms; 253 questions |

| Changed | Same first target | Same first purchase | Value lost, mean and worst |
|---|---|---|---|
| Every champion's attributes by up to 1% | 11 of 12 | 12 of 12 | 0.0%, 1.1% |
| The same, with `simulate_steady` | 10 of 12 | 10 of 12 | -0.5%, 0.6% |
| My gold by 20% | 7 of 18 | 5 of 18 | 3.4%, 14.2% |
| 11 line-ups instead of 5, only me known | 5 of 12 | 8 of 12 | 4.3%, 12.6% |

**Why `simulate`**: `simulate_steady` costs about 2.6 times as much and did not make the answers
any steadier. Averaging over scenes, line-ups and minutes already does what it is for.

With my items unknown, other gold also means other items taken to be mine already, which is most
of why the first purchase changes. The table does not settle: in the third round 144 of 191 builds
still start differently. Two tables made before and after a small change to `judge/reach.rs` have
73% of the items in common, and the same first one for 152 of 191.

## Development

    cargo run --release -p coach -- build Kalista bot --vs bot=Draven,sup=Leona --explain
    cargo run --release -p coach -- build Draven bot --minute 15 --vs mid=Syndra+2500
    cargo run --release -p coach -- cases crates/coach/first-look.txt
    cargo run --release -p coach -- typical target/typical/typical.json
    cargo run --release -p coach -- facts <matches.json>
    cargo run --release -p coach -- tune <matches.json>

`--vs mid=Syndra+2500` puts her 2500 gold ahead; `--steady` runs every fight with
`simulate_steady`. The table is read from `target/typical/typical.json`, or from where
`LOLDIFF_TYPICAL` says, and is made on the spot when it is not there. The sheets come from
`target/kits/kits.json` and `target/gear/gear.json`; without them the tests skip and say so.
