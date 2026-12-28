//! Corrections of what a part of an ability needs besides landing: a wall, its best spot, another
//! key first. They name the kind of thing it is, never how often it happens.

macro_rules! needs {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// The hit is only there then. Where the sheet has the same blow twice, the one that is
            /// not `Always` is.
            HitNeeds(At, Name, Circumstance),
            /// The hit is there when that does not happen.
            HitLacks(At, Name, Circumstance),
            /// The same of a control, and of one that grows, how far it does.
            ControlNeeds(At, ControlKind, Circumstance),
            /// The control is there when that does not happen.
            ControlLacks(At, ControlKind, Circumstance),
            /// The resistance the key cuts is only cut then.
            ShredNeeds(At, Circumstance),
            /// The same of a state: it holds for that much less on average.
            StateNeeds(At, StateKind, Circumstance),
            /// What a stat it raises gets to at its best, for as long.
            RaisesUpTo(Gain),
            /// It is there for critical strikes alone: as much of it as there are of those.
            BoostByCrit(At, BoostStat),
            /// The same of a stat raised.
            BoostNeeds(At, BoostStat, Circumstance),
        }
    };
}
pub(super) use needs;
