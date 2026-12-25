//! Recorded runes, a shard and summoner spells.

mod common;

use common::{at, close, first_hit, gear, piece, rune, spell};
use gamedata::gear::{Effect, GearStat, Trigger, UtilityKind};
use gamedata::kit::HitKind;

#[test]
fn a_keystone_deals_adaptive_damage_that_grows_with_level() {
    let electrocute = rune(8112);
    assert_eq!((electrocute.row, electrocute.tree), (0, 8100));
    let bolt = piece(&electrocute.pieces, "Electrocute");
    assert!(matches!(bolt.effects[0], Effect::Adaptive(_)));
    // 70 at level 1 and 240 at 18, plus 10% of 50 bonus attack damage and 5% of 200 power.
    close(at(&first_hit(bolt).formula, 1), 85.0);
    close(at(&first_hit(bolt).formula, 18), 255.0);
    close(at(bolt.cooldown.as_ref().expect("cooldown"), 1), 20.0);
}

#[test]
fn stacks_of_adaptive_force() {
    let conqueror = piece(&rune(8010).pieces, "Conqueror");
    let Effect::Stacking(stacks) = &conqueror.effects[0] else { panic!("{:?}", conqueror.effects) };
    assert_eq!(stacks.max, 12);
    assert!(matches!(&stacks.per_stack[0], Effect::Grant(g) if g.stat == GearStat::AdaptiveForce));
}

#[test]
fn a_rune_that_grows() {
    let harvest = rune(8128);
    assert_eq!(harvest.growth[0].name, "Dark Harvest");
    assert!(harvest.pieces.iter().any(|p| p.trigger == Trigger::Takedown));
}

#[test]
fn a_rune_that_only_matters_outside_fights() {
    let demolish = rune(8446);
    assert!(demolish.pieces.is_empty());
    assert_eq!(demolish.utility[0].kind, UtilityKind::Structures);
    assert!(demolish.utility[0].ranged.is_some());
}

#[test]
fn a_shard() {
    let shard = &gear().0.shards[0];
    let Effect::Grant(grant) = &shard.pieces[0].effects[0] else { panic!("{:?}", shard.pieces) };
    assert_eq!(grant.stat, GearStat::AdaptiveForce);
    close(at(&grant.amount, 1), 9.0);
}

#[test]
fn ignite_burns_and_cuts_healing() {
    let ignite = spell(14);
    assert_eq!((ignite.cooldown, ignite.range), (180.0, Some(600.0)));
    let burn = piece(&ignite.pieces, "Ignite");
    assert!(burn.active);
    assert_eq!(first_hit(burn).kind, HitKind::True);
    close(at(&first_hit(burn).formula, 1), 70.0);
    close(at(&first_hit(burn).formula, 18), 475.0);
}

#[test]
fn flash_barrier_and_smite() {
    assert!(matches!(spell(4).pieces[0].effects[0], Effect::Dash(_)));
    assert!(matches!(spell(21).pieces[0].effects[0], Effect::Shield { .. }));
    let charges = spell(11).charges.as_ref().expect("charges");
    assert_eq!((charges.max, charges.recharge[0]), (2, 90.0));
}

#[test]
fn nothing_recorded_is_left_without_a_reason() {
    let (gear, _) = gear();
    let silent = gear.items.iter().filter(|i| i.stats.is_empty() && i.pieces.is_empty() && i.utility.is_empty());
    assert!(silent.filter(|i| i.unresolved.is_empty()).map(|i| &i.name).next().is_none());
}
