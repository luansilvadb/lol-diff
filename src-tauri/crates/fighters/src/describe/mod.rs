//! A fighter as text, for whoever is developing.

mod amount;
mod cast;
mod effect;

use combat::Fighter;

/// Every attribute, ability and effect, a line each, numbered as the simulator names them.
pub fn describe(fighter: &Fighter) -> String {
    let mut lines = stats(fighter);
    for (n, ability) in fighter.abilities.iter().enumerate() {
        lines.push(format!("ability {n}: {}", cast::ability(ability)));
    }
    for (n, one) in fighter.effects.iter().enumerate() {
        lines.push(format!("effect {n}: {}", effect::effect(one)));
    }
    lines.join("\n")
}

fn stats(fighter: &Fighter) -> Vec<String> {
    let s = &fighter.stats;
    let percent = |share: f64| share * 100.0;
    vec![
        format!(
            "level {} | health {:.0} | armor {:.1} | magic resist {:.1} | range {:.0} | speed {:.0}",
            fighter.level, s.health, s.armor, s.magic_resist, s.attack_range, s.move_speed
        ),
        format!(
            "attack damage {:.1} ({:.1} bonus) | ability power {:.1} | attacks {:.3}/s (+{:.1}%) | crit {:.0}% x{:.2}",
            s.base_attack_damage + s.bonus_attack_damage,
            s.bonus_attack_damage,
            s.ability_power,
            s.attack_speed,
            percent(s.bonus_attack_speed),
            percent(s.crit_chance),
            s.crit_damage
        ),
        format!(
            "haste {:.0} | lethality {:.0} | armor pen {:.0}% | magic pen {:.0} + {:.0}% | life steal {:.1}% | omnivamp {:.1}%",
            s.ability_haste,
            s.lethality,
            percent(s.armor_pen),
            s.magic_pen_flat,
            percent(s.magic_pen),
            percent(s.life_steal),
            percent(s.omnivamp)
        ),
        format!(
            "mana {:.0} (+{:.1}/5s) | health +{:.1}/5s | tenacity {:.0}% | slow resist {:.0}% | heal power {:.0}% | healing received {:.0}%",
            s.mana,
            s.mana_per_5,
            s.health_per_5,
            percent(s.tenacity),
            percent(s.slow_resist),
            percent(s.heal_shield_power),
            percent(s.healing_received)
        ),
    ]
}
