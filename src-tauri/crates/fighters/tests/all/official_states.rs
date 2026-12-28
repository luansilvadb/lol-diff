//! States and pulls as the official texts have them, read from the sheets into what the simulator
//! casts.

use combat::{Ability, Effect, Fighter, PacketEffect, Resist, Rule, Shape, StateKind};

use super::common::{at_11, fighter, on, triggered};

const Q: usize = 0;
const W: usize = 1;
const E: usize = 2;
const R: usize = 3;

fn made(champion: &str) -> Fighter {
    fighter(&at_11(champion), &[])
}

/// What goes off by itself because of the key at `place`.
fn set_off(made: &Fighter, place: usize) -> Vec<&Ability> {
    let by_it = triggered(made).filter(|(event, ..)| match event {
        combat::Event::Cast(keys) => *keys == 1 << place,
        combat::Event::Counted(counted) => !counted.attacks && counted.abilities == 1 << place,
        _ => false,
    });
    by_it.map(|(.., does)| does).collect()
}

fn pull_length(made: &Fighter, ability: &Ability) -> Option<f64> {
    let pulls = ability.packets.iter().filter(|packet| matches!(packet.effect, PacketEffect::Pull));
    pulls.map(|packet| on(made, &packet.amount)).next()
}

fn cuts_magic_resist(ability: &Ability) -> bool {
    ability.packets.iter().any(|packet| {
        matches!(packet.effect, PacketEffect::Reduction { stat: Resist::MagicResist, .. })
    })
}

#[test]
fn a_drag_of_no_known_length_that_comes_later_does_not_take_the_whole_rope() {
    // The trap says only that it yanks its victim toward Kled, at the end of a rope of 800.
    let kled = made("Kled");
    let yank = set_off(&kled, Q).into_iter().find_map(|does| pull_length(&kled, does));
    assert_eq!(yank, Some(400.0));
}

#[test]
fn a_blizzard_that_detonates_is_one_blow_at_the_end_of_its_channel() {
    let nunu = made("Nunu");
    let blizzard = &nunu.abilities[R];
    assert!(blizzard.channel.is_none(), "{:?}", blizzard.channel);
    assert!(blizzard.channeled.at_end && blizzard.channeled.breaks, "{:?}", blizzard.channeled);
    assert_eq!(blizzard.channeled.after, 3.0);
}

#[test]
fn what_comes_back_to_whoever_was_around_is_on_all_of_them() {
    let lillia = made("Lillia");
    let shape = lillia.abilities[R].shape;
    assert!(matches!(shape, Shape::Area { targets } if targets > 1.0), "{shape:?}");
}

#[test]
fn the_drowsiness_slows_before_the_sleep() {
    for (champion, place, share) in [("Lillia", R, 0.10), ("Zoe", E, 0.10)] {
        let slows = made(champion).abilities[place].slows.clone();
        let found = slows.iter().any(|slow| (slow.share - share).abs() < 1.0e-6);
        assert!(found, "{champion}: {slows:?}");
    }
}

#[test]
fn what_is_lost_asleep_comes_with_the_sleep_and_not_with_the_bubble() {
    let zoe = made("Zoe");
    assert!(!cuts_magic_resist(&zoe.abilities[E]));
    let later = set_off(&zoe, E);
    assert!(later.iter().any(|does| cuts_magic_resist(does)), "{later:?}");
}

#[test]
fn a_key_that_pulls_drags_as_far_as_it_reaches_less_what_its_champion_goes_to_meet() {
    for (champion, place, length) in [("Nautilus", Q, 575.0), ("Orianna", R, 410.0), ("Sett", E, 490.0)] {
        let made = made(champion);
        let found = pull_length(&made, &made.abilities[place]);
        assert_eq!(found, Some(length), "{champion}");
    }
}

#[test]
fn a_later_part_that_pulls_drags_back_within_its_zone() {
    let aatrox = made("Aatrox");
    let pulls: Vec<f64> = set_off(&aatrox, W).iter().filter_map(|does| pull_length(&aatrox, does)).collect();
    assert_eq!(pulls, [250.0]);
}

#[test]
fn a_drag_the_game_does_not_time_happens_within_the_stun_of_the_key() {
    for (champion, place) in [("Nautilus", Q), ("Orianna", R)] {
        let controls = made(champion).abilities[place].controls.clone();
        let in_the_air = controls.iter().any(|control| control.kind == combat::ControlKind::Airborne);
        assert!(!in_the_air, "{champion}: {controls:?}");
    }
}

#[test]
fn a_whirl_that_destroys_projectiles_is_the_same_wall_as_any_other() {
    let walled = |ability: &Ability| {
        ability.packets.iter().any(|packet| matches!(packet.effect, PacketEffect::State { kind: StateKind::Walled, .. }))
    };
    assert!(walled(&made("Samira").abilities[W]));
    assert!(walled(&made("Yasuo").abilities[W]));
}

#[test]
fn a_suppression_is_kept_up_by_the_channel_and_a_slow_is_not() {
    for champion in ["Warwick", "Malzahar"] {
        let held = made(champion).abilities[R].channeled;
        assert!(held.breaks && held.tethers, "{champion}");
    }
    assert!(!made("Nunu").abilities[R].channeled.tethers);
}

#[test]
fn what_ksante_loses_all_out_his_keys_and_blows_lose_too() {
    let made = made("Ksante");
    // "All Out: ... no longer Knocks Back or Stuns": the W, for as long as the ultimate lasts.
    let quiet = made.effects.iter().find_map(|effect| match effect {
        Effect::Rule(Rule::Quiet { by, quieted, seconds }) => Some((usize::from(*by), *quieted, *seconds)),
        _ => None,
    });
    let (by, quieted, seconds) = quiet.expect("a key that holds nobody meanwhile");
    assert!(by == R && quieted == 1 << W && seconds == 15.0, "{by} {quieted} {seconds}");
}
