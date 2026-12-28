//! One key: what opens it, what it costs, what it does while it lasts.

macro_rules! keys {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// Casting `slot` lets it be cast again within `seconds`, `times` more, each dealing `hits`.
            Recast {
                slot: Slot,
                times: u8,
                seconds: Option<f64>,
                hits: Vec<Hit>,
            },
            /// A target left below `below` (0..1 of its health) dies to `slot`.
            Execute { slot: Slot, below: Formula },
            /// A target marked by `applied` lets `reset` be cast again at once.
            Reset {
                applied: Vec<Trigger>,
                reset: Slot,
                seconds: f64,
            },
            /// `slot` can be cast only after `count` of `counted`, each unlike the one before it.
            Gate {
                slot: Slot,
                counted: Vec<Trigger>,
                count: u8,
            },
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
                /// Only once that key is learned, where another one brings it.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                with: Option<Slot>,
            },
            /// A cast of `slot` spends every charge it holds, its hits counting once for each; one of
            /// `gained_by` also gives a charge.
            SpendsCharges {
                slot: Slot,
                gained_by: Vec<Trigger>,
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
            /// Casting `slot` ends at once what controls the champion, or its slows only.
            Cleanse { slot: Slot, only_slows: bool },
            /// Enemies `slot` lands on can neither act nor be hurt for `seconds`.
            EnemyStasis { slot: Slot, seconds: Formula },
            /// For `seconds` the champion and the enemy `slot` lands on reach nobody else, nor anyone them.
            Isolates { slot: Slot, seconds: Formula },
            /// For `seconds` after the cast of `slot`, uses of `quieted` control nobody.
            Quiets { slot: Slot, quieted: Slot, seconds: Formula },
            /// `slot` destroys the shields of whoever it lands on, in the uses that have what it needs.
            Shatters {
                slot: Slot,
                #[serde(default, skip_serializing_if = "Option::is_none")]
                needs: Option<Circumstance>,
            },
            /// Each of `on` leaves at least `seconds` of what `slot` gives still to run.
            Extends {
                slot: Slot,
                on: Vec<Trigger>,
                seconds: Formula,
            },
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
            /// `slot` casts a copy of an enemy's ultimate. Where that does not grow with ability power,
            /// each point of total or bonus attack damage it reads is this much of it.
            Hijack { slot: Slot, per_attack_damage: f64, per_bonus_attack_damage: f64 },
            /// `slot` can be cast only in the form the `Transform` gives.
            NeedsForm { slot: Slot },
            /// Once per `cooldown`, shared with the others of its kind, `slot` also does this, for a
            /// champion whose build leans that way.
            Awakens {
                leaning: Leaning,
                slot: Slot,
                cooldown: Formula,
                hits: Vec<Hit>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                boosts: Vec<Boost>,
            },
            /// Casting `slot` swaps the basic attack for a second one, and back. A fight is fought with
            /// both: the one in hand at a time is the one that serves there.
            SwapsAttack {
                slot: Slot,
                /// How much farther the second one reaches than the first.
                range: Formula,
                /// What one of its attacks deals, in place of the attack damage.
                hits: Vec<Hit>,
                /// Whom it reaches besides its target.
                over: Target,
                /// Share (0..1) of the bonus attack speed that does not count with it.
                slower: Formula,
                /// Mana each of its attacks takes.
                cost: Formula,
                /// What attacks with the first one stack on it, which the second one does without.
                boosts: Vec<Boost>,
                max: u16,
                seconds: f64,
            },
        }
    };
}
pub(super) use keys;
