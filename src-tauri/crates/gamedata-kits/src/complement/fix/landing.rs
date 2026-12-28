//! Corrections of when a hit lands, how often, and which ones are there at all.

macro_rules! landing {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            When(At, Name, When),
            /// Takes the place of the ordinary hit on those below that share of their health.
            Below(At, Name, Num),
            Count(At, Name, Num),
            Drop(At, Name),
            /// The tooltip names one hit twice.
            Single(At, Name),
            /// Lands with every attack.
            PerAttack(At, Name),
            /// The whole damage of the next attack, in place of the plain one.
            ReplacesAttack(At, Name),
            /// The key is cast `more` times after the first, each one `step` stronger than the one before.
            Ramped {
                at: At,
                value: Name,
                step: Option<Name>,
                more: u8,
            },
            /// The hit lands as many times as that value of each rank says.
            Times(At, Name, Name),
            /// Hits read on one ability that belong to another.
            Give(Take, At),
            /// The hit repeats each so many seconds, for that long.
            Every(At, Name, Num, Option<Num>),
            /// Lands with the next attack, on top of it.
            NextAttack(At, Name),
            /// The hit takes critical strikes.
            Crit(At, Name),
            /// The hit applies on-hit effects.
            OnHit(At, Name),
            /// All at once, not over a time the tooltip gives for something else.
            Instantly(At, Name),
            /// Lands `base` times, and once more for each `per` of bonus attack speed (0.4: 40%).
            MoreByAttackSpeed {
                at: At,
                value: Name,
                base: Num,
                per: Num,
            },
            /// Lands as often as the champion attacks, for that long.
            AtAttackSpeed(At, Name, Num),
            /// The hit does not apply on-hit effects.
            NoOnHit(At, Name),
            /// Spread over that long.
            Over(At, Name, Num),
            /// The hit lands once more with the next attack, in place of its damage.
            AgainByAttack(At, Name),
            /// Each of `shots` deals the hit once for every one before it: none, one, two and so on.
            OncePerEarlier {
                at: At,
                value: Name,
                shots: Name,
            },
            /// The second hit lands when the first one does.
            Alike(At, Name, Name),
            /// On a condition (`Empower`) everything the key does to health lands once more: it is cast
            /// twice.
            CastTwice(At),
            /// The hit is only there from the champion level that value holds.
            HitFromLevel(At, Name, Name),
            /// The hit cannot be a critical strike.
            NoCrit(At, Name),
            /// The share of life steal it applies.
            LifeSteal(At, Num),
            /// What each further target adds to a heal that lasts while something burns, as a share.
            FurtherHeals(At, Num),
            /// The heal written as a share of the target is that share of what landed on it.
            HealsOffDealt(At),
        }
    };
}
pub(super) use landing;
