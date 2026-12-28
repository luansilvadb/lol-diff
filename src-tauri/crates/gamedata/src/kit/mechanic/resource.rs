//! What mana and energy a champion pays beyond the plain cost, and what gives them back.

macro_rules! resource {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// Each use of `slot` made within `seconds` of the last multiplies the next one's cost by
            /// `factor` and adds `step` to it, `most` times over.
            CostGrows {
                slot: Slot,
                factor: f64,
                step: f64,
                most: f64,
                seconds: f64,
            },
            /// Mana or energy back whenever `on` happens.
            Restores {
                /// The key whose rank the figures follow.
                slot: Slot,
                on: Vec<Trigger>,
                amount: Formula,
                /// `amount` is a percent of what is missing.
                #[serde(default)]
                of_missing: bool,
                /// Each enemy hit can set it off when the official text says so.
                #[serde(default)]
                per_enemy: bool,
                /// This share of what that key costs comes back too; with a share of 0, `amount` is
                /// itself the share.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                of_cost: Option<(Slot, f64)>,
                /// It takes an attack that does not always get in before the next cast.
                #[serde(default)]
                woven: bool,
                /// How often what is counted gives it, 1 for every time.
                share: f64,
                /// Seconds from one time to the next, 0 for none.
                #[serde(default)]
                every: f64,
                /// Seconds it takes to arrive, 0 for all at once.
                #[serde(default)]
                over: f64,
                /// It goes to an ally, and to nobody without one.
                #[serde(default)]
                ally: bool,
                /// It takes this many of `on` on one enemy, no farther apart than so many seconds.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                nth: Option<(u8, f64)>,
            },
        }
    };
}
pub(super) use resource;
