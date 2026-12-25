# combat

Simulates League of Legends fights and returns the **margin** in seconds (`time_to_die -
time_to_kill`), so that two purchases can be compared by how much each moves it. It knows no names:
whoever translates a sheet hands over final numbers (`Fighter`: `stats`, `abilities`, `effects`).

- `simulate` — one fight. `simulate_explained` also says what each ability and effect did.
- `simulate_steady` — the mean of the fight as given and two with one side 6% short of health.
  About 2.6x the cost; use it where a near-even fight must not be decided by who falls first.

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
| `Proxy` | `Effect::Proxy` (strikes at the owner's attack speed; `interval` is not read) |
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
`Every` → `Delivery::OverTime`; `Hit.replaces_attack` → a term of `-1 × attack damage`.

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
- Summed margins above 12 s are compressed, monotonically: it never reorders two purchases. In a
  6000 health mirror, +20% health is worth 12.00 s and +20% attack damage 10.00 s.

## Measured against what was asked (release, this machine)

`cargo test --release -p combat --test criteria_report -- --ignored --nocapture --test-threads=1`
and `--test speed`.

| Criterion | Asked | `simulate` | `simulate_steady` |
|---|---|---|---|
| 1% nudges, p99.9, seed 31 (lane / ambush / 2v2 / 5v5) | ≤ 0.2 s | 0.24 / 0.36 / 0.20 / 0.17 | 0.20 / 0.36 / 0.12 / 0.14 |
| same, seeds 77 and 1234, worst of the two | ≤ 0.2 s | 0.23 / 0.39 / 0.21 / 0.31 | 0.22 / 0.35 / 0.12 / 0.16 |
| largest jump, three seeds | ≤ 0.8 s | **1.11** s | 0.71 s |
| gain error against 20x finer steps, p90 | ≤ 0.2 s | ≤ 0.14 s | ≤ 0.12 s |
| wrong sign, range (lane / ambush / 2v2 / 5v5) | ≤ 1.5% | 2.2 / 4.3 / 4.5 / 9.7% | 3.2 / 0 / 2.9 / 9.1% |
| wrong sign, other purchases over 1.5% | none | 5v5 move speed 15.4% (2 of 13), 5v5 haste 2.0%, lane move speed 2.0% | 2v2 magic resist 1.6%, 5v5 haste 1.9% |
| time per fight (lane / 2v2 / ambush / 5v5), µs | the less the better; before this round 24 / 47 / 23 / 147 | 38 / 72 / 35 / 219 | 100 / 189 / 92 / 562 |

Gains can still come out negative where more of a stat changes who reaches whom: with `simulate`,
range hurts by over 0.1 s in 4.3% of 2v2 and 6.0% of 5v5 fights (`simulate_steady`: 3.5%, 7.0%).
