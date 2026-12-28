//! Pieces about what mana and energy a champion pays beyond the plain cost, and what gives them back.

macro_rules! resource {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            CostGrows {
                slot: Slot,
                /// What each use multiplies the next one's cost by, and what it adds.
                factor: Num,
                step: Num,
                most: Num,
                seconds: Num,
            },
            Restores(Restore),
        }
    };
}
pub(super) use resource;
