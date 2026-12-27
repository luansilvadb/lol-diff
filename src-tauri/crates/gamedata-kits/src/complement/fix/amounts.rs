//! Corrections of how much a hit deals.

macro_rules! amounts {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// A percentage of attack damage that every attack deals instead of its own.
            AttackShare(At, Name),
            /// The hit also carries the damage of the attack that sets it off.
            PlusAttack(At, Name),
            /// The hit heals its owner by what it deals.
            Drain(At, Name),
            /// Of what lands over time, so much lands at once and only the rest takes its time.
            PartAtOnce(At, Name, Num),
            /// It takes them, but only that share (0..1) of what they add to an attack.
            CritWeight(At, Name, Num),
            /// Split one damage formula so only the selected terms use the critical multiplier.
            CritSplit(At, Name, CritPart),
            /// The hit times that number.
            Scale(At, Name, Num),
            /// The hit grows by up to `most` of itself with the health missing (of the target, or the
            /// champion's own), all of it once `full` (0..1) of the maximum is missing.
            ByMissingHealth {
                at: At,
                value: Name,
                target: bool,
                most: Num,
                full: Num,
            },
            /// The hit is that value of the ultimate, by the rank it has at each champion level.
            ByUltimate {
                at: At,
                hit: Name,
                value: Name,
            },
            /// `low` grows into `high` with the health missing, all the way once `full` (0..1) is gone.
            GrowsTo {
                at: At,
                low: Name,
                high: Name,
                target: bool,
                full: Num,
            },
            /// The figure is the hit at its best; normal use deals that share of it.
            UsuallyLess(At, Name, Num),
            /// The hit gains `each` for every `every` of the `Counter` of that name.
            PerCount {
                at: At,
                value: Name,
                counter: Name,
                each: Name,
                every: Name,
            },
            /// The attack the hit lands with is its own, cannot be a critical strike, and deals that share
            /// (in percent) as true damage.
            PartlyTrue {
                at: At,
                value: Name,
                share: Name,
            },
            /// The hit is there once for each of the `Counter` of that name: for something had or not.
            OnlyWith(At, Name, Name),
            /// The hit deals no less and no more than those values.
            Bounded {
                at: At,
                value: Name,
                least: Option<Name>,
                most: Option<Name>,
            },
            /// The share of health the hit is counted on is the target's.
            OfTarget(At, Name),
            /// `of` keeps only what it deals beyond `over`, so that the two add up.
            OnlyMore {
                at: At,
                of: Name,
                over: Name,
            },
            /// `PlusAttack` with the attack's critical strikes, which leave the hit's own damage alone.
            PlusCritAttack(At, Name),
            /// The hit times that value of the ultimate, in percent, by the rank it has at each level.
            TimesByUltimate {
                at: At,
                value: Name,
                share: Name,
            },
            /// The hit is that much for each such share (0..1) of the champion's own health missing.
            ForEachMissing {
                at: At,
                value: Name,
                each: Name,
            },
        }
    };
}
pub(super) use amounts;
