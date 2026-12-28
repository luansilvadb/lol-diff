//! A key that swaps the basic attack: the champion takes both ways of attacking into the fight,
//! each with its own figures.

use combat::Effect;
use crate::common::{at_11, close, fighter, on};

#[test]
fn jinx_takes_her_rockets_into_the_fight_and_keeps_the_minigun_stacks_to_the_minigun() {
    let jinx = fighter(&at_11("Jinx"), &[]);
    let found = jinx.effects.iter().find_map(|effect| match effect {
        Effect::SecondAttack(second) => Some(second),
        _ => None,
    });
    let rockets = found.expect("the rocket launcher");
    // At rank 5: 200 farther, 110% of the attack on the target and on those beside it, 20 mana a
    // rocket, 10% of the bonus attack speed gone.
    close(rockets.further, 200.0);
    close(rockets.mana, 20.0);
    close(rockets.slower, 0.1);
    close(rockets.beside, 1.5);
    // The mana is the rockets' alone: the key that swaps them is not cast and paid for as well.
    assert!(jinx.abilities.iter().all(|ability| ability.mana_cost != 20.0));
    let damage = jinx.stats.base_attack_damage + jinx.stats.bonus_attack_damage;
    close(on(&jinx, &rockets.hits[0].damage), 1.1 * damage);
    assert!(rockets.hits[0].crit);
    // Three stacks of the minigun, 130% of bonus attack speed in all, and no other stacking of them.
    close(rockets.first.max, 3.0);
    close(rockets.first.each.attack_speed * rockets.first.max, 1.29999);
    let others = |effect: &Effect| matches!(effect, Effect::Stacks(stacks) if stacks.per_attack > 0.0);
    assert!(!jinx.effects.iter().any(others));
}
