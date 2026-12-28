# advisor

The purchase path: in which order to buy, when, and when to change one's mind. It knows items (from
`gamedata::gear`), gold, the clock and the trips to base. What a set of items is worth it asks a
`Judge`, and knows nothing else about it: no champion, no simulation. `coach` is the judge.

- `advise(&Catalog, &impl Judge, &Request, &Config) -> Advice`: the call. The same question gets the
  same answer, whatever the number of threads.
- `Timeline`, `follow`: what somebody will hold at each minute, buying a given order.
- `scene_weights`, `outlook`: how many fights of each kind there are, by minute and by stretch.
- `sketch`: `advise` for whoever only has to know about what is held when, and shows it to nobody.
- `explain`, `appraise`: where the value of an order comes from.
- `parallel::map`: the one way these crates use threads.

Nothing here panics, whatever it is given. `Judge::stopped` calls a search off: what comes back then
is no answer, and whoever pulled the signal knows. `Previous`, `Situation`, `Shop` and `Lane` are read
and written by `serde`.

## The search (`search`)

What to go for is chosen with the gold that is usual at that minute, whatever I have, and with me as
strong as is usual where the judge knows of it (`Judge::usual`): with a little more or less the search
would look at other paths, and turn a tie over for no reason. What comes out is then valued, and
polished, with my real gold, which decides when each thing is bought. It only changes the first item
when that one loses more than a tie with it (`search/settle.rs`).

`Request::places` says which finished items may be the first ones, and `Request::apart` which of them do not
go in the same build. Every path keeps to both, starting from what is held; what it is held on to, and what
`Places::begun` names, are not asked about.

1. **Prune**: every item alone, at one moment, and next to the best of them at another. The best 14 and
   3 pairs of boots go on. A path that few of them go with is filled up from all the others.
2. **Beam**: orders of up to three items, 32 and then 4 at a time. The best order of each of the four best
   first items is always kept, or one good first item would push the others out.
3. **Refine**: the best orders by different first items, every item tried in front of the best one, and
   the basic boots earlier. Each is polished by small changes, valued in full over the whole match.
4. **Steady**: first items that tie are compared in the usual match, with less and more gold, and
   where `Judge::elsewhere` says the enemies may be. The last recommendation wins a tie.

Of the paths that begin with that item and tie, the last recommendation is told, or else the one that
starts cheapest or the most used one (`search/used.rs`): what each item has to prove at its place, as far
as all of them get in the match. Both are finished by the same steps, and the most used one is only told
when, finished, it gives up nothing: the fights within 1% of the other's, its boots no later by the clock,
and every item that answers the enemies.

It aims at 2,200 questions (`Config::budget`). `coach/README.md` tells what that loses against a much
larger search, how long it takes, and how often the first item changes with a little more gold.

## What to buy now (`next`)

The list goes with the gold. While the next item is the same and nothing was bought, more gold only adds
to it or joins what is there into something made of it: no part is ever traded for another. The list comes
back in `Previous::buy` and is bought again from the start, so it is kept in an order in which nothing on
it is used up by the rest of it (`next/list.rs`). What it already goes to stays at the head of the path,
whatever a search finds after that (`hold/head.rs`).

A held path is never shorter than the bag has room for: what a sale or a purchase given back leaves
open is filled by the fights, after what was told (`search/late/room.rs`). Which path goes with which
bag is for whoever asks to remember: the app hands back the one it was told for it (`engine`,
`plan/bags.rs`).

## What no fight shows (`value/scale.rs`)

A gold is worth 0.0016 s of fighting a minute, `worth_of(gold)`. A point of move speed outside fights
is worth what it costs in the shop, 12 gold.

## Development

`cargo test -p advisor` needs no sheets but for `growing`, `more_gold` and `real_catalog`, which read
`target/gear/gear.json` and fail without it.
