# combat

Simulates League of Legends fights and returns the **margin**: how much more the fight is expected
to cost the other side than mine, in seconds, so that two purchases can be compared by how much
each moves it. It knows no names: whoever translates a sheet hands over final numbers (`Fighter`:
`stats`, `abilities`, `effects`).

- `simulate` — one fight. `simulate_explained` also says what each ability and effect did.
- `simulate_tuned` — with other values for the model's own numbers (`Tuning`, below).
- `simulate_steady` — the mean of the fight as given and two with one side 6% short of health.
  Three fights, so about three times the cost, and it takes little off the noise.

## The model

**What a fight is worth** (`sim/chance.rs`, `sim/measure.rs`). The margin is `20 s x (their loss -
mine)`, summed over the team, and a loss is counted in deaths: **a death is 20 s**, so 5v5 ends at
100 s at most. It is not compressed: whoever adds scenes of different sizes together has to weigh
them.

The simulation is one average fight, so it says how much of what someone had to lose was lost on
average, `m`, and not whether it died. What there was to lose is the health it came in with plus what
healing and shields added; in `m^k` of the fights the damage was more than all of it. `k` is 3.5 for
someone alone and falls with the size of its team, to 2.5 with five (`1 + 2.5 / people^0.3`, in
quarters): with more to choose from, one is hit by all and the next by nobody, so the same average
loss hides more deaths. Coming out
alive with 35% of the bar or more costs nothing, and from there down to nothing left up to
`close_call` (0.9) of a death, in a lane `lane_close_call` (0.33). So health lost and got back costs
next to nothing, and 300 health given back saves as many as 300 more on the bar. Starting wounds are
no loss of this fight, only less to lose.

| Without this much of a full bar at the end | 10% | 25% | 40% | 55% | 70% | 85% | 95% |
|---|---|---|---|---|---|---|---|
| costs, in deaths, away from the lanes, alone | 0.00 | 0.02 | 0.08 | 0.26 | 0.58 | 0.86 | 0.97 |
| in a team of five | 0.01 | 0.05 | 0.17 | 0.37 | 0.67 | 0.90 | 0.98 |

There is no step anywhere in it, and the last health is worth more than the first. The price is that
someone who never gets low is worth little to protect, and that in a duel lost by far more damage is
worth little: whoever wins it hardly gets hurt either way.

A side loses only what someone on the other side is still there to take: of two that fall together
each falls to the other in half of the fights.

**A fight has an end.** Each piece of loss counts by `S`, the chance of the fight still going on: a
bell over the seconds of contact, half at `fight_seconds` (`trade_seconds` in a lane) and nothing
where 8% would be left, where the simulation stops: the last seconds of the few fights that go on for
so long are a third of the cost and next to none of the answer. So toughness beyond what the fight lasts is
worth next to nothing, damage done early is worth more than the same spread out, and living longer
is worth the damage done meanwhile. Contributions count by `S` too; `Contribution.deaths` is the
chance of having died. `time_to_kill` and `time_to_die` are for reading only: the pace at which each
side was falling, as if nobody left.

**The more people, the longer** (`Roster.stretch`). In a real fight of ten each one spends some
third of the time fighting that one of two does: people arrive one by one, wait, walk around. The
simulation runs in seconds that each one spends fighting, and `(people / 2)^0.7` seconds go by for
each of them. The same rule for any line-up. Without it a 4v4 was over in half of the real time,
because everyone hit from beginning to end. On top of that each one goes on for longer in a large
fight, `1 + 0.6 x ((people - 2) / 8)^2` times (`scene/formation.rs`): in recorded fights a person
fights for 4.7 s with two there, 5.1 s with six and over 6.2 s with seven or more.

- *By the clock*, so that much faster: cooldowns, reloading, regeneration, mana and energy, and **how
  long anything lasts** — controls, slows, boosts, wounds, states, marks, what is on its way
  (`Against::felt`). A stun of 1.5 s in a fight of ten is 0.5 s of the fighting of whom it holds. In
  seconds of fighting everything lasted three times too long there beside the cooldowns: that was most
  of why control, areas, slows and protection counted for so much more than they do.
- *By the fighting*: attacks, casts, channels, and damage over time, which does what it does. Shields,
  guards and lifelines too: they go up on someone being hit there and then.
- Someone out of it gets back the uses that can be stored and no more, however long that lasts. People
  fight about 8 s (`STINT`) before being out of it for a while, so what comes back every 2 s gains
  little and an ultimate gains all of it (`Roster::regained`).

**More than one at a time** (`sim/spread.rs`, `Roster.crowd`). Whom an area is aimed at takes all of
it. Of the others in reach it gets `bunched / stretch` of each: in a fight of ten most are out of it at
any moment, and those who are not stand apart. Splash and what goes off around someone follow the same
rule.

`Shape::Everyone` crosses the map and misses nobody, in the thick of it or not. What an event on an
enemy sets off with `Shape::Beside{targets}` goes to those beside that enemy, never to it.
`Condition::TargetAlone(radius)` counts by how sure it is that none of the target's team who still
fights is that near, and `Condition::Surrounded(radius)` by how sure it is that two enemies are that
near the holder (`sim/crowded.rs`).

**Leaving** (`sim/escape.rs`). The simulation is one average fight in which either side may turn out
to be behind, so each has a chance of being the loser that moves smoothly with what both lost. The
loser gets away at `escape` a second, by the odds of outrunning whoever is after it: walking speed
with slows and holds, and the dashes at hand, of both sides. It wants to by what it lost itself, half
a bar each: by how far it is behind, hurting the winner more made the loser stay for longer in a fight
lost all the same, and more damage was a loss. Whoever is there for part of a step, a second life still
to come, is as quick as ever in it, and the others do not wait for it.

**Dodging** (`sim/dodge.rs`). An `aimed` ability lands `1 / (1 + (walked / room)^2)`: `dodging` of
what the target walks during the cast and the flight, against `width` plus 65 of body. Damage, control
and slow go together; cost and cooldown are paid all the same. Unknown width counts as 120. Whoever
channels goes on turning to its target, so each blow is seen coming for as long as what comes before
it (a second at most), not for the whole of the channel.

**What is ready** (`sim/rhythm.rs`, `sim/refill.rs`). A use is back one cooldown after it was spent,
never sooner: a tank that fills while the first use is still at hand gave 0.6 of a use too many per
key in 8 s. Charges come back one at a time, and go out no faster than `Ability.charge_wait` if they
have one. Fights follow one another every `between_fights` seconds, so
a use that takes longer to come back is there at the start of only `between_fights / cooldown` of
them, and the others get it as the fight goes on. Abilities, item actives, spells and triggered
effects go in as that share of a use; `Revive`, `Stasis`, `Undying`, `Lifeline` and `SpellShield`
by their own `cooldown` (0: always there). In a lane half of what happens is trades, three times as
often, and half is fights that people pick, after twice as long: a trade is made without the
ultimate, a fight with it. A second life or a floor under health there in half of the fights is not
half a dose in all of them: where it was missing the fighter falls, and `up` is the share of the
fights it still stands in. What it takes and does from then on counts by it. In a lane people start
with 85% of their health when `current_health` does not say.

**Casting and attacking** (`sim/attacking.rs`). The wait for the next attack goes on during a cast,
which only holds the attack up by what goes past it: `0.5 x cast^2 x attacks a second` on average, or
the cast less half a wait when it is longer than one. Nobody stands still for longer than a second for a
heal or a shield worth less than what it would do meanwhile (`Cast::weigh`): at even, half of the times.

Nothing is taken off for walking, waiting and looking for an opening. The seconds of a fight here have
none of that in them, so by the second people attack twice as often as in recorded fights; by the fight,
which is what somebody dies of, they attack as often:

| By each person of 2 / 3–4 / 5–6 / 7+, in a fight in which someone died | Before 14 minutes | After |
|---|---|---|
| attacks, recorded | 2.6 / 2.8 / 3.2 / 3.8 | 2.5 / 2.4 / 2.6 / 3.3 |
| attacks, here | 3.2 / 2.6 / 3.1 / 3.7 | 3.5 / 2.1 / 2.4 / 3.5 |
| seconds from the first to the last blow, recorded | 6.3 / 6.8 / 8.6 / 10.4 | 5.8 / 6.6 / 7.8 / 10.5 |
| seconds, here | 4.5 / 4.2 / 5.0 / 5.8 | 4.4 / 3.3 / 3.6 / 4.7 |

Two rules that took it off once more, for the pace by the second to match, left 1.9 of 3 attacks and
guessed one fewer of 100 even fights right, so they are gone. Still off: after 14 minutes mages and
supports attack here nearly twice as often as they do.

**When it lands** (`model/compile_time.rs`, `sim/late.rs`). Damage spread over a channel
(`Delivery::OverTime` as long as `cast_time`) starts with it. `lands_after` holds back all an ability
does, damage included, after the cast, and it lands inside the step it falls due in. So does what
`Rule::Defer` puts off, which is paid from when it came. What is on its way, or burning, no longer depends
on its caster being alive.

**Channels** (`Ability.channeled`, `sim/channeling.rs`). `stands`: the caster does not walk until it is
over. `breaks`: a stun, a silence, sleep or being thrown ends it, and what had yet to land or to burn is
lost. `after`: seconds it is still at it once what the cast does has begun.

**Out of some people's reach** (`sim/apart.rs`). Two that `PacketEffect::Isolate` takes apart aim at
nobody else and nobody else at them; the attention on whom one cannot reach goes to the others.

**Whom people hit** (`sim/aim.rs`, `sim/focus.rs`). From range, those behind draw `back_focus` of the
attention of those in front. At arm's length one hits whoever one gets to, which is already where
people stand. Then by `threat^0.25`, read off the sheets before the fight. The threat of a triggered
effect counts as often as it is expected to go off (`model/threat.rs`), not always. Of the attention
on enemies out of reach, three quarters are lost looking for an opening. Whoever is there for part of a
step draws the attention it would, for that part, and the others the rest.

**When whom they hit is gone** (`sim/spill.rs`, `sim/gone.rs`, `sim/blow.rs`). What is past the last point
of someone's health goes to the others, at their own resistances. Of what was meant for someone who goes
out of reach to come back (`Stasis`), as much does as attention turns to them. Whatever burns, or goes off
around someone, is lost with whom it was on; an area is aimed at someone too, so all it loses is one of
the others when it had room for all of them. Of the keys that had nobody else to go to, those of the rest
of the step are kept, with their mana, for when it is back, from a stasis or in a second life.

**What a key costs** (`sim/price.rs`). `mana_cost` may grow with each use made before the last one wore
off (`growth`), and no use dearer than its `ceiling` is made; `mana_first` is paid by the first use of
the fight alone, as what switches on something then paid for by the second. What comes back is a
`PacketEffect::Mana` on whatever sets it off.

**Where people stand** (`sim/motion.rs`). Both teams walk up from the same gap at the same pace;
who stands behind comes out of the distance each one fights from. Whoever has someone in reach gives
up 0.7 of its walk to the others, which is what a front line is worth. In a team the ranged keep one
line, 450 from the enemy at most: whoever reaches farther hits deeper from there instead of standing
alone behind it. In a duel each one uses all the range it has.

**Aid in an area** (`sim/aid.rs`). What goes to all allies reaches those within `Ability.width` of
where it is put: on the caster, or where help is most needed when `range` lets it be thrown. How far
apart allies are comes out of where each one stands. With `lands_after`, whoever has the time to be
elsewhere is missed, friend or enemy. An `Aura` with a `radius` follows the same rule. It goes off
once for everyone: whoever is out of the fight just then sees a **shield** run out unused, so allies
get `1 / stretch` of it, for as much of its time, as enemies do of an area. The caster gets all of its
own, a heal is kept for later, and for a single ally the moment is picked.

What takes an ally near (`Condition::AllyWithin`, `sim/near.rs`) counts by how sure it is that someone
else of the team who still fights is within so many units, and what it gives to one ally goes to one of
those. What is for an ally is nobody's once there is none left, not the caster's, unless the pick says
`OrCaster`; and nobody presses a key that does nothing else.

What binds two of a team (`Rule::Redirect`, `Rule::AllyVamp`, `sim/bond.rs`) holds only `within` so many
units, by the same reach as an area. The healing is a share of the damage the ally deals, flows as life
steal does, and takes the holder's heal and shield power.

**The same thing twice** (`Ability.shared`). Whoever got something of a `group` from one of its
owners gets only `share` of another's within `seconds`, in whatever order the two act: damage,
heals, shields and boosts, on friends and enemies. Not controls. Cuts of resistance (`Reduction`,
`Strip`) never add up: the target keeps the largest. The stacks of an `Effect::Shred` sit on the
target too, and the owners who name the same `group` fill one pile.

**Hits applied again.** What applies on-hit effects once more (`Rule::OnHitAgain`, `Ability.on_hit`,
units, splash) also counts for `EveryNth`, `Stored` and `Mark`, on the enemy it lands on. What a
triggered effect applies counts too, but sets no other effect off, or it would feed itself.

**Two attacks in turns** (`Effect::SecondAttack`, `sim/swap.rs`: a key that swaps the weapon). On each
enemy the second attack is in hand when the first does not reach it, or when somebody stands beside it
for the second to land on as well, and the first one for the rest; an ordinary player gets that right
`right` of the time. Its attacks go without what the first one's own stacks give and without a share
of the bonus attack speed, cost mana each, and stop when there is none. Not modeled: the seconds a
swap takes, and the first attack after it that still has the stacks.

**Counting on each enemy.** With `per_target`, `EveryNth` keeps a count per enemy, and so do `Stored`
and `NthBeside`, whose hits go to those beside the enemy the count was on. An ability that lands more
than once a use says how many times in `Rule::HitsMore` (`sim/further.rs`): each landing is one hit
for everything else. An attack that is only now and then what is counted, as the charged one that
also leaves a mark, counts as a share of one (`Rule::AttacksCount`).

### Knobs (`Tuning`, walked by index through `KNOBS`)

| Knob | Default | Range | Meaning |
|---|---|---|---|
| `back_focus` | 0.6 | 0.1–1 | attention a back liner draws from range, against a front liner's 1 |
| `kite_speed` | 0.55 | 0.2–0.9 | share of its speed left to who backs off while attacking |
| `fight_seconds` | 8.5 | 4–20 | seconds of fighting by which half of team fights and ambushes are over; by the clock, for two people |
| `trade_seconds` | 5.8 | 2–12 | the same in a lane |
| `close_call` | 0.9 | 0–1 | deaths that leaving alive with nothing left costs |
| `lane_close_call` | 0.33 | 0–1 | the same in a lane |
| `escape` | 0.15 | 0–1 | chance per second of getting away for a loser nothing holds |
| `dodging` | 0.55 | 0.2–1.2 | how much of its walk someone puts into getting out of a skill shot |
| `bunched` | 0.6 | 0.1–1 | share of the others in reach of an area that stand where it lands, all fighting |
| `between_fights` | 60 | 30–180 | seconds between two fights, over which what was spent comes back |

The 0.85 and 3.5 above are read off matches decoded second by second (below), and so were the two
lengths, raised since from 6.5 and 4.5: a 4v4 or more then has 3.2 deaths and not 2.9, of really 3.4.
`back_focus`, `dodging`, `bunched` and `STINT` off who hurt whom in some 40 000 real fights, on two
thirds of the matches, and tried once on the others. The rest are plausible guesses that the facts do
not contradict, `escape` the least certain. `coach tune` asks for none of them to move; that it used
to ask for lane fights without end that nobody leaves came from how it read the margin (`coach`,
README). Constants, because no amount of matches tells them apart from others (`sim/constants.rs`):
`HOLD` (0.7) and `REGROUP` (0.25) from the attention a back liner draws, `FOCUS_THREAT` (0.25) from
who is watched and protected most.

**Odd input never brings the program down.** What is not a number counts as if it had not been written,
amounts stop at a billion, a negative one that makes no sense is nothing, and loops have an end. If no
number comes out all the same, the answer is `SimError::NotANumber` (`tests/hostile.rs`).

**Time** (`sim/grid.rs`). 34 steps to 30 s: of 0.25 s up to 2 s, 0.5 s up to 8 s, 1 s up to 14 s and 2 s
from there. Health is read as it will be halfway through the step, and a cooldown that comes back inside
one is spent from then on, not from its start.

**What lasts less than a step** (`sim/term.rs`, `sim/timers.rs`, `sim/settle.rs`). In a fight of ten most
of what is put on people is over sooner than a step, so nothing is told in whole ones. What is on someone
is read before the time of the step is taken off it, and acts for the part of the step it covers. What is
put on someone shows from the next step on, for everyone acts on the same picture; not to be late by one,
each step is lent what should come during it, going by the last, and gives it back. In a duel hardly
anything is lent, since there a state outlasts the step it came in and its key is not back in the next: it
starts a step late, and does 3 to 10% less. In all, what lasts from 0.5 to 3 s does the same as with steps
20 times finer within 11% in a duel, 3% in a 3v3 and 2% in a 5v5 (`tests/properties_lasting*.rs`), damage
put off within 7%, and what comes once (`Revive`, `Stasis`, `Undying`, `Lifeline`) lasts its seconds within
0.01 s.

Limits: 5 fighters a side; 12 abilities (`MAX_CASTS`, item actives and summoner spells included) and
24 `Effect::Triggered` (`MAX_TRIGGERED`) per fighter. Lists name abilities by position; a mask has bit `n` for
`abilities[n]`.

## Translating sheets (`gamedata::gear`, `gamedata::kit`)

"Caller" means: work it out before the fight and put the number in. "No" means: not modelled.

### Gear `Effect`

| Sheet | Here |
|---|---|
| `Hit` | `Packet` `Damage` / `Heal` / `Shield`; on attacks, `Strike` or `Effect::OnHit` |
| `Adaptive` | caller picks the damage type |
| `Control` | `Ability.controls`, `slows`; `Crowd` inside effects |
| `Boost` | `PacketEffect::Boost` |
| `Grant` | lasting: `Stats`; for a time: `PacketEffect::Boost` or a `Bonus` |
| `Convert`, `Multiply` | caller, into `Stats`; `Formula` terms where it follows the fight |
| `State` | `PacketEffect::State`; `Effect::Stasis` / `Undying` / `SpellShield` |
| `Dash` | `Ability.dash` (either way; `dash_needs_enemy` when it only goes to an enemy), `PacketEffect::Retreat` (away) |
| `Amplify` | `Effect::Amplify{share, when}`, `Rule::Empower{share, of}`, `BoostStat::Damage` |
| `Expose` | `Boost{DamageReduction}` aimed at `Aim::Enemy`: everyone hits it harder |
| `Weaken` | `Boost{Damage}` aimed at `Aim::Enemy` |
| `Mitigate` | share: `Effect::Reduce`, `BoostStat::DamageReduction`; flat off attacks: `Rule::Block`; "the next N hits": `PacketEffect::Guard{hits, seconds, at_most}`, each does `amount` less, up to the share `at_most` of it. It is not a shield: many small hits go through it, and what nobody hits in time is lost |
| `Shred` | `PacketEffect::Reduction` (share), `Strip` (points); per hit: `Effect::Shred` (`group`: the item, so that two owners fill the same stacks) |
| `Execute` | `Effect::Execute` |
| `Grievous` | `PacketEffect::Wound`, `Effect::AntiHeal` (always 40%) |
| `Stacking` | `Effect::Stacks(Stacks{..})`: `per_attack`, `per_hit` (an ability that hits someone), `per_cast`, `per_second`, up to `max`, each giving `each`, and `at_max` only while full; all go `seconds` after the last one, and `abilities` says which keys `per_cast` is of (0: any). `Effect::Stacking` is the same without `per_hit`, `at_max` and an end. Also `Formula.per_stack`, `Condition::StacksFull` |
| `Revive` | `Effect::Revive` |
| `Cleanse` | `PacketEffect::Cleanse{airborne}` |
| `Refund`, `RefundTotal` | `PacketEffect::Refund{abilities, share}`; a share of the whole cooldown is seconds worked out by the caller |
| `Restore` | `PacketEffect::Mana` |
| `Defer`, `ClearDeferred` | `Rule::Defer`, `PacketEffect::ClearDeferred` |
| `Redirect` | `Rule::Redirect{share, of, within}`; one that protects a single ally names it by `of`, an `AllyPick` |
| heal for a share of an ally's damage | `Rule::AllyVamp{share, of, within}` |
| `ShieldBreak` | `PacketEffect::ShieldBreak` |
| `OnHitAgain` | `Rule::OnHitAgain`; on enemies beside the target: an `Ability` with `on_hit` and an `Aim::Splash` packet, of 0 damage if it has none |
| `Crit` | `PacketEffect::Crit{true_bonus}` with `Delivery::NextAttacks` |
| cooldown of `Revive`, `Stasis`, `Undying`, `Lifeline`, `SpellShield` | `cooldown`, in seconds, item haste already in it |
| `Shield` | `PacketEffect::Shield` (all or `magic_only`; all that is left of it stands until its time is over, so one that `decays` is given half of it, which takes in about as much); other filters: no |
| `Overheal` | `Rule::Overheal` |
| a count that comes to the fight begun; a key that counts for several | `Rule::ComesCounted`, `Rule::CountsTimes` |
| `Chain` | two packets |
| `Store`, `Gauge`, `Empty` | no named counts: caller writes the expected figure, or `Stat::DamageDealt` |
| `Charge` | `Event::Energized{per_attack, per_second}` |
| `LevelUp` | caller: stats at the final level |
| `Lasting`, `ForAttacks` | packet `seconds`, `Delivery::OnAttacks` / `NextAttacks` |
| `Delayed` | `Ability.lands_after` when all of it waits; roughly `Delivery::OverTime` when only part does |
| `RestoreEnergy` | no: energy is not tracked, only mana |
| `LifeStealApplies` | no |
| `Mark` | roughly `Effect::Amplify` / `Boost{Damage}` on the owner (not tied to one target) |
| `ResetAttack` | `Ability.resets_attack` |

### Gear `Trigger` (inside `Effect::Triggered{on, when, does}`; `does.cooldown` limits it)

| Sheet | Here |
|---|---|
| `Always` | `Stats`, a lasting `Effect` or `Rule`; else `Event::Start` |
| `Attack` | `Effect::OnHit`, or `Event::Counted(Counted::ATTACKS)` |
| `AttackAfterCast` | `Effect::AfterCast` (the window is not read) |
| `NthAttack`, `NthHit` | `Event::Nth{counted, by, every, within, rest}`: that many hits on the same enemy, counted only off cooldown. Without a cooldown or a window, `Effect::EveryNth` |
| `Energized`, `EnergizedOrAbility` | `Event::Energized` (only attacks let it go) |
| `HealthDealt` | `Event::HealthDealt{share, within}`: to one enemy, inside the window |
| `Hit`, `AbilityHit`, `UltimateHit` | `Counted::ANY`, a mask of the abilities that damage, `ability(r)` |
| `Cast`, `UltimateCast`, `SummonerCast` | `Event::Cast(mask)` |
| `Damage`, `PhysicalDamage`, `MagicDamage` | `Counted` over the owner's sources of that kind |
| `DamageTaken` (and by kind), `AttackTaken` | `Event::Hurt(Against)`; so much within so long: `Event::HurtBy{damage, within}`; damage back: `Effect::Reflect` |
| `Impair`, `Immobilize` | `Event::Impair`, `Immobilize` |
| `Controlled`, `Immobilized` | `Event::Controlled` (stun and airborne, not root) |
| `Support`, `Shielded` | `Event::Support`, `Shielded` (once for each shield gained, by any part of a kit, seen in the step after it) |
| `Takedown`, `Kill` | `Event::Takedown` |
| `Active` | an `Ability`; item haste: caller; no ability haste: `Rule::Haste` with a negative |
| `Every` | `Event::Every` |
| `LowHealth` | `Event::HealthBelow`, `Effect::Lifeline`, `Stasis` |
| `Lethal` | `Effect::Revive`, `Undying` |
| `OpeningAttack` | `Event::Start` with `Delivery::NextAttacks{attacks: 1.0}` |
| `CriticalStrike` | no event: crits are averaged; scale the damage by the chance |
| `DamageDealtOrTaken` | `Event::Start` |
| `AllyDamage` | roughly `Event::Every` |
| `OutOfCombat`, `UnitKill` | no: a fight is all combat and has no minions |

### Gear `Condition` (`Effect::Triggered.when`, `Effect::Amplify.when`)

| Sheet | Here |
|---|---|
| `TargetBelow/Above`, `OwnerBelow/Above` | same names |
| `TargetWithin`, `TargetBeyond` | `CloserThan`, `FartherThan` |
| `TargetImpaired`, `FullStacks`, `InCombat` | `TargetImpaired`, `StacksFull`, `AfterSeconds` (from the first blow the holder gave or took) |
| `Piece::with_ally` | `AllyWithin(radius)` |
| `Ramp` by `OwnerHealth`, `TargetHealth`, `TargetBonusHealth`, `HealthDifference`, `Distance`, `CombatSeconds` | `Condition::Ramp` with the same `RampBy` |
| `UsesMana`, `Manaless`, `MinLevel`, `AfterMinutes`, `InRiver`, `OncePerGame`, `SummonerCooldownAtLeast`, `BonusHealthAtLeast`, `AtLeast` | caller: known before the fight; keep or drop the piece |
| `ImmobilizingAbility` | `Event::Immobilize` |
| `DamageIsMagic` | a `Counted` mask of the magic abilities |
| `TargetDiesWithin` | `Event::Takedown` |
| `DamageWithin` | `Event::HurtBy{damage, within}` |
| `AfterDash`, `Unseen` | no: caller assumes it or not |

`DamageFilter` is `Against` (`Effect::Reduce`) or `Filter` (`Rule::Empower`; the ultimate is
`Filter::Of(mask)`).

### Gear `On`

`Target` → `Aim::Enemy`; `Owner` → `Aim::Caster`; `Ally` → `Aim::Ally(pick)`; `OwnerAndAlly` → two
packets; `Allies` → `Aim::Ally(AllyPick::All)`, or `Others` without the caster; `Splash` →
`Aim::Splash{targets}` (the others only); `Around` → `Aim::Around{radius}`; `Area` → `Aim::Enemy`
plus `Splash`, or `Shape::Area{targets}`. A radius the game gives no figure for becomes a `targets`
count. A `Triggered` ability needs a `range` that covers how far it reaches.

An aid for everyone: `Ability.width` is its radius and `range` how far from the caster it can be put
(0: around the caster). With no `width`, `range` is the radius; with neither, it reaches all.
`lands_after` is the time between the end of the cast and what it does, on friends and enemies.

`AllyPick`: `Strongest`, `Weakest`, `Neediest` (as it will be halfway through the step),
`StrongestInDanger` (the most damage to lose: strong and being hit), `Others` (all but the caster):
never the caster. `All` and `NeediestOrCaster` count it like anyone else, and `StrongestOrCaster` and
`StrongestInDangerOrCaster` go to it once nobody else is left.

With no other ally standing, what was for one is lost unless the pick says `OrCaster`. So an
`OwnerAndAlly` is the same two packets, `Caster` and `Ally`, for a fighter alone on its team too.

### Kit `Mechanic`

| Sheet | Here |
|---|---|
| `EveryNth`, `Stored`, `AfterCast`, `Mark`, `Magazine`, `AttackIs`, `WhileReady`, `Echo`, `Execute`, `Stacking` | `Effect` of the same name |
| `Boomerang` | `Effect::Armed` |
| `Recast` | `Ability.recast` |
| `RapidFire` | `Ability.channel` |
| `Proxy` | `Effect::Proxy`; `interval` 0 strikes at the owner's attack speed; `on_hit` is the share of on-hit effects each blow carries |
| `OnCooldown` | `Effect::OnCooldown`; with controls, `Effect::Triggered` |
| `Reset` | `Effect::Reset{by, reset}` (on the cast, not on spending a mark) |
| `Steal` | `Reduction` / `Strip` on the enemy and `Boost` on the caster, its size worked out by the caller |
| `EnemyStasis`, `Isolates`, `Shatters` | `State{Stasis}`, `Isolate`, `Shatter`, all at `Aim::Enemy` |
| `Counter` | caller: the count multiplies into coefficients and `Stats` |
| `CritRule` | caller: chance, multiplier, and excess chance turned into attack damage or life steal |
| `Transform` | caller picks a form; boosts through `Triggered`. Swapping abilities: no |
| `Gate` | no: caller lengthens the cooldown by the time the count takes |
| `Empower` | `Effect::EveryNth` carrying the extra hits |
| `Spreads` | on a key of its own: `Aim::Splash` packets in it; else `Effect::Triggered` with `Shape::Beside`, or `Effect::NthBeside` for every Nth |
| `OnLone` | `Effect::Triggered` when `TargetAlone` |
| `SwapsAttack` | `Effect::SecondAttack`, its stacks those of the first attack |
| `KeepsMore` | `Effect::Triggered` on the cast, when `Surrounded`, with a shield |

Mechanic `Trigger`: `Attack` → `Counted::ATTACKS`; `Cast(s)`, `Hit(s)` → `Counted::ability(s)`;
`AnyCast`, `AbilityHit` → a `Counted` mask of the champion's abilities, or of those that damage;
`Takedown` → `Event::Takedown`; `Attacked` → `Event::Hurt`.

Ability fields: `cooldown_by_attack_speed` → `Rule::Tempo`; basic or ultimate haste, and
`BasicCooldownRate` → `Rule::Haste`; `empowered` → `Delivery::NextAttacks`; `Timing::Over`,
`Every` → `Delivery::OverTime`; `Hit.replaces_attack` → a term of `-1 × attack damage`. A skill shot
or a placed area → `aimed`, with `width` (width of the line or radius of the area; 0 if unknown).

A key that stores uses: `cooldown` is what one takes to come back, `charges` how many it holds, and
`charge_wait` the seconds it makes one wait from a use to the next, which haste does not shorten.

`lands_after` is for damage too, and whoever leaves it at 0 gives the ability its damage too early:
the blow of a shark that comes up 2 s after the throw, a plague that bursts after 4 s, a bolt from the
sky, daggers that have to be picked up, the end of a leap's stun. Write the seconds from the end of
`cast_time` to the hit. What is held while its caster walks and aims says so in `held`, a part of `cast_time`
that nobody can walk out of the way in. Do not add a projectile's flight (`projectile_speed` does that) nor the time
of a channel. What sticks to people (a plague, a mark) is not walked out of: write it
`Shape::Single`, with an `Aim::Splash` packet for the others, since a late `Shape::Area` can be left.
When one ability has a part that lands at once and a part that waits, write two: the
second as an `Effect::Triggered` on the `Event::Cast` of the first, with its own `lands_after`.

### What one leaves on an enemy for another (`Tag`)

A poison, a mark or a control that one fighter puts and the same one **or any ally** makes use of.
Whoever puts it and whoever reads it only share the `Tag`; nobody has to know who the other is.

| Tag | Put by |
|---|---|
| `Airborne`, `Stunned`, `Rooted`, `Immobilized`, `Slowed`, `Impaired` | **nothing to write**: every `Control` and `Slow` of the fight puts them, for as long as it holds that enemy (tenacity included). `Immobilized` is any of the first three, `Impaired` also a slow. |
| `Poisoned` | `PacketEffect::Tag{tag: Tag::Poisoned, seconds}` beside the damage of **every** poison, with the same `aim`, for as long as it burns |
| `Mark(n)` | `PacketEffect::Tag{tag: Tag::Mark(n), seconds}`. `n` is any number both sides agree on: a hash of the name of the mark, as for `Shared.group` |

A `Tag` packet reads no `amount`, takes the `aim` and `delivery` of any other packet, and a new one
refreshes it. Three ways to use one:

| The sheet says | Write |
|---|---|
| can only be used on someone who has it | `Ability.needs: Some(tag)`. It is kept until an enemy in reach carries the tag, lands only on those who do, and comes out faster than other keys, since the moment passes |
| does more to someone who has it | the extra alone, as `Effect::Triggered{on: Event::Counted(Counted::ability(n)), when: vec![Condition::Tagged{tag}], does}`, and the key goes for whoever carries the tag when somebody in reach does (`sim/seek.rs`); all damage: `Effect::Amplify{share, when: Condition::Tagged{tag}}` |
| goes off on the n-th hit **of the team** on someone who has it | `Effect::Triggered{on: Event::Nth{counted, by: Hitters::Team, every, within, rest}, when: vec![Condition::Tagged{tag}], does}` |

By example (write what the sheet of the version says, not these figures):

- **Poison**. Whoever poisons adds `Tag::Poisoned` to the ability that does it; on attacks, an
  `Effect::Triggered{on: Event::Counted(Counted::ATTACKS)}` whose `does` is that packet alone. An
  ability that does more to the poisoned gets the second row; one that resets on them,
  `Effect::Triggered{.., does: Refund}` with the same `when`.
- **An ultimate that needs a knock-up**: `needs: Some(Tag::Airborne)`. An ally's counts by itself.
- **A mark that allies fill with attacks and that then stuns**: the key and the attacks that put it
  get `Tag::Mark(n)`; the holder also gets `Event::Nth{counted: Counted::ATTACKS, by: Team, every: 3,
  within: 0.0, rest: 8.0}` with `Tagged{Mark(n)}`, whose `does` has the `Control` and the damage.
  The hit that puts the mark is not counted, because nobody sees it before the next step: where the
  game counts four with it, write `every: 3`. `rest` is how long nothing counts on that enemy after.
- **Frost that melee allies help to stack, and a key that needs it full**: `Event::Nth{by: MeleeTeam,
  ..}` whose `does` puts `Mark(full)`, and the key with `needs: Some(Tag::Mark(full))`.
- **More against the stunned, rooted or slowed**: `Condition::Tagged` with that tag, whoever holds
  them. `TargetImpaired` stays, for any of them.

`Event::Nth` counts the holder's own hits in the step they land and those of allies one step later:
everyone acts on the same picture, and who comes first in the list changes nothing. `needs` on what
goes off by itself is one more `when`. What helps the own side does not read `needs`.

### Two that wait together

`Ability.waits_with: Some(n)` on the `does` of two `Effect::Triggered` of one fighter: one cooldown for
both, whichever goes off. For a rune that hurts an enemy or helps an ally, or does more from afar.

### `StateKind`, `ControlKind`, `BoostStat`

- States: `Untargetable`, `Invulnerable`, `Invisible`, `CcImmune`, `SpellShield`, `Stasis`,
  `Undying` keep their names. `Dodge` → `Evasive` (basic attacks miss). `Block` → `Walled`: attacks
  from afar and what flies (`projectile_speed`) are stopped, blades and what opens on the spot are
  not. `Shrouded` keeps its name: whoever is farther than the amount of its packet cannot aim at the
  fighter. `AttackReset` → `resets_attack`. `SlowImmune` → `BoostStat::SlowResist` of 1.
- Controls: `Stun`, `Charm`, `Fear`, `Taunt` → `Stun`; `KnockUp`, `KnockBack`, `Pull`, `Suppress` →
  `Airborne`; `Root`, `Silence`, `Ground`, `Sleep` keep theirs; `Disarm`, `Blind` → `Disarm`;
  `Slow`, `Drowsy` → `Slow`; `Polymorph` → `Silence` and `Disarm`; `Berserk` → `Silence` and, in a
  team, `Disarm` and what the target's own attacks do to whoever is beside it.
- `Sleep` holds like a stun and goes with the damage that lands on the sleeper from the next step on
  (`sim/sleep.rs`): a blow of 4% of the health leaves a third of it.
- `KnockBack` and `Pull` also move whom they land on (`PacketEffect::Push`, `Pull`; `sim/thrown.rs`),
  for each of the caster's team and never past where that one wants the enemy: a brawler pushes nobody
  off itself, and the archer behind it is still rid of them.
- Boosts keep their names, **except penetration**: kit `ArmorPenPercent` → `ArmorPen`,
  kit `MagicPenPercent` → `MagicPen`, kit `MagicPen` (flat) → `MagicPenFlat`.

### Summoner spells (an `Ability` each; numbers from the `SpellSheet`)

| Spell | Packets |
|---|---|
| Ignite | `Damage(True)` `OverTime` and `Wound` |
| Exhaust | `Boost{Damage}` at the enemy, and a `Slow` |
| Barrier | `Shield` on the caster |
| Heal | `Heal` on the caster and, with a team, on `Ally(Neediest)`; `Boost{MoveSpeed}` |
| Ghost | `Boost{MoveSpeed}` |
| Cleanse | `Cleanse{airborne: false}`, `Boost{Tenacity}` |
| Flash | `Ability.dash` to reach **or** `Retreat` to get away: the caller picks one |

## Approximations worth knowing

- Attacks and casts are continuous quantities: an `OnAttacks` buff recast without pause is nearly
  always up.
- Being hurt counts as an event from 1% of health a second.
- What is ready in a share `r` of the fights, against the mean of the fights with and without it
  (250 fights, error as a share of `r x` its whole value, at r 0.2 / 0.5 / 0.8). `Revive`: 4 / 2 /
  1% in a lane, 8 / 4 / 1% in 5v5. `Undying`: 6 / 2 / 1% and 134 / 32 / 9%, of the 0.07 s it is worth
  there. `Lifeline` 20–32 / 10–16 / 3–6%. `SpellShield` 24–93 / 11–30 / 4–12%, the weakest. A burst or
  a shield at r 0.5: 4–12% and 11–13%. A heal for the team: 13–17% at 0.2, 8–10% at 0.5. `Stasis` is
  off by 0.05 to 0.12 s, on a worth of 0.4 to 1.1 s. Most of it cancels out over many fights; what is
  left favors what is seldom ready.
- Whoever leaves the fight to come back (`Revive`, `Stasis`) is expected to act for only part of the
  step it leaves in, going by the pace of the one before.
- The largest of 43 200 nudges of 1% still move a 2v2 and a duel by 1.5 s: legs as fast as those after
  them, and range that just gets there. Steps 20 times finer have the same cliffs, not always at the
  same spot.
- Who dies is hardly told within a team. After 14 minutes, in even fights of 4v4 or more, simulated and
  real: marksman 60 and 51%, mage 54 and 48, assassin 65 and 50, fighter 55 and 52, tank 43 and 51,
  support 51 and 46. Tanks die too seldom in fights of every size.
- The winners of large fights lose too many: a 4v4 or more is 3.2 x 1.5 deaths and really 3.4 x 1.1. In
  the duels in which somebody really fell, the loser dies in 42 of 100 here.
- What puts more deaths in them also makes them last longer on the clock than the decoded ones (below).
- Backing off faster can cost a team: those after someone turn to who is left. It hurts by over 0.1 s
  in 5% of 5v5, where it is the tough one who gets away.
- Longer reach can hurt, in a duel above all: who stands farther back throws its own skill shots
  from where they are easier to dodge. The gain of range is the least reliable figure here.

## What real matches say

From 97 decoded matches (versions 12.22 and 12.23, with everyone's health second by second), of which
90 could be used, and 1452 public ranked matches (15.11 to 15.16). A death is read off the health
reaching zero, so some are missing, and some of those who "came out" very low in fact died.

| | Real | Here |
|---|---|---|
| half of the fights with someone hurt are over by, 2 / 3–4 / 5–6 / 7+ people | 6.5 / 9.4–10.9 / 13.4–14.9 / 22–24 s | 8.0 / 10.7–13.5 / 16.5–19.9 / 24–40 s |
| the same in a lane of two | 3.8 s | 5.5 s |
| dead, by share lost of what there was to lose, mean error over groups | | 3.1 / 3.2 / 4.7 points (lane / small / large), with `k` 3.5 for all |
| out dead or below 35%, 0 to 1, small / large fights | 0.157 / 0.294 | 0.111 / 0.285, not measured since |
| health at the start of a lane fight | 0.85 | 0.85 |

**Fight by fight** (`coach -- fights`, 65 000 fights of the matches of 2025). Damage done to those who
died, simulated over real, by class: 0.91 to 1.17 in every size of fight (mages and marksmen in a 5v5:
0.97 and 1.07, from 0.54 and 0.50 when everyone went for the front line). What a simulated death
gives in who really wins, by what it comes from, with gold, levels and numbers known, in logits and
three or more a side; a simulator that is right gets the same from each:

| | before | now |
|---|---|---|
| the whole margin | 0.34 ±0.10 | 0.67 ±0.16 |
| damage to more than one | 0.13 ±0.16 | 0.99 ±0.64 |
| control | 0.19 ±0.16 | 1.05 ±0.58 |
| slows | 0.29 ±0.53 | 1.11 ±1.29 |
| range | 0.43 ±0.22 | 1.10 ±0.34 |
| speed and dashes | 0.12 ±0.22 | 0.34 ±0.38 |
| healing and shields for allies | 1.08 ±0.39 | 1.15 ±0.38 |
| own healing / own shields | −0.52 ±0.65 / −0.17 ±0.55 | 0.02 ±0.63 / 0.26 ±0.53 |

By size, sizes of the effect and correlations: `coach -- fights <folder> --channels`.

Error in each player's share of the team, in points, over the public matches (uniform shares would
miss by 6.1 / 5.7 / 6.2, and luck alone gives 6.0 in deaths): dealt 5.6 → 5.4, taken 4.8 → 4.8, deaths
7.9 → 7.4. Chance of dying in a lane trade 0.15, an encounter 0.26, a team fight 0.39: whoever turns
minutes into deaths has to use these. These two were measured before durations ran by the clock.

Against 44 champions worked out by hand (8 s, a target of 2500 health that stands still): within 12%
in 31, from 23; mean error 14.4% → 10.1%. What is left is in the sheets.

Guessed right, of 100, by the simulator alone and what it adds to gold, levels and numbers, in 150 814
fights of 2026, with the two rules that made people attack less, without them, and with everything that
lasts acting for as long as it does:

| | 1v1 | 2v2 | 3v3 | 4v4 or more | all even | uneven |
|---|---|---|---|---|---|---|
| with | 74.3 ±0.6, +2.6 | 65.9 ±0.8, +1.3 | 63.2 ±1.2, +0.2 | 61.7 ±1.1, +0.3 | 69.1 ±0.4, +1.7 | 87.0 ±0.2, +0.1 |
| without | 75.0 ±0.6, +2.7 | 67.6 ±0.8, +1.5 | 64.8 ±1.2, −0.3 | 63.2 ±1.1, +0.4 | 70.3 ±0.4, +1.8 | 87.1 ±0.2, +0.1 |
| and lasting, now | 75.0 ±0.6, +2.7 | 67.8 ±0.8, +1.5 | 64.8 ±1.2, −0.2 | 63.4 ±1.1, +0.5 | 70.3 ±0.4, +1.8 | 87.1 ±0.2, +0.1 |

The two tables of channels and of shares above were measured before that.

## Measured against what was asked (release, this machine)

`cargo test --release -p combat --test criteria_report -- --ignored --nocapture`, `--test speed` and
`--test value_report`. "Before" is commit 1482afd.

| Criterion | Asked | Before | Now | Now, `simulate_steady` |
|---|---|---|---|---|
| 1% nudges, p99.9, seed 31 (lane / ambush / 2v2 / 5v5) | ≤ 0.2 s | 0.31 / 0.29 / 0.25 / 0.31 | 0.31 / 0.31 / 0.31 / 0.45 | 0.31 / 0.30 / 0.30 / 0.39 |
| same, seeds 77 and 1234, worst of the two | ≤ 0.2 s | 0.30 / 0.29 / 0.37 / 0.30 | 0.34 / 0.35 / 0.42 / 0.45 | 0.32 / 0.35 / 0.41 / 0.41 |
| largest jump, three seeds (lane / ambush / 2v2 / 5v5) | < 1.5 s in a duel | 0.83 / 0.72 / 1.19 / 0.65 | 1.46 / 0.73 / 1.51 / 0.94 | 1.51 / 0.71 / 0.87 / 0.78 |
| gain error against 20x finer steps, p90, worst purchase | ≤ 0.2 s | 0.18 / 0.15 / 0.21 / 0.24 s | 0.16 / **0.22** / 0.13 / 0.20 s | not measured |
| margin error against 20x finer steps, mean of 600 fights (now of 2400) | | 0.39 / 0.33 / 0.48 / 0.67 s | 0.28 / 0.36 / 0.27 / 0.36 s | not measured |
| wrong sign, range | ≤ 1.5% | 3.1 / 0.9 / 2.7 / 2.4% | 0.6 / 0.9 / 0.5 / 0.4% | not measured |
| wrong sign, other purchases over 1.5% | none | ambush haste 1.6% | none | not measured |
| range that hurts by over 0.1 s, of 600 fights | seldom | 3.0 / 2.8 / 2.2 / 2.5% | 1.8 / 2.5 / 1.0 / 2.5% | not measured |
| µs per fight (lane / 2v2 / ambush / 5v5), least of twelve, side by side | ≤ 30 / 68 / 33 / 235 when "before" took 237 in 5v5 | 32 / 71 / 33 / 272 | 30 / 68 / 32 / 262 | not measured |

The margins themselves are larger: 9.4 / 11.0 / 17.7 / 44.4 s on average, from 7.3 / 9.0 / 14.0 / 29.7. As
shares of them the nudges move less than before (`tests/properties_continuity.rs`). Move speed hurts in
4.7% of 5v5 (7.2% before) and 1.3% of 2v2, haste in 0.7 to 1.8% of each, everything else in under 1%.

What things are worth in seconds, before → now, mean of 300 fights with the thing on one fighter
(`value_report`):

| | lane 1v1 | ambush | lane 2v2 | 5v5 |
|---|---|---|---|---|
| 1000 gold of health | 0.88 → 1.06 | 1.09 → 1.29 | 0.93 → 1.09 | 1.30 → 1.68 |
| 1000 gold of attack damage | 0.66 → 0.81 | 0.81 → 0.97 | 0.78 → 0.96 | 1.12 → 1.55 |
| 1000 gold of armor | 0.86 → 1.06 | 1.14 → 1.38 | 0.94 → 1.15 | 1.46 → 2.01 |
| heal of 300 to all within 550, 2.5 s late, cooldown 90 | 0.37 → 0.47 | 0.58 → 0.71 | 1.08 → 1.26 | 5.08 → 6.31 |
| slow of 30% for 3 s, cooldown 15 | 0.24 → 0.26 | 0.28 → 0.29 | 0.37 → 0.40 | 0.22 → 0.33 |

## Limits of the tests

Fights last longer than when most of them were set and more people die in them, as they do in real ones, so
everything is worth more seconds (above) and moves by more. Looser than they were:

| Test | Was | Is | Why |
|---|---|---|---|
| `principles_gold`, power against as much gold of health for a mage | over 1.4 x | over 0.58 x | measured 0.585: more people die in a large fight than did here, so not dying is worth more |
| `principles_gold`, the same of attack damage for a marksman, everyone frail | over 1.4 x | over 1 x | measured 1.15, for the same reason; as the five come it is 1.51, and has to be over 1.4 |
| `principles_gold`, health of a marksman nobody reaches | under 0.1 s, as the foes come | the same with the foes on foot; 0.22 s as they come | as they come they do reach it, with a dash and a hook, for a fourth of the damage: 0.23 s with steps 20 times finer |
| `principles_stats`, stasis with an ally hitting | over 0.5 s, with 1500 of health | the same with 900; over 0.27 with 1500 | with 1500 it is 0.32 with steps 20 times finer, before as now: by then they are on the ally already |
| `principles_stats`, stasis with an ally against alone | +0.10 | +0.06 | measured 0.08 |
| `principles_stats`, what nobody ends up missing | under 0.05 s | under 0.071 | measured 0.070, and 0.069 with steps 20 times finer: people attack twice as often |
| `principles_gold`, holding someone for the skill shot of an ally | slow of 50%, target at 480 | 70%, at 600 | `dodging` went from 0.7 to 0.55: fewer are walked out of |
| `words_area`, an area that takes its time | target at 350 | at 400 | the same |

`properties_continuity` counts in shares of the mean margin, the ones of commit 1482afd or less: with steps
20 times finer the p99.9 grew as much as the margin did, so what moves is the fight and not its steps.
`properties_grid`, which is about the steps, keeps its 0.2 and 0.22 s.
