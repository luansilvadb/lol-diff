//! The abilities of a hostile fighter.

use combat::*;

use super::hostile::Hostile;

impl Hostile {
    fn packet(&mut self) -> Packet {
        use BoostStat as To;
        use PacketEffect::*;
        use StateKind::*;
        let seconds = self.number(3.0);
        let stats = [
            To::AttackDamage,
            To::AttackSpeed,
            To::MoveSpeed,
            To::Armor,
            To::DamageReduction,
            To::Health,
            To::CritDamage,
            To::AbilityHaste,
            To::HealingReceived,
        ];
        let kinds = [
            Invulnerable,
            Untargetable,
            Undying,
            Stasis,
            Evasive,
            Walled,
            Shrouded,
        ];
        let effects = [
            Damage(self.kind()),
            Damage(self.kind()),
            Heal,
            Shield {
                seconds,
                magic_only: self.yes(),
            },
            Boost {
                stat: self.one(&stats),
                seconds,
            },
            Reduction {
                stat: Resist::Armor,
                seconds,
            },
            State {
                kind: self.one(&kinds),
                seconds,
            },
            Cleanse {
                airborne: self.yes(),
            },
            Wound { seconds },
            Strip {
                stat: Resist::MagicResist,
                seconds,
            },
            ShieldBreak { seconds },
            Pull,
            Push,
            Isolate { seconds },
            Shatter { share: 1.0 },
            Mana,
            Refund {
                abilities: self.mask(),
                share: self.yes(),
            },
            Crit {
                true_bonus: self.number(0.2),
            },
            Retreat,
            ClearDeferred,
            PacketEffect::Tag {
                tag: self.tag(),
                seconds,
            },
            Guard {
                hits: self.number(3.0),
                seconds,
                at_most: self.number(0.5),
            },
        ];
        let aims = [
            Aim::Enemy,
            Aim::Enemy,
            Aim::Caster,
            Aim::Ally(self.pick()),
            Aim::Around {
                radius: self.number(300.0),
            },
            Aim::Splash {
                targets: self.number(2.0),
            },
        ];
        let deliveries = [
            Delivery::Instant,
            Delivery::OverTime { seconds },
            Delivery::NextAttacks {
                attacks: self.number(2.0),
            },
            Delivery::OnAttacks { seconds },
        ];
        Packet {
            effect: self.one(&effects),
            amount: self.formula(100.0),
            delivery: self.one(&deliveries),
            aim: self.one(&aims),
            crit: self.yes(),
        }
    }

    fn packets(&mut self) -> Vec<Packet> {
        (0..self.rng.below(4)).map(|_| self.packet()).collect()
    }

    pub fn ability(&mut self) -> Ability {
        let targets = self.number(3.0);
        Ability {
            cooldown: self.number(6.0),
            charges: self.small(),
            charge_wait: self.number(1.0),
            mana_cost: self.number(40.0),
            mana_first: self.number(40.0),
            growth: self.yes().then(|| Growth {
                factor: self.number(2.0),
                step: self.number(40.0),
                most: self.number(4.0),
                lasts: self.number(8.0),
                ceiling: self.number(200.0),
            }),
            cast_time: self.number(0.4),
            range: self.number(700.0),
            projectile_speed: self.number(1500.0),
            shape: self.one(&[
                Shape::Single,
                Shape::Area { targets },
                Shape::Everyone,
                Shape::Beside { targets },
            ]),
            packets: self.packets(),
            controls: self.controls(),
            slows: self.slows(),
            held: self.number(1.0),
            rooted: self.number(2.0),
            dash: self.number(300.0),
            dash_needs_enemy: self.yes(),
            on_hit: self.number(0.5),
            resets_attack: self.yes(),
            recast: self.yes().then(|| Recast {
                times: self.small(),
                packets: self.packets(),
            }),
            channel: self.yes().then(|| Channel {
                seconds: self.number(2.0),
                per_second: self.number(2.0),
                on_hit: self.number(0.3),
                replaces_attacks: self.yes(),
            }),
            aimed: self.yes(),
            heals_on_hit: self.yes(),
            width: self.number(120.0),
            lands_after: self.number(0.5),
            shared: self.yes().then(|| Shared {
                group: 1,
                seconds: self.number(4.0),
                share: self.number(0.5),
            }),
            needs: self.rng.chance(0.2).then(|| self.tag()),
            waits_with: self.rng.chance(0.3).then_some(1),
            per_target: self.yes(),
            theft: self.one(&[
                Theft::None,
                Theft::Takeable,
                Theft::Hijack {
                    per_attack_damage: 0.6,
                    per_bonus_attack_damage: 0.4,
                },
            ]),
            life_steal: self.number(1.0),
            gives_back: self.yes().then(|| GivesBack {
                seconds: self.number(2.0),
                first: self.number(0.8),
                first_seconds: self.number(0.5),
                share: self.number(0.3),
                most: self.number(200.0),
                back: self.number(1.0),
            }),
            channeled: Channeled {
                after: self.number(1.0),
                stands: self.yes(),
                breaks: self.yes(),
                tethers: self.yes(),
                at_end: false,
            },
        }
    }
}
