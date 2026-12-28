//! Builds every unit of a fight. Attributes come first, since formulas may read the others'.

use super::cast::{Cast, Trigger, Waits};
use super::compile_reach::{beside_holder, shroud};
use super::defense::Defense;
use super::lower::Against;
use super::modifier::Mod;
use super::offense::Offense;
use super::unit::{Built, Lingering, Unit};
use super::{
    aura, compile_cast, compile_effects, compile_rules, compile_waits, geometry, sanitize,
    sanitize_words, threat,
};
use crate::input::{Condition, Effect, Fighter, Stats};
use crate::outcome::Source;
use crate::sim::rhythm::Rhythm;

/// `teams` are already in the order the simulation uses, mine first. `stretch` is how many seconds go
/// by for each one that somebody spends fighting.
pub(crate) fn roster(teams: [&[&Fighter]; 2], rhythm: &Rhythm, stretch: f64) -> Built {
    let count = teams[0].len() + teams[1].len();
    let mut stats: Vec<Stats> = Vec::with_capacity(count);
    let mut shares = Vec::with_capacity(count);
    let mut reductions = Vec::with_capacity(count);
    for team in teams {
        for (k, fighter) in team.iter().enumerate() {
            let granted = aura::received(team, k);
            let own = sanitize::stats(&fighter.stats);
            stats.push(sanitize::stats(&aura::boosted(&own, &granted)));
            shares.push(sanitize::number(granted.damage_share, -0.95, 10.0));
            reductions.push(sanitize::number(granted.damage_reduction, -10.0, 1.0));
        }
    }
    let mut mods: Vec<Mod> = Vec::new();
    let split = teams[0].len();
    let units = teams[0]
        .iter()
        .chain(teams[1])
        .enumerate()
        .map(|(i, fighter)| {
            let ctx = Against {
                user: i,
                level: fighter.level.max(1),
                stats: &stats,
                stretch,
            };
            let (team, victim) = if i < split {
                (split, split)
            } else {
                (count - split, 0)
            };
            let mut built = unit(fighter, &ctx, shares[i], &mut mods, (team, victim, rhythm));
            built.defense.take_all *= 1.0 - reductions[i];
            built
        })
        .collect();
    Built::new(units, mods)
}

fn unit(
    fighter: &Fighter,
    ctx: &Against,
    damage_share: f64,
    mods: &mut Vec<Mod>,
    (team, victim, rhythm): (usize, usize, &Rhythm),
) -> Unit {
    let mut stats = *ctx.own();
    let stance = geometry::stance(&stats, team);
    let haste = stats.ability_haste;
    let mut casts: Vec<_> = fighter
        .abilities
        .iter()
        .enumerate()
        .map(|(index, ability)| {
            compile_cast::lower(ability, Source::Ability(index), ctx, mods, stance, haste)
        })
        .collect();
    let mut offense = Offense::default();
    let mut defense = Defense::default();
    let mut waiting: Vec<(u32, usize)> = Vec::new();
    let keyed = casts.len();
    for (source, effect) in fighter.effects.iter().enumerate() {
        let source = source.min(usize::from(u8::MAX)) as u8;
        compile_effects::lower(effect, source, ctx, &mut offense, &mut defense);
    }
    for (source, effect) in fighter.effects.iter().enumerate() {
        match effect {
            Effect::Rule(rule) => {
                let out = (&mut offense, &mut defense);
                compile_rules::lower(rule, ctx, &mut casts, out.0, out.1, &mut stats);
            }
            Effect::Triggered { on, when, does } => {
                let by = Source::Effect(source);
                let mut cast = compile_cast::lower(does, by, ctx, mods, stance, 0.0);
                // What goes off by itself has conditions for what a key waits for.
                let needs = cast.needs.take().map(|tag| Condition::Tagged { tag });
                let when = when.iter().map(|when| sanitize_words::condition(*when));
                let when: Vec<Condition> = when.chain(needs).collect();
                if let Some(allies) = &mut cast.pick {
                    beside_holder(allies, &when);
                }
                let uncapped = sanitize::positive(does.cooldown) <= 0.0;
                let mut clock = casts.len();
                if let Some(group) = does.waits_with.filter(|_| !uncapped) {
                    match waiting.iter().find(|(other, _)| *other == group) {
                        Some(&(_, first)) => clock = first,
                        None => waiting.push((group, clock)),
                    }
                }
                cast.trigger = Some(Trigger {
                    event: sanitize_words::event(*on),
                    when,
                    uncapped,
                    clock,
                    per_target: does.per_target && !uncapped,
                });
                casts.push(cast);
            }
            _ => {}
        }
    }
    compile_waits::seek(&mut casts, keyed);
    // Needing that much less health is the same as that ability hitting harder.
    for effect in &fighter.effects {
        if let Effect::Execute {
            below,
            ability: Some(index),
        } = effect
        {
            if let Some(cast) = casts.get_mut(usize::from(*index)) {
                cast.finish(1.0 / (1.0 - sanitize::number(*below, 0.0, 0.9)));
            }
        }
    }
    let threat = threat::by_type(&stats, &offense, &casts, victim, rhythm);
    let hurts = threat.iter().sum();
    casts.iter_mut().for_each(|cast| cast.weigh(hurts));
    let start = |given: Option<f64>, usual: f64, full: f64| {
        given.map_or(usual, |given| sanitize::number(given, 0.0, full))
    };
    let reach = casts
        .iter()
        .filter(|cast| cast.waits == Waits::Foe && cast.trigger.is_none())
        .map(|cast| cast.range)
        .fold(stats.attack_range, f64::max);
    let moves = |cast: &&Cast| cast.trigger.is_none() && cast.dash + cast.retreat > 0.0;
    let leaps = casts.iter().filter(moves).count();
    Unit {
        reach,
        leaps,
        start_health: start(
            fighter.current_health,
            rhythm.health * stats.health,
            stats.health,
        ),
        start_mana: start(fighter.current_mana, stats.mana, stats.mana),
        stance,
        front: geometry::front(&stats),
        shroud: shroud(fighter),
        threat,
        damage_share,
        stats,
        casts,
        keyed,
        lingering: Lingering::default(),
        offense,
        defense,
    }
}
