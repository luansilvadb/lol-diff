//! Every part of a `Bonus` changes some fight, however it is granted, and so does every field of
//! a `Fighter`.

mod common;

use combat::{Bonus, Fighter};
use common::coverage::{all_matter, duel, mine, pairs, Case};
use common::dummy::flat;

fn bonus_cases(name: &str, give: fn(Bonus) -> Case) -> Vec<common::coverage::Proof> {
    let case = |field: &str, bonus: Bonus| {
        (
            format!("{name}: {field}"),
            give(Bonus::default()),
            give(bonus),
        )
    };
    let b = Bonus::default;
    fields!(Bonus:
        attack_damage => case("ad", Bonus { attack_damage: 40.0, ..b() }),
        ability_power => case("ap", Bonus { ability_power: 150.0, ..b() }),
        attack_speed => case("as", Bonus { attack_speed: 0.4, ..b() }),
        armor => case("armor", Bonus { armor: 60.0, ..b() }),
        magic_resist => case("mr", Bonus { magic_resist: 60.0, ..b() }),
        damage_share => case("damage", Bonus { damage_share: 0.2, ..b() }),
        move_speed => case("ms", Bonus { move_speed: 0.3, ..b() }),
        heal_shield_power => case("heal power", Bonus { heal_shield_power: 0.6, ..b() }),
        damage_reduction => case("reduction", Bonus { damage_reduction: 0.3, ..b() }),
        health => case("health", Bonus { health: 600.0, ..b() }),
        flat_move_speed => case("flat ms", Bonus { flat_move_speed: 200.0, ..b() }),
        lethality => case("lethality", Bonus { lethality: 40.0, ..b() }),
        armor_pen => case("armor pen", Bonus { armor_pen: 0.4, ..b() }),
        magic_pen_flat => case("flat magic pen", Bonus { magic_pen_flat: 30.0, ..b() }),
        magic_pen => case("magic pen", Bonus { magic_pen: 0.4, ..b() }),
        crit_chance => case("crit", Bonus { crit_chance: 0.5, ..b() }),
        crit_damage => case("crit damage", Bonus { crit_damage: 1.0, ..b() }),
        life_steal => case("life steal", Bonus { life_steal: 0.4, ..b() }),
        omnivamp => case("omnivamp", Bonus { omnivamp: 0.4, ..b() }),
        ability_haste => case("haste", Bonus { ability_haste: 200.0, ..b() }),
        tenacity => case("tenacity", Bonus { tenacity: 0.6, ..b() }),
        slow_resist => case("slow resist", Bonus { slow_resist: 0.9, ..b() }),
        healing_received => case("healing", Bonus { healing_received: 1.0, ..b() }),
    )
    .into_iter()
    .map(|(_, c)| c)
    .collect()
}

fn with_effect(case: Case, fighter: usize, effect: combat::Effect) -> Case {
    let mut case = case;
    case.0[fighter].effects.push(effect);
    case
}

#[test]
fn every_part_of_a_bonus_matters_however_it_is_granted() {
    let aura = |each| with_effect(pairs(), 1, combat::Effect::Aura { each, radius: 0.0 });
    let stacking = |each| {
        let effect = combat::Effect::Stacking {
            per_attack: 1.0,
            per_cast: 1.0,
            per_second: 1.0,
            max: 3.0,
            each,
        };
        with_effect(duel(), 0, effect)
    };
    let stored = |at_max| {
        let effect = combat::Effect::Stored {
            counted: combat::Counted::ANY,
            max: 1,
            release: None,
            while_held: flat(1.0),
            first: Vec::new(),
            each: Vec::new(),
            at_max,
        };
        with_effect(duel(), 0, effect)
    };
    let mut proofs = bonus_cases("aura", aura);
    proofs.extend(bonus_cases("stacking", stacking));
    proofs.extend(bonus_cases("stored", stored));
    all_matter(&proofs);
}

#[test]
fn every_field_of_a_fighter_matters() {
    let base = duel();
    let cases = fields!(Fighter:
        stats => mine("stats", &base, |f| f.stats.health += 300.0),
        level => {
            let mut leveled = duel();
            leveled.0[0].abilities[0].packets[0].amount.per_level = 10.0;
            mine("level", &leveled, |f| f.level = 18)
        },
        current_health => mine("current health", &base, |f| f.current_health = Some(900.0)),
        current_mana => mine("current mana", &base, |f| f.current_mana = Some(0.0)),
        abilities => mine("abilities", &base, |f| f.abilities.truncate(1)),
        effects => mine("effects", &base, |f| f.effects.push(combat::Effect::SpellShield { cooldown: 0.0 })),
    );
    all_matter(&cases.into_iter().map(|(_, c)| c).collect::<Vec<_>>());
}
