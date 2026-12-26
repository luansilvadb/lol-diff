# coach

Tells how many seconds of fighting a set of items is worth in this match, and so what to buy. A
second is what `combat` means by it: what a fight costs the other side more than mine, in deaths, twenty
seconds for each. Fights are counted as often as they happen, so every figure is seconds for
each minute of the match. It says how much a purchase changes, not how long anything lasts.
`fighters` turns people into numbers, `combat` runs the fights, `advisor` plans the purchases;
here is what lies between them. Nothing in it knows a champion or an item by name.

## What the app calls

A panic costs the app its answer, or closes it where the build says `panic = "abort"`. So nothing here
panics, whatever comes in, and what cannot be answered is a `Problem`:

- `Problem::NoSheet`: nobody said which champion is mine, or no sheet describes it.
- `Problem::Stopped`: `Stop::pull` was called before the answer was there.

| Call | Gives |
|---|---|
| `try_advise(&Sheets, &Typical, &Match, &Effort)` | `Result<Answer, Problem>`: what to buy |
| `try_advise_perks(` the same `)` | `Result<PerkAdvice, Problem>`: runes, stat shards and summoner spells, and the best page with another keystone |
| `try_advise_skills(` the same `)` | `Result<SkillAdvice, Problem>`: the keys to rank up from here on, whatever was ranked up so far |
| `why_all(&Sheets, &Typical, &Match, order, items, &Effort)` | `Result<Vec<Why>, Problem>`: what each of `items` is in `order` for, all at once |
| `gains(&Sheets, &Typical, &Match, order, items, &Effort)` | `Result<Vec<Gain>, Problem>`: what `why_all` says each of `items` gives, without the reasons |
| `generate_from(&Sheets, &Gear, &Making, report)` | `Result<Made, Problem>`: the table of a patch |
| `draft::measure(&Sheets, &Typical, threads)` | `DraftTable`: what every pair of champions comes to |
| `DraftTable::notes(&Draft)`, `note(&Draft, champion)` | `Vec<Note>`, best first, or one of them: seconds a minute over the usual pick |
| `counters::counters(&DraftTable, champion, lane)` | `Vec<Versus>`: everyone of the lane, from the best to face to the worst |

Only my champion is needed in a `Match`. The same match gets the same answer. `advise_with`,
`advise_perks_with`, `advise_skills_with`, `why` and `generate` are the same with an `Option`, or
nothing, in the place of the problem.

- **Calling it off**: keep a copy of `effort.stop` (a `Stop`) and `pull()` it from any thread. No
  fight is run after that, and the call comes back with `Problem::Stopped` in a few hundredths of a
  second. A signal is pulled once: each question takes a new `Effort`, or a new `Stop`.
- **Keeping it**: `Match`, `Seat`, `Item`, `Answer`, `advisor::Previous` (with `Situation` and
  `Shop`), `Page`, `PerkAdvice`, `SkillAdvice`, `Why`, `Change` and `Refusal` are read and written
  by `serde`. What is missing in the text is what is not known, so a file of an older version is
  still read. A lane is written as `gamedata` names it: `"BOTTOM"`.
- **A new table from the one before**: `Making { threads, rounds, before, stop }`. With `before`,
  each build stays until another is clearly better, and those with something that left the game
  are made anew. `Made` has the `table`, the `changes` (champion, lane, build before and after) and
  the `refused` fights: who was in them and why the simulator would not run them. Any refusal is a
  fault in a sheet of somebody there.
- **For a card of an item**, `Why` has: `scenes` (lane, encounters, team fights), `enemies` (by
  name, most first), `stats` against `effects` (by name, most first) and `second` (what would take
  its place, and how far behind it is). `by_scene` tells `enemies`, `stats` and `effects` again, in
  each kind of fight. `why_all` takes 0.10 to 0.15 s for a whole build, and `gains` a small part of
  that: it tells only what each item gives and in which fights, enough to see what a change of the
  match does to it.

`explain_match`, `appraise_match`, `settle_perks`, `worth`, and all of `facts`, `clashes` and
`tune` are for development.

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
planned against a single guess among equals. 168 of 191 builds have at least one.

Runes, shards, spells and the order of the abilities are chosen in the same rounds, by the searches
below in a shorter form, and are kept or replaced by the same 4%. A build that brings something else
counts as changed too.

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

## Drafts and counters (`draft`, `counters`, `draft.json`)

`coach pairs <output>` makes the table: every pick of the `typical` table fights every other one
once as an enemy and once as an ally, among usual people, at minutes 3, 6, 10, 16 and 26. Each of
the 191 picks has its own strength and what each other one changes in it, by scene, in hundredths
of a second a minute. It takes 460 s of processor (72 to 98 s with six threads) and 696 KB (234 KB
sent), and the robot publishes it beside `typical.json`, made again only when the sheets, the
simulator or that table change. A draft is then read, not fought: 2 to 6 ms for a whole lane.

The note of a pick is counted from the usual pick of its lane, so 0 is nothing gained or lost:

- **Its own strength**, which bends towards 3 s a minute at most (`STRONGEST`). The simulator is far
  surer of who does well against whom than of who is strong: without the limit one champion led 98%
  of the drafts of its lane, with it 22%.
- **What each champion already picked changes**, of both teams, in the three scenes with the weights
  of `scene_weights`. Who has yet to pick is the average of what is played there, which is 0.
- **What the answers may cost**: for each enemy yet to pick, the mean of the worst fifth of what is
  played there. It counts whole for the first to pick and nothing for the last.

`certainty` is the part of what the others can change that is already known. `coach draft <lane>
--vs mid=Zed --with top=Malphite --ban Yasuo` prints a draft.

**How good it is.** `coach drafts <file>` reads matches with their ten champions and who won. On the
6,567 matches kept aside (public ones of 2025), looked at once:

| Right, % | These notes | The lists written by hand they replace |
|---|---|---|
| Who wins | 50.5 ± 1.2 | 50.6 ± 1.2 |
| Ahead in gold at 14: top | 51.2 ± 1.2 | 52.4 ± 1.1 |
| jungle | 48.3 ± 1.2 | 48.6 ± 1.1 |
| middle | 51.9 ± 1.2 | 51.3 ± 1.1 |
| bottom | 51.4 ± 1.2 | 52.7 ± 1.0 |
| support | 51.6 ± 1.2 | 54.3 ± 1.1 |

Neither can tell who wins from the draft. Nor can these matches: the win rates of the champions,
learned from the matches themselves, get 49.7 to 50.0% of the others right. In gold the old lists
were better for support, and perhaps for bottom. Taking the strength of each champion out, other
weights for the scenes, whole fights in the place of pairs, and the builds really bought in those
matches were tried on the other half, and none of them changed the result by more than its doubt.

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

## Runes, shards and spells (`perks`)

A page is worth what a purchase is: seconds of fighting a minute over the whole match, with what is
known of the ten, me holding what the path of purchases gives me by then. The match is cut into five
stretches, three of them in the lanes. What piles up counts as much as it will have piled up by each.

1. Every rune is looked at alone, once; the best pages those looks promise are valued whole.
2. The pages of the three best keystones are improved a piece at a time, always from one page the
   game accepts to another; the best two also in shards and spells.
3. The page changes what is worth buying, so the path is planned again for it and the page chosen
   again. In 8 matches of 8 a third pass left the page as it was (`coach perks <...> --passes 3`).

Flash always, Smite always in the jungle and only there; the other spell is chosen with the page.

**What no fight shows** (`perks/outside.rs`) is counted as `advisor` counts it in an item: gold is
worth 0.0016 s a minute each, and a point of move speed as much as 12 gold.

| Rune | Counted as |
|---|---|
| Triumph, Treasure Hunter | their gold, by the takedowns an ordinary player of the lane has by then |
| Magical Footwear | the price of the boots, from the minute they come |
| Cash Back | its share of the price of the finished items held |
| Biscuit Delivery, Absorb Life | the health they give back in the lane, at the price of a potion's |
| Relentless Hunter, and any speed out of fights | points of speed |
| First Strike | its fixed gold, in half of my fights; the gold by damage is not counted |
| Triple Tonic | the elixir of gold only |

Any other rune with something to say about vision, towers or the like comes in
`PerkAdvice::unseen`, and one that does nothing else only fills a page.

**Teleport** (`perks/teleport.rs`) does nothing in a fight, so what it does is counted:

    fights caught = missed / (1 + missed × cooldown)
    missed        = team fights my team is in − those I am in, a minute
    fights        = fights caught × ½ × what my being there is worth in one
    returns       = uses left over, one a trip at most, until minute 15
    gold          = returns × lane income a minute × (walk from the fountain − 3 s of casting)
    Teleport      = fights + what that gold is worth

Half, because whoever sees a fight begin and casts it gets there with half of it over.

## The order of the abilities (`skills`)

What the game allows comes out of the ranks each key has: whoever has a rank more of the ultimate
starts with it, whoever has basic abilities enough for eighteen points pays nothing for it, and an
ultimate with as many ranks as the rest is a key like any other. Nobody is named.

Each set of ranks is valued in the stretch of the match spent at that level, and the best way from
one level to the next is found over all of them; where they are too many (four basic abilities) only
a start and then one key after the other. A plain order wins over one that jumps about for less
than 50 gold is worth. The other nine rank up by the order of the table.

## One item (`why`)

Told five minutes after the item is ready, with what I hold then: its gain by kind of fight, how much
of it goes away without each known enemy, by its numbers alone and without each of its effects, and
the best item to have in its place. That one may be ahead: the order was chosen for the whole match
and not for that minute. An item the match is not expected to get to has no answer.

## When two starts are as good (`advisor`, `search/steady.rs`)

First items within 5% of the best are compared again in matches that do not depend on what I have
right now: the usual gold of the minute, a fifth less and a fifth more, and once with the known
enemies buying their second usual build (`Judge::elsewhere`). The recommendation already given wins
what is still a tie.

All of that is asked of the match with the gold and the level that are usual by now
(`Judge::usual`), so that whoever has a little more and whoever has a little less look at the same
paths; `search/settle.rs` then brings what came out to my own match. A level that was seen stays as it
is: with it only what I can buy changes, and no fight has to be fought twice.

## Real fights, one by one (`fights`, `clashes`)

`coach fights <folder>` asks the one question that matters: does the simulator know who comes out
ahead? The folder has `.jsonl` files with a fight a line, all ten with level, items and gold at that
moment (`clashes/record.rs`). Fights with a tower, with as many deaths on both sides or with a
finished item no sheet describes are left out, and counted. The margin becomes a chance through a
curve of one parameter (read as said below), and is held against more gold; against gold, levels and
numbers (logistic regression); and against those three with the margin added. Whole matches are kept
out of each fit, and every doubt is a 95% interval counted by match.

Fights guessed right, of 100, in 65,347 fights of 2,921 public ranked matches:

| Fights | More gold | Simulator | Gold, levels, numbers | And the simulator | Added |
|---|---|---|---|---|---|
| all | 78.2 | 78.3 | 79.2 | 79.9 | +0.7 ±0.2 |
| even numbers | 66.6 | 66.6 | 68.4 | 70.0 | +1.6 ±0.4 |
| 1 x 1 | 68.2 | 69.8 | 69.9 | 72.6 | +2.7 ±0.7 |
| 2 x 2 | 64.3 | 64.0 | 66.5 | 67.2 | +0.7 ±0.8 |
| 3 x 3 | 65.2 | 62.9 | 66.8 | 67.9 | +1.1 ±1.1 |
| 4 x 4 or more | 67.3 | 63.3 | 68.4 | 68.1 | -0.2 ±0.8 |
| uneven | 85.8 | 85.9 | 86.2 | 86.4 | +0.1 ±0.1 |

Before durations ran by the clock and areas and melee hit whom they reach (`combat`, README), the
simulator alone got 59.1 in 3 x 3 and 58.4 in 4 x 4 or more, read the same way. What it takes off the
surprise of whoever knows the rest is beyond its doubt in 3 x 3 (0.0044 ±0.0036) and not in 4 x 4 or
more (0.0020 ±0.0024). Two thirds of these matches taught three knobs; in the third that did not, 62.9
and 62.0 are guessed right, and neither size adds beyond its doubt by itself: there are few of them.

**Given that somebody falls** (`Said::deaths`). Only fights in which somebody died are kept. The
simulator speaks of every fight that one could have been, and in many of them people trade blows and
leave; so its margin is divided by the chance it gives of anybody falling. Without that, the best knobs
were lane fights that never end and that nobody can leave: a wrong reading, not a wrong fight.

`--channels` asks what each way of mattering is worth. Every fight is fought again without damage to
more than one, effects on hit, own healing, own shields, aid for allies, auras, slows, control, speed,
range, cuts of resistance, executes, and not dying, one at a time (`clashes/channels`). A regression of
who really won on gold, levels, numbers, the margin without it and what it adds tells how much of a
simulated death there is in real life. The game is balanced, so a simulator that is right gets about
the same from each: less, and it makes too much of that channel; more, too little. It also says how
each goes with the rest (none by more than 0.25 today), and tells as one those that always go together
(none does). Fifteen fights for each real one: 1,500 matches by default (25 s), or `--all` (50 s). Kept in
`target/auditoria/lutas-canais.json`. With three or more a side the whole margin gives 0.66 ±0.16.
Told apart from it: too little is made of aid for allies (1.12 ±0.36), of auras (2.76 ±1.47) and of
range (1.02 ±0.33), too much of own healing (-0.02 ±0.65). In duels it gives 0.65 ±0.05, and too much is
made of slows (-0.25 ±0.42), range (0.25 ±0.13), effects on hit (0.50 ±0.12) and not dying (0.47 ±0.13).
**A figure of this table points at an error in the sums, or teaches one number for a kind of effect,
the same for everybody.**

Whoever is credited with a part in a fight is more often on the side that won it; `--near` counts only
those who stood near, the same for both sides.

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

## The judge from outside (`matches`)

`coach matches <folder> [<folder> ...]` asks what no fight can tell: whether the bag the engine likes
best wins more *matches*. It reads public matches, one player a line and ten lines a match, with what
each held at 14, 20 and 26 minutes; a match that is there twice counts once. Every bag gets the
value the simulator sees in it: the fight of all ten with it, less the same fight with nothing in
it. The part that goes away without its health, armor and magic resist is *raw defense*, the part
that goes away without its numbers of damage is *damage*, and the rest is *effects*.

Then who won is held against that value, among people with the same champion, lane and minute.
Nothing else is asked: not what others buy, and not how often. `--matches` (3,000: about a minute, or
two on a busy machine), `--seed`. Half of the matches, dealt by match, are to fit to and half are hidden.
The ten of a match win and lose together, so every interval counts matches and not players.

What is held equal is told twice, because it decides the answer:

- **Gold, level, lead and price**, and how many items are finished.
- **The rest of the fight too**: how it goes with my bag empty, and who dies in it. That is how the
  engine chooses, with everybody else already there. Without it a bag is praised or blamed for its
  company: health is worth most in fights that are being lost.

It also tells the bag by minute, class and state of the match, what 1000 gold of plain defense and of
plain damage win, what was bought after 14 with all equal that was there at 14, and how much of who
wins in the hidden half the value foretells. All of it is kept in `target/auditoria/partidas.json`.

### What it changed: raw defense counts for three quarters (`judge/credit.rs`)

Points of a hundred matches for a second of each part, over all 13,143 matches:

| Held equal | Half | Raw defense | Damage | Effects |
|---|---|---|---|---|
| gold, level, lead, price | to fit to | +0.08 ±0.11 | +0.09 ±0.06 | +0.30 ±0.12 |
| | hidden | -0.09 ±0.11 | +0.13 ±0.05 | +0.32 ±0.12 |
| the rest of the fight too | to fit to | +0.14 ±0.13 | +0.13 ±0.08 | +0.15 ±0.10 |
| | hidden | +0.05 ±0.12 | +0.16 ±0.08 | +0.09 ±0.10 |

So most of what makes raw defense look worthless is who buys it and when, and not all of it. The
share of its seconds that wins as much as the rest of the bag is 0.69 ±0.58 with the rest of the
fight equal (0.77 ±0.37 with the simulator of commit 1482afd, which this number was chosen with) and
0.09 ±0.40 without that. `RAW_DEFENSE` is 0.75, one number for every champion and item, and only for
the fighter being advised. In the hidden half the value then foretells 13% more of who wins (+89 ±43
millionths over 691), and with the rest of the fight equal no more and no less (+18 ±26).

Tried and left out, since they foretold no better in the hidden half: weighing my deaths, my allies'
and the enemies' differently; less for aid to allies (real fights ask for more of it, not less);
more for effects or for damage; the duel in the lane beside the team fight; less for each further
second. What damage does outside of fights (minions, towers) comes to 0.004 s a minute for 1000 gold.

**What this does not prove.** The hidden half was looked at while the options were being weighed, so it
is not as good as unseen, and anything from 0.5 to 1 goes with these matches. The gold in plain
numbers says too little by itself: in the hidden half 1000 gold of defense wins -0.22 ±0.66 points
and 1000 of damage +0.18 ±0.52, for 2.65 s (3.34 before) and 2.49 s.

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

Fights ask for no change today: in 300 matches every knob stays where it is, and values far from it
tie with it. What they did teach were kinds of effect, by `--channels` and by who hurt whom: `dodging`,
`bunched` and `back_focus` were chosen on two thirds of the matches and tried once on the others.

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
| `judge/credit.rs` | part of the health, armor and magic resist of my items that counts | 0.75 |
| `matches/equal.rs`, `regress.rs` | places where the effect of what is held equal may bend; fewest bags of a champion, lane and minute | 4; 8 |
| `perks/depth.rs` | minutes the match is cut at; keystones improved; pages valued whole | 3.5, 8, 14, 21; 2 (3 for the table); 14 |
| `perks/improve.rs` | changes in a place looked at again in the second pass | 3 |
| `perks/advice.rs` | times page and path are chosen for each other; questions for that path | 2; 1200 |
| `perks/outside.rs` | how often I am the one who strikes first | half |
| `perks/teleport.rs` | part of a fight left on arriving; units walked back, side and middle | half; 10,000 and 8,100 |
| `skills/choose.rs`, `ask.rs` | what a less plain order has to win; minutes looked ahead | 50 gold; 30 |
| `why` | minutes after an item is ready; others tried in every fight | 5; 10 |
| `advisor`, `search/steady.rs` | share within which two starts tie; starts compared; gold, as a share of the usual one | 5%; 4; 0.8, 1, 1.2 |
| `advisor`, `search/settle.rs` | paths looked at again with my real gold, of all and of those that begin as chosen; rounds of small changes | 8, 6; 2 |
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

## Measured (6 threads of 24, on a machine others were using)

`cargo test --release -p coach --test measure --test measure_doubt --test measure_swing -- --ignored
--nocapture --test-threads=1`, over 12 drawn matches at minutes 0, 6, 14 and 22. Times came out of
that machine and move by a fifth from one run to the next; questions do not move.

| | Everybody known | Only me known |
|---|---|---|
| Whole recommendation | 0.80 s, 1.06 s at most; 2934 questions | 1.20 s, 1.44 s at most; 2754 questions |
| With 15% more or less gold than usual, my level seen | 1.06 s, 1.39 s at most; 3365 questions | 1.57 s, 1.98 s at most; 3233 questions |
| The same, my level not seen | 1.26 s, 1.84 s at most; 3870 questions | 1.68 s, 2.21 s at most; 3554 questions |
| When the last one stands | 86 ms; 156 questions | 153 ms; 164 questions |
| Lost against a search ten times as large | 1.4%, 4.3% at worst | 2.7%, 12.8% at worst |

What to go for is chosen in the match with the usual gold and settled in mine: when they differ there
is that much more to ask. A level that was seen saves the second set of fights. 3000 questions instead
of 2200 (`Config::budget`) would lose 1.8% instead of 2.7%, and as much at worst.

| In the 40 cases of `first-look.txt` | Mean | At most |
|---|---|---|
| Runes, shards and spells | 1.46 s; 2536 questions | 2.10 s; 2991 |
| Order of the abilities | 0.23 s; 210 questions | 0.37 s; 215 |
| Purchases | 1.22 s; 3029 questions | 1.78 s; 3967 |

`why` takes 95 to 150 ms for all the items of an answer. `mimalloc` is only in the command: with the
system's allocator threads wait for each other, which took a tenth more. The app decides its own.
Nearly all of the time is `combat`'s, so an answer takes as long as the questions asked, and moves
with every change to that crate.

The table takes 4 min 46 s with 6 threads (the command takes 12 unless `LOLDIFF_THREADS` says
otherwise), 3 min 50 s with the simulator of commit 1482afd: in the last round none of the 191 builds
changes, and 1 in the one before.

| Changed | Same first target | Same first purchase | Value lost, mean and worst |
|---|---|---|---|
| Every champion's attributes by up to 1% | 11 of 12 | 11 of 12 | -0.2%, 0.0% |
| The same, with `simulate_steady` | 12 of 12 | 12 of 12 | 0.0%, 0.0% |
| My gold by 20%, my items known | 40 of 54 | 14 of 54 | 2.4%, 43.0% |
| 11 line-ups instead of 5, only me known | 8 of 12 | 12 of 12 | -0.2%, 5.5% |

The first purchase is what the gold in hand can pay for, so another fifth of gold changes it. From
the same inventory, over three draws of 18 (`LOLDIFF_SEED` 2026, 7 and 8), the first *finished* item
other than boots stays in 46 of 54; in 2 the extra gold finishes another one at once, as it should; in
3 another is better by more than 3% with that gold; in 3, none to two of each 18, it changes for no
such reason. With my level seen, as in a real match, that is 1 of 54. Before, with the simulator and
the table of commit 1482afd, it was 7 of 54, and with those same two it is 1 now.

**Why `simulate`**: `simulate_steady` costs about 2.6 times as much and is hardly steadier: shaken by 1%,
it keeps the first item in 12 of 12 and `simulate` in 11, at no loss. Averaging over scenes, line-ups
and minutes already does what it is for.

## Development

    cargo run --release -p coach -- build Kalista bot --vs bot=Draven,sup=Leona --explain
    cargo run --release -p coach -- build Draven bot --minute 15 --vs mid=Syndra+2500
    cargo run --release -p coach -- perks Lux mid --vs mid=Zed
    cargo run --release -p coach -- skills Udyr jungle
    cargo run --release -p coach -- why Kalista bot --vs bot=Draven,sup=Leona
    cargo run --release -p coach -- cases crates/coach/first-look.txt
    cargo run --release -p coach -- look crates/coach/first-look.txt target/auditoria/olhada-runas
    cargo run --release -p coach -- typical target/typical/typical.json
    cargo run --release -p coach -- worth crates/coach/first-look.txt
    cargo run --release -p coach -- facts <matches.json>
    cargo run --release -p coach -- fights <folder of fights> --where
    cargo run --release -p coach -- fights <folder of fights> --channels
    cargo run --release -p coach -- matches <folder of public matches> [<another> ...]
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

`cargo test --release -p coach --test legal` checks the page and the order of abilities of every
champion against the game's rules; without `--release` it looks at one champion in six.
