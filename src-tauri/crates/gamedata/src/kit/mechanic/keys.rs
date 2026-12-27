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
            /// `slot` destroys the shields of whoever it lands on.
            Shatters { slot: Slot },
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
            /// `slot` can be cast only in the form the `Transform` gives.
            NeedsForm { slot: Slot },
        }
    };
}
pub(super) use keys;
