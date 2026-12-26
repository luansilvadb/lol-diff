//! Nothing that comes in may bring the program down, which is built to stop at the first panic:
//! whatever it is, out comes an error or an answer made of numbers.

mod common;

use std::time::Instant;

use combat::{
    simulate, simulate_explained, simulate_steady, simulate_tuned, simulate_with_steps, Ability,
    Channel, Counted, DamageType, Effect, Event, Fighter, Formula, Outcome, Scene, SimError,
    Tuning, MAX_CASTS,
};
use common::dummy::{dealt, near, turret, with};
use common::hostile::Hostile;
use common::profiles::{bruiser, five};
use common::rng::Rng;

const SCENES: [Scene; 3] = [Scene::Lane, Scene::Encounter, Scene::TeamFight];

fn numbers(outcome: &Outcome) -> bool {
    let times = [outcome.time_to_kill, outcome.time_to_die, outcome.margin];
    let each = outcome.mine.iter().chain(&outcome.theirs).flat_map(|c| {
        [
            c.damage_dealt,
            c.damage_absorbed,
            c.damage_prevented,
            c.control_seconds,
            c.deaths,
        ]
    });
    times.into_iter().chain(each).all(f64::is_finite)
}

/// Numbers, by every way in: whoever fits in a fight can be fought, whatever it is made of.
fn holds(mine: &[Fighter], theirs: &[Fighter]) {
    for scene in SCENES {
        let mut odd = Tuning::default();
        (odd.kite_speed, odd.dodging, odd.fight_seconds) = (f64::NAN, f64::INFINITY, -1.0);
        let answers = [
            simulate(scene, mine, theirs),
            simulate_steady(scene, mine, theirs),
            simulate_with_steps(scene, mine, theirs, f64::NAN),
            simulate_tuned(scene, mine, theirs, &odd),
            simulate_explained(scene, mine, theirs).map(|(outcome, _)| outcome),
        ];
        for answer in answers {
            let said = answer.as_ref().is_ok_and(numbers);
            assert!(said, "{scene:?}: {answer:?}\n{mine:?}\n{theirs:?}");
        }
    }
}

fn drawn(odd: f64, seed: u64) {
    let mut from = Hostile {
        rng: Rng::new(seed),
        odd,
    };
    let began = Instant::now();
    let rounds = 400;
    for _ in 0..rounds {
        let sizes = [1 + from.rng.below(5), 1 + from.rng.below(5)];
        let [mine, theirs] =
            sizes.map(|size| (0..size).map(|_| from.fighter()).collect::<Vec<_>>());
        holds(&mine, &theirs);
    }
    // No number makes a fight go on without end.
    let each = began.elapsed().as_secs_f64() / f64::from(rounds);
    assert!(each < 0.5, "{each:.2} s for each pair of teams");
}

#[test]
fn a_few_odd_numbers_bring_nothing_down() {
    drawn(0.03, 1);
}

#[test]
fn nothing_but_odd_numbers_bring_nothing_down() {
    drawn(0.9, 2);
}

#[test]
fn half_of_them_odd_bring_nothing_down() {
    drawn(0.4, 3);
}

#[test]
fn the_plain_edges_hold() {
    let nothing = Fighter::default();
    let mut dead = bruiser();
    (dead.stats.health, dead.current_health) = (0.0, Some(0.0));
    let mut harmless = bruiser();
    harmless.stats.base_attack_damage = 0.0;
    harmless.stats.bonus_attack_damage = 0.0;
    harmless.stats.attack_speed = 0.0;
    harmless.abilities.clear();
    let edges = [nothing, dead, harmless, bruiser()];
    for one in &edges {
        for other in &edges {
            holds(std::slice::from_ref(one), std::slice::from_ref(other));
            holds(&vec![one.clone(); 5], &vec![other.clone(); 5]);
            holds(&vec![one.clone(); 5], &five());
        }
    }
}

#[test]
fn what_goes_off_by_itself_may_come_after_the_last_key() {
    let some = Ability {
        cooldown: 5.0,
        range: 5000.0,
        ..Ability::default()
    };
    let resetting = Ability {
        resets_attack: true,
        ..some.clone()
    };
    let spinning = Ability {
        channel: Some(Channel {
            seconds: 2.0,
            per_second: 3.0,
            on_hit: 1.0,
            replaces_attacks: false,
        }),
        ..some
    };
    let hit = Effect::OnHit {
        kind: DamageType::True,
        damage: Formula::flat(50.0),
    };
    let plain = with(turret(), hit);
    for does in [resetting, spinning] {
        let effect = Effect::Triggered {
            on: Event::Counted(Counted::ATTACKS),
            when: Vec::new(),
            does: Box::new(does),
        };
        let first = with(plain.clone(), effect);
        let mut last = first.clone();
        last.abilities = vec![Ability::default(); MAX_CASTS];
        assert!(dealt(&first) > dealt(&plain) + 100.0);
        near(dealt(&last), dealt(&first), 1.0e-6);
    }
}

#[test]
fn what_cannot_be_fought_is_an_error() {
    let one = [bruiser()];
    let said = |mine: &[Fighter], theirs: &[Fighter]| simulate(Scene::TeamFight, mine, theirs);
    assert_eq!(said(&[], &one), Err(SimError::EmptySide));
    assert_eq!(said(&one, &[]), Err(SimError::EmptySide));
    let six = vec![bruiser(); 6];
    assert_eq!(said(&six, &one), Err(SimError::TooManyFighters));
    let mut busy = bruiser();
    busy.abilities = vec![Default::default(); 13];
    assert_eq!(said(&[busy], &one), Err(SimError::TooManyAbilities));
}
