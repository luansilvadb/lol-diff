//! Fighters nobody would send: every word of the vocabulary, and in place of any of its numbers a
//! NaN, an infinity, a zero, or something no game has.

use combat::*;

use super::rng::Rng;

const ODD: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    -1.0,
    1.0e-300,
    1.0e-9,
    1.0e12,
    -1.0e12,
    f64::MAX,
    f64::MIN,
];

pub struct Hostile {
    pub rng: Rng,
    /// How many of the numbers are odd, 0..=1.
    pub odd: f64,
}

impl Hostile {
    pub fn number(&mut self, usual: f64) -> f64 {
        if self.rng.chance(self.odd) {
            ODD[self.rng.below(ODD.len())]
        } else {
            usual * self.rng.range(0.2, 2.0)
        }
    }

    pub fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.rng.below(of.len())]
    }

    pub fn small(&mut self) -> u8 {
        self.one(&[0, 1, 2, 3, 11, 12, 200, 255])
    }

    pub fn mask(&mut self) -> u16 {
        self.one(&[0, 1, 2, 0x0fff, 0x8000, u16::MAX])
    }

    pub fn yes(&mut self) -> bool {
        self.rng.chance(0.5)
    }

    pub fn kind(&mut self) -> DamageType {
        self.one(&[DamageType::Physical, DamageType::Magic, DamageType::True])
    }

    pub fn pick(&mut self) -> AllyPick {
        use AllyPick::*;
        self.one(&[
            Strongest,
            Weakest,
            Neediest,
            All,
            StrongestInDanger,
            NeediestOrCaster,
            StrongestOrCaster,
            StrongestInDangerOrCaster,
            Others,
        ])
    }

    pub fn tag(&mut self) -> Tag {
        use Tag::*;
        self.one(&[
            Airborne,
            Stunned,
            Rooted,
            Immobilized,
            Slowed,
            Impaired,
            Poisoned,
            Mark(3),
        ])
    }

    pub fn against(&mut self) -> Against {
        use Against::*;
        self.one(&[
            All,
            Attacks,
            Criticals,
            Physical,
            Magic,
            MagicAndTrue,
            Abilities,
        ])
    }

    pub fn counted(&mut self) -> Counted {
        Counted {
            attacks: self.yes(),
            abilities: self.mask(),
        }
    }

    pub fn formula(&mut self, usual: f64) -> Formula {
        use Stat::*;
        let stats = [
            AbilityPower,
            AttackDamage,
            Armor,
            Health,
            CurrentHealth,
            MissingHealth,
            CurrentHealthFraction,
            MissingHealthFraction,
            Mana,
            AttackSpeed,
            MoveSpeed,
            CritChance,
            CooldownMultiplier,
            DamageDealt,
        ];
        let scopes = [Scope::Total, Scope::Base, Scope::Bonus];
        let terms = (0..self.rng.below(3)).map(|_| Term {
            coef: self.number(0.3),
            stat: self.one(&stats),
            scope: self.one(&scopes),
            target: self.yes(),
            times: self.yes().then_some((Stat::Lethality, Scope::Total, true)),
        });
        let terms = terms.collect();
        Formula {
            flat: self.number(usual),
            per_level: self.number(1.0),
            per_stack: self.number(1.0),
            terms,
            floor: self.yes().then(|| self.number(10.0)),
            ceiling: self.yes().then(|| self.number(500.0)),
        }
    }

    pub fn strikes(&mut self) -> Vec<Strike> {
        let some = (0..self.rng.below(3)).map(|_| Strike {
            kind: self.kind(),
            damage: self.formula(60.0),
            crit: self.yes(),
        });
        some.collect()
    }

    pub fn crowd(&mut self) -> Crowd {
        Crowd {
            controls: self.controls(),
            slows: self.slows(),
        }
    }

    pub fn controls(&mut self) -> Vec<Control> {
        use ControlKind::*;
        let some = (0..self.rng.below(2)).map(|_| Control {
            kind: self.one(&[Stun, Airborne, Root, Silence, Disarm, Ground, Sleep]),
            seconds: self.number(1.0),
        });
        some.collect()
    }

    pub fn slows(&mut self) -> Vec<Slow> {
        let some = (0..self.rng.below(2)).map(|_| Slow {
            share: self.number(0.3),
            seconds: self.number(1.0),
        });
        some.collect()
    }

    pub fn bonus(&mut self) -> Bonus {
        Bonus {
            attack_damage: self.number(10.0),
            ability_power: self.number(10.0),
            attack_speed: self.number(0.1),
            armor: self.number(10.0),
            damage_share: self.number(0.05),
            move_speed: self.number(0.05),
            damage_reduction: self.number(0.05),
            health: self.number(100.0),
            armor_pen: self.number(0.05),
            crit_chance: self.number(0.1),
            omnivamp: self.number(0.05),
            ability_haste: self.number(10.0),
            tenacity: self.number(0.1),
            healing_received: self.number(0.1),
            ..Bonus::default()
        }
    }
}
