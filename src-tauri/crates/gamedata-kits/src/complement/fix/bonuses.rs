//! Corrections of bonuses, states and what the target loses.

macro_rules! bonuses {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            DropBoost(At, BoostStat),
            /// A bonus the champion always has.
            Grant(Gain),
            DropBoosts(At),
            /// A bonus that lasts that long; without a time it is for ever, like `Grant`.
            Boost(Gain, Option<Num>),
            /// The bonus counts once every so many stacks, not once each.
            Per(At, BoostStat, Num),
            /// The bonus holds only on a condition.
            ConditionalBoost(At, BoostStat),
            /// `to` gains this share of the champion's own `from` (its bonus part when `bonus`).
            Convert {
                at: At,
                to: BoostStat,
                from: Stat,
                bonus: bool,
                share: Num,
            },
            State(At, StateKind, Option<Num>),
            /// Only enemies that near can touch the champion meanwhile.
            OnlyNear {
                at: At,
                within: Num,
                seconds: Num,
            },
            /// The target loses armor, magic resist or both.
            Shred {
                at: At,
                armor: Option<Name>,
                magic_resist: Option<Name>,
                percent: bool,
                seconds: Num,
            },
            /// A state the champion does not have, or not from this key alone.
            DropState(At, StateKind),
            /// A bonus for an ally, not for the champion.
            ToAlly(At, BoostStat),
            /// A bonus that normal use always has.
            CertainBoost(At, BoostStat),
            /// A bonus of so many percent the tooltip writes in its own words, without a value.
            WrittenBoost {
                at: At,
                stat: BoostStat,
                percent: u8,
                seconds: Option<Num>,
            },
            /// The same for a bonus, shown in percent.
            BoostByUltimate {
                at: At,
                stat: BoostStat,
                value: Name,
            },
            /// The bonus an ally gets is the champion's too.
            SelfToo(At, BoostStat),
            /// A bonus each point put in `to` adds once more.
            PerPoint {
                to: At,
                gain: Gain,
            },
            /// The bonus grows evenly with the health the champion is missing.
            BoostByMissingHealth(At, BoostStat),
            /// A state that lasts as long as the value of each rank says.
            StateFor(At, StateKind, Num),
            /// Bonus health turns into one `to` for each `per` of it, and is no health any more.
            HealthBecomes {
                at: At,
                to: BoostStat,
                per: Num,
            },
            /// The bonus grows with the health the champion is missing, all of it once `full` (0..1) of the
            /// maximum is gone.
            BoostFullAt {
                at: At,
                stat: BoostStat,
                full: Num,
            },
            /// How long a bonus already read lasts.
            BoostLasts(At, BoostStat, Num),
            /// The bonus is there while the champion casts, however long that is.
            BoostWhileCast(At, BoostStat),
            /// How long what the target loses is gone.
            ShredLasts(At, Num),
            /// How long the shields of a key stand.
            ShieldLasts(At, Num),
            /// The bonus is that share of the champion's own stat.
            OfOwn(At, BoostStat, Stat),
        }
    };
}
pub(super) use bonuses;
