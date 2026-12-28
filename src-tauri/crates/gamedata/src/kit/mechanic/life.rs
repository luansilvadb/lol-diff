//! Staying alive, and what comes after.

macro_rules! life {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// Dying brings the champion back with `health`, `seconds` later, once per `cooldown`.
            Revive {
                cooldown: Option<Formula>,
                health: Formula,
                seconds: Option<f64>,
                /// The enemy can still take what comes back, all the while.
                #[serde(default, skip_serializing_if = "std::ops::Not::not")]
                exposed: bool,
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
            /// `KeepsDamage` of `slot` keeps this much more with two enemies or more within `within`.
            KeepsMore {
                slot: Slot,
                share: Formula,
                within: f64,
                seconds: f64,
            },
            /// At most once per `cooldown` seconds, falling below `below` (0..1) of its health gives the
            /// champion `hits`.
            Lifeline {
                below: f64,
                cooldown: Formula,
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
            /// The first hit the champion takes within `seconds` of `slot` deals nothing.
            BlocksFirst { slot: Slot, seconds: Formula },
            /// For `seconds` after `slot`, `share` (0..1) of the damage taken is kept, `first` of it over
            /// the first `first_seconds`, `most` at most; at the end all of it comes back as health, or
            /// `missed` (0..1) of it when the blow that ends it finds nobody.
            GivesBack {
                slot: Slot,
                seconds: f64,
                first: Formula,
                first_seconds: f64,
                share: Formula,
                #[serde(default, skip_serializing_if = "Option::is_none")]
                most: Option<Formula>,
                #[serde(default, skip_serializing_if = "Option::is_none")]
                missed: Option<Formula>,
            },
            /// Once per `cooldown` seconds, what would immobilize the champion does nothing.
            Shrugs { cooldown: Formula },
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
                /// Attacks a second it then does, where its kit fixes it.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                attack_speed: Option<f64>,
            },
        }
    };
}
pub(super) use life;
