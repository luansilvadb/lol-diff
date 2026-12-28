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
| `force::Force`, read by `serde` | how strong the engine finds every champion in every lane, and whether real matches bear it out |
| `draft::Strength`, read by `serde` | what real matches say of every champion in every lane; `draft::KEPT` is the one kept here |
| `Strength::notes(&Draft, damage)`, `note(&Draft, champion, damage)` | `Vec<Note>`, best first, or one of them: wins in 100 over the usual pick, and each part of them |
| `counters::counters(&Strength, champion, lane)` | `Vec<Versus>`: those it does better or worse against by more than the margin, the best to face first |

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
- **A new table from the one before**: `Making { threads, rounds, before, tested, stop }`. With `before`,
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

`explain_match`, `appraise_match`, `settle_perks`, `worth`, all of `facts`, `clashes` and `tune`, and
what makes and checks the list of `force` are for development.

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
| Stacks | left to `fighters`, by the minute; those of troops killed with a key, by its haste and rank too |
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

## What may be recommended (`tested`, `data/tested.json`)

The fights choose, but only among what real players have tried with that champion in that lane. Left
alone they gave Evelynn Locket and Redemption, Jinx Trinity Force and Kennen Guardian: a little ahead
on paper, by effects the simulator takes to be perfect, and nothing anybody plays.

- **Tried** is in at least 30 matches of the champion in the lane, and in at least 1 in 100 of them. A
  lane with fewer than 1,500 matches goes by all those of the champion.
- It is asked of finished items, boots, keystones and the other runes, of spells and of the order of the
  abilities, and of what a match begins with (below). Flash is no exception: with Hecarim in the jungle it was in 95 of 12,898 matches, and
  with Yuumi in 39 of 9,314, so they get two other spells.
- **Places**: the first finished item of a match has to have been tried as the first, and the second as
  the second, by those same counts. From the third on, any that was tried goes. Whoever has finished
  one is choosing the second, and whoever has finished two is free; what a support's quest gives is
  none of them. A place that nothing tried there can take is free too. `advisor::Places` is the rule,
  for the search, for the second best start and for the table of usual builds alike.
- **Boots**: the table names the pairs that were not tried. Those that no shop sells go by the pair they
  come from, and the basic one is everybody's.
- Past that line, of what only one is taken of, **the rarer, the further ahead it has to be** (below).
  Shares are what count: twice as many matches of the same things give the same table, and so the same
  answer.
- A **new item**, in fewer than 3,000 matches of all champions together or in no list at all, is only
  for a champion that has each of its stats on at least 4 of the finished items tried with it.
- A champion that is not in the table chooses freely, and so does everybody without a table.
- What somebody already holds is never asked about: the rule is for what is told from there on. Nor is
  the place of the item that `advisor` holds on to: once begun, it stays until it is done.
- A **part in the bag** (`begun.rs`) lets in an item that was not tried at that place, or a pair of boots
  that was not tried, only where nothing that was tried there is made of it: no item for that place and
  no pair. A Long Sword goes into 41 finished items and says nothing of which one is next. Asked at minute
  5 with only that in the bag and nothing recommended before, 46 of the 92 champions who begin with
  something made of one were told to begin with an item nobody begins with; now none is. The basic boots
  are a part of every pair, and do not count.
- **Pairs** (`pairs.rs`): things that were each tried may still be of two ways to play that nobody mixes.
  Twisted Fate went from Kraken Slayer and Lethal Tempo to Banshee's Veil and Void Staff, and 13 people in
  10,678 did. Two choices do not go together when whoever makes one leaves the other out: chance alone
  would have them meet in (matches with one) x (matches with the other) / (matches of the champion in the
  lane), they met in less than 25 in 100 of that, and chance would leave so few less than once in a hundred
  times (the tail of a Poisson). So 47 matches expected and 11 seen are proof, and so are 5 and none; 4 and
  none are not. One rule for finished items, boots, the keystone and the basic ability finished first, each
  with the others. Only lanes with 1,500 matches or more have pairs. `advisor::Apart` is the rule for the
  build, for the same three as the places.
- In the bottom lane nothing is said of boots: its quest keeps them out of the inventory a match ends with,
  which is what is counted.
- **What was done decides the rest** (`going.rs`): the keystone brought, the items finished and the points
  spent. The build goes with them, the ability finished first with the keystone and the items, and what does
  not fit is let go from the least to the most certain: the ability, then the keystone. `Request::going`
  carries both to `advisor`. No place is left with nothing to choose from: there the rule of before counts.
  The items that give too little for their price are cut before that, and the cut may leave nothing of the
  way to play somebody chose: then what it dropped comes back (`tested/offered.rs`). Of 979 keystones people
  bring with 191 champions and lanes that was so in three, all of them Shaco's, who got physical items with
  Arcane Comet. The purchases are weighed with the order of abilities chosen for the match, not the usual one.
- Before a match the keystone is chosen first (`perks/routes.rs`). The two best pages are each worth what they
  bring with a build that goes with them, and a second build is only worked out where the first does not go
  with both. The page that comes out ahead with its own purchases is the one told.
- A way to play so rare that the lane's count does not know its items has them listed apart (`Choices::own`):
  what whoever made that choice finished in at least 30 matches and 1 in 100 of them, only for whoever makes
  it. Without them Twisted Fate with Lethal Tempo had two items to choose from. It is him in the middle, with
  12 items for two choices, and nobody else.
- What somebody has finished counts in the pairs, by the item it was bought as: the build goes on from
  it. When nothing goes with it any more, it is not asked about. The item that `advisor` holds on to
  is never refused, and what comes after goes with it. A part in the bag lets in one that does not go with
  what is held only where it is of nothing tried there that does.
- The second best item that `why` names beside another (`why/instead.rs`) keeps to all of this too: it was
  tried, in that place, and goes with the rest of the build. Where there is none, none is named.
- **Abilities** (`keys.rs`, and `skills/tried.rs` is the rule): the basic ability finished first has to have
  been tried as the first, the two finished first and second in that order, and the first three levels as
  they are. Each list is held against the matches that got as far. From there on the order is plain: the
  ultimate when it is due, a point in each basic ability by the fourth level, and all the others in the
  one being finished. In 264 of 266 champions and lanes most people have those points by then; whoever is seen
  to put the first three points in a single ability (Aphelios, Udyr in the top lane) is let off that. An
  ability is finished with five ranks, as in the count, though a few have a sixth, and an ultimate that is
  a key like any other (Udyr) goes where the fights say.
- **The start** (`outset.rs`): the starting item has to have been tried as a purchase of the first 90 seconds,
  and so does the jungle's. Potions and wards are left out of the count, and a plain part, which many buy, is
  nothing the engine recommends. No count has the World Atlas, which a support is given: nothing is said of
  a kind of item that nothing tried there is of, so supports are left as they are, and whoever is never seen
  in the jungle still gets an item for it. The three **stat shards** go by all three together, in the order of the
  rows (`perks/shards.rs`): row by row, three that nobody takes at once would get through.
- Points already spent are not discussed. Two abilities still go with them when nothing else was finished
  before and no other is further than the next of the two, past the two ranks a start may leave in any.
  Where none do, every order the game accepts is weighed, as for a champion without data.

`coach tested <file> <together> <skills> <outset> <output>` makes the table from how many matches had each thing, under
`champion|LANE`: `[matches, {item: matches}, {rune: matches}, {spell: matches}, {first item: matches},
{second item: matches}]`, and from those in which the same player had two things at once, under the same
names: `{"n": matches, "i3006": with that item at the end, "k8008": with that keystone, "s1": finishing Q
first, "i3006+k8008": with both}`. Two left out of there never met. It counts the inventory a match ends with,
exact and by one measure for items, keystones and abilities alike; the count of items finished along the way,
which the pairs were made of before, drops what was seen less than five times, and of 29,374 pairs of items
the two only disagree for want of those few or at the very edge. `<skills>` has,
under them too, `[matches in which a basic ability was finished, {first: matches}, {first two: matches},
{first three levels: matches}]`, where 1 to 4 are Q, W, E and R and 132 is Q, E, W, and `<outset>`
`[matches, {item bought by 1:30: matches}, {"5008-5008-5001": matches}]`. The table kept
here is of 2,226,030 players in 222,603 ranked matches of 2026; it begins with the figures above. It takes
225 KB, 38 of them for the 4,922 pairs of items and boots that do not go together, 16 for the 1,482 of a
keystone or an ability, 19 for the abilities and 32 for the starts. The robot copies it into the
database as it is, and works the usual builds out again when it changes. `typical` makes the usual builds by it and
carries it along (`Typical::tested`), and that is where every answer reads it: the app applies the
very rule its table was made by. `allowed.rs` is the rule, and the only one who asks about it.

What it costs, over the 173 champions in their main lane, with the same runes on both sides: half of
the first three items of a free choice (255 of 519) had not been tried. The order that keeps to the
rule is worth as much as the free one in the median (0.0%, quarters at -3.2% and 4.2%), and loses most
with Evelynn (24.7%), Twisted Fate (23.6%), Veigar (20.0%), Pyke (18.9%), Rumble (16.7%), Singed
(16.3%), Ryze (15.6%), Irelia (12.2%), Viego (12.0%) and Malphite (11.3%). In 86 of them it is ahead,
by up to 42%: with every item there is to choose from, the search of `advisor` leaves better orders
behind.

The start came last. Left to the fights, 19 of 154 champions and lanes (supports aside) began with an item that
nobody begins with there, as Syndra with Doran's Blade, and 125 of 189 had three shards nobody takes together,
mostly health by level in the second row. Now none does. By the engine's own account, over the usual page, the
shards that were tried bring 2.6% less in the mean, 1.5% in the median and 13.0% at most (Rengar). The starting item
brings the same in 93 of 112 and 2.8% less in the mean; Sylas is far ahead of the others with 47.8%, and Veigar
follows with 26.7%. The items of the jungle all come to the same: no fight tells them apart.

Health by level is no slip of the sheets: it is 10 at level 1 and 10 more with each, against 9 ability power or
5.4 attack damage. In the lane the damage is ahead, and from the first team fights on the health is.

Places and boots came later. Asked only whether an item had been tried at all, 87 of the 173 began with
one that nobody begins with, 68 had such a second item and 33 such boots: Banshee's Veil first on Ahri,
Serpent's Fang first on Miss Fortune, Berserker's Greaves on Rammus. Now none does. On top of the
above it costs 1.4% in the median and 2.6% on average (quarters at 0.0% and 4.6%), with the same table
of usual builds on both sides, and most with Zyra (21.1%), Smolder (17.0%), Corki (16.0%), Neeko
(15.6%) and Shaco (11.9%). In 35 of them the order is ahead.

The pairs came after. Without them the answer mixed items that nobody builds together in 78 of the 191
champions and lanes of the table, 125 pairs in all; now it does in none. It costs 0.3% on average and 0.0% in the median, with the same table of usual
builds on both sides, and most with Master Yi (8.0%), Nilah (7.0%), Azir (4.8%), Diana (4.4%) and Swain as
a support (4.0%). In 96 of them nothing changes.

Those pairs were of items alone, and only where chance alone brought ten matches or more. With boots, keystones,
abilities and rare ways to play among them, 34 of the 189 champions and lanes that were counted had a pair in
their usual build that nobody makes, and Twisted Fate nine; now none has. Over every third of them, with the same
usual builds on both sides, the purchases cost 0.0% on average and in the median, and most with Yone (3.6%) and
Quinn (3.2%). A page takes about a tenth longer to choose, and purchases in a match no longer than before.

The abilities came after all of that. Left alone, the usual builds of 41 of the 191 champions and lanes
finished first what fewer than 1 in 100 people do, and 67 began with three levels as rare: Jinx finished
E, and had no point in Q before level 8. Now none does. Of what the best order brings over the worst it
costs 0.4% in the median and 3.9% on average, with the same table of usual builds on both sides, and most
with Jinx (36.0%), Tristana (30.8%), Azir (28.9%), Yunara (28.6%), Kled (24.2%), Braum (23.8%), Cassiopeia
(21.2%), Lee Sin (20.6%), Diana in the jungle (19.7%) and Ezreal in the middle (18.7%).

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

## Drafts and counters (`draft`, `counters`, `data/strength.json`)

Nothing here is simulated. The notes were once read off fights between every two champions, and told
who won 222,603 ranked matches of 2026 in 50.1% of them: chance. The strength they gave a champion was
unrelated to the real one in four of the five lanes, and next to the real one they added nothing. So
the real one is what is used: what came of matches already played.

`coach strength <matches> <output>` counts it, in 37 s. A match is a line of the file: `v` (its patch),
`sides` (the five champions of each, from top to support), `won` (0 or 1), `at14` (gold and level
of each one at 14 minutes, or `null`) and `k`, which only deals the matches out and is never
written. The table is 136 KB and lives here, in `data/strength.json`. The robot copies it into the
database and never makes it: a new one is made by hand, when there are new matches. It has:

- **Each champion in each lane**: the wins in 100 and the gold at 14 minutes over the usual pick of
  the lane, which is the mean of its champions, each by how much it is played. The ten of a match
  are told apart by least squares, so a champion is not worth less for the company it keeps. Nobody
  is in it with fewer than 200 matches in a lane, and the screens say so.
- **Each two who meet in a lane**: the gold left over after what both usually have, and what it
  brings in wins. Each lane keeps it only where it helps to tell matches it was not counted from:
  gold and wins in the top, middle and bottom, gold alone in support, nothing in the jungle.
- **A team that deals one type of damage**: 4.7 ± 0.8 fewer wins in 100 if physical, 9.9 ± 4.7 if
  magic. The support does not count: what it deals changes nothing. The type is in the sheets.

Every number has its margin, and is pulled towards the usual by matches that say nothing: 1200 of
them for wins, 20 for gold. A match weighs half as much every 6 patches. These come from making the
table as it would have been at many a patch and seeing which foretells the next three best.

**The note of a pick** is the sum of its parts, in wins in 100: what its gold in the lane brings,
what it wins beyond that, who it meets, and the damage of the team with it in. 0 is the usual pick.
The first two are told apart because they often disagree. A champion that leads its lane does not
win more matches for it: the two are hardly related in the top, jungle and middle, and go against
each other in the bottom and support.

**How good it is.** Half of the matches, drawn one by one, are hidden while everything above is
chosen and counted from the others, and looked at once. On those 111,250:

| Right, % | The table | Without who faces whom |
|---|---|---|
| Who wins | 53.2 ± 0.3 | 52.9 ± 0.3 |
| Who wins, knowing the side of the map (51.9 alone) | 53.5 ± 0.3 | |
| Ahead in gold at 14: top | 59.8 ± 0.3 | 58.8 ± 0.3 |
| jungle | 58.3 ± 0.3 | 58.3 ± 0.3 |
| middle | 58.4 ± 0.3 | 58.1 ± 0.3 |
| bottom | 57.7 ± 0.3 | 57.5 ± 0.3 |
| support | 60.1 ± 0.3 | 60.0 ± 0.3 |

The lanes that keep who faces whom were told by the same hidden matches, which flatters the first
column a little. The second owes them nothing.

What it says is what happens. For each player, the note of their pick given the other nine, against
how their match ended:

| Said | −5.6 | −2.9 | −1.9 | −0.9 | 0.0 | +0.9 | +1.9 | +2.9 | +4.2 |
|---|---|---|---|---|---|---|---|---|---|
| Happened | −4.5 ± 0.5 | −2.3 ± 0.6 | −2.4 ± 0.4 | −0.7 ± 0.2 | 0.0 ± 0.2 | +1.1 ± 0.2 | +2.5 ± 0.3 | +2.9 ± 0.9 | +4.6 ± 1.2 |

Each win it said brought 0.98 ± 0.09. Those it calls counters were said to bring 311 gold and
brought 340 ± 25. It is furthest from the truth on teams with one type of damage: the physical ones
lost 4.0 ± 1.0 where it said 5.6, and the magic ones, of which there were 206, lost 15.3 ± 6.5 where
it said 7.9. The table kept counts every match, hidden ones too, in the same way.

Heavy crowd control, combos, global reach, siege, a front line, mobility and healing were counted
too, and change nothing beyond the margin. What the table does not know: the matches are of high
ranks and nearly all from North America, and a champion remade in the last patch is still told
mostly by the ones before it.

`coach draft <lane> --vs mid=Zed --with top=Malphite --ban Yasuo` prints a draft, and `coach drafts
<matches>` tries the table on matches it was not made from.

## Strong by the engine alone (`force`, `data/force.json`)

Which champions come out ahead in the fights whoever plays them, with no win rate, no pick rate and no
`strength.json` in the sum. **No lane of the list is proven today**, and each one says so.

`coach force <output>` draws 200 matches: ten different champions, each of those the table has a build for
in a lane coming up as often, with their usual build, runes, gold and level. Nine stay, and everyone who
plays the lane takes the tenth seat in turns, on both sides of the map, at minutes 10, 18, 26 and 34. Each
fights what `facts` says that seat fights, as often as `advisor` says. What is told is fights won in 100
over the mean of the lane in that very seat, so the matches drawn are no noise between two champions. The
margin is of which matches were drawn; it says nothing of how right the simulator is. The 2.3 million
fights take 40 minutes of processor, which would be 10 on 4 free cores and were 13 to 17 on a busy machine.
Pick rates only tell who plays a lane at all, through the table.

`coach force --check <matches>` holds it against real matches, one lane at a time, by a rule written before
any was looked at (`force/check`). The half of them hidden by `--seed` tells what each champion wins over
the usual pick, by least squares and pulled towards nothing. A lane is **proven** when the correlation of
the two lists, chance in the real one taken out, has its whole 95% interval above zero, the best quarter
by the engine won more than the lane with its whole interval above zero, and the worst quarter won less.
Intervals come from drawing the champions of the lane again 4,000 times. On the 111,250 hidden matches:

| Lane | Correlation | Best quarter won | Worst quarter won | Proven |
|---|---|---|---|---|
| Top | -0.49 (-0.76 to -0.12) | -0.67 (-1.15 to +0.02) | +0.46 (-0.29 to +1.07) | no |
| Jungle | -0.31 (-0.68 to +0.16) | -0.66 (-1.59 to +0.49) | +0.29 (-0.30 to +0.83) | no |
| Middle | +0.31 (-0.04 to +0.61) | +0.30 (-0.35 to +1.05) | -0.33 (-1.44 to +0.45) | no |
| Bottom | +0.07 (-0.40 to +0.52) | +0.33 (-0.91 to +1.41) | -0.48 (-1.21 to +0.70) | no |
| Support | +0.27 (-0.16 to +0.65) | +0.72 (-0.44 to +1.38) | -0.17 (-1.07 to +0.47) | no |

The rule can say yes: what the other half of the matches tells of each champion, put in the place of the
list, passes in all five lanes (0.80 to 0.97).

**Fights won is not what is wrong.** By how much a fight is won, and by who is left standing (which is its
gold too), the open half gives the same correlations within 0.06 in every lane. That half chose between
them, and only another ahead by 0.10 in the mean of the lanes would have replaced it.

**Where it goes wrong**, told by the open half (`--open`), so that the hidden one stays unseen:

- **It pays for being hard to kill, and nothing for control.** With seven ratings of the champions weighed
  together within each lane, a step of toughness moves the list by 0.23 of its spread (t 2.6) and one of
  control by 0.00 (t 0.0). Real wins move by 0.04 in 100 (t 0.3) and by 0.43 (t 3.7). It is so in lane
  trades, encounters and team fights alike.
- **Range is a burden in duels** (t -4.3 in lane trades, -3.4 in encounters), none in team fights, and moves
  real wins nowhere (t 0.0).
- **Top** is where that costs most: tanks go with a higher place in the list (+0.43) and with fewer real wins
  (-0.42). K'Sante, Volibear and Illaoi are the furthest above the truth, Quinn, Singed and Camille below.
- **Jungle**: whoever chooses the moment comes out too low (Shaco, Evelynn, Rengar). `threat.rs` draws who
  finds whom by lane and by the duel, and stealth has no part in it.
- **What the sheets leave out** (`fighters left-out`) explains some 3% of it: with more left out a champion is
  told too low (t -2.3), most of all with control that only comes on a condition and keys no fight can use.
- No minute is better than another: no lane moves by more than 0.22 between any two of the four.

These were looked for after the answer was known: they say where to look, and prove nothing by themselves.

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

### The rarer, the further ahead it has to be (`tested/handicap.rs`, `advisor`, `margin.rs`)

A fight told by the simulator is only right about two times in three, so a choice that hardly anybody
makes does not win by a hair. What a choice is worth, to whoever picks, is what the fights say minus

    margin x ln(how often the most common one there was made / how often this one was)

`margin` is in seconds of fighting a minute, as the fights are told: 0.06 where exactly one of a kind is
taken (`advisor::MARGIN`: the keystone, the spells and the shards of the rune page, the two abilities
finished first and the starting item), and 0.06 on finished items and boots (`advisor::ITEM_MARGIN`).
In a near tie the most tried wins; a lead over that wins whatever people do. What somebody already brought
is not asked about. The shares are kept in `tested.json` (`usage`, in thousandths), by the same lane rule
as the lists; a table without them holds nothing against anything. The minor runes are not discounted.

A path takes many items, so there the discount only tells one path from another, and never whether
anything is bought:

- what is measured against buying nothing (a tie, keeping a recommendation, leaving boots out) is taken
  from what the fights give, with no discount in it;
- each item is charged, at the place it is bought in, for the share of the match it is held in: what the
  match never gets to costs nothing;
- the shop list and what is told (`gain`) have no discount;
- an item that answers the enemies has nothing to prove where they ask for it (`tested/answers.rs`):
  wound reduction against healing, magic resistance or armor against four who deal that kind of damage,
  percentage penetration against two or more tough ones. How often it is made was counted over all teams.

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
| Magical Footwear | the price of the boots, from the minute they come; until then the planner buys none (`known/footwear.rs`) |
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

All of that is for whoever is not in `tested`. For the others the choice is among the plain orders that
were tried (`tried.rs`). `gain` is still told over the worst plain order there is, tried or not.

## One item (`why`)

Told five minutes after the item is ready, with what I hold then: its gain by kind of fight, how much
of it goes away without each known enemy, by its numbers alone and without each of its effects, and
the best item to have in its place. That one may be ahead: the order was chosen for the whole match
and not for that minute. An item an ordinary match does not get to is looked at when a longer one would
have it, with what I would hold then, and `Why::long` says so. A part that has been built into
something bigger by then (the plain boots) is told with it back in that place. With
`Effort::ordinary`, as a whole build is told, both are left out.

## When two starts are as good (`advisor`, `search/steady.rs`)

First items within 5% of the best are compared again in matches that do not depend on what I have
right now: the usual gold of the minute, a fifth less and a fifth more, and once with the known
enemies buying their second usual build (`Judge::elsewhere`). The recommendation already given wins
what is still a tie.

All of that is asked of the match with the gold and the level that are usual by now
(`Judge::usual`), so that whoever has a little more and whoever has a little less look at the same
paths; `search/settle.rs` then brings what came out to my own match. A level that was seen stays as it
is: with it only what I can buy changes, and no fight has to be fought twice.

## The last places (`advisor`, `search/late.rs`)

Nothing ready after the minutes a path is valued at (30 at most) counts in the search. Those places
are filled again, one after the other, by what adds most to the bag there will be by then, its price
counted as in the second best of `why`, in the fights of five minutes after it is ready. What fits in
those minutes does not change, boots keep their places, and a recommendation that stays keeps what it
had.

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

## Following the advice (`follow`)

`coach follow <folder>` asks what the app is for: did whoever bought what the engine would have told
them to win more than whoever did what most people do? It reads real purchases, a file for each champion
and a purchase a line: the ten as they stood at that second, the finished item that came next, and what
became of the match. The engine is asked about each as the app would ask it. It is never told what was
bought, who won, or anything later, and what most people do is counted in the *other* half of the matches.

People are held against each other only where the two disagree and the person did as one of them says, among
those of the same champion, lane and item of the build (`matches::regress`), with the minute, my gold, my lead,
that of my team, my level and the strength of the ten champions equal. Every interval counts matches and not
players, and nothing is said with fewer than 30 people on either side.

- **Wins** are what counts. Gold over the lane opponent, and kills and assists less deaths, from the
  decision to 8 minutes after the item, are a second judge; where they say the opposite the table says so.
- **Every decision** also counts once more: do those who leave more seconds behind win less?
- **Runes, pages and spells** are asked about once a match, knowing only the ten champions, in every match
  there is (`--games` caps them): 30 on each side only gives a figure, and a tie takes thousands. A champion
  is left after 150 only when none of the four questions (keystone, page, spells, lesser runes) can ever have 30
  on each side in any lane (`sides`, `worth_asking`). With the lesser runes among them, that is rare.
- **Items and runes** each have their verdict (`items_verdict`, `runes_verdict`), so one can be answered while
  the other is being measured; `verdict`, which the app shows, asks for both. Where there is nothing
  to tell, `wins` and `margin` are left out, not written as 0, and so is `total`.
- **What is like most people** has nothing to compare: where the engine goes for what most people do in every
  one of 30 or more matches looked at, that part holds nothing back and the other decides alone, without a
  figure of its own. Where both are so, it is a tie of exactly nothing (0 ±0). Only a difference short of
  matches is still *measuring*.
- **Untried** is what fewer than 30 people made there. It is neither a win nor a loss. A champion of which the
  engine's keystone, one of its first three items or most of what it tells is untried is still *measuring*,
  however good the rest looks (`verdict.rs`).
- **Where the engine says too much** holds what each item and rune is worth to it over what others took there
  against the matches it won, and tells how much of that goes with the kind of effect. Seconds are turned into
  matches so that both go equally far from one thing to another: it is an order, not a measure of the engine.
  - **What it says of an item** is its worth over the usual item *of the same decision*, then held between those
    who took it and those who took something else: in another match everything may be worth less, and an item
    bought mostly there would read as a worse one. Runes and spells are still held across matches, as the usual
    one is often not among those valued (`compared.rs`).
  - **The matches an item won** are counted in every purchase of the files, not only in those the engine was
    asked about (`--each`), as counting them asks nothing of it. The margins come out about half as wide. The
    two sides so weigh champions differently: every champion is asked about alike, and bought as often as played.
  - **An answer** (*too much*, *too little*) is only given where the two sides differ by more than their doubts
    once all the things of the table are counted (Benjamini-Hochberg, 1 in 20 of the answers may be chance),
    with the rate taken as given (`many.rs`). The others say *no answer*; those that hold are listed first and
    never cut. Kinds of effect are not marked.
  A keystone, or a keystone with a second tree (a page), is worth the best page `pages.rs` finds with it,
  whether or not the engine would tell it; a lesser rune, what that page gains with it in its row, against
  the others of the row taken with the same keystone. Plain numbers are a kind too, against everything that has an effect. What has no value, such as
  a keystone nobody was ever seen to try with the champion, is not listed.

The search of a recommendation takes seconds, and this one asks tens of thousands of times: `weigh.rs` keeps the
fights and cuts the paths short, and `pages.rs` looks for the best page of each keystone once for a champion in a
lane, so that a match only chooses among them. A duel met in another match, or a fight already run in this one,
is not run again (`judge/recall.rs`): it changes no figure and saves about a tenth of the time, as most of it
goes to team fights, which no two matches share. `--each` (1,500 decisions of each champion), `--games` (all the
matches of each for runes), `--seed`, `--threads` (4), `--champion`.
Answers stay in `target/auditoria/conselho/`: with `--kept` only what is missing is asked, so a run that was
stopped, or a longer one, goes on from there. After a change to the engine, run it without `--kept`. All that was
found is kept in `target/auditoria/conselho.json`; with `--champion` only that champion is replaced there, and the
figures of everybody stay those of the whole run.

`--whole 200` tells how often the short account and the app go for the same item, and in a fifth as many matches
for the same keystone, page and spells; the next report carries what it found (`agreement`), unless the patch,
the program, the sheets or the table changed since (`acordo.json` holds which, and so does `engine` in the
report). Read the tables of pages as the short account's until the page agrees about as often as the keystone
does.

Two things it cannot tell. A purchase is only there once the item was finished, so whoever lost before that is
in no list. And the matches are of patches before the one the sheets are of.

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

## How far it has come (`progress`, `data/progress.json`)

`progress` adds one measurement of the advice to the readings the app shows in Settings, "Progress". It
never starts over: a file that does not read is an error, and an older reading is never taken away.

- Of each champion and lane it keeps the verdict, the extra wins in 100 matches, the margin and the
  matches, with two decimals. Whatever else the measurement tells stays out, the matches above all.
- A lane still without an answer, with fewer than 1 in 10 of the matches of the champion, is left out.
- A rank measured in fewer than 200 matches is left out: one of 16 matches came out as -796 extra wins
  in 100, which the app would read as a loss.
- The file goes into the database only when `data/progress.json` exists. Without it the app says that
  the measurement has not arrived, so no example belongs there.
- The first reading, of 282 lanes, takes 26 KB, in a file every player downloads. Once a newer one
  comes, an older one keeps only the verdict and the four figures of each lane.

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
| `advisor`, `margin.rs` | seconds a minute a choice has to lead by for each e times fewer players: one of a kind; items and boots | 0.06; 0.06 |
| `tested/answers.rs` | healing of the enemy team that asks for wound reduction; enemies of one kind of damage; toughness and number of the tough | 6; 4; 3 and 2 |
| `perks/outside.rs` | how often I am the one who strikes first | half |
| `perks/teleport.rs` | part of a fight left on arriving; units walked back, side and middle | half; 10,000 and 8,100 |
| `skills/choose.rs`, `ask.rs` | what a less plain order has to win; minutes looked ahead | 50 gold; 30 |
| `why` | minutes after an item is ready; others tried in every fight | 5; 10 |
| `advisor`, `search/late.rs` | minutes after it is ready; others judged in every fight; minutes followed for it | 5; 8; 60 |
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
| `follow/weigh.rs`, `follow/look.rs` | minutes ahead an item is looked at; items looked at closely; least share of a scene that is fought | 9; 4; 10% |
| `follow/verdict.rs`, `follow/made.rs` | margin that still makes a tie; times made under which nothing is proven | 3 in 100; 30 |
| `follow/pages.rs`, `cli/follow/bringing.rs` | pairs of a second tree valued whole; matches asked about at a time | 3; 150 |
| `progress.rs` | share of a champion's matches a lane without an answer needs; matches a rank needs | 1 in 10; 200 |
| `tune/bench.rs` | what moving a knob over its range has to win; standard errors that are not chance | 1%; 2 |
| `tune/evolve.rs` | standard errors for a knob picked among dozens of values; steps to its exact place | 3; 1/8 to 1/100 of the range |
| `tune/ties.rs` | distance at which a knob is defined; standard errors for it | a quarter; 2.8 |
| `advise.rs` | minute before which not knowing my items means having none | 1.5 |
| `force/field.rs`, `cli/force.rs` | minutes looked at; matches drawn | 10, 18, 26, 34; 200 |
| `force/fights.rs` | share of the minute under which a fight is not simulated | 0.5% |
| `force/check` | part of a lane that is its top, and its bottom; times its champions are drawn again | a quarter; 4,000 |
| `fighters`, `guess.rs` | how often what a key does only sometimes happens: a wall, a wall the champion brings; best spot of an area, part of the way of what grows with the distance; another key first, bar in its best part; struck meanwhile, unseen, from behind, another enemy beside, target low on health | 30%, 50%; 40%, 40%; 60%, 50%; 80%, 50%, 33%, 30%, 50% |
| `draft/measure/table.rs` | matches before anything is said of a champion in a lane, and of two who meet | 200; 30 |
| `draft/measure/choose.rs` | patches that judge a table, after the last one it was made from | 3 |
| `draft/measure/wins.rs` | matches that say nothing each type of damage starts with | 100 |
| `draft/measure/field.rs` | gold past which a lane is simply lost; groups the matches are shared out in | 4000; 5 |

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

`why` takes 95 to 150 ms for all the items of an answer. `mimalloc` is in the command and in the app: with
the system's allocator threads wait for each other, which took a tenth more.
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
    cargo run --release -p coach -- follow <folder of purchases> --each 250
    cargo run --release -p coach -- often <matches told kill by kill.json>
    cargo run --release -p coach -- tune <matches.json or folder of fights>
    cargo run --release -p coach -- strength <matches, one a line> crates/coach/data/strength.json
    cargo run --release -p coach -- force crates/coach/data/force.json
    cargo run --release -p coach -- force --check <matches, one a line> [--open]
    cargo run --release -p coach -- tested <matches that had each thing.json> <each two things.json> <each order of abilities.json> <each start.json> crates/coach/data/tested.json
    cargo run --release -p coach -- progress target/auditoria/conselho.json crates/coach/data/progress.json
    cargo run --release -p coach -- draft top --vs top=Darius,mid=Ahri --with mid=Zed --ban Yasuo
    cargo run --release -p coach -- drafts <matches, one a line>

`--vs mid=Syndra+2500` puts her 2500 gold ahead; `--steady` runs every fight with
`simulate_steady`, and `--threads 4` leaves the rest of the machine to others. `worth` takes a file
of cases or a list (`"Kalista bot, Ekko mid"`), tells what 1000 gold of each stat gives a champion in each
scene, and keeps it in `target/auditoria/valor.json`: a strange build is first a strange line
there. The table is the one the app comes with, `resources/data/typical.json`, or the one
`LOLDIFF_TYPICAL` names, which is made on the spot when it is not there. The sheets come from
`target/kits/kits.json` and `target/gear/gear.json`, or from the same two folders where
`LOLDIFF_SHEETS` says. The tests read the two in `target/` and the tables of `resources/data`, and fail
saying which file is missing: `npm run fetch-data` at the root makes `resources/data`, and with
`-- --local` it makes from the sources the `kits.json` and `gear.json` to copy into `target/`. `draft` and `drafts` read
`data/strength.json`, or the table `LOLDIFF_STRENGTH` names, and `force --check` reads and writes
`data/force.json`, or the list `LOLDIFF_FORCE` names. `typical` keeps to `data/tested.json`, or to
the table `LOLDIFF_TESTED` names. `strength` draws the hidden half by
`--seed`: with the same matches and seed it makes the same table.

`cargo test --release -p coach --test legal` checks the page and the order of abilities of every
champion against the game's rules; without `--release` it looks at one champion in six.

`cargo test --release -p coach --test all -- --ignored anybody_brings --nocapture` asks for the build of
every keystone people bring with every champion and lane, and holds that it goes with the keystone and
the ability. It works out some 980 builds, a matter of minutes. The tests that always run ask only about
those that leave three items or more out.
