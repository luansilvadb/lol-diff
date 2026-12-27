//! Pieces about what is counted on attacks and hits, and what the count sets off.

macro_rules! counts {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            EveryNth {
                counted: &'static [Trigger],
                every: Num,
                hits: &'static [Take],
                per_stack: &'static [Take],
                controls: &'static [(At, ControlKind)],
            },
            Stored {
                counted: &'static [Trigger],
                release: Option<Slot>,
                max: Option<Num>,
                seconds: Option<Num>,
                while_held: &'static [Take],
                first: &'static [Take],
                each: &'static [Take],
                at_max: Option<At>,
            },
            Stacking {
                counted: &'static [Trigger],
                max: Num,
                seconds: Num,
                boosts_of: Option<At>,
                gains: &'static [Gain],
            },
            /// `Stacking` of the casts of `slot`, which give one more when they go towards a champion.
            StackingToward {
                slot: Slot,
                max: Num,
                seconds: Num,
                boosts_of: Option<At>,
            },
            /// `EveryNth` of marks that a charged attack, one in `one_in`, also leaves.
            ChargedMarks {
                counted: &'static [Trigger],
                every: Num,
                one_in: Num,
                controls: &'static [(At, ControlKind)],
            },
            Empower {
                counted: &'static [Trigger],
                every: Num,
            },
            AtMaxStacks {
                counted: &'static [Trigger],
                max: Num,
                seconds: Num,
                hits: &'static [Take],
                /// The bonuses of the `Stacking` of the same stacks count so many times over.
                times: Option<Num>,
            },
            /// What `needs` stacks on the target add to one of `on`; a trigger listed twice leaves two.
            Primed {
                counted: &'static [Trigger],
                needs: Num,
                seconds: Option<Num>,
                on: &'static [Trigger],
                hits: &'static [Take],
                controls: &'static [(At, ControlKind)],
            },
            /// `EveryNth` with what else it can carry: a wait per target, a bonus, attacks that count more
            /// than once.
            Rhythm {
                counted: &'static [Trigger],
                per_attack: Option<Num>,
                every: Num,
                wait: Option<(At, Name)>,
                hits: &'static [Take],
                controls: &'static [(At, ControlKind)],
                gains: &'static [Gain],
                /// How long `gains` last.
                lasts: Option<Num>,
            },
            /// `Stored` stacks that are only held, each after the first dealing a share of it.
            Bleed {
                counted: &'static [Trigger],
                max: Num,
                seconds: Num,
                while_held: &'static [Take],
                further: Num,
            },
            Building {
                counted: &'static [Trigger],
                max: Option<Num>,
                seconds: Option<Num>,
                hits: &'static [Take],
            },
            /// `EveryNth` goes off sooner while `slot` lasts.
            CountsSooner {
                slot: Slot,
                seconds: (At, Name),
                every: Num,
            },
        }
    };
}
pub(super) use counts;
