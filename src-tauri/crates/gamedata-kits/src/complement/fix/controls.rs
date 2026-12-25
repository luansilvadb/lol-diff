//! Corrections of what holds or slows the enemy.

macro_rules! controls {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            Lasts(At, ControlKind, Num),
            DropControl(At, ControlKind),
            /// A control the tooltip does not mark, lasting that long.
            AddControl(At, ControlKind, Num),
            Conditional(At, ControlKind),
            /// The control grows up to that long, with distance or charge.
            UpTo(At, ControlKind, Num),
            /// A slow the tooltip does not mark, in percent.
            AddSlow {
                at: At,
                percent: Name,
                seconds: Num,
            },
            /// The slow read is as strong as the share of health the target misses, up to that percent.
            SlowByMissingHealth(At, Name),
            /// How much a slow takes, in percent.
            Strength(At, ControlKind, Name),
            /// How much a slow takes, by the rank the ultimate has at each champion level.
            StrengthByUltimate(At, ControlKind, Name),
            /// The control lasts that value, by rank or champion level.
            LastsBy(At, ControlKind, Name),
            /// The control lasts as long as the hit of that name goes on.
            AsLongAs(At, ControlKind, Name),
            /// A control that normal use always has.
            Certain(At, ControlKind),
        }
    };
}
pub(super) use controls;
