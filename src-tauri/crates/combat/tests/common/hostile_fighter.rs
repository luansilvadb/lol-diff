//! A hostile fighter: a usual one with its numbers replaced.

use combat::{Effect, Fighter, NthBeside, Rule};

use super::hostile::Hostile;
use super::random::fighter as usual;

impl Hostile {
    /// Any effect, now and then one of those that tell the enemies apart.
    fn any_effect(&mut self) -> Effect {
        if !self.rng.chance(0.1) {
            return self.effect();
        }
        if self.yes() {
            return Effect::NthBeside(NthBeside {
                counted: self.counted(),
                every: self.small(),
                targets: self.number(2.0),
                hits: self.strikes(),
            });
        }
        Effect::Rule(Rule::HitsMore {
            abilities: self.mask(),
            hits: self.number(3.0),
        })
    }

    pub fn fighter(&mut self) -> Fighter {
        let mut one = usual(&mut self.rng);
        let s = &mut one.stats;
        for value in [
            &mut s.health,
            &mut s.armor,
            &mut s.magic_resist,
            &mut s.base_attack_damage,
            &mut s.bonus_attack_damage,
            &mut s.ability_power,
            &mut s.attack_speed,
            &mut s.attack_speed_ratio,
            &mut s.crit_chance,
            &mut s.crit_damage,
            &mut s.ability_haste,
            &mut s.armor_pen,
            &mut s.omnivamp,
            &mut s.tenacity,
            &mut s.move_speed,
            &mut s.attack_range,
            &mut s.mana,
            &mut s.mana_per_5,
            &mut s.health_per_5,
            &mut s.heal_shield_power,
            &mut s.healing_received,
        ] {
            *value = self.number(*value);
        }
        one.level = self.small();
        one.current_health = self.yes().then(|| self.number(800.0));
        one.current_mana = self.yes().then(|| self.number(300.0));
        one.abilities = (0..self.rng.below(6)).map(|_| self.ability()).collect();
        one.effects = (0..self.rng.below(8)).map(|_| self.any_effect()).collect();
        one
    }
}
