//! What gets to the enemies beside a target, to all of them or only to one on its own, and how the
//! hits on each enemy are counted.

mod common;

use combat::{Aim, Condition, Counted, Crowd, Effect, Event, Fighter, NthBeside, PacketEffect, Rule, Shape, StateKind};
use common::dummy::{all_of, caster, crowd, dummy, flat, gunner, instant_bolt, near, packet, turret, with};

const ALWAYS: f64 = 60.0;

fn against(mine: &Fighter, enemies: usize) -> f64 {
    let team = vec![dummy(); enemies];
    all_of(std::slice::from_ref(mine), &team).mine[0].damage_dealt
}

/// What `effect` adds to the damage of `mine` against so many enemies.
fn adds(mine: &Fighter, effect: Effect, enemies: usize) -> f64 {
    against(&with(mine.clone(), effect), enemies) - against(mine, enemies)
}

fn passing_damage(foes: &[Fighter]) -> f64 {
    let nth = Effect::NthBeside(NthBeside {
        counted: Counted::ATTACKS,
        every: 3,
        targets: 1.0,
        hits: flat(90.0),
    });
    let damage = |mine: &Fighter| all_of(std::slice::from_ref(mine), foes).mine[0].damage_dealt;
    damage(&with(turret(), nth)) - damage(&turret())
}

fn protected(kind: StateKind, within: f64) -> Fighter {
    let state = PacketEffect::State { kind, seconds: ALWAYS };
    let mut fighter = caster(ALWAYS, vec![packet(state, within, Aim::Caster)]);
    fighter.stats.health = 1.0e6;
    fighter.stats.base_attack_damage = 0.0;
    fighter
}

/// Attacks a turret lands against so many enemies.
fn attacks(enemies: usize) -> f64 {
    against(&turret(), enemies) / 100.0
}

/// 50 of true damage on each attack, for whom `shape` says.
fn on_attacks(shape: Shape, when: Vec<Condition>) -> Effect {
    let mut does = instant_bolt(50.0, 0.0);
    does.shape = shape;
    Effect::Triggered {
        on: Event::Counted(Counted::ATTACKS),
        when,
        does: Box::new(does),
    }
}

#[test]
fn what_an_attack_sets_off_beside_its_target_spares_the_target() {
    let cleave = |targets, enemies| {
        let beside = Shape::Beside { targets };
        adds(&turret(), on_attacks(beside, Vec::new()), enemies)
    };
    near(cleave(2.0, 1), 0.0, 1.0);
    // Two others, there as often as anyone is in an area.
    let each = 50.0 * attacks(3) * crowd(4.0);
    near(cleave(2.0, 3), 2.0 * each, 10.0);
    near(cleave(1.0, 3), each, 10.0);
}

#[test]
fn a_side_blow_meets_the_windwall() {
    let free = passing_damage(&[dummy(), dummy()]);
    let walled = passing_damage(&[dummy(), protected(StateKind::Walled, 0.0)]);
    assert!(walled < free * 0.7, "{walled:.0} through the wall, {free:.0} without it");
}

#[test]
fn a_side_blow_cannot_leave_an_isolated_target() {
    let alone = PacketEffect::Isolate { seconds: ALWAYS };
    let mut isolator = caster(ALWAYS, vec![packet(alone, 0.0, Aim::Enemy)]);
    isolator.stats.health = 1.0e6;
    isolator.stats.base_attack_damage = 0.0;
    let damage = passing_damage(&[isolator, dummy()]);
    assert!(damage < 0.15 * passing_damage(&[dummy(), dummy()]), "{damage:.0}");
}

#[test]
fn a_side_blow_does_not_hit_someone_in_stasis() {
    let damage = passing_damage(&[dummy(), protected(StateKind::Stasis, 0.0)]);
    assert!(damage < 0.15 * passing_damage(&[dummy(), dummy()]), "{damage:.0}");
}

#[test]
fn a_side_blow_does_not_hit_someone_outside_the_shroud() {
    let damage = passing_damage(&[dummy(), protected(StateKind::Shrouded, 400.0)]);
    assert!(damage < 0.15 * passing_damage(&[dummy(), dummy()]), "{damage:.0}");
}

#[test]
fn what_covers_the_whole_map_misses_nobody() {
    let cast = |shape| {
        let mut mine = gunner(10.0);
        mine.abilities[0].shape = shape;
        against(&mine, 3) - against(&turret(), 3)
    };
    let one = cast(Shape::Single);
    near(cast(Shape::Everyone), 3.0 * one, 5.0);
    let area = cast(Shape::Area { targets: 3.0 });
    near(area, one * (1.0 + 2.0 * crowd(4.0)), 5.0);
}

#[test]
fn the_last_of_a_count_goes_off_around_whom_it_was_on() {
    let burst = |enemies| {
        let nth = Effect::NthBeside(NthBeside {
            counted: Counted::ATTACKS,
            every: 3,
            targets: 2.0,
            hits: flat(90.0),
        });
        adds(&turret(), nth, enemies)
    };
    near(burst(1), 0.0, 1.0);
    let by_hand = 2.0 * 90.0 * attacks(3) / 3.0 * crowd(4.0);
    // The count may stop short of the last burst.
    near(burst(3), by_hand, 2.0 * 90.0);
}

/// A burst of 300 on the third hit of the key, for a key that lands `hits` times a use.
fn thirds(hits: Option<f64>, enemies: usize) -> f64 {
    let mut mine = gunner(5.0);
    mine.abilities[0].shape = Shape::Area { targets: 3.0 };
    let counted = Counted::ability(0);
    let abilities = counted.abilities;
    let more = hits.map(|hits| Effect::Rule(Rule::HitsMore { abilities, hits }));
    mine.effects.extend(more);
    let nth = Effect::EveryNth {
        counted,
        every: 3,
        per_target: true,
        hits: flat(300.0),
        per_stack: Vec::new(),
        crowd: Crowd::default(),
    };
    adds(&mine, nth, enemies)
}

#[test]
fn a_key_that_lands_three_times_fills_a_count_of_three() {
    let uses = (against(&gunner(5.0), 1) - against(&turret(), 1)) / 100.0;
    near(thirds(None, 1), 300.0 * uses / 3.0, 300.0);
    near(thirds(Some(3.0), 1), 300.0 * uses, 1.0);
    // Said twice, it is still the same three.
    let mut twice = gunner(5.0);
    let abilities = Counted::ability(0).abilities;
    let more = Effect::Rule(Rule::HitsMore {
        abilities,
        hits: 3.0,
    });
    twice.effects = vec![more.clone(), more];
    let nth = Effect::EveryNth {
        counted: Counted::ability(0),
        every: 3,
        per_target: true,
        hits: flat(300.0),
        per_stack: Vec::new(),
        crowd: Crowd::default(),
    };
    near(adds(&twice, nth, 1), 300.0 * uses, 1.0);
}

#[test]
fn a_target_with_its_team_near_is_not_alone() {
    let lone = |within, enemies| {
        let when = vec![Condition::TargetAlone(within)];
        adds(&turret(), on_attacks(Shape::Single, when), enemies)
    };
    near(lone(400.0, 1), 50.0 * attacks(1), 1.0);
    let (near_two, near_five) = (lone(400.0, 2), lone(400.0, 5));
    assert!(near_two < 0.8 * 50.0 * attacks(2), "{near_two:.0}");
    assert!(near_five < near_two, "{near_five:.0} of {near_two:.0}");
    // The smaller the circle, the more often no one else is in it.
    assert!(lone(50.0, 2) > near_two);
}

#[test]
fn it_takes_two_enemies_near_to_be_surrounded() {
    let pressed = |within, enemies| {
        let when = vec![Condition::Surrounded(within)];
        adds(&turret(), on_attacks(Shape::Single, when), enemies)
    };
    near(pressed(5000.0, 1), 0.0, 1.0);
    let (two, five) = (pressed(5000.0, 2), pressed(5000.0, 5));
    assert!(two > 0.2 * 50.0 * attacks(2), "{two:.0}");
    assert!(five / attacks(5) > two / attacks(2), "{five:.0}, {two:.0}");
    near(pressed(10.0, 2), 0.0, 0.1 * two);
}
