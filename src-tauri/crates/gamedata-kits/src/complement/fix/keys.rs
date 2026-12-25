//! Corrections of the key itself: its cast, its cost, its reach and where it takes the champion.

macro_rules! keys {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// A spell of this key that the champion's records do not place.
            Form(Slot, Name),
            /// The next so many attacks are empowered, for that long.
            Empowers(At, Num, Option<Num>),
            DropDash(At),
            /// The champion moves that far; None where the files do not say.
            Dash {
                at: At,
                distance: Option<Num>,
                blink: bool,
            },
            /// The records time the animation, not what the champion waits (a cast without a pause, a
            /// channel).
            CastTime(At, Num),
            /// What the reading left open under that name is said by another piece.
            Explained(At, Name),
            /// Everything the ability deals grows with the ultimate's rank, not with one of its own.
            FollowsUltimate(At),
            /// Keys that do not make the champion stop: the records time their animation.
            NoCast(&'static [At]),
            /// Keys whose records give no cast time, which the game then takes as half a second.
            DefaultCast(&'static [At]),
            /// The key is aimed as that spell of its own: how far, how fast, at what.
            AimedAs(At, At),
            /// The base attack speed grows by that much per level, and nothing else raises it.
            OwnPace(At, Name),
            /// The attacks are ranged and reach that far, which the champion's record does not say.
            Shoots(u16),
            /// How many points the key takes, where the files list fewer.
            Points(At, u8),
            /// What the ability is paid with, where the records say another.
            Pays(At, Resource),
            /// The champion's attacks reach that far from those levels on: (level, whole range).
            ReachByLevel(At, &'static [(Name, Name)]),
            /// The key as it is in a form of the champion, a copy to correct under the name "Form/Q".
            Variant(At, Name),
        }
    };
}
pub(super) use keys;
