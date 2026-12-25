use super::amount::Amount;
use super::cast::Cast;
use super::perks::Perks;
use super::unit::Unit;
use super::{aura, compile_cast, compile_effects, sanitize, threat};
use crate::input::{Bonus, Fighter};

/// Attack damage per second from which a fighter stands at attack range instead of spell range.
const ATTACKER_DPS: f64 = 30.0;

pub(crate) fn unit(fighter: &Fighter, granted: &Bonus) -> Unit {
    let own = sanitize::stats(&fighter.stats);
    let stats = sanitize::stats(&aura::boosted(&own, granted));
    let level = fighter.level.max(1);
    let mut perks = Perks::default();
    for effect in &fighter.effects {
        compile_effects::lower(effect, &stats, level, &mut perks);
    }
    let casts: Vec<Cast> = fighter
        .abilities
        .iter()
        .map(|ability| compile_cast::lower(ability, &stats, level))
        .collect();
    let total_ad = stats.base_attack_damage + stats.bonus_attack_damage;
    let attack = Amount {
        base: total_ad,
        per_ad: 1.0,
        ..Amount::default()
    };

    let critical = 1.0 + stats.crit_chance * (stats.crit_damage - 1.0);
    let threat = threat::by_type(&stats, &perks, &casts);
    let attack_dps = stats.attack_speed * (total_ad * critical + threat::typical(&perks.on_hit));
    // Whoever attacks stands at attack range; a pure caster, at its shortest damaging spell.
    let spell_range = casts
        .iter()
        .filter(|c| threat::typical(&c.damage) + threat::typical(&c.over_time) > 0.0)
        .map(|c| c.range - c.dash)
        .reduce(f64::min)
        .unwrap_or(stats.attack_range);
    let attacker = (attack_dps / ATTACKER_DPS).clamp(0.0, 1.0);
    let range = stats.attack_range * attacker + spell_range * (1.0 - attacker);

    Unit {
        start_health: fighter
            .current_health
            .map_or(stats.health, |h| sanitize::number(h, 0.0, stats.health)),
        start_mana: fighter
            .current_mana
            .map_or(stats.mana, |m| sanitize::number(m, 0.0, stats.mana)),
        range,
        threat,
        attack,
        damage_share: sanitize::number(granted.damage_share, -0.95, 10.0),
        stats,
        casts,
        perks,
    }
}
