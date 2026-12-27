//! Pieces about what else an attack or a hit deals, and when.

macro_rules! strikes {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            Boomerang {
                slot: Slot,
                held: Num,
                flight: Num,
            },
            AfterCast {
                seconds: Option<Num>,
                hits: &'static [Take],
            },
            Mark {
                applied: &'static [Trigger],
                spent: &'static [Trigger],
                seconds: Option<Num>,
                hits: &'static [Take],
            },
            RapidFire {
                slot: Slot,
                per_second: Num,
                seconds: Num,
                on_hit_share: Option<Num>,
                replaces: bool,
                total: Option<(At, Name)>,
            },
            Proxy {
                slot: Slot,
                max: Num,
                seconds: Option<Num>,
                /// Seconds between each unit's attacks.
                interval: Option<Num>,
                hits: &'static [Take],
                replaces: bool,
            },
            Echo {
                slot: Slot,
                copied: &'static [Slot],
                seconds: Num,
                hits: &'static [Take],
            },
            Magazine {
                shots: Num,
                reload: Option<Num>,
                last: &'static [Take],
            },
            /// What the reading gave at once and only comes `seconds` later, to whoever is still `within`.
            Later {
                slot: Slot,
                seconds: Num,
                within: Option<Num>,
                hits: &'static [Take],
                controls: &'static [(At, ControlKind)],
            },
            AttackIs {
                hits: &'static [Take],
            },
            OnCooldown {
                counted: &'static [Trigger],
                cooldown: Num,
                hits: &'static [Take],
            },
            WhileReady {
                slot: Slot,
                hits: &'static [Take],
            },
            /// Damage that grows with the time since the attack before.
            BuildsUp {
                seconds: Num,
                least: &'static [Take],
                most: &'static [Take],
            },
            /// Several of the same, each with its own cooldown.
            EachOnCooldown {
                count: Num,
                counted: &'static [Trigger],
                cooldown: Num,
                hits: &'static [Take],
            },
            /// Some attacks deal a share of their damage, in percent, as another kind.
            SplitsAttack {
                every: Num,
                share: (At, Name),
                kind: HitKind,
            },
            /// `Proxy` units that deal less together, or apply only a share of on-hit effects.
            Summons {
                slot: Slot,
                max: Num,
                seconds: Option<Num>,
                interval: Option<Num>,
                hits: &'static [Take],
                replaces: bool,
                further: Option<Num>,
                on_hit_share: Option<Num>,
            },
            /// The hit stays on its ability; `share` is what each landing applies, `times` how many land.
            OnHitShare {
                slot: Slot,
                take: Take,
                share: Num,
                times: Option<(At, Name)>,
            },
            /// `OnCooldown` with a control.
            Waits {
                counted: &'static [Trigger],
                cooldown: (At, Name),
                hits: &'static [Take],
                controls: &'static [(At, ControlKind)],
            },
            /// Those beside the target take `also`, which it takes as well, and `only`, which it does not.
            Spreads {
                on: &'static [Trigger],
                every: Num,
                cooldown: Option<(At, Name)>,
                over: Target,
                /// Only from so many of that count of the match on.
                from: Option<(Name, Num)>,
                also: &'static [Take],
                only: &'static [Take],
                controls: &'static [(At, ControlKind)],
            },
            /// `more` is what an enemy with nobody of its own within `within` takes on top of the rest.
            OnLone {
                on: &'static [Trigger],
                within: Num,
                more: &'static [Take],
            },
            /// The share is shown in percent.
            DealtAgain {
                of: HitKind,
                share: (At, Name),
                kind: HitKind,
            },
        }
    };
}
pub(super) use strikes;
