//! Fighters drawn from the whole vocabulary, with numbers of the size the game uses.

use combat::{Fighter, Stats};

use super::deeds::ability;
use super::effects::effect;
use super::rng::Rng;

pub fn team(rng: &mut Rng, size: usize) -> Vec<Fighter> {
    (0..size).map(|_| fighter(rng)).collect()
}

pub fn fighter(rng: &mut Rng) -> Fighter {
    let ranged = rng.chance(0.5);
    let abilities = (0..rng.below(5)).map(|_| ability(rng)).collect();
    let effects = (0..rng.below(4)).map(|_| effect(rng)).collect();
    Fighter {
        stats: stats(rng, ranged),
        level: 1 + rng.below(18) as u8,
        current_health: None,
        current_mana: None,
        abilities,
        effects,
    }
}

fn stats(rng: &mut Rng, ranged: bool) -> Stats {
    Stats {
        health: rng.range(900.0, 4000.0),
        armor: rng.range(20.0, 200.0),
        magic_resist: rng.range(25.0, 150.0),
        base_attack_damage: rng.range(50.0, 110.0),
        bonus_attack_damage: rng.range(0.0, 200.0),
        ability_power: rng.range(0.0, 400.0),
        attack_speed: rng.range(0.6, 2.0),
        attack_speed_ratio: rng.range(0.6, 0.7),
        crit_chance: rng.range(0.0, 0.8),
        crit_damage: 2.0,
        ability_haste: rng.range(0.0, 80.0),
        lethality: rng.range(0.0, 20.0),
        armor_pen: rng.range(0.0, 0.35),
        magic_pen_flat: rng.range(0.0, 18.0),
        magic_pen: rng.range(0.0, 0.3),
        life_steal: rng.range(0.0, 0.15),
        omnivamp: rng.range(0.0, 0.08),
        tenacity: rng.range(0.0, 0.3),
        slow_resist: rng.range(0.0, 0.3),
        move_speed: rng.range(320.0, 420.0),
        attack_range: if ranged {
            rng.range(450.0, 650.0)
        } else {
            rng.range(125.0, 200.0)
        },
        mana: rng.range(300.0, 1500.0),
        mana_per_5: rng.range(10.0, 60.0),
        health_per_5: rng.range(10.0, 50.0),
        heal_shield_power: rng.range(0.0, 0.2),
        ..Stats::default()
    }
}
