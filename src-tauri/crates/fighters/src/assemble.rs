//! The champion, the runes and the items put together, thousands of times for each recommendation.

use combat::{Ability, Effect, Fighter, Rule as Fight, MAX_CASTS};

use crate::context::{Ctx, Final};
use crate::gear::{self, Group};
use crate::kit;
use crate::left_out::LeftOut;
use crate::limits::{fit_abilities, fit_triggered};
use crate::prepared::Prepared;

/// Where each ability and effect of a fighter comes from, in the simulator's order.
#[derive(Clone, Debug, Default)]
pub struct Origins {
    pub abilities: Vec<String>,
    pub effects: Vec<String>,
    /// What had to go because the simulator takes no more than twelve of its kind.
    pub dropped: Vec<LeftOut>,
}

impl<'a> Prepared<'a> {
    pub(crate) fn build(&self, items: &[(u32, f64)], origins: Option<&mut Origins>) -> Fighter {
        let mut bag = self.bag;
        let mut rules = self.rules.clone();
        let mut energy = 0.0;
        let mut levels = 0;
        let mut groups: Vec<(&Group<'a>, f64)> = Vec::with_capacity(12);
        for &(id, units) in items {
            let Some(plan) = self.held(id, units) else { continue };
            plan.stats.iter().for_each(|(stat, amount)| bag.add(*stat, *amount));
            energy += plan.energy;
            for growth in &plan.growth {
                levels += gear::grown(growth, units, &mut rules);
            }
            for group in &plan.groups {
                // One name works once, whoever carries it: the strongest.
                match groups.iter_mut().find(|(held, _)| held.name == group.name) {
                    Some(held) if held.0.strength >= group.strength => {}
                    Some(held) => *held = (group, units),
                    None => groups.push((group, units)),
                }
            }
        }
        for (group, units) in &groups {
            group.flat.iter().for_each(|(stat, amount)| bag.add(*stat, *amount));
            rules.extend(group.ready(*units));
        }
        let body = if levels > 0 { &self.next } else { &self.body };
        let mut known = self.stats(body, bag, &rules);
        known.energy = energy;
        self.assemble(&known, &groups, self.who.level + levels.min(1), origins)
    }

    fn assemble(
        &self,
        known: &Final,
        groups: &[(&Group<'a>, f64)],
        level: u8,
        mut origins: Option<&mut Origins>,
    ) -> Fighter {
        let ctx = Ctx::with(&self.who, known);
        let mut abilities: Vec<Ability> = Vec::with_capacity(MAX_CASTS);
        let mut effects: Vec<Effect> = Vec::with_capacity(32);
        // Everything added since the last call came from `name`.
        let mut from = |name: &str, abilities: usize, effects: usize| {
            if let Some(origins) = origins.as_deref_mut() {
                origins.abilities.resize(abilities, name.to_string());
                origins.effects.resize(effects, name.to_string());
            }
        };
        for (key, slot) in self.champion.abilities.iter().zip(&self.champion.slots) {
            abilities.push(key.get(&ctx));
            from(slot, abilities.len(), effects.len());
        }
        for spell in &self.spells {
            abilities.push(spell.get(&ctx));
            from("spell", abilities.len(), effects.len());
        }
        let first_active = abilities.len();
        for made in &self.champion.effects {
            made.pour(&ctx, &mut effects);
        }
        let of_the_champion = effects.len();
        from("champion", abilities.len(), effects.len());
        for group in self.runes.iter().flat_map(|plan| &plan.groups) {
            group.effects.iter().for_each(|made| made.pour(&ctx, &mut effects));
            from(group.name, abilities.len(), effects.len());
        }
        for (group, units) in groups {
            ctx.set_units(*units);
            group.effects.iter().for_each(|made| made.pour(&ctx, &mut effects));
            abilities.extend(group.active.iter().map(|active| active.get(&ctx)));
            from(group.name, abilities.len(), effects.len());
        }
        let keys = self.champion.abilities.len();
        kit::settle(&ctx, &self.champion.holds, &mut abilities, keys, &mut effects, of_the_champion);
        let all = abilities.len();
        abilities.truncate(MAX_CASTS);
        self.haste(known, first_active, abilities.len(), &mut effects);
        from("haste", abilities.len(), effects.len());
        fit_abilities(all, origins.as_deref_mut());
        fit_triggered(&mut effects, origins);
        let stats = self.body.with_energy(known.stats);
        Fighter { stats, level, current_health: None, current_mana: None, abilities, effects }
    }

    /// Haste of its own for each group of keys: what the champion has is only for its abilities.
    fn haste(&self, known: &Final, first_active: usize, count: usize, effects: &mut Vec<Effect>) {
        let casts = &self.who.casts;
        let spells = casts.spells.iter().fold(0, |mask, (spell, _)| mask | spell);
        let actives = (first_active..count).fold(0u16, |mask, n| mask | 1 << n);
        let own = known.stats.ability_haste;
        let groups = [
            (casts.basic(), known.basic_haste),
            (casts.of(gamedata::kit::Slot::R), known.ultimate_haste),
            (spells, known.summoner_haste - own),
            (actives, known.item_haste - own),
        ];
        let wanted = groups.into_iter().filter(|(abilities, haste)| *abilities != 0 && *haste != 0.0);
        effects.extend(wanted.map(|(abilities, haste)| Effect::Rule(Fight::Haste { abilities, haste })));
    }
}
