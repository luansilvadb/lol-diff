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

**What is ready** (`sim/rhythm.rs`). Fights follow one another every `between_fights` seconds, so
a use that takes longer to come back is there at the start of only `between_fights / cooldown` of
them, and the others get it as the fight goes on. Abilities, item actives, spells and triggered
effects go in as that share of a use; `Revive`, `Stasis`, `Undying`, `Lifeline` and `SpellShield`
by their own `cooldown` (0: always there). In a lane half of what happens is trades, three times as
often, and half is fights that people pick, after twice as long: a trade is made without the
ultimate, a fight with it. A second life or a floor under health there in half of the fights is not
half a dose in all of them: where it was missing the fighter falls, and `up` is the share of the
fights it still stands in. What it takes and does from then on counts by it.

**Whom people hit** (`sim/aim.rs`, `sim/focus.rs`). Attention goes to who is in front and in reach,
then by `threat^0.25 / durability^focus_frail`, read off the sheets before the fight. The threat of
a triggered effect counts as often as it is expected to go off (`model/threat.rs`), not always. Of
the attention on enemies out of reach, half is lost looking for an opening.

**Where people stand** (`sim/motion.rs`). Both teams walk up from the same gap at the same pace;
who stands behind comes out of the distance each one fights from. Whoever has someone in reach gives
up 0.7 of its walk to the others, which is what a front line is worth. In a team the ranged keep one
line, 450 from the enemy at most: whoever reaches farther hits deeper from there instead of standing
alone behind it. In a duel each one uses all the range it has.

**Aid in an area** (`sim/aid.rs`). What goes to all allies reaches those within `Ability.width` of
where it is put: on the caster, or where help is most needed when `range` lets it be thrown. How far
apart allies are comes out of where each one stands. With `lands_after`, whoever has the time to be
elsewhere is missed, friend or enemy. An `Aura` with a `radius` follows the same rule.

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
| `back_focus_ranged` | 0.5 | 0.1–1 | attention a back liner draws from a ranged enemy, against a front liner's 1 |
| `back_focus_melee` | 0.35 | 0.05–1 | the same from a melee enemy |
| `kite_speed` | 0.55 | 0.2–0.9 | share of its speed left to who backs off while attacking |
| `fight_seconds` | 8 | 4–20 | contact by which half of team fights and ambushes are over |
| `trade_seconds` | 5 | 2–12 | the same in a lane |
| `death_price` | 1 | 0–3 | health bars that dying costs on top of the one lost |
| `escape` | 0.25 | 0–1 | chance per second of getting away for a loser nothing holds |
| `focus_frail` | 0.1 | 0–1 | how much people turn to who falls fast |
| `between_fights` | 60 | 30–180 | seconds between two fights, over which what was spent comes back |

None was fitted to matches yet: they are plausible guesses. `focus_frail` and `escape` are the least
certain. Two that were knobs are constants now (`sim/constants.rs`), because no amount of matches
tells them apart from others: `HOLD` (0.7) from the attention a back liner draws, `FOCUS_THREAT`
(0.25) from who is watched and protected most.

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
packets; `Allies` → `Aim::Ally(AllyPick::All)`, or `Others` without the caster; `Splash` →
`Aim::Splash{targets}` (the others only); `Around` → `Aim::Around{radius}`; `Area` → `Aim::Enemy`
plus `Splash`, or `Shape::Area{targets}`. A radius the game gives no figure for becomes a `targets`
count. A `Triggered` ability needs a `range` that covers how far it reaches.

An aid for everyone: `Ability.width` is its radius and `range` how far from the caster it can be put
(0: around the caster). With no `width`, `range` is the radius; with neither, it reaches all.
`lands_after` is the time between the use and what it does, on friends and enemies.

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
- Where both sides fall within a step of each other, a sliver of health decides who does it first: a
  duel in a few thousand jumps by 4 to 7 s on 1% of a stat.
- A floor under health (`Undying`) is told to within a step: a quarter of a second for the first
  two, half until 8 s, one until 14 s, two after that.
- Longer reach can hurt, in a duel above all: who stands farther back throws its own skill shots
  from where they are easier to dodge. The gain of range is the least reliable figure here.

## Measured against what was asked (release, this machine)

`cargo test --release -p combat --test criteria_report -- --ignored --nocapture`, `--test speed` and
`--test value_report`. "Before" is the version in which everything was ready when a fight started.

| Criterion | Asked | Before | Now | Now, `simulate_steady` |
|---|---|---|---|---|
| 1% nudges, p99.9, seed 31 (lane / ambush / 2v2 / 5v5) | ≤ 0.2 s | 0.25 / 0.37 / 0.24 / 0.39 | 0.25 / 0.34 / 0.23 / 0.37 | 0.26 / 0.33 / 0.22 / 0.35 |
| same, seeds 77 and 1234, worst of the two | ≤ 0.2 s | 0.24 / 0.28 / 0.27 / 0.41 | 0.27 / 0.37 / 0.21 / 0.39 | 0.26 / 0.38 / 0.20 / 0.35 |
| largest jump, three seeds (lane / ambush / 2v2 / 5v5) | ≤ 0.8 s | 0.54 / 0.87 / 0.90 / **1.79** | 0.54 / **6.71** / **1.89** / 0.89 | 0.52 / **4.27** / **1.88** / **1.49** |
| gain error against 20x finer steps, p90, worst purchase | ≤ 0.2 s | 0.11 / 0.11 / 0.31 / 0.41 s | 0.12 / 0.11 / 0.22 / 0.48 s | not measured |
| wrong sign, range | ≤ 1.5% | 4.4 / 1.1 / 3.6 / 8.3% | 4.4 / 2.1 / 3.1 / 5.2% | not measured |
| wrong sign, other purchases over 1.5% | none | ambush magic resist 2.3%, 2v2 attack speed 2.0% | ambush magic resist 2.3% (3 of 131), 2v2 move speed 1.9% (4 of 212), 5v5 haste 1.8% (4 of 219), 5v5 ability power 1.6% (4 of 253) | not measured |
| range that hurts by over 0.1 s, of 600 fights | seldom | 4.5 / 4.3 / 9.3 / 19.3% | 4.5 / 4.3 / 2.3 / 5.7% | not measured |
| worst of it | | −1.0 / −1.3 / −8.4 / −4.8 s | −1.0 / −1.3 / −1.1 / −1.4 s | not measured |
| µs per fight (lane / 2v2 / ambush / 5v5), both on the same day | ≤ 37 / 73 / 34 / 216 | 43 / 82 / 45 / 262 | 36 / 72 / 36 / 240 | not measured |

The 6.71 s of the ambush is one even duel that also jumped before (4.8 s on 0.2% of health), only at
another figure of health. Over 2400 fights of each scene, jumps over 1 s went from 10 to 1 in 5v5,
stayed at 1 in a lane, and went from 1 to 6 in the ambush (two fights) and from 0 to 1 in 2v2. Move
speed hurts in 3.2% of 5v5, health in 2.2%, everything else in less than 2%. The time grid grew
longer steps late in the fight to pay for the rest; that is what the 5v5 error of 0.48 s costs.

What things are worth, mean of 300 fights (`Tuning::default()`, the item on one fighter):

| | lane 1v1 | ambush | lane 2v2 | 5v5 |
|---|---|---|---|---|
| 300 health, before → now | 0.53 → 0.53 | 0.70 → 0.69 | 0.62 → 0.64 | 1.02 → 1.02 |
| heal of 300 to all within 550, 2.5 s late, cooldown 90 | 1.03 → 0.46 | 1.18 → 0.76 | 2.24 → 0.91 | 7.62 → 4.80 |
| second life at half health, cooldown 300 | 3.21 → 0.81 | 3.74 → 0.90 | 3.16 → 0.89 | 4.31 → 1.21 |
| stasis of 2.5 s at 30%, cooldown 120 | 0.55 → 0.32 | 0.41 → 0.18 | 0.47 → 0.21 | 0.19 → 0.05 |
| shield of 300 at 30%, cooldown 90 | 0.36 → 0.24 | 0.49 → 0.36 | 0.44 → 0.30 | 0.80 → 0.57 |
| ultimate of 300 damage, cooldown 100 | 0.81 → 0.52 | 0.80 → 0.65 | 1.07 → 0.69 | 1.11 → 0.96 |

"Before" knew no cooldown for the effects and no radius or delay for the heal. A dash of 600 that
needs an enemy was worth as much as any other in an ambush (+0.84 s) and is now worth nothing there.
