//! Corrections of a key's cooldown, its charges and what gives time back.

macro_rules! waits {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// A formula over the champion's level that is the cooldown of each rank.
            Cooldown(At, Name),
            /// `on` gives cooldown of `what` back: the seconds, or the percent of it, a value holds.
            Refund {
                at: At,
                on: Trigger,
                what: Refunded,
                seconds: Option<Name>,
                share: Option<Name>,
            },
            /// How long the same target cannot be affected again.
            TargetCooldown(At, Name),
            /// Bonus attack speed also shortens the cooldown.
            CooldownByAttackSpeed {
                at: At,
                per_bonus: Num,
                at_most: Num,
            },
            /// The cooldown of each rank, as the records hold it.
            CooldownByRank(At, Name),
            /// One more thing that gives cooldown back, beside those already there.
            AlsoRefund {
                at: At,
                on: Trigger,
                what: Refunded,
                seconds: Option<Name>,
                share: Option<Name>,
            },
            /// The whole cooldown comes back.
            Renewed(At, Trigger),
            /// `held` uses side by side, each with that cooldown of its own (one for each direction).
            SideBySide {
                at: At,
                held: Num,
                each: Name,
            },
            /// `on` gives back that share (in percent) of the whole cooldown, not of what is left of it.
            RefundOfWhole {
                at: At,
                on: Trigger,
                share: Name,
            },
            /// The key gets seconds of its cooldown back, a number the tooltip writes in words.
            GivenBack(At, Trigger, Num),
            /// An attack gives the key `critical` seconds back when it is a critical strike, `plain` (or
            /// nothing) when it is not: what attacks give on average.
            GivenBackByCrit {
                at: At,
                plain: Option<Name>,
                critical: Name,
            },
            /// `on` gives back so many percent of what is left of the cooldown, written in words.
            WrittenRefund {
                at: At,
                on: Trigger,
                percent: u8,
            },
            DropRefunds(At),
            /// The takedown that brings the key back is one the key itself makes.
            OwnBlow(At),
            /// The passive's count is full as the champion comes into the game, and never runs out.
            ComesCounted(At),
            /// A channel that has no end at some ranks: one as long as at the first, and at those ranks the
            /// next follows at once.
            Endless(At, Name),
            /// It costs a whole gauge, and is ready again once that much a second has filled it.
            FillsUp {
                at: At,
                whole: Name,
                per_second: Name,
            },
            /// Seconds to get a charge back, by rank.
            RechargeByRank(At, Name),
        }
    };
}
pub(super) use waits;
