//! Fights follow one another, so what takes longer to come back than the time between two of them
//! is there in only some.

mod common;

use combat::{simulate_tuned, Effect, Fighter, Formula, Rule, Scene, Tuning};
use common::criteria::{matches, Match};
use common::dummy::{dummy, endless, gunner, near};

/// Fights a minute apart, of which every second counts.
fn a_minute_apart() -> Tuning {
    Tuning {
        between_fights: 60.0,
        ..endless()
    }
}

/// Damage of a lone ability of 100 to a dummy.
fn cast(scene: Scene, change: impl Fn(&mut Fighter)) -> f64 {
    let mut mine = gunner(300.0);
    mine.stats.base_attack_damage = 0.0;
    mine.abilities[0].packets[0].amount = Formula::flat(1000.0);
    change(&mut mine);
    let outcome = simulate_tuned(scene, &[mine], &[dummy()], &a_minute_apart());
    outcome.map_or(f64::NAN, |o| o.mine[0].damage_dealt)
}

#[test]
fn an_ability_is_there_as_often_as_it_had_the_time_to_come_back() {
    // 60 of its 300 seconds before the fight and 30 during it. The last is still coming out as the
    // fight stops.
    near(cast(Scene::TeamFight, |_| ()), 200.0 + 100.0, 5.0);
    let hasted = |f: &mut Fighter| f.stats.ability_haste = 100.0;
    near(cast(Scene::TeamFight, hasted), 400.0 + 200.0, 10.0);
    let hasted = |f: &mut Fighter| {
        let (abilities, haste) = (0b1, 100.0);
        let rule = Rule::Haste { abilities, haste };
        f.effects.push(Effect::Rule(rule));
    };
    near(cast(Scene::TeamFight, hasted), 400.0 + 200.0, 10.0);
    // One of its three charges a minute.
    let charged = |f: &mut Fighter| {
        f.abilities[0].cooldown = 60.0;
        f.abilities[0].charges = 3;
    };
    near(cast(Scene::TeamFight, charged), 1000.0 + 500.0, 25.0);
}

#[test]
fn a_lane_has_trades_without_it_and_fights_that_wait_for_it() {
    // Half are trades a third of a minute apart, half are picked after two minutes.
    let ready = 0.5 * 20.0 / 300.0 + 0.5 * 120.0 / 300.0;
    near(cast(Scene::Lane, |_| ()), 1000.0 * ready + 100.0, 5.0);
}

/// How far a fight with the effect ready in half of the times is from the mean of the fights with
/// and without it, as a share of what it is worth.
fn off(give: impl Fn(f64) -> Effect, scene: Scene, set: &[Match]) -> f64 {
    let tuning = Tuning::default();
    let (mut error, mut worth) = (0.0, 0.0);
    for (mine, theirs) in set {
        let at = |effect: Option<Effect>| {
            let mut mine = mine.clone();
            mine[0].effects.extend(effect);
            simulate_tuned(scene, &mine, theirs, &tuning).map_or(f64::NAN, |o| o.margin)
        };
        let without = at(None);
        let whole = at(Some(give(0.0))) - without;
        let half = at(Some(give(2.0 * tuning.between_fights))) - without;
        error += (half - 0.5 * whole).abs();
        worth += 0.5 * whole.abs();
    }
    error / worth
}

#[test]
fn half_of_the_fights_is_not_half_a_dose() {
    let revive = |cooldown| Effect::Revive {
        health_share: 0.5,
        delay: 4.0,
        cooldown,
    };
    let undying = |cooldown| Effect::Undying {
        seconds: 3.0,
        cooldown,
    };
    let lifeline = |cooldown| Effect::Lifeline {
        below: 0.3,
        shield: Formula::flat(400.0),
        heal: Formula::flat(0.0),
        seconds: 4.0,
        magic_only: false,
        cooldown,
    };
    for (scene, size) in [(Scene::Encounter, 1), (Scene::TeamFight, 5)] {
        let set = matches(34, size, 240);
        let found = [
            off(revive, scene, &set),
            off(undying, scene, &set),
            off(lifeline, scene, &set),
        ];
        let kept = [0.2, 0.35, 0.35];
        assert!(
            found.iter().zip(kept).all(|(off, kept)| *off <= kept),
            "{scene:?} {size}: revive, undying, lifeline off by {found:.3?}"
        );
    }
}
