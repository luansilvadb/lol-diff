//! The same for what says when an effect goes off, when it counts and what a stack of it gives.

use super::aura;
use super::offense::Gains;
use super::sanitize::{number, positive, share};
use crate::input::{Bonus, Condition, Event};

/// Farther than anyone stands, longer than any fight.
const FAR: f64 = 1.0e5;

pub(crate) fn bonus(raw: &Bonus) -> Gains {
    let parts = aura::parts(raw).into_iter();
    let sane = parts.map(|(stat, value)| (stat, number(value, -1.0e6, 1.0e6)));
    sane.filter(|(_, value)| *value != 0.0).collect()
}

pub(crate) fn condition(raw: Condition) -> Condition {
    use Condition::*;
    let far = |value: f64| number(value, 0.0, FAR);
    match raw {
        TargetBelow(line) => TargetBelow(share(line)),
        TargetAbove(line) => TargetAbove(share(line)),
        OwnerBelow(line) => OwnerBelow(share(line)),
        OwnerAbove(line) => OwnerAbove(share(line)),
        FartherThan(units) => FartherThan(far(units)),
        CloserThan(units) => CloserThan(far(units)),
        AfterSeconds(seconds) => AfterSeconds(far(seconds)),
        AllyWithin(units) => AllyWithin(far(units)),
        TargetAlone(units) => TargetAlone(far(units)),
        Surrounded(units) => Surrounded(far(units)),
        Ramp {
            by,
            from,
            to,
            least,
        } => Ramp {
            by,
            from: number(from, -FAR, FAR),
            to: number(to, -FAR, FAR),
            least: share(least),
        },
        Always | TargetImpaired | StacksFull | Tagged { .. } => raw,
    }
}

pub(crate) fn event(raw: Event) -> Event {
    use Event::*;
    let within = |seconds: f64| number(seconds, 0.0, FAR);
    match raw {
        HealthBelow(line) => HealthBelow(share(line)),
        Energized {
            per_attack,
            per_second,
        } => Energized {
            per_attack: positive(per_attack),
            per_second: positive(per_second),
        },
        HealthDealt {
            share: of,
            within: seconds,
        } => HealthDealt {
            share: share(of),
            within: within(seconds),
        },
        HurtBy {
            damage,
            within: seconds,
        } => HurtBy {
            damage: positive(damage),
            within: within(seconds),
        },
        Nth {
            counted,
            by,
            every,
            within: seconds,
            rest,
        } => Nth {
            counted,
            by,
            every: every.max(1),
            within: within(seconds),
            rest: within(rest),
        },
        Start | Every | Counted(_) | Landed(_) | Cast(_) | Hurt(_) | Impair | Immobilize | Controlled
        | Support | Shielded | Takedown => raw,
    }
}
