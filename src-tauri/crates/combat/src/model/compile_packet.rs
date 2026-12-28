//! Adds one packet to the compiled payload of an ability or of a triggered effect.

use super::amount::{Amount, Live};
use super::compile_give::Giving;
use super::lower::Against;
use super::modifier::Mod;
use super::payload::{critical_share, Bundle, Hit, Kept, Payload, Reach};
use super::sanitize::number;
use crate::input::{Aim, AllyPick, DamageType, Delivery, Packet, PacketEffect, Stats};

/// What packets need besides the payload: the user, the fight's modifiers and how many times they
/// land.
pub(crate) struct Adding<'a> {
    pub ctx: &'a Against<'a>,
    pub mods: &'a mut Vec<Mod>,
    pub times: f64,
    /// Which allies the payload's friendly packets go to: the last one asked for.
    pub pick: Option<AllyPick>,
}

impl<'a> Adding<'a> {
    pub fn new(ctx: &'a Against<'a>, mods: &'a mut Vec<Mod>) -> Self {
        Self {
            ctx,
            mods,
            times: 1.0,
            pick: None,
        }
    }

    pub fn add(&mut self, payload: &mut Payload, packet: &Packet) {
        let stats = self.ctx.own();
        let critical = if packet.crit {
            1.0 + stats.crit_chance * (stats.crit_damage - 1.0)
        } else {
            1.0
        };
        let amount = self.ctx.amount(&packet.amount).scaled(critical);
        let bundle = bundle(payload, packet.delivery, self.ctx);
        let times = self.times;
        if let PacketEffect::Crit { true_bonus } = packet.effect {
            // Who the attacks hit takes it, whatever the packet is aimed at.
            let true_bonus = number(true_bonus, 0.0, 10.0);
            let share = amount.scaled(times);
            bundle
                .damage
                .extend(critical_hits(stats, &share, true_bonus));
            return;
        }
        let reach = match packet.aim {
            Aim::Around { radius } => Some(Reach::Around(number(radius, 0.0, 5000.0))),
            Aim::Splash { targets } => Some(Reach::Splash(number(targets, 0.0, 5.0))),
            _ => None,
        };
        let mut giving = Giving {
            mods: self.mods,
            times,
            crit: if packet.crit {
                critical_share(stats.crit_chance, stats.crit_damage, stats.even_crits)
            } else {
                0.0
            },
            stretch: self.ctx.stretch,
        };
        if let Some(reach) = reach {
            let wide = bundle.at(reach);
            giving.on_foe(&mut wide.damage, &mut wide.parcel, packet.effect, amount);
            return;
        }
        match packet.aim {
            Aim::Caster => {
                let own = bundle.own.get_or_insert_default();
                giving.give(own, packet.effect, amount, 1.0);
            }
            Aim::Ally(pick) => {
                self.pick = Some(pick);
                let ally = bundle.ally.get_or_insert_default();
                giving.give(ally, packet.effect, amount, 1.0);
            }
            _ => giving.on_foe(&mut bundle.damage, &mut bundle.foe, packet.effect, amount),
        }
    }
}

/// A critical strike is the damage it adds to the average attack; `share` is how much of the
/// whole critical strike a forced one deals: 80% of one that does twice an attack is 160% of it.
fn critical_hits(stats: &Stats, share: &Amount, true_bonus: f64) -> Vec<Hit> {
    let size = share.typical(&Live::default(), 0);
    let attack = stats.base_attack_damage + stats.bonus_attack_damage;
    let chance = stats.crit_chance;
    let strike = |kind: DamageType, per_point: f64, crit: f64| Hit {
        crit,
        kind: kind as usize,
        amount: Amount {
            base: per_point * attack,
            per_ad: per_point,
            ..Amount::default()
        },
    };
    // A cut takes off the whole of a forced strike, of which this hit is only what it adds.
    // Where a critical strike is no bigger than any attack, forcing one adds nothing.
    let forced = if stats.even_crits { 0.0 } else { (size * stats.crit_damage - 1.0).max(0.0) };
    let cut = if forced > 0.0 { 1.0 + 1.0 / forced } else { 0.0 };
    let mut hits = vec![strike(DamageType::Physical, forced * (1.0 - chance), cut)];
    if true_bonus > 0.0 {
        let landed = true_bonus * chance * stats.crit_damage;
        hits.push(strike(DamageType::True, landed, 0.0));
    }
    hits
}

/// Where a packet with this delivery waits.
fn bundle<'a>(payload: &'a mut Payload, delivery: Delivery, ctx: &Against) -> &'a mut Bundle {
    match delivery {
        Delivery::Instant => &mut payload.now,
        Delivery::OverTime { seconds } => {
            payload.over_seconds = payload.over_seconds.max(number(seconds, 0.25, 60.0));
            &mut payload.over
        }
        Delivery::NextAttacks { attacks } => {
            payload.attacks = payload.attacks.max(number(attacks, 0.0, 100.0));
            &mut payload.next
        }
        Delivery::OnAttacks { seconds } => {
            let seconds = ctx.felt(number(seconds, 0.25, 60.0));
            payload.lasting_seconds = payload.lasting_seconds.max(seconds);
            &mut payload.lasting
        }
    }
}

impl Giving<'_> {
    fn on_foe(
        &mut self,
        damage: &mut Vec<Hit>,
        parcel: &mut Kept,
        effect: PacketEffect,
        amount: Amount,
    ) {
        match effect {
            PacketEffect::Damage(kind) => damage.push(Hit {
                kind: kind as usize,
                amount: amount.scaled(self.times),
                crit: self.crit,
            }),
            effect => self.give(parcel.get_or_insert_default(), effect, amount, -1.0),
        }
    }
}
