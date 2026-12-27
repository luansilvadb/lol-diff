//! The ally one is bound to: the damage taken on for them and the healing off theirs.

use combat::{AllyPick, DamageType, Effect, Fighter, Rule};

use crate::common;
use crate::common::dummy::all_of;
use crate::common::ranged;

const ANYWHERE: f64 = 1.0e4;

fn bound(rule: Option<Rule>) -> Fighter {
    let mut holder = common::melee(3000.0, 0.0, 1.0);
    holder.effects.extend(rule.map(Effect::Rule));
    holder
}

fn vamp(within: f64) -> Rule {
    Rule::AllyVamp {
        share: 0.5,
        of: AllyPick::Strongest,
        within,
    }
}

fn redirect(within: f64) -> Rule {
    Rule::Redirect {
        share: 0.3,
        of: AllyPick::Strongest,
        within,
    }
}

/// What the holder is spared and takes, beside an ally of this attack damage that shoots from the
/// back line at two who hurt both of them.
fn holder(rule: Option<Rule>, ally_ad: f64) -> (f64, f64) {
    let ally = ranged(1.0e5, ally_ad, 1.0, 550.0);
    let foe = common::melee(1.0e5, 60.0, 1.0);
    let mine = [bound(rule), ally];
    let outcome = all_of(&mine, &[foe.clone(), foe]);
    let held = outcome.mine[0];
    (held.damage_prevented, held.damage_absorbed)
}

#[test]
fn what_the_bound_ally_deals_heals_the_holder() {
    let healed = |ally_ad| holder(Some(vamp(ANYWHERE)), ally_ad).0 - holder(None, ally_ad).0;
    let (some, more) = (healed(50.0), healed(150.0));
    assert!(some > 100.0, "{some:.0}");
    assert!(more > 1.5 * some, "{more:.0} after {some:.0}");
    let nothing = healed(0.0);
    assert!(nothing.abs() < 1.0, "{nothing:.1}");
}

#[test]
fn a_bond_holds_only_while_the_ally_is_within_reach() {
    // The two walk in together, and then the ally keeps to the back line.
    let plain = holder(None, 100.0);
    let given: [(fn(f64) -> Rule, fn((f64, f64)) -> f64); 2] =
        [(vamp, |held| held.0), (redirect, |held| held.1)];
    for (rule, told) in given {
        let gain = |within| told(holder(Some(rule(within)), 100.0)) - told(plain);
        let (none, short, long) = (gain(0.0), gain(100.0), gain(ANYWHERE));
        assert!(none.abs() < 1.0, "{none:.1}");
        assert!(
            long > 100.0 && short < 0.6 * long,
            "{short:.0} of {long:.0}"
        );
    }
}

#[test]
fn nobody_to_be_bound_to_or_nothing_to_heal_gains_nothing() {
    let shoot = |rule| {
        let mut holder = bound(rule);
        holder.stats.base_attack_damage = 100.0;
        let foe = common::melee(1.0e4, 60.0, 1.0);
        all_of(&[holder], std::slice::from_ref(&foe)).mine[0]
    };
    let alone = shoot(Some(vamp(ANYWHERE)));
    assert_eq!(alone.damage_prevented, shoot(None).damage_prevented);
    // No one of theirs reaches the holder: its health stays full.
    let untouched = |rule| {
        let ally = ranged(1.0e5, 100.0, 1.0, 550.0);
        let mut dummy = common::body(2000.0);
        dummy.stats.move_speed = 0.0;
        dummy.stats.armor = 0.0;
        let bolt = common::bolt(DamageType::True, 0.0, 1.0, 100.0);
        dummy.abilities = vec![bolt];
        all_of(&[bound(rule), ally], &[dummy]).mine[0].damage_prevented
    };
    assert_eq!(untouched(Some(vamp(ANYWHERE))), untouched(None));
}
