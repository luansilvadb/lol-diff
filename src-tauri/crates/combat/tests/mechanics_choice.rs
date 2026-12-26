//! What people choose to do: stop for a long cast, walk out of a long one, leave a lost fight, and
//! whom to hit.

mod common;

use combat::{Aim, Fighter, PacketEffect, Scene};
use common::dummy::{all_of, caster, near, packet, turret, versus};
use common::{body, margin, melee, ranged};

#[test]
fn nobody_stops_for_a_heal_worth_less_than_the_damage_it_costs() {
    // Four seconds of standing still for 400 of health, for someone who does `hurts` a second.
    let healed = |hurts: f64, seconds: f64| {
        let mut mine = caster(20.0, vec![packet(PacketEffect::Heal, 400.0, Aim::Caster)]);
        mine.abilities[0].cast_time = seconds;
        mine.stats.base_attack_damage = hurts;
        mine.stats.health = 1.0e5;
        mine.current_health = Some(5.0e4);
        let mut foe = turret();
        foe.stats.health = 1.0e6;
        versus(&mine, &foe).mine[0].damage_prevented
    };
    // As good as any other thing to do for who hurts nobody, half of the times at even.
    let idle = healed(0.0, 4.0);
    near(healed(100.0, 4.0), 0.5 * idle, 0.05 * idle);
    assert!(healed(300.0, 4.0) < 0.15 * idle);
    // One that takes a moment is not weighed.
    near(healed(300.0, 0.25), healed(0.0, 0.25), 0.02 * idle);
}

#[test]
fn a_long_channel_is_seen_coming_no_longer_than_a_long_cast() {
    let landed = |seconds: f64, over: bool| {
        let mut mine = common::dummy::gunner(1000.0);
        mine.stats.base_attack_damage = 0.0;
        let ability = &mut mine.abilities[0];
        (ability.cast_time, ability.aimed, ability.width) = (seconds, true, 120.0);
        if over {
            ability.packets[0].delivery = combat::Delivery::OverTime { seconds };
        }
        let mut target = body(1.0e6);
        target.stats.attack_range = 1000.0;
        versus(&mine, &target).mine[0].damage_dealt
    };
    // A cast is walked out of the longer it takes, up to a second.
    assert!(landed(0.5, false) > landed(1.0, false) + 5.0);
    near(landed(1.0, false), landed(3.0, false), 1.0);
    // Whoever channels goes on turning to its target: each blow of it is hard to step out of.
    assert!(landed(3.0, true) > landed(3.0, false) + 5.0);
    near(landed(3.0, true), landed(1.0, true), 1.0);
}

#[test]
fn hurting_more_pays_in_a_lost_duel_too() {
    // From even to lost by far, each attack twice as strong for coming under half of the time it
    // could. Leaving later for being closer to even used to take it all back.
    for scene in [Scene::Lane, Scene::Encounter, Scene::TeamFight] {
        for foe in [260.0, 360.0, 500.0, 700.0] {
            let theirs = [melee(2000.0, foe, 1.0)];
            let at = |damage: f64| margin(scene, &[melee(2000.0, damage, 1.0)], &theirs);
            let gained = at(198.0) - at(180.0);
            assert!(gained > 0.02, "{scene:?} against {foe}: {gained:.3}");
        }
    }
}

#[test]
fn only_from_range_does_the_front_line_cover_those_behind() {
    // Someone in front and someone behind, the same but for how far they fight from.
    let theirs = [
        ranged(1.0e6, 1.0, 1.0, 150.0),
        ranged(1.0e6, 1.0, 1.0, 600.0),
    ];
    let behind = |from: f64| {
        let mine: Fighter = ranged(1.0e6, 100.0, 1.0, from);
        let taken = all_of(&[mine], &theirs).theirs;
        taken[1].damage_absorbed / taken[0].damage_absorbed
    };
    near(behind(650.0), combat::Tuning::default().back_focus, 0.1);
    // At arm's length it is only a matter of getting there.
    assert!(behind(150.0) > 0.7, "{:.2}", behind(150.0));
}
