//! Principles about what a stat or an effect is worth, on synthetic fighters.

mod common;

use combat::{Bonus, DamageType, Effect, Fighter, Scene};
use common::dummy::stretch;
use common::{bolt, burst, fight, gain, margin, melee, ranged};

fn shooter(health: f64, ad: f64) -> Fighter {
    ranged(health, ad, 1.0, 550.0)
}

#[test]
fn who_must_stack_and_dies_first_gains_more_from_health_than_from_damage() {
    let mut mine = melee(900.0, 60.0, 1.0);
    mine.effects = vec![Effect::Stacking {
        per_attack: 1.0,
        per_cast: 0.0,
        per_second: 0.0,
        max: 8.0,
        each: Bonus {
            attack_damage: 25.0,
            ..Bonus::default()
        },
    }];
    let team = [mine];
    let theirs = [melee(1800.0, 150.0, 1.0)];
    let health = gain(Scene::TeamFight, &team, &theirs, |f| {
        f.stats.health += 300.0
    });
    let damage = gain(Scene::TeamFight, &team, &theirs, |f| {
        f.stats.bonus_attack_damage += 30.0
    });
    assert!(health > damage, "health {health:.2}, damage {damage:.2}");
}

#[test]
fn magic_burst_wants_magic_resist_and_attacks_want_armor() {
    let team = [shooter(1500.0, 100.0)];
    let armor = |f: &mut Fighter| f.stats.armor += 50.0;
    let resist = |f: &mut Fighter| f.stats.magic_resist += 50.0;
    for scene in [Scene::Lane, Scene::TeamFight] {
        let mage = [burst(1500.0, 700.0)];
        let (a, r) = (
            gain(scene, &team, &mage, armor),
            gain(scene, &team, &mage, resist),
        );
        assert!(
            r > a + 0.5,
            "{scene:?} against magic: armor {a:.2}, resist {r:.2}"
        );
        let attacker = [shooter(1500.0, 100.0)];
        let (a, r) = (
            gain(scene, &team, &attacker, armor),
            gain(scene, &team, &attacker, resist),
        );
        assert!(
            a > r + 0.5,
            "{scene:?} against attacks: armor {a:.2}, resist {r:.2}"
        );
    }
}

#[test]
fn percent_penetration_only_pays_against_resistance() {
    let team = [shooter(1500.0, 200.0)];
    let pen = |f: &mut Fighter| f.stats.armor_pen += 0.35;
    let soft = [shooter(1500.0, 100.0)];
    let mut hard = soft.clone();
    hard[0].stats.armor = 200.0;
    assert_eq!(gain(Scene::TeamFight, &team, &soft, pen), 0.0);
    // 67 damage a second become 87: an eighth more of its bar in the seconds a fight lasts.
    let gained = gain(Scene::TeamFight, &team, &hard, pen);
    assert!(gained > 0.5, "{gained:.2}");
}

#[test]
fn anti_heal_is_worth_nothing_against_who_does_not_heal() {
    let team = [shooter(1500.0, 100.0)];
    let cut = |f: &mut Fighter| f.effects.push(Effect::AntiHeal { seconds: 3.0 });
    let dry = [shooter(1500.0, 100.0)];
    let mut healing = dry.clone();
    healing[0].stats.health_per_5 = 150.0;
    assert_eq!(gain(Scene::TeamFight, &team, &dry, cut), 0.0);
    assert!(gain(Scene::TeamFight, &team, &healing, cut) > 0.5);
}

#[test]
fn stasis_pays_with_an_ally_hitting_and_costs_little_with_a_cooldown_coming_back() {
    let stasis = |f: &mut Fighter| {
        f.effects.push(Effect::Stasis {
            cooldown: 0.0,
            below: 0.35,
            seconds: 2.5,
        })
    };
    let user = melee(900.0, 80.0, 1.0);
    let alone = [user.clone()];
    let mut spell = alone.clone();
    spell[0].abilities = vec![bolt(DamageType::Magic, 300.0, 3.0, 400.0)];
    // The ally shoots from far back, so while I am gone the enemy has nobody at hand.
    let helped = [user, ranged(2500.0, 150.0, 1.2, 800.0)];
    // Unless I last until they are on it already: then there is less to gain.
    let mut later = helped.clone();
    later[0].stats.health = 1500.0;
    let one = [melee(2500.0, 130.0, 1.0)];
    // One for each of us, or nobody would be in danger with someone at my side.
    let two = [one[0].clone(), one[0].clone()];

    for (team, least) in [(&helped, 0.5), (&later, 0.27)] {
        let pays = gain(Scene::TeamFight, team, &two, stasis);
        assert!(pays > least, "{pays:.3}");
    }
    // The part of my deaths it takes off, by second of fighting that it lasts: with four people there
    // fewer of its seconds are spent fighting.
    let saved = |team: &[Fighter], foes: &[Fighter]| {
        let mut with = team.to_vec();
        stasis(&mut with[0]);
        let deaths = |team: &[Fighter]| fight(Scene::TeamFight, team, foes).mine[0].deaths;
        1.0 - deaths(&with) / deaths(team)
    };
    let (by_itself, with_ally) = (saved(&alone, &one), saved(&helped, &two) * stretch(4.0));
    assert!(
        with_ally > by_itself + 0.06,
        "ally {with_ally:.2}, alone {by_itself:.2}"
    );
    // Gone, one does nothing; but the ability comes back meanwhile, where missed attacks do not.
    let given_up = |team: &[Fighter; 1]| {
        let mut with = team.clone();
        stasis(&mut with[0]);
        let dealt = |team| fight(Scene::TeamFight, team, &one).mine[0].damage_dealt;
        1.0 - dealt(&with) / dealt(team)
    };
    let (attacks, cooldown) = (given_up(&alone), given_up(&spell));
    assert!(
        attacks > 0.02 && cooldown < 0.5 * attacks,
        "attacks {attacks:.3}, cooldown {cooldown:.3}"
    );
}

#[test]
fn what_nobody_ends_up_missing_is_worth_next_to_nothing() {
    // Two 6000 health fighters dealing 100 a second would take a minute to fall, and no fight goes
    // on that long: both walk away with most of the bar, and neither 20% more health nor 20% more
    // damage changes that. A death is worth 20 s.
    let foe = [melee(6000.0, 100.0, 1.0)];
    let mirror = [melee(6000.0, 100.0, 1.0)];
    let mut tank = mirror.clone();
    tank[0].stats.health = 7200.0;
    let mut hitter = mirror.clone();
    hitter[0].stats.bonus_attack_damage += 20.0;
    for scene in [Scene::Encounter, Scene::TeamFight] {
        let base = margin(scene, &mirror, &foe);
        let health = margin(scene, &tank, &foe) - base;
        let damage = margin(scene, &hitter, &foe) - base;
        assert!(
            damage > 0.0 && health > 0.0 && health.max(damage) < 0.071,
            "{scene:?}: health {health:.2}, damage {damage:.2}"
        );
    }
}
