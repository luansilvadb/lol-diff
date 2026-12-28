//! Mechanics that change what one key does: they go into the ability itself.

use combat::{Aim, BoostStat as Fight, Channel, Delivery, Packet, PacketEffect, Recast, StateKind};
use gamedata::kit::{BoostStat, Kit, Mechanic, Slot, Stat, StatRef, Timing, Trigger};

use super::hits::{self, Way};
use super::keys::Key;
use super::{allies, beside, blows, boost, changed, control, cooldown, heals, kept, milestone, odds, pierce, theft, whom};
use crate::context::Ctx;
use crate::formula::{lower, number, own, scaled};
use crate::guess;
use crate::left_out::{LeftOut, Why};
use crate::words;

pub(super) fn extend(ctx: &Ctx, kit: &Kit, key: &Key, mechanic: &Mechanic, way: &Way, out: &mut combat::Ability) {
    use Mechanic as M;
    if key_of(mechanic) != Some(key.slot) {
        return;
    }
    let rank = key.rank;
    let from = format!("{:?}", key.slot);
    match mechanic {
        M::Recast { times, hits, .. } => {
            let packets = hits.iter().map(|hit| (hit.source.as_str(), hits::packet(ctx, hit, way, 1.0))).collect();
            out.recast = Some(Recast { times: *times, packets: whom::sent(ctx, kit, Some(key.slot), packets) });
        }
        M::Boomerang { .. } => {
            // Its hits are what each weapon thrown does, counted there.
            let thrown = |delivery| matches!(delivery, Delivery::NextAttacks { .. } | Delivery::OnAttacks { .. });
            out.packets.retain(|p| !(matches!(p.effect, PacketEffect::Damage(_)) && thrown(p.delivery)));
        }
        M::RapidFire { per_second, seconds, on_hit_share, replaces_attacks, total, .. } => {
            let shots = total.as_ref().map(|total| number(ctx, total, rank) / seconds.max(0.1));
            channel(out, shots.unwrap_or(*per_second), *seconds, *on_hit_share, *replaces_attacks);
        }
        M::Transform { boosts, attack_range, .. } => {
            let seconds = way.seconds.unwrap_or(guess::TRANSFORMED_SECONDS);
            let before = out.packets.len();
            for raised in boosts {
                let lasts = boost::seconds(ctx, raised.duration.as_ref(), rank, seconds);
                out.packets.extend(boost::timed(ctx, &from, raised, rank, lasts));
            }
            if let Some(range) = attack_range {
                let effect = PacketEffect::Boost { stat: Fight::AttackRange, seconds };
                out.packets.push(boost::packet(effect, combat::Formula::flat(*range), Aim::Caster));
            }
            if changed::swaps(kit, key.slot) {
                for packet in &mut out.packets[before..] {
                    packet.amount = scaled(std::mem::take(&mut packet.amount), changed::share(kit));
                }
            }
        }
        M::Steal { stats, share, seconds, .. } => {
            let seconds = seconds.unwrap_or(guess::TRANSFORMED_SECONDS);
            out.packets.extend(stats.iter().flat_map(|stat| stolen(*stat, *share, seconds)));
        }
        M::CostGrows { factor, step, most, seconds, .. } => {
            out.growth = Some(super::price::grows(ctx, (*factor, *step), *most, *seconds));
        }
        M::During { on, hits, controls, boosts, states, .. } => {
            let seconds = Some(way.seconds.unwrap_or(guess::LASTING_SECONDS));
            let lasts = Way { seconds, given: seconds, attacks: None, ..*way };
            if on.contains(&Trigger::Attack) {
                // Whatever the timing inside, it happens on the attacks made meanwhile.
                let each = hits.iter().map(|hit| gamedata::kit::Hit { timing: Timing::PerAttack, ..hit.clone() });
                out.packets.extend(each.map(|hit| hits::packet(ctx, &hit, &lasts, 1.0)));
            }
            control::held(ctx, &from, controls, rank).join(out);
            for raised in boosts {
                let seconds = boost::seconds(ctx, raised.duration.as_ref(), rank, lasts.seconds.unwrap_or(0.0));
                out.packets.extend(boost::timed(ctx, &from, raised, rank, seconds));
            }
            out.packets.extend(states.iter().filter_map(|s| boost::state(ctx, &from, s, rank, lasts.seconds)));
        }
        M::Weaken { seconds, boosts, with, .. } if with.is_none_or(|key| ctx.who.rank(key) > 0) => {
            let seconds = number(ctx, seconds, rank);
            out.packets.extend(boosts.iter().filter_map(|b| boost::taken(ctx, &from, b, rank, seconds)));
        }
        M::KeepsDamage { .. } | M::Banks { .. } => kept::put(ctx, &from, key, mechanic, out),
        M::Spreads { .. } => beside::put(ctx, key, mechanic, way, out),
        M::OnHitShare { .. } => out.on_hit = blows::shares(ctx, kit, key.sheet, rank),
        M::Cleanse { only_slows, .. } => {
            let effect = if *only_slows {
                PacketEffect::Boost { stat: Fight::SlowResist, seconds: 1.0 }
            } else {
                PacketEffect::Cleanse { airborne: false }
            };
            let lifted = boost::packet(effect, combat::Formula::flat(1.0), Aim::Caster);
            out.packets.extend(allies::cleanse(ctx, &from, key.sheet, lifted));
        }
        M::EnemyStasis { seconds, .. } => {
            let state = PacketEffect::State { kind: StateKind::Stasis, seconds: number(ctx, seconds, rank) };
            out.packets.push(boost::packet(state, combat::Formula::default(), Aim::Enemy));
        }
        M::Isolates { seconds, .. } => {
            let alone = PacketEffect::Isolate { seconds: number(ctx, seconds, rank) };
            out.packets.push(boost::packet(alone, combat::Formula::default(), Aim::Enemy));
        }
        M::Shatters { needs, .. } => {
            let share = needs.map_or(1.0, odds::often);
            if share < 1.0 {
                ctx.note(|| LeftOut::new(from.clone(), "how often Shatter", Why::Guessed, share));
            }
            let effect = PacketEffect::Shatter { share };
            out.packets.push(boost::packet(effect, combat::Formula::default(), Aim::Enemy));
        }
        M::BlocksFirst { seconds, .. } => {
            let state = PacketEffect::State { kind: StateKind::SpellShield, seconds: number(ctx, seconds, rank) };
            out.packets.push(boost::packet(state, combat::Formula::default(), Aim::Caster));
        }
        M::SpendsCharges { .. } => {
            // What the sheet gives for each charge is already counted for all of them.
            let by_charge = key.sheet.hits.iter().any(|hit| hit.timing == Timing::PerStack);
            let held = if by_charge { 1 } else { cooldown::held(key.sheet, rank).unwrap_or(1).max(1) };
            let damages = |packet: &&mut Packet| matches!(packet.effect, PacketEffect::Damage(_) | PacketEffect::Heal);
            for packet in out.packets.iter_mut().filter(damages) {
                packet.amount = scaled(std::mem::take(&mut packet.amount), f64::from(held));
            }
        }
        M::Drain { seconds, share, .. } => {
            let seconds = boost::seconds(ctx, seconds.as_ref(), rank, way.seconds.unwrap_or(guess::LASTING_SECONDS));
            let effect = PacketEffect::Boost { stat: Fight::Omnivamp, seconds };
            out.packets.push(boost::packet(effect, lower(ctx, share, rank), Aim::Caster));
        }
        M::Hijack { per_attack_damage, per_bonus_attack_damage, .. } => {
            theft::hijack(*per_attack_damage, *per_bonus_attack_damage, out);
        }
        M::GivesBack { .. } => out.gives_back = heals::gives_back(ctx, mechanic, rank),
        M::Pierces { armor, .. } => pierce::through(ctx, &from, armor, rank, out),
        M::Milestone { .. } => milestone::on_key(ctx, kit, mechanic, way, out),
        M::Evolves { .. } => milestone::evolved(ctx, mechanic, way, out),
        _ => {}
    }
}

/// The key whose ability a mechanic changes: `extend` does nothing with one that is not here.
fn key_of(mechanic: &Mechanic) -> Option<Slot> {
    use Mechanic as M;
    match mechanic {
        M::Recast { slot, .. }
        | M::Boomerang { slot, .. }
        | M::RapidFire { slot, .. }
        | M::Steal { slot, .. }
        | M::CostGrows { slot, .. }
        | M::During { slot, .. }
        | M::Weaken { slot, .. }
        | M::KeepsDamage { slot, .. }
        | M::Banks { slot, .. }
        | M::GivesBack { slot, .. }
        | M::OnHitShare { slot, .. }
        | M::Cleanse { slot, .. }
        | M::EnemyStasis { slot, .. }
        | M::Isolates { slot, .. }
        | M::Shatters { slot, .. }
        | M::BlocksFirst { slot, .. }
        | M::SpendsCharges { slot, .. }
        | M::Hijack { slot, .. }
        | M::Pierces { slot, .. }
        | M::Evolves { slot, .. } => Some(*slot),
        M::Transform { slot, .. } | M::Drain { slot, .. } | M::Milestone { slot, .. } => *slot,
        M::Spreads { .. } => beside::key_of(mechanic),
        _ => None,
    }
}

/// Turns what lands into one shot of a stream.
fn channel(out: &mut combat::Ability, per_second: f64, seconds: f64, on_hit: f64, replaces_attacks: bool) {
    for packet in &mut out.packets {
        if matches!(packet.effect, PacketEffect::Damage(_)) {
            packet.delivery = Delivery::Instant;
        }
    }
    out.channel = Some(Channel { seconds, per_second, on_hit, replaces_attacks });
    out.on_hit = 0.0;
}

/// A share of a stat of the target, taken from it and given to the champion.
fn stolen(stat: BoostStat, share: f64, seconds: f64) -> Vec<Packet> {
    let Some(to) = words::boost(stat) else { return Vec::new() };
    let (of, fraction) = match stat {
        BoostStat::AttackDamage => (Stat::AttackDamage, false),
        BoostStat::AbilityPower => (Stat::AbilityPower, false),
        BoostStat::Armor => (Stat::Armor, false),
        BoostStat::MagicResist => (Stat::MagicResist, false),
        BoostStat::Health => (Stat::Health, false),
        // Boosts of attack speed are shares already.
        _ => (Stat::AttackSpeed, true),
    };
    let amount = |target: bool| {
        if fraction {
            return combat::Formula::flat(share);
        }
        // The simulator gives the champion what its own stats say, so an ordinary enemy is read.
        let ordinary = own(&crate::context::ordinary(), &StatRef { stat: of, scope: Default::default(), target });
        combat::Formula::flat(share * ordinary)
    };
    let effect = PacketEffect::Boost { stat: to, seconds };
    vec![boost::packet(effect, amount(true), Aim::Enemy), boost::packet(effect, amount(false), Aim::Caster)]
}
