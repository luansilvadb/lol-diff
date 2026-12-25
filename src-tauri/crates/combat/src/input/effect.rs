use super::*;

/// A lasting rule of a fighter. Abilities are named by position in `Fighter::abilities`. What works
/// once a fight has a `cooldown` (seconds, haste in it) for how often it is there; 0 is always.
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum Effect {
    OnHit {
        kind: DamageType,
        damage: Formula,
    },
    /// The next basic attack after a cast deals extra, at most once every `cooldown` seconds.
    AfterCast {
        hits: Vec<Strike>,
        cooldown: f64,
        crowd: Crowd,
    },
    /// One of the counted events also deals `hits`, at most once every `cooldown` seconds.
    OnCooldown {
        counted: Counted,
        cooldown: f64,
        hits: Vec<Strike>,
    },
    /// Every `every`th counted event also deals `hits` and `crowd`, the k-th before it `per_stack`
    /// k-1 times. `per_target` keeps one count per enemy.
    EveryNth {
        counted: Counted,
        every: u8,
        per_target: bool,
        hits: Vec<Strike>,
        per_stack: Vec<Strike>,
        crowd: Crowd,
    },
    /// Counted events leave up to `max` stacks on the target, each dealing `while_held` per
    /// second. Casting `release` spends them all: `first` once, `each` for every stack after it.
    /// `at_max` is the holder's while full.
    Stored {
        counted: Counted,
        max: u16,
        release: Option<u8>,
        while_held: Vec<Strike>,
        first: Vec<Strike>,
        each: Vec<Strike>,
        at_max: Bonus,
    },
    /// `applied` mark the target; `spent` on a marked one also deals `hits` and `crowd`.
    Mark {
        applied: Counted,
        spent: Counted,
        seconds: f64,
        hits: Vec<Strike>,
        crowd: Crowd,
    },
    /// Damage over time that counted events start and refresh; `hits` are per second.
    Burn {
        applied: Counted,
        seconds: f64,
        hits: Vec<Strike>,
    },
    /// Stacks gained per basic attack, cast and second, up to `max`, each granting `each`.
    Stacking {
        per_attack: f64,
        per_cast: f64,
        per_second: f64,
        max: f64,
        each: Bonus,
    },
    /// Attacks also deal `hits` while ability `ability` is off cooldown.
    WhileReady {
        ability: u8,
        hits: Vec<Strike>,
    },
    Reset {
        by: u8,
        reset: u8,
    },
    /// Attacks come in `shots`, then a reload; the last shot also deals `last`.
    Magazine {
        shots: u8,
        reload_seconds: f64,
        last: Vec<Strike>,
    },
    /// In place of the attack damage.
    AttackIs {
        hits: Vec<Strike>,
    },
    /// Casting `ability` arms up to `held` weapons, each good for one attack per `flight_seconds`.
    Armed {
        ability: u8,
        held: u8,
        flight_seconds: f64,
        hits: Vec<Strike>,
    },
    /// Units that attack with `hits` in the ability's range; without one, from the start.
    Proxy {
        ability: Option<u8>,
        max: u8,
        seconds: f64,
        hits: Vec<Strike>,
        replaces_attacks: bool,
        /// Seconds between the blows of one unit; 0 strikes at the holder's attack speed.
        interval: f64,
        /// Share of the holder's on-hit effects each blow applies.
        on_hit: f64,
    },
    /// For `seconds` after a cast of `ability`, casts of those in `copied` also deal `hits`.
    Echo {
        ability: u8,
        copied: u16,
        seconds: f64,
        hits: Vec<Strike>,
    },
    /// Deals `share` more damage while the condition holds.
    Amplify {
        share: f64,
        when: Condition,
    },
    /// Finishes off a target hit below this share of its health, with all damage or one ability's.
    Execute {
        below: f64,
        ability: Option<u8>,
    },
    /// Each hit removes this share of the target's resistances, up to `max_stacks` hits.
    Shred {
        armor: f64,
        magic_resist: f64,
        max_stacks: f64,
        /// Owners who name the same group fill the same stacks.
        group: Option<u32>,
    },
    Reduce {
        share: f64,
        against: Against,
    },
    /// A shield and a heal the first time health reaches `below`.
    Lifeline {
        below: f64,
        shield: Formula,
        heal: Formula,
        seconds: f64,
        magic_only: bool,
        cooldown: f64,
    },
    /// A shield already up when the fight starts (it recharges out of combat).
    Barrier {
        amount: Formula,
        magic_only: bool,
    },
    /// Cancels the first enemy ability that lands.
    SpellShield {
        cooldown: f64,
    },
    /// Leaves the fight, untouchable, the first time health reaches `below`.
    Stasis {
        below: f64,
        seconds: f64,
        cooldown: f64,
    },
    /// Cannot die for `seconds` once health runs out.
    Undying {
        seconds: f64,
        cooldown: f64,
    },
    AntiHeal {
        seconds: f64,
    },
    SlowOnHit {
        share: f64,
        seconds: f64,
    },
    /// Extra movement speed during the first `seconds` of the fight.
    Speed {
        share: f64,
        seconds: f64,
    },
    /// Comes back once, `delay` seconds after dying.
    Revive {
        health_share: f64,
        delay: f64,
        cooldown: f64,
    },
    /// Hurts whoever lands a basic attack; `anti_heal_seconds` also cuts their healing.
    Reflect {
        kind: DamageType,
        damage: Formula,
        anti_heal_seconds: f64,
    },
    /// Granted to the allies within `radius` of the holder (0 for every one), not to the holder.
    Aura {
        each: Bonus,
        radius: f64,
    },
    /// Something no key casts: `does` goes off `on` an event, while all of `when` hold. Item and
    /// rune procs; `does.cooldown` is their internal cooldown, which haste does not shorten.
    Triggered {
        on: Event,
        when: Vec<Condition>,
        does: Box<Ability>,
    },
    Rule(Rule),
}
