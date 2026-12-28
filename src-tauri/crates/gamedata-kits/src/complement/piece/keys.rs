//! Pieces about one key: what opens it, what it costs, what it does while it lasts.

macro_rules! keys {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            Awakens {
                leaning: Leaning,
                slot: Slot,
                cooldown: (At, Name),
                hits: &'static [Take],
                gains: &'static [Gain],
            },
            Hijack {
                slot: Slot,
                per_attack_damage: Num,
                per_bonus_attack_damage: Num,
            },
            Recast {
                slot: Slot,
                times: Num,
                seconds: Option<Num>,
                hits: &'static [Take],
            },
            /// `below` in percent of the target's health.
            Execute {
                slot: Slot,
                below: (At, Name),
            },
            Reset {
                applied: &'static [Trigger],
                reset: Slot,
                seconds: Num,
            },
            Gate {
                slot: Slot,
                counted: &'static [Trigger],
                count: Num,
            },
            /// While `slot` lasts, each of `on` also does this.
            During {
                slot: Slot,
                seconds: Option<Num>,
                on: &'static [Trigger],
                hits: &'static [Take],
                controls: &'static [(At, ControlKind)],
                gains: &'static [Gain],
                states: &'static [(StateKind, Option<Num>)],
                /// In percent, as the game shows it.
                cooldown_less: Option<(At, Name)>,
            },
            /// What the target's own stats lose, as positive values.
            Weaken {
                slot: Slot,
                seconds: Num,
                takes: &'static [Gain],
            },
            /// The same, brought by another key and only once that one is learned.
            WeakenWith {
                slot: Slot,
                with: Slot,
                seconds: Num,
                takes: &'static [Gain],
            },
            SpendsCharges {
                slot: Slot,
                gained_by: &'static [Trigger],
            },
            /// A key that costs stacks.
            Charged {
                slot: Slot,
                counted: &'static [Trigger],
                count: Num,
                seconds: Option<Num>,
            },
            ExecuteUnder {
                slot: Slot,
                at: At,
                health: Name,
            },
            Cleanse {
                slot: Slot,
                only_slows: bool,
            },
            EnemyStasis {
                slot: Slot,
                seconds: (At, Name),
            },
            Isolates {
                slot: Slot,
                seconds: (At, Name),
            },
            Shatters {
                slot: Slot,
                needs: Option<Circumstance>,
            },
            Extends {
                slot: Slot,
                on: &'static [Trigger],
                seconds: (At, Name),
            },
            /// While `slot` lasts, `key` has this cooldown instead of its own.
            CooldownDuring {
                slot: Slot,
                seconds: (At, Name),
                key: Slot,
                becomes: (At, Name),
            },
            /// In percent, as the game shows it.
            Pierces {
                slot: Slot,
                armor: (At, Name),
            },
            /// `stronger` in percent, as the game shows it.
            Ramps {
                slot: Slot,
                max: Num,
                seconds: Num,
                sooner: (At, Name),
                stronger: (At, Name),
            },
            NeedsForm {
                slot: Slot,
            },
            /// The key at `at` swaps the attack for one of `hits` reaching `range` farther, at its
            /// cost each. The stacks its boosts give for `max` attacks are the first one's.
            SwapsAttack {
                at: At,
                range: Name,
                hits: &'static [Take],
                over: Target,
                slower: Name,
                max: Num,
                seconds: Num,
            },
        }
    };
}
pub(super) use keys;
