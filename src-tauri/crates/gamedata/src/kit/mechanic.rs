//! Reusable pieces for how a champion works, beyond what each ability's numbers say. They never
//! say what to build; the numbers in them are the game's.

use serde::{Deserialize, Serialize};

use super::{Boost, BoostStat, Control, CooldownRefund, Formula, Hit, HitKind, Slot, StatRef, State};

/// What counts towards a piece, or sets it off. One that stands twice in a list counts twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trigger {
    Attack,
    Cast(Slot),
    AnyCast,
    /// An ability of that key lands on an enemy.
    Hit(Slot),
    AbilityHit,
    Takedown,
    /// An enemy attack or hit lands on the champion.
    Attacked,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Mechanic {
    /// Every `every`th of `counted` on a target also deals `hits`; each one before it deals
    /// `per_stack` once for every one already counted.
    EveryNth {
        counted: Vec<Trigger>,
        every: u8,
        hits: Vec<Hit>,
        per_stack: Vec<Hit>,
        controls: Vec<Control>,
        /// The champion's, when it sets off.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        boosts: Vec<Boost>,
        /// How many of `counted` one attack is, where it lands more than once.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        per_attack: Option<u8>,
        /// Seconds before the same target is counted again.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target_wait: Option<Formula>,
    },
    /// `counted` leave stacks on the target, each dealing `while_held`. Casting `release` spends
    /// them all: `first` once there is one stack, `each` for every stack after it.
    Stored {
        counted: Vec<Trigger>,
        release: Option<Slot>,
        max: Option<u16>,
        /// None where the game's files give no time.
        seconds: Option<f64>,
        while_held: Vec<Hit>,
        first: Vec<Hit>,
        each: Vec<Hit>,
        /// The champion's while `max` stacks are reached.
        at_max: Vec<Boost>,
        /// Each stack after the first deals only this share (0..1) of `while_held`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        further: Option<f64>,
    },
    /// A thrown weapon: the attack it empowers sends it up, and catching it arms the next one.
    Boomerang {
        slot: Slot,
        held: u8,
        flight_seconds: f64,
    },
    /// Within `seconds` of a cast, the next attack also deals `hits`.
    AfterCast {
        seconds: Option<f64>,
        hits: Vec<Hit>,
        controls: Vec<Control>,
    },
    /// `applied` mark the target; `spent` on a marked one also deals `hits`.
    Mark {
        applied: Vec<Trigger>,
        spent: Vec<Trigger>,
        seconds: Option<f64>,
        hits: Vec<Hit>,
        controls: Vec<Control>,
    },
    /// Casting `slot` lets it be cast again within `seconds`, `times` more, each dealing `hits`.
    Recast {
        slot: Slot,
        times: u8,
        seconds: Option<f64>,
        hits: Vec<Hit>,
    },
    /// While `slot` lasts it fires `per_second` shots of its own hits, applying this share of
    /// on-hit effects, instead of the champion's attacks when `replaces_attacks`.
    RapidFire {
        slot: Slot,
        per_second: f64,
        seconds: f64,
        on_hit_share: f64,
        replaces_attacks: bool,
        /// The shots of the whole channel, when they grow with the champion's stats.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        total: Option<Formula>,
    },
    /// A target left below `below` (0..1 of its health) dies to `slot`.
    Execute { slot: Slot, below: f64 },
    /// Each of `counted` adds `boosts` once more, up to `max` times, for `seconds`.
    Stacking {
        counted: Vec<Trigger>,
        max: u16,
        seconds: f64,
        boosts: Vec<Boost>,
    },
    /// Up to `max` units of `slot` strike with `hits`, in place of the champion's attacks when
    /// `replaces_attacks`, beside them otherwise. Each one strikes every `interval` seconds.
    Proxy {
        slot: Slot,
        max: u8,
        seconds: Option<f64>,
        hits: Vec<Hit>,
        replaces_attacks: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        interval: Option<f64>,
        /// Each unit after the first deals only this share (0..1) to the same target.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        further: Option<f64>,
        /// The share of on-hit effects a strike applies; None: all of them where `hits` say so.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on_hit_share: Option<f64>,
    },
    /// The attacks come in a magazine; the last shot also deals `last`.
    Magazine {
        shots: u8,
        reload_seconds: Option<f64>,
        last: Vec<Hit>,
    },
    /// While what `slot` placed lasts, casting one of `copied` also deals `hits` from there.
    Echo {
        slot: Slot,
        copied: Vec<Slot>,
        seconds: f64,
        hits: Vec<Hit>,
    },
    /// Attacks deal these in place of the plain attack.
    AttackIs { hits: Vec<Hit> },
    /// At most once per `cooldown` seconds, one of `counted` also deals `hits`.
    OnCooldown {
        counted: Vec<Trigger>,
        cooldown: Formula,
        hits: Vec<Hit>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        controls: Vec<Control>,
    },
    /// While `slot` is off cooldown, attacks also deal `hits`.
    WhileReady { slot: Slot, hits: Vec<Hit> },
    /// A target marked by `applied` lets `reset` be cast again at once.
    Reset {
        applied: Vec<Trigger>,
        reset: Slot,
        seconds: f64,
    },
    /// Stacks the champion keeps from earlier in the match, which formulas name; `boosts` are
    /// gained once for each.
    Counter {
        name: String,
        per: Vec<Trigger>,
        max: Option<u16>,
        boosts: Vec<Boost>,
    },
    /// Critical strikes work differently for this champion: `chance` and `damage` multiply the
    /// chance and the critical multiplier (0: a critical strike deals no more than a plain one).
    /// Each percent of chance past 100% becomes that much attack damage, or that fraction of life
    /// steal.
    CritRule {
        chance: f64,
        damage: f64,
        excess_to_attack_damage: f64,
        excess_to_life_steal: f64,
    },
    /// `slot` (None: something that fills up) transforms the champion for `seconds`: its
    /// abilities become those of `forms` (none: they stay), with `boosts`, and `attack_range` added
    /// to its own.
    Transform {
        slot: Option<Slot>,
        forms: Vec<String>,
        seconds: Option<f64>,
        boosts: Vec<Boost>,
        attack_range: Option<f64>,
    },
    /// While `slot` lasts the target loses `share` (0..1) of each of `stats`, and the champion
    /// gains it.
    Steal {
        slot: Slot,
        stats: Vec<BoostStat>,
        share: f64,
        seconds: Option<f64>,
    },
    /// `slot` can be cast only after `count` of `counted`, each unlike the one before it.
    Gate {
        slot: Slot,
        counted: Vec<Trigger>,
        count: u8,
    },
    /// After every `every` of `counted`, the next basic ability also does what it only does on a
    /// condition: its empowered version.
    Empower { counted: Vec<Trigger>, every: u8 },
    /// For `seconds` after a cast of `slot` (None: while it is on) each of `on` also does this.
    /// Where `on` is the cast of another key, that key's cooldown loses `cooldown_less` (0..1) of
    /// itself.
    During {
        slot: Slot,
        seconds: Option<Formula>,
        on: Vec<Trigger>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        hits: Vec<Hit>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        controls: Vec<Control>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        boosts: Vec<Boost>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        states: Vec<State>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cooldown_less: Option<Formula>,
    },
    /// For `seconds` after `slot` lands, the target's own stats change by `boosts` (negative
    /// amounts take away).
    Weaken {
        slot: Slot,
        seconds: Formula,
        boosts: Vec<Boost>,
    },
    /// Dying brings the champion back with `health`, `seconds` later, once per `cooldown`.
    Revive {
        cooldown: Option<Formula>,
        health: Formula,
        seconds: Option<f64>,
    },
    /// Once the `Counter` of that name reaches `at`, `slot` (None: the champion) also has this,
    /// for the rest of the match. A hit `AtBest` replaces the key's own of its kind.
    Milestone {
        name: String,
        at: u16,
        slot: Option<Slot>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        hits: Vec<Hit>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        controls: Vec<Control>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        boosts: Vec<Boost>,
        /// The uses `slot` can now store.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        charges: Option<u8>,
        /// A target left below this share of its health dies to `slot`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        execute_below: Option<f64>,
    },
    /// While the champion holds `max` stacks of `counted`, each new one keeping them for
    /// `seconds`, its attacks also deal `hits`.
    AtMaxStacks {
        counted: Vec<Trigger>,
        max: u16,
        seconds: f64,
        hits: Vec<Hit>,
        /// The bonuses of the `Stacking` of the same stacks count so many times over.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        times: Option<f64>,
    },
    /// The champion never attacks more than `cap` times a second; each percent of bonus attack
    /// speed past it becomes `excess_to_attack_damage` attack damage.
    SpeedCap {
        cap: f64,
        excess_to_attack_damage: f64,
    },
    /// `counted` leave stacks on the target, kept for `seconds`; a trigger listed twice leaves
    /// two. One of `on` that lands with `needs` of them there spends them and also does this.
    Primed {
        counted: Vec<Trigger>,
        needs: u8,
        seconds: Option<f64>,
        on: Vec<Trigger>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        hits: Vec<Hit>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        controls: Vec<Control>,
    },
    /// Each attack also deals between `least` and `most`, growing evenly with the time since the
    /// one before, for `seconds` until it is all there.
    BuildsUp {
        seconds: f64,
        least: Vec<Hit>,
        most: Vec<Hit>,
    },
    /// The champion holds `count` of these, each with its own `cooldown`; one of `counted` sets
    /// off a single one.
    EachOnCooldown {
        count: u8,
        counted: Vec<Trigger>,
        cooldown: Formula,
        hits: Vec<Hit>,
    },
    /// A cast of `slot` spends every charge it holds, its hits counting once for each; one of
    /// `gained_by` also gives a charge.
    SpendsCharges {
        slot: Slot,
        gained_by: Vec<Trigger>,
    },
    /// Every `every` stacks of the `Counter` of that name take `less` (0..1) off the cooldown
    /// `slot` still has.
    QuickerBy {
        slot: Slot,
        name: String,
        every: u16,
        less: Formula,
    },
    /// Every `every`th attack deals `share` (0..1) of its damage as `kind` instead.
    SplitsAttack {
        every: u8,
        share: Formula,
        kind: HitKind,
    },
    /// `slot` alone has this much more ability haste, by the rank of `by`.
    KeyHaste {
        by: Slot,
        slot: Slot,
        amount: Formula,
    },
    /// `share` of the damage taken is kept, `max` at most; a cast of `slot` turns it into a
    /// shield for `seconds`, and out of a fight `healed` of it comes back as health.
    KeepsDamage {
        slot: Slot,
        share: Formula,
        max: Option<Formula>,
        seconds: f64,
        healed: Option<Formula>,
    },
    /// `slot` can be cast only with `count` stacks of `counted`, which the cast spends; a stack
    /// lasts `seconds` after the last one.
    Charged {
        slot: Slot,
        counted: Vec<Trigger>,
        count: u8,
        seconds: Option<f64>,
    },
    /// A target left with less than this health dies to `slot`.
    ExecuteUnder { slot: Slot, health: Formula },
    /// At most once per `cooldown` seconds, falling below `below` (0..1) of its health gives the
    /// champion `hits`.
    Lifeline {
        below: f64,
        cooldown: Formula,
        hits: Vec<Hit>,
    },
    /// The hit named `hit` of `slot` applies on-hit effects `share` times over in all (0.3 for one
    /// at 30%), not once in full.
    OnHitShare {
        slot: Slot,
        hit: String,
        share: Formula,
    },
    /// Casting `slot` ends at once what controls the champion, or its slows only.
    Cleanse { slot: Slot, only_slows: bool },
    /// Enemies `slot` lands on can neither act nor be hurt for `seconds`.
    EnemyStasis { slot: Slot, seconds: Formula },
    /// Each of `counted` makes every later attack deal `hits` once more, up to `max` times over,
    /// for `seconds` (None: to the end of the fight).
    Building {
        counted: Vec<Trigger>,
        max: Option<u16>,
        seconds: Option<f64>,
        hits: Vec<Hit>,
    },
    /// While `slot` lasts (None: always) what `on` deals (empty: everything) heals the champion by
    /// `share` of it, for `seconds` where they are known.
    Drain {
        slot: Option<Slot>,
        seconds: Option<Formula>,
        on: Vec<Trigger>,
        share: Formula,
    },
    /// Of the damage of one kind the champion deals, `share` is dealt again as `kind`.
    DealtAgain {
        of: HitKind,
        share: Formula,
        kind: HitKind,
    },
    /// While the champion is in `form` (the one of an ability; None: the first), attacks also do
    /// this.
    InForm {
        form: Option<String>,
        hits: Vec<Hit>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        controls: Vec<Control>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        boosts: Vec<Boost>,
    },
    /// The first hit the champion takes within `seconds` of `slot` deals nothing.
    BlocksFirst { slot: Slot, seconds: Formula },
    /// Each of `on` leaves at least `seconds` of what `slot` gives still to run.
    Extends {
        slot: Slot,
        on: Vec<Trigger>,
        seconds: Formula,
    },
    /// Once the champion's own `stat` reaches `at`, `slot` also has this for as long as it holds.
    /// A hit `AtBest` replaces the key's own of its kind.
    Evolves {
        slot: Slot,
        stat: StatRef,
        at: f64,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        hits: Vec<Hit>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        states: Vec<State>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        refunds: Vec<CooldownRefund>,
    },
    /// For `seconds` after a cast of `slot`, the champion's `EveryNth` needs only `every`.
    CountsSooner {
        slot: Slot,
        seconds: Formula,
        every: u8,
    },
    /// For `seconds` after `slot`, `share` (0..1) of the damage taken is kept, `first` of it over
    /// the first `first_seconds`; at the end all of it comes back as health.
    GivesBack {
        slot: Slot,
        seconds: f64,
        first: Formula,
        first_seconds: f64,
        share: Formula,
    },
    /// Once per `cooldown` seconds, what would immobilize the champion does nothing.
    Shrugs { cooldown: Formula },
    /// What `slot` deals ignores that share (0..1) of the target's armor.
    Pierces { slot: Slot, armor: Formula },
    /// Each time `slot` lands within `seconds` of the last, up to `max` times over, its next ones
    /// come `sooner` seconds earlier and deal `stronger` (0..1) more.
    Ramps {
        slot: Slot,
        max: u16,
        seconds: f64,
        sooner: Formula,
        stronger: Formula,
    },
    /// `slot` can be cast only in the form the `Transform` gives.
    NeedsForm { slot: Slot },
    /// `dealt` (0..1) of the damage the champion deals and `taken` of what it takes are kept, between
    /// `least` and `most`; a cast of `slot` turns them into a shield for `seconds`, and casting it
    /// again gives `healed` of the shield left as health.
    Banks {
        slot: Slot,
        dealt: Formula,
        taken: Formula,
        least: Formula,
        most: Formula,
        seconds: f64,
        healed: Formula,
    },
    /// Killed, the champion still acts for `seconds`: `casts` its abilities, `attacks`, and deals
    /// `hits` once at the end. Nothing hurts or saves it by then.
    PastDeath {
        seconds: f64,
        casts: bool,
        attacks: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        hits: Vec<Hit>,
    },
}
