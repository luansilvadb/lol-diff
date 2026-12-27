//! When what a hostile fighter has goes off, and when it counts.

use combat::*;

use super::hostile::Hostile;

impl Hostile {
    pub fn condition(&mut self) -> Condition {
        use Condition::*;
        let by = [
            RampBy::OwnerHealth,
            RampBy::TargetBonusHealth,
            RampBy::HealthDifference,
            RampBy::Distance,
            RampBy::CombatSeconds,
        ];
        let some = [
            Always,
            TargetBelow(self.number(0.5)),
            TargetAbove(self.number(0.5)),
            FartherThan(self.number(400.0)),
            AfterSeconds(self.number(3.0)),
            OwnerBelow(self.number(0.5)),
            CloserThan(self.number(400.0)),
            TargetImpaired,
            StacksFull,
            AllyWithin(self.number(400.0)),
            Tagged { tag: self.tag() },
            TargetAlone(self.number(400.0)),
            Surrounded(self.number(400.0)),
            Ramp {
                by: self.one(&by),
                from: self.number(1.0),
                to: self.number(5.0),
                least: self.number(0.3),
            },
        ];
        self.one(&some)
    }

    pub fn event(&mut self) -> Event {
        use Event::*;
        let within = self.number(2.0);
        let some = [
            Start,
            Every,
            Event::Counted(self.counted()),
            Cast(self.mask()),
            Hurt(self.against()),
            Impair,
            Immobilize,
            Controlled,
            Support,
            Shielded,
            Takedown,
            HealthBelow(self.number(0.4)),
            Energized {
                per_attack: self.number(6.0),
                per_second: self.number(10.0),
            },
            HealthDealt {
                share: self.number(0.2),
                within,
            },
            HurtBy {
                damage: self.number(200.0),
                within,
            },
            Nth {
                counted: self.counted(),
                by: self.one(&[Hitters::Holder, Hitters::Team, Hitters::MeleeTeam]),
                every: self.small(),
                within,
                rest: self.number(3.0),
            },
        ];
        self.one(&some)
    }
}
