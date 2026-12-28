//! Pieces about staying alive, and what comes after.

macro_rules! life {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            Revive {
                cooldown: Option<(At, Name)>,
                health: (At, Name),
                seconds: Option<Num>,
            },
            /// `Revive` by a key, once per its cooldown.
            RevivedBy {
                slot: Slot,
                health: Take,
                seconds: Num,
            },
            /// Shares in percent, as the game shows them.
            KeepsDamage {
                slot: Slot,
                share: (At, Name),
                max: Option<(At, Name)>,
                seconds: Num,
                healed: Option<(At, Name)>,
            },
            /// The whole share, in percent, that `KeepsDamage` keeps with two enemies or more within
            /// `within`, and the ordinary one it takes the place of.
            KeepsMore {
                slot: Slot,
                share: (At, Name),
                over: (At, Name),
                within: Num,
                seconds: Num,
            },
            Lifeline {
                /// 0..1 of the maximum health.
                below: Num,
                cooldown: (At, Name),
                hits: &'static [Take],
            },
            /// Healing for a share of what is dealt, shown in percent.
            Drain {
                slot: Option<Slot>,
                seconds: Option<Num>,
                on: &'static [Trigger],
                share: (At, Name),
            },
            /// The key's own damage takes life steal, at that share of it (shown in percent).
            TakesLifeSteal {
                slot: Slot,
                seconds: Num,
                share: (At, Name),
            },
            BlocksFirst {
                slot: Slot,
                seconds: (At, Name),
            },
            /// `Revive` with all of the health, as an egg the enemy can still kill.
            Rebirth {
                cooldown: (At, Name),
                seconds: Num,
            },
            /// Shares as the records hold them (0.25).
            GivesBack {
                slot: Slot,
                seconds: Num,
                first: (At, Name),
                first_seconds: Num,
                share: (At, Name),
                /// The most it keeps, and the share that comes back when nothing is hit at the end.
                most: Option<(At, Name)>,
                missed: Option<(At, Name)>,
            },
            Shrugs {
                cooldown: (At, Name),
            },
            /// `KeepsDamage` that also keeps a share of what the champion deals, and gives part of the shield
            /// back as health when the key is cast again. Shares in percent, as the game shows them.
            Banks {
                slot: Slot,
                dealt: (At, Name),
                taken: (At, Name),
                least: (At, Name),
                most: (At, Name),
                seconds: Num,
                healed: (At, Name),
            },
            /// What the champion still does once it is dead.
            PastDeath {
                seconds: Num,
                casts: bool,
                attacks: bool,
                hits: &'static [Take],
                attack_speed: Option<Num>,
            },
        }
    };
}
pub(super) use life;
