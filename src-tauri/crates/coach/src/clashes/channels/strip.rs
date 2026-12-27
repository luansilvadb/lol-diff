//! A fighter with one of the ways it matters taken away, the rest of it as it was.

use combat::{
    Ability, Aim, AllyPick, BoostStat, Fighter, Formula, Packet, PacketEffect, Shape, Stat,
    StateKind,
};

use super::strip_effects::{effect, is_all};
use super::Channel;

/// Walking speed of everyone where speed tells nobody apart: about what they all have.
const SAME_PACE: f64 = 345.0;
/// Range at which everybody reaches everybody.
const SAME_RANGE: f64 = 1000.0;

/// `fighter` without what it does by this channel. `alone`: with no ally on its side, what it does
/// for one is done for itself.
pub fn without(fighter: &Fighter, channel: Channel, alone: bool) -> Fighter {
    let mut out = fighter.clone();
    if alone && matches!(channel, Channel::AllyAid | Channel::AllyBoost) {
        return out;
    }
    stats(&mut out, channel);
    for one in &mut out.abilities {
        ability(one, channel);
    }
    out.effects.retain(|one| !is_all(one, channel));
    for one in &mut out.effects {
        effect(one, channel);
    }
    out
}

fn stats(fighter: &mut Fighter, channel: Channel) {
    let stats = &mut fighter.stats;
    match channel {
        Channel::SelfHeal => {
            (stats.life_steal, stats.omnivamp, stats.health_per_5) = (0.0, 0.0, 0.0);
        }
        Channel::Speed => stats.move_speed = SAME_PACE,
        Channel::Range => stats.attack_range = SAME_RANGE,
        Channel::Shred => {
            (stats.lethality, stats.armor_pen) = (0.0, 0.0);
            (stats.magic_pen, stats.magic_pen_flat) = (0.0, 0.0);
        }
        _ => {}
    }
}

pub(super) fn ability(one: &mut Ability, channel: Channel) {
    match channel {
        Channel::Area => {
            // What people walk out of for being an area is walked out of all the same.
            if let Shape::Area { .. } = one.shape {
                one.aimed |= one.lands_after > 0.0;
                one.shape = Shape::Single;
            }
            if one.shape == Shape::Everyone {
                one.shape = Shape::Single;
            }
            // Nothing of it is for the one enemy left.
            if let Shape::Beside { .. } = one.shape {
                one.packets.clear();
                one.controls.clear();
                one.slows.clear();
            }
        }
        Channel::OnHit => {
            one.on_hit = 0.0;
            if let Some(channel) = &mut one.channel {
                channel.on_hit = 0.0;
            }
        }
        Channel::Slow => one.slows.clear(),
        Channel::Control => one.controls.clear(),
        Channel::Speed => one.dash = 0.0,
        Channel::Range => one.range = one.range.max(SAME_RANGE),
        _ => {}
    }
    packets(&mut one.packets, channel);
    if let Some(recast) = &mut one.recast {
        packets(&mut recast.packets, channel);
    }
}

fn packets(all: &mut Vec<Packet>, channel: Channel) {
    all.retain_mut(|one| packet(one, channel));
}

/// Changes a packet; false for one that goes with the channel.
fn packet(one: &mut Packet, channel: Channel) -> bool {
    let own = one.aim == Aim::Caster;
    let ally = matches!(one.aim, Aim::Ally(_));
    match (channel, one.effect) {
        (Channel::Area, _) => match one.aim {
            Aim::Splash { .. } => return false,
            Aim::Around { .. } => one.aim = Aim::Enemy,
            _ => {}
        },
        (Channel::SelfHeal, PacketEffect::Heal) => return !own,
        (Channel::SelfHeal, PacketEffect::Boost { stat, .. }) => {
            return !matches!(stat, BoostStat::LifeSteal | BoostStat::Omnivamp);
        }
        (Channel::SelfShield, PacketEffect::Shield { .. }) => return !own,
        (Channel::AllyAid, PacketEffect::Heal | PacketEffect::Shield { .. })
        | (Channel::AllyBoost, PacketEffect::Boost { .. })
            if ally =>
        {
            // Whoever does it for all of them does it for itself too.
            let all = one.aim == Aim::Ally(AllyPick::All);
            one.aim = Aim::Caster;
            return all;
        }
        (Channel::Speed, PacketEffect::Retreat) => return false,
        (Channel::Speed, PacketEffect::Boost { stat, .. }) => {
            return !matches!(stat, BoostStat::MoveSpeed | BoostStat::FlatMoveSpeed);
        }
        (Channel::Shred, PacketEffect::Reduction { .. } | PacketEffect::Strip { .. }) => {
            return false;
        }
        (
            Channel::Control,
            PacketEffect::Pull | PacketEffect::Push | PacketEffect::Isolate { .. },
        ) => return false,
        (Channel::Control, PacketEffect::State { .. }) => return one.aim != Aim::Enemy,
        (Channel::Execute, PacketEffect::Damage(_)) => formula(&mut one.amount),
        (Channel::Untouched, PacketEffect::State { kind, .. }) => return !keeps_up(kind),
        _ => {}
    }
    true
}

fn keeps_up(kind: StateKind) -> bool {
    !matches!(kind, StateKind::CcImmune | StateKind::Invisible)
}

/// Drops what follows the health of whom it lands on.
pub(super) fn formula(amount: &mut Formula) {
    let of_health = |stat: Stat| {
        matches!(
            stat,
            Stat::Health
                | Stat::CurrentHealth
                | Stat::MissingHealth
                | Stat::CurrentHealthFraction
                | Stat::MissingHealthFraction
        )
    };
    amount.terms.retain(|term| {
        let other = term
            .times
            .is_some_and(|(stat, _, target)| target && of_health(stat));
        !(term.target && of_health(term.stat) || other)
    });
}
