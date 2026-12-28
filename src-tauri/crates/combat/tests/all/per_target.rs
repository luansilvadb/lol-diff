//! A cooldown each enemy keeps of its own: what it sets off goes once on every one it gets to. A
//! blow split among several is the chance that each is the one being hit, not a blow on each.

use combat::{Counted, Effect, Event, Fighter, Shape};

use super::common::body;
use super::common::dummy::{all_of, dummy, instant_bolt, near, turret};

/// A turret whose attacks do nothing by themselves, with damage of 100 that they set off.
fn setter(seconds: f64, per_target: bool) -> Fighter {
    let mut mine = turret();
    mine.stats.base_attack_damage = 0.0;
    set_off(mine, Counted::ATTACKS, seconds, per_target)
}

pub(super) fn set_off(mut mine: Fighter, on: Counted, seconds: f64, per_target: bool) -> Fighter {
    let mut does = instant_bolt(100.0, seconds);
    (does.range, does.per_target) = (5000.0, per_target);
    let on = Event::Counted(on);
    mine.effects.push(Effect::Triggered { on, when: Vec::new(), does: Box::new(does) });
    mine
}

fn dealt(mine: Fighter, theirs: &[Fighter]) -> f64 {
    all_of(&[mine], theirs).mine[0].damage_dealt
}

/// Far apart enough to go off once a fight on whom it waits for.
fn once(enemies: usize, per_target: bool) -> f64 {
    dealt(setter(1000.0, per_target), &vec![dummy(); enemies])
}

#[test]
fn on_those_one_attacker_splits_its_blows_over_it_goes_off_once_in_all() {
    near(once(1, true), 100.0, 0.1);
    near(once(3, true), 100.0, 0.1);
    near(once(3, false), 100.0, 0.1);
}

#[test]
fn when_the_one_being_hit_falls_the_next_gets_its_own() {
    // The first draws nearly all the attention, for how hard it would hit anyone it walked up to.
    let mut first = body(500.0);
    first.stats.move_speed = 0.0;
    let mut threat = instant_bolt(1.0e9, 1000.0);
    threat.range = 0.0;
    first.abilities = vec![threat];
    let theirs = [first, dummy()];
    let more = |per_target| {
        let mine = set_off(turret(), Counted::ATTACKS, 1000.0, per_target);
        dealt(mine, &theirs) - dealt(turret(), &theirs)
    };
    near(more(false), 100.0, 5.0);
    near(more(true), 195.0, 5.0);
}

#[test]
fn an_area_that_gets_them_all_sets_it_off_on_each() {
    let hits = |per_target| {
        let mut bolt = instant_bolt(100.0, 1000.0);
        (bolt.range, bolt.shape) = (5000.0, Shape::Everyone);
        let mut mine = turret();
        mine.stats.base_attack_damage = 0.0;
        mine.abilities = vec![bolt];
        dealt(set_off(mine, Counted::ANY, 1000.0, per_target), &vec![dummy(); 3])
    };
    near(hits(true), 600.0, 0.1);
    near(hits(false), 400.0, 0.1);
}

#[test]
fn on_a_lone_enemy_a_cooldown_of_each_target_is_the_holder_s() {
    let each = |per_target| dealt(setter(2.0, per_target), &[dummy()]);
    near(each(true), each(false), 0.1);
}

/// One unit with nothing of its own to deal, its blows carrying the on-hit effects.
pub(super) fn with_unit(mut mine: Fighter, replaces_attacks: bool) -> Fighter {
    mine.effects.push(Effect::Proxy {
        ability: None,
        max: 1,
        seconds: 1.0,
        hits: Vec::new(),
        replaces_attacks,
        interval: 1.0,
        on_hit: 0.67,
    });
    mine
}

#[test]
fn units_that_carry_on_hit_effects_set_it_off_as_attacks_do() {
    // In the holder's place, beside its attacks, and beside a holder that never attacks itself.
    for (replaces, attacks) in [(true, true), (false, true), (false, false)] {
        let mine = |seconds, per_target| {
            let mut mine = with_unit(setter(seconds, per_target), replaces);
            if !attacks {
                mine.stats.attack_speed = 0.0;
            }
            mine
        };
        for (seconds, by_hand) in [(1000.0, 100.0), (2.0, 1500.0)] {
            near(dealt(mine(seconds, false), &[dummy()]), by_hand, 0.1);
            near(dealt(mine(seconds, true), &[dummy()]), by_hand, 0.1);
        }
        near(dealt(mine(1000.0, true), &vec![dummy(); 3]), 100.0, 0.1);
    }
}

#[test]
fn an_ability_that_applies_on_hit_effects_thrice_gets_no_further_for_that() {
    let mut mine = setter(1000.0, true);
    mine.stats.attack_speed = 0.0;
    let mut bolt = instant_bolt(0.0, 1000.0);
    (bolt.range, bolt.on_hit) = (5000.0, 3.0);
    mine.abilities = vec![bolt];
    near(dealt(mine, &vec![dummy(); 3]), 100.0, 0.1);
}
