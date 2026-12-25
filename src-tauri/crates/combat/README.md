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
healing and shields added; in `m^3.5` of the fights the damage was more than all of it. Coming out
alive with 35% of the bar or more costs nothing, and from there down to nothing left up to
`close_call` (0.9) of a death, in a lane `lane_close_call` (0.33). So health lost and got back costs
next to nothing, and 300 health given back saves as many as 300 more on the bar. Starting wounds are
no loss of this fight, only less to lose.

| Without this much of a full bar at the end | 10% | 25% | 40% | 55% | 70% | 85% | 95% |
|---|---|---|---|---|---|---|---|
| costs, in deaths, away from the lanes | 0.00 | 0.02 | 0.08 | 0.26 | 0.58 | 0.86 | 0.97 |

There is no step anywhere in it, and the last health is worth more than the first. The price is that
someone who never gets low is worth little to protect, and that in a duel lost by far more damage is
worth little: whoever wins it hardly gets hurt either way.

A side loses only what someone on the other side is still there to take: of two that fall together
each falls to the other in half of the fights.

**A fight has an end.** Each piece of loss counts by `S`, the chance of the fight still going on: a
bell over the seconds of contact, half at `fight_seconds` (`trade_seconds` in a lane) and nothing
where 3% would be left, where the simulation stops. So toughness beyond what the fight lasts is
worth next to nothing, damage done early is worth more than the same spread out, and living longer
is worth the damage done meanwhile. Contributions count by `S` too; `Contribution.deaths` is the
chance of having died. `time_to_kill` and `time_to_die` are for reading only: the pace at which each
side was falling, as if nobody left.

**The more people, the longer** (`Roster.stretch`). In a real fight of ten each one spends some
third of the time fighting that one of two does: people arrive one by one, wait, walk around. The
simulation runs in seconds that each one spends fighting, and `(people / 2)^0.7` seconds go by for
each of them. The same rule for any line-up. Without it a 4v4 was over in half of the real time,
because everyone hit from beginning to end.

- *By the clock*, so that much faster: cooldowns, reloading, regeneration, mana and energy, and **how
  long anything lasts** — controls, slows, shields, boosts, wounds, states, marks, what is on its way
  (`Against::felt`). A stun of 1.5 s in a fight of ten is 0.5 s of the fighting of whom it holds. In
  seconds of fighting everything lasted three times too long there beside the cooldowns: that was most
  of why control, areas, slows and protection counted for so much more than they do.
- *By the fighting*: attacks, casts, channels, and damage over time, which does what it does.
- Someone out of it gets back the uses that can be stored and no more, however long that lasts. People
  fight about 8 s (`STINT`) before being out of it for a while, so what comes back every 2 s gains
  little and an ultimate gains all of it (`Roster::regained`).

**More than one at a time** (`sim/spread.rs`, `Roster.crowd`). Whom an area is aimed at takes all of
it. Of the others in reach it gets `bunched / stretch` of each: in a fight of ten most are out of it at
any moment, and those who are not stand apart. Splash and what goes off around someone follow the same
rule.

**Leaving** (`sim/escape.rs`). The simulation is one average fight in which either side may turn out
to be behind, so each has a chance of being the loser that moves smoothly with what both lost. The
loser gets away at `escape` a second, by the odds of outrunning whoever is after it: walking speed
with slows and holds, and the dashes at hand, of both sides. It wants to by what it lost itself, half
a bar each: by how far it is behind, hurting the winner more made the loser stay for longer in a fight
lost all the same, and more damage was a loss.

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

**When it lands** (`model/compile_time.rs`, `sim/late.rs`). Damage spread over a channel
(`Delivery::OverTime` as long as `cast_time`) starts with it. `lands_after` holds back all an ability
does, damage included, after the cast. What is on its way, or burning, no longer depends on its
caster being alive.

**Whom people hit** (`sim/aim.rs`, `sim/focus.rs`). From range, those behind draw `back_focus` of the
attention of those in front. At arm's length one hits whoever one gets to, which is already where
people stand. Then by `threat^0.25`, read off the sheets before the fight. The threat of a triggered
effect counts as often as it is expected to go off (`model/threat.rs`), not always. Of the attention
on enemies out of reach, three quarters are lost looking for an opening. Control aimed at someone who
leaves the fight (`Stasis`) moves on to the others, as damage does.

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
get `1 / stretch` of it, as enemies do of an area. The caster gets all of its own, a heal is kept for
later, and for a single ally the moment is picked.

**The same thing twice** (`Ability.shared`). Whoever got something of a `group` from one of its
owners gets only `share` of another's within `seconds`, in whatever order the two act: damage,
heals, shields and boosts, on friends and enemies. Not controls. Cuts of resistance (`Reduction`,
`Strip`) never add up: the target keeps the largest. The stacks of an `Effect::Shred` sit on the
target too, and the owners who name the same `group` fill one pile.

**Hits applied again.** What applies on-hit effects once more (`Rule::OnHitAgain`, `Ability.on_hit`,
units, splash) also counts for `EveryNth`, `Stored` and `Mark`, on the enemy it lands on. What a
triggered effect applies counts too, but sets no other effect off, or it would feed itself.

### Knobs (`Tuning`, walked by index through `KNOBS`)

| Knob | Default | Range | Meaning |
|---|---|---|---|
| `back_focus` | 0.6 | 0.1–1 | attention a back liner draws from range, against a front liner's 1 |
| `kite_speed` | 0.55 | 0.2–0.9 | share of its speed left to who backs off while attacking |
| `fight_seconds` | 6.5 | 4–20 | seconds of fighting by which half of team fights and ambushes are over; by the clock, for two people |
| `trade_seconds` | 4.5 | 2–12 | the same in a lane |
| `close_call` | 0.9 | 0–1 | deaths that leaving alive with nothing left costs |
| `lane_close_call` | 0.33 | 0–1 | the same in a lane |
| `escape` | 0.25 | 0–1 | chance per second of getting away for a loser nothing holds |
| `dodging` | 0.7 | 0.2–1.2 | how much of its walk someone puts into getting out of a skill shot |
| `bunched` | 0.6 | 0.1–1 | share of the others in reach of an area that stand where it lands, all fighting |
| `between_fights` | 60 | 30–180 | seconds between two fights, over which what was spent comes back |

The two lengths and the 0.85 and 3.5 above are read off matches decoded second by second (below);
`back_focus`, `dodging`, `bunched` and `STINT` off who hurt whom in some 40 000 real fights, on two
thirds of the matches, and tried once on the others. The rest are plausible guesses that the facts do
not contradict, `escape` the least certain. `coach tune` asks for none of them to move; that it used
to ask for lane fights without end that nobody leaves came from how it read the margin (`coach`,
README). Constants, because no amount of matches tells them apart from others (`sim/constants.rs`):
`HOLD` (0.7) and `REGROUP` (0.25) from the attention a back liner draws, `FOCUS_THREAT` (0.25) from
who is watched and protected most.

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
| `Mitigate` | share: `Effect::Reduce`, `BoostStat::DamageReduction`; flat off attacks: `Rule::Block`; "the next N hits": no, write a shield of that size |
| `Shred` | `PacketEffect::Reduction` (share), `Strip` (points); per hit: `Effect::Shred` (`group`: the item, so that two owners fill the same stacks) |
| `Execute` | `Effect::Execute` |
| `Grievous` | `PacketEffect::Wound`, `Effect::AntiHeal` (always 40%) |
| `Stacking` | `Effect::Stacking` (stats), `Formula.per_stack`, `Condition::StacksFull`; decay: no |
| `Revive` | `Effect::Revive` |
| `Cleanse` | `PacketEffect::Cleanse{airborne}` |
| `Refund`, `RefundTotal` | `PacketEffect::Refund{abilities, share}`; a share of the whole cooldown is seconds worked out by the caller |
| `Restore` | `PacketEffect::Mana` |
| `Defer`, `ClearDeferred` | `Rule::Defer`, `PacketEffect::ClearDeferred` |
| `Redirect` | `Rule::Redirect{share, of}`; one that protects a single ally names it by `of`, an `AllyPick` |
| `ShieldBreak` | `PacketEffect::ShieldBreak` |
| `OnHitAgain` | `Rule::OnHitAgain`; on enemies beside the target: an `Ability` with `on_hit` and an `Aim::Splash` packet, of 0 damage if it has none |
| `Crit` | `PacketEffect::Crit{true_bonus}` with `Delivery::NextAttacks` |
| cooldown of `Revive`, `Stasis`, `Undying`, `Lifeline`, `SpellShield` | `cooldown`, in seconds, item haste already in it |
| `Shield` | `PacketEffect::Shield` (all or `magic_only`; every shield fades over its time); other filters: no |
| `Overheal` | `Rule::Overheal` |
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
| `NthAttack`, `NthHit` | `Effect::EveryNth` (`per_target` for hits on one champion; no window) |
| `Energized`, `EnergizedOrAbility` | `Event::Energized` (only attacks let it go) |
| `HealthDealt` | `Event::HealthDealt{share}` (counted as dealt, no window) |
| `Hit`, `AbilityHit`, `UltimateHit` | `Counted::ANY`, `CASTS`, `ability(r)` |
| `Cast`, `UltimateCast`, `SummonerCast` | `Event::Cast(mask)` |
| `Damage`, `PhysicalDamage`, `MagicDamage` | `Counted` over the owner's sources of that kind |
| `DamageTaken` (and by kind), `AttackTaken` | `Event::Hurt(Against)`; damage back: `Effect::Reflect` |
| `Impair`, `Immobilize` | `Event::Impair`, `Immobilize` |
| `Controlled`, `Immobilized` | `Event::Controlled` (stun and airborne, not root) |
| `Support`, `Shielded` | `Event::Support`, `Shielded` |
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
| `TargetImpaired`, `FullStacks`, `InCombat` | `TargetImpaired`, `StacksFull`, `AfterSeconds` |
| `Ramp` by `OwnerHealth`, `TargetHealth`, `TargetBonusHealth`, `HealthDifference`, `Distance`, `CombatSeconds` | `Condition::Ramp` with the same `RampBy` |
| `UsesMana`, `Manaless`, `MinLevel`, `AfterMinutes`, `InRiver`, `OncePerGame`, `SummonerCooldownAtLeast`, `BonusHealthAtLeast`, `AtLeast` | caller: known before the fight; keep or drop the piece |
| `ImmobilizingAbility` | `Event::Immobilize` |
| `DamageIsMagic` | a `Counted` mask of the magic abilities |
| `TargetDiesWithin` | `Event::Takedown` |
| `DamageWithin` | `Event::HealthDealt` (no window) |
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

`AllyPick`: `Strongest`, `Weakest`, `Neediest` (never the caster while an ally stands),
`StrongestInDanger` (the most damage to lose: strong and being hit), `NeediestOrCaster`, `All`,
`Others` (all but the caster).

With no other ally standing, an `Ally` pick lands on the caster. So for a fighter alone on its
team write only the `Caster` packet of an `OwnerAndAlly`, or it counts twice.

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
| `Counter` | caller: the count multiplies into coefficients and `Stats` |
| `CritRule` | caller: chance, multiplier, and excess chance turned into attack damage or life steal |
| `Transform` | caller picks a form; boosts through `Triggered`. Swapping abilities: no |
| `Gate` | no: caller lengthens the cooldown by the time the count takes |
| `Empower` | `Effect::EveryNth` carrying the extra hits |

Mechanic `Trigger`: `Attack` → `Counted::ATTACKS`; `Cast(s)`, `Hit(s)` → `Counted::ability(s)`;
`AnyCast`, `AbilityHit` → `Counted::CASTS`; `Takedown` → `Event::Takedown`; `Attacked` →
`Event::Hurt`.

Ability fields: `cooldown_by_attack_speed` → `Rule::Tempo`; basic or ultimate haste, and
`BasicCooldownRate` → `Rule::Haste`; `empowered` → `Delivery::NextAttacks`; `Timing::Over`,
`Every` → `Delivery::OverTime`; `Hit.replaces_attack` → a term of `-1 × attack damage`. A skill shot
or a placed area → `aimed`, with `width` (width of the line or radius of the area; 0 if unknown).

A key that stores uses: `cooldown` is what one takes to come back, `charges` how many it holds, and
`charge_wait` the seconds it makes one wait from a use to the next, which haste does not shorten.

`lands_after` is for damage too, and whoever leaves it at 0 gives the ability its damage too early:
the blow of a shark that comes up 2 s after the throw, a plague that bursts after 4 s, a bolt from the
sky, daggers that have to be picked up, the end of a leap's stun. Write the seconds from the end of
`cast_time` to the hit. Do not add a projectile's flight (`projectile_speed` does that) nor the time
of a channel. What sticks to people (a plague, a mark) is not walked out of: write it
`Shape::Single`, with an `Aim::Splash` packet for the others, since a late `Shape::Area` can be left.
When one ability has a part that lands at once and a part that waits, write two: the
second as an `Effect::Triggered` on the `Event::Cast` of the first, with its own `lands_after`.

### `StateKind`, `ControlKind`, `BoostStat`

- States: `Untargetable`, `Invulnerable`, `Invisible`, `CcImmune`, `SpellShield`, `Stasis`,
  `Undying` keep their names. `Dodge` and `Block` → `Evasive` (basic attacks miss; projectiles are
  not told apart). `AttackReset` → `resets_attack`. `SlowImmune` → `BoostStat::SlowResist` of 1.
- Controls: `Stun`, `Charm`, `Fear`, `Taunt`, `Sleep` → `Stun`; `KnockUp`, `KnockBack`, `Pull`,
  `Suppress` → `Airborne`; `Root`, `Silence`, `Ground` keep theirs; `Disarm`, `Blind` → `Disarm`;
  `Slow`, `Drowsy` → `Slow`; `Polymorph` → `Silence` and `Disarm`; `Berserk` → `Silence`.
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
  (250 fights, error as a share of `r x` its whole value, at r 0.2 / 0.5 / 0.8). `Revive`: 12 / 7 /
  3% in a lane, 33 / 12 / 5% in 5v5. `Undying`: 14 / 6 / 2% and 68 / 17 / 5%. `Lifeline` 26–44 /
  15–27 / 6–10%. `SpellShield` 59–92 / 31–37 / 14–19%, the weakest. A burst or a shield at r 0.5:
  9–12% and 18–27%. A heal for the team: 13–24% at 0.2, 5–10% at 0.67. `Stasis` is off by 0.1 to 0.3
  s, on a worth of 0.2 to 0.7 s. Most of it cancels out over many fights; what is left favors what
  is seldom ready.
- Whoever leaves the fight to come back (`Revive`, `Stasis`) is expected to act for only part of the
  step it leaves in. It is a guess, so where that step also ends the fight the margin can still
  jump.
- A chase between legs as fast still moves a 2v2 by 1.2 s, in one of 43 200 nudges of 1%. A stasis that
  starts as a step ends or as the next one begins no longer moves a 5v5: it did by 3 s, for lasting
  three times too long.
- Who dies is hardly told: within a team, the simulated share of its deaths goes with who really died
  by 0.08 in a 2v2 and 0.04 in a 5v5. Assassins die too often (1.2 to 1.3 times) and, in a 5v5, tanks
  too seldom (0.7).
- Large fights are too gentle: given that somebody falls, a 4v4 or more is 2.3 x 0.9 deaths and really
  3.4 x 1.1. Fights of ten that last half as long again get there and tell the winner no better.
- Backing off faster can cost a team: those after someone turn to who is left. It hurts by over 0.1 s
  in 7% of 5v5, where it is the tough one who gets away.
- A floor under health (`Undying`) is told to within a step: a quarter of a second for the first
  two, half until 8 s, one until 14 s, two after that.
- Longer reach can hurt, in a duel above all: who stands farther back throws its own skill shots
  from where they are easier to dodge. The gain of range is the least reliable figure here.

## What real matches say

From 97 decoded matches (versions 12.22 and 12.23, with everyone's health second by second), of which
90 could be used, and 1452 public ranked matches (15.11 to 15.16). A death is read off the health
reaching zero, so some are missing, and some of those who "came out" very low in fact died.

| | Real | Here |
|---|---|---|
| half of the fights with someone hurt are over by, 2 / 3–4 / 5–6 / 7+ people | 6.5 / 9.4–10.9 / 13.4–14.9 / 22–24 s | 6.5 / 8.6–10.6 / 12.3–14.0 / 15.6–20.1 s |
| the same in a lane of two | 3.8 s | 4.5 s |
| dead, by share lost of what there was to lose, mean error over groups | | 3.1 / 3.2 / 4.7 points (lane / small / large) |
| out dead or below 35%, 0 to 1, small / large fights | 0.157 / 0.294 | 0.111 / 0.285 |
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

## Measured against what was asked (release, this machine)

`cargo test --release -p combat --test criteria_report -- --ignored --nocapture`, `--test speed` and
`--test value_report`. "Before" is the version whose durations ran by the fighting.

| Criterion | Asked | Before | Now | Now, `simulate_steady` |
|---|---|---|---|---|
| 1% nudges, p99.9, seed 31 (lane / ambush / 2v2 / 5v5) | ≤ 0.2 s | 0.32 / 0.33 / 0.25 / 0.29 | 0.31 / 0.29 / 0.25 / 0.31 | 0.29 / 0.29 / 0.26 / 0.29 |
| same, seeds 77 and 1234, worst of the two | ≤ 0.2 s | 0.25 / 0.33 / 0.24 / 0.45 | 0.30 / 0.29 / 0.37 / 0.30 | 0.29 / 0.29 / 0.33 / 0.31 |
| largest jump, three seeds (lane / ambush / 2v2 / 5v5) | < 1.5 s in a duel | 0.70 / 1.40 / 1.51 / **2.94** | 0.83 / 0.72 / 1.19 / 0.65 | 0.83 / 0.71 / 0.84 / 0.65 |
| gain error against 20x finer steps, p90, worst purchase | ≤ 0.2 s | 0.14 / 0.15 / 0.24 / 0.68 s | 0.18 / 0.15 / 0.21 / 0.24 s | not measured |
| wrong sign, range | ≤ 1.5% | 3.3 / 1.9 / 3.1 / 6.1% | 3.1 / 0.9 / 2.7 / 2.4% | not measured |
| wrong sign, other purchases over 1.5% | none | three | ambush haste 1.6% (2 of 122) | not measured |
| range that hurts by over 0.1 s, of 600 fights | seldom | 3.2 / 3.7 / 2.2 / 3.8% | 3.0 / 2.8 / 2.2 / 2.5% | not measured |
| µs per fight (lane / 2v2 / ambush / 5v5), side by side on a busy machine | ≤ 30 / 68 / 33 / 235 when idle | 39 / 79 / 40 / 271 | 32 / 70 / 34 / 277 | not measured |

Idle, "before" took 30 / 68 / 33 / 237. Move speed hurts in 7.2% of 5v5 (2.2% before) and 2.0% of 2v2,
haste in 1.5% of ambushes, everything else in 1% or less.

What things are worth in seconds, before → now, mean of 300 fights with the thing on one fighter
(`value_report`):

| | lane 1v1 | ambush | lane 2v2 | 5v5 |
|---|---|---|---|---|
| 1000 gold of health | 0.84 → 0.88 | 1.06 → 1.09 | 0.87 → 0.93 | 1.15 → 1.30 |
| 1000 gold of attack damage | 0.63 → 0.66 | 0.78 → 0.81 | 0.71 → 0.78 | 0.83 → 1.12 |
| 1000 gold of armor | 0.83 → 0.86 | 1.09 → 1.14 | 0.88 → 0.94 | 1.09 → 1.46 |
| heal of 300 to all within 550, 2.5 s late, cooldown 90 | 0.35 → 0.37 | 0.55 → 0.58 | 0.70 → 1.08 | 3.05 → 5.08 |
| slow of 30% for 3 s, cooldown 15 | 0.31 → 0.24 | 0.37 → 0.28 | 0.50 → 0.37 | 0.69 → 0.22 |
