//! Casting a copy of an enemy's ultimate.

use combat::{DamageType, Fighter, Formula, Scope, Shape, Slow, Stat, Theft};
use crate::common::dummy::{all_of, versus};
use crate::common::{body, bolt};

const HIJACK: Theft = Theft::Hijack {
    per_attack_damage: 0.6,
    per_bonus_attack_damage: 0.4,
};

fn thief(ability_power: f64) -> Fighter {
    let mut fighter = body(3000.0);
    fighter.stats.ability_power = ability_power;
    let mut key = bolt(DamageType::Magic, 0.0, 8.0, 900.0);
    key.packets.clear();
    key.theft = HIJACK;
    fighter.abilities = vec![key];
    fighter
}

/// One whose ultimate deals `amount`.
fn owner(amount: Formula) -> Fighter {
    let mut fighter = body(3000.0);
    let mut key = bolt(DamageType::Magic, 0.0, 60.0, 900.0);
    key.packets[0].amount = amount;
    key.theft = Theft::Takeable;
    fighter.abilities = vec![key];
    fighter
}

fn taken(mine: Fighter, theirs: &Fighter) -> f64 {
    versus(&mine, theirs).mine[0].damage_dealt
}

#[test]
fn the_copy_does_what_the_enemy_s_ultimate_does() {
    let nothing = owner(Formula::flat(0.0));
    let strong = owner(Formula::flat(300.0));
    assert!(taken(thief(0.0), &strong) > taken(thief(0.0), &nothing) + 200.0);
}

#[test]
fn what_grew_with_attack_damage_grows_with_ability_power() {
    let grows = owner(Formula::default().plus(Stat::AttackDamage, Scope::Bonus, 2.0));
    // 0.4 of ability power for each point of bonus attack damage it read: 2.0 becomes 0.8.
    let (copied, plain) = (
        taken(thief(500.0), &grows),
        taken(thief(500.0), &owner(Formula::flat(400.0))),
    );
    assert!((copied - plain).abs() < 0.01 * plain, "{copied} {plain}");
    assert!(taken(thief(0.0), &grows) < 1.0);
}

#[test]
fn the_stolen_ultimate_keeps_its_number_of_targets() {
    let damage = |shape| {
        let mut ultimate = owner(Formula::flat(300.0));
        ultimate.abilities[0].shape = shape;
        ultimate.abilities[0].range = 20_000.0;
        ultimate.abilities[0].mana_cost = 1_000_000.0;
        ultimate.current_mana = Some(0.0);
        let enemies = std::iter::once(ultimate).chain((0..4).map(|_| body(1.0e6))).collect::<Vec<_>>();
        all_of(&[thief(0.0)], &enemies).mine[0].damage_dealt
    };
    let single = damage(Shape::Single);
    let area = damage(Shape::Area { targets: 3.0 });
    assert!(area > single * 1.5, "the area copy did {area:.0} versus {single:.0}");
}

#[test]
fn the_copy_costs_what_the_key_that_takes_it_costs_and_nothing_more() {
    let damage = |own_cost, their_cost| {
        let mut mine = thief(0.0);
        mine.stats.mana = 100.0;
        mine.abilities[0].mana_cost = own_cost;
        let mut theirs = owner(Formula::flat(300.0));
        theirs.abilities[0].mana_cost = their_cost;
        taken(mine, &theirs)
    };
    // The owner's price is not paid; the key that takes it is.
    assert!(damage(75.0, 1.0e6) > 200.0);
    assert!(damage(1.0e6, 0.0) < 1.0);
}

#[test]
fn the_copy_is_the_ultimate_as_its_owner_has_it() {
    // What the sheet worked out for its owner, how often a part of it is there included, comes too.
    let mut theirs = owner(Formula::flat(220.0));
    theirs.abilities[0].cooldown = 8.0;
    theirs.abilities[0].shape = Shape::Everyone;
    theirs.abilities[0].slows = vec![Slow {
        share: 0.3,
        seconds: 1.3,
    }];
    let mut itself = thief(0.0);
    itself.abilities = theirs.abilities.clone();
    itself.abilities[0].theft = Theft::None;
    let (copy, own) = (
        versus(&thief(0.0), &theirs).mine[0],
        versus(&itself, &theirs).mine[0],
    );
    assert!((copy.damage_dealt - own.damage_dealt).abs() < 0.01);
    assert!((copy.casts - own.casts).abs() < 0.01);
}
