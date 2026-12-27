//! Hits the reading missed, or that a hit already read brings along.

macro_rules! added {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// A value of the records the tooltip leaves untagged or the reading missed.
            Add(At, HitKind, Name, When),
            /// The value, times another of the records, once for each stack on the target.
            AddPerStack(At, HitKind, Name, Option<Name>),
            /// The value times a share of the records, landing `count` more times (weaker extra missiles).
            AddWeaker {
                at: At,
                kind: HitKind,
                value: Name,
                share: Name,
                count: u8,
            },
            /// That share of the damage already dealt, as the records hold it (0.25).
            /// `Over` says for how long, when it is not of the same hit.
            AddShareOfDealt(At, HitKind, Name),
            /// The same hit as another kind of damage.
            AsKind {
                at: At,
                value: Name,
                kind: HitKind,
                when: When,
            },
            /// Every attack also deals that share (in percent) of its own damage.
            AddShareOfAttack(At, HitKind, Name),
            /// The ability heals for that percent, which the tooltip writes in words, of what it deals.
            HealsDealt(At, u8),
            /// A critical attack also deals that share (in percent) of its whole damage as `kind`.
            AddOnCrit {
                at: At,
                kind: HitKind,
                share: Name,
            },
            /// So many percent of a stat, of the target's own when `target`.
            AddShareOf {
                at: At,
                kind: HitKind,
                value: Name,
                of: Stat,
                target: bool,
            },
            /// What an attack that is always a critical strike deals beyond the average one, under a name
            /// of its own; `weight` (0..1) is what the champion's critical strikes keep of the multiplier.
            SureCrit {
                at: At,
                name: Name,
                weight: Num,
            },
            /// A hit, one of several alike, that is always a critical strike: lands once more with what
            /// the strike adds to it, `multiplier` times it and what items add to the multiplier.
            /// `weight` (0..1) is what the champion's own critical strikes keep of the multiplier.
            SureCritShot {
                at: At,
                value: Name,
                multiplier: Num,
                weight: Num,
            },
            /// That share (0..1) of the hit is dealt as `kind` instead.
            SplitKind {
                at: At,
                value: Name,
                share: Num,
                kind: HitKind,
            },
            /// A hit already on the sheet also lands with this key, `count` times; with `share` (0..1), only
            /// that much of it, under the name of the share.
            AddPartOf {
                at: At,
                of: Take,
                share: Option<Name>,
                count: Num,
                kind: Option<HitKind>,
            },
        }
    };
}
pub(super) use added;
