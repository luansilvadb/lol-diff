//! Fourteen champions whose sheets were corrected with no test to keep them so, by hand at level 11.

mod common;

use combat::{Ability, Condition, Counted, Effect, Event, Fighter, PacketEffect, StateKind};
use common::{at_11, cast, close, fighter, key, struck, target, triggered};
use fighters::Person;
use gamedata::kit::Slot;

const Q: usize = 0;
const W: usize = 1;
const E: usize = 2;
const R: usize = 3;

fn made(champion: &str) -> Fighter {
    fighter(&at_11(champion), &[])
}

/// What starts with the key at `place` being cast or landing.
fn after(made: &Fighter, place: usize) -> &Ability {
    let mine = |on: &Event| match on {
        Event::Cast(keys) => *keys == 1 << place,
        Event::Counted(counted) => *counted == Counted::ability(place),
        _ => false,
    };
    triggered(made).find(|(on, ..)| mine(on)).map(|(_, _, does)| does).expect("something follows the key")
}

fn held(ability: &Ability) -> f64 {
    ability.controls.iter().map(|control| control.seconds).sum()
}

/// Each helper: how many, how long it stays, the time between two of its blows and one blow.
fn helpers(made: &Fighter) -> Vec<(u8, f64, f64, f64)> {
    let of = |effect: &Effect| match effect {
        Effect::Proxy { max, seconds, interval, hits, .. } => {
            Some((*max, *seconds, *interval, struck(made, hits).iter().sum()))
        }
        _ => None,
    };
    made.effects.iter().filter_map(of).collect()
}

#[test]
fn a_fear_comes_at_the_end_and_only_to_who_is_still_there() {
    // Warwick howls when the 2.75 s of taking less are over, at who is within 375 of him.
    let warwick = made("Warwick");
    assert_eq!(held(&warwick.abilities[E]), 0.0);
    let howl = after(&warwick, E);
    assert_eq!((howl.lands_after, howl.width, held(howl)), (2.75, 375.0, 1.0));
    // Three bites while he holds the target.
    assert_eq!((warwick.abilities[R].on_hit, warwick.abilities[R].cast_time), (3.0, 1.5));
    // Nocturne's leash frightens at its end who has not broken it.
    let nocturne = made("Nocturne");
    assert_eq!(held(&nocturne.abilities[E]), 0.0);
    let fear = after(&nocturne, E);
    assert_eq!((fear.lands_after, fear.width), (2.0, 465.0));
    close(held(fear), 1.75);
}

#[test]
fn a_tentacle_slams_with_the_blow_and_the_ultimate_brings_more() {
    let illaoi = made("Illaoi");
    assert_eq!(illaoi.abilities[E].shape, combat::Shape::Single);
    let copies =
        |effect: &Effect| matches!(effect, Effect::Echo { ability: 3, copied: 0b10, seconds, .. } if *seconds == 8.0);
    assert!(illaoi.effects.iter().any(copies));
}

#[test]
fn jayce_and_twisted_fate_throw_one_thing_at_a_time() {
    // Six keys and the one that changes the weapon. The orb goes through the gate half of the time.
    let jayce = made("Jayce");
    assert_eq!(jayce.abilities.len(), 7);
    // Of the three cards, the gold one: 15 more than the attack it is thrown as.
    let tf = made("TwistedFate");
    close(cast(&tf, &tf.abilities[W])[1], 15.0);
    assert_eq!(held(&tf.abilities[W]), 1.0);
    let stacked = |effect: &Effect| matches!(effect, Effect::EveryNth { every: 4, counted, .. } if counted.attacks);
    assert!(tf.effects.iter().any(stacked), "every fourth attack");
}

#[test]
fn hwei_paints_one_spell_with_each_key() {
    let hwei = made("Hwei");
    // Devastating Fire at rank 5 is 160 and 8% of the health; the other two of the Q are not added.
    let fire = cast(&hwei, &hwei.abilities[Q])[1];
    assert!(fire > 160.0 && fire < 160.0 + 0.1 * target().health, "{fire}");
    assert_eq!((hwei.abilities[E].shape, hwei.abilities[E].width), (combat::Shape::Single, 140.0));
    // The end of the ultimate is after its three seconds.
    assert!(cast(&hwei, after(&hwei, R))[1] > cast(&hwei, &hwei.abilities[R])[1]);
}

#[test]
fn the_anchor_holds_each_enemy_once_in_a_while() {
    let nautilus = made("Nautilus");
    let root = triggered(&nautilus).find(|(on, ..)| **on == Event::Counted(Counted::ATTACKS)).expect("a root");
    assert_eq!(root.2.cooldown, 6.0);
    close(held(root.2), 1.25);
    assert!(nautilus.abilities[Q].dash == 575.0 && nautilus.abilities[Q].dash_needs_enemy);
}

#[test]
fn rell_falls_on_foot_and_mounts_again() {
    let rell = made("Rell");
    // The lance, the fall and the flip of the next attack.
    for (key, seconds) in rell.abilities.iter().zip([0.65, 0.4 + 0.8, 0.6]) {
        close(held(key), seconds);
    }
    assert_eq!((rell.abilities[Q].width, rell.abilities[4].range), (150.0, 425.0));
}

#[test]
fn what_shaco_leaves_behind_fights_for_a_while() {
    let shaco = made("Shaco");
    // A box shoots twice a second for three; the double is there for half of its eighteen seconds.
    let [(1, box_stays, 0.5, _), (1, double, ..)] = helpers(&shaco)[..] else { panic!("{:?}", helpers(&shaco)) };
    assert_eq!((box_stays, double), (3.0, 9.0));
    let late = triggered(&shaco).filter(|(on, ..)| **on == Event::Cast(1 << R)).map(|(_, _, does)| does.lands_after);
    assert_eq!(late.collect::<Vec<_>>(), [9.0, 11.0]);
    assert!(cast(&shaco, &shaco.abilities[R]).iter().sum::<f64>() < 1.0, "nothing blows up as it comes");
}

#[test]
fn bards_meeps_go_with_his_attacks_and_slow() {
    let bard = made("Bard");
    let slowed =
        triggered(&bard).find(|(on, _, does)| **on == Event::Counted(Counted::ATTACKS) && !does.slows.is_empty());
    assert_eq!(slowed.expect("they slow").2.cooldown, 6.0);
    // Four of them in those six seconds.
    let each = |effect: &Effect| matches!(effect, Effect::OnCooldown { counted, cooldown, .. } if counted.attacks && *cooldown == 1.5);
    assert!(bard.effects.iter().any(each));
}

#[test]
fn yorick_brings_two_walkers_the_maiden_and_two_of_hers() {
    let yorick = made("Yorick");
    let all = helpers(&yorick);
    let shape: Vec<_> = all.iter().map(|(max, _, interval, _)| (*max, *interval)).collect();
    assert_eq!(shape, [(2, 1.5), (1, 1.0), (1, 1.5)]);
    // While she stands, his own hits take 2.5% of the health of her target.
    let marked = yorick.effects.iter().find_map(|effect| match effect {
        Effect::Echo { ability: 2, hits, .. } => Some(struck(&yorick, hits)[1]),
        _ => None,
    });
    close(marked.expect("her mark"), 0.025 * target().health);
}

#[test]
fn pyke_heals_out_of_sight_and_kills_who_is_low() {
    let pyke = made("Pyke");
    let heals = |ability: &Ability| ability.packets.iter().any(|packet| packet.effect == PacketEffect::Heal);
    assert!(heals(&pyke.abilities[W]) && !heals(&pyke.abilities[Q]));
    assert_eq!((pyke.abilities[Q].cast_time, held(&pyke.abilities[Q]) > 0.0), (1.0, true));
    // The phantom that stuns comes back a second later.
    assert_eq!((pyke.abilities[E].lands_after, held(&pyke.abilities[E])), (1.0, 1.25));
    assert!(pyke.effects.iter().any(|effect| matches!(effect, Effect::Execute { ability: Some(3), .. })));
}

#[test]
fn akali_is_hidden_for_half_of_her_shroud_and_khazix_twice() {
    let hidden = |made: &Fighter, place: usize| {
        let states = made.abilities[place].packets.iter().filter_map(|packet| match packet.effect {
            PacketEffect::State { kind: StateKind::Invisible, seconds } => Some(seconds),
            _ => None,
        });
        states.sum::<f64>()
    };
    let akali = made("Akali");
    assert_eq!(hidden(&akali, W), 2.5);
    assert!(key("Akali", Slot::Q).controls.iter().all(|control| control.conditional), "it slows at the tip only");
    let ring = |effect: &Effect| matches!(effect, Effect::Mark { applied, spent, .. } if applied.abilities == 0b1101 && spent.attacks);
    assert!(akali.effects.iter().any(ring), "the ring readies an attack");
    let khazix = made("Khazix");
    assert_eq!((hidden(&khazix, R), khazix.abilities[R].recast.as_ref().map(|again| again.times)), (1.25, Some(1)));
    // 180 and 1.05 of the bonus attack damage; isolated, the target takes as much again and a tenth.
    let blow = cast(&khazix, &khazix.abilities[Q])[0];
    close(blow, 180.0);
    let isolated = |when: &[Condition]| matches!(when, [Condition::TargetAlone(_)]);
    let more = khazix.effects.iter().find_map(|effect| match effect {
        Effect::Triggered { when, does, .. } if isolated(when) => Some(cast(&khazix, does)[0]),
        _ => None,
    });
    close(blow + more.expect("the isolated part"), 2.1 * 180.0);
    let ready = fighter(&Person { alone: false, ..at_11("Khazix") }, &[]);
    assert!(cast(&ready, &ready.abilities[Q])[0] > 0.0);
}
