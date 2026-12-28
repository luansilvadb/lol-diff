//! Puts everything a packet can do besides damaging enemies into a parcel.

use super::amount::Amount;
use super::modifier::{Mod, ModStat};
use super::parcel::{Guard, Parcel};
use super::payload::Hit;
use super::sanitize::number;
use crate::input::{PacketEffect, Resist};
use crate::sim::constants::HORIZON;

pub(crate) struct Giving<'a> {
    pub mods: &'a mut Vec<Mod>,
    pub times: f64,
    /// `Hit::crit` of the damage it puts on enemies.
    pub crit: f64,
    /// Seconds that go by for each one spent fighting: what is given runs out by the clock, but for
    /// what takes damage off, which is for someone being hit there and then.
    pub stretch: f64,
}

impl Giving<'_> {
    /// `sign` is -1 on an enemy: a boost aimed at one takes the stat away.
    pub fn give(&mut self, parcel: &mut Parcel, effect: PacketEffect, amount: Amount, sign: f64) {
        let times = self.times;
        let stretch = self.stretch;
        let lasting = |seconds: f64| number(seconds, 0.05, 60.0) / stretch;
        match effect {
            PacketEffect::Damage(kind) => parcel.costs.push(Hit {
                kind: kind as usize,
                amount: amount.scaled(times),
                crit: 0.0,
            }),
            PacketEffect::Heal => add(&mut parcel.heal, amount.scaled(times)),
            PacketEffect::Shield {
                seconds,
                magic_only,
            } => {
                let seconds = number(seconds, 0.25, 60.0);
                parcel
                    .shields
                    .push((amount.scaled(times), seconds, magic_only));
            }
            PacketEffect::Boost { stat, seconds } => {
                self.modifier(parcel, ModStat::Stat(stat), amount, seconds, sign);
            }
            PacketEffect::Reduction { stat, seconds } => {
                let stat = match stat {
                    Resist::Armor => ModStat::ArmorCut,
                    Resist::MagicResist => ModStat::MagicCut,
                };
                self.modifier(parcel, stat, amount, seconds, 1.0);
            }
            PacketEffect::Strip { stat, seconds } => {
                let stat = match stat {
                    Resist::Armor => ModStat::ArmorStrip,
                    Resist::MagicResist => ModStat::MagicStrip,
                };
                self.modifier(parcel, stat, amount, seconds, 1.0);
            }
            PacketEffect::ShieldBreak { seconds } => {
                self.modifier(parcel, ModStat::ShieldBreak, amount, seconds, 1.0);
            }
            PacketEffect::State { kind, seconds } => parcel.states.push((kind, lasting(seconds))),
            PacketEffect::Cleanse { airborne } => {
                parcel.cleanse = Some(airborne || parcel.cleanse == Some(true));
            }
            PacketEffect::Wound { seconds } => parcel.wound = parcel.wound.max(lasting(seconds)),
            PacketEffect::Mana => add(&mut parcel.mana, amount.scaled(times)),
            PacketEffect::Refund { abilities, share } => {
                parcel
                    .refunds
                    .push((abilities, share, amount.scaled(times)));
            }
            // Handled by the caller: it is damage on whom the attacks hit.
            PacketEffect::Crit { .. } => {}
            PacketEffect::Retreat => add(&mut parcel.retreat, amount.scaled(times)),
            PacketEffect::Pull => add(&mut parcel.pull, amount.scaled(times)),
            PacketEffect::Push => add(&mut parcel.push, amount.scaled(times)),
            PacketEffect::Isolate { seconds } => {
                parcel.isolates = parcel.isolates.max(lasting(seconds));
            }
            PacketEffect::Shatter { share } => parcel.shatters = parcel.shatters.max(number(share, 0.0, 1.0)),
            PacketEffect::ClearDeferred => parcel.clear_deferred = true,
            PacketEffect::Tag { tag, seconds } => {
                self.modifier(parcel, ModStat::Tag(tag), amount, seconds, 1.0);
            }
            PacketEffect::Guard {
                hits,
                seconds,
                at_most,
            } => parcel.guards.push(Guard {
                hits: number(hits, 0.0, 100.0) * times,
                seconds: number(seconds, 0.05, 60.0),
                less: amount,
                at_most: number(at_most, 0.0, 1.0),
            }),
        }
    }

    fn modifier(
        &mut self,
        parcel: &mut Parcel,
        stat: ModStat,
        value: Amount,
        seconds: f64,
        sign: f64,
    ) {
        let id = self.mods.len().min(usize::from(u16::MAX)) as u16;
        parcel.mods.push(id);
        self.mods.push(Mod {
            stat,
            value,
            seconds: number(seconds, 0.05, 120.0) / self.stretch,
            whole: seconds >= HORIZON,
            sign,
            shared: None,
            pooled: false,
        });
    }
}

fn add(slot: &mut Option<Box<Amount>>, amount: Amount) {
    match slot {
        Some(held) => held.add(&amount, 1.0),
        None => *slot = Some(Box::new(amount)),
    }
}
