//! How fast stacking items fill in a real match.

use gamedata::gear::{Growth, GrowthEvent};

use crate::lane::Lane;

/// Real players fill an item this many times slower than the game's perfect-play figure.
const SLACK: f64 = 2.2;
/// Deaths per minute of an average player, for stacks lost on death.
const DEATHS_PER_MINUTE: f64 = 0.15;
/// Procs a per-target cooldown really allows, per minute of a match.
const PROCS_PER_MINUTE: f64 = 1.2;
/// A bounded growth is told apart in this many steps, so equal states are asked about once.
const STEPS: f64 = 12.0;

/// Events per minute of an average player.
fn per_minute(event: GrowthEvent, lane: Lane) -> f64 {
    use GrowthEvent::*;
    let jungle = lane == Lane::Jungle;
    let farmer = !matches!(lane, Lane::Jungle | Lane::Support);
    match event {
        Attack => 30.0,
        AbilityHit | ChampionHit => 8.0,
        Takedown => 0.4,
        Kill => 0.17,
        Assist => 0.25,
        MinionKill if farmer => 6.0,
        MinionKill => 0.7,
        MinionDeathNearby => 8.0,
        MonsterKill if jungle => 3.5,
        MonsterKill => 0.2,
        LargeMonsterKill if jungle => 0.8,
        LargeMonsterKill => 0.05,
        EpicMonsterKill => 0.1,
        Second => 60.0,
        Minute => 1.0,
        Gold => 30.0,
    }
}

pub fn units_per_minute(growth: &Growth, lane: Lane) -> f64 {
    let by_events = |only_time: bool| -> f64 {
        growth
            .sources
            .iter()
            .filter(|s| !only_time || matches!(s.event, GrowthEvent::Second | GrowthEvent::Minute))
            .map(|s| s.units * per_minute(s.event, lane))
            .sum()
    };
    let timed = by_events(true);
    if timed > 0.0 {
        return timed;
    }
    match (growth.max, growth.seconds_to_max) {
        (Some(max), Some(perfect)) if perfect > 0.0 => max * 60.0 / (perfect * SLACK),
        _ if growth.per_target_cooldown.is_some() => PROCS_PER_MINUTE,
        _ => by_events(false),
    }
}

/// Units accumulated `minutes` after the item was acquired.
pub fn units_after(growth: &Growth, lane: Lane, minutes: f64) -> f64 {
    let rate = units_per_minute(growth, lane);
    let minutes = minutes.max(0.0);
    // With deaths taking the stacks away, they level off instead of piling up.
    let units = if growth.lost_on_death.is_some() {
        rate * (1.0 - (-DEATHS_PER_MINUTE * minutes).exp()) / DEATHS_PER_MINUTE
    } else {
        rate * minutes
    };
    growth.max.map_or(units, |max| units.min(max))
}

/// Minutes to fill it, where it can be filled and nothing is lost on the way.
pub(crate) fn minutes_to_full(growth: &Growth, lane: Lane) -> Option<f64> {
    let rate = units_per_minute(growth, lane);
    if growth.lost_on_death.is_some() || rate <= 0.0 {
        return None;
    }
    growth.max.map(|max| max / rate)
}

/// Rounded down to a step: an item is worth only what it has already piled up.
pub(crate) fn quantize(growth: &Growth, lane: Lane, units: f64) -> f64 {
    let step = match growth.max {
        Some(max) => max / STEPS,
        None => (units_per_minute(growth, lane) * 3.0).max(1.0),
    };
    if step <= 0.0 {
        return 0.0;
    }
    (units / step + 1e-9).floor() * step
}
