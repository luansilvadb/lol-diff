//! How the acceptance criteria are measured: many drawn fights in the three scenes.

use combat::{
    simulate_with_steps, Aim, DamageType, Effect, Fighter, Formula, PacketEffect, Scene, Scope,
    Stat, Strike,
};

use super::margin;
use super::nudges::{Change, NUDGES};
use super::random::team;
use super::rng::Rng;

pub const SITUATIONS: [(Scene, usize); 4] = [
    (Scene::Lane, 1),
    (Scene::Encounter, 1),
    (Scene::Lane, 2),
    (Scene::TeamFight, 5),
];

pub type Match = (Vec<Fighter>, Vec<Fighter>);

pub fn matches(seed: u64, size: usize, count: usize) -> Vec<Match> {
    let mut rng = Rng::new(seed);
    (0..count)
        .map(|_| (team(&mut rng, size), team(&mut rng, size)))
        .collect()
}

/// Turns everything `team` deals into one type of damage, attacks included.
pub fn only(team: &mut [Fighter], wanted: DamageType) {
    for fighter in team {
        for ability in &mut fighter.abilities {
            let further = ability.recast.iter_mut().flat_map(|r| &mut r.packets);
            for packet in ability.packets.iter_mut().chain(further) {
                if let (PacketEffect::Damage(kind), Aim::Enemy) = (&mut packet.effect, packet.aim) {
                    *kind = wanted;
                }
            }
        }
        // Effects that carry their own damage types are dropped rather than rewritten one by one.
        fighter.effects.retain(|effect| {
            matches!(
                effect,
                Effect::Stacking { .. }
                    | Effect::Amplify { .. }
                    | Effect::Reduce { .. }
                    | Effect::Lifeline { .. }
                    | Effect::Stasis { .. }
                    | Effect::Speed { .. }
                    | Effect::Barrier { .. }
                    | Effect::Revive { .. }
            )
        });
        let attack = Formula::default().plus(Stat::AttackDamage, Scope::Total, 1.0);
        fighter.effects.push(Effect::AttackIs {
            hits: vec![Strike::new(wanted, attack)],
        });
    }
}

/// How much each match's margin moves with `change` on my first fighter.
pub fn changes(scene: Scene, set: &[Match], change: Change) -> Vec<f64> {
    set.iter()
        .map(|(mine, theirs)| {
            let mut bought = mine.clone();
            (change.1)(&mut bought[0].stats);
            margin(scene, &bought, theirs) - margin(scene, mine, theirs)
        })
        .collect()
}

/// Sorted sizes of the margin's moves under every 1% nudge.
pub fn nudged(scene: Scene, set: &[Match]) -> Vec<f64> {
    let mut all: Vec<f64> = NUDGES
        .iter()
        .flat_map(|nudge| changes(scene, set, *nudge))
        .map(f64::abs)
        .collect();
    all.sort_by(f64::total_cmp);
    all
}

/// Share of the sorted `values` above `limit`.
pub fn above(values: &[f64], limit: f64) -> f64 {
    values.iter().filter(|v| **v > limit).count() as f64 / values.len() as f64
}

pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    sorted[(q * (sorted.len() - 1) as f64) as usize]
}

/// The error of the gain of a purchase against steps `fine` times as long: the sorted errors and
/// the share of gains worth telling apart whose sign comes out wrong.
pub fn grid_error(scene: Scene, set: &[Match], fine: f64) -> (Vec<f64>, f64) {
    let (mut errors, mut flipped, mut counted) = (Vec::new(), 0, 0);
    for (mine, theirs) in set {
        let mut bought = mine.clone();
        bought[0].stats.bonus_attack_damage += 40.0;
        bought[0].stats.health += 300.0;
        let at = |team: &[Fighter], scale: f64| {
            simulate_with_steps(scene, team, theirs, scale).map_or(f64::NAN, |o| o.margin)
        };
        let gain = at(&bought, 1.0) - at(mine, 1.0);
        let truly = at(&bought, fine) - at(mine, fine);
        errors.push((gain - truly).abs());
        if truly.abs() > 0.1 {
            counted += 1;
            flipped += usize::from(gain * truly < 0.0);
        }
    }
    errors.sort_by(f64::total_cmp);
    (errors, flipped as f64 / f64::from(counted.max(1)))
}
