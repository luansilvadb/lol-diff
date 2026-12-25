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

**What a fight is worth.** A fighter's loss is the share of its health bar it is left without,
healing given back, plus `death_price` bars for dying. The margin is `10 s x (their loss - mine)`,
summed over the team: it reaches 20 s for each fighter lost, 100 s in 5v5, and is not compressed.
Whoever adds scenes of different sizes together has to weigh them.

**A fight has an end.** Each piece of loss counts by `S`, the chance of the fight still going on: a
bell over the seconds of contact, half at `fight_seconds` (`trade_seconds` in a lane) and nothing
where 3% would be left, where the simulation stops. So toughness beyond what the fight lasts is
worth next to nothing, damage done early is worth more than the same spread out, and living longer
is worth the damage done meanwhile. Contributions count by `S` too; `Contribution.deaths` is the
chance of having died. `time_to_kill` and `time_to_die` are for reading only: the pace at which each
side was falling, as if nobody left.

**Leaving** (`sim/escape.rs`). The simulation is one average fight in which either side may turn out
to be behind, so each has a chance of being the loser that moves smoothly with what both lost. The
loser gets away at `escape` a second, by the odds of outrunning whoever is after it: walking speed
with slows and holds, and the dashes at hand, of both sides.

**Dodging** (`sim/dodge.rs`). An `aimed` ability lands `1 / (1 + (walked / room)^2)`: what the
target walks during the cast and the flight, against `width` plus 65 of body. Damage, control and
slow go together; cost and cooldown are paid all the same. Unknown width counts as 120.

**Whom people hit** (`sim/aim.rs`, `sim/focus.rs`). Attention goes to who is in front and in reach,
then by `threat^focus_threat / durability^focus_frail`, read off the sheets before the fight. Of
the attention on enemies out of reach, half is lost looking for an opening.

**Where people stand** (`sim/motion.rs`). Both teams walk up from the same gap at the same pace;
who stands behind comes out of the distance each one fights from. Whoever has someone in reach gives
up `hold` of its walk to the others, which is what a front line is worth.

**The same thing twice** (`Ability.shared`). Whoever got a heal or a shield of a `group` from one
ally gets only `share` of another's within `seconds`, in whatever order the two act.

### Knobs (`Tuning`, walked by index through `KNOBS`)

| Knob | Default | Range | Meaning |
|---|---|---|---|
| `back_focus_ranged` | 0.5 | 0.1–1 | attention a back liner draws from a ranged enemy, against a front liner's 1 |
| `back_focus_melee` | 0.35 | 0.05–1 | the same from a melee enemy |
| `hold` | 0.7 | 0–0.95 | share of the walk to the others given up by who has an enemy in reach |
| `kite_speed` | 0.55 | 0.2–0.9 | share of its speed left to who backs off while attacking |
| `fight_seconds` | 8 | 4–20 | contact by which half of team fights and ambushes are over |
| `trade_seconds` | 5 | 2–12 | the same in a lane |
| `death_price` | 1 | 0–3 | health bars that dying costs on top of the one lost |
| `escape` | 0.25 | 0–1 | chance per second of getting away for a loser nothing holds |
| `focus_frail` | 0.1 | 0–1 | how much people turn to who falls fast |
| `focus_threat` | 0.25 | 0–1 | how much people turn to who hurts |

None was fitted to matches yet: they are plausible guesses. The two of focus and `escape` are the
least certain.

Limits: 5 fighters a side; 12 abilities (item actives and summoner spells included) and 12
`Effect::Triggered` per fighter. Lists name abilities by position; a mask has bit `n` for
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
| `Dash` | `Ability.dash` (towards), `PacketEffect::Retreat` (away) |
| `Amplify` | `Effect::Amplify{share, when}`, `Rule::Empower{share, of}`, `BoostStat::Damage` |
| `Expose` | `Boost{DamageReduction}` aimed at `Aim::Enemy`: everyone hits it harder |
| `Weaken` | `Boost{Damage}` aimed at `Aim::Enemy` |
| `Mitigate` | share: `Effect::Reduce`, `BoostStat::DamageReduction`; flat off attacks: `Rule::Block`; "the next N hits": no, write a shield of that size |
| `Shred` | `PacketEffect::Reduction` (share), `Strip` (points); per hit: `Effect::Shred` |
| `Execute` | `Effect::Execute` |
| `Grievous` | `PacketEffect::Wound`, `Effect::AntiHeal` (always 40%) |
| `Stacking` | `Effect::Stacking` (stats), `Formula.per_stack`, `Condition::StacksFull`; decay: no |
| `Revive` | `Effect::Revive` |
| `Cleanse` | `PacketEffect::Cleanse{airborne}` |
| `Refund`, `RefundTotal` | `PacketEffect::Refund{abilities, share}`; a share of the whole cooldown is seconds worked out by the caller |
| `Restore` | `PacketEffect::Mana` |
| `Defer`, `ClearDeferred` | `Rule::Defer`, `PacketEffect::ClearDeferred` |
| `Redirect` | `Rule::Redirect` |
| `ShieldBreak` | `PacketEffect::ShieldBreak` |
| `OnHitAgain` | `Rule::OnHitAgain` |
| `Crit` | `PacketEffect::Crit{true_bonus}` with `Delivery::NextAttacks` |
| `Shield` | `PacketEffect::Shield` (all or `magic_only`; every shield fades over its time); other filters: no |
| `Overheal` | `Rule::Overheal` |
| `Chain` | two packets |
| `Store`, `Gauge`, `Empty` | no named counts: caller writes the expected figure, or `Stat::DamageDealt` |
| `Charge` | `Event::Energized{per_attack, per_second}` |
| `LevelUp` | caller: stats at the final level |
| `Lasting`, `ForAttacks` | packet `seconds`, `Delivery::OnAttacks` / `NextAttacks` |
| `Delayed` | roughly `Delivery::OverTime` |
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
packets; `Allies` → `Aim::Ally(AllyPick::All)` (no radius); `Splash` → `Aim::Splash{targets}` (the
others only); `Around` → `Aim::Around{radius}`; `Area` → `Aim::Enemy` plus `Splash`, or
`Shape::Area{targets}`. A radius the game gives no figure for becomes a `targets` count. A
`Triggered` ability needs a `range` that covers how far it reaches.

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
- Whoever leaves the fight to come back (`Revive`, `Stasis`) is expected to act for only part of the
  step it leaves in. It is a guess, so where that step also ends the fight the margin can still jump.
- A floor under health (`Undying`) is told to within a step: a quarter of a second at first, half
  until 10 s, one after that.
- Longer reach can hurt: who stands farther back throws its own skill shots from where they are
  easier to dodge. The gain of range is the least reliable figure here.

## Measured against what was asked (release, this machine)

`cargo test --release -p combat --test criteria_report -- --ignored --nocapture --test-threads=1`,
`--test speed` and `--test value_report`. "Before" is the margin as `time_to_die - time_to_kill`,
compressed above 12 s. The new one is a plain sum over the team, so in 2v2 and 5v5 the same fight
gives figures about 1.8 and 4 times as large: seconds before and after do not compare there.

| Criterion | Asked | Before | Now | Now, `simulate_steady` |
|---|---|---|---|---|
| 1% nudges, p99.9, seed 31 (lane / ambush / 2v2 / 5v5) | ≤ 0.2 s | 0.24 / 0.36 / 0.20 / 0.17 | 0.25 / 0.37 / 0.24 / 0.39 | 0.27 / 0.33 / 0.22 / 0.37 |
| same, seeds 77 and 1234, worst of the two | ≤ 0.2 s | 0.23 / 0.39 / 0.21 / 0.31 | 0.24 / 0.28 / 0.27 / 0.41 | 0.24 / 0.27 / 0.25 / 0.35 |
| largest jump, three seeds | ≤ 0.8 s | 1.11 s | **1.79** s | **1.28** s |
| gain error against 20x finer steps, p90 | ≤ 0.2 s | ≤ 0.14 s | duels ≤ 0.2 s, 2v2 up to 0.31 s (range), 5v5 up to 0.41 s | not measured |
| wrong sign, range (lane / ambush / 2v2 / 5v5) | ≤ 1.5% | 2.2 / 4.3 / 4.5 / 9.7% | 4.4 / ≤ 1.5 / 3.6 / 8.3% | not measured |
| wrong sign, other purchases over 1.5% | none | 5v5 move speed 15.4%, 5v5 haste 2.0%, lane move speed 2.0% | ambush magic resist 2.3% (3 of 131), 2v2 attack speed 2.0% (6 of 301) | not measured |
| µs per fight, best of 3 (lane / 2v2 / ambush / 5v5) | no more than before | 37 / 73 / 34 / 216 | 37 / 73 / 38 / 235 | not measured |

Gains that come out negative by over 0.1 s, in 600 fights: range in 4.5 / 4.3 / 9.3 / 19.3% (lane /
ambush / 2v2 / 5v5), move speed in 3.3% of 5v5, everything else in 2% or less. Three in four of
those of range stay with steps 20 times finer: they are the model's answer, not the grid's.
