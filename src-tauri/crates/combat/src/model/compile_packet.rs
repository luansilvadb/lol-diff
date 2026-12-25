//! Adds one packet of an ability to the compiled cast.

use super::amount::Amount;
use super::cast::{Aid, Cast, Hit, Mod, ModStat};
use super::lower::Against;
use super::sanitize::number;
use crate::input::{Aim, BoostStat, Delivery, Packet, PacketEffect, Resist};

/// What packets need besides the cast: the user, the fight's modifiers and how many times they land.
pub(crate) struct Adding<'a> {
    pub ctx: &'a Against<'a>,
    pub mods: &'a mut Vec<Mod>,
    pub times: f64,
}

impl Adding<'_> {
    fn modifier(&mut self, stat: ModStat, value: Amount, seconds: f64) -> u16 {
        self.mods.push(Mod {
            stat,
            value,
            seconds: number(seconds, 0.05, 120.0),
        });
        (self.mods.len() - 1) as u16
    }

    pub fn add(&mut self, cast: &mut Cast, packet: &Packet) {
        let stats = self.ctx.own();
        let critical = if packet.crit {
            1.0 + stats.crit_chance * (stats.crit_damage - 1.0)
        } else {
            1.0
        };
        let amount = self
            .ctx
            .amount(&packet.amount)
            .scaled(self.times * critical);
        match (packet.effect, packet.aim) {
            (PacketEffect::Damage(kind), Aim::Enemy) => {
                let hit = Hit {
                    kind: kind as usize,
                    amount,
                };
                match packet.delivery {
                    Delivery::Instant => cast.strikes.push(hit),
                    Delivery::OverTime { seconds } => {
                        cast.over_time.push(hit);
                        cast.over_seconds = cast.over_seconds.max(number(seconds, 0.25, 60.0));
                    }
                    Delivery::NextAttacks { attacks } => {
                        cast.empowers.push(hit);
                        cast.attacks = cast.attacks.max(number(attacks, 0.0, 100.0));
                    }
                }
            }
            (PacketEffect::Reduction { stat, seconds }, Aim::Enemy) => {
                let stat = match stat {
                    Resist::Armor => ModStat::ArmorCut,
                    Resist::MagicResist => ModStat::MagicCut,
                };
                let id = self.modifier(stat, amount, seconds);
                cast.foe_mods.push(id);
            }
            // Damage on the caster's side and aid to the enemy are not part of the model.
            (_, Aim::Enemy) => {}
            (effect, Aim::Caster) => {
                let mut aid = std::mem::take(&mut cast.self_aid);
                self.give(&mut aid, effect, amount);
                cast.self_aid = aid;
            }
            (effect, Aim::Ally(pick)) => {
                let mut aid = std::mem::take(&mut cast.ally_aid);
                self.give(&mut aid, effect, amount);
                cast.ally_aid = aid;
                cast.pick = Some(pick);
            }
        }
    }

    fn give(&mut self, aid: &mut Aid, effect: PacketEffect, amount: Amount) {
        match effect {
            PacketEffect::Heal => match &mut aid.heal {
                Some(heal) => heal.add(&amount, 1.0),
                None => aid.heal = Some(amount),
            },
            PacketEffect::Shield {
                seconds,
                magic_only,
            } => aid
                .shields
                .push((amount, number(seconds, 0.25, 60.0), magic_only)),
            PacketEffect::Boost { stat, seconds } => {
                let stat = match stat {
                    BoostStat::AttackDamage => ModStat::AttackDamage,
                    BoostStat::AbilityPower => ModStat::AbilityPower,
                    BoostStat::AttackSpeed => ModStat::AttackSpeed,
                    BoostStat::MoveSpeed => ModStat::MoveSpeed,
                    BoostStat::Armor => ModStat::Armor,
                    BoostStat::MagicResist => ModStat::MagicResist,
                    BoostStat::DamageReduction => ModStat::Reduction,
                    BoostStat::Damage => ModStat::Damage,
                    BoostStat::AttackRange => ModStat::Range,
                };
                let id = self.modifier(stat, amount, seconds);
                aid.mods.push(id);
            }
            PacketEffect::State { kind, seconds } => {
                aid.states.push((kind, number(seconds, 0.05, 60.0)));
            }
            PacketEffect::Damage(_) | PacketEffect::Reduction { .. } => {}
        }
    }
}
